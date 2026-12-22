//! Registro e ingreso sin base de datos (spec 002): lo que se rechaza antes de
//! consultarla, qué pasa si está caída y con qué clave arranca el servidor.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::net::TcpListener;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::json;
use tokio::task::JoinSet;

const TIENDA: &str = "postgres://mb_tienda@127.0.0.1:1/mi_bodega";
const PLATAFORMA: &str = "postgres://mb_plataforma@127.0.0.1:1/mi_bodega";

fn con_cuerpo(metodo: &str, ruta: &str, cuerpo: impl Into<Body>) -> Request<Body> {
    Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json")
        .body(cuerpo.into())
        .unwrap()
}

#[tokio::test]
async fn ca_02_el_registro_informa_el_primer_error() {
    let app = sin_base();
    let largo = "ñ".repeat(41);
    for (nombre, celular, pin, esperado) in [
        // En orden: nombre, celular y PIN, aunque lo demás también esté mal.
        ("¡!", "887654321", "12345", NOMBRE_INVALIDO),
        ("Bodega", "887654321", "12345", CELULAR_INVALIDO),
        ("Bodega", "887654321", "123456", CELULAR_INVALIDO),
        ("Bodega", CELULAR, "12345", PIN_INVALIDO),
        ("Bodega", CELULAR, "123456", PIN_FACIL),
        // Cada dato por separado.
        ("   ", CELULAR, PIN, NOMBRE_INVALIDO),
        (&largo, CELULAR, PIN, NOMBRE_INVALIDO),
        ("Bodega\u{0}", CELULAR, PIN, NOMBRE_INVALIDO),
        ("Bodega", "0051987654321", PIN, CELULAR_INVALIDO),
        ("Bodega", CELULAR, "48021\u{ff16}", PIN_INVALIDO),
        ("Bodega", CELULAR, "480480", PIN_FACIL),
        ("Bodega", "+51 900-480-317", "480317", PIN_FACIL),
    ] {
        let respuesta = registrar(&app, BODEGA, registro(nombre, celular, pin)).await;
        assert_eq!(respuesta.par(), esperado, "{nombre} {celular} {pin}");
    }
}

#[tokio::test]
async fn ca_02_el_ingreso_informa_el_primer_error() {
    let app = sin_base();
    for (celular, pin, esperado) in [
        ("887654321", "12345", CELULAR_INVALIDO),
        ("", PIN, CELULAR_INVALIDO),
        (CELULAR, "12345", PIN_INVALIDO),
        (CELULAR, "48021a", PIN_INVALIDO),
    ] {
        let respuesta = ingresar(&app, celular, pin).await;
        assert_eq!(respuesta.par(), esperado, "{celular} {pin}");
    }
}

#[tokio::test]
async fn ca_10_un_cuerpo_mal_hecho_da_400_sin_repetirlo() {
    let app = sin_base();
    let ruta = format!("/v1/bodegas/{BODEGA}");
    // Sirven para las dos rutas: un ingreso con un dato de más no es un error.
    let cuerpos = [
        String::new(),
        "{".to_owned(),
        "no es json 900480317".to_owned(),
        "null".to_owned(),
        json!([registro("Bodega", CELULAR, PIN)]).to_string(),
        json!({ "nombre": "Bodega", "celular": CELULAR, "dispositivo": DISPOSITIVO }).to_string(),
        json!({ "nombre": "Bodega", "celular": 900480317, "pin": PIN, "dispositivo": DISPOSITIVO })
            .to_string(),
        json!({ "nombre": "Bodega", "celular": CELULAR, "pin": 480216, "dispositivo": DISPOSITIVO })
            .to_string(),
        json!({ "nombre": "Bodega", "celular": CELULAR, "pin": PIN, "dispositivo": CELULAR })
            .to_string(),
        json!({ "nombre": "Bodega", "celular": CELULAR, "pin": PIN }).to_string(),
    ];
    for (metodo, ruta) in [("PUT", ruta.as_str()), ("POST", "/v1/sesiones")] {
        for cuerpo in &cuerpos {
            let respuesta = enviar(&app, con_cuerpo(metodo, ruta, cuerpo.clone())).await;
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{metodo} {cuerpo}");
        }
        let roto = vec![b'"', 0xff, 0xfe, b'"'];
        let respuesta = enviar(&app, con_cuerpo(metodo, ruta, roto)).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{metodo} sin UTF-8");

        // Sin decir que es JSON tampoco cumple el contrato.
        let texto = Request::builder()
            .method(metodo)
            .uri(ruta)
            .body(Body::from(registro("Bodega", CELULAR, PIN).to_string()))
            .unwrap();
        let respuesta = enviar(&app, texto).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{metodo} sin tipo");
    }
}

#[tokio::test]
async fn ca_10_un_identificador_invalido_da_400_antes_que_lo_demas() {
    let app = sin_base();
    for id in [
        "900480317",
        "%20",
        "%FF",
        "0b0de6a0-0000-4000-8000-00000000000",
    ] {
        // El nombre también está mal: el 400 va primero.
        let respuesta = registrar(&app, id, registro("¡!", CELULAR, PIN)).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{id}");
    }
}

#[tokio::test]
async fn ca_10_el_cuerpo_puede_medir_16_kib_y_ni_un_byte_mas() {
    let app = sin_base();
    let ruta = format!("/v1/bodegas/{BODEGA}");
    // Un celular inválido basta para saber que el cuerpo se leyó entero.
    let cuerpo = registro("Bodega", "1", PIN).to_string();
    for (metodo, ruta) in [("PUT", ruta.as_str()), ("POST", "/v1/sesiones")] {
        for (medida, esperado) in [(16_384, CELULAR_INVALIDO), (16_385, PEDIDO_INVALIDO)] {
            let relleno = format!("{cuerpo:<medida$}");
            assert_eq!(relleno.len(), medida);
            let respuesta = enviar(&app, con_cuerpo(metodo, ruta, relleno)).await;
            assert_eq!(respuesta.par(), esperado, "{metodo} de {medida} bytes");
        }
    }
}

/// Todas las rutas a la vez, para que la espera sea una sola.
async fn comprobar_503(puerto: u16) {
    let app = con_base_en(puerto);
    let token = "a".repeat(64);
    let registro_bodega = format!("/v1/bodegas/{BODEGA}");
    let ruta_producto = "/v1/productos/94094c70-0000-4000-8000-000000000001";
    let mut pedidos = JoinSet::new();
    for (metodo, ruta, token, cuerpo) in [
        (
            "PUT",
            registro_bodega.as_str(),
            None,
            Some(registro_ca_01()),
        ),
        ("POST", "/v1/sesiones", None, Some(ingreso(CELULAR, PIN))),
        ("DELETE", "/v1/sesiones/actual", Some(&token), None),
        ("GET", "/v1/productos", Some(&token), None),
        ("GET", "/v1/productos?desde=5", Some(&token), None),
        ("PUT", ruta_producto, Some(&token), Some(leche())),
        ("GET", &ruta_dueno(1), Some(&token), None),
        (
            "PUT",
            &ruta_dueno(1),
            Some(&token),
            Some(json!({ "datos": leche(), "costo": 380 })),
        ),
        ("PUT", &ruta_llegada(1), Some(&token), Some(llegada(1, 50))),
        (
            "PUT",
            &ruta_compra(2),
            Some(&token),
            Some(compra(llegada(1, 50), Some(1000), None)),
        ),
        (
            "PUT",
            &ruta_correccion(1),
            Some(&token),
            Some(correccion(1, 0, 40, None)),
        ),
        (
            "PUT",
            &ruta_venta(1),
            Some(&token),
            Some(venta(&[linea(1, 1, 450)], yape(), 450)),
        ),
        (
            "PUT",
            "/v1/pin",
            Some(&token),
            Some(json!({ "actual": PIN, "nuevo": "480217" })),
        ),
    ] {
        let (app, ruta, token) = (app.clone(), ruta.to_owned(), token.cloned());
        pedidos.spawn(async move {
            let inicio = Instant::now();
            let respuesta = pedir(&app, metodo, &ruta, token.as_deref(), cuerpo).await;
            (format!("{metodo} {ruta}"), respuesta, inicio.elapsed())
        });
    }
    for (pedido, respuesta, espera) in pedidos.join_all().await {
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{pedido}");
        assert!(espera <= Duration::from_secs(3), "{pedido}: {espera:?}");
    }
}

#[tokio::test]
async fn ca_10_da_503_a_tiempo_si_la_base_rechaza_la_conexion() {
    comprobar_503(1).await;
}

#[tokio::test]
async fn ca_10_da_503_a_tiempo_si_la_base_no_contesta() {
    // Acepta la conexión y calla, como una base colgada.
    let mudo = TcpListener::bind("127.0.0.1:0").unwrap();
    comprobar_503(mudo.local_addr().unwrap().port()).await;
}

const CLAVE_DE_31: &str = "clave-corta-inventada-de-31-car";
const CLAVE_DE_32: &str = "clave-justa-inventada-de-32-cars";

#[test]
fn ca_11_la_clave_mide_32_bytes_o_mas() {
    assert_eq!((CLAVE_DE_31.len(), CLAVE_DE_32.len()), (31, 32));
    let rutas = |clave: &str| {
        let url = |texto: &str| secrecy::SecretString::from(texto.to_owned());
        let base = datos::Base::perezosa(&url(TIENDA), &url(PLATAFORMA)).unwrap();
        servidor::rutas(base, ajustes(clave))
    };
    // Los grupos de conexiones necesitan un reactor, aunque no se conecten.
    let _reactor = tokio::runtime::Runtime::new().unwrap();
    let _dentro = _reactor.enter();
    let error = rutas(CLAVE_DE_31).err().unwrap();
    assert_eq!(
        error.to_string(),
        "la clave de los PIN debe tener 32 caracteres o más"
    );
    assert!(rutas("").is_err());
    assert!(rutas(CLAVE_DE_32).is_ok());
    // Se cuentan bytes, no letras: la ñ vale dos.
    assert!(rutas(&"ñ".repeat(16)).is_ok());
    assert!(rutas(&format!("{}a", "ñ".repeat(15))).is_err());
}

#[test]
fn ca_11_sin_clave_el_programa_no_arranca_y_dice_por_que() {
    // El salto de línea del final no cuenta como parte de la clave.
    let corta = archivo_de_clave("ca11-corta.clave", &format!("{CLAVE_DE_31}\n"));
    let no_existe = archivo("ca11-no-existe.clave");
    let no_existe = no_existe.to_str().unwrap();
    for (nombre, extra, razon) in [
        ("ca11-sin", vec![], "CLAVE_PIN_ARCHIVO"),
        (
            "ca11-corta",
            vec![("CLAVE_PIN_ARCHIVO", corta.as_str())],
            "32 caracteres",
        ),
        (
            "ca11-no-existe",
            vec![("CLAVE_PIN_ARCHIVO", no_existe)],
            "ca11-no-existe.clave",
        ),
    ] {
        let mut programa = Programa::arrancar(nombre, TIENDA, PLATAFORMA, &extra);
        let estado = programa.esperar_que_termine();
        let registro = programa.registro();
        assert!(
            estado.is_some_and(|e| !e.success()),
            "{nombre} debía terminar con error: {registro}"
        );
        assert!(registro.contains(razon), "{nombre}: {registro}");
        assert!(!registro.contains(CLAVE_DE_31), "{nombre}: {registro}");
    }
}

#[test]
fn ca_11_con_una_clave_de_32_el_programa_arranca() {
    let clave = archivo_de_clave("ca11-justa.clave", CLAVE_DE_32);
    let extra = [("CLAVE_PIN_ARCHIVO", clave.as_str())];
    let mut programa = Programa::arrancar("ca11-justa", TIENDA, PLATAFORMA, &extra);
    programa.esperar_que_escuche();
    assert!(!programa.registro().contains(CLAVE_DE_32));
}

// --- Spec 003 ---

/// En `PUT /v1/pin` el cuerpo mal hecho va antes que la sesión, y la sesión antes que los PIN.
#[tokio::test]
async fn ca_12_cambiar_el_pin_pide_un_cuerpo_y_una_sesion() {
    let app = sin_base();
    let falso = "a".repeat(63);
    for cuerpo in [
        String::new(),
        "{".to_owned(),
        "null".to_owned(),
        json!({ "actual": PIN }).to_string(),
        json!({ "nuevo": PIN }).to_string(),
        json!({ "actual": PIN, "nuevo": 480219 }).to_string(),
        json!({ "actual": PIN, "nuevo": null }).to_string(),
        format!(
            "{:<16385}",
            json!({ "actual": PIN, "nuevo": "480219" }).to_string()
        ),
    ] {
        let mut pedido = con_cuerpo("PUT", "/v1/pin", cuerpo.clone());
        let valor = format!("Bearer {falso}").parse().unwrap();
        pedido.headers_mut().insert(header::AUTHORIZATION, valor);
        for pedido in [con_cuerpo("PUT", "/v1/pin", cuerpo.clone()), pedido] {
            let respuesta = enviar(&app, pedido).await;
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{cuerpo:.80}");
        }
    }
    for (actual, nuevo) in [(PIN, "480219"), ("1", "1"), (PIN, PIN), (PIN, "123456")] {
        let cuerpo = json!({ "actual": actual, "nuevo": nuevo });
        let pedido = con_cuerpo("PUT", "/v1/pin", cuerpo.to_string());
        let respuesta = enviar(&app, pedido).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "sin token: {cuerpo}");
        let respuesta = cambiar_pin(&app, &falso, actual, nuevo).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "token cortado: {cuerpo}");
    }
}

/// Con el proxy mal escrito todos los celulares parecerían uno solo: es mejor no arrancar.
#[test]
fn ca_09_con_el_proxy_mal_escrito_el_programa_no_arranca() {
    let clave = archivo_de_clave("ca09-mal.clave", CLAVE);
    for (n, proxy) in [
        "proxy.interno",
        "192.0.2.1:443",
        "192.0.2.0/24",
        "192.0.2.1,192.0.2.2",
        "*",
    ]
    .into_iter()
    .enumerate()
    {
        let extra = [
            ("CLAVE_PIN_ARCHIVO", clave.as_str()),
            ("PROXY_DE_CONFIANZA", proxy),
        ];
        let nombre = format!("ca09-mal-{n}");
        let mut programa = Programa::arrancar(&nombre, TIENDA, PLATAFORMA, &extra);
        let estado = programa.esperar_que_termine();
        let registro = programa.registro();
        assert!(
            estado.is_some_and(|e| !e.success()),
            "«{proxy}» debía terminar con error: {registro}"
        );
        assert!(
            registro.contains("PROXY_DE_CONFIANZA no es una dirección"),
            "«{proxy}»: {registro}"
        );
    }
    for (n, proxy) in ["192.0.2.1", "2001:db8::1"].into_iter().enumerate() {
        let extra = [
            ("CLAVE_PIN_ARCHIVO", clave.as_str()),
            ("PROXY_DE_CONFIANZA", proxy),
        ];
        let nombre = format!("ca09-bien-{n}");
        let mut programa = Programa::arrancar(&nombre, TIENDA, PLATAFORMA, &extra);
        programa.esperar_que_escuche();
    }
}
