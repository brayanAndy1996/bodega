//! Topes de intentos por celular conocido y por número (spec 003, CA-1 a CA-6).
//!
//! Las cuentas y sus sesiones se siembran en la base; el tiempo pasa moviendo las horas
//! guardadas. Solo cuestan los pedidos que llegan a comparar un PIN.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const BODEGA_NUEVA: &str = "0b0de6a0-0000-4000-8000-00000000000c";
const OTRO_CELULAR: &str = "900480318";
const SIN_CUENTA: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const DESCONOCIDO: &str = "d1590517-0000-4000-8000-000000000009";
const ERRADO: &str = "480219";

const QUINCE_MINUTOS: u64 = 15 * 60;
const UN_DIA: u64 = 24 * 60 * 60;

/// La espera de un bloqueo que acaba de empezar. El minuto de menos es para máquinas lentas.
#[track_caller]
fn recien(espera: u64, bloqueo: u64) {
    assert!(
        (bloqueo - 60..=bloqueo).contains(&espera),
        "espera de {espera} segundos y no de {bloqueo}"
    );
}

/// Ingresa desde un celular que nunca entró, y que en cada pedido dice ser otro.
async fn desconocido(app: &Router, celular: &str, pin: &str, n: usize) -> Respuesta {
    let dispositivo = format!("d1590517-0000-4000-8000-0000000003{n:02}");
    let cuerpo = json!({ "celular": celular, "pin": pin, "dispositivo": dispositivo });
    pedir(app, "POST", "/v1/sesiones", None, Some(cuerpo)).await
}

async fn errores(app: &Router, celular: &str, cuantos: usize) {
    for n in 0..cuantos {
        let r = desconocido(app, celular, ERRADO, n).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "error {n}");
    }
}

async fn errores_con_pase(app: &Router, celular: &str, pase: &str, cuantos: usize) {
    for n in 0..cuantos {
        let r = ingresar_con_pase(app, celular, ERRADO, pase).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "error {n}");
    }
}

/// Envía todos a la vez.
async fn a_la_vez(app: &Router, cuerpos: Vec<serde_json::Value>) -> Vec<Respuesta> {
    let mut pedidos = JoinSet::new();
    for cuerpo in cuerpos {
        let app = app.clone();
        pedidos.spawn(async move { pedir(&app, "POST", "/v1/sesiones", None, Some(cuerpo)).await });
    }
    pedidos.join_all().await
}

// --- CA-1 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cinco_errores_bloquean_solo_ese_celular(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let mio = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    // Otra cuenta que se usa en el mismo celular.
    let de_otra_cuenta = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    // Una sesión cerrada también prueba que el celular ya entró.
    assert_eq!(salir(&app, &otro).await.estado, 204);

    errores_con_pase(&app, CELULAR, &mio, 5).await;
    for _ in 0..3 {
        let r = ingresar_con_pase(&app, CELULAR, PIN, &mio).await;
        recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
    }
    // El 429 va después de los 422, y la sesión abierta no se toca.
    let r = ingresar_con_pase(&app, CELULAR, "12345", &mio).await;
    assert_eq!(r.par(), PIN_INVALIDO);
    assert_eq!(listar(&app, &mio).await.estado, 200);

    ingresar_con_pase(&app, CELULAR, PIN, &otro)
        .await
        .token(201);
    ingresar_con_pase(&app, OTRO_CELULAR, PIN, &de_otra_cuenta)
        .await
        .token(201);
    // Los errores de un celular conocido no bloquean a los demás.
    desconocido(&app, CELULAR, PIN, 0).await.token(201);

    // Faltando un minuto sigue bloqueado; ninguno de los rechazados alargó la espera.
    prueba.pasan("14 minutes").await;
    let r = ingresar_con_pase(&app, CELULAR, PIN, &mio).await;
    assert!(r.espera(DEMASIADOS_INTENTOS) <= 60, "{}", r.texto);

    // Al cumplirse, la cuenta empieza de cero: caben otros cinco errores.
    prueba.pasan("1 minute").await;
    errores_con_pase(&app, CELULAR, &mio, 5).await;
    let r = ingresar_con_pase(&app, CELULAR, PIN, &mio).await;
    recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
    prueba.pasan("15 minutes").await;
    ingresar_con_pase(&app, CELULAR, PIN, &mio).await.token(201);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_un_acierto_deja_la_cuenta_en_cero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mio = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    errores_con_pase(&app, CELULAR, &mio, 4).await;
    let nuevo = ingresar_con_pase(&app, CELULAR, PIN, &mio).await.token(201);
    // El token nuevo y el viejo son del mismo celular: suman juntos.
    errores_con_pase(&app, CELULAR, &mio, 3).await;
    errores_con_pase(&app, CELULAR, &nuevo, 2).await;
    for pase in [&mio, &nuevo] {
        let r = ingresar_con_pase(&app, CELULAR, PIN, pase).await;
        r.espera(DEMASIADOS_INTENTOS);
    }
}

/// Cuenta el celular de la sesión de `pase`, no el que diga el pedido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_dispositivo_del_pedido_no_decide_a_quien_se_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mio = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    let con = async |dispositivo: &str, pin: &str, pase: &str| {
        let mut cuerpo = ingreso_con_pase(CELULAR, pin, pase);
        cuerpo["dispositivo"] = json!(dispositivo);
        pedir(&app, "POST", "/v1/sesiones", None, Some(cuerpo)).await
    };

    for dispositivo in [
        OTRO_DISPOSITIVO,
        DISPOSITIVO,
        DESCONOCIDO,
        OTRO_DISPOSITIVO,
        DESCONOCIDO,
    ] {
        let r = con(dispositivo, ERRADO, &mio).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{dispositivo}");
    }
    for dispositivo in [DISPOSITIVO, OTRO_DISPOSITIVO, DESCONOCIDO] {
        con(dispositivo, PIN, &mio)
            .await
            .espera(DEMASIADOS_INTENTOS);
    }
    con(DISPOSITIVO, PIN, &otro).await.token(201);
}

/// «Dentro de 24 horas»: vale para el tope del celular y para el del número.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_ca_02_los_errores_de_ayer_se_olvidan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mio = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    errores_con_pase(&app, CELULAR, &mio, 3).await;
    errores(&app, CELULAR, 3).await;
    prueba.pasan("23 hours").await;
    errores_con_pase(&app, CELULAR, &mio, 1).await;
    errores(&app, CELULAR, 1).await;
    // Los tres primeros cumplen un día: quedan uno de cada uno, y caben cuatro más.
    prueba.pasan("1 hour").await;
    errores_con_pase(&app, CELULAR, &mio, 4).await;
    errores(&app, CELULAR, 4).await;
    let r = ingresar_con_pase(&app, CELULAR, PIN, &mio).await;
    recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
    let r = desconocido(&app, CELULAR, PIN, 0).await;
    recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
}

// --- CA-2 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_tope_de_los_desconocidos_es_por_numero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let conocido = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    // El mismo número escrito de cinco formas, desde cinco celulares y cinco conexiones.
    let cinco_errores = async || {
        for (n, celular) in [
            "900480317",
            "+51 900 480 317",
            "51900480317",
            "(900) 480-317",
            "\u{202a}+51 900\u{2011}480\u{2011}317\u{202c}",
        ]
        .into_iter()
        .enumerate()
        {
            let app = desde(&app, &format!("198.51.100.{n}"));
            let r = desconocido(&app, celular, ERRADO, n).await;
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{celular}");
        }
    };
    let entra_el_conocido = async || {
        ingresar_con_pase(&app, CELULAR, PIN, &conocido)
            .await
            .token(201);
    };

    cinco_errores().await;
    for celular in [CELULAR, "+51 900.480.317"] {
        let r = desconocido(&desde(&app, "203.0.113.7"), celular, PIN, 9).await;
        recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
    }
    entra_el_conocido().await;

    // El décimo error en un día llena los dos topes: se informa el de 24 horas.
    prueba.pasan("15 minutes").await;
    cinco_errores().await;
    let r = desconocido(&app, CELULAR, PIN, 9).await;
    recien(r.espera(DEMASIADOS_INTENTOS), UN_DIA);
    entra_el_conocido().await;

    prueba.pasan("23 hours 59 minutes").await;
    let r = desconocido(&app, CELULAR, PIN, 9).await;
    assert!(r.espera(DEMASIADOS_INTENTOS) <= 60, "{}", r.texto);
    prueba.pasan("1 minute").await;
    // Los dos empiezan de cero: el quinto error bloquea 15 minutos, no 24 horas.
    cinco_errores().await;
    let r = desconocido(&app, CELULAR, PIN, 9).await;
    recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
    prueba.pasan("15 minutes").await;
    desconocido(&app, CELULAR, PIN, 9).await.token(201);
}

/// Un acierto desde un celular nuevo devuelve solo su intento: si dejara la cuenta en cero, el
/// dueño entrando borraría lo que lleva un atacante.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_un_acierto_no_borra_los_errores_del_numero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;

    errores(&app, CELULAR, 4).await;
    for n in 0..3 {
        desconocido(&app, CELULAR, PIN, n).await.token(201);
    }
    errores(&app, CELULAR, 1).await;
    let r = desconocido(&app, CELULAR, PIN, 0).await;
    recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
}

// --- CA-3 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_pase_que_no_sirve_es_de_un_desconocido(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    // El número fue antes de otra persona, ya retirada.
    prueba.cuenta(OTRA_BODEGA, CELULAR).await;
    let de_antes = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    prueba.sql("UPDATE usuarios SET activo = false").await;
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.cuenta(BODEGA_NUEVA, OTRO_CELULAR).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    let olvidado = prueba.sesion(CELULAR, DISPOSITIVO, 3).await;
    prueba
        .sql("UPDATE sesiones SET conocido = false WHERE huella = sha256('0000000000000000000000000000000000000000000000000000000000000003')")
        .await;
    let bueno = prueba.sesion(CELULAR, DISPOSITIVO, 0xabc).await;

    let huella: String = Sha256::digest(&bueno)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut pases = vec![
        ("sin pase", None),
        ("nulo", Some(json!(null))),
        ("vacío", Some(json!(""))),
        ("inventado", Some(json!("f".repeat(64)))),
        ("de otra cuenta", Some(json!(ajeno))),
        ("de quien tuvo antes el número", Some(json!(de_antes))),
        (
            "de un celular que dejó de ser conocido",
            Some(json!(olvidado)),
        ),
        ("la huella guardada", Some(json!(huella))),
        ("en mayúsculas", Some(json!(bueno.to_uppercase()))),
        ("cortado", Some(json!(&bueno[1..]))),
        ("con un espacio", Some(json!(format!("{bueno} ")))),
        ("muy largo", Some(json!("a".repeat(8000)))),
        ("con un nulo dentro", Some(json!("\u{0}"))),
    ]
    .into_iter()
    .map(|(caso, pase)| {
        // Siempre con el `dispositivo` del celular conocido: copiarlo no sirve.
        let mut cuerpo = ingreso(CELULAR, ERRADO);
        if let Some(pase) = pase {
            cuerpo["pase"] = pase;
        }
        (caso, cuerpo)
    })
    .collect::<Vec<_>>();

    // Todos suman a la cuenta del número: ninguno pasa del quinto error.
    for (n, (caso, cuerpo)) in pases.iter().enumerate() {
        let r = pedir(&app, "POST", "/v1/sesiones", None, Some(cuerpo.clone())).await;
        if n < 5 {
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{caso}");
        } else {
            assert_eq!(r.estado, 429, "{caso}: {}", r.texto);
        }
    }
    for (caso, cuerpo) in &mut pases {
        cuerpo["pin"] = json!(PIN);
        let r = pedir(&app, "POST", "/v1/sesiones", None, Some(cuerpo.clone())).await;
        assert_eq!(r.estado, 429, "{caso}: {}", r.texto);
        r.espera(DEMASIADOS_INTENTOS);
    }
    // El de verdad entra, y ninguno de esos errores se le anotó.
    errores_con_pase(&app, CELULAR, &bueno, 4).await;
    ingresar_con_pase(&app, CELULAR, PIN, &bueno)
        .await
        .token(201);
}

// --- CA-4 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cincuenta_errores_a_la_vez_son_cinco_comprobados(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let conocido = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let formas = ["900480317", "+51 900 480 317", "900-480-317"];
    let desconocidos = (0..50).map(|n| ingreso(formas[n % 3], ERRADO)).collect();
    let conocidos = (0..50)
        .map(|n| ingreso_con_pase(formas[n % 3], ERRADO, &conocido))
        .collect();

    for (quien, cuerpos) in [("desconocido", desconocidos), ("conocido", conocidos)] {
        let mut comprobados = 0;
        for r in a_la_vez(&app, cuerpos).await {
            if r.estado == 401 {
                assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{quien}");
                comprobados += 1;
            } else {
                recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
            }
        }
        assert_eq!(comprobados, 5, "{quien}");
    }

    // Un servidor recién arrancado no sabe nada de antes: lo lee de la base.
    let reiniciado = prueba.servidor(CLAVE, false);
    let r = ingresar(&reiniciado, CELULAR, PIN).await;
    r.espera(DEMASIADOS_INTENTOS);
    let r = ingresar_con_pase(&reiniciado, CELULAR, PIN, &conocido).await;
    r.espera(DEMASIADOS_INTENTOS);
}

/// A un error del bloqueo, ocho aciertos a la vez entran todos: se cuentan antes de comparar,
/// pero de uno en uno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_ocho_ingresos_correctos_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let conocido = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    errores(&app, CELULAR, 4).await;
    errores_con_pase(&app, CELULAR, &conocido, 4).await;

    for cuerpo in [
        ingreso(CELULAR, PIN),
        ingreso_con_pase(CELULAR, PIN, &conocido),
    ] {
        let respuestas = a_la_vez(&app, vec![cuerpo; 8]).await;
        let estados: Vec<u16> = respuestas.iter().map(|r| r.estado).collect();
        assert_eq!(estados, [201; 8], "{}", respuestas[0].texto);
    }
    // Ninguno quedó contado como error, y los de antes siguen en la cuenta del número.
    errores(&app, CELULAR, 1).await;
    ingresar(&app, CELULAR, PIN)
        .await
        .espera(DEMASIADOS_INTENTOS);
    errores_con_pase(&app, CELULAR, &conocido, 4).await;
    ingresar_con_pase(&app, CELULAR, PIN, &conocido)
        .await
        .token(201);
}

// --- CA-5 ---
// Los tiempos se comparan en `base_acceso.rs`.

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_la_serie_no_dice_si_el_numero_tiene_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let ajeno = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    // Cada respuesta sin sus segundos, y con ellos en minutos: bloqueo corto o largo.
    let serie = async |app: &Router, celular: &str, pase: Option<&str>| {
        let mut cuerpo = ingreso(celular, ERRADO);
        cuerpo["pase"] = json!(pase);
        let r = pedir(app, "POST", "/v1/sesiones", None, Some(cuerpo)).await;
        let mut visto = r.json(r.estado);
        let espera = visto
            .as_object_mut()
            .unwrap()
            .remove("espera_segundos")
            .map(|s| s.as_u64().unwrap().div_ceil(60));
        (r.estado, visto.to_string(), espera)
    };
    let (con, sin) = (desde(&app, "198.51.100.1"), desde(&app, "198.51.100.2"));
    let inventado = "e".repeat(64);
    let mut series = [Vec::new(), Vec::new()];
    // Tres tandas de 8: bloqueo de 15 minutos, de 24 horas, y otra vez de cero.
    for pausa in ["15 minutes", "24 hours", "0 minutes"] {
        for n in 0..8 {
            // Con pase o sin él, quien no es conocido ve lo mismo.
            let pase = (n % 2 == 1).then_some(inventado.as_str());
            series[0].push(serie(&con, CELULAR, pase).await);
            let pase = (n % 2 == 1).then_some(ajeno.as_str());
            series[1].push(serie(&sin, SIN_CUENTA, pase).await);
        }
        prueba.pasan(pausa).await;
    }
    let [con, sin] = series;
    assert_eq!(con, sin);
    let estados: Vec<u16> = con.iter().map(|(estado, ..)| *estado).collect();
    assert_eq!(
        estados,
        [[401, 401, 401, 401, 401, 429, 429, 429]; 3].concat()
    );
    let minutos: Vec<_> = [5, 13, 21].map(|n| con[n].2.unwrap()).into();
    assert_eq!(minutos, [15, 24 * 60, 15]);
}

// --- CA-6 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_repetir_un_registro_no_evita_el_tope(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let conocido = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let antes = prueba.foto_sin_intentos().await;

    for n in 0..3 {
        let app = desde(&app, &format!("198.51.100.{n}"));
        let r = registrar(&app, BODEGA, registro("Bodega", CELULAR, ERRADO)).await;
        assert_eq!(r.par(), CELULAR_REGISTRADO);
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    errores(&app, CELULAR, 2).await;
    for pin in [ERRADO, PIN] {
        let r = ingresar(&app, CELULAR, pin).await;
        recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
        let r = registrar(&app, BODEGA, registro("Bodega", CELULAR, pin)).await;
        recien(r.espera(DEMASIADOS_INTENTOS), QUINCE_MINUTOS);
    }
    ingresar_con_pase(&app, CELULAR, PIN, &conocido)
        .await
        .token(201);

    // Esos 429 devuelven el cupo de registros: once seguidos dan siempre lo mismo, y desde esa
    // conexión todavía se registra una bodega.
    let vecino = desde(&app, "203.0.113.7");
    for _ in 0..11 {
        let r = registrar(&vecino, BODEGA, registro("Bodega", CELULAR, PIN)).await;
        r.espera(DEMASIADOS_INTENTOS);
    }
    let r = registrar(&vecino, BODEGA_NUEVA, registro("Otra", OTRO_CELULAR, PIN)).await;
    r.token(201);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_repetir_con_el_pin_correcto_no_gasta_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    registrar(&app, BODEGA, registro_ca_01()).await.token(201);
    errores(&app, CELULAR, 4).await;

    // Más veces que el cupo de registros, y a un error del bloqueo del número.
    for _ in 0..11 {
        let r = registrar(&app, BODEGA, registro_ca_01()).await;
        assert_eq!(r.json(200)["bodega"]["id"], BODEGA);
    }
    // El cupo sigue en uno de diez: caben nueve más, y no diez.
    for n in 0..9 {
        let bodega = format!("0b0de6a0-0000-4000-8000-0000000001{n:02}");
        let cuerpo = registro("Otra", &format!("9004804{n:02}"), PIN);
        registrar(&app, &bodega, cuerpo).await.token(201);
    }
    let r = registrar(&app, BODEGA_NUEVA, registro("Otra", OTRO_CELULAR, PIN)).await;
    r.espera(REGISTROS_FRENADOS);
    // Y la del número sigue en cuatro.
    errores(&app, CELULAR, 1).await;
    ingresar(&app, CELULAR, PIN)
        .await
        .espera(DEMASIADOS_INTENTOS);
}

/// Los topes del número son de quien prueba su PIN. Un registro que no lo compara no los gasta,
/// y un número bloqueado que no tiene cuenta puede registrarse.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_registro_que_no_compara_el_pin_no_usa_los_topes_del_numero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    for _ in 0..6 {
        let r = registrar(&app, BODEGA_NUEVA, registro("Otra", CELULAR, PIN)).await;
        assert_eq!(r.par(), CELULAR_REGISTRADO);
    }
    ingresar(&app, CELULAR, PIN).await.token(201);

    errores(&app, SIN_CUENTA, 5).await;
    ingresar(&app, SIN_CUENTA, PIN)
        .await
        .espera(DEMASIADOS_INTENTOS);
    let r = registrar(&app, BODEGA_NUEVA, registro("Otra", SIN_CUENTA, PIN)).await;
    r.token(201);
}
