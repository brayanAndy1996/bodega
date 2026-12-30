//! Usar un código mientras pasa otra cosa, contra PostgreSQL (spec 021, CA-2, CA-3 y CA-10). Un error de
//! la base, como un interbloqueo, hace fallar la prueba: el servidor lo convertiría en un 503.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA};
use comun::codigos::{
    CODIGO, OTRO_CODIGO, VENDEDOR, cerrando, cuando_se_creo, en, que_paso_al_liberar, restablecer,
};
use comun::panel::{EJEMPLO, desde};
use comun::{A, HUELLA_A, PIN_HASH, Prueba, QUIEN_A, a_la_vez, en_ese_orden, preparar};
use datos::{
    Apertura, Base, CodigoCreado, Entrada, Huella, NuevoPin, Restablecer, Restablecido, motivo,
};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use tokio::task::JoinSet;

const DE_A: &str = "bodega_id = '00000000-0000-0000-0000-00000000000a'";

/// Lo que se hace a la vez en A. El número es la huella de la sesión que se abre, y el PIN nuevo lo
/// lleva en su nombre.
#[derive(Clone, Copy, Debug)]
enum Pedido {
    Usa(u8, Huella),
    Crea(Huella),
    /// El dueño, con el PIN del principio.
    Entra(u8),
    EntraCerrando(u8),
    /// Desde la sesión de siempre.
    CambiaPin(u8),
    Libera,
}

/// Lo que respondió, en una palabra. El error dice su código de PostgreSQL: `40P01` es un interbloqueo.
async fn hacer(base: Base, pedido: Pedido) -> String {
    let si_o_no = |hecho: bool| if hecho { "sí" } else { "no" };
    let sale = match pedido {
        Pedido::Usa(n, codigo) => {
            let (pin, sesion) = (format!("pin-{n}"), [n; 32]);
            let con = restablecer(en(QUIEN_A, n), &codigo, &pin, &sesion);
            let usado = base.crear_pin_con_codigo(con).await;
            usado.map(|creado| si_o_no(cuando_se_creo(creado).is_some()))
        }
        Pedido::Crea(huella) => {
            let creado = base
                .guardar_codigo_de_pin(desde(EJEMPLO), A, |_| huella)
                .await;
            creado.map(|creado| match creado {
                CodigoCreado::Guardado { .. } => "sí",
                CodigoCreado::SinDueno => "sin dueño",
                CodigoCreado::NoExiste => "no existe",
            })
        }
        Pedido::Entra(n) | Pedido::EntraCerrando(n) => {
            let huella = [n; 32];
            let entrada = Entrada {
                cerrar_los_demas: matches!(pedido, Pedido::EntraCerrando(_)),
                ..cerrando(en(QUIEN_A, n), &huella)
            };
            let abierta = base.abrir_sesion(entrada).await;
            abierta.map(|sale| match sale {
                Apertura::Abierta { .. } => "sí",
                Apertura::NoEntra => "no",
                Apertura::Llena(_) => "llena",
            })
        }
        Pedido::CambiaPin(n) => {
            let cambio = NuevoPin {
                quien: QUIEN_A,
                sesion: &HUELLA_A,
                anterior: PIN_HASH,
                nuevo: &format!("pin-{n}"),
            };
            base.cambiar_pin(cambio).await.map(si_o_no)
        }
        Pedido::Libera => {
            let liberada = base.liberar_numero(desde(EJEMPLO), A).await;
            liberada.map(|liberada| que_paso_al_liberar(&liberada))
        }
    };
    sale.map_or_else(|error| motivo(&error), str::to_owned)
}

/// Todos a la vez, sin fila: cada uno llega a la base cuando puede. En el orden en que salieron.
async fn sueltos(base: &Base, pedidos: Vec<Pedido>) -> Vec<String> {
    let mut tareas = JoinSet::new();
    for (puesto, pedido) in pedidos.into_iter().enumerate() {
        let base = base.clone();
        tareas.spawn(async move { (puesto, hacer(base, pedido).await) });
    }
    let mut salen = tareas.join_all().await;
    salen.sort();
    salen.into_iter().map(|(_, sale)| sale).collect()
}

/// Uno detrás de otro, con los dos esperando a la vez el candado de la bodega.
async fn uno_y_otro(prueba: &Prueba, pedidos: [Pedido; 2]) -> [String; 2] {
    let base = prueba.base_del_panel(2);
    en_ese_orden(prueba, A, pedidos, |_, pedido| hacer(base.clone(), pedido)).await
}

impl Prueba {
    /// A como al principio: una sesión de siempre, el PIN de antes y un código de hace una hora.
    async fn de_nuevo(&self) {
        self.sql(&format!(
            "DELETE FROM sesiones WHERE {DE_A};
             DELETE FROM codigos_de_pin;
             UPDATE usuarios SET pin_hash = '{PIN_HASH}', activo = true WHERE {DE_A};
             ALTER TABLE bitacora DISABLE TRIGGER USER; DELETE FROM bitacora;
             ALTER TABLE bitacora ENABLE TRIGGER USER"
        ))
        .await;
        self.abrir_a_mano(QUIEN_A, 0xA, None, DIA, HORA).await;
        self.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    }

    /// Las sesiones de A que sirven para algo: abiertas o conocidas.
    async fn vivas(&self) -> Vec<String> {
        self.sesiones(&format!("{DE_A} AND (cerrada_en IS NULL OR conocido)"))
            .await
    }

    async fn sirve(&self, codigo: &Huella) -> bool {
        let sirve = self
            .base
            .codigo_de_pin_sirve(A, QUIEN_A.usuario, codigo)
            .await;
        sirve.unwrap()
    }
}

// --- Una sola vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_veinte_usos_a_la_vez_entra_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = prueba.base_del_panel(20);
    for ronda in 0..10 {
        prueba.de_nuevo().await;
        let pedidos: Vec<_> = (0x20..0x34).map(|n| Pedido::Usa(n, CODIGO)).collect();
        // La mitad de las rondas, todos en la fila; la otra mitad, como caigan.
        let salen = if ronda % 2 == 0 {
            a_la_vez(&prueba, A, pedidos, |_, pedido| hacer(base.clone(), pedido)).await
        } else {
            sueltos(&base, pedidos).await
        };
        assert_eq!(salen.len(), 20);
        let ganan: Vec<usize> = (0..20).filter(|n| salen[*n] == "sí").collect();
        assert_eq!(ganan.len(), 1, "ronda {ronda}: {salen:?}");
        let pierden = salen.iter().filter(|sale| *sale == "no").count();
        assert_eq!(pierden, 19, "ronda {ronda}: {salen:?}");
        // El PIN, la sesión y la fila son los del que entró.
        let gana = 0x20 + ganan[0];
        assert_eq!(prueba.hash_de(QUIEN_A).await, format!("pin-{gana}"));
        assert_eq!(prueba.vivas().await, [format!("{gana:02x}")]);
        assert_eq!(prueba.anotado_en(A).await.len(), 1, "ronda {ronda}");
        assert_eq!(prueba.codigos_guardados().await, Vec::<String>::new());
    }
}

/// El administrador toca «Crear código» muchas veces: queda uno, y es uno de los que se mostraron.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_ocho_codigos_creados_a_la_vez_dejan_uno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = prueba.base_del_panel(8);
    for ronda in 0..20 {
        prueba.de_nuevo().await;
        if ronda % 2 == 0 {
            prueba.sql("DELETE FROM codigos_de_pin").await;
        }
        let pedidos = (1..=8).map(|n| Pedido::Crea([n; 32])).collect();
        let salen = sueltos(&base, pedidos).await;
        assert_eq!(salen, ["sí"; 8], "ronda {ronda}");
        assert_eq!(prueba.codigos_guardados().await.len(), 1);
        let mut sirven = 0;
        for n in 1..=8 {
            sirven += u32::from(prueba.sirve(&[n; 32]).await);
        }
        assert_eq!(sirven, 1, "ronda {ronda}");
        assert!(!prueba.sirve(&CODIGO).await, "ronda {ronda}");
    }
    let filas = "SELECT count(*)::text FROM bitacora_admin WHERE accion = 'codigo_de_pin_creado'";
    assert_eq!(prueba.texto(filas).await, "160");
}

/// Se usa el de antes mientras se crea otro: entre o no, el que se acaba de mostrar sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_usar_el_de_antes_mientras_se_crea_otro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    for ronda in 0..50 {
        prueba.de_nuevo().await;
        let mut pedidos = vec![Pedido::Usa(0x20, CODIGO), Pedido::Crea(OTRO_CODIGO)];
        pedidos.rotate_left(ronda % 2);
        let mut salen = sueltos(&prueba.base, pedidos).await;
        salen.rotate_left(ronda % 2);
        assert_eq!(salen[1], "sí", "ronda {ronda}: {salen:?}");
        assert!(prueba.sirve(&OTRO_CODIGO).await, "ronda {ronda}: {salen:?}");
        assert!(!prueba.sirve(&CODIGO).await, "ronda {ronda}");
        let (pin, viva) = match salen[0].as_str() {
            "sí" => ("pin-32", "20"),
            "no" => (PIN_HASH, "0a"),
            otro => panic!("ronda {ronda}: {otro}"),
        };
        assert_eq!(prueba.hash_de(QUIEN_A).await, pin, "ronda {ronda}");
        assert_eq!(prueba.vivas().await, [viva], "ronda {ronda}");
    }
}

// --- Con el PIN de antes ---

/// Quien entra o cambia el PIN con el de antes no queda adentro, llegue antes o después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_el_pin_de_antes_nadie_queda_adentro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let usa = Pedido::Usa(0x20, CODIGO);
    for otro in [
        Pedido::Entra(3),
        Pedido::EntraCerrando(3),
        Pedido::CambiaPin(3),
    ] {
        prueba.de_nuevo().await;
        let salen = uno_y_otro(&prueba, [otro, usa]).await;
        assert_eq!(salen, ["sí", "sí"], "{otro:?} antes");
        assert_eq!(prueba.hash_de(QUIEN_A).await, "pin-32", "{otro:?} antes");
        assert_eq!(prueba.vivas().await, ["20"], "{otro:?} antes");

        prueba.de_nuevo().await;
        let salen = uno_y_otro(&prueba, [usa, otro]).await;
        assert_eq!(salen, ["sí", "no"], "{otro:?} después");
        assert_eq!(prueba.hash_de(QUIEN_A).await, "pin-32", "{otro:?} después");
        assert_eq!(prueba.vivas().await, ["20"], "{otro:?} después");
    }
}

/// Un ladrón insiste con el PIN de antes mientras el dueño usa su código. Cincuenta rondas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_cincuenta_rondas_con_el_pin_de_antes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    for ronda in 0..50 {
        prueba.de_nuevo().await;
        let mut pedidos = vec![
            Pedido::Usa(0x20, CODIGO),
            Pedido::Entra(3),
            Pedido::EntraCerrando(4),
            Pedido::CambiaPin(5),
            Pedido::Entra(6),
        ];
        let vueltas = ronda % 5;
        pedidos.rotate_left(vueltas);
        let mut salen = sueltos(&prueba.base, pedidos).await;
        salen.rotate_right(vueltas);
        assert_eq!(salen[0], "sí", "ronda {ronda}: {salen:?}");
        let raras = salen.iter().filter(|s| *s != "sí" && *s != "no");
        assert_eq!(raras.count(), 0, "ronda {ronda}: {salen:?}");
        assert_eq!(prueba.hash_de(QUIEN_A).await, "pin-32", "ronda {ronda}");
        assert_eq!(prueba.vivas().await, ["20"], "ronda {ronda}: {salen:?}");
    }
}

// --- Mientras se libera ---

/// Nadie queda adentro de una bodega liberada, llegue antes o después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_liberar_mientras_se_entra_o_se_usa_un_codigo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    for otro in [
        Pedido::Usa(0x20, CODIGO),
        Pedido::Entra(3),
        Pedido::EntraCerrando(3),
        Pedido::CambiaPin(3),
    ] {
        for libera_antes in [false, true] {
            let que = format!("{otro:?}, liberada antes: {libera_antes}");
            prueba.de_nuevo().await;
            let (pedidos, deben) = if libera_antes {
                ([Pedido::Libera, otro], ["lista", "no"])
            } else {
                ([otro, Pedido::Libera], ["sí", "lista"])
            };
            assert_eq!(uno_y_otro(&prueba, pedidos).await, deben, "{que}");
            let abiertas = format!("{DE_A} AND cerrada_en IS NULL");
            assert_eq!(prueba.sesiones(&abiertas).await.len(), 0, "{que}");
            let activos = format!("SELECT count(*)::text FROM usuarios WHERE {DE_A} AND activo");
            assert_eq!(prueba.texto(&activos).await, "0", "{que}");
        }
    }
}

/// Un código que se crea mientras se libera no abre la bodega, haya quedado guardado o no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_un_codigo_creado_mientras_se_libera_no_sirve(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    for ronda in 0..50 {
        prueba.de_nuevo().await;
        let mut pedidos = vec![Pedido::Libera, Pedido::Crea(OTRO_CODIGO)];
        pedidos.rotate_left(ronda % 2);
        let mut salen = sueltos(&prueba.base, pedidos).await;
        salen.rotate_left(ronda % 2);
        assert_eq!(salen[0], "lista", "ronda {ronda}: {salen:?}");
        assert!(
            ["sí", "sin dueño"].contains(&salen[1].as_str()),
            "ronda {ronda}: {salen:?}"
        );
        for codigo in [CODIGO, OTRO_CODIGO] {
            let sale = hacer(prueba.base.clone(), Pedido::Usa(0x20, codigo)).await;
            assert_eq!(sale, "no", "ronda {ronda}: {salen:?}");
        }
    }
}

// --- El candado ---

/// Usar un código, liberar y entrar cerrando los demás esperan el candado de la bodega antes de tocar
/// nada: quien lo tiene todavía puede tomar cualquier otra fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_los_tres_toman_primero_el_candado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let mut no_esperaron = Vec::new();
    for (pedido, debe) in [
        (Pedido::Usa(0x20, CODIGO), "sí"),
        (Pedido::EntraCerrando(3), "sí"),
        (Pedido::Libera, "lista"),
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
        candado.close().await.unwrap();
        let sale = tarea.await.unwrap();
        if !espero || sale != debe {
            no_esperaron.push(format!("{pedido:?}: {sale}"));
        }
    }
    assert_eq!(no_esperaron, Vec::<String>::new());
}

/// Los topes se toman por orden de clave, como al contar un intento: si no, los dos se traban.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_usar_un_codigo_no_se_traba_con_un_intento(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.de_nuevo().await;
    // La de clave mayor, primero: así está en la tabla.
    prueba
        .sql(
            "INSERT INTO intentos_ingreso (clave, fallos) VALUES (decode(repeat('72', 32), 'hex'), '{}');
             INSERT INTO intentos_ingreso (clave, fallos) VALUES (decode(repeat('71', 32), 'hex'), '{}')",
        )
        .await;
    let tomar = |clave: &str| {
        AssertSqlSafe(format!(
            "SELECT clave FROM intentos_ingreso
              WHERE clave = decode(repeat('{clave}', 32), 'hex') FOR UPDATE"
        ))
    };
    // Como `contar_intento` con los dos: la menor y, después, la mayor.
    let mut contando = prueba.directa("mb_plataforma").await;
    let mut tx = contando.begin().await.unwrap();
    sqlx::raw_sql(tomar("71")).execute(&mut *tx).await.unwrap();
    let base = prueba.base.clone();
    let usa = tokio::spawn(async move {
        let con = Restablecer {
            topes: &[[0x72; 32], [0x71; 32]],
            ..restablecer(en(QUIEN_A, 6), &CODIGO, "pin-6", &[6; 32])
        };
        base.crear_pin_con_codigo(con).await.map_err(|e| motivo(&e))
    });
    // Lo detiene `contando`, que entra como el servidor.
    prueba.hasta_que_espere_a("mb_plataforma", &usa, 1).await;
    assert!(!usa.is_finished(), "no esperó la fila del tope");
    let segunda = sqlx::raw_sql(tomar("72")).execute(&mut *tx).await;
    assert!(segunda.is_ok(), "se trabó: {segunda:?}");
    tx.commit().await.unwrap();
    let usado = usa.await.unwrap();
    assert!(matches!(usado, Ok(Restablecido::Listo { .. })), "{usado:?}");
}

/// Mientras se usa un código, el vendedor de otra bodega y el panel siguen: el candado es de una sola.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_candado_es_de_una_sola_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.de_nuevo().await;
    let mut candado = prueba.directa("mb_migra").await;
    let tomar = format!("BEGIN; SELECT id FROM bodegas WHERE id <> '{A}' FOR UPDATE");
    sqlx::raw_sql(AssertSqlSafe(tomar))
        .execute(&mut candado)
        .await
        .unwrap();
    prueba
        .abrir_a_mano(en(VENDEDOR, 1), 1, None, DIA, HORA)
        .await;
    let plazo = std::time::Duration::from_secs(10);
    for (pedido, debe) in [
        (Pedido::EntraCerrando(3), "sí"),
        (Pedido::Usa(0x20, CODIGO), "sí"),
        (Pedido::Libera, "lista"),
    ] {
        let sale = tokio::time::timeout(plazo, hacer(prueba.base.clone(), pedido)).await;
        assert_eq!(sale.as_deref(), Ok(debe), "{pedido:?}");
    }
    candado.close().await.unwrap();
}
