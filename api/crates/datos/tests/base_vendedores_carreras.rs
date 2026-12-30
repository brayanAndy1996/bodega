//! Quitar, dar acceso y cambiar de plan mientras pasa otra cosa, contra PostgreSQL (spec 023, CA-8 y las
//! carreras de CA-2, CA-3, CA-6, CA-9, CA-10 y CA-12). Un error de la base, como un interbloqueo, hace fallar
//! la prueba: el servidor lo convertiría en un 503. Donde el orden importa, los dos esperan el candado y se
//! los ve en `pg_stat_activity`: nada depende de lo rápida que sea la máquina.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::Arc;
use std::time::Duration;

use comun::celulares::{DIA, HORA};
use comun::clientes::{Escrito, LUCIA, crear_en};
use comun::codigos::{CODIGO, OTRO_CODIGO, cuando_se_creo, en, que_paso_al_liberar, restablecer};
use comun::panel::{EJEMPLO, activacion, desde, deshecha, que_paso};
use comun::vendedores::{
    COMO_MARIA, DE_MARIA, DE_QUIEN, MARIA, PIDE_A, con_codigo, intentar_agregar, listo, quitado,
    quitar, sin_acceso,
};
use comun::ventas::{YAPE, intentar_vender, otro, venta};
use comun::{
    A, B, HUELLA_A, HUELLA_B, PIN_HASH, Prueba, QUIEN_A, QUIEN_B, a_la_vez, alta, en_ese_orden,
    preparar,
};
use datos::{
    Apertura, Base, Cierre, Entrada, Huella, NoPuede, NuevoPin, PideElDueno, Puede, Quien,
    Restablecido, ResultadoAlta, Vendido, cambio_el_pin, motivo, ya_no_puede,
};
use dominio::celulares::Plan::Basico;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::sync::Barrier;
use tokio::task::JoinSet;
use uuid::Uuid;

const DE_A: &str = "bodega_id = '00000000-0000-0000-0000-00000000000a'";
/// El celular de María.
const EL_DE_MARIA: u8 = 1;
const PIDE_B: PideElDueno<'static> = PideElDueno {
    quien: QUIEN_B,
    sesion: &HUELLA_B,
};

/// Lo que se hace a la vez en A. Las huellas de las sesiones que se abren son su número.
#[derive(Clone, Copy, Debug)]
enum Pedido {
    Quita,
    DaCodigo(Huella),
    /// A María, desde cero o repitiendo.
    Agrega(Huella),
    /// María usa ese código en el celular del número.
    Usa(u8, Huella),
    /// María, con su PIN del principio.
    Entra(u8),
    CambiaPin,
    /// El dueño cambia el suyo desde su celular, que sigue abierto.
    CambiaElDelDueno,
    /// Desde el celular de María, donde también entró el dueño.
    Sale,
    /// La app descarta la sesión de María.
    Descarta,
    /// El dueño cierra el celular de María desde el suyo.
    Cierra,
    /// Crea un cliente, con lo que diga `Puede`.
    Guarda(Quien, Puede, u128),
    Vende(u128),
    Baja(datos::Activacion),
    Libera,
}

/// Lo que respondió, en una palabra. El error dice su código de PostgreSQL: `40P01` es un interbloqueo.
async fn hacer(base: Base, pedido: Pedido) -> String {
    let maria = en(COMO_MARIA, EL_DE_MARIA);
    let si_o_no = |hecho: bool| if hecho { "sí" } else { "no" };
    let sale: Result<&str, datos::Error> = match pedido {
        Pedido::Quita => {
            let sale = base.quitar_vendedor(PIDE_A, MARIA).await;
            sale.map(|sale| sin_acceso(&sale))
        }
        Pedido::DaCodigo(codigo) => {
            let sale = base
                .dar_codigo(PIDE_A.con_su_pin(PIN_HASH), MARIA, &codigo)
                .await;
            sale.map(|sale| con_codigo(&sale))
        }
        Pedido::Agrega(codigo) => {
            let sale = intentar_agregar(&base, PIDE_A, MARIA, "María", DE_MARIA, &codigo).await;
            sale.map(|sale| con_codigo(&sale))
        }
        Pedido::Usa(n, codigo) => {
            let sesion = [n; 32];
            let con = restablecer(en(COMO_MARIA, n), &codigo, PIN_HASH, &sesion);
            let sale = base.crear_pin_con_codigo(con).await;
            sale.map(|usado| si_o_no(cuando_se_creo(usado).is_some()))
        }
        Pedido::Entra(n) => {
            let entrada = Entrada {
                quien: en(COMO_MARIA, n),
                pin_hash: PIN_HASH,
                huella: &[n; 32],
                modelo: None,
                cerrar: None,
                cerrar_los_demas: false,
            };
            let sale = base.abrir_sesion(entrada).await;
            sale.map(|sale| match sale {
                Apertura::Abierta { .. } => "sí",
                Apertura::NoEntra => "no",
                Apertura::Llena(_) => "llena",
            })
        }
        Pedido::CambiaPin => {
            let cambio = NuevoPin {
                quien: maria,
                sesion: &[EL_DE_MARIA; 32],
                anterior: PIN_HASH,
                nuevo: "pin-cambiado",
            };
            base.cambiar_pin(cambio).await.map(si_o_no)
        }
        Pedido::CambiaElDelDueno => {
            let cambio = NuevoPin {
                quien: QUIEN_A,
                sesion: &HUELLA_A,
                anterior: PIN_HASH,
                nuevo: "pin-cambiado",
            };
            base.cambiar_pin(cambio).await.map(si_o_no)
        }
        Pedido::Sale => {
            let sale = base.salir_del_celular(maria).await;
            sale.map(|()| "sí")
        }
        Pedido::Descarta => {
            let sale = base.cerrar_sesion(&[EL_DE_MARIA; 32], "salir").await;
            sale.map(|()| "sí")
        }
        Pedido::Cierra => {
            let cual = Uuid::from_u128(0x5E5);
            let sale = base.cerrar_celular(QUIEN_A, &HUELLA_A, cual).await;
            sale.map(|sale| si_o_no(matches!(sale, datos::Cerrado::Listo(_))))
        }
        Pedido::Guarda(quien, puede, cliente) => guardar(&base, quien, puede, cliente).await,
        Pedido::Vende(id) => {
            let pedida = venta(id, &[otro(150)], YAPE);
            let sale = intentar_vender(&base, maria, &pedida).await;
            sale.map(|sale| si_o_no(matches!(sale, Vendido::Nueva(_))))
        }
        Pedido::Baja(pago) => {
            let sale = base.activar(desde(EJEMPLO), A, pago).await;
            sale.map(|sale| que_paso(&sale))
        }
        Pedido::Libera => {
            let sale = base.liberar_numero(desde(EJEMPLO), A).await;
            sale.map(|sale| que_paso_al_liberar(&sale))
        }
    };
    match sale {
        Ok(sale) => sale.to_owned(),
        Err(error) if cambio_el_pin(&error) => "cambió el PIN".to_owned(),
        Err(error) => motivo(&error),
    }
}

/// Como una ruta: mira quién es, y con el candado crea un cliente.
async fn guardar(
    base: &Base,
    quien: Quien,
    puede: Puede,
    cliente: u128,
) -> Result<&'static str, datos::Error> {
    let mut escritura = match base.escribir_como(quien, puede).await {
        Ok(escritura) => escritura,
        Err(error) => {
            return match ya_no_puede(&error) {
                Some(NoPuede::SinAcceso(Some(Cierre::Retirado))) => Ok("retirada"),
                Some(NoPuede::SinAcceso(Some(Cierre::NumeroLiberado))) => Ok("liberado"),
                Some(NoPuede::SinAcceso(Some(Cierre::PlanSinVendedores))) => Ok("por el plan"),
                // En el alboroto, la última sesión de ahí pudo cerrarse por otra cosa.
                Some(NoPuede::SinAcceso(_)) => Ok("sin acceso"),
                Some(NoPuede::NoEsDueno) => Ok("no es dueño"),
                None => Err(error),
            };
        }
    };
    let nuevo = Escrito {
        id: cliente,
        celular: None,
        ..LUCIA
    };
    crear_en(&mut escritura, quien, nuevo).await?;
    escritura.confirmar().await?;
    Ok("sí")
}

/// Todos a la vez y sin fila: salen juntos, y cada uno llega a la base cuando puede. En el orden en que se
/// dieron.
async fn sueltos(base: &Base, pedidos: Vec<Pedido>) -> Vec<String> {
    let salida = Arc::new(Barrier::new(pedidos.len()));
    let mut tareas = JoinSet::new();
    for (puesto, pedido) in pedidos.into_iter().enumerate() {
        let (base, salida) = (base.clone(), Arc::clone(&salida));
        tareas.spawn(async move {
            salida.wait().await;
            (puesto, hacer(base, pedido).await)
        });
    }
    let mut salen = tareas.join_all().await;
    salen.sort();
    salen.into_iter().map(|(_, sale)| sale).collect()
}

impl Prueba {
    /// María con acceso, su PIN del principio y un código, y su celular abierto; ahí también entró el dueño.
    async fn de_nuevo(&self) {
        self.sql(&format!(
            "DELETE FROM sesiones WHERE {DE_A} AND usuario_id = '{MARIA}';
             DELETE FROM sesiones WHERE huella = decode(repeat('d1', 32), 'hex');
             UPDATE usuarios SET pin_hash = '{PIN_HASH}', activo = true, por_plan = false WHERE {DE_A}"
        ))
        .await;
        let maria = en(COMO_MARIA, EL_DE_MARIA);
        self.abrir_a_mano(maria, EL_DE_MARIA, None, DIA, HORA).await;
        // Con el identificador que usa `Pedido::Cierra`.
        self.sql(&format!(
            "UPDATE sesiones SET id = '{}' WHERE huella = decode(repeat('{EL_DE_MARIA:02x}', 32), 'hex')",
            Uuid::from_u128(0x5E5)
        ))
        .await;
        self.abrir_a_mano(en(QUIEN_A, EL_DE_MARIA), 0xD1, None, DIA, HORA)
            .await;
        self.sembrar_codigo(COMO_MARIA, &CODIGO, "1 hour").await;
    }

    /// `acceso|sesiones suyas sin cerrar|si tiene código`.
    async fn como_esta_maria(&self) -> String {
        self.texto(&format!(
            "SELECT concat_ws('|', activo,
                        (SELECT count(*) FROM sesiones WHERE usuario_id = '{MARIA}' AND cerrada_en IS NULL),
                        EXISTS (SELECT FROM codigos_de_pin WHERE usuario_id = '{MARIA}'))
               FROM usuarios WHERE id = '{MARIA}' AND {DE_A}"
        ))
        .await
    }

    /// Como si nunca la hubieran agregado.
    async fn sin_maria(&self) {
        self.sql(&format!(
            "ALTER TABLE bitacora DISABLE TRIGGER USER; DELETE FROM bitacora WHERE {DE_A};
             ALTER TABLE bitacora ENABLE TRIGGER USER;
             DELETE FROM usuarios WHERE id = '{MARIA}'"
        ))
        .await;
    }

    async fn hay_cliente(&self, cliente: u128) -> bool {
        let cuantos = format!(
            "SELECT count(*)::text FROM clientes WHERE id = '{}'",
            Uuid::from_u128(cliente)
        );
        self.texto(&cuantos).await == "1"
    }

    async fn quien_tiene(&self, numero: &str) -> Vec<String> {
        self.textos(&format!(
            "SELECT right(bodega_id::text, 1) FROM usuarios
              WHERE celular = '{numero}' AND activo ORDER BY 1"
        ))
        .await
    }
}

/// Uno detrás de otro, con los dos esperando a la vez el candado de A.
async fn uno_y_otro(prueba: &Prueba, pedidos: [Pedido; 2]) -> [String; 2] {
    en_ese_orden(prueba, A, pedidos, hacer).await
}

// --- CA-8: mientras guarda ---

/// Cien rondas en cada orden: o entró antes, o recibe por qué ya no puede y no cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cien_rondas_de_quitarla_mientras_guarda(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let maria = en(COMO_MARIA, EL_DE_MARIA);
    for ronda in 0..100_u128 {
        let cliente = 0x1000 + ronda;
        let guarda = Pedido::Guarda(maria, Puede::Cualquiera, cliente);
        prueba.de_nuevo().await;
        let version = prueba.contadores(A).await;
        if ronda % 2 == 0 {
            let salen = uno_y_otro(&prueba, [Pedido::Quita, guarda]).await;
            assert_eq!(salen, ["listo", "retirada"], "ronda {ronda}");
            assert!(!prueba.hay_cliente(cliente).await, "ronda {ronda}");
            assert_eq!(prueba.contadores(A).await, version, "ronda {ronda}");
        } else {
            let salen = uno_y_otro(&prueba, [guarda, Pedido::Quita]).await;
            assert_eq!(salen, ["sí", "listo"], "ronda {ronda}");
            assert!(prueba.hay_cliente(cliente).await, "ronda {ronda}");
        }
        assert_eq!(prueba.como_esta_maria().await, "f|0|f", "ronda {ronda}");
    }
}

/// Otras cien sin poner a nadie en orden, con tres pedidos suyos juntos: nunca queda uno a medias.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cien_rondas_sueltas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let maria = en(COMO_MARIA, EL_DE_MARIA);
    let base = prueba.base_ancha(4);
    for ronda in 0..100_u128 {
        prueba.de_nuevo().await;
        let clientes = [0, 1, 2].map(|n| 0x1000 + ronda * 3 + n);
        let mut pedidos = vec![Pedido::Quita];
        pedidos.extend(clientes.map(|c| Pedido::Guarda(maria, Puede::Cualquiera, c)));
        let salen = sueltos(&base, pedidos).await;
        assert_eq!(salen[0], "listo", "ronda {ronda}");
        for (cliente, sale) in clientes.into_iter().zip(&salen[1..]) {
            assert!(["sí", "retirada"].contains(&sale.as_str()), "{salen:?}");
            let esta = prueba.hay_cliente(cliente).await;
            assert_eq!(esta, sale == "sí", "ronda {ronda}: {salen:?}");
        }
    }
}

/// Igual con un dueño cuyo número liberan, y con ella si la bodega baja de plan.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_tambien_si_liberan_el_numero_o_baja_el_plan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let hoy = prueba.hoy_en_lima().await;
    prueba.prueba_hasta(A, hoy + 16).await;
    let el_dueno = en(QUIEN_A, EL_DE_MARIA);
    let maria = en(COMO_MARIA, EL_DE_MARIA);
    let queda = prueba.mas_meses(hoy + 16, 1).await;
    let mut cliente = 0x1000;
    for ronda in 0..20_u128 {
        let pago = activacion(0xC00 + ronda, Basico, 1, 3000, queda);
        // Liberar va primero: después de un pago ya no se puede.
        let (cambio, quien, puede, listo, dice) = if ronda < 10 {
            (Pedido::Libera, el_dueno, Puede::Dueno, "lista", "liberado")
        } else {
            let baja = Pedido::Baja(pago);
            (baja, maria, Puede::Cualquiera, "lista", "por el plan")
        };
        for primero_el_cambio in [true, false] {
            cliente += 1;
            prueba.de_nuevo().await;
            let guarda = Pedido::Guarda(quien, puede, cliente);
            let mut pedidos = [cambio, guarda];
            let mut deben = [listo, dice];
            if !primero_el_cambio {
                // El mismo pago ya está anotado: se deshizo, y va otro.
                let otro = activacion(0xD00 + ronda, Basico, 1, 3000, queda);
                let cambio = if ronda < 10 {
                    cambio
                } else {
                    Pedido::Baja(otro)
                };
                pedidos = [guarda, cambio];
                deben = ["sí", listo];
            }
            let salen = uno_y_otro(&prueba, pedidos).await;
            assert_eq!(salen, deben, "ronda {ronda}");
            let esta = prueba.hay_cliente(cliente).await;
            assert_eq!(esta, !primero_el_cambio, "ronda {ronda}");
            if ronda >= 10 {
                let id = if primero_el_cambio { 0xC00 } else { 0xD00 } + ronda;
                deshecha(&prueba.base, A, id).await;
            }
        }
    }
}

/// Vender no lo mira: una venta que ya ocurrió entra en los dos órdenes, una vez y a su nombre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_vender_mientras_la_quitan_entra_siempre(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    for (id, primero_quita) in [(0x91, true), (0x92, false)] {
        prueba.de_nuevo().await;
        let (mut pedidos, mut deben) = ([Pedido::Quita, Pedido::Vende(id)], ["listo", "sí"]);
        if !primero_quita {
            pedidos.reverse();
            deben.reverse();
        }
        assert_eq!(uno_y_otro(&prueba, pedidos).await, deben);
    }
    let quedan = ["91|a2|-|{}", "92|a2|-|{}"];
    assert_eq!(prueba.de_las_ventas(A, DE_QUIEN).await, quedan);
}

// --- Entrar mientras la quitan ---

/// Usar un código, entrar o cambiar el PIN mientras la quitan: al final nunca queda adentro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_entrar_mientras_la_quitan_no_la_deja_adentro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    for otro in [Pedido::Usa(3, CODIGO), Pedido::Entra(3), Pedido::CambiaPin] {
        for primero_quita in [true, false] {
            let que = format!("{otro:?}, primero quita: {primero_quita}");
            prueba.de_nuevo().await;
            let (pedidos, deben) = if primero_quita {
                ([Pedido::Quita, otro], ["listo", "no"])
            } else {
                ([otro, Pedido::Quita], ["sí", "listo"])
            };
            assert_eq!(uno_y_otro(&prueba, pedidos).await, deben, "{que}");
            assert_eq!(prueba.como_esta_maria().await, "f|0|f", "{que}");
            // Y ningún token suyo entrega sin marca.
            let sin_marca = format!("usuario_id = '{MARIA}' AND apartada_en IS NULL");
            assert_eq!(prueba.sesiones(&sin_marca).await.len(), 0, "{que}");
        }
    }
}

/// «Bajar de plan mientras entra»: en Básico no queda ningún vendedor con acceso ni adentro, en cada orden.
/// Tampoco si en ese momento el dueño le da un código o la agrega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_bajar_de_plan_mientras_entra_no_la_deja_adentro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let hoy = prueba.hoy_en_lima().await;
    prueba.prueba_hasta(A, hoy + 16).await;
    let queda = prueba.mas_meses(hoy + 16, 1).await;
    let mut id = 0xC00;
    for (otro, si_va_antes, si_va_despues) in [
        (Pedido::Usa(3, CODIGO), "sí", "no"),
        (Pedido::Entra(3), "sí", "no"),
        (Pedido::DaCodigo(OTRO_CODIGO), "listo", "sin vendedores"),
        // Ella no está: la agregan desde cero.
        (Pedido::Agrega(OTRO_CODIGO), "listo", "sin vendedores"),
    ] {
        for primero_baja in [true, false] {
            id += 1;
            let que = format!("{otro:?}, primero baja: {primero_baja}");
            prueba.de_nuevo().await;
            let desde_cero = matches!(otro, Pedido::Agrega(_));
            if desde_cero {
                prueba.sin_maria().await;
            }
            let baja = Pedido::Baja(activacion(id, Basico, 1, 3000, queda));
            let (pedidos, deben) = if primero_baja {
                ([baja, otro], ["lista", si_va_despues])
            } else {
                ([otro, baja], [si_va_antes, "lista"])
            };
            assert_eq!(uno_y_otro(&prueba, pedidos).await, deben, "{que}");
            let adentro = format!(
                "SELECT concat_ws(' ', (SELECT count(*) FROM usuarios WHERE {DE_A} AND rol = 'vendedor' AND activo),
                                       (SELECT count(*) FROM sesiones s JOIN usuarios u ON u.id = s.usuario_id
                                         WHERE s.{DE_A} AND u.rol = 'vendedor' AND s.cerrada_en IS NULL),
                                       (SELECT count(*) FROM codigos_de_pin WHERE {DE_A}))"
            );
            assert_eq!(prueba.texto(&adentro).await, "0 0 0", "{que}");
            deshecha(&prueba.base, A, id).await;
            if desde_cero {
                prueba.sin_maria().await;
                prueba.sembrar_persona(A, MARIA, DE_MARIA, "vendedor").await;
            }
        }
    }
}

// --- Dar acceso, dos veces a la vez ---

/// El dueño toca «Agregar» ocho veces: queda una sola, se creó una vez, y sirve uno solo de los códigos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_ocho_veces_a_la_vez_agregan_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let pedidos = (1..=8).map(|n| Pedido::Agrega([n; 32])).collect();
    let salen = a_la_vez(&prueba, A, pedidos, hacer).await;
    assert_eq!(salen, ["listo"; 8]);
    let guardada = ["a2|María|900000002|t|f|f"];
    assert_eq!(prueba.vendedores_guardados(A).await, guardada);
    let mut sirven = 0;
    for n in 1..=8 {
        let sirve = prueba.base.codigo_de_pin_sirve(A, MARIA, &[n; 32]).await;
        sirven += u32::from(sirve.unwrap());
    }
    assert_eq!(sirven, 1);
    let creadas = "SELECT string_agg(accion || ' ' || cuantas, ', ' ORDER BY accion)
                     FROM (SELECT accion, count(*) AS cuantas FROM bitacora GROUP BY 1) AS b";
    assert_eq!(
        prueba.texto(creadas).await,
        "vendedor_con_codigo 7, vendedor_creado 1"
    );
}

/// El dueño cambia su PIN mientras un pedido con el de antes espera el candado: ese ya no da acceso ni otro
/// código, y no cambia nada de María. Si el pedido había entrado antes, vale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_pin_cambia_mientras_el_pedido_espera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let codigos = "SELECT encode(substr(huella, 1, 1), 'hex') FROM codigos_de_pin";
    for pide in [Pedido::Agrega(OTRO_CODIGO), Pedido::DaCodigo(OTRO_CODIGO)] {
        prueba.de_nuevo().await;
        let salen = uno_y_otro(&prueba, [Pedido::CambiaElDelDueno, pide]).await;
        assert_eq!(salen, ["sí", "cambió el PIN"], "{pide:?}");
        assert_eq!(prueba.textos(codigos).await, ["c0"], "{pide:?}");
        assert_eq!(prueba.como_esta_maria().await, "t|1|t", "{pide:?}");
        let anotado = prueba.anotado_en(A).await;
        assert_eq!(anotado.last().unwrap(), "a1|0d|pin_cambiado|-", "{pide:?}");

        prueba.de_nuevo().await;
        let salen = uno_y_otro(&prueba, [pide, Pedido::CambiaElDelDueno]).await;
        assert_eq!(salen, ["listo", "sí"], "{pide:?}");
        assert_eq!(prueba.textos(codigos).await, ["c1"], "{pide:?}");
    }
}

/// Con nueve, seis a la vez y distintos: entra uno. El tope se mira con el candado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_con_nueve_seis_a_la_vez_y_entra_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    for n in 0..8_u32 {
        let (id, numero) = (Uuid::from_u128(0xE00 + u128::from(n)), 910_000_000 + n);
        prueba
            .sembrar_sin_pin(A, id, "Otro", &numero.to_string())
            .await;
    }
    let salen = a_la_vez(&prueba, A, (1..=6_u32).collect(), |base, n| async move {
        let (id, numero) = (Uuid::from_u128(0xF00 + u128::from(n)), 920_000_000 + n);
        let numero = numero.to_string();
        let sale = intentar_agregar(&base, PIDE_A, id, "Nuevo", &numero, &CODIGO).await;
        sale.map_or_else(|e| motivo(&e), |sale| con_codigo(&sale).to_owned())
    })
    .await;
    let entran = salen.iter().filter(|sale| *sale == "listo").count();
    let no = salen.iter().filter(|sale| *sale == "lleno").count();
    assert_eq!((entran, no), (1, 5), "{salen:?}");
    let activos =
        format!("SELECT count(*)::text FROM usuarios WHERE {DE_A} AND rol = 'vendedor' AND activo");
    assert_eq!(prueba.texto(&activos).await, "10");
}

/// Con cuatro celulares abiertos, dos vendedores usan su código a la vez en otros dos: entra uno, y el que
/// no entró conserva el suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_dos_codigos_a_la_vez_y_un_solo_lugar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let jose = Quien {
        usuario: Uuid::from_u128(0xA3),
        ..QUIEN_A
    };
    prueba
        .sembrar_sin_pin(A, jose.usuario, "José", "900000003")
        .await;
    for n in 1..=3 {
        prueba
            .abrir_a_mano(en(QUIEN_A, n), n, None, DIA, HORA)
            .await;
    }
    for quien in [COMO_MARIA, jose] {
        prueba.sembrar_codigo(quien, &CODIGO, "1 hour").await;
    }
    let pedidos = vec![(COMO_MARIA, 6), (jose, 7)];
    let salen = a_la_vez(&prueba, A, pedidos, |base, (quien, n)| async move {
        let con_sesion = [n; 32];
        let con = restablecer(en(quien, n), &CODIGO, PIN_HASH, &con_sesion);
        base.crear_pin_con_codigo(con).await.unwrap()
    })
    .await;
    let entran = salen
        .iter()
        .filter(|s| matches!(s, Restablecido::Listo { .. }));
    assert_eq!(entran.count(), 1, "{salen:?}");
    assert!(salen.contains(&Restablecido::Llena), "{salen:?}");
    assert_eq!(prueba.codigos_guardados().await.len(), 1);
    assert_eq!(prueba.celulares_sin_cerrar().await.len(), 5);
}

// --- CA-3: el mismo número en dos bodegas ---

/// Dos dueños agregan a la misma persona mientras ella se registra: uno solo se queda con el número, y a
/// los otros se les dice que ya tiene cuenta. Treinta rondas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_el_mismo_numero_en_tres_lados_queda_en_uno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let nueva = Uuid::from_u128(0xC);
    // La mitad de las rondas, alguien lo tenía ocupado sin haber usado su código.
    let cuarta = Uuid::from_u128(0xF);
    prueba
        .sql(&format!(
            "INSERT INTO bodegas (id, nombre) VALUES ('{cuarta}', 'Bodega inventada F')"
        ))
        .await;
    for ronda in 0..30 {
        prueba
            .sql(&format!(
                "DELETE FROM bodegas WHERE id = '{nueva}'; DELETE FROM usuarios WHERE rol = 'vendedor'"
            ))
            .await;
        if ronda % 2 == 0 {
            let id = Uuid::from_u128(0xF2);
            prueba.sembrar_sin_pin(cuarta, id, "Rosa", DE_MARIA).await;
        }
        let salida = Arc::new(Barrier::new(3));
        let mut tareas = JoinSet::new();
        for (puesto, pide) in [Some(PIDE_A), Some(PIDE_B), None].into_iter().enumerate() {
            let (base, salida) = (prueba.base.clone(), Arc::clone(&salida));
            tareas.spawn(async move {
                salida.wait().await;
                let sale = if let Some(pide) = pide {
                    let id = Uuid::from_u128(0xB00 + puesto as u128);
                    let sale = intentar_agregar(&base, pide, id, "María", DE_MARIA, &CODIGO).await;
                    sale.map(|sale| con_codigo(&sale))
                } else {
                    let sale = alta(&base, nueva, "Bodega de María", DE_MARIA, [0xC; 32]).await;
                    sale.map(|sale| match sale {
                        ResultadoAlta::Creada => "listo",
                        ResultadoAlta::YaExiste => "número ajeno",
                    })
                };
                (puesto, sale.map_or_else(|e| motivo(&e), str::to_owned))
            });
        }
        let mut salen = tareas.join_all().await;
        salen.sort();
        let entran: Vec<usize> = salen
            .iter()
            .filter(|(_, sale)| sale == "listo")
            .map(|(puesto, _)| *puesto)
            .collect();
        assert_eq!(entran.len(), 1, "ronda {ronda}: {salen:?}");
        let ajenos = salen.iter().filter(|(_, sale)| sale == "número ajeno");
        assert_eq!(ajenos.count(), 2, "ronda {ronda}: {salen:?}");
        let quien = ["a", "b", "c"][entran[0]];
        assert_eq!(prueba.quien_tiene(DE_MARIA).await, [quien], "ronda {ronda}");
    }
}

/// El dueño de B le da otro código a María, que dejó vencer el suyo, justo cuando A la agrega. Uno de los
/// dos la tiene, y al otro se le dice que ya tiene cuenta. Cincuenta rondas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dar_un_codigo_mientras_otro_ocupa_el_numero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let en_b = Uuid::from_u128(0xB2);
    let en_b_quien = Quien {
        usuario: en_b,
        ..QUIEN_B
    };
    for ronda in 0..50 {
        prueba
            .sql("DELETE FROM usuarios WHERE rol = 'vendedor'")
            .await;
        prueba.sembrar_sin_pin(B, en_b, "María", DE_MARIA).await;
        prueba
            .sembrar_codigo(en_b_quien, &OTRO_CODIGO, "25 hours")
            .await;
        let salida = Barrier::new(2);
        let base = &prueba.base;
        let (agrega, da) = tokio::join!(
            async {
                salida.wait().await;
                intentar_agregar(base, PIDE_A, MARIA, "María", DE_MARIA, &CODIGO).await
            },
            async {
                salida.wait().await;
                base.dar_codigo(PIDE_B.con_su_pin(PIN_HASH), en_b, &CODIGO)
                    .await
            }
        );
        let salen = [agrega, da]
            .map(|sale| sale.map_or_else(|e| motivo(&e), |sale| con_codigo(&sale).to_owned()));
        let quien = match salen.each_ref().map(String::as_str) {
            ["listo", "número ajeno"] => "a",
            ["número ajeno", "listo"] => "b",
            _ => panic!("ronda {ronda}: {salen:?}"),
        };
        assert_eq!(prueba.quien_tiene(DE_MARIA).await, [quien], "ronda {ronda}");
        // El código que se mostró sirve, y el otro no quedó.
        assert_eq!(prueba.codigos_vivos().await, [quien], "ronda {ronda}");
    }
}

impl Prueba {
    /// De qué bodega es cada código que todavía sirve a alguien.
    async fn codigos_vivos(&self) -> Vec<String> {
        self.textos(
            "SELECT right(c.bodega_id::text, 1) FROM codigos_de_pin c
               JOIN usuarios u ON u.bodega_id = c.bodega_id AND u.id = c.usuario_id AND u.activo
              WHERE c.creado_en > now() - interval '24 hours' ORDER BY 1",
        )
        .await
    }
}

/// Soltar un número de otra bodega no espera su candado: mientras en B alguien guarda, en A se agrega y
/// alguien se registra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_soltar_un_numero_no_espera_a_la_otra_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (id, nombre, numero) in [(0xB2, "María", DE_MARIA), (0xB3, "José", "900000003")] {
        prueba
            .sembrar_sin_pin(B, Uuid::from_u128(id), nombre, numero)
            .await;
    }
    let mut candado = prueba.directa("mb_migra").await;
    let tomar = format!("BEGIN; SELECT id FROM bodegas WHERE id = '{B}' FOR NO KEY UPDATE");
    sqlx::raw_sql(AssertSqlSafe(tomar))
        .execute(&mut candado)
        .await
        .unwrap();
    // El plazo es solo para que la prueba no se quede colgada: si esperara, no terminaría nunca.
    let plazo = Duration::from_secs(60);
    let base = &prueba.base;
    let agrega = intentar_agregar(base, PIDE_A, MARIA, "María", DE_MARIA, &CODIGO);
    let agrega = tokio::time::timeout(plazo, agrega).await;
    listo(agrega.expect("esperó a la otra bodega").unwrap());
    let nueva = Uuid::from_u128(0xC);
    let registra = alta(base, nueva, "Bodega de José", "900000003", [0xC; 32]);
    let registra = tokio::time::timeout(plazo, registra).await;
    let registra = registra.expect("esperó a la otra bodega").unwrap();
    assert_eq!(registra, ResultadoAlta::Creada);
    sqlx::raw_sql("COMMIT").execute(&mut candado).await.unwrap();
}

// --- El candado ---

/// Agregar, dar un código, quitar y «Salir» esperan el candado de la bodega antes de tocar nada: quien lo
/// tiene todavía puede tomar cualquier otra fila, y así no se traban.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_los_cuatro_toman_primero_el_candado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let mut mal = Vec::new();
    for (pedido, debe) in [
        (Pedido::Agrega(OTRO_CODIGO), "listo"),
        (Pedido::DaCodigo(OTRO_CODIGO), "listo"),
        (Pedido::Sale, "sí"),
        (Pedido::Quita, "listo"),
    ] {
        prueba.de_nuevo().await;
        let mut candado = prueba.directa("mb_migra").await;
        let tomar = format!("BEGIN; SELECT id FROM bodegas WHERE id = '{A}' FOR NO KEY UPDATE");
        sqlx::raw_sql(AssertSqlSafe(tomar))
            .execute(&mut candado)
            .await
            .unwrap();
        let tarea = tokio::spawn(hacer(prueba.base.clone(), pedido));
        prueba.hasta_que_espere(&tarea, 1).await;
        let libres = format!(
            "SELECT id FROM usuarios WHERE {DE_A} FOR UPDATE NOWAIT;
             SELECT id FROM sesiones WHERE {DE_A} FOR UPDATE NOWAIT;
             SELECT huella FROM codigos_de_pin WHERE {DE_A} FOR UPDATE NOWAIT"
        );
        let libres = sqlx::raw_sql(AssertSqlSafe(libres))
            .execute(&mut candado)
            .await;
        let espero = !tarea.is_finished() && libres.is_ok();
        // Con un error adentro, `COMMIT` deshace: igual suelta todo.
        sqlx::raw_sql("COMMIT").execute(&mut candado).await.unwrap();
        let sale = tarea.await.unwrap();
        if !espero || sale != debe {
            mal.push(format!("{pedido:?}: {sale}, esperó: {espero}"));
        }
    }
    assert_eq!(mal, Vec::<String>::new());
}

/// Descartar una sesión cierra su fila sin el candado y después la anota, y anotar toma la fila de la
/// persona para que nadie la borre. Quien toca a la persona no puede esperar esa fila: tendría que soltarse
/// una sesión que él mismo necesita, y se trabarían.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_ninguno_espera_a_quien_solo_anota(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let hoy = prueba.hoy_en_lima().await;
    prueba.prueba_hasta(A, hoy + 16).await;
    let queda = prueba.mas_meses(hoy + 16, 1).await;
    let plazo = Duration::from_secs(60);
    for (pedido, debe) in [
        (Pedido::Agrega(OTRO_CODIGO), "listo"),
        (Pedido::DaCodigo(OTRO_CODIGO), "listo"),
        (Pedido::Quita, "listo"),
        (
            Pedido::Baja(activacion(0xC1, Basico, 1, 3000, queda)),
            "lista",
        ),
    ] {
        prueba.de_nuevo().await;
        let mut anotando = prueba.directa("mb_migra").await;
        let tomar = format!("BEGIN; SELECT id FROM usuarios WHERE {DE_A} FOR KEY SHARE");
        sqlx::raw_sql(AssertSqlSafe(tomar))
            .execute(&mut anotando)
            .await
            .unwrap();
        let sale = tokio::time::timeout(plazo, hacer(prueba.base.clone(), pedido)).await;
        assert_eq!(sale.as_deref(), Ok(debe), "{pedido:?}");
        sqlx::raw_sql("COMMIT")
            .execute(&mut anotando)
            .await
            .unwrap();
    }
}

/// Todo a la vez, cuarenta rondas: nada se traba, y al final lo de María es coherente: sin acceso no tiene
/// ni sesión ni código, y con acceso, ninguna sesión que la hubiera sobrevivido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_todo_a_la_vez_no_se_traba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = prueba.base_ancha(4);
    let maria = en(COMO_MARIA, EL_DE_MARIA);
    for ronda in 0..40_u128 {
        prueba.de_nuevo().await;
        let mut pedidos = vec![
            Pedido::Quita,
            Pedido::Sale,
            Pedido::Usa(3, CODIGO),
            Pedido::Entra(4),
            Pedido::CambiaPin,
            Pedido::Descarta,
            Pedido::Cierra,
            Pedido::Guarda(maria, Puede::Cualquiera, 0x2000 + ronda),
        ];
        if ronda % 2 == 1 {
            pedidos.push(Pedido::DaCodigo(OTRO_CODIGO));
        }
        let vueltas = ronda as usize % pedidos.len();
        pedidos.rotate_left(vueltas);
        let salen = sueltos(&base, pedidos).await;
        let conocidas = ["listo", "sí", "no", "retirada", "sin acceso"];
        let raras = salen.iter().filter(|s| !conocidas.contains(&s.as_str()));
        assert_eq!(raras.count(), 0, "ronda {ronda}: {salen:?}");
        let queda = prueba.como_esta_maria().await;
        if ronda % 2 == 0 {
            assert_eq!(queda, "f|0|f", "ronda {ronda}: {salen:?}");
        } else {
            assert!(queda.starts_with("t|") || queda == "f|0|f", "{queda}");
        }
        // Las que la quitaron no sirven más, aunque después le hayan dado otro código.
        let revivida =
            format!("usuario_id = '{MARIA}' AND apartada_en IS NOT NULL AND cerrada_en IS NULL");
        assert_eq!(prueba.sesiones(&revivida).await.len(), 0, "ronda {ronda}");
    }
    quitado(quitar(&prueba.base, PIDE_A, MARIA).await);
}
