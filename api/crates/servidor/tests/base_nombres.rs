//! Spec 018, nombres en el servidor: CA-8 a CA-13. Los textos, los topes y lo que se envía se
//! copian de `contrato/valores.md`. Open Food Facts es siempre un simulador en `127.0.0.1`, que
//! cuenta y guarda lo que recibe: ninguna prueba sale a internet.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use servidor::{Ajustes, Fuente};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const CONTACTO: &str = "inventado@ejemplo.pe";
const LECHE: &str = "7750000000014";
const DIA: u64 = 24 * 60 * 60;
/// Lo que puede tardar como máximo una respuesta (CA-11).
const PLAZO: Duration = Duration::from_millis(3_500);

// --- El simulador ---

/// Qué hace el simulador con un pedido.
#[derive(Clone)]
enum Plan {
    /// Estado, líneas de cabecera de más (cada una con `\r\n`) y cuerpo, con su largo.
    Responde(u16, String, Vec<u8>),
    /// Esos bytes tal cual, y cierra.
    Crudo(Vec<u8>),
    /// Recibe y no contesta nunca.
    Calla,
    /// Cierra sin contestar.
    Corta,
    /// Cabecera y cuerpo de a un byte, con esa pausa: cada byte llega a tiempo, el total no.
    Gotea(Vec<u8>, Duration),
    /// Espera y hace lo otro.
    Tarda(Duration, Box<Plan>),
}

type Guion = dyn Fn(&str, usize) -> Plan + Send + Sync;

struct Simulador {
    direccion: String,
    /// Cada pedido, entero: la primera línea y las cabeceras, y lo que haya venido con ellas.
    recibidos: Arc<Mutex<Vec<String>>>,
    conexiones: Arc<AtomicUsize>,
}

impl Simulador {
    /// `guion` recibe el código pedido y cuántos pedidos van, contando este.
    fn con(guion: impl Fn(&str, usize) -> Plan + Send + Sync + 'static) -> Self {
        let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
        let direccion = format!("http://{}", escucha.local_addr().unwrap());
        let recibidos = Arc::new(Mutex::new(Vec::new()));
        let conexiones = Arc::new(AtomicUsize::new(0));
        let (anotados, contadas) = (Arc::clone(&recibidos), Arc::clone(&conexiones));
        let guion: Arc<Guion> = Arc::new(guion);
        std::thread::spawn(move || {
            for conexion in escucha.incoming() {
                let conexion = conexion.unwrap();
                contadas.fetch_add(1, Ordering::SeqCst);
                let (anotados, guion) = (Arc::clone(&anotados), Arc::clone(&guion));
                std::thread::spawn(move || atender(conexion, &anotados, &*guion));
            }
        });
        Self {
            direccion,
            recibidos,
            conexiones,
        }
    }

    fn siempre(plan: Plan) -> Self {
        Self::con(move |_, _| plan.clone())
    }

    /// Todos los códigos están, con ese nombre.
    fn con_todo(nombre: &'static str) -> Self {
        Self::con(move |codigo, _| encontrado(codigo, json!({ "product_name_es": nombre })))
    }

    fn pedidos(&self) -> usize {
        self.recibidos.lock().unwrap().len()
    }

    fn recibido(&self, n: usize) -> String {
        self.recibidos.lock().unwrap()[n].clone()
    }

    fn fuente(&self) -> Fuente {
        Fuente {
            direccion: self.direccion.clone(),
            contacto: CONTACTO.to_owned(),
        }
    }

    /// Espera a que hayan llegado `cuantos` pedidos.
    async fn llegaron(&self, cuantos: usize) {
        let inicio = Instant::now();
        while self.pedidos() < cuantos {
            assert!(inicio.elapsed() < Duration::from_secs(5), "no preguntó");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
}

fn atender(mut conexion: TcpStream, anotados: &Mutex<Vec<String>>, guion: &Guion) {
    let mut pedido = Vec::new();
    let mut trozo = [0; 4096];
    while !pedido.windows(4).any(|w| w == b"\r\n\r\n") {
        match conexion.read(&mut trozo) {
            Ok(n @ 1..) => pedido.extend_from_slice(&trozo[..n]),
            _ => return,
        }
    }
    let pedido = String::from_utf8_lossy(&pedido).into_owned();
    let codigo = pedido
        .split("/product/")
        .nth(1)
        .and_then(|resto| resto.split(['?', ' ']).next())
        .unwrap_or_default()
        .to_owned();
    let cuantos = {
        let mut anotados = anotados.lock().unwrap();
        anotados.push(pedido);
        anotados.len()
    };
    hacer(conexion, guion(&codigo, cuantos));
}

fn hacer(mut conexion: TcpStream, plan: Plan) {
    // Si quien preguntaba ya colgó, no hay a quién avisar.
    match plan {
        Plan::Responde(estado, cabeceras, cuerpo) => {
            let cabeza = format!(
                "HTTP/1.1 {estado} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
                 Connection: close\r\n{cabeceras}\r\n",
                cuerpo.len()
            );
            let _ = conexion.write_all(&[cabeza.into_bytes(), cuerpo].concat());
        }
        Plan::Crudo(bytes) => {
            let _ = conexion.write_all(&bytes);
        }
        Plan::Calla => std::thread::sleep(Duration::from_secs(60)),
        Plan::Corta => {}
        Plan::Gotea(cuerpo, pausa) => {
            let cabeza = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                cuerpo.len()
            );
            let _ = conexion.write_all(cabeza.as_bytes());
            for byte in cuerpo {
                std::thread::sleep(pausa);
                if conexion.write_all(&[byte]).is_err() {
                    break;
                }
            }
        }
        Plan::Tarda(espera, luego) => {
            std::thread::sleep(espera);
            hacer(conexion, *luego);
        }
    }
}

fn contesta(estado: u16, cuerpo: &str) -> Plan {
    Plan::Responde(estado, String::new(), cuerpo.as_bytes().to_vec())
}

/// Un 200 de ese código con esos campos.
fn respuesta_de(codigo: &str, campos: Value) -> String {
    json!({ "code": codigo, "status": "success", "product": campos }).to_string()
}

fn encontrado(codigo: &str, campos: Value) -> Plan {
    contesta(200, &respuesta_de(codigo, campos))
}

// --- Montaje ---

/// Un código de fábrica de 13 cifras: 775, el número y su dígito de control.
fn fabrica(n: u32) -> String {
    let resto = format!("775{n:09}");
    let suma: u32 = resto
        .bytes()
        .rev()
        .zip([3, 1].into_iter().cycle())
        .map(|(c, peso)| u32::from(c - b'0') * peso)
        .sum();
    format!("{resto}{}", (10 - suma % 10) % 10)
}

fn con_nombres(prueba: &Prueba, sim: &Simulador) -> Router {
    prueba.servidor_con(Ajustes {
        nombres: Some(sim.fuente()),
        ..ajustes(CLAVE)
    })
}

/// Una bodega con su sesión y un servidor que pregunta a `sim`.
async fn montar(prueba: &Prueba, sim: &Simulador) -> (Router, String) {
    let (_, token) = tienda(prueba).await;
    (con_nombres(prueba, sim), token)
}

/// La sesión de la bodega número `n`, que se crea aquí.
async fn otra_bodega(prueba: &Prueba, n: u32) -> String {
    let bodega = format!("0b0de6a0-0000-4000-8000-{:012x}", n + 0x1000);
    let celular = format!("9005{n:05}");
    prueba.cuenta(&bodega, &celular).await;
    prueba.sesion(&celular, &aparato(n + 100), n + 100).await
}

async fn buscar(app: &Router, token: &str, codigo: &str) -> Respuesta {
    let ruta = format!("/v1/nombres/{codigo}");
    pedir(app, "GET", &ruta, Some(token), None).await
}

#[track_caller]
fn es_nombre(respuesta: &Respuesta, nombre: Option<&str>) {
    assert_eq!(respuesta.json(200), json!({ "nombre": nombre }));
}

async fn nombre_de(app: &Router, token: &str, codigo: &str) -> Option<String> {
    let cuerpo = buscar(app, token, codigo).await.json(200);
    cuerpo["nombre"].as_str().map(str::to_owned)
}

/// Como si hubiera pasado ese tiempo, para lo que el servidor cuenta y recuerda.
async fn pasan(segundos: u64) {
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(segundos)).await;
    tokio::time::resume();
}

fn en_una_tarea(app: &Router, token: &str, codigo: &str) -> tokio::task::JoinHandle<Respuesta> {
    let (app, token, codigo) = (app.clone(), token.to_owned(), codigo.to_owned());
    tokio::spawn(async move { buscar(&app, &token, &codigo).await })
}

// --- CA-8: «Nombre que llega», fila por fila ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_nombre_que_llega_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    let campos = |es: &str, general: &str, marcas: &str, cantidad: &str| {
        let mut producto = serde_json::Map::new();
        for (campo, valor) in [
            ("product_name_es", es),
            ("product_name", general),
            ("brands", marcas),
            ("quantity", cantidad),
        ] {
            // Una raya de la tabla es un campo que no viene.
            if valor != "—" {
                producto.insert(campo.to_owned(), valor.into());
            }
        }
        Value::Object(producto)
    };
    let enies = "ñ".repeat(70);
    let sesenta = "ñ".repeat(60);
    let leches = vec!["Leche"; 1_000].join(" ");
    let diez = ["Leche"; 10].join(" ");
    let tabla: Vec<(Value, Option<&str>)> = vec![
        (
            campos("Leche evaporada", "Evaporated milk", "Vaquita", "400 g"),
            Some("Leche evaporada Vaquita 400 g"),
        ),
        (
            campos(
                "Leche evaporada Vaquita 400g",
                "—",
                "Vaquita, Lácteos del Sur",
                "400 g",
            ),
            Some("Leche evaporada Vaquita 400g"),
        ),
        (
            campos("", "Galletas  de   soda 🍪", "Crujix", "6 x 34 g"),
            Some("Galletas de soda Crujix 6 x 34 g"),
        ),
        (campos("—", "Cookies", "—", "—"), Some("Cookies")),
        (
            campos("Jabo\u{301}n de tocador", "—", "M&M's", "90 g"),
            Some("Jab\u{f3}n de tocador M&M's 90 g"),
        ),
        (
            campos("<b>Atún</b>", "Atún en aceite", "—", "170 g"),
            Some("Atún en aceite 170 g"),
        ),
        (
            campos("Galletas &quot;Sol&quot;", "—", "Sol", "100 g"),
            None,
        ),
        (campos("—", "牛奶", "Vaquita", "1 L"), None),
        (campos("—", "—", "Vaquita", "400 g"), None),
        (campos("A", "—", "Vaquita", "400 g"), None),
        (
            campos(
                "Bebida gasificada sabor a fruta con vitaminas y extracto natural de maracuyá",
                "—",
                "Fresca",
                "500 ml",
            ),
            Some("Bebida gasificada sabor a fruta con vitaminas y extracto"),
        ),
        (
            campos(
                "Mermelada de fresa con trozos de fruta y poca azúcar",
                "—",
                "La Huerta Feliz",
                "320 g",
            ),
            Some("Mermelada de fresa con trozos de fruta y poca azúcar 320 g"),
        ),
        (campos(&enies, "—", "—", "—"), Some(&sesenta)),
        (campos(&leches, "—", "—", "—"), Some(&diez)),
        (
            campos("Agua sin gas", "—", "Clara", "aprox. 625 ml"),
            Some("Agua sin gas Clara"),
        ),
        // Un campo que es `null` o no es texto vale como vacío.
        (
            json!({ "product_name_es": null, "product_name": "Cookies", "brands": 7,
                    "quantity": ["400 g"] }),
            Some("Cookies"),
        ),
        (
            json!({ "product_name_es": { "es": "Pan" }, "product_name": null }),
            None,
        ),
        (json!({}), None),
        (Value::Null, None),
    ];
    for (producto, esperado) in tabla {
        let suyo = producto.clone();
        let sim = Simulador::con(move |codigo, _| encontrado(codigo, suyo.clone()));
        let app = con_nombres(&prueba, &sim);
        let respuesta = buscar(&app, &token, LECHE).await;
        assert_eq!(
            respuesta.json(200),
            json!({ "nombre": esperado }),
            "{producto}"
        );
        assert_eq!(sim.pedidos(), 1);
    }
}

// --- CA-9: lo que sale ---

/// La primera línea y las cabeceras, con el nombre en minúsculas y en orden.
fn partes(pedido: &str) -> (String, Vec<String>, String) {
    let (cabeza, cuerpo) = pedido.split_once("\r\n\r\n").unwrap();
    let mut lineas = cabeza.split("\r\n");
    let primera = lineas.next().unwrap().to_owned();
    let mut cabeceras: Vec<String> = lineas
        .map(|linea| {
            let (nombre, valor) = linea.split_once(':').unwrap();
            format!("{}: {}", nombre.to_ascii_lowercase(), valor.trim())
        })
        .collect();
    cabeceras.sort();
    (primera, cabeceras, cuerpo.to_owned())
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_sale_un_solo_pedido_sin_nada_de_nadie(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    // La primera respuesta intenta dejar una galleta.
    let sim = Simulador::con(|codigo, _| {
        Plan::Responde(
            200,
            "Set-Cookie: sesion=abc; Path=/\r\n".to_owned(),
            respuesta_de(codigo, json!({ "product_name_es": "Leche" })).into_bytes(),
        )
    });
    let (app, token) = montar(&prueba, &sim).await;
    let host = sim.direccion.strip_prefix("http://").unwrap().to_owned();
    let pedido = |codigo: &str| {
        Request::builder()
            .uri(format!(
                "/v1/nombres/{codigo}?bodega=Inventada&token=secreto"
            ))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::COOKIE, "galleta=del-celular")
            .header(header::USER_AGENT, "AppDelCelular/9")
            .header(header::REFERER, "https://ejemplo.pe/bodega")
            .header(header::ACCEPT_LANGUAGE, "es-PE")
            .header("x-forwarded-for", "203.0.113.7")
            .body(Body::empty())
            .unwrap()
    };
    let esperadas = |codigo: &str| {
        (
            format!(
                "GET /api/v3.6/product/{codigo}\
                 ?fields=code,product_name_es,product_name,brands,quantity HTTP/1.1"
            ),
            vec![
                "accept: application/json".to_owned(),
                format!("host: {host}"),
                format!("user-agent: MiBodega/0.1.0 ({CONTACTO})"),
            ],
            String::new(),
        )
    };
    es_nombre(&enviar(&app, pedido(LECHE)).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 1);
    assert_eq!(partes(&sim.recibido(0)), esperadas(LECHE));

    // La segunda pregunta no devuelve la galleta. Un UPC de 12 cifras sale con su cero delante,
    // y uno de 8, tal cual.
    for (n, (entra, sale)) in [
        ("036000291452", "0036000291452"),
        ("96385074", "96385074"),
        ("775-0000%20000021", "7750000000021"),
    ]
    .into_iter()
    .enumerate()
    {
        es_nombre(&enviar(&app, pedido(entra)).await, Some("Leche"));
        assert_eq!(sim.pedidos(), n + 2);
        assert_eq!(partes(&sim.recibido(n + 1)), esperadas(sale));
    }
}

// --- CA-10: cuándo no se pregunta ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_sin_preguntar_afuera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con_todo("Leche");
    let (app, token) = montar(&prueba, &sim).await;

    // Empieza en 2: lo creó una tienda. De 13 cifras y de 8.
    for codigo in ["2123450000012", "20000011"] {
        es_nombre(&buscar(&app, &token, codigo).await, None);
    }
    for mal in [
        "7750000000015",
        "96385075",
        "123",
        "77500000000140",
        "leche",
        "775000000001a",
        "%FF",
        "%20",
    ] {
        let respuesta = buscar(&app, &token, mal).await;
        assert_eq!(respuesta.par(), CODIGO_INVALIDO, "{mal}");
        // Sin sesión, el 401 va primero.
        let sin = pedir(&app, "GET", &format!("/v1/nombres/{mal}"), None, None).await;
        assert_eq!(sin.par(), SESION_CERRADA, "{mal}");
    }
    let ruta = format!("/v1/nombres/{LECHE}");
    let sin = pedir(&app, "GET", &ruta, None, None).await;
    assert_eq!(sin.par(), SESION_CERRADA);
    let ajeno = "0".repeat(64);
    assert_eq!(buscar(&app, &ajeno, LECHE).await.par(), SESION_CERRADA);
    assert_eq!(salir(&app, &token).await.estado, 204);
    assert_eq!(buscar(&app, &token, LECHE).await.par(), SESION_CERRADA);
    assert_eq!(sim.conexiones.load(Ordering::SeqCst), 0);
}

/// El vendedor también lo recibe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_vendedor_tambien(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con_todo("Leche");
    let (app, _) = montar(&prueba, &sim).await;
    prueba.vendedor(BODEGA, "900480399").await;
    let vendedor = prueba.sesion("900480399", &aparato(2), 2).await;
    es_nombre(&buscar(&app, &vendedor, LECHE).await, Some("Leche"));
}

// --- CA-11: nunca frena ---

/// Ese guion da `null` en 3.5 segundos o menos, y no se recuerda: se pregunta otra vez.
async fn falla(prueba: Prueba, sim: Simulador) {
    let _turno = sin_vecinos();
    let (app, token) = montar(&prueba, &sim).await;
    for vez in 1..=2 {
        let inicio = Instant::now();
        es_nombre(&buscar(&app, &token, LECHE).await, None);
        let tardo = inicio.elapsed();
        assert!(tardo <= PLAZO, "tardó {tardo:?}");
        assert_eq!(sim.pedidos(), vez);
    }
}

fn leche() -> String {
    respuesta_de(LECHE, json!({ "product_name_es": "Leche" }))
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_no_demora_si_no_contesta(_: PgPoolOptions, conexion: PgConnectOptions) {
    falla(Prueba::nueva(conexion), Simulador::siempre(Plan::Calla)).await;
}

/// Contesta bien, pero pasados los 3 segundos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_no_demora_si_tarda_mas_de_3_segundos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let tarde = Plan::Tarda(
        Duration::from_millis(3_150),
        Box::new(contesta(200, &leche())),
    );
    falla(Prueba::nueva(conexion), Simulador::siempre(tarde)).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_no_demora_con_un_cuerpo_a_cuentagotas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let gotas = Plan::Gotea(leche().into_bytes(), Duration::from_millis(200));
    falla(Prueba::nueva(conexion), Simulador::siempre(gotas)).await;
}

/// Dentro del plazo sí llega, aunque tarde.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_no_demora_y_espera_hasta_3_segundos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let justo = Plan::Tarda(
        Duration::from_millis(2_500),
        Box::new(contesta(200, &leche())),
    );
    let sim = Simulador::siempre(justo);
    let (app, token) = montar(&prueba, &sim).await;
    let inicio = Instant::now();
    es_nombre(&buscar(&app, &token, LECHE).await, Some("Leche"));
    assert!(inicio.elapsed() <= PLAZO);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_corta_sin_contestar(_: PgPoolOptions, conexion: PgConnectOptions) {
    falla(Prueba::nueva(conexion), Simulador::siempre(Plan::Corta)).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_corta_a_medio_cuerpo(_: PgPoolOptions, conexion: PgConnectOptions) {
    // Promete más de lo que manda, aunque lo mandado ya sea la respuesta entera.
    let cuerpo = leche();
    let crudo = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
        cuerpo.len() + 10
    );
    falla(
        Prueba::nueva(conexion),
        Simulador::siempre(Plan::Crudo(crudo.into_bytes())),
    )
    .await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_falla_con_un_error(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    // Un estado que no es 200 no sirve, aunque traiga el producto.
    for estado in [201, 204, 400, 401, 418, 500, 502, 504] {
        let cuerpo = if estado == 204 {
            String::new()
        } else {
            leche()
        };
        let sim = Simulador::siempre(contesta(estado, &cuerpo));
        let app = con_nombres(&prueba, &sim);
        for vez in 1..=2 {
            es_nombre(&buscar(&app, &token, LECHE).await, None);
            assert_eq!(sim.pedidos(), vez, "{estado}");
        }
    }
}

/// La redirección no se sigue: el destino no recibe ni una conexión.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_la_redireccion_no_se_sigue(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    for estado in [301, 302, 303, 307, 308] {
        let destino = Simulador::con_todo("Leche");
        let adonde = format!(
            "Location: {}/api/v3.6/product/{LECHE}\r\n",
            destino.direccion
        );
        let sim = Simulador::siempre(Plan::Responde(estado, adonde, leche().into_bytes()));
        let app = con_nombres(&prueba, &sim);
        for _ in 0..2 {
            es_nombre(&buscar(&app, &token, LECHE).await, None);
        }
        assert_eq!(destino.conexiones.load(Ordering::SeqCst), 0, "{estado}");
        // Un 302 quiere decir que está en otra lista: vale como que no está, y se recuerda.
        assert_eq!(sim.pedidos(), if estado == 302 { 1 } else { 2 }, "{estado}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_contesta_otra_cosa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    let producto = json!({ "product_name_es": "Leche" });
    for cuerpo in [
        String::new(),
        "<html>Mantenimiento</html>".to_owned(),
        format!("{}x", leche()),
        leche()[..leche().len() - 1].to_owned(),
        "[]".to_owned(),
        json!({ "product": producto }).to_string(),
        json!({ "code": 7_750_000_000_014_u64, "product": producto }).to_string(),
        // El producto de otro código.
        respuesta_de("7750000000021", producto.clone()),
        respuesta_de("07750000000014", producto.clone()),
        respuesta_de("", producto.clone()),
    ] {
        let sim = Simulador::siempre(contesta(200, &cuerpo));
        let app = con_nombres(&prueba, &sim);
        for vez in 1..=2 {
            es_nombre(&buscar(&app, &token, LECHE).await, None);
            assert_eq!(sim.pedidos(), vez, "{cuerpo}");
        }
    }
}

/// Una respuesta buena de exactamente ese largo.
fn de_largo(largo: usize) -> Vec<u8> {
    let armar = |relleno: &str| {
        json!({ "code": LECHE, "product": { "product_name_es": "Leche" }, "relleno": relleno })
            .to_string()
    };
    let cuerpo = armar(&"x".repeat(largo - armar("").len()));
    assert_eq!(cuerpo.len(), largo);
    cuerpo.into_bytes()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_lee_64_kb_y_ni_uno_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    for (largo, esperado) in [
        (65_536, Some("Leche")),
        (65_537, None),
        (3 * 1024 * 1024, None),
    ] {
        let cuerpo = de_largo(largo);
        // Con su largo anunciado, y sin anunciarlo: se sabe al llegar.
        let sin_largo = [
            b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec(),
            cuerpo.clone(),
        ]
        .concat();
        for plan in [
            Plan::Responde(200, String::new(), cuerpo.clone()),
            Plan::Crudo(sin_largo),
        ] {
            let sim = Simulador::siempre(plan);
            let app = con_nombres(&prueba, &sim);
            let respuesta = buscar(&app, &token, LECHE).await;
            assert_eq!(
                respuesta.json(200),
                json!({ "nombre": esperado }),
                "{largo}"
            );
        }
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_no_hay_nadie(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    let app = prueba.servidor_con(Ajustes {
        nombres: Some(Fuente {
            direccion: "http://127.0.0.1:1".to_owned(),
            contacto: CONTACTO.to_owned(),
        }),
        ..ajustes(CLAVE)
    });
    let inicio = Instant::now();
    es_nombre(&buscar(&app, &token, LECHE).await, None);
    assert!(inicio.elapsed() <= PLAZO);
}

// --- CA-12: cuánto se pregunta y se recuerda ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_dos_a_la_vez_gastan_una_pregunta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let lento = Simulador::con(|codigo, _| {
        Plan::Tarda(
            Duration::from_millis(500),
            Box::new(encontrado(codigo, json!({ "product_name_es": "Leche" }))),
        )
    });
    let (app, token) = montar(&prueba, &lento).await;
    let otra = otra_bodega(&prueba, 1).await;

    let pedidos: Vec<_> = (0..12)
        .map(|n| en_una_tarea(&app, if n % 2 == 0 { &token } else { &otra }, LECHE))
        .collect();
    for pedido in pedidos {
        es_nombre(&pedido.await.unwrap(), Some("Leche"));
    }
    assert_eq!(lento.pedidos(), 1);
    // Las dos bodegas conservan sus 5: la compartida gastó una sola, de una de ellas.
    let mut preguntadas = 0;
    for (quien, desde) in [(&token, 100), (&otra, 200)] {
        for n in desde..desde + 5 {
            if nombre_de(&app, quien, &fabrica(n)).await.is_some() {
                preguntadas += 1;
            }
        }
    }
    assert_eq!(preguntadas, 9);
}

/// La pregunta compartida que falla tampoco se repite por cada uno que esperaba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_no_demora_a_dos_que_comparten_una_pregunta_sin_respuesta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::siempre(Plan::Calla);
    let (app, token) = montar(&prueba, &sim).await;
    let inicio = Instant::now();
    let primero = en_una_tarea(&app, &token, LECHE);
    let segundo = en_una_tarea(&app, &token, LECHE);
    for pedido in [primero, segundo] {
        es_nombre(&pedido.await.unwrap(), None);
    }
    assert!(inicio.elapsed() <= PLAZO, "{:?}", inicio.elapsed());
    assert_eq!(sim.pedidos(), 1);
}

/// El primero se corta cuando el segundo ya esperaba su respuesta: el segundo no queda colgado.
async fn se_corta_el_primero(prueba: &Prueba, sim: &Simulador, esperado: Option<&str>) {
    let (app, token) = montar(prueba, sim).await;
    let otra = otra_bodega(prueba, 1).await;
    let primero = en_una_tarea(&app, &token, LECHE);
    sim.llegaron(1).await;
    let inicio = Instant::now();
    let segundo = en_una_tarea(&app, &otra, LECHE);
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    assert_eq!(sim.pedidos(), 1);
    primero.abort();
    assert!(matches!(primero.await, Err(e) if e.is_cancelled()));
    let respuesta = segundo.await.unwrap();
    let tardo = inicio.elapsed();
    assert!(tardo <= PLAZO, "tardó {tardo:?}");
    es_nombre(&respuesta, esperado);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_no_demora_a_quien_espera_si_se_corta_el_primero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::siempre(Plan::Calla);
    se_corta_el_primero(&prueba, &sim, None).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_no_demora_y_quien_espera_pregunta_si_se_corta_el_primero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con(|codigo, cuantos| match cuantos {
        1 => Plan::Calla,
        _ => encontrado(codigo, json!({ "product_name_es": "Leche" })),
    });
    se_corta_el_primero(&prueba, &sim, Some("Leche")).await;
    assert_eq!(sim.pedidos(), 2);
}

/// Se corta quien preguntaba y otro sigue en su lugar: quien llega después espera a ese, y no pregunta
/// aparte.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_si_se_corta_el_primero_los_demas_siguen_compartiendo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let contesta_ya = Arc::new(AtomicBool::new(false));
    let puede = Arc::clone(&contesta_ya);
    let sim = Simulador::con(move |codigo, cuantos| {
        if cuantos == 1 {
            return Plan::Calla;
        }
        while !puede.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(2));
        }
        encontrado(codigo, json!({ "product_name_es": "Leche" }))
    });
    let (app, token) = montar(&prueba, &sim).await;
    let otra = otra_bodega(&prueba, 1).await;

    let primero = en_una_tarea(&app, &token, LECHE);
    sim.llegaron(1).await;
    prueba.sin_usar(&otra).await;
    let segundo = en_una_tarea(&app, &otra, LECHE);
    prueba.ya_la_uso(&otra).await;
    primero.abort();
    assert!(matches!(primero.await, Err(e) if e.is_cancelled()));
    // El segundo pregunta en su lugar, y mientras le contestan llega el tercero.
    sim.llegaron(2).await;
    prueba.sin_usar(&token).await;
    let tercero = en_una_tarea(&app, &token, LECHE);
    prueba.ya_la_uso(&token).await;
    contesta_ya.store(true, Ordering::SeqCst);
    for pedido in [segundo, tercero] {
        es_nombre(&pedido.await.unwrap(), Some("Leche"));
    }
    assert_eq!(sim.pedidos(), 2);
}

/// Una pregunta que ya falló no le contesta a quien llega después, aunque todavía haya uno que no
/// recogió esa respuesta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_una_pregunta_contestada_no_sirve_para_quien_llega_despues(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let contesta_ya = Arc::new(AtomicBool::new(false));
    let puede = Arc::clone(&contesta_ya);
    let sim = Simulador::con(move |codigo, cuantos| {
        if cuantos > 1 {
            return encontrado(codigo, json!({ "product_name_es": "Leche" }));
        }
        while !puede.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(2));
        }
        contesta(500, "x")
    });
    let (app, token) = montar(&prueba, &sim).await;
    let otra = otra_bodega(&prueba, 1).await;

    let primero = en_una_tarea(&app, &token, LECHE);
    sim.llegaron(1).await;
    // El segundo avanza solo hasta quedarse esperando; después nadie lo atiende.
    prueba.sin_usar(&otra).await;
    let mut segundo = Box::pin(buscar(&app, &otra, LECHE));
    tokio::select! {
        _ = &mut segundo => panic!("contestó antes de tiempo"),
        () = prueba.ya_la_uso(&otra) => {}
    }
    contesta_ya.store(true, Ordering::SeqCst);
    es_nombre(&primero.await.unwrap(), None);
    es_nombre(&buscar(&app, &token, LECHE).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 2);
    // El segundo recoge la suya sin preguntar otra vez.
    es_nombre(&segundo.await, None);
    assert_eq!(sim.pedidos(), 2);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_una_bodega_pregunta_5_y_lo_recordado_no_gasta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con_todo("Leche");
    let (app, token) = montar(&prueba, &sim).await;
    let otra = otra_bodega(&prueba, 1).await;

    for _ in 0..10 {
        es_nombre(&buscar(&app, &token, &fabrica(1)).await, Some("Leche"));
    }
    assert_eq!(sim.pedidos(), 1);
    for n in 2..=5 {
        es_nombre(&buscar(&app, &token, &fabrica(n)).await, Some("Leche"));
    }
    for n in 6..=9 {
        es_nombre(&buscar(&app, &token, &fabrica(n)).await, None);
    }
    assert_eq!(sim.pedidos(), 5);
    // Lo recordado sirve a todas, también a quien ya no puede preguntar.
    es_nombre(&buscar(&app, &token, &fabrica(3)).await, Some("Leche"));
    es_nombre(&buscar(&app, &otra, &fabrica(3)).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 5);
    // Lo que no se preguntó no se recuerda como que no está: otra bodega sí puede.
    es_nombre(&buscar(&app, &otra, &fabrica(6)).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 6);

    pasan(61).await;
    es_nombre(&buscar(&app, &token, &fabrica(7)).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 7);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_no_demora_con_mil_pedidos_de_veinte_bodegas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con_todo("Leche");
    let (_, token) = tienda(&prueba).await;
    let mut tokens = vec![token];
    for n in 1..20 {
        tokens.push(otra_bodega(&prueba, n).await);
    }
    let app = con_nombres(&prueba, &sim);

    let inicio = Instant::now();
    let mut con_nombre = 0;
    for vuelta in 0..50 {
        let pedidos: Vec<_> = tokens
            .iter()
            .zip(0..)
            .map(|(token, b)| en_una_tarea(&app, token, &fabrica(1 + vuelta * 20 + b)))
            .collect();
        for pedido in pedidos {
            if pedido.await.unwrap().json(200)["nombre"].is_string() {
                con_nombre += 1;
            }
        }
    }
    assert!(
        inicio.elapsed() < Duration::from_secs(60),
        "no fue un minuto"
    );
    assert_eq!(sim.pedidos(), 12);
    assert_eq!(con_nombre, 12);
}

/// Un 403, un 429 o un 503 callan 10 minutos, a todas las bodegas. Lo recordado sigue sirviendo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_403_429_y_503_callan_10_minutos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    let otra = otra_bodega(&prueba, 1).await;
    for estado in [403, 429, 503] {
        let sim = Simulador::con(move |codigo, cuantos| match cuantos {
            2 => contesta(estado, "espera"),
            _ => encontrado(codigo, json!({ "product_name_es": "Leche" })),
        });
        let app = con_nombres(&prueba, &sim);
        es_nombre(&buscar(&app, &token, &fabrica(1)).await, Some("Leche"));
        es_nombre(&buscar(&app, &token, &fabrica(2)).await, None);
        assert_eq!(sim.pedidos(), 2);
        for (quien, n) in [(&token, 3), (&otra, 4), (&otra, 2)] {
            es_nombre(&buscar(&app, quien, &fabrica(n)).await, None);
        }
        es_nombre(&buscar(&app, &otra, &fabrica(1)).await, Some("Leche"));
        assert_eq!(sim.pedidos(), 2, "{estado}: no se calló");
        pasan(10 * 60 - 5).await;
        es_nombre(&buscar(&app, &token, &fabrica(3)).await, None);
        assert_eq!(sim.pedidos(), 2, "{estado}: habló antes de tiempo");
        pasan(6).await;
        // Lo que pidió esperar no se recuerda como que no está.
        es_nombre(&buscar(&app, &token, &fabrica(2)).await, Some("Leche"));
        assert_eq!(sim.pedidos(), 3, "{estado}");
    }
}

/// Un error de otro tipo no calla a nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_500_no_calla(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con(|codigo, cuantos| match cuantos {
        1 => contesta(500, "x"),
        _ => encontrado(codigo, json!({ "product_name_es": "Leche" })),
    });
    let (app, token) = montar(&prueba, &sim).await;
    es_nombre(&buscar(&app, &token, &fabrica(1)).await, None);
    es_nombre(&buscar(&app, &token, &fabrica(2)).await, Some("Leche"));
    es_nombre(&buscar(&app, &token, &fabrica(1)).await, Some("Leche"));
}

/// Un nombre se recuerda 7 días.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_nombre_se_recuerda_7_dias(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con(|codigo, cuantos| {
        let nombre = if cuantos == 1 { "Antes" } else { "Después" };
        encontrado(codigo, json!({ "product_name_es": nombre }))
    });
    let (app, token) = montar(&prueba, &sim).await;
    es_nombre(&buscar(&app, &token, LECHE).await, Some("Antes"));
    pasan(7 * DIA - 60).await;
    es_nombre(&buscar(&app, &token, LECHE).await, Some("Antes"));
    assert_eq!(sim.pedidos(), 1);
    pasan(61).await;
    es_nombre(&buscar(&app, &token, LECHE).await, Some("Después"));
    assert_eq!(sim.pedidos(), 2);
}

/// Que no está (404 o 302), o que su nombre no sirve, se recuerda 1 día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_que_no_hay_nombre_se_recuerda_1_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    let no_esta = json!({ "code": LECHE, "status": "failure" }).to_string();
    let no_sirve = respuesta_de(LECHE, json!({ "product_name_es": "A" }));
    for (estado, cuerpo) in [(404, no_esta), (302, String::new()), (200, no_sirve)] {
        let sim = Simulador::con(move |codigo, cuantos| match cuantos {
            1 => contesta(estado, &cuerpo),
            _ => encontrado(codigo, json!({ "product_name_es": "Leche" })),
        });
        let app = con_nombres(&prueba, &sim);
        es_nombre(&buscar(&app, &token, LECHE).await, None);
        pasan(DIA - 60).await;
        es_nombre(&buscar(&app, &token, LECHE).await, None);
        assert_eq!(sim.pedidos(), 1, "{estado}");
        pasan(61).await;
        es_nombre(&buscar(&app, &token, LECHE).await, Some("Leche"));
        assert_eq!(sim.pedidos(), 2, "{estado}");
    }
}

/// Se recuerdan 5 000 códigos: con el 5 001 sale el más viejo, y solo ese.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_12_se_recuerdan_5000_codigos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let sim = Simulador::con_todo("Leche");
    let (_, token) = tienda(&prueba).await;
    let mut tokens = vec![token];
    for n in 1..30 {
        tokens.push(otra_bodega(&prueba, n).await);
    }
    let app = con_nombres(&prueba, &sim);

    // De 12 en 12, y un minuto entre tandas: ningún tope corta.
    for n in 0..5_000_u32 {
        if n % 12 == 0 {
            pasan(61).await;
        }
        let token = &tokens[n as usize % 30];
        es_nombre(&buscar(&app, token, &fabrica(n)).await, Some("Leche"));
    }
    assert_eq!(sim.pedidos(), 5_000);
    pasan(61).await;
    let token = &tokens[0];
    // Los 5 000 caben: el primero sigue.
    es_nombre(&buscar(&app, token, &fabrica(0)).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 5_000);
    es_nombre(&buscar(&app, token, &fabrica(5_000)).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 5_001);
    for n in [1, 2_500, 4_999, 5_000] {
        es_nombre(&buscar(&app, token, &fabrica(n)).await, Some("Leche"));
    }
    assert_eq!(sim.pedidos(), 5_001);
    es_nombre(&buscar(&app, token, &fabrica(0)).await, Some("Leche"));
    assert_eq!(sim.pedidos(), 5_002);
}

// --- CA-13: el contacto ---

fn arrancar(prueba: &Prueba, nombre: &str, contacto: Option<&str>) -> Programa {
    assert!(std::env::var_os("NOMBRES_CONTACTO").is_none());
    let clave = archivo_de_clave(&format!("{nombre}.clave"), CLAVE);
    let mut extra = vec![("CLAVE_PIN_ARCHIVO", clave.as_str())];
    if let Some(contacto) = contacto {
        extra.push(("NOMBRES_CONTACTO", contacto));
    }
    Programa::arrancar(
        nombre,
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &extra,
    )
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_no_demora_sin_contacto_y_no_hay_nombres(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    for (nombre, contacto) in [("nombres-ausente", None), ("nombres-vacio", Some(""))] {
        let mut programa = arrancar(&prueba, nombre, contacto);
        programa.esperar_que_escuche();
        let ruta = format!("/v1/nombres/{LECHE}");
        let inicio = Instant::now();
        let respuesta = programa.pedir("GET", &ruta, Some(&token), None);
        es_nombre(&respuesta, None);
        // Apagados: no hay a quién esperar.
        assert!(inicio.elapsed() < Duration::from_secs(1), "{nombre}");
        let registro = programa.registro();
        assert!(!registro.contains("Fallo"), "{registro}");
        // Lo demás de la ruta sigue igual.
        let mal = programa.pedir("GET", "/v1/nombres/123", Some(&token), None);
        assert_eq!(mal.par(), CODIGO_INVALIDO);
    }
}

/// Con un contacto bien escrito arranca. No se pregunta ningún código de fábrica: este programa
/// apunta a la dirección de verdad.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_con_un_contacto_bien_escrito_arranca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    let largo = format!("https://ejemplo.pe/{}", "q".repeat(81));
    assert_eq!(largo.len(), 100);
    for (n, contacto) in ["a@b.p", CONTACTO, &largo].into_iter().enumerate() {
        let mut programa = arrancar(&prueba, &format!("nombres-bien-{n}"), Some(contacto));
        programa.esperar_que_escuche();
        let de_tienda = programa.pedir("GET", "/v1/nombres/2123450000012", Some(&token), None);
        es_nombre(&de_tienda, None);
        assert!(!programa.registro().contains(contacto));
    }
}

#[test]
fn ca_13_mal_escrito_no_arranca_y_no_lo_muestra() {
    let clave = archivo_de_clave("nombres-mal.clave", CLAVE);
    let largo = "zqxw".repeat(26)[..101].to_owned();
    for (n, contacto) in [
        "zqxw",
        largo.as_str(),
        "zqxw @ejemplo.pe",
        " zqxw@ejemplo.pe",
        "zqxw@ejemplo.pe ",
        "zqxw(ejemplo.pe",
        "zqxw)ejemplo.pe",
        "zqxw\n@ejemplo.pe",
        "zqxw@ejemplo.pe\n",
        "zqxw\r\nX-Otra: 1",
        "zqxw\t@ejemplo.pe",
        "     ",
    ]
    .into_iter()
    .enumerate()
    {
        let nadie = "postgres://mb_tienda@127.0.0.1:1/mi_bodega";
        let mut programa = Programa::arrancar(
            &format!("nombres-mal-{n}"),
            nadie,
            nadie,
            &[
                ("CLAVE_PIN_ARCHIVO", &clave),
                ("NOMBRES_CONTACTO", contacto),
            ],
        );
        let termino = programa.esperar_que_termine();
        assert!(termino.is_some_and(|e| !e.success()), "{contacto:?}");
        assert_eq!(
            programa.registro(),
            "Error: NOMBRES_CONTACTO no sirve: escribe un correo o una página\n",
            "{contacto:?}"
        );
    }
}

// --- El registro y el proxy ---

/// Marca al proceso hijo de [`ca_13_ningun_registro_lleva_datos_ni_se_usa_proxy`] y le dice dónde está
/// el proxy fingido.
const HIJO: &str = "MB_PRUEBA_DEL_REGISTRO";
const CODIGO_DEL_HIJO: &str = "7750000000021";
const CONTACTO_DEL_HIJO: &str = "zqcontacto@ejemplo.pe";
const NOMBRE_DEL_HIJO: &str = "Zqnombre inventado";

/// Hace pasar cada falla por el servidor. Solo trabaja como hijo, para que su salida se pueda leer;
/// usa la base que creó su padre, que viene en esa variable.
#[test]
fn hijo_del_registro() {
    let Ok(base) = std::env::var(HIJO) else {
        return;
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(pasar_cada_falla(base.parse().unwrap()));
}

async fn pasar_cada_falla(conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = tienda(&prueba).await;
    let bueno = respuesta_de(
        CODIGO_DEL_HIJO,
        json!({ "product_name_es": NOMBRE_DEL_HIJO }),
    );
    let ajeno = respuesta_de("96385074", json!({ "product_name_es": NOMBRE_DEL_HIJO }));
    let adonde = "Location: http://127.0.0.1:1/zqnombre\r\n".to_owned();
    for plan in [
        contesta(200, &bueno),
        contesta(404, &bueno),
        contesta(500, &bueno),
        contesta(403, &bueno),
        contesta(429, &bueno),
        contesta(200, &ajeno),
        contesta(200, &format!("{bueno}{NOMBRE_DEL_HIJO}")),
        Plan::Responde(301, adonde, Vec::new()),
        Plan::Responde(200, String::new(), bueno.repeat(2_000).into_bytes()),
        Plan::Crudo(format!("{CONTACTO_DEL_HIJO} no es HTTP\r\n\r\n").into_bytes()),
        Plan::Corta,
        Plan::Calla,
    ] {
        let sim = Simulador::siempre(plan);
        let app = prueba.servidor_con(Ajustes {
            nombres: Some(Fuente {
                contacto: CONTACTO_DEL_HIJO.to_owned(),
                ..sim.fuente()
            }),
            ..ajustes(CLAVE)
        });
        buscar(&app, &token, CODIGO_DEL_HIJO).await.json(200);
        // Se preguntó al simulador, no al proxy.
        assert_eq!(sim.pedidos(), 1);
    }
    // Control: un cliente sin «sin proxy» sí pasaría por él, así que el proxy fingido sí se ve.
    let sim = Simulador::siempre(Plan::Corta);
    assert!(
        reqwest::Client::new()
            .get(&sim.direccion)
            .send()
            .await
            .is_err()
    );
    assert_eq!(sim.pedidos(), 0);
    println!("EL HIJO TERMINÓ");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_ningun_registro_lleva_datos_ni_se_usa_proxy(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let proxy = Simulador::siempre(Plan::Corta);
    let mut hijo = std::process::Command::new(std::env::current_exe().unwrap());
    hijo.args(["hijo_del_registro", "--exact", "--nocapture"])
        .env(HIJO, prueba.url("mb_migra"))
        .env_remove("NO_PROXY")
        .env_remove("no_proxy");
    for variable in ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        hijo.env(variable, &proxy.direccion);
    }
    let salida = hijo.output().unwrap();
    let registro = [salida.stdout, salida.stderr].concat();
    let registro = String::from_utf8_lossy(&registro);
    assert!(salida.status.success(), "{registro}");
    assert!(registro.contains("EL HIJO TERMINÓ"), "{registro}");
    // Lo que sí se escribe: que falló, sin nada de nadie.
    assert!(registro.matches("Fallo: ").count() >= 8, "{registro}");
    for dato in [
        CODIGO_DEL_HIJO,
        "96385074",
        "zqcontacto",
        "ejemplo.pe",
        "Zqnombre",
        "zqnombre",
    ] {
        assert!(!registro.contains(dato), "el registro lleva «{dato}»");
    }
    // Solo el del control: ninguna pregunta de nombres.
    assert_eq!(proxy.conexiones.load(Ordering::SeqCst), 1, "usó el proxy");
}
