//! Montaje de las pruebas del servidor: base, pedidos, conexiones fingidas y errores esperados.
// Cada archivo de pruebas usa solo una parte.
#![allow(dead_code)]

use std::fs::File;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use axum::{Extension, Router};
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use servidor::{Ajustes, Extremo};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Row};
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
    let texto = String::from_utf8(cuerpo.to_vec()).unwrap();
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

/// La lista de una bodega sin productos.
pub const SIN_PRODUCTOS: (u16, &str) = (200, r#"{"productos":[],"hay_mas":false}"#);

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
        let grupo = |rol, maximo| {
            PgPoolOptions::new()
                .max_connections(maximo)
                .connect_lazy_with(self.conexion.clone().username(rol))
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

    /// Una sesión abierta de esa cuenta. Da su token, que es `n` en hexadecimal.
    pub async fn sesion(&self, celular: &str, dispositivo: &str, n: u32) -> String {
        let token = format!("{n:064x}");
        self.sql(&format!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             SELECT bodega_id, id, '{dispositivo}', sha256('{token}')
               FROM usuarios WHERE celular = '{celular}' AND activo"
        ))
        .await;
        token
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

    /// Deja todos los topes en cero.
    pub async fn olvidar_intentos(&self) {
        self.sql("DELETE FROM intentos_ingreso").await;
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
        self.sql(&format!(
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
    /// `nombre` distingue los archivos de cada prueba.
    pub fn arrancar(nombre: &str, tienda: &str, plataforma: &str, extra: &[(&str, &str)]) -> Self {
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
