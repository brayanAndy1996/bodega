//! Montaje de las pruebas del servidor: base, pedidos, conexiones fingidas, errores esperados y
//! la comprobación de saldos, ventas, anulaciones, deudas y resúmenes que corre al terminar cada prueba
//! con base.
// Cada archivo de pruebas usa solo una parte.
#![allow(dead_code)]

pub mod compras;
pub mod fotos;
pub mod panel;
pub mod pin;
pub mod solo_ver;
pub mod vendedores;

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use axum::{Extension, Router};
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use servidor::{Ajustes, Extremo};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, ConnectOptions, Connection, PgConnection, Row};
use tokio::task::JoinHandle;
use tower::ServiceExt;

pub const CLAVE: &str = "clave-inventada-solo-para-pruebas";

pub const BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000a";
pub const DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000001";
pub const CELULAR: &str = "900480317";
pub const PIN: &str = "480216";

/// [`PIN`] cifrado con [`CLAVE`]: sembrar una cuenta con él no cuesta un cálculo.
pub const HASH_DE_PIN: &str = "$argon2id$v=19$m=19456,t=2,p=1$Nsf8PBs/9mYlRc2FupSEyw$MlH/o3GlcGChUCIawB0DQrljJs3cmHzftRs1pXG4J1I";

/// Estado y cuerpo de los errores, copiados de `contrato/valores.md`.
pub type Fallo = (u16, &'static str);
pub const PEDIDO_INVALIDO: Fallo = (
    400,
    r#"{"codigo":"pedido_invalido","mensaje":"La app envió algo que el servidor no entiende. Actualiza la app."}"#,
);
pub const CREDENCIALES_INVALIDAS: Fallo = (
    401,
    r#"{"codigo":"credenciales_invalidas","mensaje":"El celular o el PIN no son correctos."}"#,
);
pub const SESION_CERRADA: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Vuelve a entrar con tu celular y tu PIN."}"#,
);
pub const CELULAR_REGISTRADO: Fallo = (
    409,
    r#"{"codigo":"celular_registrado","mensaje":"Ese celular ya tiene una cuenta. Toca «Ya tengo cuenta»."}"#,
);
pub const NOMBRE_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"nombre_invalido","mensaje":"Escribe el nombre de tu bodega, con 40 letras como máximo."}"#,
);
pub const CELULAR_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"celular_invalido","mensaje":"Escribe un celular de 9 números que empiece en 9."}"#,
);
pub const PIN_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"pin_invalido","mensaje":"El PIN tiene 6 números."}"#,
);
pub const PIN_FACIL: Fallo = (
    422,
    r#"{"codigo":"pin_facil","mensaje":"Ese PIN es fácil de adivinar. Elige otro."}"#,
);
pub const NO_DISPONIBLE: Fallo = (
    503,
    r#"{"codigo":"no_disponible","mensaje":"El servidor no responde. Prueba de nuevo en un minuto."}"#,
);

pub const PIN_ACTUAL_ERRADO: Fallo = (
    403,
    r#"{"codigo":"pin_actual_errado","mensaje":"Ese no es tu PIN de ahora. Prueba otra vez."}"#,
);
pub const PIN_IGUAL: Fallo = (
    422,
    r#"{"codigo":"pin_igual","mensaje":"El PIN nuevo es igual al de ahora. Elige otro."}"#,
);

pub const CODIGO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"codigo_invalido","mensaje":"Ese código está incompleto o tiene un número mal. Revísalo, o déjalo vacío y la app crea uno."}"#,
);
pub const DE_OTRA_TIENDA: Fallo = (
    422,
    r#"{"codigo":"codigo_de_otra_tienda","mensaje":"Ese código lo puso otra tienda y puede repetirse. Déjalo vacío y la app crea uno."}"#,
);
pub const NOMBRE_DE_PRODUCTO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"nombre_de_producto_invalido","mensaje":"Escribe el nombre del producto con letras o números, 60 como máximo."}"#,
);
pub const PRECIO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"precio_invalido","mensaje":"El precio va de S/ 0.01 a S/ 99999.99."}"#,
);
pub const PRODUCTO_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"producto_no_existe","mensaje":"Ese producto ya no está en tu bodega."}"#,
);
/// Los 409 con producto: código y mensaje. Su cuerpo lleva además el producto que choca.
pub type Choque = (&'static str, &'static str);
pub const CODIGO_REPETIDO: Choque = (
    "codigo_repetido",
    "Otro de tus productos ya tiene ese código.",
);
pub const PRODUCTO_CAMBIADO: Choque = (
    "producto_cambiado",
    "Este producto cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.",
);

pub const STOCK_CAMBIADO: Choque = (
    "stock_cambiado",
    "El stock cambió mientras contabas. Revisa tu cuenta y guarda otra vez.",
);
pub const FORMA_CAMBIADA: Choque = (
    "forma_cambiada",
    "Este producto ahora se vende de otra forma. Escribe la cantidad otra vez.",
);
pub const YA_GUARDADO: Choque = (
    "ya_guardado",
    "Esto ya se había guardado antes de que lo cambiaras. Si está mal, toca «Corregir».",
);
pub const SOLO_DUENO: Fallo = (
    403,
    r#"{"codigo":"solo_dueno","mensaje":"Eso solo lo puede ver el dueño."}"#,
);
pub const CANTIDAD_INVALIDA: Fallo = (
    422,
    r#"{"codigo":"cantidad_invalida","mensaje":"Esa cantidad no sirve o es muy grande. Revísala."}"#,
);
pub const COSTO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"costo_invalido","mensaje":"Lo que pagaste va de S/ 0.01 a S/ 99999.99. Si no lo sabes, déjalo vacío."}"#,
);
pub const PROVEEDOR_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"proveedor_invalido","mensaje":"Escribe el proveedor con letras o números, 60 como máximo, o déjalo vacío."}"#,
);

pub const VENTA_INVALIDA: Fallo = (
    422,
    r#"{"codigo":"venta_invalida","mensaje":"Esta venta está vacía, es muy grande o quedaría en S/ 0.00."}"#,
);
/// El mismo código, para una venta hecha cuando ya no se podía vender (spec 014).
pub const FUERA_DE_PLAZO: Fallo = (
    422,
    r#"{"codigo":"venta_invalida","mensaje":"Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular."}"#,
);
pub const VENTA_YA_GUARDADA: Fallo = (
    409,
    r#"{"codigo":"venta_ya_guardada","mensaje":"Esta venta ya se había guardado con otros datos. Vale la primera."}"#,
);

pub const VENTA_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"venta_no_existe","mensaje":"Esa venta no está en tus cuentas."}"#,
);
pub const VENTA_YA_ANULADA: Fallo = (
    409,
    r#"{"codigo":"venta_ya_anulada","mensaje":"Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió."}"#,
);

pub const NOMBRE_DE_CLIENTE_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"nombre_de_cliente_invalido","mensaje":"Escribe el nombre del cliente con letras o números, 40 como máximo."}"#,
);
pub const CLIENTE_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"cliente_no_existe","mensaje":"Ese cliente no está en tu bodega."}"#,
);
pub const PAGO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"pago_invalido","mensaje":"Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/ 8.50, no S/ 8.57."}"#,
);
pub const PAGO_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"pago_no_existe","mensaje":"Ese pago no está en tu bodega."}"#,
);
/// Los 409 con cliente. Su cuerpo lleva además el cliente como está ahora.
pub const CLIENTE_YA_GUARDADO: Choque = (
    "cliente_ya_guardado",
    "Este cliente ya se había guardado con otros datos. Quedaron los primeros.",
);
pub const CLIENTE_CAMBIADO: Choque = (
    "cliente_cambiado",
    "Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.",
);
pub const PAGO_YA_GUARDADO: Choque = (
    "pago_ya_guardado",
    "El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro.",
);
pub const PAGO_MAYOR_QUE_LA_DEUDA: Choque = (
    "pago_mayor_que_la_deuda",
    "Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.",
);

/// El 409 de un registro repetido. Al ingresar lleva además `celulares`: ver [`tope`].
pub const TOPE_DE_CELULARES: Fallo = (
    409,
    r#"{"codigo":"tope_de_celulares","mensaje":"Tu bodega ya usa todos los celulares que permite su plan. Para entrar en este, hay que cerrar uno."}"#,
);
pub const CELULAR_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"celular_no_existe","mensaje":"Ese celular ya no está en tu lista."}"#,
);
/// Lo que recibe un celular cerrado, según por qué. Con cualquier otra causa, [`SESION_CERRADA`].
pub const CERRADA_POR_OTRO_CELULAR: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez."}"#,
);
pub const CERRADA_POR_EL_DUENO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"El dueño cerró la sesión de este celular."}"#,
);
/// La bodega quedó en Básico desde el panel (spec 020).
pub const CERRADA_POR_EL_PLAN: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Tu plan ahora permite usar un solo celular. Para usar este, entra otra vez."}"#,
);

/// Se creó un PIN nuevo con un código, y se liberó el número de esa bodega (spec 021).
pub const CERRADA_POR_PIN_RESTABLECIDO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Se creó un PIN nuevo para tu cuenta con un código del administrador. Si no fuiste tú, escríbele."}"#,
);
pub const CERRADA_POR_NUMERO_LIBERADO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Este número es de otra persona y ya no entra a esta bodega. Crea la tuya con tu propio número."}"#,
);

/// Los 429: código y mensaje. Su cuerpo lleva además la espera.
pub type Freno = (&'static str, &'static str);
pub const DEMASIADOS_INTENTOS: Freno = (
    "demasiados_intentos",
    "El PIN se escribió mal varias veces. Por seguridad, hay que esperar.",
);
pub const CONEXION_FRENADA: Freno = (
    "conexion_frenada",
    "Hay muchos errores desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.",
);
pub const REGISTROS_FRENADOS: Freno = (
    "registros_frenados",
    "Hoy se crearon muchas bodegas desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.",
);

pub fn con(mut cuerpo: Value, campo: &str, valor: impl Into<Value>) -> Value {
    cuerpo[campo] = valor.into();
    cuerpo
}

#[track_caller]
pub fn choque(respuesta: &Respuesta, (codigo, mensaje): Choque, producto: &Value) {
    assert_eq!(
        respuesta.json(409),
        json!({ "codigo": codigo, "mensaje": mensaje, "producto": producto })
    );
}

/// Como [`choque`], con un cliente en lugar de un producto.
#[track_caller]
pub fn choque_de_cliente(respuesta: &Respuesta, (codigo, mensaje): Choque, cliente: &Value) {
    assert_eq!(
        respuesta.json(409),
        json!({ "codigo": codigo, "mensaje": mensaje, "cliente": cliente })
    );
}

pub struct Respuesta {
    pub estado: u16,
    pub texto: String,
}

impl Respuesta {
    pub fn par(&self) -> (u16, &str) {
        (self.estado, &self.texto)
    }

    /// El cuerpo, si la respuesta tiene el estado esperado.
    #[track_caller]
    pub fn json(&self, estado: u16) -> Value {
        assert_eq!(self.estado, estado, "{}", self.texto);
        serde_json::from_str(&self.texto).unwrap()
    }

    #[track_caller]
    pub fn token(&self, estado: u16) -> String {
        self.json(estado)["token"].as_str().unwrap().to_owned()
    }

    /// Comprueba que sea ese 429, con tres campos y ninguno más, y da los segundos de espera.
    #[track_caller]
    pub fn espera(&self, (codigo, mensaje): Freno) -> u64 {
        let cuerpo = self.json(429);
        let espera = cuerpo["espera_segundos"].as_u64().unwrap_or_default();
        assert!(espera >= 1, "{}", self.texto);
        assert_eq!(
            cuerpo,
            json!({ "codigo": codigo, "mensaje": mensaje, "espera_segundos": espera })
        );
        espera
    }
}

// --- Pedidos dentro del proceso ---

pub fn ajustes(clave: &str) -> Ajustes {
    Ajustes {
        clave_pin: SecretString::from(clave.to_owned()),
        proxy: None,
        nombres: None,
        archivos: fotos::Disco::nuevo(),
        contacto: None,
    }
}

/// El mismo servidor, visto desde otra conexión: como lo haría `main` con esa dirección.
pub fn desde(app: &Router, direccion: &str) -> Router {
    let direccion: IpAddr = direccion.parse().unwrap();
    app.clone().layer(Extension(Extremo(direccion)))
}

/// Servidor con una base que rechaza la conexión: en el puerto 1 no escucha nadie.
pub fn sin_base() -> Router {
    con_base_en(1)
}

pub fn con_base_en(puerto: u16) -> Router {
    let url = |rol| SecretString::from(format!("postgres://{rol}@127.0.0.1:{puerto}/mi_bodega"));
    let base = Base::perezosa(&url("mb_tienda"), &url("mb_plataforma")).unwrap();
    servidor::rutas(base, ajustes(CLAVE)).unwrap()
}

pub async fn enviar(app: &Router, pedido: Request<Body>) -> Respuesta {
    let respuesta = app.clone().oneshot(pedido).await.unwrap();
    let estado = respuesta.status().as_u16();
    let cuerpo = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    // Un PDF no es texto: lo que no se entienda se cambia, y el estado se puede mirar igual.
    let texto = String::from_utf8_lossy(&cuerpo).into_owned();
    Respuesta { estado, texto }
}

pub async fn pedir(
    app: &Router,
    metodo: &str,
    ruta: &str,
    token: Option<&str>,
    cuerpo: Option<Value>,
) -> Respuesta {
    let mut pedido = Request::builder().method(metodo).uri(ruta);
    if let Some(token) = token {
        pedido = pedido.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let cuerpo = match cuerpo {
        Some(json) => {
            pedido = pedido.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    enviar(app, pedido.body(cuerpo).unwrap()).await
}

pub fn registro(nombre: &str, celular: &str, pin: &str) -> Value {
    json!({ "nombre": nombre, "celular": celular, "pin": pin, "dispositivo": DISPOSITIVO })
}

pub fn ingreso(celular: &str, pin: &str) -> Value {
    json!({ "celular": celular, "pin": pin, "dispositivo": DISPOSITIVO })
}

/// Un ingreso desde un celular que trae el token de una sesión anterior.
pub fn ingreso_con_pase(celular: &str, pin: &str, pase: &str) -> Value {
    json!({ "celular": celular, "pin": pin, "dispositivo": DISPOSITIVO, "pase": pase })
}

/// El pedido de CA-1 de la spec 002.
pub fn registro_ca_01() -> Value {
    registro("  Bodega   inventada  ", "+51 900 480 317", PIN)
}

pub async fn registrar(app: &Router, bodega: &str, registro: Value) -> Respuesta {
    let ruta = format!("/v1/bodegas/{bodega}");
    pedir(app, "PUT", &ruta, None, Some(registro)).await
}

pub async fn ingresar(app: &Router, celular: &str, pin: &str) -> Respuesta {
    pedir(
        app,
        "POST",
        "/v1/sesiones",
        None,
        Some(ingreso(celular, pin)),
    )
    .await
}

pub async fn ingresar_con_pase(app: &Router, celular: &str, pin: &str, pase: &str) -> Respuesta {
    let cuerpo = ingreso_con_pase(celular, pin, pase);
    pedir(app, "POST", "/v1/sesiones", None, Some(cuerpo)).await
}

pub async fn cambiar_pin(app: &Router, token: &str, actual: &str, nuevo: &str) -> Respuesta {
    let cuerpo = json!({ "actual": actual, "nuevo": nuevo });
    pedir(app, "PUT", "/v1/pin", Some(token), Some(cuerpo)).await
}

pub async fn listar(app: &Router, token: &str) -> Respuesta {
    pedir(app, "GET", "/v1/productos", Some(token), None).await
}

/// El cuerpo de `PUT /v1/productos/{id}` para uno que se vende por unidad. Sin `codigo` ni
/// `edicion`: es nuevo y la app le pone uno.
pub fn datos(codigo: Option<&str>, nombre: &str, precio: i64) -> Value {
    json!({ "codigo": codigo, "nombre": nombre, "se_vende_por": "unidad", "precio": precio })
}

/// El producto de los ejemplos de la spec 004.
pub fn leche() -> Value {
    datos(Some("7751271021975"), "Leche Gloria 400 g", 450)
}

pub async fn guardar(app: &Router, token: &str, id: &str, cuerpo: Value) -> Respuesta {
    let ruta = format!("/v1/productos/{id}");
    pedir(app, "PUT", &ruta, Some(token), Some(cuerpo)).await
}

pub fn id(n: u32) -> String {
    format!("94094c70-0000-4000-8000-{n:012}")
}

pub fn llegada_id(n: u32) -> String {
    format!("11e6ada0-0000-4000-8000-{n:012}")
}

pub fn correccion_id(n: u32) -> String {
    format!("c0221660-0000-4000-8000-{n:012}")
}

/// El cuerpo de `PUT /v1/llegadas/{id}`: esa cantidad del producto `n`, que va por unidad.
pub fn llegada(n: u32, cantidad: i64) -> Value {
    json!({ "producto_id": id(n), "se_vende_por": "unidad", "cantidad": cantidad })
}

/// El de `PUT /v1/dueno/llegadas/{id}`.
pub fn compra(llegada: Value, pagado: Option<i64>, proveedor: Option<&str>) -> Value {
    json!({ "llegada": llegada, "pagado": pagado, "proveedor": proveedor })
}

/// El de `PUT /v1/correcciones/{id}`, del producto `n`, que va por unidad.
pub fn correccion(n: u32, habia: i64, hay: i64, motivo: Option<&str>) -> Value {
    json!({
        "producto_id": id(n), "se_vende_por": "unidad", "habia": habia, "hay": hay,
        "motivo": motivo,
    })
}

pub async fn poner(app: &Router, token: &str, ruta: &str, cuerpo: Value) -> Respuesta {
    pedir(app, "PUT", ruta, Some(token), Some(cuerpo)).await
}

/// Por la ruta de todos, con la llegada número `l`.
pub async fn recibir(app: &Router, token: &str, l: u32, cuerpo: Value) -> Respuesta {
    poner(app, token, &ruta_llegada(l), cuerpo).await
}

/// Por la ruta del dueño.
pub async fn comprar(app: &Router, token: &str, l: u32, cuerpo: Value) -> Respuesta {
    poner(app, token, &ruta_compra(l), cuerpo).await
}

pub async fn corregir(app: &Router, token: &str, c: u32, cuerpo: Value) -> Respuesta {
    poner(app, token, &ruta_correccion(c), cuerpo).await
}

/// Por la ruta del dueño, con lo que cuesta uno. Sin decir qué costo se veía: ninguno.
pub async fn guardar_con_costo(
    app: &Router,
    token: &str,
    n: u32,
    datos: Value,
    costo: Option<i64>,
) -> Respuesta {
    let cuerpo = json!({ "datos": datos, "costo": costo });
    poner(app, token, &ruta_dueno(n), cuerpo).await
}

/// Escribir otro costo viendo `visto`: lo pagado y lo que llegó.
pub async fn cambiar_costo(
    app: &Router,
    token: &str,
    n: u32,
    datos: Value,
    costo: i64,
    visto: Option<(i64, i64)>,
) -> Respuesta {
    let visto = visto.map(|(pagado, cantidad)| json!({ "pagado": pagado, "cantidad": cantidad }));
    let cuerpo = json!({ "datos": datos, "costo": costo, "costo_visto": visto });
    poner(app, token, &ruta_dueno(n), cuerpo).await
}

pub async fn ver_con_costo(app: &Router, token: &str, n: u32) -> Respuesta {
    pedir(app, "GET", &ruta_dueno(n), Some(token), None).await
}

pub fn ruta_llegada(l: u32) -> String {
    format!("/v1/llegadas/{}", llegada_id(l))
}

pub fn ruta_compra(l: u32) -> String {
    format!("/v1/dueno/llegadas/{}", llegada_id(l))
}

pub fn ruta_correccion(c: u32) -> String {
    format!("/v1/correcciones/{}", correccion_id(c))
}

pub fn ruta_dueno(n: u32) -> String {
    format!("/v1/dueno/productos/{}", id(n))
}

pub fn venta_id(n: u32) -> String {
    format!("7e47a000-0000-4000-8000-{n:012}")
}

pub fn ruta_venta(v: u32) -> String {
    format!("/v1/ventas/{}", venta_id(v))
}

/// Lo que marca un celular bien puesto: milisegundos desde 1970.
pub fn reloj() -> i64 {
    let desde_1970 = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(desde_1970.as_millis()).unwrap()
}

/// Si esa hora es la esperada, contando lo que demoró el pedido que se armó en `ya`.
#[track_caller]
pub fn cerca(hora: i64, esperada: i64, ya: i64, caso: &str) {
    let demora = reloj() - ya;
    let corrida = hora - esperada;
    assert!(
        (-2..=demora + 2).contains(&corrida),
        "{caso}: corrida {corrida} ms, y el pedido demoró {demora}"
    );
}

/// Una línea de venta del producto `n`, cobrado a ese precio.
pub fn linea(n: u32, cantidad: i64, precio: i64) -> Value {
    json!({ "modo": "unidad", "producto_id": id(n), "cantidad": cantidad, "precio": precio })
}

/// «677 g de papa»: una pesada del producto `n`, a ese precio el kilo.
pub fn por_peso(n: u32, gramos: i64, precio: i64) -> Value {
    json!({ "modo": "peso", "producto_id": id(n), "gramos": gramos, "precio": precio })
}

/// «2 soles de papa»: ese monto del producto `n`, a ese precio el kilo.
pub fn por_monto(n: u32, monto: i64, precio: i64) -> Value {
    json!({ "modo": "monto", "producto_id": id(n), "monto": monto, "precio": precio })
}

/// «Otro monto»: un importe sin producto.
pub fn otro_monto(monto: i64) -> Value {
    json!({ "modo": "otro", "monto": monto })
}

pub fn efectivo(paga_con: i64) -> Value {
    json!({ "medio": "efectivo", "paga_con": paga_con })
}

pub fn yape() -> Value {
    json!({ "medio": "yape_plin" })
}

/// El cuerpo de `PUT /v1/ventas/{id}`: confirmada hace un segundo en un celular con buena hora.
/// `total` es el que declara el celular.
pub fn venta(lineas: &[Value], pago: Value, total: i64) -> Value {
    let reloj = reloj();
    json!({
        "lineas": lineas, "pago": pago, "total": total, "hora": reloj - 1_000, "reloj": reloj,
    })
}

pub async fn vender(app: &Router, token: &str, v: u32, cuerpo: Value) -> Respuesta {
    poner(app, token, &ruta_venta(v), cuerpo).await
}

/// Comprueba que sea lo que recibe una sesión cerrada al entregar la venta `v` (spec 014): 200 o 201
/// con el total, sin productos y sin cliente, tampoco en un fiado.
#[track_caller]
pub fn entregada(respuesta: &Respuesta, estado: u16, v: u32, total: i64) {
    assert_eq!(
        respuesta.json(estado),
        json!({ "id": venta_id(v), "total": total, "productos": [] })
    );
}

/// La misma venta, hecha a esa hora en un celular bien puesto que la envía ahora.
pub fn hecha_a_las(cuerpo: Value, hora: i64) -> Value {
    con(con(cuerpo, "hora", hora), "reloj", reloj())
}

/// `GET /v1/dueno/ventas-marcadas`. Con `despues_de`, lo que sigue a esa venta.
pub async fn ver_marcadas(app: &Router, token: &str, despues_de: Option<&str>) -> Respuesta {
    let consulta = despues_de.map(|id| format!("?despues_de={id}"));
    let ruta = format!("/v1/dueno/ventas-marcadas{}", consulta.unwrap_or_default());
    pedir(app, "GET", &ruta, Some(token), None).await
}

/// El dueño dice que ya revisó hasta ahí.
pub async fn revisar_marcadas(app: &Router, token: &str, hasta: impl Into<Value>) -> Respuesta {
    let cuerpo = json!({ "hasta": hasta.into() });
    poner(app, token, "/v1/dueno/ventas-marcadas/revision", cuerpo).await
}

pub fn ruta_anulacion(v: u32) -> String {
    format!("{}/anulacion", ruta_venta(v))
}

/// Anula la venta `v` ahora mismo, desde un celular con buena hora.
pub async fn anular(app: &Router, token: &str, v: u32) -> Respuesta {
    poner(app, token, &ruta_anulacion(v), json!({ "hora": reloj() })).await
}

/// Lo que contesta `GET /v1/ventas/{id}` de la venta `v`.
pub async fn ver_venta(app: &Router, token: &str, v: u32) -> Respuesta {
    pedir(app, "GET", &ruta_venta(v), Some(token), None).await
}

/// `GET /v1/ventas` con esa consulta, como `dia=2026-12-22`. Vacía, sin ninguna.
pub async fn ventas_del_dia(app: &Router, token: &str, consulta: &str) -> Respuesta {
    let ruta = format!("/v1/ventas?{consulta}");
    pedir(app, "GET", ruta.trim_end_matches('?'), Some(token), None).await
}

pub fn cliente_id(n: u32) -> String {
    format!("c11e27e0-0000-4000-8000-{n:012}")
}

/// El que [`Prueba::fiado`] le pone a la fila de la venta `v`. A las demás se lo pone la base.
pub fn movimiento_id(v: u32) -> String {
    format!("c0e27a00-0000-4000-8000-{v:012}")
}

pub fn ruta_cliente(n: u32) -> String {
    format!("/v1/clientes/{}", cliente_id(n))
}

pub fn ruta_cliente_dueno(n: u32) -> String {
    format!("/v1/dueno/clientes/{}", cliente_id(n))
}

/// Fiado al cliente `n`.
pub fn fiado(n: u32) -> Value {
    json!({ "medio": "fiado", "cliente_id": cliente_id(n) })
}

pub fn datos_de_cliente(nombre: &str, celular: Option<&str>) -> Value {
    json!({ "nombre": nombre, "celular": celular })
}

pub async fn crear_cliente(app: &Router, token: &str, n: u32, cuerpo: Value) -> Respuesta {
    poner(app, token, &ruta_cliente(n), cuerpo).await
}

/// Por la ruta del dueño, viendo esa edición.
pub async fn corregir_cliente(
    app: &Router,
    token: &str,
    n: u32,
    cuerpo: Value,
    edicion: i64,
) -> Respuesta {
    let cuerpo = con(cuerpo, "edicion", edicion);
    poner(app, token, &ruta_cliente_dueno(n), cuerpo).await
}

pub async fn listar_clientes(app: &Router, token: &str, desde: i64) -> Respuesta {
    let ruta = format!("/v1/clientes?desde={desde}");
    pedir(app, "GET", &ruta, Some(token), None).await
}

/// La cuenta del cliente `n`. Con `despues_de`, lo que sigue a ese movimiento.
pub async fn ver_cuenta(app: &Router, token: &str, n: u32, despues_de: Option<&str>) -> Respuesta {
    let consulta = despues_de.map(|id| format!("?despues_de={id}"));
    let ruta = format!("{}/cuenta{}", ruta_cliente(n), consulta.unwrap_or_default());
    pedir(app, "GET", &ruta, Some(token), None).await
}

pub fn pago_id(p: u32) -> String {
    format!("9a60a000-0000-4000-8000-{p:012}")
}

/// El pago `p` del cliente `n`.
pub fn ruta_pago(n: u32, p: u32) -> String {
    format!("{}/pagos/{}", ruta_cliente(n), pago_id(p))
}

pub fn ruta_anular_pago(p: u32) -> String {
    format!("/v1/dueno/pagos/{}/anulacion", pago_id(p))
}

pub fn datos_de_pago(monto: i64, medio: &str) -> Value {
    json!({ "monto": monto, "medio": medio })
}

/// Anota que el cliente `n` pagó eso, con el identificador `p`.
pub async fn pagar(
    app: &Router,
    token: &str,
    n: u32,
    p: u32,
    monto: i64,
    medio: &str,
) -> Respuesta {
    poner(app, token, &ruta_pago(n, p), datos_de_pago(monto, medio)).await
}

pub async fn anular_pago(app: &Router, token: &str, p: u32) -> Respuesta {
    poner(app, token, &ruta_anular_pago(p), json!({})).await
}

/// Lo que dice una respuesta de la cuenta, sumado: los `cambio` menos los `redondeo`, sin los
/// anulados (spec 011, `contrato/valores.md`, «La cuenta»).
pub fn suma_de_la_cuenta<'a>(movimientos: impl IntoIterator<Item = &'a Value>) -> i64 {
    movimientos
        .into_iter()
        .filter(|m| m["anulado"].is_null())
        .map(|m| m["cambio"].as_i64().unwrap() - m["redondeo"].as_i64().unwrap())
        .sum()
}

/// Un cliente como sale en una respuesta, sin deuda y recién creado en esa versión.
pub fn sin_deuda(n: u32, nombre: &str, celular: Option<&str>, version: i64) -> Value {
    json!({
        "id": cliente_id(n), "nombre": nombre, "celular": celular, "deuda": 0,
        "ultima_vez": null, "version": version, "edicion": 1,
    })
}

/// El mismo, con esa deuda, desde esa hora y en esa versión.
pub fn debe(cliente: &Value, deuda: i64, ultima_vez: &Value, version: i64) -> Value {
    let cliente = con(cliente.clone(), "deuda", deuda);
    con(
        con(cliente, "ultima_vez", ultima_vez.clone()),
        "version",
        version,
    )
}

/// La lista de una bodega sin productos.
pub const SIN_PRODUCTOS: (u16, &str) =
    (200, r#"{"productos":[],"hay_mas":false,"solo_ver":false}"#);

pub async fn salir(app: &Router, token: &str) -> Respuesta {
    pedir(app, "DELETE", "/v1/sesiones/actual", Some(token), None).await
}

// --- La base ---

/// La base de una prueba. `admin` va con `mb_migra`: ve todo, y el servidor nunca lo usa.
pub struct Prueba {
    pub admin: PgPool,
    conexion: PgConnectOptions,
}

impl Prueba {
    pub fn nueva(conexion: PgConnectOptions) -> Self {
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.clone());
        Self { admin, conexion }
    }

    pub fn servidor(&self, clave: &str) -> Router {
        self.servidor_con(ajustes(clave))
    }

    pub fn servidor_con(&self, ajustes: Ajustes) -> Router {
        Self::servidor_de(&self.conexion, ajustes)
    }

    fn servidor_de(conexion: &PgConnectOptions, ajustes: Ajustes) -> Router {
        let grupo = |rol, maximo| {
            PgPoolOptions::new()
                .max_connections(maximo)
                .connect_lazy_with(conexion.clone().username(rol))
        };
        let base = Base::desde_grupos(grupo("mb_tienda", 4), grupo("mb_plataforma", 8));
        servidor::rutas(base, ajustes).unwrap()
    }

    /// La dirección que usaría el programa con ese rol.
    pub fn url(&self, rol: &str) -> String {
        format!(
            "postgres://{rol}@{}:{}/{}",
            self.conexion.get_host(),
            self.conexion.get_port(),
            self.conexion.get_database().unwrap()
        )
    }

    pub async fn sql(&self, orden: &str) {
        sqlx::raw_sql(AssertSqlSafe(orden.to_owned()))
            .execute(&self.admin)
            .await
            .unwrap();
    }

    /// La primera columna de cada fila; la consulta debe darla como texto.
    pub async fn filas(&self, consulta: &str) -> Vec<String> {
        sqlx::query(AssertSqlSafe(consulta.to_owned()))
            .fetch_all(&self.admin)
            .await
            .unwrap()
            .iter()
            .map(|fila| fila.get(0))
            .collect()
    }

    /// Una bodega con su dueño, cuyo PIN es [`PIN`]. No calcula nada ni gasta topes.
    pub async fn cuenta(&self, bodega: &str, celular: &str) {
        self.sql(&format!(
            "INSERT INTO bodegas (id, nombre) VALUES ('{bodega}', 'Bodega inventada');
             INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('{bodega}', '{celular}', 'dueno', '{HASH_DE_PIN}');"
        ))
        .await;
    }

    /// Una sesión abierta de esa cuenta, desde que existe la bodega: ninguna venta queda antes del
    /// inicio de su sesión (spec 014). Da su token, que es `n` en hexadecimal.
    pub async fn sesion(&self, celular: &str, dispositivo: &str, n: u32) -> String {
        let token = format!("{n:064x}");
        self.sql(&format!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en)
             SELECT u.bodega_id, u.id, '{dispositivo}', sha256('{token}'), b.creada_en
               FROM usuarios u JOIN bodegas b ON b.id = u.bodega_id
              WHERE u.celular = '{celular}' AND u.activo"
        ))
        .await;
        token
    }

    /// Hace como si esa bodega existiera desde hace ese tiempo, y sus sesiones también. Lo contado
    /// queda como está: es de ahora.
    pub async fn desde_hace(&self, bodega: &str, tiempo: &str) {
        self.sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '{tiempo}' WHERE id = '{bodega}';
             UPDATE sesiones s SET creada_en = b.creada_en
               FROM bodegas b WHERE b.id = '{bodega}' AND s.bodega_id = b.id"
        ))
        .await;
    }

    /// Hace como si esa sesión no se usara desde hace una hora: el próximo pedido con ella lo anota, y
    /// [`Prueba::ya_la_uso`] lo ve.
    pub async fn sin_usar(&self, token: &str) {
        self.sql(&format!(
            "UPDATE sesiones SET usada_en = now() - interval '1 hour' WHERE huella = sha256('{token}')"
        ))
        .await;
    }

    /// Espera a que un pedido con esa sesión, que antes pasó por [`Prueba::sin_usar`], ya la haya mirado
    /// y siga: así se sabe que está esperando lo que venga después.
    pub async fn ya_la_uso(&self, token: &str) {
        let reciente = format!(
            "SELECT (usada_en > now() - interval '1 minute')::text FROM sesiones
              WHERE huella = sha256('{token}')"
        );
        let inicio = Instant::now();
        while self.filas(&reciente).await != ["true"] {
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "no miró su sesión"
            );
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        // Lo que sigue tras la respuesta de la base ocurre en una vuelta: se le dan varias.
        for _ in 0..5 {
            self.filas(&reciente).await;
        }
    }

    /// Esa sesión, abierta. Da su token.
    pub async fn abrir(&self, abierta: &Abierta<'_>) -> String {
        let token = format!("{:064x}", abierta.n);
        let modelo = match &abierta.modelo {
            Some(modelo) => format!("'{modelo}'"),
            None => "NULL".to_owned(),
        };
        self.sql(&format!(
            "INSERT INTO sesiones (bodega_id, id, usuario_id, dispositivo, huella, modelo, creada_en,
                                   usada_en)
             SELECT bodega_id, '{}', id, '{}', sha256('{token}'), {modelo},
                    timestamptz 'epoch' + {} * interval '1 ms',
                    timestamptz 'epoch' + {} * interval '1 ms'
               FROM usuarios WHERE celular = '{}' AND activo",
            sesion_id(abierta.n),
            aparato(abierta.aparato),
            abierta.entro,
            abierta.usado,
            abierta.celular,
        ))
        .await;
        token
    }

    /// Cierra la sesión `n` de [`Prueba::abrir`] a esa hora y por ese motivo, como lo deja el servidor:
    /// tras cambiar el PIN deja además de ser conocida.
    pub async fn cerrada(&self, n: u32, motivo: &str, cuando: i64) {
        self.sql(&format!(
            "UPDATE sesiones SET motivo_cierre = '{motivo}', conocido = '{motivo}' <> 'pin_cambiado',
                    cerrada_en = timestamptz 'epoch' + {cuando} * interval '1 ms'
              WHERE id = '{}'",
            sesion_id(n)
        ))
        .await;
    }

    /// Hace como si todo lo que ya está en el libro de stock se hubiera anotado a esa hora.
    pub async fn anotado_a_las(&self, hora: i64) {
        self.sql(&format!(
            "UPDATE movimientos_stock SET en = timestamptz 'epoch' + {hora} * interval '1 ms'"
        ))
        .await;
    }

    /// Cómo quedó la venta `v`, si está.
    pub async fn quedo(&self, v: u32) -> Option<Quedo> {
        let consulta = format!(
            "SELECT round(extract(epoch FROM v.hora) * 1000)::bigint,
                    ARRAY(SELECT unnest(v.marcas) ORDER BY 1),
                    round(extract(epoch FROM v.cierre) * 1000)::bigint, u.celular,
                    round(extract(epoch FROM v.hora_celular) * 1000)::bigint,
                    round(extract(epoch FROM v.reloj_celular) * 1000)::bigint
               FROM ventas v JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
              WHERE v.id = '{}'",
            venta_id(v)
        );
        let fila = sqlx::query(AssertSqlSafe(consulta))
            .fetch_optional(&self.admin)
            .await
            .unwrap()?;
        Some(Quedo {
            hora: fila.get(0),
            marcas: fila.get(1),
            cierre: fila.get(2),
            persona: fila.get(3),
            hora_celular: fila.get(4),
            reloj_celular: fila.get(5),
        })
    }

    /// Los celulares con una sesión sin cerrar, por su número en [`aparato`], de menor a mayor.
    pub async fn sin_cerrar(&self) -> Vec<u32> {
        let consulta = "SELECT DISTINCT right(dispositivo::text, 12) FROM sesiones
                         WHERE cerrada_en IS NULL ORDER BY 1";
        let filas = self.filas(consulta).await;
        filas.iter().map(|n| n.parse().unwrap()).collect()
    }

    /// Por qué se cerró cada sesión: `celular|motivo`, por celular. Una abierta dice `-`.
    pub async fn motivos(&self) -> Vec<String> {
        self.filas(
            "SELECT right(dispositivo::text, 12)::bigint || '|' || coalesce(motivo_cierre, '-')
               FROM sesiones ORDER BY right(dispositivo::text, 12)::bigint, creada_en, id",
        )
        .await
    }

    /// La bitácora sin las `vistas` primeras filas, como se fueron escribiendo:
    /// `acción|celular de la persona|objeto|número del celular`.
    pub async fn acciones(&self, vistas: usize) -> Vec<String> {
        let mut filas = self
            .filas(
                "SELECT concat_ws('|', b.accion, u.celular, coalesce(b.objeto::text, '-'),
                                  right(b.dispositivo::text, 12)::bigint)
                   FROM bitacora b
                   JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
                  ORDER BY b.ctid",
            )
            .await;
        filas.split_off(vistas)
    }

    /// Un producto puesto en la base, como lo dejaría un guardado: sube la versión de la bodega.
    pub async fn producto(
        &self,
        bodega: &str,
        id: &str,
        codigo: &str,
        nombre: &str,
        se_vende_por: &str,
        precio: i64,
    ) {
        self.sql(&format!(
            "WITH v AS (UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}'
                        RETURNING version)
             INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT '{bodega}', '{id}', '{codigo}', '{nombre}', '{se_vende_por}', {precio}, version
               FROM v"
        ))
        .await;
    }

    /// Una fila del libro de stock puesta en la base, como la dejaría esa acción: sube la versión.
    pub async fn mover(&self, bodega: &str, id: &str, tipo: &str, motivo: &str, cambio: i64) {
        self.sql(&format!(
            "WITH v AS (UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}'
                        RETURNING version)
             INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, motivo, por_kilo, cambio,
                                            version, usuario_id)
             SELECT '{bodega}', p.id, '{tipo}', nullif('{motivo}', ''), p.se_vende_por = 'kilo',
                    {cambio}, v.version,
                    (SELECT u.id FROM usuarios u WHERE u.bodega_id = '{bodega}' AND rol = 'dueno')
               FROM productos p, v WHERE p.bodega_id = '{bodega}' AND p.id = '{id}'"
        ))
        .await;
    }

    /// Un costo puesto en la base para ese producto, en la forma en que se vende.
    pub async fn costo(&self, bodega: &str, id: &str, pagado: i64, cantidad: i64) {
        self.sql(&format!(
            "INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version,
                                 usuario_id)
             SELECT '{bodega}', id, {pagado}, {cantidad}, se_vende_por = 'kilo', version,
                    (SELECT u.id FROM usuarios u WHERE u.bodega_id = '{bodega}' AND rol = 'dueno')
               FROM productos WHERE bodega_id = '{bodega}' AND id = '{id}'"
        ))
        .await;
    }

    /// El cliente `n` puesto en la base, sin deuda: sube la versión de la bodega. Así, lo que no
    /// prueba crear no depende de esa ruta.
    pub async fn cliente(&self, bodega: &str, n: u32, nombre: &str, celular: Option<&str>) {
        self.sql(&format!(
            "WITH v AS (UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}'
                        RETURNING version)
             INSERT INTO clientes (bodega_id, id, nombre, celular, version)
             SELECT '{bodega}', '{}', '{nombre}', nullif('{}', ''), version FROM v",
            cliente_id(n),
            celular.unwrap_or_default()
        ))
        .await;
    }

    /// La venta `v`, un «Otro monto» que el dueño le fió al cliente `n` a esa hora, con su fila en la
    /// cuenta, que lleva [`movimiento_id`]. Sube la versión. La deuda la mueve la base.
    pub async fn fiado(&self, bodega: &str, n: u32, v: u32, total: i64, hora: i64) {
        self.sql(&format!(
            "UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}';
             INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, cliente_id, monto_exacto, redondeo,
                  total, total_declarado, hora_celular, reloj_celular, hora, marcas, version)
             SELECT b.id, '{venta}', u.id, '{DISPOSITIVO}', 'fiado', '{cliente}', {total}, 0, {total},
                    {total}, h.hora, h.hora, h.hora, '{{}}', b.version
               FROM bodegas b JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'dueno',
                    LATERAL (SELECT timestamptz 'epoch' + {hora} * interval '1 millisecond' AS hora) h
              WHERE b.id = '{bodega}';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             VALUES ('{bodega}', '{venta}', 1, 'Otro monto', 'otro', {total});
             INSERT INTO movimientos_cuenta
                 (bodega_id, id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)
             SELECT bodega_id, '{movimiento}', cliente_id, 'fiado', id, total, hora, version,
                    usuario_id
               FROM ventas WHERE bodega_id = '{bodega}' AND id = '{venta}'",
            venta = venta_id(v),
            cliente = cliente_id(n),
            movimiento = movimiento_id(v),
        ))
        .await;
    }

    /// Los clientes: `cliente|deuda|versión|edición`, por identificador.
    pub async fn deudas(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(id::text, 2), deuda, version, edicion)
               FROM clientes ORDER BY bodega_id, id",
        )
        .await
    }

    /// El libro de las cuentas: `cliente|tipo|venta|cambio|versión|quién`, por versión.
    pub async fn cuentas_de_clientes(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(m.cliente_id::text, 2), m.tipo, right(m.venta_id::text, 2),
                              m.cambio, m.version, u.celular)
               FROM movimientos_cuenta m
               JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id
              ORDER BY m.version, m.venta_id",
        )
        .await
    }

    /// El pago `p` puesto en la base, como lo dejaría el dueño a esa hora, con su redondeo si no es 0:
    /// sube la versión. Los dos montos van en céntimos y sin signo.
    pub async fn pago(
        &self,
        bodega: &str,
        n: u32,
        p: u32,
        (monto, redondeo): (i64, i64),
        medio: &str,
        hora: i64,
    ) {
        let (pago, cliente) = (pago_id(p), cliente_id(n));
        let del_redondeo = if redondeo == 0 {
            String::new()
        } else {
            format!(
                "INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, cambio, hora, version,
                                                 usuario_id, de_pago, dispositivo)
                 SELECT bodega_id, cliente_id, 'redondeo', -{redondeo}, hora, version, usuario_id, id,
                        dispositivo
                   FROM movimientos_cuenta WHERE bodega_id = '{bodega}' AND id = '{pago}';"
            )
        };
        self.sql(&format!(
            "UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}';
             INSERT INTO movimientos_cuenta (bodega_id, id, cliente_id, tipo, cambio, hora, version,
                                             usuario_id, medio, dispositivo)
             SELECT b.id, '{pago}', '{cliente}', 'pago', -{monto},
                    timestamptz 'epoch' + {hora} * interval '1 millisecond', b.version, u.id,
                    '{medio}', '{DISPOSITIVO}'
               FROM bodegas b JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'dueno'
              WHERE b.id = '{bodega}';
             {del_redondeo}"
        ))
        .await;
    }

    /// Anula en la base el fiado o el pago con ese identificador, como lo haría el dueño ahora, y sube
    /// la versión. Si es un fiado sin productos, también su venta. Con `redondeo`, quita además el de
    /// ese pago: cuál toca lo decide la prueba.
    pub async fn anulado(&self, bodega: &str, movimiento: &str, redondeo: Option<u32>) {
        let del_pago = redondeo.map_or("NULL".to_owned(), |p| format!("'{}'", pago_id(p)));
        self.sql(&format!(
            "UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}';
             INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                      version)
             SELECT m.bodega_id, m.venta_id, u.id, '{DISPOSITIVO}', now(), b.version
               FROM movimientos_cuenta m JOIN bodegas b ON b.id = m.bodega_id
               JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'dueno'
              WHERE b.id = '{bodega}' AND m.id = '{movimiento}' AND m.venta_id IS NOT NULL;
             INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, cambio, hora, version,
                                             usuario_id, anula, dispositivo)
             SELECT m.bodega_id, m.cliente_id, 'anulacion', -m.cambio, m.hora, b.version, u.id, m.id,
                    '{DISPOSITIVO}'
               FROM movimientos_cuenta m JOIN bodegas b ON b.id = m.bodega_id
               JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'dueno'
              WHERE b.id = '{bodega}' AND (m.id = '{movimiento}' OR m.de_pago = {del_pago})"
        ))
        .await;
    }

    /// El libro de las cuentas con todo lo que trae la 011, por versión:
    /// `cliente|tipo|venta|cambio|medio|versión|quién|celular`. En un redondeo, el tipo dice de qué
    /// pago es, y en una anulación, qué devuelve: `redondeo de 01`, `anulacion de fiado -1700`. Lo
    /// vacío va como `-`, y del celular, su última cifra.
    pub async fn libro_de_cuentas(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(m.cliente_id::text, 2),
                              concat_ws(' de ', m.tipo, right(m.de_pago::text, 2),
                                        a.tipo || ' ' || a.cambio),
                              coalesce(right(m.venta_id::text, 2), '-'), m.cambio,
                              coalesce(m.medio, '-'), m.version, u.celular,
                              coalesce(right(m.dispositivo::text, 1), '-'))
               FROM movimientos_cuenta m
               JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id
               LEFT JOIN movimientos_cuenta a ON a.bodega_id = m.bodega_id AND a.id = m.anula
              ORDER BY m.version, m.tipo, abs(m.cambio) DESC, m.id",
        )
        .await
    }

    /// Un vendedor de esa bodega, como los que se ponían a mano antes de la 023: con PIN y sin nombre. Los que nacen
    /// por la ruta los pone [`Prueba::con_vendedor`].
    pub async fn vendedor(&self, bodega: &str, celular: &str) {
        self.sql(&format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('{bodega}', '{celular}', 'vendedor', '{HASH_DE_PIN}')"
        ))
        .await;
    }

    /// El libro: `tipo|motivo|producto|kilo o unidad|cambio|versión|quién`, por versión.
    pub async fn libro(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', m.tipo, coalesce(m.motivo, '-'), right(m.producto_id::text, 2),
                              CASE WHEN m.por_kilo THEN 'kilo' ELSE 'unidad' END, m.cambio,
                              m.version, u.celular)
               FROM movimientos_stock m
               JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id
              ORDER BY m.version, m.id",
        )
        .await
    }

    /// Los costos: `producto|kilo o unidad|pagado|cantidad|versión|quién`, por versión.
    pub async fn costos(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(c.producto_id::text, 2),
                              CASE WHEN c.por_kilo THEN 'kilo' ELSE 'unidad' END, c.pagado,
                              c.cantidad, c.version, u.celular)
               FROM costos c JOIN usuarios u ON u.bodega_id = c.bodega_id AND u.id = c.usuario_id
              ORDER BY c.version, c.id",
        )
        .await
    }

    /// Las compras: `llegada|proveedor|pagado`.
    pub async fn compras(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(id::text, 2), coalesce(proveedor, '-'),
                              coalesce(pagado::text, '-'))
               FROM compras ORDER BY 1",
        )
        .await
    }

    /// Las ventas, por versión: `venta|medio|exacto|redondeo|total|declarado|paga con|marcas|
    /// versión|quién`. Las marcas van en orden alfabético.
    pub async fn ventas(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(v.id::text, 2), v.medio, v.monto_exacto, v.redondeo,
                              v.total, v.total_declarado, coalesce(v.paga_con::text, '-'),
                              ARRAY(SELECT unnest(v.marcas) ORDER BY 1)::text, v.version,
                              u.celular)
               FROM ventas v JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
              ORDER BY v.version, v.id",
        )
        .await
    }

    /// Las líneas, por venta: `venta.número|producto|cantidad|precio|el del catálogo|importe|
    /// costo|movimiento`. El movimiento es `cambio@versión`.
    pub async fn lineas(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(l.venta_id::text, 2) || '.' || l.numero,
                              right(l.producto_id::text, 2), l.cantidad, l.precio,
                              coalesce(l.precio_catalogo::text, '-'), l.importe,
                              coalesce(l.costo::text, '-'),
                              coalesce(m.cambio || '@' || m.version, '-'))
               FROM venta_lineas l
               JOIN ventas v ON v.bodega_id = l.bodega_id AND v.id = l.venta_id
               LEFT JOIN movimientos_stock m
                      ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
              ORDER BY v.version, v.id, l.numero",
        )
        .await
    }

    /// Las anulaciones, por versión: `venta|versión|quién|celular|lo que marcaba el celular`, ese en
    /// milisegundos.
    pub async fn anulaciones(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(a.venta_id::text, 2), a.version, u.celular, a.dispositivo,
                              round(extract(epoch FROM a.hora_celular) * 1000)::bigint)
               FROM anulaciones a
               JOIN usuarios u ON u.bodega_id = a.bodega_id AND u.id = a.usuario_id
              ORDER BY a.version, a.venta_id",
        )
        .await
    }

    /// Lo que devolvió el libro, por versión: `venta.número|producto|cambio@versión`, y el cambio
    /// con `kg` si va en gramos. Cada fila va por la línea que devuelve.
    pub async fn devuelto(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(l.venta_id::text, 2) || '.' || l.numero,
                              right(m.producto_id::text, 2),
                              m.cambio || CASE WHEN m.por_kilo THEN 'kg' ELSE '' END
                                       || '@' || m.version)
               FROM movimientos_stock m
               LEFT JOIN venta_lineas l ON l.bodega_id = m.bodega_id AND l.movimiento_id = m.anula
              WHERE m.tipo = 'anulacion' ORDER BY m.version, l.venta_id, l.numero",
        )
        .await
    }

    /// Las líneas con todo lo que se guarda, por venta: `venta.número|modo|producto|cantidad|precio|
    /// el del catálogo|importe|costo|movimiento|nombre`. Lo vacío va como `-`, y el movimiento es
    /// `cambio@versión`, con `kg` si va en gramos.
    pub async fn lineas_enteras(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(l.venta_id::text, 2) || '.' || l.numero, l.modo,
                              coalesce(right(l.producto_id::text, 2), '-'),
                              coalesce(l.cantidad::text, '-'), coalesce(l.precio::text, '-'),
                              coalesce(l.precio_catalogo::text, '-'), l.importe,
                              coalesce(l.costo::text, '-'),
                              coalesce(m.cambio || CASE WHEN m.por_kilo THEN 'kg' ELSE '' END
                                       || '@' || m.version, '-'),
                              l.nombre)
               FROM venta_lineas l
               JOIN ventas v ON v.bodega_id = l.bodega_id AND v.id = l.venta_id
               LEFT JOIN movimientos_stock m
                      ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
              ORDER BY v.version, v.id, l.numero",
        )
        .await
    }

    /// La bitácora: `acción|celular|producto|antes|después`, por hora y sin las `vistas` primeras
    /// filas.
    pub async fn anotado(&self, vistas: usize) -> Vec<String> {
        let mut filas = self
            .filas(
                "SELECT concat_ws('|', b.accion, u.celular, coalesce(right(b.objeto::text, 2), '-'),
                                  coalesce(b.antes::text, '-'), coalesce(b.despues::text, '-'))
                   FROM bitacora b
                   JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
                  ORDER BY b.en, b.accion",
            )
            .await;
        filas.split_off(vistas)
    }

    /// Corre `orden`, que cambia varias filas de `intentos_ingreso`, sin nadie más escribiendo ahí. El
    /// servidor toma las suyas por orden de clave, y una orden que las toma en cualquier otro se trabaría
    /// con él. Así espera a que termine quien ya empezó, y los que lleguen después la esperan.
    pub async fn sql_en_intentos(&self, orden: &str) {
        // Las dos van juntas, y PostgreSQL las corre en una sola transacción.
        self.sql(&format!(
            "LOCK TABLE intentos_ingreso IN SHARE ROW EXCLUSIVE MODE; {orden}"
        ))
        .await;
    }

    /// Deja todos los topes en cero.
    pub async fn olvidar_intentos(&self) {
        self.sql_en_intentos("DELETE FROM intentos_ingreso").await;
    }

    /// Los intentos contados, sumando todos los topes, llegan a ser esos. Devolver uno puede
    /// tardar un poco más que la respuesta.
    pub async fn quedan_contados(&self, esperados: usize) {
        let suma = "SELECT coalesce(sum(cardinality(fallos)), 0)::text FROM intentos_ingreso";
        let mut hay = Vec::new();
        for _ in 0..60 {
            hay = self.filas(suma).await;
            if hay == [esperados.to_string()] {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("quedaron contados {hay:?} y no {esperados}");
    }

    /// Hace como si pasara ese tiempo para los topes.
    pub async fn pasan(&self, tiempo: &str) {
        self.sql_en_intentos(&format!(
            "UPDATE intentos_ingreso SET
                 fallos = ARRAY(SELECT f - interval '{tiempo}' FROM unnest(fallos) f ORDER BY f),
                 bloqueado_hasta = bloqueado_hasta - interval '{tiempo}'"
        ))
        .await;
    }

    /// Cuántas bodegas, usuarios y sesiones hay.
    pub async fn cuentas(&self) -> [i64; 3] {
        let fila = sqlx::query(
            "SELECT (SELECT count(*) FROM bodegas), (SELECT count(*) FROM usuarios),
                    (SELECT count(*) FROM sesiones)",
        )
        .fetch_one(&self.admin)
        .await
        .unwrap();
        [fila.get(0), fila.get(1), fila.get(2)]
    }

    /// Todas las filas de todas las tablas, como texto; o solo las de una bodega.
    /// Lee el catálogo: una tabla nueva entra sola.
    pub async fn foto(&self, bodega: Option<&str>) -> Vec<String> {
        self.foto_sin("", bodega).await
    }

    /// La foto de todo menos `intentos_ingreso`: un pedido rechazado sí cambia su cuenta de
    /// intentos, y nada más.
    pub async fn foto_sin_intentos(&self) -> Vec<String> {
        self.foto_sin("intentos_ingreso", None).await
    }

    async fn foto_sin(&self, omitida: &str, bodega: Option<&str>) -> Vec<String> {
        let tablas = sqlx::query(
            "SELECT t.table_name::text,
                    (SELECT c.column_name::text FROM information_schema.columns c
                      WHERE c.table_schema = 'public' AND c.table_name = t.table_name
                        AND c.column_name = CASE t.table_name WHEN 'bodegas' THEN 'id'
                                                              ELSE 'bodega_id' END)
               FROM information_schema.tables t
              WHERE t.table_schema = 'public' AND t.table_name <> '_sqlx_migrations'
              ORDER BY 1",
        )
        .fetch_all(&self.admin)
        .await
        .unwrap();
        let mut foto = Vec::new();
        for fila in tablas {
            let tabla: String = fila.get(0);
            if tabla == omitida {
                continue;
            }
            let columna: Option<String> = fila.get(1);
            let filtro = match (bodega, columna) {
                (None, _) => String::new(),
                (Some(id), Some(columna)) => format!("WHERE {columna} = '{id}'"),
                (Some(_), None) => continue,
            };
            let consulta =
                format!("SELECT '{tabla} ' || t::text FROM {tabla} t {filtro} ORDER BY 1");
            foto.extend(self.filas(&consulta).await);
        }
        foto
    }
}

/// Desde este largo, un secreto no sale solo entre lo que es al azar.
const YA_ES_LARGO: usize = 12;

impl Prueba {
    /// En qué tablas está alguno de esos secretos: `tabla: secreto`, o `tabla: secreto, en bytes`. Vacío:
    /// en ninguna. Es la única forma de buscar un secreto en la base.
    ///
    /// Uno corto, como un PIN, se busca sin lo que es al azar: seis cifras cualesquiera salen solas de vez
    /// en cuando en un identificador, una hora, una huella o un PIN cifrado (`HALLAZGOS.md`, 002). De un
    /// texto se quita solo el cifrado, no lo que tenga al lado. Escritos en bytes son 12 signos o más: así,
    /// y los largos de todas formas, se buscan en todo.
    pub async fn donde_estan(&self, secretos: &[&str]) -> Vec<String> {
        const CIFRADO: &str = r"\$argon2id\$v=[0-9]+\$m=[0-9]+,t=[0-9]+,p=[0-9]+\$[A-Za-z0-9+/]{22}\$[A-Za-z0-9+/]{43}";
        // Lo legible de cada columna. Lo que falta es al azar: un identificador, una hora o unos bytes.
        let consulta = format!(
            "SELECT c.table_name::text,
                    string_agg(CASE WHEN c.data_type = 'text'
                                    THEN format('regexp_replace(%I, ''{CIFRADO}'', ''cifrado'', ''g'')',
                                                c.column_name)
                                    ELSE format('%I::text', c.column_name) END, ', ')
                        FILTER (WHERE c.udt_name NOT IN ('uuid', '_uuid', 'timestamptz', '_timestamptz',
                                                         'timestamp', 'time', 'bytea', '_bytea'))
               FROM information_schema.columns c
               JOIN information_schema.tables t USING (table_schema, table_name)
              WHERE c.table_schema = 'public' AND t.table_type = 'BASE TABLE'
                AND c.table_name <> '_sqlx_migrations'
              GROUP BY 1 ORDER BY 1"
        );
        let tablas = sqlx::query(AssertSqlSafe(consulta))
            .fetch_all(&self.admin)
            .await
            .unwrap();
        let mut hallados = Vec::new();
        for fila in tablas {
            let tabla: String = fila.get(0);
            let legible: Option<String> = fila.get(1);
            let legible = legible.map_or("''".to_owned(), |c| format!("concat_ws(' | ', {c})"));
            let legible = format!("SELECT {legible} FROM {tabla}");
            let legible = self.filas(&legible).await.join("\n");
            let todo = format!("SELECT t::text FROM {tabla} t");
            let todo = self.filas(&todo).await.join("\n");
            for secreto in secretos {
                let largo = secreto.len() >= YA_ES_LARGO;
                if legible.contains(secreto) || (largo && todo.contains(secreto)) {
                    hallados.push(format!("{tabla}: {secreto}"));
                }
                let en_bytes: String = secreto.bytes().map(|b| format!("{b:02x}")).collect();
                if todo.contains(&en_bytes) {
                    hallados.push(format!("{tabla}: {secreto}, en bytes"));
                }
            }
        }
        hallados
    }
}

/// La foto de una base anterior a la 009, como debe verse al migrarla: el libro gana una columna,
/// vacía, y no cambia nada más.
pub fn con_la_columna_de_la_009(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        if fila.starts_with("movimientos_stock (") {
            assert_eq!(fila.pop(), Some(')'));
            fila.push_str(",)");
        }
    }
    foto
}

/// La foto de una base anterior a la 010, como debe verse al migrarla: las ventas ganan una columna,
/// vacía, y no cambia nada más.
pub fn con_la_columna_de_la_010(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        if fila.starts_with("ventas (") {
            assert_eq!(fila.pop(), Some(')'));
            fila.push_str(",)");
        }
    }
    foto
}

/// La foto de una base de la 010, como debe verse al migrarla: las cuentas ganan cuatro columnas,
/// vacías, y no cambia nada más.
pub fn con_las_columnas_de_la_011(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        if fila.starts_with("movimientos_cuenta (") {
            assert_eq!(fila.pop(), Some(')'));
            fila.push_str(",,,,)");
        }
    }
    foto
}

/// La foto de una base de la 011, como debe verse al migrarla: las sesiones ganan el modelo, vacío, y
/// no cambia nada más.
pub fn con_la_columna_de_la_013(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        if fila.starts_with("sesiones (") {
            assert_eq!(fila.pop(), Some(')'));
            fila.push_str(",)");
        }
    }
    foto
}

/// La foto de una base de la 013, como debe verse al migrarla: las ventas ganan el cierre, vacío; las
/// sesiones, cuándo se les quitó el acceso, vacío; y las bodegas, hasta dónde revisó el dueño, en 0. No
/// cambia nada más.
pub fn con_las_columnas_de_la_014(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        for (tabla, nueva) in [
            ("ventas (", ",)"),
            ("sesiones (", ",)"),
            ("bodegas (", ",0)"),
        ] {
            if fila.starts_with(tabla) {
                assert_eq!(fila.pop(), Some(')'));
                fila.push_str(nueva);
            }
        }
    }
    foto
}

/// La foto de una base de la 016, como debe verse al migrarla: los productos ganan el mínimo, el
/// vencimiento y, desde la 019, su foto; el libro, el vencimiento. Todo vacío, y no cambia nada más.
pub fn con_las_columnas_de_la_017(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        for (tabla, nuevas) in [("productos (", ",,,)"), ("movimientos_stock (", ",)")] {
            if fila.starts_with(tabla) {
                assert_eq!(fila.pop(), Some(')'));
                fila.push_str(nuevas);
            }
        }
    }
    foto
}

/// La foto de una base migrada a la 022, sin las dos columnas que gana `bodegas`: una vale la hora de
/// migrar, y ninguna otra columna cambia. Sirve para las filas como texto, `bodegas (…)`.
pub fn sin_las_columnas_de_la_022(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        if !fila.starts_with("bodegas (") {
            continue;
        }
        assert_eq!(fila.pop(), Some(')'));
        for _ in 0..2 {
            let coma = fila.rfind(',').unwrap();
            let ida = fila.split_off(coma);
            assert!(ida.starts_with(",\"2") && ida.ends_with('"'), "{ida}");
        }
        fila.push(')');
    }
    foto
}

/// La foto de una base migrada a la 023, sin lo que gana cada fila: una persona, su nombre, vacío, y si perdió el
/// acceso por el plan, que no; una venta, quién la entregó, vacío; y un costo, su llegada, que se llena al migrar.
/// Sirve para las filas como texto, `usuarios (…)`. Falla si alguna trae otra cosa.
pub fn sin_las_columnas_de_la_023(mut foto: Vec<String>) -> Vec<String> {
    for fila in &mut foto {
        if let Some(sin) = fila.strip_suffix(",,f)")
            && fila.starts_with("usuarios (")
        {
            *fila = format!("{sin})");
        } else if fila.starts_with("ventas (") || fila.starts_with("costos (") {
            let coma = fila.rfind(',').unwrap();
            let ida = fila.split_off(coma);
            let ida = ida[1..].trim_end_matches(')');
            let una_llegada = fila.starts_with("costos (") && ida.len() == 36;
            assert!(ida.is_empty() || una_llegada, "{ida}");
            fila.push(')');
        } else {
            assert!(!fila.starts_with("usuarios ("), "ganó otra cosa: {fila}");
        }
    }
    foto
}

/// El servidor de hoy lee y escribe las columnas de la 0020 y la 0021. Para sembrar con él una base de antes, se le
/// prestan, con sus permisos. Hay que quitarlas antes de sacar la foto y de migrar.
pub async fn prestar_las_columnas_de_la_023(admin: &PgPool) {
    let orden = "ALTER TABLE usuarios ADD COLUMN nombre text,
                     ADD COLUMN por_plan boolean NOT NULL DEFAULT false;
                 ALTER TABLE ventas ADD COLUMN entrego_id uuid;
                 ALTER TABLE costos ADD COLUMN llegada_id uuid;
                 GRANT SELECT (bodega_id, id, rol, activo, nombre) ON usuarios TO mb_tienda;
                 GRANT INSERT (entrego_id) ON ventas TO mb_tienda;
                 GRANT INSERT (llegada_id) ON costos TO mb_tienda";
    sqlx::raw_sql(orden).execute(admin).await.unwrap();
}

pub async fn quitar_las_columnas_de_la_023(admin: &PgPool) {
    let orden = "ALTER TABLE usuarios DROP COLUMN nombre, DROP COLUMN por_plan;
                 ALTER TABLE ventas DROP COLUMN entrego_id;
                 ALTER TABLE costos DROP COLUMN llegada_id;
                 REVOKE SELECT ON usuarios FROM mb_tienda";
    sqlx::raw_sql(orden).execute(admin).await.unwrap();
}

/// El servidor de hoy lee las columnas de la 0019. Para sembrar con él una base de antes, se le
/// prestan, con un «Solo ver» que no llega. Hay que quitarlas antes de sacar la foto y de migrar.
pub async fn prestar_las_columnas_de_la_022(admin: &PgPool) {
    let orden = "ALTER TABLE bodegas
                     ADD COLUMN suscripcion_en timestamptz NOT NULL DEFAULT now(),
                     ADD COLUMN solo_ver_desde timestamptz NOT NULL DEFAULT '2999-01-01'";
    sqlx::raw_sql(orden).execute(admin).await.unwrap();
}

pub async fn quitar_las_columnas_de_la_022(admin: &PgPool) {
    let orden = "ALTER TABLE bodegas DROP COLUMN suscripcion_en, DROP COLUMN solo_ver_desde";
    sqlx::raw_sql(orden).execute(admin).await.unwrap();
}

/// El servidor de hoy lee y escribe las columnas de la 0015 y la 0016. Para sembrar con él una base de
/// antes, se le prestan, con sus permisos. Hay que quitarlas antes de migrar. Van al final de su fila:
/// una foto sacada con ellas puestas, vacías, sirve para comparar después de migrar.
pub async fn prestar_las_columnas_de_la_017(admin: &PgPool) {
    let orden = "ALTER TABLE productos ADD COLUMN minimo bigint, ADD COLUMN vence date,
                     ADD COLUMN foto uuid;
                 ALTER TABLE movimientos_stock ADD COLUMN vence date;
                 GRANT INSERT (minimo, vence), UPDATE (minimo, vence, foto) ON productos TO mb_tienda;
                 GRANT INSERT (vence) ON movimientos_stock TO mb_tienda";
    sqlx::raw_sql(orden).execute(admin).await.unwrap();
}

pub async fn quitar_las_columnas_de_la_017(admin: &PgPool) {
    let orden = "ALTER TABLE productos DROP COLUMN minimo, DROP COLUMN vence, DROP COLUMN foto;
                 ALTER TABLE movimientos_stock DROP COLUMN vence";
    sqlx::raw_sql(orden).execute(admin).await.unwrap();
}

/// Una venta como quedó en la base. Las horas van en milisegundos desde 1970, y las marcas, en orden
/// alfabético.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quedo {
    pub hora: i64,
    pub marcas: Vec<String>,
    pub cierre: Option<i64>,
    /// El celular de quien quedó como que la hizo.
    pub persona: String,
    pub hora_celular: i64,
    pub reloj_celular: i64,
}

/// Una venta como la dejaba el servidor antes de la 010. El de ahora escribe una columna que esa base
/// no tiene: por la ruta no entraría.
pub struct VentaVieja<'a> {
    pub id: String,
    /// Quién la hizo: `dueno` o `vendedor`.
    pub rol: &'a str,
    /// Lo que envió el celular.
    pub cuerpo: &'a Value,
    /// Monto exacto y redondeo.
    pub cobro: [i64; 2],
    /// De cada línea: unidades o gramos, importe y costo.
    pub lineas: &'a [(Option<i64>, i64, Option<i64>)],
    pub marcas: &'a str,
}

/// La pone en la base de esa bodega y sube la versión. El stock lo mueve la base, si el producto va
/// como se vendió.
pub async fn vender_a_mano(admin: &PgPool, bodega: &str, venta: VentaVieja<'_>) {
    let VentaVieja {
        id,
        rol,
        cuerpo,
        cobro: [exacto, redondeo],
        lineas,
        marcas,
    } = venta;
    let enviadas = cuerpo["lineas"].as_array().unwrap();
    assert_eq!(enviadas.len(), lineas.len());
    let filas: Vec<Value> = enviadas
        .iter()
        .zip(lineas)
        .map(|(linea, (cantidad, importe, costo))| {
            json!({
                "modo": linea["modo"], "producto_id": linea["producto_id"],
                "precio": linea["precio"], "cantidad": cantidad, "importe": importe,
                "costo": costo,
            })
        })
        .collect();
    let (filas, total) = (Value::from(filas), exacto - redondeo);
    let (medio, declarado) = (cuerpo["pago"]["medio"].as_str().unwrap(), &cuerpo["total"]);
    let (paga_con, hora) = (&cuerpo["pago"]["paga_con"], &cuerpo["hora"]);
    let reloj = &cuerpo["reloj"];
    let orden = format!(
        "UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}';
         INSERT INTO ventas
             (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
              total_declarado, paga_con, hora_celular, reloj_celular, hora, marcas, version)
         SELECT b.id, '{id}', u.id, '{DISPOSITIVO}', '{medio}', {exacto}, {redondeo}, {total},
                {declarado}, {paga_con}, h.hora, h.reloj, h.hora, '{marcas}', b.version
           FROM bodegas b JOIN usuarios u ON u.bodega_id = b.id AND u.rol = '{rol}',
                LATERAL (SELECT timestamptz 'epoch' + {hora} * interval '1 millisecond' AS hora,
                                timestamptz 'epoch' + {reloj} * interval '1 millisecond' AS reloj) h
          WHERE b.id = '{bodega}';
         WITH lineas AS MATERIALIZED (
             SELECT l.*, p.nombre, p.precio AS precio_catalogo, v.version, v.usuario_id,
                    CASE WHEN p.id IS NOT NULL THEN gen_random_uuid() END AS movimiento_id
               FROM ventas v,
                    ROWS FROM (jsonb_to_recordset('{filas}') AS (modo text, producto_id uuid,
                               precio bigint, cantidad bigint, importe bigint, costo bigint))
                        WITH ORDINALITY
                        AS l (modo, producto_id, precio, cantidad, importe, costo, numero)
               LEFT JOIN productos p ON p.bodega_id = '{bodega}' AND p.id = l.producto_id
                                    AND (p.se_vende_por = 'unidad') = (l.modo = 'unidad')
              WHERE v.bodega_id = '{bodega}' AND v.id = '{id}'
         ), movimientos AS (
             INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
             SELECT '{bodega}', movimiento_id, producto_id, 'venta', modo <> 'unidad', -cantidad,
                    version, usuario_id
               FROM lineas WHERE movimiento_id IS NOT NULL
         )
         INSERT INTO venta_lineas
             (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad, precio,
              precio_catalogo, importe, costo, movimiento_id)
         SELECT '{bodega}', '{id}', l.numero, l.producto_id, coalesce(p.nombre, 'Otro monto'), l.modo,
                l.cantidad, l.precio, l.precio_catalogo, l.importe, l.costo, l.movimiento_id
           FROM lineas l
           LEFT JOIN productos p ON p.bodega_id = '{bodega}' AND p.id = l.producto_id"
    );
    sqlx::raw_sql(AssertSqlSafe(orden))
        .execute(admin)
        .await
        .unwrap();
}

/// Hace que la base rechace toda fila nueva de esa tabla, con un error que trae la fila entera.
pub async fn romper(prueba: &Prueba, tabla: &str) {
    prueba
        .sql(&format!(
            "CREATE OR REPLACE FUNCTION rechazar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'no cabe %', NEW USING DETAIL = NEW::text; END $$;
             CREATE TRIGGER rechazar BEFORE INSERT ON {tabla}
                 FOR EACH ROW EXECUTE FUNCTION rechazar()"
        ))
        .await;
}

/// Como [`romper`], al cambiar una fila en vez de agregarla.
pub async fn romper_cambios(prueba: &Prueba, tabla: &str) {
    prueba
        .sql(&format!(
            "CREATE OR REPLACE FUNCTION rechazar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'no cabe %', NEW USING DETAIL = NEW::text; END $$;
             CREATE TRIGGER rechazar BEFORE UPDATE ON {tabla}
                 FOR EACH ROW EXECUTE FUNCTION rechazar()"
        ))
        .await;
}

pub async fn reparar(prueba: &Prueba, tabla: &str) {
    prueba
        .sql(&format!("DROP TRIGGER rechazar ON {tabla}"))
        .await;
}

/// Una bodega con su dueño y su sesión, sin calcular ningún PIN.
pub async fn tienda(prueba: &Prueba) -> (Router, String) {
    prueba.cuenta(BODEGA, CELULAR).await;
    let token = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    (prueba.servidor(CLAVE), token)
}

// --- Saldos ---

/// Los productos cuyo stock no es la suma de su libro, o cuyo `contado` no es lo que ese libro
/// dice. Solo cuentan las filas anotadas como el producto se vende hoy.
const DESCUADRES: &str = "
    SELECT concat_ws(' ', p.nombre, '(' || p.id || '):', 'stock', p.stock, 'y su libro suma',
                     l.suma || ';', 'contado', p.contado, 'y su libro dice', l.contado)
      FROM productos p
      CROSS JOIN LATERAL (
          SELECT coalesce(sum(m.cambio), 0) AS suma,
                 coalesce((array_agg(m.motivo IS DISTINCT FROM 'cambio_de_forma'
                                     ORDER BY m.version DESC)
                           FILTER (WHERE m.tipo IN ('llegada', 'correccion')))[1], false) AS contado
            FROM movimientos_stock m
           WHERE m.bodega_id = p.bodega_id AND m.producto_id = p.id
             AND m.por_kilo = (p.se_vende_por = 'kilo')) l
     WHERE p.stock <> l.suma OR p.contado <> l.contado
     ORDER BY 1";

/// Lo que no cuadra de las ventas (specs 006, 008 y 014, `contrato/valores.md`, «Siempre cuadra»). Cada
/// marca se vuelve a sacar de las columnas de la venta y de sus líneas: «Otro monto» no tiene
/// producto y por eso nunca marca, y lo que va por peso o por monto mueve gramos.
///
/// `llego_tras_contar` sale del libro: el último conteo o corrección que había de algo que ella restó,
/// por `version`, fue más de 5 minutos después de la hora de la venta. Cada conteo vale para lo que
/// llegó entre él y el siguiente. Se parte de los conteos, que son pocos:
/// partiendo de cada venta, con 200 000 no alcanza el tiempo.
const VENTAS_QUE_NO_CUADRAN: &str = "
    WITH conteos AS MATERIALIZED (
        SELECT bodega_id, producto_id, en, version,
               lead(version) OVER (PARTITION BY bodega_id, producto_id ORDER BY version) AS siguiente
          FROM movimientos_stock
         WHERE tipo = 'correccion'
           AND motivo NOT IN ('al_crear', 'al_recibir', 'cambio_de_forma')
    ), tardias AS MATERIALIZED (
        SELECT DISTINCT v.bodega_id, v.id
          FROM conteos c
          JOIN movimientos_stock m ON m.bodega_id = c.bodega_id AND m.producto_id = c.producto_id
                                  AND m.tipo = 'venta' AND m.version > c.version
                                  AND (c.siguiente IS NULL OR m.version < c.siguiente)
          JOIN venta_lineas l ON l.bodega_id = m.bodega_id AND l.movimiento_id = m.id
          JOIN ventas v ON v.bodega_id = l.bodega_id AND v.id = l.venta_id
         WHERE c.en > v.hora + interval '5 minutes'
    ), cada AS (
        SELECT right(v.id::text, 2) AS id, v.monto_exacto,
               count(l.numero) AS lineas, coalesce(max(l.numero), 0) AS ultima,
               coalesce(sum(l.importe), 0) AS suma,
               ARRAY(SELECT unnest(v.marcas) ORDER BY 1) AS marcas,
               ARRAY(SELECT marca FROM (VALUES
                         ('total_distinto', v.total_declarado <> v.total),
                         ('precio_distinto', bool_or(l.precio_catalogo <> l.precio)),
                         ('forma_cambiada', bool_or(l.producto_id IS NOT NULL
                                                    AND l.movimiento_id IS NULL)),
                         ('hora_corregida',
                          abs(extract(epoch FROM v.hora - v.hora_celular)) > 300),
                         ('tras_un_cierre', v.cierre IS NOT NULL),
                         ('llego_tras_contar', t.id IS NOT NULL),
                         -- Depende de cómo estaba la bodega al llegar, y activar o deshacer lo
                         -- cambia: aquí solo se admite. Cada caso lo comprueba su prueba (spec 022).
                         ('en_solo_ver', 'en_solo_ver' = ANY (v.marcas))
                     ) AS tabla (marca, le_toca) WHERE le_toca ORDER BY 1) AS le_tocan
          FROM ventas v
          LEFT JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
          LEFT JOIN tardias t ON t.bodega_id = v.bodega_id AND t.id = v.id
         GROUP BY v.bodega_id, v.id, t.id
    )
    SELECT 'venta ' || id || ': tiene ' || lineas || ' líneas y la última es la ' || ultima
      FROM cada WHERE lineas = 0 OR lineas <> ultima
    UNION ALL
    SELECT 'venta ' || id || ': cobra ' || monto_exacto || ' y sus líneas suman ' || suma
      FROM cada WHERE suma <> monto_exacto
    UNION ALL
    SELECT 'venta ' || id || ': lleva ' || marcas::text || ' y le tocan ' || le_tocan::text
      FROM cada WHERE marcas <> le_tocan
    UNION ALL
    SELECT concat_ws(' ', 'venta', right(l.venta_id::text, 2) || ',', 'línea', l.numero || ':',
                     l.cantidad, 'de', right(l.producto_id::text, 2), 'y en el libro', m.tipo,
                     m.cambio, 'de', right(m.producto_id::text, 2),
                     CASE WHEN m.por_kilo THEN 'por kilo' ELSE 'por unidad' END)
      FROM venta_lineas l
      JOIN movimientos_stock m ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
     WHERE m.tipo <> 'venta' OR m.producto_id <> l.producto_id
        OR m.por_kilo <> (l.modo IN ('peso', 'monto')) OR m.cambio <> -l.cantidad
    UNION ALL
    SELECT concat_ws(' ', 'venta', right(venta_id::text, 2) || ',', 'línea', numero || ':',
                     'el precio del catálogo y el movimiento van los dos o ninguno')
      FROM venta_lineas WHERE (precio_catalogo IS NULL) <> (movimiento_id IS NULL)
    UNION ALL
    SELECT concat_ws(' ', 'el libro vende', m.cambio, 'de', right(m.producto_id::text, 2),
                     'sin ninguna venta')
      FROM movimientos_stock m
     WHERE m.tipo = 'venta'
       AND NOT EXISTS (SELECT FROM venta_lineas l
                        WHERE l.bodega_id = m.bodega_id AND l.movimiento_id = m.id)
     ORDER BY 1";

/// Lo que no cuadra de las anulaciones (spec 009, `contrato/valores.md`, «Siempre cuadra»): cada fila
/// `anulacion` devuelve la de una línea de una venta anulada, entera, en esa anulación y de esa
/// persona; y la línea que no volvió es de un producto que cambió de forma.
///
/// Lo que no ve: uno sin contar y en 0 cambia de forma sin dejar fila. Si se anula en ese momento y
/// después vuelve a su forma, parece sin devolver. Ninguna prueba debe terminar así.
///
/// Desde la 023 una compra también se anula. Las filas que devuelven una llegada se miran en
/// [`compras::descuadradas`]: valen las de `compras_anuladas`, y solo esas.
const ANULACIONES_QUE_NO_CUADRAN: &str = "
    WITH devueltas AS (
        SELECT a.cambio, a.version, a.usuario_id, a.producto_id, a.por_kilo, m.cambio AS vendido,
               m.producto_id AS de_producto, m.por_kilo AS de_kilo,
               'venta ' || right(l.venta_id::text, 2) || ', línea ' || l.numero || ': ' AS donde,
               n.version AS anulada, n.usuario_id AS anulo
          FROM movimientos_stock a
          LEFT JOIN movimientos_stock m
                 ON m.bodega_id = a.bodega_id AND m.id = a.anula AND m.tipo = 'venta'
          LEFT JOIN venta_lineas l ON l.bodega_id = m.bodega_id AND l.movimiento_id = m.id
          LEFT JOIN anulaciones n ON n.bodega_id = l.bodega_id AND n.venta_id = l.venta_id
         WHERE a.tipo = 'anulacion'
           AND NOT EXISTS (SELECT FROM movimientos_stock o
                            WHERE o.bodega_id = a.bodega_id AND o.id = a.anula AND o.tipo = 'llegada')
    )
    SELECT concat_ws(' ', 'el libro devuelve', cambio, 'de', right(producto_id::text, 2),
                     'sin ninguna venta anulada')
      FROM devueltas WHERE anulada IS NULL
    UNION ALL
    SELECT concat_ws(' ', donde || 'vendió', vendido, 'de', right(de_producto::text, 2),
                     CASE WHEN de_kilo THEN 'por kilo' ELSE 'por unidad' END, 'y volvió', cambio,
                     'de', right(producto_id::text, 2),
                     CASE WHEN por_kilo THEN 'por kilo' ELSE 'por unidad' END)
      FROM devueltas
     WHERE anulada IS NOT NULL AND (cambio, producto_id, por_kilo) IS DISTINCT FROM
                                   (-vendido, de_producto, de_kilo)
    UNION ALL
    SELECT donde || 'volvió en la versión ' || version || ' y se anuló en la ' || anulada
      FROM devueltas WHERE version <> anulada
    UNION ALL
    SELECT donde || 'la devolvió otra persona' FROM devueltas WHERE usuario_id <> anulo
    UNION ALL
    SELECT 'venta ' || right(l.venta_id::text, 2) || ', línea ' || l.numero
           || ': no volvió, y su producto no cambió de forma'
      FROM anulaciones n
      JOIN venta_lineas l ON l.bodega_id = n.bodega_id AND l.venta_id = n.venta_id
      JOIN movimientos_stock m ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
      JOIN productos p ON p.bodega_id = m.bodega_id AND p.id = m.producto_id
     WHERE (p.se_vende_por = 'kilo') = m.por_kilo
       AND NOT EXISTS (SELECT FROM movimientos_stock a
                        WHERE a.bodega_id = m.bodega_id AND a.anula = m.id)
       AND NOT EXISTS (SELECT FROM movimientos_stock c
                        WHERE c.bodega_id = m.bodega_id AND c.producto_id = m.producto_id
                          AND c.motivo = 'cambio_de_forma'
                          AND c.version > m.version AND c.version < n.version)
     ORDER BY 1";

/// Lo que no cuadra de las cuentas (specs 010 y 011, `contrato/valores.md`, «Siempre cuadra»): la deuda
/// y la última vez salen del libro, y cada fiado tiene una fila igual a él, que ninguna otra venta
/// tiene. Cada anulación devuelve entera otra fila; un fiado está devuelto si y solo si su venta está
/// anulada; cada redondeo es de un pago en efectivo, y ningún saldo a favor pasa de lo pagado.
const DEUDAS_QUE_NO_CUADRAN: &str = "
    SELECT 'cliente ' || right(c.id::text, 2) || ': debe ' || c.deuda || ' y su libro suma ' || l.suma
      FROM clientes c
      CROSS JOIN LATERAL (SELECT coalesce(sum(m.cambio), 0) AS suma, max(m.hora) AS ultima
                            FROM movimientos_cuenta m
                           WHERE m.bodega_id = c.bodega_id AND m.cliente_id = c.id) l
     WHERE c.deuda <> l.suma
    UNION ALL
    SELECT 'cliente ' || right(c.id::text, 2) || ': su última vez no es la de su libro'
      FROM clientes c
     WHERE c.ultima_vez IS DISTINCT FROM
           (SELECT max(m.hora) FROM movimientos_cuenta m
             WHERE m.bodega_id = c.bodega_id AND m.cliente_id = c.id)
    UNION ALL
    SELECT concat_ws(' ', 'venta', right(v.id::text, 2) || ': es', v.medio, 'y tiene',
                     count(m.id), 'filas en la cuenta')
      FROM ventas v
      LEFT JOIN movimientos_cuenta m ON m.bodega_id = v.bodega_id AND m.venta_id = v.id
     GROUP BY v.bodega_id, v.id, v.medio
    HAVING count(m.id) <> CASE v.medio WHEN 'fiado' THEN 1 ELSE 0 END
    UNION ALL
    SELECT concat_ws(' ', 'venta', right(v.id::text, 2) || ': su fila en la cuenta no es igual en',
                     concat_ws(', ',
                               CASE WHEN m.tipo <> 'fiado' THEN 'tipo' END,
                               CASE WHEN m.cliente_id <> v.cliente_id THEN 'cliente' END,
                               CASE WHEN m.cambio <> v.total THEN 'total' END,
                               CASE WHEN m.hora <> v.hora THEN 'hora' END,
                               CASE WHEN m.version <> v.version THEN 'versión' END,
                               CASE WHEN m.usuario_id <> v.usuario_id THEN 'persona' END))
      FROM ventas v
      JOIN movimientos_cuenta m ON m.bodega_id = v.bodega_id AND m.venta_id = v.id
     WHERE v.medio = 'fiado'
       AND (m.tipo, m.cliente_id, m.cambio, m.hora, m.version, m.usuario_id)
           <> ('fiado', v.cliente_id, v.total, v.hora, v.version, v.usuario_id)
    UNION ALL
    SELECT concat_ws(' ', 'cliente', right(a.cliente_id::text, 2) || ': su anulación de', a.cambio,
                     'no devuelve entero un', m.tipo, 'de', m.cambio, 'por su',
                     concat_ws(', ',
                               CASE WHEN m.tipo = 'anulacion' THEN 'tipo' END,
                               CASE WHEN m.cliente_id <> a.cliente_id THEN 'cliente' END,
                               CASE WHEN m.hora <> a.hora THEN 'hora' END,
                               CASE WHEN m.cambio <> -a.cambio THEN 'monto' END))
      FROM movimientos_cuenta a
      JOIN movimientos_cuenta m ON m.bodega_id = a.bodega_id AND m.id = a.anula
     WHERE m.tipo = 'anulacion' OR (m.cliente_id, m.hora, m.cambio) <> (a.cliente_id, a.hora, -a.cambio)
    UNION ALL
    SELECT 'venta ' || right(m.venta_id::text, 2)
           || CASE WHEN d.id IS NULL THEN ': está anulada y su fiado no está devuelto'
                   WHEN a.venta_id IS NULL THEN ': su fiado está devuelto y no está anulada'
                   WHEN d.version <> a.version THEN ': su fiado se devolvió en otra versión'
                   ELSE ': su fiado lo devolvió otra persona' END
      FROM movimientos_cuenta m
      LEFT JOIN movimientos_cuenta d ON d.bodega_id = m.bodega_id AND d.anula = m.id
      LEFT JOIN anulaciones a ON a.bodega_id = m.bodega_id AND a.venta_id = m.venta_id
     WHERE m.tipo = 'fiado'
       AND ((d.id IS NULL) <> (a.venta_id IS NULL)
            OR (d.version, d.usuario_id) <> (a.version, a.usuario_id))
    UNION ALL
    SELECT concat_ws(' ', 'cliente', right(r.cliente_id::text, 2) || ': su redondeo de', r.cambio,
                     'es de un', p.tipo, 'con otro',
                     concat_ws(', ',
                               CASE WHEN p.medio IS DISTINCT FROM 'efectivo' THEN 'medio' END,
                               CASE WHEN p.cliente_id <> r.cliente_id THEN 'cliente' END,
                               CASE WHEN p.version <> r.version THEN 'versión' END))
      FROM movimientos_cuenta r
      JOIN movimientos_cuenta p ON p.bodega_id = r.bodega_id AND p.id = r.de_pago
     WHERE p.medio IS DISTINCT FROM 'efectivo'
        OR (p.cliente_id, p.version) <> (r.cliente_id, r.version)
    UNION ALL
    SELECT concat_ws(' ', 'pago', right(p.id::text, 2) || ': está anulado y su redondeo de', r.cambio,
                     'no')
      FROM movimientos_cuenta r
      JOIN movimientos_cuenta p ON p.bodega_id = r.bodega_id AND p.id = r.de_pago
      JOIN movimientos_cuenta a ON a.bodega_id = p.bodega_id AND a.anula = p.id
      LEFT JOIN movimientos_cuenta d ON d.bodega_id = r.bodega_id AND d.anula = r.id
     WHERE d.id IS NULL
    UNION ALL
    SELECT concat_ws(' ', 'cliente', right(c.id::text, 2) || ': tiene a favor', -c.deuda, 'y pagó',
                     l.pagado)
      FROM clientes c
      CROSS JOIN LATERAL (
          SELECT coalesce(sum(-p.cambio), 0) AS pagado FROM movimientos_cuenta p
           WHERE p.bodega_id = c.bodega_id AND p.cliente_id = c.id AND p.tipo = 'pago'
             AND NOT EXISTS (SELECT FROM movimientos_cuenta a
                              WHERE a.bodega_id = p.bodega_id AND a.anula = p.id)) l
     WHERE -c.deuda > l.pagado
     ORDER BY 1";

/// Lo que no cuadra de la suscripción (spec 020, CA-12), en las bodegas con algún pago anotado: `plan`
/// y `pago_hasta` son los de la última fila del libro, y también los de la última activación sin
/// deshacer; cada fila parte de donde quedó la de antes; y deshacer devuelve lo que había antes de la
/// que deshace. Las que nunca pagaron no se miran: otras pruebas les ponen el plan a mano.
const SUSCRIPCIONES_QUE_NO_CUADRAN: &str = "
    WITH libro AS (
        SELECT p.*, right(p.bodega_id::text, 4) AS cual,
               row_number() OVER de_la_bodega AS puesto,
               count(*) OVER (PARTITION BY p.bodega_id) AS filas,
               lag(p.plan) OVER de_la_bodega AS plan_previo,
               lag(p.hasta) OVER de_la_bodega AS hasta_previo,
               p.deshace IS NULL AND NOT EXISTS (
                   SELECT FROM pagos_suscripcion d
                    WHERE d.bodega_id = p.bodega_id AND d.deshace = p.id) AS vale
          FROM pagos_suscripcion p
        WINDOW de_la_bodega AS (PARTITION BY p.bodega_id ORDER BY p.numero)
    )
    SELECT 'bodega ' || l.cual || ': está en ' || b.plan || ' hasta ' || coalesce(b.pago_hasta::text, '-')
           || ' y la última fila dice ' || l.plan || ' hasta ' || coalesce(l.hasta::text, '-')
      FROM libro l JOIN bodegas b ON b.id = l.bodega_id
     WHERE l.puesto = l.filas AND (b.plan, b.pago_hasta) IS DISTINCT FROM (l.plan, l.hasta)
    UNION ALL
    SELECT 'bodega ' || right(b.id::text, 4) || ': no está como la dejó la última sin deshacer'
      FROM bodegas b
      JOIN LATERAL (
          SELECT plan, hasta FROM (
              SELECT l.plan, l.hasta, l.numero FROM libro l WHERE l.bodega_id = b.id AND l.vale
              UNION ALL
              SELECT l.plan_antes, l.hasta_antes, -1 FROM libro l
               WHERE l.bodega_id = b.id AND l.puesto = 1) filas
           ORDER BY numero DESC LIMIT 1) u ON true
     WHERE (b.plan, b.pago_hasta) IS DISTINCT FROM (u.plan, u.hasta)
    UNION ALL
    SELECT 'bodega ' || cual || ', fila ' || puesto || ': no parte de donde quedó la de antes'
      FROM libro WHERE puesto > 1 AND (plan_antes, hasta_antes) IS DISTINCT FROM (plan_previo, hasta_previo)
    UNION ALL
    SELECT 'bodega ' || d.cual || ', fila ' || d.puesto || ': no devuelve lo de antes de la que deshace'
      FROM libro d JOIN libro a ON a.bodega_id = d.bodega_id AND a.id = d.deshace
     WHERE a.deshace IS NOT NULL
        OR (d.plan, d.hasta) IS DISTINCT FROM (a.plan_antes, a.hasta_antes)
     ORDER BY 1";

/// Lo que no cuadra del stock, de las ventas, de las anulaciones, de las deudas y de las suscripciones.
/// Se conecta por su cuenta: la prueba puede haber dejado ocupada su única conexión.
async fn descuadres(conexion: &PgConnectOptions) -> Result<[Vec<String>; 5], sqlx::Error> {
    let mut base = conexion.connect().await?;
    let mut hallados = [vec![], vec![], vec![], vec![], vec![]];
    let consultas = [
        DESCUADRES,
        VENTAS_QUE_NO_CUADRAN,
        ANULACIONES_QUE_NO_CUADRAN,
        DEUDAS_QUE_NO_CUADRAN,
        SUSCRIPCIONES_QUE_NO_CUADRAN,
    ];
    for (que, consulta) in hallados.iter_mut().zip(consultas) {
        let filas = sqlx::query(consulta).fetch_all(&mut base).await?;
        *que = filas.iter().map(|fila| fila.get(0)).collect();
    }
    hallados[2].extend(compras::descuadradas(&mut base).await?);
    base.close().await?;
    Ok(hallados)
}

/// La persona con que se mira una bodega donde ya nadie entra. Dura lo que se mira.
const QUIEN_MIRA: (&str, &str) = ("999999999", "solo para mirar");

/// Abre una sesión del dueño de esa bodega para preguntarle a las rutas. Si nadie entra con ella, porque se
/// liberó su número (spec 021), le pone un dueño mientras tanto: sus datos siguen, y tienen que cuadrar.
async fn entrar_a_mirar(
    base: &mut PgConnection,
    bodega: &str,
    token: &str,
) -> Result<(), sqlx::Error> {
    let (celular, pin) = QUIEN_MIRA;
    let abrir = format!(
        "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
         SELECT bodega_id, id, gen_random_uuid(), sha256('{token}')
           FROM usuarios WHERE bodega_id = '{bodega}' AND rol = 'dueno' AND activo LIMIT 1"
    );
    let poner = format!(
        "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
         VALUES ('{bodega}', '{celular}', 'dueno', '{pin}')"
    );
    for orden in [&abrir, &poner, &abrir] {
        let hecho = sqlx::raw_sql(AssertSqlSafe(orden.clone()))
            .execute(&mut *base)
            .await?;
        if orden == &abrir && hecho.rows_affected() == 1 {
            break;
        }
    }
    Ok(())
}

/// Borra la sesión de [`entrar_a_mirar`], y a la persona si la puso.
async fn salir_de_mirar(base: &mut PgConnection, token: &str) -> Result<(), sqlx::Error> {
    let (celular, pin) = QUIEN_MIRA;
    let cerrar = format!(
        "DELETE FROM sesiones WHERE huella = sha256('{token}');
         DELETE FROM usuarios WHERE celular = '{celular}' AND pin_hash = '{pin}'"
    );
    sqlx::raw_sql(AssertSqlSafe(cerrar))
        .execute(&mut *base)
        .await?;
    Ok(())
}

/// Los días cuya suma por la ruta no es la que sale de las tablas (spec 009, «Siempre cuadra»), en
/// cada bodega donde se anuló algo. Mira hasta 31 días por bodega, primero los que tienen anuladas.
/// Entra con una sesión propia, que borra al salir.
async fn dias_distintos(conexion: &PgConnectOptions) -> Result<Vec<String>, sqlx::Error> {
    const TOKEN: &str = "5a1d05";
    let mut base = conexion.connect().await?;
    let bodegas = "SELECT DISTINCT bodega_id::text FROM anulaciones ORDER BY 1";
    let bodegas = sqlx::query(bodegas).fetch_all(&mut base).await?;
    let mut distintos = Vec::new();
    for bodega in bodegas {
        let bodega: String = bodega.get(0);
        let token = format!("{TOKEN:0>64}");
        entrar_a_mirar(&mut base, &bodega, &token).await?;
        let dias = format!(
            "SELECT v.dia::text, count(*) FILTER (WHERE a.en IS NULL),
                    coalesce(sum(v.total) FILTER (WHERE a.en IS NULL), 0)::bigint,
                    count(a.en), coalesce(sum(v.total) FILTER (WHERE a.en IS NOT NULL), 0)::bigint
               FROM ventas v
               LEFT JOIN anulaciones a ON a.bodega_id = v.bodega_id AND a.venta_id = v.id
              WHERE v.bodega_id = '{bodega}'
              GROUP BY v.dia ORDER BY count(a.en) = 0, v.dia DESC LIMIT 31"
        );
        let dias = sqlx::query(AssertSqlSafe(dias))
            .fetch_all(&mut base)
            .await?;
        let app = Prueba::servidor_de(conexion, ajustes(CLAVE));
        for dia in dias {
            let cual: String = dia.get(0);
            let [ventas, vendido, anuladas, anulado] = [1, 2, 3, 4].map(|n| dia.get::<i64, _>(n));
            let tablas = json!({
                "ventas": ventas, "vendido": vendido, "anuladas": anuladas, "anulado": anulado,
            });
            let respuesta = ventas_del_dia(&app, &token, &format!("dia={cual}")).await;
            let ruta: Value = serde_json::from_str(&respuesta.texto).unwrap_or_default();
            if ruta["suma"] != tablas {
                let dice = &respuesta.texto[..respuesta.texto.len().min(300)];
                distintos.push(format!("el {cual} suma {tablas} y la ruta dice {dice}"));
            }
        }
        salir_de_mirar(&mut base, &token).await?;
    }
    base.close().await?;
    Ok(distintos)
}

/// Las cuentas que, sumadas como las responde la ruta, no dan la `deuda` que responde (spec 011,
/// «Siempre cuadra»), o que no traen cada fiado y cada pago una vez. Mira hasta 31 clientes de los que
/// tienen algo más que fiados, primero los que tienen algo anulado o redondeado. Entra con una sesión
/// propia, que borra al salir.
async fn cuentas_distintas(conexion: &PgConnectOptions) -> Result<Vec<String>, sqlx::Error> {
    const TOKEN: &str = "5a1d06";
    let mut base = conexion.connect().await?;
    let clientes = "SELECT bodega_id::text, cliente_id::text,
                           count(*) FILTER (WHERE tipo IN ('fiado', 'pago'))
                      FROM movimientos_cuenta GROUP BY bodega_id, cliente_id
                    HAVING count(*) FILTER (WHERE tipo <> 'fiado') > 0
                     ORDER BY count(*) FILTER (WHERE tipo IN ('anulacion', 'redondeo')) = 0, 1, 2
                     LIMIT 31";
    let clientes = sqlx::query(clientes).fetch_all(&mut base).await?;
    let mut distintas = Vec::new();
    for (n, fila) in (0..).zip(clientes) {
        let (bodega, cliente): (String, String) = (fila.get(0), fila.get(1));
        let en_el_libro: i64 = fila.get(2);
        let token = format!("{TOKEN}{n:058x}");
        entrar_a_mirar(&mut base, &bodega, &token).await?;
        let app = Prueba::servidor_de(conexion, ajustes(CLAVE));
        let (mut vistos, mut despues_de) = (Vec::new(), String::new());
        let dice = loop {
            let ruta = format!("/v1/clientes/{cliente}/cuenta{despues_de}");
            let respuesta = pedir(&app, "GET", &ruta, Some(&token), None).await;
            let pagina: Value = serde_json::from_str(&respuesta.texto).unwrap_or_default();
            let Some(movimientos) = pagina["movimientos"].as_array() else {
                break format!("contesta {}", respuesta.estado);
            };
            vistos.extend(movimientos.iter().cloned());
            if pagina["hay_mas"] != true || movimientos.is_empty() {
                let suma = suma_de_la_cuenta(&vistos);
                let ids: BTreeSet<String> = vistos.iter().map(|m| m["id"].to_string()).collect();
                let veces = [vistos.len(), ids.len()].map(|van| i64::try_from(van).unwrap());
                if pagina["cliente"]["deuda"] == suma && veces == [en_el_libro; 2] {
                    break String::new();
                }
                break format!(
                    "suma {suma} en {} filas y debe {}, con {en_el_libro} en el libro",
                    vistos.len(),
                    pagina["cliente"]["deuda"]
                );
            }
            let ultimo = movimientos[movimientos.len() - 1]["id"].as_str().unwrap();
            despues_de = format!("?despues_de={ultimo}");
        };
        if !dice.is_empty() {
            let cual = &cliente[cliente.len() - 2..];
            distintas.push(format!("cliente {cual}: su cuenta {dice}"));
        }
        salir_de_mirar(&mut base, &token).await?;
    }
    base.close().await?;
    Ok(distintas)
}

// --- El resumen (spec 015) ---

pub async fn ver_resumen(app: &Router, token: &str) -> Respuesta {
    pedir(app, "GET", "/v1/resumen", Some(token), None).await
}

pub async fn ver_resumen_dueno(app: &Router, token: &str) -> Respuesta {
    pedir(app, "GET", "/v1/dueno/resumen", Some(token), None).await
}

/// Lo de un día, medio y día en que se anuló, sumando venta por venta.
struct Ventas {
    dia: String,
    medio: String,
    anulada: Option<String>,
    cuantas: i64,
    total: i64,
    /// Líneas con costo, y su importe menos su costo.
    con_costo: i64,
    margen: i64,
    /// El redondeo de las ventas que tienen alguna línea con costo.
    redondeo: i64,
    sin_costo: i64,
}

/// La segunda cuenta de «Siempre cuadra» (spec 015, `contrato/valores.md`): lo que las tablas dicen de
/// esa bodega en los periodos que terminan en `hoy`, con la forma de [`contratos::Resumen`] y, aparte,
/// las tres ganancias, con lo gastado (spec 016). No copia la consulta del servidor: suma cada venta con
/// sus líneas, cada pago y cada gasto sin quitar, y reparte en Rust.
pub async fn segunda_cuenta(
    base: &mut PgConnection,
    bodega: &str,
    hoy: &str,
) -> Result<(Value, Value), sqlx::Error> {
    let consulta = format!(
        "SELECT ARRAY(SELECT (date '{hoy}' - n)::text FROM generate_series(6, 0, -1) n),
                date_trunc('month', date '{hoy}')::date::text"
    );
    let fila = sqlx::query(AssertSqlSafe(consulta))
        .fetch_one(&mut *base)
        .await?;
    let (semana, mes): (Vec<String>, String) = (fila.get(0), fila.get(1));
    let consulta = format!(
        "WITH cada AS (
             SELECT v.dia::text AS dia, v.medio, v.total, v.redondeo,
                    (SELECT (a.en AT TIME ZONE 'America/Lima')::date::text FROM anulaciones a
                      WHERE a.bodega_id = v.bodega_id AND a.venta_id = v.id) AS anulada,
                    l.con_costo, l.margen, l.sin_costo
               FROM ventas v
              CROSS JOIN LATERAL (
                    SELECT count(costo) AS con_costo,
                           coalesce(sum(importe - costo), 0) AS margen,
                           coalesce(sum(importe) FILTER (WHERE costo IS NULL), 0) AS sin_costo
                      FROM venta_lineas
                     WHERE bodega_id = v.bodega_id AND venta_id = v.id) l
              WHERE v.bodega_id = '{bodega}'
         )
         SELECT dia, medio, anulada, count(*), sum(total)::bigint, sum(con_costo)::bigint,
                sum(margen)::bigint,
                coalesce(sum(redondeo) FILTER (WHERE con_costo > 0), 0)::bigint,
                sum(sin_costo)::bigint
           FROM cada GROUP BY dia, medio, anulada"
    );
    let ventas: Vec<Ventas> = sqlx::query(AssertSqlSafe(consulta))
        .fetch_all(&mut *base)
        .await?
        .iter()
        .map(|f| Ventas {
            dia: f.get(0),
            medio: f.get(1),
            anulada: f.get(2),
            cuantas: f.get(3),
            total: f.get(4),
            con_costo: f.get(5),
            margen: f.get(6),
            redondeo: f.get(7),
            sin_costo: f.get(8),
        })
        .collect();
    // Por día y producto: `(día, id, nombre de ahora, unidades, gramos, importe)`.
    let consulta = format!(
        "SELECT v.dia::text, p.id::text, p.nombre,
                coalesce(sum(l.cantidad) FILTER (WHERE l.modo = 'unidad'), 0)::bigint,
                coalesce(sum(l.cantidad) FILTER (WHERE l.modo IN ('peso', 'monto')), 0)::bigint,
                sum(l.importe)::bigint
           FROM ventas v
           JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
           JOIN productos p ON p.bodega_id = l.bodega_id AND p.id = l.producto_id
          WHERE v.bodega_id = '{bodega}'
            AND NOT EXISTS (SELECT FROM anulaciones a
                             WHERE a.bodega_id = v.bodega_id AND a.venta_id = v.id)
          GROUP BY v.dia, p.id, p.nombre"
    );
    let productos: Vec<(String, String, String, i64, i64, i64)> =
        sqlx::query(AssertSqlSafe(consulta))
            .fetch_all(&mut *base)
            .await?
            .iter()
            .map(|f| (f.get(0), f.get(1), f.get(2), f.get(3), f.get(4), f.get(5)))
            .collect();
    // Los pagos y los redondeos que valen, fila por fila: `(día, tipo, medio, céntimos)`.
    let consulta = format!(
        "SELECT (m.hora AT TIME ZONE 'America/Lima')::date::text, m.tipo, m.medio, -m.cambio
           FROM movimientos_cuenta m
          WHERE m.bodega_id = '{bodega}' AND m.tipo IN ('pago', 'redondeo')
            AND NOT EXISTS (SELECT FROM movimientos_cuenta a
                             WHERE a.bodega_id = m.bodega_id AND a.anula = m.id)"
    );
    let cuenta: Vec<(String, String, Option<String>, i64)> = sqlx::query(AssertSqlSafe(consulta))
        .fetch_all(&mut *base)
        .await?
        .iter()
        .map(|f| (f.get(0), f.get(1), f.get(2), f.get(3)))
        .collect();
    // Los gastos sin quitar, fila por fila: `(día, céntimos)`.
    let consulta = format!(
        "SELECT fecha::text, monto FROM gastos
          WHERE bodega_id = '{bodega}' AND quitado_en IS NULL"
    );
    let gastos: Vec<(String, i64)> = sqlx::query(AssertSqlSafe(consulta))
        .fetch_all(&mut *base)
        .await?
        .iter()
        .map(|f| (f.get(0), f.get(1)))
        .collect();

    let periodo = |desde: &str| {
        let dentro = |dia: &str| dia >= desde && dia <= hoy;
        let [mut cuantas, mut vendido, mut fiado, mut efectivo] = [0; 4];
        let [mut de_pagos, mut devuelto, mut con_costo] = [0; 3];
        let [mut ganancia, mut sin_costo] = [0; 2];
        for v in &ventas {
            match &v.anulada {
                Some(anulada) => {
                    if v.medio == "efectivo" && v.dia.as_str() < desde && dentro(anulada) {
                        devuelto += v.total;
                    }
                }
                None if dentro(&v.dia) => {
                    cuantas += v.cuantas;
                    vendido += v.total;
                    fiado += if v.medio == "fiado" { v.total } else { 0 };
                    efectivo += if v.medio == "efectivo" { v.total } else { 0 };
                    con_costo += v.con_costo;
                    ganancia += v.margen - v.redondeo;
                    sin_costo += v.sin_costo;
                }
                None => {}
            }
        }
        for (dia, tipo, medio, monto) in &cuenta {
            if !dentro(dia) {
                continue;
            }
            if tipo == "redondeo" {
                ganancia -= monto;
            } else if medio.as_deref() == Some("efectivo") {
                de_pagos += monto;
                efectivo += monto;
            }
        }
        let mut suman: Vec<(&str, &str, i64, i64, i64)> = Vec::new();
        for (dia, id, nombre, unidades, gramos, importe) in &productos {
            if !dentro(dia) {
                continue;
            }
            match suman.iter_mut().find(|p| p.0 == id) {
                Some(p) => {
                    p.2 += unidades;
                    p.3 += gramos;
                    p.4 += importe;
                }
                None => suman.push((id, nombre, *unidades, *gramos, *importe)),
            }
        }
        // De más soles a menos; empatados, por nombre y luego por `id`, en el orden de bytes.
        suman.sort_by(|a, b| b.4.cmp(&a.4).then(a.1.cmp(b.1)).then(a.0.cmp(b.0)));
        let mas_vendidos: Vec<Value> = suman
            .iter()
            .take(3)
            .map(|(id, nombre, unidades, gramos, importe)| {
                json!({
                    "producto_id": id, "nombre": nombre, "unidades": unidades, "gramos": gramos,
                    "importe": importe,
                })
            })
            .collect();
        let se_sabe = cuantas == 0 || con_costo > 0;
        let gastado: i64 = gastos
            .iter()
            .filter(|(dia, _)| dentro(dia))
            .map(|(_, monto)| monto)
            .sum();
        (
            json!({
                "desde": desde, "ventas": cuantas, "vendido": vendido, "fiado": fiado,
                "efectivo": efectivo, "de_pagos": de_pagos, "devuelto": devuelto,
                "mas_vendidos": mas_vendidos,
            }),
            json!({
                "ganancia": se_sabe.then_some(ganancia), "sin_costo": sin_costo, "gastos": gastado,
            }),
        )
    };
    let dias: Vec<Value> = semana
        .iter()
        .map(|dia| {
            let vendido: i64 = ventas
                .iter()
                .filter(|v| v.anulada.is_none() && &v.dia == dia)
                .map(|v| v.total)
                .sum();
            json!({ "dia": dia, "vendido": vendido })
        })
        .collect();
    let (de_hoy, gano_hoy) = periodo(hoy);
    let (de_7_dias, gano_7) = periodo(&semana[0]);
    let (del_mes, gano_mes) = periodo(&mes);
    Ok((
        json!({
            "hoy": hoy, "de_hoy": de_hoy, "de_7_dias": de_7_dias, "del_mes": del_mes, "dias": dias,
        }),
        json!({ "de_hoy": gano_hoy, "de_7_dias": gano_7, "del_mes": gano_mes }),
    ))
}

/// En qué no coincide lo que respondió la ruta del dueño con la segunda cuenta de esa bodega, cifra por
/// cifra. Vacío: cuadra.
pub async fn resumen_descuadrado(
    base: &mut PgConnection,
    bodega: &str,
    dicho: &Value,
) -> Result<Vec<String>, sqlx::Error> {
    let Some(hoy) = dicho["resumen"]["hoy"].as_str() else {
        return Ok(vec![format!("no es un resumen: {dicho}")]);
    };
    let (resumen, ganancias) = segunda_cuenta(base, bodega, hoy).await?;
    let mut distintos = Vec::new();
    let mut comparar = |que: &str, ruta: &Value, tablas: &Value| {
        if ruta != tablas {
            distintos.push(format!("{que}: la ruta dice {ruta} y las tablas {tablas}"));
        }
    };
    for periodo in ["de_hoy", "de_7_dias", "del_mes"] {
        for campo in [
            "desde",
            "ventas",
            "vendido",
            "fiado",
            "efectivo",
            "de_pagos",
            "devuelto",
            "mas_vendidos",
        ] {
            let que = format!("{periodo}.{campo}");
            comparar(
                &que,
                &dicho["resumen"][periodo][campo],
                &resumen[periodo][campo],
            );
        }
        comparar(
            &format!("ganancia {periodo}"),
            &dicho[periodo],
            &ganancias[periodo],
        );
    }
    comparar("dias", &dicho["resumen"]["dias"], &resumen["dias"]);
    let dias = dicho["resumen"]["dias"].as_array();
    let suma: i64 = dias
        .into_iter()
        .flatten()
        .filter_map(|dia| dia["vendido"].as_i64())
        .sum();
    comparar(
        "lo que suman los días",
        &json!(suma),
        &dicho["resumen"]["de_7_dias"]["vendido"],
    );
    Ok(distintos)
}

/// Los resúmenes que no cuadran (spec 015, «Siempre cuadra»), en cada bodega con ventas, pagos o
/// gastos: las dos rutas, contra [`segunda_cuenta`], contra `GET /v1/ventas` y contra
/// `GET /v1/dueno/gastos`. Entra con una sesión propia, que borra al salir.
async fn resumenes_distintos(conexion: &PgConnectOptions) -> Result<Vec<String>, sqlx::Error> {
    const TOKEN: &str = "5a1d07";
    let mut base = conexion.connect().await?;
    let bodegas = "SELECT bodega_id::text FROM ventas
                   UNION SELECT bodega_id::text FROM movimientos_cuenta
                   UNION SELECT bodega_id::text FROM gastos ORDER BY 1 LIMIT 12";
    let bodegas = sqlx::query(bodegas).fetch_all(&mut base).await?;
    let mut distintos = Vec::new();
    for (n, fila) in (0..).zip(bodegas) {
        let bodega: String = fila.get(0);
        let token = format!("{TOKEN}{n:058x}");
        entrar_a_mirar(&mut base, &bodega, &token).await?;
        let app = Prueba::servidor_de(conexion, ajustes(CLAVE));
        let del_dueno = ver_resumen_dueno(&app, &token).await;
        let de_todos = ver_resumen(&app, &token).await;
        let cual = &bodega[bodega.len() - 2..];
        if (del_dueno.estado, de_todos.estado) != (200, 200) {
            distintos.push(format!(
                "bodega {cual}: contestan {} y {}",
                del_dueno.estado, de_todos.estado
            ));
        } else {
            let dicho: Value = serde_json::from_str(&del_dueno.texto).unwrap_or_default();
            let todos: Value = serde_json::from_str(&de_todos.texto).unwrap_or_default();
            if todos != dicho["resumen"] {
                distintos.push(format!(
                    "bodega {cual}: las dos rutas dicen cosas distintas"
                ));
            }
            for que in resumen_descuadrado(&mut base, &bodega, &dicho).await? {
                distintos.push(format!("bodega {cual}: {que}"));
            }
            let lista = ventas_del_dia(&app, &token, "").await;
            let lista: Value = serde_json::from_str(&lista.texto).unwrap_or_default();
            let de_hoy = &todos["de_hoy"];
            if (&lista["suma"]["vendido"], &lista["suma"]["ventas"])
                != (&de_hoy["vendido"], &de_hoy["ventas"])
                || todos["dias"][6]["vendido"] != lista["suma"]["vendido"]
            {
                distintos.push(format!(
                    "bodega {cual}: hoy no es lo de GET /v1/ventas, {}",
                    lista["suma"]
                ));
            }
            // Y los gastos del mes son los que suma su lista (spec 016, «Siempre cuadra»).
            let gastos = pedir(&app, "GET", "/v1/dueno/gastos", Some(&token), None).await;
            let gastos: Value = serde_json::from_str(&gastos.texto).unwrap_or_default();
            if dicho["del_mes"]["gastos"] != gastos["suma"]["gastado"] {
                distintos.push(format!(
                    "bodega {cual}: el mes dice {} de gastos y GET /v1/dueno/gastos suma {}",
                    dicho["del_mes"]["gastos"], gastos["suma"]["gastado"]
                ));
            }
        }
        salir_de_mirar(&mut base, &token).await?;
    }
    base.close().await?;
    Ok(distintos)
}

/// Lo que da `consulta`, en otro hilo y con su propio reactor: `drop` no puede esperar a la base
/// dentro del de la prueba.
fn aparte<T: Send>(
    segundos: u64,
    consulta: impl Future<Output = Result<T, sqlx::Error>> + Send,
) -> T {
    let correr = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async { tokio::time::timeout(Duration::from_secs(segundos), consulta).await })
            .unwrap_or_else(|_| panic!("sin comprobar: la base no contestó en {segundos} segundos"))
            .unwrap_or_else(|error| panic!("sin comprobar: {error}"))
    };
    std::thread::scope(|hilos| hilos.spawn(correr).join()).unwrap_or_else(|fallo| {
        // Con su mensaje, para que se lea por qué no se pudo.
        std::panic::resume_unwind(fallo)
    })
}

/// Al terminar cada prueba se comprueban los saldos (spec 005, CA-14), las ventas (specs 006 y 008,
/// CA-9), las anulaciones (spec 009, CA-11), las deudas (specs 010, CA-11, y 011, CA-14) y las
/// suscripciones (spec 020, CA-12).
impl Drop for Prueba {
    fn drop(&mut self) {
        // La prueba ya falló: otro pánico taparía el motivo.
        if std::thread::panicking() {
            return;
        }
        let [stock, ventas, anulaciones, deudas, suscripciones] =
            aparte(5, descuadres(&self.conexion));
        let nada = Vec::<String>::new();
        assert_eq!(stock, nada, "el stock no cuadra con su libro");
        assert_eq!(ventas, nada, "las ventas no cuadran");
        assert_eq!(anulaciones, nada, "las anulaciones no cuadran");
        assert_eq!(deudas, nada, "las deudas no cuadran");
        assert_eq!(
            suscripciones, nada,
            "el plan de una bodega no es el de su libro"
        );
        let dias = aparte(20, dias_distintos(&self.conexion));
        assert_eq!(dias, nada, "lo vendido de un día no cuadra con la ruta");
        let cuentas = aparte(20, cuentas_distintas(&self.conexion));
        assert_eq!(cuentas, nada, "lo que responde una cuenta no suma su deuda");
        let resumenes = aparte(60, resumenes_distintos(&self.conexion));
        assert_eq!(resumenes, nada, "el resumen no cuadra");
    }
}

/// Lo que dice el fallo al soltar `prueba`, o `None` si no falla.
pub fn al_soltar(prueba: Prueba) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(|| drop(prueba))).err()?;
    Some(fallo.downcast_ref::<String>().unwrap().clone())
}

// --- Cruces ---

/// Una transacción ajena al servidor, para tomar candados.
pub async fn desde_fuera(prueba: &Prueba) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let fuera = PgPool::connect(&prueba.url("mb_migra")).await.unwrap();
    fuera.begin().await.unwrap()
}

/// Cuántos con ese rol esperan un candado que tiene la prueba, directamente o detrás de otro que lo espera. La prueba
/// entra como `mb_migra`, y mientras lo tiene no hace nada más. `mb_%`: con cualquier rol.
///
/// No basta con que esperen algo: la limpieza automática de PostgreSQL toma un momento una tabla entera al
/// achicarla, y quien va a escribir ahí se detiene mucho antes de llegar al candado.
pub async fn tras_un_candado(prueba: &Prueba, rol: &str) -> usize {
    let detenidos = format!(
        "WITH RECURSIVE fila (pid, espera) AS (
             SELECT pid, false FROM pg_stat_activity
              WHERE datname = current_database() AND usename = 'mb_migra'
                AND state = 'idle in transaction'
             UNION
             SELECT a.pid, true FROM fila f, pg_stat_activity a
              WHERE a.datname = current_database() AND a.wait_event_type = 'Lock'
                AND f.pid = ANY (pg_blocking_pids(a.pid)))
         SELECT count(DISTINCT pid)::text FROM fila JOIN pg_stat_activity a USING (pid)
          WHERE espera AND a.usename LIKE '{rol}'"
    );
    prueba.filas(&detenidos).await[0].parse().unwrap()
}

/// Espera a que `cuantos` pedidos de la tienda estén [`tras_un_candado`], o a que alguno termine. Da `true` en el
/// primer caso.
pub async fn detenidos<T>(prueba: &Prueba, cuantos: usize, pedidos: &[JoinHandle<T>]) -> bool {
    let inicio = Instant::now();
    // Menos que el plazo de la base: al soltar, los detenidos todavía esperan.
    while inicio.elapsed() < Duration::from_secs(2) {
        if tras_un_candado(prueba, "mb_tienda").await >= cuantos {
            return true;
        }
        if pedidos.iter().any(JoinHandle::is_finished) {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    false
}

/// Un `PUT` por mandar: token, ruta y cuerpo.
pub type Envio<'a> = (&'a str, String, Value);

/// Toma desde fuera el candado de todas las bodegas: quien escriba en una se detiene en él.
pub async fn con_candado(prueba: &Prueba) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut candado = desde_fuera(prueba).await;
    sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
        .execute(&mut *candado)
        .await
        .unwrap();
    candado
}

/// `app` y otros servidores iguales, que comparten la base. En uno solo, lo que escribe una bodega
/// hace fila antes de pedir una conexión y no se cruza en la base.
fn varios(prueba: &Prueba, app: &Router, cuantos: usize) -> Vec<Router> {
    let otros = (1..cuantos).map(|_| prueba.servidor(CLAVE));
    std::iter::once(app.clone()).chain(otros).collect()
}

/// Manda dos pedidos para que el primero entre primero: el segundo sale cuando el otro ya está
/// detenido en el candado de la bodega. Con más de dos, PostgreSQL no asegura el orden del resto.
pub async fn poner_en_orden(
    prueba: &Prueba,
    app: &Router,
    envios: [Envio<'_>; 2],
) -> Vec<Respuesta> {
    let candado = con_candado(prueba).await;
    let mut juntos = Vec::new();
    let mut cruzados = true;
    let servidores = varios(prueba, app, 2);
    for ((token, ruta, cuerpo), app) in envios.into_iter().zip(servidores) {
        let token = token.to_owned();
        juntos.push(tokio::spawn(async move {
            poner(&app, &token, &ruta, cuerpo).await
        }));
        cruzados = cruzados && detenidos(prueba, juntos.len(), &juntos).await;
    }
    candado.rollback().await.unwrap();
    let mut respuestas = Vec::new();
    for pedido in juntos {
        respuestas.push(pedido.await.unwrap());
    }
    assert!(cruzados, "los pedidos no llegaron a cruzarse");
    respuestas
}

/// La misma venta u otras, todas a la vez y repartidas entre `servidores`, que comparten la base y
/// no la fila de cada bodega. Asegura el cruce: suelta el candado cuando la primera de cada
/// servidor ya está detenida en él y las demás tuvieron tiempo de hacer fila detrás.
pub async fn vender_a_la_vez(
    prueba: &Prueba,
    servidores: &[Router],
    ventas: Vec<(&str, u32, Value)>,
) -> Vec<Respuesta> {
    let candado = con_candado(prueba).await;
    let juntas: Vec<_> = ventas
        .into_iter()
        .zip(servidores.iter().cycle())
        .map(|((token, v, cuerpo), app)| {
            let (app, token) = (app.clone(), token.to_owned());
            tokio::spawn(async move { vender(&app, &token, v, cuerpo).await })
        })
        .collect();
    let mut cruzadas = detenidos(prueba, servidores.len(), &juntas).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    cruzadas = cruzadas && !juntas.iter().any(JoinHandle::is_finished);
    candado.rollback().await.unwrap();
    let mut respuestas = Vec::new();
    for venta in juntas {
        respuestas.push(venta.await.unwrap());
    }
    assert!(cruzadas, "las ventas no llegaron a cruzarse");
    respuestas
}

/// Manda todos a la vez, repartidos entre varios servidores, y asegura el cruce: toma desde fuera
/// el candado de la bodega y solo lo suelta cuando ya hay uno de cada servidor detenido en él.
pub async fn poner_a_la_vez(
    prueba: &Prueba,
    app: &Router,
    envios: Vec<Envio<'_>>,
) -> Vec<Respuesta> {
    let candado = con_candado(prueba).await;
    let servidores = varios(prueba, app, envios.len().min(4));
    let juntos: Vec<_> = envios
        .into_iter()
        .zip(servidores.iter().cycle())
        .map(|((token, ruta, cuerpo), app)| {
            let (app, token) = (app.clone(), token.to_owned());
            tokio::spawn(async move { poner(&app, &token, &ruta, cuerpo).await })
        })
        .collect();
    let cruzados = detenidos(prueba, servidores.len(), &juntos).await;
    candado.rollback().await.unwrap();
    let mut respuestas = Vec::new();
    for pedido in juntos {
        respuestas.push(pedido.await.unwrap());
    }
    assert!(cruzados, "los pedidos no llegaron a cruzarse");
    respuestas
}

/// Los estados, de menor a mayor.
pub fn estados(respuestas: &[Respuesta]) -> Vec<u16> {
    let mut estados: Vec<u16> = respuestas.iter().map(|r| r.estado).collect();
    estados.sort_unstable();
    estados
}

// --- Celulares (spec 013) ---

pub const MINUTO: i64 = 60_000;
pub const DIA: i64 = 24 * 60 * MINUTO;

/// Por qué se cierra una sesión.
pub const CIERRES: [&str; 5] = [
    "salir",
    "otro_celular",
    "pin_cambiado",
    "cerrado_por_el_dueno",
    "retirado",
];

/// El `dispositivo` del celular `n`. El 1 es [`DISPOSITIVO`].
pub fn aparato(n: u32) -> String {
    format!("d1590517-0000-4000-8000-{n:012}")
}

/// El identificador de la sesión `n` de [`Prueba::abrir`].
pub fn sesion_id(n: u32) -> String {
    format!("5e510000-0000-4000-8000-{n:012}")
}

pub fn modelo(n: u32) -> String {
    format!("Samsung SM-A{n}")
}

/// Entra con [`PIN`] desde el celular `n`, con esos campos de más.
pub async fn entrar(app: &Router, celular: &str, n: u32, extra: Value) -> Respuesta {
    let mut cuerpo = con(ingreso(celular, PIN), "dispositivo", aparato(n));
    for (campo, valor) in extra.as_object().unwrap() {
        cuerpo[campo] = valor.clone();
    }
    pedir(app, "POST", "/v1/sesiones", None, Some(cuerpo)).await
}

pub async fn ver_celulares(app: &Router, token: &str) -> Respuesta {
    pedir(app, "GET", "/v1/dueno/celulares", Some(token), None).await
}

pub fn ruta_celular(id: &str) -> String {
    format!("/v1/dueno/celulares/{id}")
}

pub async fn cerrar_celular(app: &Router, token: &str, id: &str) -> Respuesta {
    pedir(app, "DELETE", &ruta_celular(id), Some(token), None).await
}

/// Comprueba que sea el 409 de ingresar, con tres campos y ninguno más, y da los celulares.
#[track_caller]
pub fn tope(respuesta: &Respuesta) -> Value {
    let mut esperado: Value = serde_json::from_str(TOPE_DE_CELULARES.1).unwrap();
    let cuerpo = respuesta.json(409);
    esperado["celulares"] = cuerpo["celulares"].clone();
    assert_eq!(cuerpo, esperado);
    assert!(cuerpo["celulares"].is_array(), "{}", respuesta.texto);
    cuerpo["celulares"].clone()
}

/// Los `id` de una lista de celulares, en su orden.
pub fn cuales(celulares: &Value) -> Vec<String> {
    let celulares = celulares.as_array().unwrap().iter();
    celulares
        .map(|c| c["id"].as_str().unwrap().to_owned())
        .collect()
}

/// Una sesión por poner en la base. Las horas van en milisegundos desde 1970.
#[derive(Clone)]
pub struct Abierta<'a> {
    /// Da su identificador, [`sesion_id`], y su token, que es `n` en hexadecimal.
    pub n: u32,
    pub celular: &'a str,
    pub aparato: u32,
    pub modelo: Option<String>,
    pub entro: i64,
    pub usado: i64,
}

impl Abierta<'_> {
    /// Como la dice la lista, si es la única de su celular y es del dueño.
    pub fn en_lista(&self, este: bool) -> Value {
        json!({
            "id": sesion_id(self.n), "modelo": self.modelo, "entro": self.entro,
            "usado": self.usado, "este": este, "persona": null,
        })
    }
}

/// La sesión del dueño en el celular `n`, que entró hace `n` días y se usó hace `n` minutos.
pub fn la_del_dueno(n: u32, ahora: i64) -> Abierta<'static> {
    Abierta {
        n,
        celular: CELULAR,
        aparato: n,
        modelo: Some(modelo(n)),
        entro: ahora - i64::from(n) * DIA,
        usado: ahora - i64::from(n) * MINUTO,
    }
}

/// Una bodega con su dueño y `cuantos` celulares abiertos: los de [`la_del_dueno`], que en la lista
/// van por número. Da el servidor, sus tokens y la hora de la que parten.
pub async fn con_abiertos(prueba: &Prueba, cuantos: u32) -> (Router, Vec<String>, i64) {
    prueba.cuenta(BODEGA, CELULAR).await;
    let ahora = reloj();
    let mut tokens = Vec::new();
    for n in 1..=cuantos {
        tokens.push(prueba.abrir(&la_del_dueno(n, ahora)).await);
    }
    (prueba.servidor(CLAVE), tokens, ahora)
}

/// Un pedido por mandar: método, ruta, token y cuerpo.
pub type Mandado = (&'static str, String, Option<String>, Option<Value>);

/// Manda todos a la vez, repartidos entre `servidores`, que comparten la base. Toma antes el candado
/// de la bodega y lo suelta cuando `cuantos` esperan en la base, o al segundo: dice si se cruzaron.
pub async fn cruzar(
    prueba: &Prueba,
    fuera: &PgPool,
    servidores: &[Router],
    mandados: Vec<Mandado>,
    cuantos: usize,
) -> (Vec<Respuesta>, bool) {
    let mut candado = fuera.begin().await.unwrap();
    sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let juntos: Vec<_> = mandados
        .into_iter()
        .zip(servidores.iter().cycle())
        .map(|((metodo, ruta, token, cuerpo), app)| {
            let app = app.clone();
            tokio::spawn(async move { pedir(&app, metodo, &ruta, token.as_deref(), cuerpo).await })
        })
        .collect();
    let cruzados = esperan(prueba, "mb_%", cuantos, &juntos).await;
    candado.rollback().await.unwrap();
    let mut respuestas = Vec::new();
    for pedido in juntos {
        respuestas.push(pedido.await.unwrap());
    }
    (respuestas, cruzados)
}

/// Si en un segundo llega a haber `cuantos` pedidos de ese rol [`tras_un_candado`], sin que antes terminen todos.
pub async fn esperan<T>(
    prueba: &Prueba,
    rol: &str,
    cuantos: usize,
    pedidos: &[JoinHandle<T>],
) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(1) {
        if tras_un_candado(prueba, rol).await >= cuantos {
            return true;
        }
        if pedidos.iter().all(JoinHandle::is_finished) {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(3)).await;
    }
    false
}

/// Pasa bytes entre el servidor y PostgreSQL hasta que se le pide congelarse.
pub fn paso_congelable(destino: u16) -> (u16, Arc<AtomicBool>) {
    let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let puerto = escucha.local_addr().unwrap().port();
    let congelado = Arc::new(AtomicBool::new(false));
    let estado = Arc::clone(&congelado);
    std::thread::spawn(move || {
        for entrada in escucha.incoming() {
            let entrada = entrada.unwrap();
            let salida = TcpStream::connect((Ipv4Addr::LOCALHOST, destino)).unwrap();
            for (mut de, mut a) in [
                (entrada.try_clone().unwrap(), salida.try_clone().unwrap()),
                (salida, entrada),
            ] {
                let estado = Arc::clone(&estado);
                std::thread::spawn(move || {
                    let mut trozo = [0; 8192];
                    while let Ok(n @ 1..) = de.read(&mut trozo) {
                        while estado.load(Ordering::SeqCst) {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        if a.write_all(&trozo[..n]).is_err() {
                            break;
                        }
                    }
                });
            }
        }
    });
    (puerto, congelado)
}

// --- El contrato ---

const METODOS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

/// `(método, ruta, operación)` de todo el contrato.
pub fn operaciones(openapi: &Value) -> Vec<(String, String, &Value)> {
    let mut lista = Vec::new();
    for (ruta, metodos) in openapi["paths"].as_object().unwrap() {
        for (metodo, operacion) in metodos.as_object().unwrap() {
            if METODOS.contains(&metodo.as_str()) {
                lista.push((metodo.to_uppercase(), ruta.clone(), operacion));
            }
        }
    }
    lista
}

/// `cliente/openapi.json`, después de comprobar que sea el del servidor.
pub fn contrato() -> Value {
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../cliente/openapi.json");
    let texto = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("{ruta}: {e}"));
    let contrato: Value = serde_json::from_str(&texto).unwrap();
    // Un archivo atrasado escondería las rutas nuevas del servidor.
    let del_servidor: Value = serde_json::from_str(&servidor::openapi().unwrap()).unwrap();
    assert_eq!(
        contrato["paths"], del_servidor["paths"],
        "cliente/openapi.json está atrasado: corre infra/ci/generados.sh"
    );
    contrato
}

/// Un valor que cumple el esquema, solo con lo obligatorio. Todo identificador es `id`.
pub fn ejemplo(openapi: &Value, esquema: &Value, id: &str) -> Value {
    if let Some(referencia) = esquema["$ref"].as_str() {
        let destino = openapi.pointer(referencia.trim_start_matches('#')).unwrap();
        return ejemplo(openapi, destino, id);
    }
    for variantes in ["oneOf", "anyOf", "allOf"] {
        if let Some(primera) = esquema[variantes].get(0) {
            return ejemplo(openapi, primera, id);
        }
    }
    if esquema["format"] == "uuid" {
        return json!(id);
    }
    if !esquema["example"].is_null() {
        return esquema["example"].clone();
    }
    if let Some(primero) = esquema["enum"].get(0) {
        return primero.clone();
    }
    match esquema["type"].as_str() {
        Some("object") => esquema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|campo| {
                let campo = campo.as_str().unwrap().to_owned();
                let valor = ejemplo(openapi, &esquema["properties"][&campo], id);
                (campo, valor)
            })
            .collect::<serde_json::Map<_, _>>()
            .into(),
        Some("array") => json!([ejemplo(openapi, &esquema["items"], id)]),
        Some("boolean") => json!(true),
        Some("integer") => json!(1),
        _ => json!("inventado"),
    }
}

/// Las rutas que solo usa el dueño.
pub const DEL_DUENO: &str = "/v1/dueno/";

/// Si un campo, un tipo o un parámetro se llama como algo que solo sabe el dueño.
pub fn es_de_costos(nombre: &str) -> bool {
    let nombre = nombre.to_lowercase();
    [
        "costo",
        "pagado",
        "proveedor",
        "ganancia",
        "gasto",
        "gastad",
    ]
    .iter()
    .any(|palabra| nombre.contains(palabra))
}

// --- El programa ---

/// El programa `servidor` corriendo aparte. Al soltarlo se detiene.
pub struct Programa {
    hijo: Child,
    pub puerto: u16,
    registro: PathBuf,
}

impl Drop for Programa {
    fn drop(&mut self) {
        // Si ya terminó solo, no hay nada que detener.
        let _ = self.hijo.kill();
        let _ = self.hijo.wait();
    }
}

impl Programa {
    /// `nombre` distingue los archivos de cada prueba. Las fotos van en una carpeta suya, vacía, salvo
    /// que `extra` diga otra.
    pub fn arrancar(nombre: &str, tienda: &str, plataforma: &str, extra: &[(&str, &str)]) -> Self {
        let fotos = archivo(&format!("{nombre}-fotos"));
        // Lo que dejó la corrida anterior, si la hubo.
        let _ = std::fs::remove_dir_all(&fotos);
        std::fs::create_dir_all(&fotos).unwrap();
        let con_fotos = [&[("FOTOS_CARPETA", fotos.to_str().unwrap())], extra].concat();
        Self::arrancar_sin_fotos(nombre, tienda, plataforma, &con_fotos)
    }

    /// Como [`Programa::arrancar`], sin `FOTOS_CARPETA`.
    pub fn arrancar_sin_fotos(
        nombre: &str,
        tienda: &str,
        plataforma: &str,
        extra: &[(&str, &str)],
    ) -> Self {
        let puerto = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let registro = archivo(&format!("{nombre}.log"));
        let salida = std::fs::File::create(&registro).unwrap();
        let mut orden = Command::new(env!("CARGO_BIN_EXE_servidor"));
        orden
            .env_remove("CLAVE_PIN_ARCHIVO")
            .env_remove("DATOS_DE_EJEMPLO")
            .env_remove("PROXY_DE_CONFIANZA")
            .env_remove("FOTOS_CARPETA")
            .env_remove("CONTACTO_WHATSAPP")
            .env("PUERTO", puerto.to_string())
            .env("DATABASE_URL_TIENDA", tienda)
            .env("DATABASE_URL_PLATAFORMA", plataforma)
            .envs(extra.iter().copied())
            .stdout(salida.try_clone().unwrap())
            .stderr(salida);
        Self {
            hijo: orden.spawn().unwrap(),
            puerto,
            registro,
        }
    }

    /// Todo lo que el programa escribió hasta ahora.
    pub fn registro(&self) -> String {
        std::fs::read_to_string(&self.registro).unwrap()
    }

    /// Su número de proceso.
    pub fn proceso(&self) -> u32 {
        self.hijo.id()
    }

    /// Espera a que atienda pedidos.
    pub fn esperar_que_escuche(&mut self) {
        let inicio = Instant::now();
        while TcpStream::connect((Ipv4Addr::LOCALHOST, self.puerto)).is_err() {
            let termino = self.hijo.try_wait().unwrap();
            assert!(termino.is_none(), "terminó solo: {}", self.registro());
            assert!(inicio.elapsed() < Duration::from_secs(20), "no arrancó");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Espera a que termine solo; `None` si sigue vivo tras 10 segundos.
    pub fn esperar_que_termine(&mut self) -> Option<ExitStatus> {
        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_secs(10) {
            if let Some(estado) = self.hijo.try_wait().unwrap() {
                return Some(estado);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }

    pub fn pedir(
        &self,
        metodo: &str,
        ruta: &str,
        token: Option<&str>,
        cuerpo: Option<Value>,
    ) -> Respuesta {
        self.pedir_con(metodo, ruta, token, "", cuerpo)
    }

    /// Como [`Programa::pedir`], con líneas de cabecera de más, cada una con su `\r\n`.
    pub fn pedir_con(
        &self,
        metodo: &str,
        ruta: &str,
        token: Option<&str>,
        cabeceras: &str,
        cuerpo: Option<Value>,
    ) -> Respuesta {
        let cuerpo = cuerpo.map(|json| json.to_string()).unwrap_or_default();
        let sesion = token
            .map(|token| format!("Authorization: Bearer {token}\r\n"))
            .unwrap_or_default();
        let pedido = format!(
            "{metodo} {ruta} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n{sesion}{cabeceras}\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{cuerpo}",
            cuerpo.len()
        );
        let mut conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, self.puerto)).unwrap();
        conexion
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        conexion.write_all(pedido.as_bytes()).unwrap();
        let mut respuesta = String::new();
        conexion.read_to_string(&mut respuesta).unwrap();
        assert!(
            !respuesta.is_empty(),
            "el servidor cortó la conexión: {}",
            self.registro()
        );
        let (cabeza, texto) = respuesta.split_once("\r\n\r\n").unwrap();
        Respuesta {
            estado: cabeza.split(' ').nth(1).unwrap().parse().unwrap(),
            texto: texto.to_owned(),
        }
    }
}

pub fn archivo(nombre: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(nombre)
}

/// Escribe un archivo con la clave de los PIN y da su ruta.
pub fn archivo_de_clave(nombre: &str, clave: &str) -> String {
    let ruta = archivo(nombre);
    std::fs::write(&ruta, clave).unwrap();
    ruta.to_str().unwrap().to_owned()
}

/// Turno para las pruebas que miden tiempos o llenan los procesadores: corren de una en una,
/// también con nextest, que usa un proceso por prueba. Se suelta al terminar.
#[must_use]
pub fn sin_vecinos() -> File {
    let turno = File::create(archivo("sin-vecinos.lock")).unwrap();
    turno.lock().unwrap();
    turno
}

pub fn mediana(mut tiempos: Vec<Duration>) -> Duration {
    tiempos.sort();
    let mitad = tiempos.len() / 2;
    (tiempos[(tiempos.len() - 1) / 2] + tiempos[mitad]) / 2
}
