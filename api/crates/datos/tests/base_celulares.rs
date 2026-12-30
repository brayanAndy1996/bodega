//! El tope de celulares, la lista del dueño, cerrar uno y por qué se cerró, contra PostgreSQL (spec
//! 013, CA-1, CA-3 a CA-7, CA-9 a CA-12 y CA-14). Los valores salen de `contrato/valores.md`. Lo que
//! pasa a la vez está en `base_celulares_carreras.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO, modelo};
use comun::panel::poner_plan;
use comun::{
    A, B, CELULAR_A, DISPOSITIVO, DUENO_A, DUENO_B, HUELLA_A, HUELLA_B, PIN_HASH, PIN_NUEVO,
    Prueba, QUIEN_A, QUIEN_B, celular, preparar,
};
use datos::{
    Abiertos, Alta, Apertura, CelularAbierto, Cerrado, Cierre, Entrada, Huella, NuevoPin, Quien,
    ResultadoAlta,
};
use dominio::acceso::NombreBodega;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const VENDEDOR: Uuid = Uuid::from_u128(0xA2);
const CELULAR_VENDEDOR: &str = "900480319";

/// El dueño de A desde el celular `n`.
fn dueno(n: u8) -> Quien {
    Quien {
        dispositivo: Uuid::from_u128(0xD0 + u128::from(n)),
        ..QUIEN_A
    }
}

/// El vendedor de A desde el celular `n`.
fn vendedor(n: u8) -> Quien {
    Quien {
        usuario: VENDEDOR,
        ..dueno(n)
    }
}

impl Prueba {
    /// Con el PIN correcto y la huella `[n; 32]`.
    async fn entra(&self, quien: Quien, n: u8, cerrar: Option<Uuid>) -> Apertura {
        let entrada = Entrada {
            quien,
            pin_hash: PIN_HASH,
            huella: &[n; 32],
            modelo: None,
            cerrar,
            cerrar_los_demas: false,
        };
        self.base.abrir_sesion(entrada).await.unwrap()
    }

    /// La lista del dueño de A desde la sesión `huella`.
    async fn lista(&self, huella: &Huella) -> Abiertos {
        self.base.celulares(QUIEN_A, huella).await.unwrap()
    }

    async fn cierra(&self, huella: &Huella, cual: Uuid) -> Cerrado {
        let cerrado = self.base.cerrar_celular(QUIEN_A, huella, cual).await;
        cerrado.unwrap()
    }

    async fn por_que(&self, n: u8) -> Option<Cierre> {
        self.base.por_que_se_cerro(&[n; 32]).await.unwrap()
    }

    async fn sirve(&self, n: u8) -> bool {
        self.base.sesion(&[n; 32]).await.unwrap().is_some()
    }

    /// Las bodegas A y B, y un vendedor en A.
    async fn con_vendedor(&self) {
        self.sembrar().await;
        self.sembrar_persona(A, VENDEDOR, CELULAR_VENDEDOR, "vendedor")
            .await;
        self.con_nombre(VENDEDOR, "María").await;
    }

    /// Lo mismo, y cinco celulares abiertos en A: el de siempre, con `HUELLA_A`, y del 1 al 4, usados
    /// hace ese número de horas. El 4 es del vendedor. Devuelve sus identificadores.
    async fn con_cinco(&self) -> [Uuid; 5] {
        self.con_vendedor().await;
        let mut abiertos = [self.sesion_de(&HUELLA_A).await; 5];
        for n in 1..=4_u8 {
            let quien = if n == 4 { vendedor(n) } else { dueno(n) };
            let usado = i64::from(n) * HORA;
            abiertos[usize::from(n)] = self.abrir_a_mano(quien, n, None, 2 * DIA, usado).await;
        }
        abiertos
    }

    async fn plan(&self, plan: &str) {
        self.sql(&poner_plan(plan, None)).await;
    }

    /// La bitácora en el orden en que se escribió: `usuario|dispositivo|acción|objeto`.
    async fn en_orden(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(usuario_id::text, 2), right(dispositivo::text, 2), accion,
                              coalesce(objeto::text, '-')) FROM bitacora ORDER BY en, cmin::text::int",
        )
        .await
    }
}

fn ids(celulares: &[CelularAbierto]) -> Vec<Uuid> {
    celulares.iter().map(|c| c.id).collect()
}

/// Los de un 409.
fn llena(apertura: Apertura) -> Vec<Uuid> {
    match apertura {
        Apertura::Llena(celulares) => {
            assert!(celulares.iter().all(|c| !c.este), "{celulares:?}");
            ids(&celulares)
        }
        otra => panic!("no salió el tope: {otra:?}"),
    }
}

/// Los que quedan al cerrar.
fn quedan(cerrado: Cerrado) -> Vec<Uuid> {
    match cerrado {
        Cerrado::Listo(abiertos) => ids(&abiertos.celulares),
        otro => panic!("no se cerró: {otro:?}"),
    }
}

// --- Entrar con el plan Negocio ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_entran_cinco_y_el_sexto_recibe_la_lista(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    // Con el de siempre, cinco.
    for n in 1..=4 {
        assert_eq!(
            prueba.entra(dueno(n), n, None).await,
            Apertura::Abierta { cerrados: 0 }
        );
    }
    let antes = prueba.foto().await;
    for n in [5, 6] {
        let faltan = llena(prueba.entra(dueno(n), n, None).await);
        // Del último usado al más antiguo: el de siempre fue el primero en entrar.
        let mut esperados = Vec::new();
        for huella in [[4; 32], [3; 32], [2; 32], [1; 32], HUELLA_A] {
            esperados.push(prueba.sesion_de(&huella).await);
        }
        assert_eq!(faltan, esperados);
        assert_eq!(prueba.foto().await, antes);
        assert!(!prueba.sirve(n).await);
    }
    // Volver a entrar desde uno de los cinco, y su sesión de antes sigue.
    assert_eq!(
        prueba.entra(dueno(2), 7, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
    assert!(prueba.sirve(2).await && prueba.sirve(7).await);
    assert_eq!(prueba.lista(&HUELLA_A).await.celulares.len(), 5);
    // Los de B no cuentan para A.
    let de_b = Quien {
        dispositivo: dueno(6).dispositivo,
        ..QUIEN_B
    };
    assert_eq!(
        prueba.entra(de_b, 8, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
}

/// La lista del 409 es la que ve el dueño, con cada dato, y al vendedor no se le dice nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_lista_del_tope_va_solo_al_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_vendedor().await;
    let ahora = prueba.ahora().await;
    let mut esperada = Vec::new();
    for (n, quien, modelo) in [
        (1, dueno(1), Some("Redmi 23053RN02A")),
        (2, vendedor(2), None),
        (3, dueno(3), Some("Motorola moto g54")),
        (4, dueno(4), Some("OPPO A17")),
        (5, vendedor(5), Some("Infinix")),
    ] {
        let hace = i64::from(n) * HORA;
        let (entro, usado) = (ahora - 3 * DIA - hace, ahora - hace);
        esperada.push(CelularAbierto {
            id: prueba.abrir_en(quien, n, modelo, entro, usado).await,
            modelo: modelo.map(str::to_owned),
            entro,
            usado,
            este: false,
            persona: (quien.usuario == VENDEDOR).then(|| "María".to_owned()),
        });
    }
    prueba.base.cerrar_sesion(&HUELLA_A, "salir").await.unwrap();
    let antes = prueba.foto().await;
    let del_dueno = prueba.entra(dueno(6), 6, None).await;
    assert_eq!(del_dueno, Apertura::Llena(esperada));
    let del_vendedor = prueba.entra(vendedor(6), 6, None).await;
    assert_eq!(del_vendedor, Apertura::Llena(vec![]));
    // El PIN y la persona van antes que el tope.
    let con_otro_pin = Entrada {
        quien: dueno(6),
        pin_hash: PIN_NUEVO,
        huella: &[6; 32],
        modelo: None,
        cerrar: None,
        cerrar_los_demas: false,
    };
    let con_otro_pin = prueba.base.abrir_sesion(con_otro_pin).await.unwrap();
    assert_eq!(con_otro_pin, Apertura::NoEntra);
    assert_eq!(prueba.foto().await, antes);
}

// --- Entrar cerrando uno ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_entrar_cerrando_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [de_siempre, uno, dos, tres, cuatro] = prueba.con_cinco().await;
    let abierta = prueba.entra(dueno(6), 6, Some(dos)).await;
    assert_eq!(abierta, Apertura::Abierta { cerrados: 0 });
    assert!(prueba.sirve(6).await);
    assert!(!prueba.sirve(2).await);
    assert_eq!(prueba.por_que(2).await, Some(Cierre::Dueno));
    let nueva = prueba.sesion_de(&[6; 32]).await;
    let ahora = ids(&prueba.lista(&HUELLA_A).await.celulares);
    assert_eq!(ahora, [de_siempre, nueva, uno, tres, cuatro]);
    let anotado = [
        format!("a1|d6|celular_cerrado|{dos}"),
        "a1|d6|ingreso|-".to_owned(),
    ];
    assert_eq!(prueba.en_orden().await, anotado);

    // Se perdió la respuesta: repetirlo entra y no cierra otro.
    let repetida = prueba.entra(dueno(6), 7, Some(dos)).await;
    assert_eq!(repetida, Apertura::Abierta { cerrados: 0 });
    let motivos = [
        "01|-",
        "02|cerrado_por_el_dueno",
        "03|-",
        "04|-",
        "06|-",
        "07|-",
        "0a|-",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.en_orden().await[2..], ["a1|d6|ingreso|-"]);
}

/// Hay lugar de sobra: igual se cierra el que pidió. Y sirve el identificador de antes de que ese
/// celular volviera a entrar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cerrar_al_entrar_es_como_cerrarlo_desde_la_lista(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.con_vendedor().await;
    let vieja = prueba.abrir_a_mano(dueno(1), 1, None, DIA, DIA).await;
    prueba.base.cerrar_sesion(&[1; 32], "salir").await.unwrap();
    prueba.abrir_a_mano(dueno(1), 2, None, HORA, HORA).await;
    prueba.abrir_a_mano(vendedor(1), 3, None, HORA, HORA).await;
    let abierta = prueba.entra(dueno(6), 6, Some(vieja)).await;
    assert_eq!(abierta, Apertura::Abierta { cerrados: 0 });
    let motivos = [
        "01|salir",
        "02|cerrado_por_el_dueno",
        "03|cerrado_por_el_dueno",
        "06|-",
        "0a|-",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    let cierres = prueba.en_orden().await;
    let esperado = format!("a1|d6|celular_cerrado|{vieja}");
    let cierres: Vec<_> = cierres.iter().filter(|f| f.contains("cerrado")).collect();
    assert_eq!(cierres, [&esperado]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ca_14_un_cerrar_que_no_vale_se_pasa_por_alto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let abiertos = prueba.con_cinco().await;
    let cerrado = prueba.abrir_a_mano(dueno(8), 8, None, DIA, DIA).await;
    prueba.base.cerrar_sesion(&[8; 32], "salir").await.unwrap();
    // El celular de la sesión de B tiene el mismo `dispositivo` que uno de A.
    let de_b = prueba.sesion_de(&HUELLA_B).await;
    let antes = prueba.foto().await;
    for (que, cual) in [
        ("de otra bodega", de_b),
        ("que no existe", Uuid::from_u128(0x404)),
        ("ya cerrado", cerrado),
        ("el `dispositivo` y no el `id`", dueno(1).dispositivo),
    ] {
        let faltan = llena(prueba.entra(dueno(6), 6, Some(cual)).await);
        assert_eq!(faltan, abiertos, "{que}");
        assert_eq!(prueba.foto().await, antes, "{que}");
    }
    let del_vendedor = prueba.entra(vendedor(6), 6, Some(abiertos[2])).await;
    assert_eq!(del_vendedor, Apertura::Llena(vec![]));
    assert_eq!(prueba.foto().await, antes);

    // Con lugar, el vendedor entra y tampoco cierra nada.
    let entrada = prueba.entra(vendedor(4), 9, Some(abiertos[2])).await;
    assert_eq!(entrada, Apertura::Abierta { cerrados: 0 });
    assert!(prueba.sirve(2).await);
    assert_eq!(prueba.en_orden().await[1..], ["a2|d4|ingreso|-"]);
}

/// Hoy no puede haber seis; si los hubiera, el dueño no queda afuera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_ca_05_con_seis_abiertos_se_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [de_siempre, uno, dos, tres, cuatro] = prueba.con_cinco().await;
    let cinco = prueba
        .abrir_a_mano(vendedor(5), 5, None, DIA, 5 * HORA)
        .await;
    let seis = [de_siempre, uno, dos, tres, cuatro, cinco];

    // Cualquiera de los seis vuelve a entrar.
    for (n, quien) in [(0x21, dueno(1)), (0x22, vendedor(5))] {
        assert_eq!(
            prueba.entra(quien, n, None).await,
            Apertura::Abierta { cerrados: 0 }
        );
    }
    prueba
        .sql("DELETE FROM sesiones WHERE get_byte(huella, 0) IN (33, 34)")
        .await;
    // Otro, no; pero al dueño le basta elegir uno.
    assert_eq!(llena(prueba.entra(dueno(6), 6, None).await), seis);
    let abierta = prueba.entra(dueno(6), 6, Some(uno)).await;
    assert_eq!(abierta, Apertura::Abierta { cerrados: 0 });
    assert_eq!(prueba.lista(&HUELLA_A).await.celulares.len(), 6);

    // Con cinco otra vez, el tope es el de siempre; con cuatro hay lugar.
    assert_eq!(quedan(prueba.cierra(&HUELLA_A, dos).await).len(), 5);
    assert_eq!(llena(prueba.entra(dueno(7), 7, None).await).len(), 5);
    assert_eq!(quedan(prueba.cierra(&HUELLA_A, tres).await).len(), 4);
    assert_eq!(
        prueba.entra(dueno(7), 7, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
}

/// Pedir que se cierre el mismo celular desde el que se entra no cierra nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cerrar_el_mismo_celular_al_entrar_se_pasa_por_alto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [_, uno, ..] = prueba.con_cinco().await;
    assert_eq!(
        prueba.entra(dueno(1), 6, Some(uno)).await,
        Apertura::Abierta { cerrados: 0 }
    );
    // Su sesión de antes sigue, como si no hubiera pedido nada.
    let motivos = ["01|-", "02|-", "03|-", "04|-", "06|-", "0a|-"];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.en_orden().await, ["a1|d1|ingreso|-"]);
}

// --- Plan Básico, y cambiar de plan ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_en_basico_entrar_cierra_los_demas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_vendedor().await;
    prueba.abrir_a_mano(dueno(1), 1, None, DIA, HORA).await;
    prueba.abrir_a_mano(dueno(2), 2, None, DIA, HORA).await;
    prueba.abrir_a_mano(vendedor(2), 3, None, DIA, HORA).await;
    prueba.base.cerrar_sesion(&[2; 32], "salir").await.unwrap();
    prueba.plan("basico").await;
    let antes = prueba.foto().await;
    // Con un PIN que ya no es, nadie sale.
    let con_otro_pin = Entrada {
        quien: dueno(6),
        pin_hash: PIN_NUEVO,
        huella: &[6; 32],
        modelo: None,
        cerrar: None,
        cerrar_los_demas: false,
    };
    let con_otro_pin = prueba.base.abrir_sesion(con_otro_pin).await.unwrap();
    assert_eq!(con_otro_pin, Apertura::NoEntra);
    assert_eq!(prueba.foto().await, antes);

    // `cerrar` no cuenta: el otro sale por el plan, y sin fila.
    let de_siempre = prueba.sesion_de(&HUELLA_A).await;
    let abierta = prueba.entra(dueno(1), 4, Some(de_siempre)).await;
    assert_eq!(abierta, Apertura::Abierta { cerrados: 0 });
    // Las del propio celular siguen, y lo ya cerrado conserva su motivo.
    let motivos = [
        "01|-",
        "02|salir",
        "03|otro_celular",
        "04|-",
        "0a|otro_celular",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.motivos(B).await, ["0b|-"]);
    assert_eq!(prueba.por_que(0xA).await, Some(Cierre::OtroCelular));
    assert_eq!(prueba.por_que(3).await, Some(Cierre::OtroCelular));
    assert!(!prueba.sirve(0xA).await);
    let anotado = ["a1|d2|salida|-", "a1|d1|ingreso|-"];
    assert_eq!(prueba.en_orden().await, anotado);
    let lista = prueba.lista(&[4; 32]).await;
    assert_eq!((lista.celulares.len(), lista.tope), (1, 1));

    // Un vendedor ya no saca al dueño: en Básico no entra, y no cambia nada (RF-102, spec 023).
    let antes = prueba.foto().await;
    for celular in [5, 1] {
        let entra = prueba.entra(vendedor(celular), 5, None).await;
        assert_eq!(entra, Apertura::NoEntra, "en el {celular}");
        assert_eq!(prueba.foto().await, antes, "en el {celular}");
    }
    let abiertas = "cerrada_en IS NULL AND right(bodega_id::text, 1) = 'a'";
    assert_eq!(prueba.sesiones(abiertas).await, ["01", "04"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_nace_en_negocio_y_el_plan_vale_desde_el_siguiente_ingreso(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let creada = comun::alta(&prueba.base, A, "Bodega inventada", CELULAR_A, HUELLA_A).await;
    assert_eq!(creada.unwrap(), ResultadoAlta::Creada);
    let plan = "SELECT plan FROM bodegas";
    assert_eq!(prueba.texto(plan).await, "negocio");
    let usuario = prueba.texto("SELECT id::text FROM usuarios").await;
    let desde = |n| Quien {
        usuario: usuario.parse().unwrap(),
        ..dueno(n)
    };
    let quien = desde(1);
    let ver = async |huella: Huella| prueba.base.celulares(quien, &huella).await.unwrap();
    let lista = ver(HUELLA_A).await;
    assert_eq!((lista.celulares.len(), lista.tope), (1, 5));
    for n in 1..=4 {
        assert_eq!(
            prueba.entra(desde(n), n, None).await,
            Apertura::Abierta { cerrados: 0 }
        );
    }

    // Cambiarlo no cierra a nadie: salen todos, aunque sean más que el tope.
    prueba.plan("basico").await;
    let lista = ver(HUELLA_A).await;
    assert_eq!((lista.celulares.len(), lista.tope), (5, 1));
    for n in [1, 2, 3, 4, 0xA] {
        assert!(prueba.sirve(n).await, "{n:x}");
    }
    assert_eq!(
        prueba.entra(desde(2), 5, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
    let lista = ver([5; 32]).await;
    assert_eq!((lista.celulares.len(), lista.tope), (1, 1));
    // De vuelta en Negocio, nadie revive y hay lugar para cuatro más.
    prueba.plan("negocio").await;
    for n in [6, 7, 8, 9] {
        assert_eq!(
            prueba.entra(desde(n), n, None).await,
            Apertura::Abierta { cerrados: 0 }
        );
    }
    let lista = ver([5; 32]).await;
    assert_eq!((lista.celulares.len(), lista.tope), (5, 5));
    assert_eq!(llena(prueba.entra(desde(1), 0x11, None).await).len(), 5);
}

/// Un plan que no se conoce es una falla, nunca Negocio, y no cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_plan_que_no_se_conoce_es_una_falla(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [_, uno, ..] = prueba.con_cinco().await;
    prueba
        .sql(
            "ALTER TABLE bodegas DROP CONSTRAINT bodegas_plan_check;
             ALTER TABLE pagos_suscripcion DROP CONSTRAINT pagos_suscripcion_plan_check",
        )
        .await;
    prueba.plan("oro").await;
    let antes = prueba.foto().await;
    let entrada = Entrada {
        quien: dueno(1),
        pin_hash: PIN_HASH,
        huella: &[6; 32],
        modelo: None,
        cerrar: None,
        cerrar_los_demas: false,
    };
    let entrada = prueba.base.abrir_sesion(entrada).await;
    assert!(entrada.is_err(), "entró: {entrada:?}");
    let lista = prueba.base.celulares(QUIEN_A, &HUELLA_A).await;
    assert!(lista.is_err(), "{lista:?}");
    let cierre = prueba.base.cerrar_celular(QUIEN_A, &HUELLA_A, uno).await;
    assert!(cierre.is_err(), "{cierre:?}");
    assert_eq!(prueba.foto().await, antes);
}

// --- La lista ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_la_lista_del_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_vendedor().await;
    prueba.sql("DELETE FROM sesiones").await;
    let ahora = prueba.ahora().await;
    let hace = |tiempo: i64| ahora - tiempo;
    // Este, el que se usó hace más tiempo: igual va primero.
    let este = prueba
        .abrir_en(
            dueno(0),
            0xA,
            Some("Samsung SM-A145M"),
            hace(9 * DIA),
            hace(8 * DIA),
        )
        .await;
    // Tres sesiones de dos personas en un celular: manda la más nueva, que no es la más usada.
    for (n, quien, modelo, entro, usado) in [
        (1, dueno(1), Some("Redmi viejo"), 7 * DIA, HORA),
        (2, vendedor(1), Some("Redmi 23053RN02A"), 2 * DIA, 5 * HORA),
        (3, dueno(1), None, 4 * DIA, 3 * HORA),
    ] {
        prueba
            .abrir_en(quien, n, modelo, hace(entro), hace(usado))
            .await;
    }
    // Usado a la misma hora que ese y entró después: va antes.
    let empatado = prueba
        .abrir_en(vendedor(2), 4, None, hace(DIA), hace(HORA))
        .await;
    // Dos iguales en todo: por identificador.
    let mut iguales = [
        prueba
            .abrir_en(dueno(3), 5, None, hace(3 * DIA), hace(2 * HORA))
            .await,
        prueba
            .abrir_en(dueno(4), 6, None, hace(3 * DIA), hace(2 * HORA))
            .await,
    ];
    iguales.sort();
    // B, con el mismo `dispositivo` que uno de A.
    let de_b = Quien {
        usuario: DUENO_B,
        bodega: B,
        ..dueno(1)
    };
    let en_b = prueba
        .abrir_en(de_b, 7, Some("Infinix"), hace(DIA), hace(MINUTO))
        .await;

    let fila = |id, modelo: Option<&str>, entro, usado| CelularAbierto {
        id,
        modelo: modelo.map(str::to_owned),
        entro: hace(entro),
        usado: hace(usado),
        este: false,
        persona: None,
    };
    let redmi = prueba.sesion_de(&[2; 32]).await;
    let de_a = Abiertos {
        celulares: vec![
            CelularAbierto {
                este: true,
                ..fila(este, Some("Samsung SM-A145M"), 9 * DIA, 8 * DIA)
            },
            CelularAbierto {
                persona: Some("María".to_owned()),
                ..fila(empatado, None, DIA, HORA)
            },
            CelularAbierto {
                persona: Some("María".to_owned()),
                ..fila(redmi, Some("Redmi 23053RN02A"), 2 * DIA, HORA)
            },
            fila(iguales[0], None, 3 * DIA, 2 * HORA),
            fila(iguales[1], None, 3 * DIA, 2 * HORA),
        ],
        tope: 5,
    };
    let antes = prueba.foto().await;
    assert_eq!(prueba.lista(&HUELLA_A).await, de_a);
    let lista_de_b = prueba.base.celulares(de_b, &[7; 32]).await.unwrap();
    let suyo = CelularAbierto {
        este: true,
        ..fila(en_b, Some("Infinix"), DIA, MINUTO)
    };
    assert_eq!(lista_de_b.celulares, [suyo]);
    // Mirar no escribe nada.
    assert_eq!(prueba.foto().await, antes);

    // «Este» es el que pregunta, aunque su sesión no sea la más nueva de su celular.
    let desde_redmi = prueba.lista(&[1; 32]).await.celulares;
    let este: Vec<Uuid> = desde_redmi
        .iter()
        .filter(|c| c.este)
        .map(|c| c.id)
        .collect();
    assert_eq!((este, desde_redmi[0].id), (vec![redmi], redmi));
}

/// Con 90 días sin uso, o de alguien inactivo, ni ocupa lugar ni sale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_lo_que_no_cuenta_como_abierto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_vendedor().await;
    let de_siempre = prueba.sesion_de(&HUELLA_A).await;
    let casi = prueba
        .abrir_a_mano(dueno(1), 1, None, 200 * DIA, 90 * DIA - HORA)
        .await;
    prueba
        .abrir_a_mano(dueno(2), 2, None, 200 * DIA, 90 * DIA)
        .await;
    prueba
        .abrir_a_mano(dueno(3), 3, None, 200 * DIA, 400 * DIA)
        .await;
    // En el celular 4, una vencida y otra que no: cuenta una vez, por la que sirve.
    let viva = prueba
        .abrir_a_mano(dueno(4), 4, None, 100 * DIA, 80 * DIA)
        .await;
    prueba
        .abrir_a_mano(dueno(4), 5, None, 200 * DIA, 91 * DIA)
        .await;
    let del_vendedor = prueba.abrir_a_mano(vendedor(5), 6, None, DIA, HORA).await;

    let lista = prueba.lista(&HUELLA_A).await.celulares;
    assert_eq!(ids(&lista), [de_siempre, del_vendedor, viva, casi]);
    // Son cuatro: entra uno más y el siguiente no.
    assert_eq!(
        prueba.entra(dueno(7), 7, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
    assert_eq!(llena(prueba.entra(dueno(8), 8, None).await).len(), 5);

    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    let lista = prueba.lista(&HUELLA_A).await.celulares;
    assert!(!ids(&lista).contains(&del_vendedor));
    assert_eq!(lista.len(), 4);
    assert_eq!(
        prueba.entra(dueno(8), 8, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
}

// --- Cerrar un celular ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cerrar_un_celular_cierra_todas_sus_sesiones(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [de_siempre, uno, dos, tres, cuatro] = prueba.con_cinco().await;
    // El 3 tiene además una del vendedor, más nueva, y una ya cerrada.
    let nueva = prueba
        .abrir_a_mano(vendedor(3), 5, None, HORA, 3 * HORA)
        .await;
    prueba
        .abrir_a_mano(dueno(3), 6, None, 9 * DIA, 9 * DIA)
        .await;
    prueba
        .sql(
            "UPDATE sesiones SET cerrada_en = '2026-12-01 10:00:00+00', motivo_cierre = 'salir'
               WHERE get_byte(huella, 0) = 6",
        )
        .await;
    // En B hay uno con el mismo `dispositivo`.
    let en_b = Quien {
        dispositivo: dueno(3).dispositivo,
        ..QUIEN_B
    };
    prueba.abrir_a_mano(en_b, 7, None, HORA, HORA).await;

    let antes = prueba.lista(&HUELLA_A).await;
    assert_eq!(ids(&antes.celulares), [de_siempre, uno, dos, nueva, cuatro]);
    let cerrado = prueba.cierra(&HUELLA_A, nueva).await;
    let mut resto = antes;
    resto.celulares.remove(3);
    assert_eq!(cerrado, Cerrado::Listo(resto.clone()));
    assert_eq!(prueba.lista(&HUELLA_A).await, resto);
    let motivos = [
        "01|-",
        "02|-",
        "03|cerrado_por_el_dueno",
        "04|-",
        "05|cerrado_por_el_dueno",
        "06|salir",
        "0a|-",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.motivos(B).await, ["07|-", "0b|-"]);
    let al_dia =
        "SELECT string_agg((now() - cerrada_en < interval '1 minute')::text, ' ' ORDER BY huella)
                    FROM sesiones WHERE cerrada_en IS NOT NULL";
    assert_eq!(prueba.texto(al_dia).await, "true true false");
    for n in [3, 5] {
        assert!(!prueba.sirve(n).await, "{n}");
        assert_eq!(prueba.por_que(n).await, Some(Cierre::Dueno), "{n}");
    }
    let anotado = [format!("a1|0d|celular_cerrado|{nueva}")];
    assert_eq!(prueba.en_orden().await, anotado);

    // Repetirlo, con cualquiera de sus identificadores, no cambia nada.
    let antes = prueba.foto().await;
    for id in [nueva, tres, prueba.sesion_de(&[6; 32]).await] {
        let otra_vez = prueba.cierra(&HUELLA_A, id).await;
        assert_eq!(otra_vez, Cerrado::Listo(resto.clone()));
        assert_eq!(prueba.foto().await, antes);
    }
}

/// Spec 014, «Tras un cierre»: al cerrar un celular queda la hora en todas las sesiones que tuvo, de
/// cualquier persona y también en las ya cerradas, que conservan su cierre y su motivo. Cerrarlo otra
/// vez solo se la pone a las nuevas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cerrar_aparta_todas_sus_sesiones_y_la_primera_hora_queda(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [_, _, _, tres, _] = prueba.con_cinco().await;
    // El 3 tiene además una del vendedor y dos ya cerradas; en B hay uno con su `dispositivo`.
    let en_b = Quien {
        dispositivo: dueno(3).dispositivo,
        ..QUIEN_B
    };
    for (quien, n) in [(vendedor(3), 5), (dueno(3), 6), (vendedor(3), 7), (en_b, 8)] {
        prueba.abrir_a_mano(quien, n, None, 9 * DIA, HORA).await;
    }
    let ahora = prueba.ahora().await;
    prueba.cerrar_en(6, "salir", ahora - 3 * DIA).await;
    prueba.cerrar_en(7, "pin_cambiado", ahora - 2 * DIA).await;
    // `huella|apartada|cerrada|motivo` de las que tienen algo de eso.
    let consulta = "SELECT concat_ws('|', encode(substr(huella, 1, 1), 'hex'),
                                     coalesce(apartada_en::text, '-'), cerrada_en, motivo_cierre)
                      FROM sesiones
                     WHERE apartada_en IS NOT NULL OR cerrada_en IS NOT NULL ORDER BY huella";
    let antes = prueba.textos(consulta).await;
    assert_eq!(antes.len(), 2);
    let sin_apartar = |n: &str| {
        let suya = antes.iter().find(|f| f.starts_with(n)).unwrap();
        suya.split_once("|-|").unwrap().1.to_owned()
    };

    // Con el identificador de una que ya estaba cerrada, que también vale.
    let vieja = prueba.sesion_de(&[6; 32]).await;
    prueba.cierra(&HUELLA_A, vieja).await;
    let hora = "SELECT apartada_en::text FROM sesiones WHERE get_byte(huella, 0) = 3";
    let primera = prueba.texto(hora).await;
    let apartadas = [
        format!("03|{primera}|{primera}|cerrado_por_el_dueno"),
        format!("05|{primera}|{primera}|cerrado_por_el_dueno"),
        format!("06|{primera}|{}", sin_apartar("06")),
        format!("07|{primera}|{}", sin_apartar("07")),
    ];
    assert_eq!(prueba.textos(consulta).await, apartadas);

    // Vuelve a entrar: la nueva no hereda nada. Y se cierra otra vez.
    assert_eq!(
        prueba.entra(dueno(3), 9, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
    assert_eq!(prueba.textos(consulta).await, apartadas);
    for _ in 0..2 {
        prueba.cierra(&HUELLA_A, tres).await;
        let segunda = prueba.texto(&hora.replace("= 3", "= 9")).await;
        assert_ne!(segunda, primera);
        let mut esperadas = apartadas.to_vec();
        esperadas.push(format!("09|{segunda}|{segunda}|cerrado_por_el_dueno"));
        assert_eq!(prueba.textos(consulta).await, esperadas);
    }
}

/// Spec 014: cerrarlo al ingresar con el tope lleno lo aparta igual; entrar de nuevo en uno propio,
/// salir o cambiar el PIN, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_al_ingresar_con_el_tope_lleno_se_aparta_y_al_salir_no(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [_, uno, ..] = prueba.con_cinco().await;
    let vieja = 9 * DIA;
    prueba
        .abrir_a_mano(vendedor(1), 5, None, vieja, vieja)
        .await;
    prueba.base.cerrar_sesion(&[5; 32], "salir").await.unwrap();
    llena(prueba.entra(dueno(6), 6, None).await);
    let apartadas = "SELECT encode(substr(huella, 1, 1), 'hex') FROM sesiones
                      WHERE apartada_en IS NOT NULL ORDER BY huella";
    assert_eq!(prueba.textos(apartadas).await, Vec::<String>::new());
    let entra = prueba.entra(dueno(6), 6, Some(uno)).await;
    assert_eq!(entra, Apertura::Abierta { cerrados: 0 });
    assert_eq!(prueba.textos(apartadas).await, ["01", "05"]);

    prueba.base.cerrar_sesion(&[2; 32], "salir").await.unwrap();
    assert_eq!(
        prueba.entra(dueno(3), 7, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
    let cambio = NuevoPin {
        quien: QUIEN_A,
        sesion: &HUELLA_A,
        anterior: PIN_HASH,
        nuevo: PIN_NUEVO,
    };
    assert!(prueba.base.cambiar_pin(cambio).await.unwrap());
    assert_eq!(prueba.textos(apartadas).await, ["01", "05"]);
}

/// Se cierra también lo que no cuenta como abierto: si no, reviviría al activar a la persona. Sin
/// nada abierto, no hay fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cierra_tambien_las_vencidas_y_las_de_alguien_inactivo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.con_vendedor().await;
    let de_siempre = prueba.sesion_de(&HUELLA_A).await;
    // El 1 está abierto por una; el 2 y el 3, por ninguna.
    let uno = prueba.abrir_a_mano(dueno(1), 1, None, DIA, HORA).await;
    prueba
        .abrir_a_mano(dueno(1), 2, None, 200 * DIA, 91 * DIA)
        .await;
    prueba.abrir_a_mano(vendedor(1), 3, None, DIA, HORA).await;
    let dos = prueba.abrir_a_mano(vendedor(2), 4, None, DIA, HORA).await;
    let tres = prueba
        .abrir_a_mano(dueno(3), 5, None, 200 * DIA, 91 * DIA)
        .await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    for id in [uno, dos, tres] {
        let cerrado = prueba.cierra(&HUELLA_A, id).await;
        assert_eq!(quedan(cerrado), [de_siempre]);
    }
    let motivos = [
        "01|cerrado_por_el_dueno",
        "02|cerrado_por_el_dueno",
        "03|cerrado_por_el_dueno",
        "04|cerrado_por_el_dueno",
        "05|cerrado_por_el_dueno",
        "0a|-",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    let anotado = [format!("a1|0d|celular_cerrado|{uno}")];
    assert_eq!(prueba.en_orden().await, anotado);

    // Al volver el vendedor, no revive ninguna.
    prueba.sql("UPDATE usuarios SET activo = true").await;
    for n in [3, 4] {
        assert!(!prueba.sirve(n).await, "{n}");
    }
    let lista = prueba.lista(&HUELLA_A).await.celulares;
    assert_eq!(ids(&lista), [de_siempre]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_el_identificador_de_antes_de_que_volviera_a_entrar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let de_siempre = prueba.sesion_de(&HUELLA_A).await;
    let vieja = prueba.abrir_a_mano(dueno(1), 1, None, DIA, HORA).await;
    let cerrado = prueba.cierra(&HUELLA_A, vieja).await;
    assert_eq!(quedan(cerrado), [de_siempre]);
    assert_eq!(
        prueba.entra(dueno(1), 2, None).await,
        Apertura::Abierta { cerrados: 0 }
    );
    let cerrado = prueba.cierra(&HUELLA_A, vieja).await;
    assert_eq!(quedan(cerrado), [de_siempre]);
    assert!(!prueba.sirve(2).await);
    let cierre = format!("a1|0d|celular_cerrado|{vieja}");
    let anotado = [cierre.clone(), "a1|d1|ingreso|-".to_owned(), cierre];
    assert_eq!(prueba.en_orden().await, anotado);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_dueno_puede_cerrar_el_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [este, uno, dos, tres, cuatro] = prueba.con_cinco().await;
    let cerrado = prueba.cierra(&HUELLA_A, este).await;
    assert_eq!(quedan(cerrado), [uno, dos, tres, cuatro]);
    assert!(!prueba.sirve(0xA).await);
    // Con ese token ya no cierra a nadie.
    let antes = prueba.foto().await;
    let otro = prueba.cierra(&HUELLA_A, uno).await;
    assert_eq!(otro, Cerrado::SesionCerrada);
    assert_eq!(prueba.foto().await, antes);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_ca_14_uno_de_otra_bodega_es_como_uno_que_no_existe(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    // Con el mismo `dispositivo` que el del dueño de A.
    let de_b = prueba.sesion_de(&HUELLA_B).await;
    let antes = prueba.foto().await;
    for id in [de_b, Uuid::from_u128(0x404), DISPOSITIVO] {
        let cerrado = prueba.cierra(&HUELLA_A, id).await;
        assert_eq!(cerrado, Cerrado::NoExiste, "{id}");
        assert_eq!(prueba.foto().await, antes, "{id}");
    }
}

/// Quien lo pide ya no tiene su sesión: 401 antes que 404, y no se cierra nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_quien_ya_no_tiene_sesion_no_cierra_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [_, uno, ..] = prueba.con_cinco().await;
    for (que, deja, repone) in [
        (
            "se cerró",
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'cerrado_por_el_dueno'
              WHERE get_byte(huella, 0) = 10",
            "UPDATE sesiones SET cerrada_en = NULL, motivo_cierre = NULL
              WHERE get_byte(huella, 0) = 10",
        ),
        (
            "venció",
            "UPDATE sesiones SET usada_en = now() - interval '91 days'
              WHERE get_byte(huella, 0) = 10",
            "UPDATE sesiones SET usada_en = now() WHERE get_byte(huella, 0) = 10",
        ),
        (
            "la persona no está activa",
            "UPDATE usuarios SET activo = false WHERE celular = '900480317'",
            "UPDATE usuarios SET activo = true WHERE celular = '900480317'",
        ),
        (
            "no existe",
            "UPDATE sesiones SET huella = sha256('x') WHERE get_byte(huella, 0) = 10",
            "",
        ),
    ] {
        prueba.sql(deja).await;
        let antes = prueba.foto().await;
        for id in [uno, Uuid::from_u128(0x404)] {
            let cerrado = prueba.cierra(&HUELLA_A, id).await;
            assert_eq!(cerrado, Cerrado::SesionCerrada, "{que}");
            assert_eq!(prueba.foto().await, antes, "{que}");
        }
        prueba.sql(repone).await;
    }
}

// --- Conocido ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_un_celular_cerrado_sigue_siendo_conocido_hasta_cambiar_el_pin(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [_, uno, dos, ..] = prueba.con_cinco().await;
    let numero = celular(CELULAR_A);
    let conocido = async |n: u8| {
        let pase = [n; 32];
        prueba.base.celular_conocido(&numero, &pase).await.unwrap()
    };
    // Uno cerrado desde la lista y otro al ingresar.
    prueba.cierra(&HUELLA_A, uno).await;
    assert_eq!(
        prueba.entra(dueno(6), 6, Some(dos)).await,
        Apertura::Abierta { cerrados: 0 }
    );
    for n in [1, 2] {
        assert!(!prueba.sirve(n).await, "{n}");
        assert_eq!(conocido(n).await, Some(dueno(n).dispositivo), "{n}");
    }
    let cambio = NuevoPin {
        quien: QUIEN_A,
        sesion: &HUELLA_A,
        anterior: PIN_HASH,
        nuevo: PIN_NUEVO,
    };
    assert!(prueba.base.cambiar_pin(cambio).await.unwrap());
    for n in [1, 2, 6] {
        assert_eq!(conocido(n).await, None, "{n}");
    }
    assert_eq!(conocido(0xA).await, Some(DISPOSITIVO));
    // El motivo de los que ya estaban cerrados no cambia; el que cerró el PIN no dice nada.
    for (n, dice) in [
        (1, Some(Cierre::Dueno)),
        (2, Some(Cierre::Dueno)),
        (6, None),
    ] {
        assert_eq!(prueba.por_que(n).await, dice, "{n}");
    }
}

// --- Por qué se cerró ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_motivo_de_cada_cierre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_vendedor().await;
    for (n, motivo, dice) in [
        (1, "otro_celular", Some(Cierre::OtroCelular)),
        (2, "cerrado_por_el_dueno", Some(Cierre::Dueno)),
        (3, "salir", None),
        (4, "pin_cambiado", None),
        // Uno que todavía no existe.
        (5, "persona_quitada", None),
    ] {
        for (n, quien) in [(n, dueno(n)), (n + 0x10, vendedor(n))] {
            prueba.abrir_a_mano(quien, n, None, DIA, HORA).await;
        }
        prueba
            .sql(&format!(
                "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = '{motivo}'
                  WHERE get_byte(huella, 0) IN ({n}, {n} + 16)"
            ))
            .await;
        assert_eq!(prueba.por_que(n).await, dice, "{motivo}");
        assert_eq!(prueba.por_que(n + 0x10).await, dice, "{motivo}");
    }
    // Abierta, vencida e inventada.
    prueba
        .abrir_a_mano(dueno(6), 6, None, 200 * DIA, 91 * DIA)
        .await;
    for n in [0xA, 6, 0xEE] {
        assert_eq!(prueba.por_que(n).await, None, "{n:x}");
    }
    // Si venció y después la cerraron, manda el motivo.
    for (n, motivo, dice) in [
        (7, "otro_celular", Some(Cierre::OtroCelular)),
        (8, "cerrado_por_el_dueno", Some(Cierre::Dueno)),
        (9, "salir", None),
    ] {
        prueba
            .abrir_a_mano(dueno(n), n, None, 200 * DIA, 91 * DIA)
            .await;
        prueba
            .sql(&format!(
                "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = '{motivo}'
                  WHERE get_byte(huella, 0) = {n}"
            ))
            .await;
        assert_eq!(prueba.por_que(n).await, dice, "vencida, {motivo}");
    }
    // A quien ya no está activo no se le cuenta nada; al dueño, sí.
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    for (n, dice) in [(1, Some(Cierre::OtroCelular)), (2, Some(Cierre::Dueno))] {
        assert_eq!(prueba.por_que(n + 0x10).await, None, "{n}");
        assert_eq!(prueba.por_que(n).await, dice, "{n}");
    }
}

// --- El modelo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_el_modelo_queda_en_la_sesion_y_no_en_la_bitacora(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let samsung = modelo("Samsung SM-A145M");
    let alta = Alta {
        bodega: A,
        nombre: &NombreBodega::leer("Bodega inventada").unwrap(),
        celular: &celular(CELULAR_A),
        pin_hash: PIN_HASH,
        dispositivo: DISPOSITIVO,
        modelo: Some(&samsung),
        huella: &HUELLA_A,
    };
    let creada = prueba.base.dar_de_alta(alta).await.unwrap();
    assert_eq!(creada, ResultadoAlta::Creada);
    let quien = prueba.base.sesion(&HUELLA_A).await.unwrap().unwrap();
    let entra = async |n: u8, dice: Option<&str>| {
        let dice = dice.map(modelo);
        let entrada = Entrada {
            quien: Quien {
                usuario: quien.usuario,
                ..dueno(n)
            },
            pin_hash: PIN_HASH,
            huella: &[n; 32],
            modelo: dice.as_ref(),
            cerrar: None,
            cerrar_los_demas: false,
        };
        let abierta = prueba.base.abrir_sesion(entrada).await.unwrap();
        assert_eq!(abierta, Apertura::Abierta { cerrados: 0 });
    };
    entra(1, Some("Redmi 23053RN02A")).await;
    entra(2, None).await;
    let lista = prueba.base.celulares(quien, &HUELLA_A).await.unwrap();
    let modelos: Vec<_> = lista
        .celulares
        .iter()
        .map(|c| c.modelo.as_deref())
        .collect();
    assert_eq!(
        modelos,
        [Some("Samsung SM-A145M"), None, Some("Redmi 23053RN02A")]
    );
    let redmi = lista.celulares[2].id;
    let cerrado = prueba.base.cerrar_celular(quien, &HUELLA_A, redmi).await;
    assert_eq!(quedan(cerrado.unwrap()).len(), 2);
    let bitacora = prueba.textos("SELECT t::text FROM bitacora t").await;
    assert_eq!(bitacora.len(), 4);
    let bitacora = bitacora.join("\n");
    for texto in ["Samsung", "Redmi", "23053"] {
        assert!(!bitacora.contains(texto), "{texto}: {bitacora}");
    }
}

/// La base no guarda un modelo vacío ni de más de 40 caracteres.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_la_base_acepta_de_1_a_40_caracteres(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (texto, cabe) in [
        (String::new(), false),
        ("ñ".to_owned(), true),
        ("ñ".repeat(40), true),
        ("a".repeat(41), false),
    ] {
        let guardado = sqlx::query("UPDATE sesiones SET modelo = $1 WHERE usuario_id = $2")
            .bind(&texto)
            .bind(DUENO_A)
            .execute(&prueba.admin)
            .await;
        assert_eq!(guardado.is_ok(), cabe, "{texto}");
    }
}
