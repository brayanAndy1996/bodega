//! Cuentas de intentos con tope contra PostgreSQL (spec 003, CA-1, CA-2, CA-4 y CA-7).
//!
//! El tiempo se simula corriendo hacia atrás lo guardado. Las esperas llevan un margen de un
//! minuto por si la máquina va lenta.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::{Prueba, preparar};
use datos::{Base, Conteo, Huella, Tope};
use sqlx::Row;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const MINUTO: u64 = 60;
const HORA: u64 = 60 * MINUTO;

const LARGO: Huella = [0x10; 32];
const CORTO: Huella = [0x20; 32];
const CONEXION: Huella = [0x30; 32];
const OTRA: Huella = [0x40; 32];

/// Conocido y «Número, corto»: 5 en 24 horas, 15 minutos.
fn corto(clave: Huella) -> Tope {
    Tope {
        clave,
        maximo: 5,
        ventana: Duration::from_secs(24 * HORA),
        bloqueo: Some(Duration::from_secs(15 * MINUTO)),
    }
}

/// «Número, largo»: 10 en 24 horas, 24 horas.
fn largo(clave: Huella) -> Tope {
    Tope {
        clave,
        maximo: 10,
        ventana: Duration::from_secs(24 * HORA),
        bloqueo: Some(Duration::from_secs(24 * HORA)),
    }
}

/// «Conexión»: 30 en 60 minutos, sin bloqueo.
fn conexion(clave: Huella) -> Tope {
    Tope {
        clave,
        maximo: 30,
        ventana: Duration::from_secs(HORA),
        bloqueo: None,
    }
}

const CONTADO: Conteo = Conteo::Contado { bloquea: false };
const BLOQUEA: Conteo = Conteo::Contado { bloquea: true };

async fn contar(base: &Base, topes: &[Tope]) -> Conteo {
    base.contar_intento(topes).await.unwrap()
}

async fn contar_varias(base: &Base, topes: &[Tope], veces: usize) -> Vec<Conteo> {
    let mut conteos = Vec::new();
    for _ in 0..veces {
        conteos.push(contar(base, topes).await);
    }
    conteos
}

/// Que `conteo` sea un rechazo del tope `cual`, con una espera de `hasta` segundos o hasta un
/// minuto menos, y siempre mayor que cero.
#[track_caller]
fn rechaza(conteo: &Conteo, cual: usize, hasta: u64) {
    let Conteo::Rechazado {
        cual: lleno,
        espera,
    } = conteo
    else {
        panic!("se contó: {conteo:?}");
    };
    assert_eq!(*lleno, cual);
    let hasta = Duration::from_secs(hasta);
    assert!(
        *espera > Duration::ZERO && *espera <= hasta && *espera + Duration::from_secs(60) > hasta,
        "espera de {espera:?}, no de {hasta:?}"
    );
}

impl Prueba {
    /// Cuántos errores guarda una cuenta y si está bloqueada.
    async fn cuenta_de(&self, clave: Huella) -> (i32, bool) {
        let fila = sqlx::query(
            "SELECT cardinality(fallos), coalesce(bloqueado_hasta > now(), false)
               FROM intentos_ingreso WHERE clave = $1",
        )
        .bind(&clave[..])
        .fetch_optional(&self.admin)
        .await
        .unwrap();
        fila.map_or((0, false), |f| (f.get(0), f.get(1)))
    }

    /// Como si hubiera pasado ese tiempo desde todo lo guardado.
    async fn pasan(&self, tiempo: &str) {
        // Sin nadie más escribiendo ahí: `contar_intento` toma las filas por orden de clave, y esta no.
        self.sql(&format!(
            "LOCK TABLE intentos_ingreso IN SHARE ROW EXCLUSIVE MODE;
             UPDATE intentos_ingreso
                SET fallos = ARRAY(SELECT f - interval '{tiempo}' FROM unnest(fallos) f ORDER BY f),
                    bloqueado_hasta = bloqueado_hasta - interval '{tiempo}'"
        ))
        .await;
    }

    /// Deja una cuenta con errores de hace esos tiempos, del más viejo al más nuevo.
    async fn sembrar_fallos(&self, clave: Huella, hace: &str, cuantos: usize) {
        sqlx::query(
            "INSERT INTO intentos_ingreso (clave, fallos)
             SELECT $1, array_agg(now() - $2::text::interval) FROM generate_series(1, $3)
             ON CONFLICT (clave) DO UPDATE
                SET fallos = intentos_ingreso.fallos || excluded.fallos",
        )
        .bind(&clave[..])
        .bind(hace)
        .bind(i32::try_from(cuantos).unwrap())
        .execute(&self.admin)
        .await
        .unwrap();
    }
}

// --- Un tope ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cinco_errores_bloquean_quince_minutos(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    let topes = [corto(CORTO)];
    let conteos = contar_varias(&prueba.base, &topes, 5).await;
    assert_eq!(conteos, [CONTADO, CONTADO, CONTADO, CONTADO, BLOQUEA]);

    // El rechazado no se cuenta ni alarga la espera.
    for _ in 0..3 {
        rechaza(&contar(&prueba.base, &topes).await, 0, 15 * MINUTO);
        assert_eq!(prueba.cuenta_de(CORTO).await, (5, true));
    }
    prueba.pasan("14 minutes").await;
    rechaza(&contar(&prueba.base, &topes).await, 0, MINUTO);

    // Otra cuenta no se entera.
    assert_eq!(contar(&prueba.base, &[corto(OTRA)]).await, CONTADO);

    // Al vencer se empieza de cero, aunque esos errores sean de hace menos de 24 horas.
    prueba.pasan("1 minute").await;
    let conteos = contar_varias(&prueba.base, &topes, 5).await;
    assert_eq!(conteos, [CONTADO, CONTADO, CONTADO, CONTADO, BLOQUEA]);
    rechaza(&contar(&prueba.base, &topes).await, 0, 15 * MINUTO);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_los_errores_de_hace_un_dia_se_olvidan(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    let topes = [corto(CORTO)];
    prueba.sembrar_fallos(CORTO, "24 hours 1 second", 3).await;
    prueba.sembrar_fallos(CORTO, "23 hours 55 minutes", 1).await;
    // Queda uno que vale: faltan cuatro.
    let conteos = contar_varias(&prueba.base, &topes, 4).await;
    assert_eq!(conteos, [CONTADO, CONTADO, CONTADO, BLOQUEA]);
    rechaza(&contar(&prueba.base, &topes).await, 0, 15 * MINUTO);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_olvidar_deja_la_cuenta_en_cero(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    let topes = [corto(CORTO)];
    // Cuatro errores y un acierto, que también se cuenta antes de comparar.
    contar_varias(&prueba.base, &topes, 5).await;
    contar_varias(&prueba.base, &[corto(OTRA)], 2).await;
    prueba.base.olvidar_intentos(&CORTO).await.unwrap();
    assert_eq!(prueba.cuenta_de(CORTO).await, (0, false));
    assert_eq!(prueba.cuenta_de(OTRA).await, (2, false));

    let conteos = contar_varias(&prueba.base, &topes, 5).await;
    assert_eq!(conteos, [CONTADO, CONTADO, CONTADO, CONTADO, BLOQUEA]);
    // Olvidar una cuenta que no existe no hace nada.
    prueba.base.olvidar_intentos(&LARGO).await.unwrap();
    assert_eq!(prueba.cuenta_de(LARGO).await, (0, false));
}

// --- Sin bloqueo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_sin_bloqueo_se_espera_al_mas_viejo(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    let topes = [conexion(CONEXION)];
    prueba.sembrar_fallos(CONEXION, "61 minutes", 5).await;
    prueba.sembrar_fallos(CONEXION, "50 minutes", 1).await;
    prueba.sembrar_fallos(CONEXION, "20 minutes", 28).await;
    // El número 30 llena el tope, pero no hay bloqueo que avisar.
    assert_eq!(contar(&prueba.base, &topes).await, CONTADO);
    rechaza(&contar(&prueba.base, &topes).await, 0, 10 * MINUTO);

    // Al cumplir 60 minutos el más viejo, se acepta uno más, y solo uno.
    prueba.pasan("10 minutes").await;
    assert_eq!(contar(&prueba.base, &topes).await, CONTADO);
    rechaza(&contar(&prueba.base, &topes).await, 0, 30 * MINUTO);
}

// --- Varios topes a la vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_cinco_bloquean_quince_minutos_y_diez_un_dia(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let prueba = preparar(opciones);
    let topes = [largo(LARGO), corto(CORTO)];
    let cinco = [CONTADO, CONTADO, CONTADO, CONTADO, BLOQUEA];
    assert_eq!(contar_varias(&prueba.base, &topes, 5).await, cinco);
    for _ in 0..4 {
        rechaza(&contar(&prueba.base, &topes).await, 1, 15 * MINUTO);
    }
    // Los rechazados por el corto tampoco se cuentan en el largo.
    assert_eq!(prueba.cuenta_de(LARGO).await, (5, false));

    prueba.pasan("15 minutes").await;
    // El décimo llena los dos: se informa el primero.
    assert_eq!(contar_varias(&prueba.base, &topes, 5).await, cinco);
    rechaza(&contar(&prueba.base, &topes).await, 0, 24 * HORA);
    assert_eq!(prueba.cuenta_de(LARGO).await, (10, true));

    // Vencido el corto, sigue el largo.
    prueba.pasan("15 minutes").await;
    rechaza(
        &contar(&prueba.base, &topes).await,
        0,
        24 * HORA - 15 * MINUTO,
    );
    prueba.pasan("23 hours 45 minutes").await;
    assert_eq!(contar_varias(&prueba.base, &topes, 5).await, cinco);
}

/// Los errores que salen de la ventana no acortan un bloqueo que ya empezó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_bloqueo_dura_aunque_sus_errores_envejezcan(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let prueba = preparar(opciones);
    let topes = [largo(LARGO)];
    prueba.sembrar_fallos(LARGO, "23 hours", 9).await;
    assert_eq!(contar(&prueba.base, &topes).await, BLOQUEA);
    prueba.pasan("2 hours").await;
    rechaza(&contar(&prueba.base, &topes).await, 0, 22 * HORA);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_intento_se_cuenta_en_todos_los_topes_o_en_ninguno(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let prueba = preparar(opciones);
    contar_varias(&prueba.base, &[largo(LARGO), corto(CORTO)], 4).await;
    prueba.sembrar_fallos(CONEXION, "1 minute", 30).await;

    // Este llenaría el corto, pero la conexión está llena.
    let topes = [largo(LARGO), corto(CORTO), conexion(CONEXION)];
    rechaza(&contar(&prueba.base, &topes).await, 2, 59 * MINUTO);
    // Una cuenta sin errores tampoco queda contada.
    let nueva = [corto(OTRA), conexion(CONEXION)];
    rechaza(&contar(&prueba.base, &nueva).await, 1, 59 * MINUTO);
    // Con varios llenos se informa el primero, en el orden en que llegan.
    prueba.sembrar_fallos([0x50; 32], "1 minute", 30).await;
    let dos_llenos = [corto(OTRA), conexion([0x50; 32]), conexion(CONEXION)];
    rechaza(&contar(&prueba.base, &dos_llenos).await, 1, 59 * MINUTO);

    assert_eq!(prueba.cuenta_de(LARGO).await, (4, false));
    assert_eq!(prueba.cuenta_de(CORTO).await, (4, false));
    assert_eq!(prueba.cuenta_de(CONEXION).await, (30, false));
    assert_eq!(prueba.cuenta_de(OTRA).await, (0, false));

    // Con la conexión libre, ese mismo intento sí se cuenta en los tres.
    prueba.base.olvidar_intentos(&CONEXION).await.unwrap();
    assert_eq!(contar(&prueba.base, &topes).await, BLOQUEA);
    assert_eq!(prueba.cuenta_de(LARGO).await, (5, false));
    assert_eq!(prueba.cuenta_de(CORTO).await, (5, true));
    assert_eq!(prueba.cuenta_de(CONEXION).await, (1, false));
}

// --- Devolver ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn devolver_quita_uno_y_el_bloqueo_que_causo(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    prueba.sembrar_fallos(LARGO, "2 hours", 5).await;
    let topes = [largo(LARGO), corto(CORTO), conexion(CONEXION)];
    contar_varias(&prueba.base, &topes, 4).await;
    contar(&prueba.base, &[corto(OTRA)]).await;

    // El quinto bloquea los dos; era correcto, así que los dos vuelven a cuatro y nueve.
    for _ in 0..2 {
        assert_eq!(contar(&prueba.base, &topes).await, BLOQUEA);
        let claves = [LARGO, CORTO, CONEXION];
        prueba.base.devolver_intento(&claves).await.unwrap();
        assert_eq!(prueba.cuenta_de(LARGO).await, (9, false));
        assert_eq!(prueba.cuenta_de(CORTO).await, (4, false));
        assert_eq!(prueba.cuenta_de(CONEXION).await, (4, false));
    }
    // Las que no se nombran quedan igual.
    assert_eq!(prueba.cuenta_de(OTRA).await, (1, false));
    prueba.base.devolver_intento(&[CONEXION]).await.unwrap();
    assert_eq!(prueba.cuenta_de(CONEXION).await, (3, false));
    assert_eq!(prueba.cuenta_de(CORTO).await, (4, false));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn devolver_no_deja_menos_de_cero(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    let topes = [corto(CORTO)];
    // Una cuenta que no existe, y una que ya está en cero.
    prueba.base.devolver_intento(&[CORTO]).await.unwrap();
    contar(&prueba.base, &topes).await;
    for _ in 0..3 {
        prueba.base.devolver_intento(&[CORTO]).await.unwrap();
        assert_eq!(prueba.cuenta_de(CORTO).await, (0, false));
    }
    let conteos = contar_varias(&prueba.base, &topes, 5).await;
    assert_eq!(conteos, [CONTADO, CONTADO, CONTADO, CONTADO, BLOQUEA]);
}

/// Se devuelve el que se acaba de contar: si se quitara el más viejo, la espera se alargaría.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn devolver_deja_los_errores_viejos(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    let topes = [conexion(CONEXION)];
    prueba.sembrar_fallos(CONEXION, "50 minutes", 1).await;
    prueba.sembrar_fallos(CONEXION, "10 minutes", 28).await;
    for _ in 0..3 {
        assert_eq!(contar(&prueba.base, &topes).await, CONTADO);
        prueba.base.devolver_intento(&[CONEXION]).await.unwrap();
    }
    assert_eq!(contar(&prueba.base, &topes).await, CONTADO);
    rechaza(&contar(&prueba.base, &topes).await, 0, 10 * MINUTO);
}

// --- Muchos a la vez ---

/// Reparte los resultados: contados, los que bloquean y rechazados por cada tope.
fn repartir(conteos: &[Conteo]) -> (usize, usize, [usize; 3]) {
    let mut reparto = (0, 0, [0; 3]);
    for conteo in conteos {
        match conteo {
            Conteo::Contado { bloquea } => {
                reparto.0 += 1;
                reparto.1 += usize::from(*bloquea);
            }
            Conteo::Rechazado { cual, .. } => reparto.2[*cual] += 1,
        }
    }
    reparto
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cincuenta_a_la_vez_cuentan_cinco(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    let mut tareas = JoinSet::new();
    for _ in 0..50 {
        let base = prueba.base.clone();
        tareas.spawn(async move {
            let topes = [largo(LARGO), corto(CORTO), conexion(CONEXION)];
            contar(&base, &topes).await
        });
    }
    let conteos = tareas.join_all().await;
    assert_eq!(repartir(&conteos), (5, 1, [0, 45, 0]));
    assert_eq!(prueba.cuenta_de(LARGO).await, (5, false));
    assert_eq!(prueba.cuenta_de(CORTO).await, (5, true));
    assert_eq!(prueba.cuenta_de(CONEXION).await, (5, false));
}

/// Con un solo tope no hay otra cuenta que ponga en fila a los demás.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cincuenta_a_la_vez_con_un_solo_tope(_: PgPoolOptions, opciones: PgConnectOptions) {
    let prueba = preparar(opciones);
    // A una cuenta nueva le quedan cinco intentos; a la que ya tiene un error, cuatro.
    prueba.sembrar_fallos(OTRA, "1 hour", 1).await;
    for (clave, sitios) in [(CORTO, 5), (OTRA, 4)] {
        let mut tareas = JoinSet::new();
        for _ in 0..50 {
            let base = prueba.base.clone();
            tareas.spawn(async move { contar(&base, &[corto(clave)]).await });
        }
        let conteos = tareas.join_all().await;
        assert_eq!(repartir(&conteos), (sitios, 1, [50 - sitios, 0, 0]));
        assert_eq!(prueba.cuenta_de(clave).await, (5, true));
    }
}

/// Números distintos desde una conexión: se cuentan 30, y los otros 30 números quedan en cero.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_sesenta_numeros_a_la_vez_desde_una_conexion(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let prueba = preparar(opciones);
    let mut tareas = JoinSet::new();
    for n in 100..160_u8 {
        let base = prueba.base.clone();
        tareas.spawn(async move {
            let topes = [largo([n; 32]), corto([n + 60; 32]), conexion(CONEXION)];
            contar(&base, &topes).await
        });
    }
    let conteos = tareas.join_all().await;
    assert_eq!(repartir(&conteos), (30, 0, [0, 0, 30]));
    assert_eq!(prueba.cuenta_de(CONEXION).await, (30, false));
    let en_numeros = "SELECT sum(cardinality(fallos))::text FROM intentos_ingreso
                       WHERE get_byte(clave, 0) >= 100";
    assert_eq!(prueba.texto(en_numeros).await, "60");
}

/// Contar y devolver las mismas cuentas a la vez no se traba ni pierde ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn contar_y_devolver_a_la_vez_no_pierde_ninguno(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let prueba = preparar(opciones);
    // Con sitio de sobra: aquí solo importa la suma.
    let holgados = |maximo| {
        [LARGO, CORTO, CONEXION].map(|clave| Tope {
            clave,
            maximo,
            ventana: Duration::from_secs(HORA),
            bloqueo: None,
        })
    };
    contar(&prueba.base, &holgados(1000)).await;
    let mut tareas = JoinSet::new();
    for n in 0..40 {
        let base = prueba.base.clone();
        let topes = holgados(1000);
        tareas.spawn(async move {
            assert_eq!(contar(&base, &topes).await, CONTADO);
            // La mitad acertó.
            if n % 2 == 0 {
                let claves = [LARGO, CORTO, CONEXION];
                base.devolver_intento(&claves).await.unwrap();
            }
        });
    }
    tareas.join_all().await;
    for clave in [LARGO, CORTO, CONEXION] {
        assert_eq!(prueba.cuenta_de(clave).await, (21, false));
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_reiniciar_no_borra_un_bloqueo(_: PgPoolOptions, opciones: PgConnectOptions) {
    let topes = [corto(CORTO)];
    let antes = preparar(opciones.clone());
    contar_varias(&antes.base, &topes, 5).await;
    antes.tienda.close().await;
    antes.plataforma.close().await;

    let despues = preparar(opciones);
    rechaza(&contar(&despues.base, &topes).await, 0, 15 * MINUTO);
}
