//! El dueño entra aunque lo ataquen, y nadie espera sin fin (spec 003, CA-10).
//!
//! Cada prueba llena los procesadores: corren de una en una. Los márgenes son para una máquina
//! de GitHub con 4 núcleos, donde un cálculo tarda el doble o el triple que aquí. Los 3
//! segundos del dueño son los de la spec y no llevan margen: lo normal es que tarde menos de
//! una décima parte.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::Value;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const OTRO_CELULAR: &str = "900480318";
const ERRADO: &str = "480219";
const PLAZO_DEL_DUENO: Duration = Duration::from_secs(3);
/// Los 5 segundos de espera, más el cálculo y las consultas con la máquina llena.
const LO_MAS_QUE_TARDA: Duration = Duration::from_secs(9);
/// Para llenar los turnos sin llenar antes la base: cien pedidos cada vez.
const TANDA: Duration = Duration::from_millis(200);
/// El dueño prueba menos veces que las 30 sesiones que se le aceptan al día.
const VECES_DEL_DUENO: usize = 25;
const DEMASIADOS_INGRESOS: Freno = ("demasiados_ingresos", "Entraste muchas veces hoy.");

fn numero(n: usize) -> String {
    format!("9111{n:05}")
}

/// Envía los ingresos, cada uno desde su dirección: todos a la vez, o de a cien con una pausa.
/// Da cada respuesta y cuánto tardó.
fn lanzar(
    app: &Router,
    pausa: Duration,
    pedidos: impl Iterator<Item = (String, Value)>,
) -> JoinSet<(Respuesta, Duration)> {
    let mut avalancha = JoinSet::new();
    for (tanda, (direccion, cuerpo)) in (0..).map(|n: u32| n / 100).zip(pedidos) {
        let app = desde(app, &direccion);
        avalancha.spawn(async move {
            tokio::time::sleep(pausa * tanda).await;
            let inicio = Instant::now();
            let r = pedir(&app, "POST", "/v1/sesiones", None, Some(cuerpo)).await;
            (r, inicio.elapsed())
        });
    }
    avalancha
}

/// Cuántas respuestas hubo de cada estado. Un 503 debe ser el de la espera agotada, y nadie
/// tarda más de lo previsto.
fn contar(respuestas: &[(Respuesta, Duration)]) -> BTreeMap<u16, usize> {
    let mut cuenta = BTreeMap::new();
    for (r, tardo) in respuestas {
        assert!(*tardo <= LO_MAS_QUE_TARDA, "{tardo:?}: {}", r.texto);
        if r.estado == 503 {
            assert_eq!(r.par(), NO_DISPONIBLE);
        }
        *cuenta.entry(r.estado).or_default() += 1;
    }
    cuenta
}

/// El dueño entra una y otra vez desde su celular mientras dura la avalancha. Da cuántas veces
/// entró antes de que terminara.
async fn el_dueno_entra(
    app: &Router,
    pase: &str,
    avalancha: &mut JoinSet<(Respuesta, Duration)>,
) -> (usize, Vec<(Respuesta, Duration)>) {
    let mut respuestas = Vec::new();
    let mut veces = 0;
    // Que los pedidos ya estén adentro.
    tokio::time::sleep(Duration::from_millis(50)).await;
    // Comparte la conexión de un atacante, como quien usa el mismo wifi.
    let app = desde(app, "198.51.100.0");
    while veces == 0 || (!avalancha.is_empty() && veces < VECES_DEL_DUENO) {
        let inicio = Instant::now();
        let r = ingresar_con_pase(&app, CELULAR, PIN, pase).await;
        let tardo = inicio.elapsed();
        r.token(201);
        assert!(tardo <= PLAZO_DEL_DUENO, "el dueño esperó {tardo:?}");
        veces += 1;
        while let Some(terminado) = avalancha.try_join_next() {
            respuestas.push(terminado.unwrap());
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    while let Some(terminado) = avalancha.join_next().await {
        respuestas.push(terminado.unwrap());
    }
    (veces, respuestas)
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_quinientos_errores_contra_el_numero_del_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let pase = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    let mut avalancha = lanzar(
        &app,
        Duration::ZERO,
        (0..500).map(|n| (format!("198.51.100.{}", n % 20), ingreso(CELULAR, ERRADO))),
    );
    let (_, respuestas) = el_dueno_entra(&app, &pase, &mut avalancha).await;
    let cuenta = contar(&respuestas);
    assert_eq!(cuenta[&401], 5, "{cuenta:?}");
    // En una máquina muy cargada alguno puede agotar su espera; la mayoría, no.
    assert!(cuenta[&429] >= 400, "{cuenta:?}");
    for (r, _) in respuestas.iter().filter(|(r, _)| r.estado == 429) {
        r.espera(DEMASIADOS_INTENTOS);
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_trescientos_errores_contra_trescientos_numeros(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let pase = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    let mut avalancha = lanzar(
        &app,
        Duration::ZERO,
        (0..300).map(|n| {
            (
                format!("198.51.100.{}", n % 10),
                ingreso(&numero(n), ERRADO),
            )
        }),
    );
    let (veces, respuestas) = el_dueno_entra(&app, &pase, &mut avalancha).await;
    // Son 100 cálculos seguidos en cada uno de los 3 turnos: da tiempo de entrar varias veces.
    assert!(veces >= 3, "{veces}");
    let cuenta = contar(&respuestas);
    let errados = cuenta[&401];
    let sin_turno = cuenta.get(&503).copied().unwrap_or_default();
    assert_eq!(errados + sin_turno, 300, "{cuenta:?}");
    // Quien no llegó a comparar no quedó contado en ninguno de sus tres topes. Del dueño solo
    // se cuentan sus ingresos.
    prueba.quedan_contados(errados * 3 + veces).await;
}

/// Quien está bloqueado no hace trabajar al servidor: se nota en que responde mucho antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_un_bloqueado_no_gasta_un_calculo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let pase = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    for _ in 0..5 {
        for r in [
            ingresar(&app, CELULAR, ERRADO).await,
            ingresar_con_pase(&app, CELULAR, ERRADO, &pase).await,
        ] {
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        }
    }

    // Alternados: si la máquina se pone lenta, les toca a todos.
    let mut tiempos = [const { Vec::new() }; 4];
    for n in 0..20 {
        let inicio = Instant::now();
        let r = ingresar(&app, &numero(n), ERRADO).await;
        tiempos[0].push(inicio.elapsed());
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        let inicio = Instant::now();
        let r = ingresar(&app, CELULAR, PIN).await;
        tiempos[1].push(inicio.elapsed());
        r.espera(DEMASIADOS_INTENTOS);
        let inicio = Instant::now();
        let r = ingresar_con_pase(&app, CELULAR, PIN, &pase).await;
        tiempos[2].push(inicio.elapsed());
        r.espera(DEMASIADOS_INTENTOS);
        let inicio = Instant::now();
        let r = cambiar_pin(&app, &pase, PIN, "480221").await;
        tiempos[3].push(inicio.elapsed());
        r.espera(DEMASIADOS_INTENTOS);
    }
    let [comparado, bloqueados @ ..] = tiempos.map(mediana);
    for bloqueado in bloqueados {
        assert!(
            bloqueado * 2 < comparado,
            "bloqueado: {bloqueado:?}; comparado: {comparado:?}"
        );
    }
}

/// 600 aciertos a la vez en un mismo número pasan de uno en uno, y no caben en 5 segundos. A
/// los que no llegan se les responde a tiempo, y no les queda un error que no cometieron. De los
/// que llegan se abren 30 sesiones; al resto se le compara el PIN igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_esperar_turno_en_un_numero_tiene_limite(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, OTRO_CELULAR).await;

    let avalancha = lanzar(
        &app,
        TANDA,
        (0..600).map(|n| {
            (
                format!("198.51.{}.{}", n / 200, n % 200),
                ingreso(OTRO_CELULAR, PIN),
            )
        }),
    );
    let respuestas = avalancha.join_all().await;
    let cuenta = contar(&respuestas);
    let (entraron, sin_turno) = (cuenta[&201], cuenta[&503]);
    let de_mas = cuenta.get(&429).copied().unwrap_or_default();
    assert_eq!(entraron + de_mas + sin_turno, 600, "{cuenta:?}");
    assert!(
        entraron == 30 || (entraron < 30 && de_mas == 0),
        "{cuenta:?}"
    );
    for (r, _) in respuestas.iter().filter(|(r, _)| r.estado == 429) {
        r.espera(DEMASIADOS_INGRESOS);
    }
    assert_eq!(prueba.cuentas().await[2], i64::try_from(entraron).unwrap());

    // Quedan contados los ingresos que se hicieron, y ningún error.
    prueba.quedan_contados(entraron).await;
    for _ in 0..5 {
        let r = ingresar(&app, OTRO_CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
}

/// Lo mismo cuando lo que falta es un turno para calcular: 1500 números distintos, cada uno
/// desde su conexión, son unos 12 segundos de trabajo. El dueño tiene su turno reservado: no espera
/// con ellos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_esperar_turno_para_calcular_tiene_limite(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let pase = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    let mut avalancha = lanzar(
        &app,
        TANDA,
        (0..1500).map(|n| {
            (
                format!("198.51.{}.{}", n / 200, n % 200),
                ingreso(&numero(n), ERRADO),
            )
        }),
    );
    let (veces, respuestas) = el_dueno_entra(&app, &pase, &mut avalancha).await;
    let cuenta = contar(&respuestas);
    let errados = cuenta[&401];
    // En una máquina muy rápida alcanzan los turnos para todos.
    let sin_turno = cuenta.get(&503).copied().unwrap_or_default();
    assert_eq!(errados + sin_turno, 1500, "{cuenta:?}");
    prueba.quedan_contados(errados * 3 + veces).await;
}
