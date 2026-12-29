//! Escenarios de la spec 010: cada uno junta varios criterios, como en una semana real de fiados.
//!
//! De `comun/` solo usa `Prueba`, que al terminar comprueba que el stock y las ventas cuadran. Todos
//! los datos son inventados y los montos esperados salen de un script aparte o de una cuenta a
//! mano. Los días son de 2024, que es bisiesto: no dependen de cuándo se corre.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use comun::Prueba;
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use servidor::Ajustes;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Row};
use tokio::task::JoinSet;
use tower::ServiceExt;

const MIA: &str = "0b0dea10-0000-4000-8000-000000000a1a";
const VECINA: &str = "0b0dea10-0000-4000-8000-000000000b2b";

/// Lo que nunca puede salir fuera de `/v1/dueno/`, ni en un error.
const DE_COSTOS: [&str; 4] = ["costo", "pagado", "proveedor", "ganancia"];
/// Lo que tampoco dicen las ventas, los clientes ni su cuenta: quién, desde dónde y lo que solo mira
/// el dueño.
const SOLO_DEL_DUENO: [&str; 8] = [
    "usuario",
    "vendedor",
    "dueno",
    "dispositivo",
    "marca",
    "declarado",
    "catalogo",
    "motivo",
];

// Las 00:00 en Lima de cada día, en milisegundos desde 1970.
const FEB_28: i64 = 1_709_096_400_000;
const FEB_29: i64 = 1_709_182_800_000;
const MAR_1: i64 = 1_709_269_200_000;
const DIC_31: i64 = 1_735_621_200_000;
const TRES_DIAS: i64 = 3 * 24 * 3_600_000;

type Fallo = (u16, &'static str, &'static str);
const PEDIDO_INVALIDO: Fallo = (
    400,
    "pedido_invalido",
    "La app envió algo que el servidor no entiende. Actualiza la app.",
);
const SOLO_DUENO: Fallo = (403, "solo_dueno", "Eso solo lo puede ver el dueño.");
const PRODUCTO_NO_EXISTE: Fallo = (
    404,
    "producto_no_existe",
    "Ese producto ya no está en tu bodega.",
);
const CLIENTE_NO_EXISTE: Fallo = (
    404,
    "cliente_no_existe",
    "Ese cliente no está en tu bodega.",
);
const VENTA_NO_EXISTE: Fallo = (404, "venta_no_existe", "Esa venta no está en tus cuentas.");
const VENTA_YA_GUARDADA: Fallo = (
    409,
    "venta_ya_guardada",
    "Esta venta ya se había guardado con otros datos. Vale la primera.",
);
const NOMBRE_INVALIDO: Fallo = (
    422,
    "nombre_de_cliente_invalido",
    "Escribe el nombre del cliente con letras o números, 40 como máximo.",
);
const CELULAR_INVALIDO: Fallo = (
    422,
    "celular_invalido",
    "Escribe un celular de 9 números que empiece en 9.",
);
/// Estos dos 409 llevan además al cliente como está ahora.
const YA_GUARDADO: (&str, &str) = (
    "cliente_ya_guardado",
    "Este cliente ya se había guardado con otros datos. Quedaron los primeros.",
);
const CAMBIADO: (&str, &str) = (
    "cliente_cambiado",
    "Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.",
);

// --- Montaje ---

/// Una bodega con sus sesiones. El dueño entra desde dos celulares.
#[derive(Clone)]
struct Tienda {
    app: Router,
    admin: PgPool,
    bodega: &'static str,
    dueno: String,
    dueno_en_otro: String,
    vendedor: String,
}

struct Respuesta {
    estado: u16,
    cuerpo: Value,
}

impl Respuesta {
    #[track_caller]
    fn es(self, estado: u16) -> Value {
        assert_eq!(self.estado, estado, "{}", self.cuerpo);
        self.cuerpo
    }

    /// Un error entero. `que` dice en qué caso.
    #[track_caller]
    fn falla(self, (estado, codigo, mensaje): Fallo, que: &str) {
        let error = json!({ "codigo": codigo, "mensaje": mensaje });
        assert_eq!((self.estado, self.cuerpo), (estado, error), "{que}");
    }

    /// Un 409 con el cliente como está ahora.
    #[track_caller]
    fn choca(self, (codigo, mensaje): (&str, &str), cliente: &Value) {
        let error = json!({ "codigo": codigo, "mensaje": mensaje, "cliente": cliente });
        assert_eq!((self.estado, self.cuerpo), (409, error));
    }
}

/// Un identificador de los que crea el celular. Los productos, los clientes y las ventas pueden
/// tener el mismo: son de tablas distintas.
fn id(n: u32) -> String {
    format!("a0a0a010-0000-4000-8000-{n:012}")
}

/// La hora de Lima de ese día.
fn a_las(dia: i64, horas: i64, minutos: i64) -> i64 {
    dia + (horas * 60 + minutos) * 60_000
}

/// Milisegundos desde 1970.
fn ahora() -> i64 {
    let desde = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(desde.as_millis()).unwrap()
}

fn con(mut cuerpo: Value, campo: &str, valor: impl Into<Value>) -> Value {
    cuerpo[campo] = valor.into();
    cuerpo
}

fn datos(nombre: &str, forma: &str, precio: i64) -> Value {
    json!({ "nombre": nombre, "se_vende_por": forma, "precio": precio })
}

fn unidad(n: u32, cantidad: i64, precio: i64) -> Value {
    json!({ "modo": "unidad", "producto_id": id(n), "cantidad": cantidad, "precio": precio })
}

fn peso(n: u32, gramos: i64, precio: i64) -> Value {
    json!({ "modo": "peso", "producto_id": id(n), "gramos": gramos, "precio": precio })
}

fn monto(n: u32, monto: i64, precio: i64) -> Value {
    json!({ "modo": "monto", "producto_id": id(n), "monto": monto, "precio": precio })
}

fn otro(monto: i64) -> Value {
    json!({ "modo": "otro", "monto": monto })
}

fn fiado(cliente: u32) -> Value {
    json!({ "medio": "fiado", "cliente_id": id(cliente) })
}

fn yape() -> Value {
    json!({ "medio": "yape_plin" })
}

/// Una venta que el celular tenía por enviar: su número y lo que viaja.
#[derive(Clone)]
struct Boleta {
    n: u32,
    cuerpo: Value,
}

/// De un celular con la hora bien. `total` es el que declara.
fn boleta(n: u32, hora: i64, lineas: &[Value], pago: Value, total: i64) -> Boleta {
    let cuerpo = json!({
        "lineas": lineas, "pago": pago, "total": total, "hora": hora, "reloj": ahora(),
    });
    Boleta { n, cuerpo }
}

impl Boleta {
    fn con(&self, campo: &str, valor: impl Into<Value>) -> Self {
        Self {
            n: self.n,
            cuerpo: con(self.cuerpo.clone(), campo, valor),
        }
    }
}

/// Lo que se espera de un cliente, sin su versión.
struct Debe<'a> {
    nombre: &'a str,
    celular: Option<&'a str>,
    deuda: i64,
    ultima_vez: Option<i64>,
    edicion: i64,
}

#[track_caller]
fn quedo(cliente: &Value, n: u32, debe: &Debe<'_>) {
    let version = cliente["version"].as_i64().unwrap();
    assert!(version >= 1, "{cliente}");
    assert_eq!(
        cliente,
        &json!({
            "id": id(n), "nombre": debe.nombre, "celular": debe.celular, "deuda": debe.deuda,
            "ultima_vez": debe.ultima_vez, "version": version, "edicion": debe.edicion,
        })
    );
}

async fn sql(admin: &PgPool, orden: String) {
    sqlx::raw_sql(AssertSqlSafe(orden))
        .execute(admin)
        .await
        .unwrap();
}

/// La primera columna de cada fila, que debe ser texto.
async fn filas(admin: &PgPool, consulta: String) -> Vec<String> {
    let filas = sqlx::query(AssertSqlSafe(consulta))
        .fetch_all(admin)
        .await
        .unwrap();
    filas.iter().map(|fila| fila.get(0)).collect()
}

/// Un servidor. Dos con la misma base son dos procesos: no comparten la fila de cada bodega.
fn servidor(conexion: &PgConnectOptions) -> Router {
    let grupo = |rol: &str, maximo| {
        PgPoolOptions::new()
            .max_connections(maximo)
            .connect_lazy_with(conexion.clone().username(rol))
    };
    let base = Base::desde_grupos(grupo("mb_tienda", 6), grupo("mb_plataforma", 2));
    let ajustes = Ajustes {
        clave_pin: SecretString::from("clave-inventada-para-los-escenarios"),
        proxy: None,
        nombres: None,
        archivos: comun::fotos::Disco::nuevo(),
        contacto: None,
    };
    servidor::rutas(base, ajustes).unwrap()
}

/// El servidor y una conexión que lo ve todo.
fn mundo(conexion: &PgConnectOptions) -> (Router, PgPool) {
    let admin = PgPoolOptions::new()
        .max_connections(3)
        .connect_lazy_with(conexion.clone());
    (servidor(conexion), admin)
}

/// `n` distingue los celulares y las sesiones de cada bodega. Existe desde el 1 de febrero de 2024.
async fn tienda((app, admin): &(Router, PgPool), bodega: &'static str, n: u32) -> Tienda {
    let token = |k: u32| format!("{:064x}", n * 10 + k);
    let mut orden = format!(
        "INSERT INTO bodegas (id, nombre, creada_en)
                 VALUES ('{bodega}', 'Inventada', '2024-02-01T12:00:00-05');"
    );
    for (rol, k) in [("dueno", 1), ("vendedor", 2)] {
        orden += &format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
                  VALUES ('{bodega}', '9006610{n}{k}', '{rol}', 'inventado');"
        );
    }
    for (rol, k) in [("dueno", 1), ("vendedor", 2), ("dueno", 3)] {
        orden += &format!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en)
             SELECT u.bodega_id, u.id, 'd15{n}0a10-0000-4000-8000-00000000000{k}', sha256('{}'),
                    b.creada_en
               FROM usuarios u JOIN bodegas b ON b.id = u.bodega_id
              WHERE b.id = '{bodega}' AND u.rol = '{rol}';",
            token(k)
        );
    }
    sql(admin, orden).await;
    Tienda {
        app: app.clone(),
        admin: admin.clone(),
        bodega,
        dueno: token(1),
        vendedor: token(2),
        dueno_en_otro: token(3),
    }
}

impl Tienda {
    async fn pedir(&self, token: &str, metodo: &str, ruta: &str, cuerpo: Value) -> Respuesta {
        let pedido = Request::builder()
            .method(metodo)
            .uri(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(cuerpo.to_string()))
            .unwrap();
        let respuesta = self.app.clone().oneshot(pedido).await.unwrap();
        let estado = respuesta.status().as_u16();
        let bytes = to_bytes(respuesta.into_body(), 4 * 1024 * 1024)
            .await
            .unwrap();
        let cuerpo: Value = serde_json::from_slice(&bytes).unwrap();
        let texto = cuerpo.to_string();
        if !ruta.starts_with("/v1/dueno/") {
            for palabra in DE_COSTOS {
                assert!(!texto.contains(palabra), "{metodo} {ruta}: {texto}");
            }
        }
        if ruta.starts_with("/v1/ventas") || ruta.starts_with("/v1/clientes") {
            for palabra in SOLO_DEL_DUENO {
                assert!(!texto.contains(palabra), "{metodo} {ruta}: {texto}");
            }
        }
        Respuesta { estado, cuerpo }
    }

    async fn trae(&self, ruta: &str) -> Respuesta {
        self.pedir(&self.vendedor, "GET", ruta, json!({})).await
    }

    /// El dueño crea un producto con lo que hay y, si se sabe, lo que cuesta.
    async fn crea(&self, n: u32, nuevo: Value, stock: Option<i64>, costo: Option<i64>) {
        let datos = stock.map_or(nuevo.clone(), |stock| con(nuevo, "stock", stock));
        let cuerpo = costo.map_or(
            json!({ "datos": datos }),
            |costo| json!({ "datos": datos, "costo": costo }),
        );
        let ruta = format!("/v1/dueno/productos/{}", id(n));
        let r = self.pedir(&self.dueno, "PUT", &ruta, cuerpo).await;
        r.es(201);
    }

    /// El stock de cada producto, por su número.
    async fn hay(&self, espera: &[(u32, i64)]) {
        let catalogo = self.trae("/v1/productos").await.es(200);
        let stock: BTreeMap<String, i64> = catalogo["productos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                let id = p["id"].as_str().unwrap().to_owned();
                (id, p["stock"].as_i64().unwrap())
            })
            .collect();
        let espera = espera.iter().map(|&(n, stock)| (id(n), stock)).collect();
        assert_eq!(stock, espera);
    }

    async fn agrega(&self, token: &str, n: u32, cuerpo: Value) -> Respuesta {
        let ruta = format!("/v1/clientes/{}", id(n));
        self.pedir(token, "PUT", &ruta, cuerpo).await
    }

    async fn corrige(&self, token: &str, n: u32, cuerpo: Value) -> Respuesta {
        let ruta = format!("/v1/dueno/clientes/{}", id(n));
        self.pedir(token, "PUT", &ruta, cuerpo).await
    }

    async fn envia(&self, token: &str, venta: &Boleta) -> Respuesta {
        let ruta = format!("/v1/ventas/{}", id(venta.n));
        // Cada intento lleva lo que marca el reloj en ese momento.
        let adelanto = venta.cuerpo["reloj"].as_i64().unwrap() - ahora();
        let adelanto = if adelanto > 60_000 { TRES_DIAS } else { 0 };
        let cuerpo = con(venta.cuerpo.clone(), "reloj", ahora() + adelanto);
        self.pedir(token, "PUT", &ruta, cuerpo).await
    }

    /// Un fiado que entra o que ya estaba: el total que vale y cómo quedó el cliente.
    async fn fia(
        &self,
        token: &str,
        venta: &Boleta,
        (estado, total): (u16, i64),
        (n, debe): (u32, &Debe<'_>),
    ) {
        let r = self.envia(token, venta).await.es(estado);
        assert_eq!(
            (&r["id"], &r["total"]),
            (&json!(id(venta.n)), &json!(total))
        );
        quedo(&r["cliente"], n, debe);
        assert_eq!(r.as_object().unwrap().len(), 4, "{r}");
    }

    async fn pide_anular(&self, token: &str, n: u32) -> Respuesta {
        let ruta = format!("/v1/ventas/{}/anulacion", id(n));
        self.pedir(token, "PUT", &ruta, json!({ "hora": ahora() }))
            .await
    }

    async fn ver(&self, n: u32) -> Value {
        let ruta = format!("/v1/ventas/{}", id(n));
        self.trae(&ruta).await.es(200)
    }

    /// Lo que suma un día y sus ventas: `(número, medio, total, anulada)`, de la más nueva a la más
    /// antigua.
    async fn dia(&self, dia: &str) -> ([i64; 4], Vec<(String, String, i64, bool)>) {
        let hay = self.trae(&format!("/v1/ventas?dia={dia}")).await.es(200);
        let suma = ["ventas", "vendido", "anuladas", "anulado"]
            .map(|campo| hay["suma"][campo].as_i64().unwrap());
        let ventas = hay["ventas"].as_array().unwrap().iter().map(|v| {
            let texto = |campo: &str| v[campo].as_str().unwrap().to_owned();
            let total = v["total"].as_i64().unwrap();
            (texto("id"), texto("medio"), total, v["anulada"] == true)
        });
        (suma, ventas.collect())
    }

    /// Una página de la cuenta, que va del movimiento más nuevo al más antiguo y dice de cada uno
    /// ocho cosas y nada más. Da el cliente, sus movimientos `(venta, hora, cambio)`, el `id` del
    /// último y si falta más.
    async fn cuenta(&self, n: u32, despues_de: Option<&str>) -> Pagina {
        let mut ruta = format!("/v1/clientes/{}/cuenta", id(n));
        if let Some(ultimo) = despues_de {
            ruta += &format!("?despues_de={ultimo}");
        }
        let hay = self.trae(&ruta).await.es(200);
        assert_eq!(hay.as_object().unwrap().len(), 3, "{ruta}");
        let lista = hay["movimientos"].as_array().unwrap();
        let mut orden = Vec::new();
        let mut movimientos = Vec::new();
        for m in lista {
            let texto = |campo: &str| m[campo].as_str().unwrap().to_owned();
            let (hora, cambio) = (m["hora"].as_i64().unwrap(), m["cambio"].as_i64().unwrap());
            assert_eq!(m["tipo"], "fiado");
            assert_eq!(m.as_object().unwrap().len(), 8, "{m}");
            orden.push((hora, texto("id")));
            movimientos.push((texto("venta_id"), hora, cambio));
        }
        assert!(orden.windows(2).all(|par| par[0] > par[1]), "{orden:?}");
        Pagina {
            cliente: hay["cliente"].clone(),
            movimientos,
            ultimo: orden.pop().map(|(_, id)| id),
            hay_mas: hay["hay_mas"].as_bool().unwrap(),
        }
    }

    /// Una bajada de clientes desde esa versión: los que cambiaron, en orden, y si falta más.
    async fn bajada(&self, desde: i64) -> (Vec<Value>, bool) {
        let ruta = format!("/v1/clientes?desde={desde}");
        let hay = self.trae(&ruta).await.es(200);
        let clientes = hay["clientes"].as_array().unwrap().clone();
        let mut anterior = desde;
        for cliente in &clientes {
            let version = cliente["version"].as_i64().unwrap();
            assert!(version > anterior, "{version} después de {anterior}");
            anterior = version;
        }
        (clientes, hay["hay_mas"].as_bool().unwrap())
    }

    /// Todo lo guardado de esta bodega, sin las sesiones.
    async fn foto(&self) -> Vec<String> {
        let tablas = "SELECT table_name::text FROM information_schema.columns
                       WHERE table_schema = 'public' AND column_name = 'bodega_id'
                         AND table_name <> 'sesiones'";
        let mut consulta = format!(
            "SELECT 'bodegas ' || to_jsonb(t)::text FROM bodegas t WHERE id = '{}'",
            self.bodega
        );
        for tabla in filas(&self.admin, tablas.to_owned()).await {
            consulta += &format!(
                " UNION ALL SELECT '{tabla} ' || to_jsonb(t)::text FROM {tabla} t
                   WHERE bodega_id = '{}'",
                self.bodega
            );
        }
        filas(&self.admin, consulta + " ORDER BY 1").await
    }

    /// Lo anotado de clientes, en orden: `acción número quién`. Ni antes ni después dicen nada.
    async fn anotado(&self) -> Vec<String> {
        let consulta = format!(
            "SELECT concat_ws(' ', b.accion, right(b.objeto::text, 4)::int, u.rol,
                              b.antes, b.despues)
               FROM bitacora b
               JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
              WHERE b.bodega_id = '{}' AND b.accion LIKE 'cliente%' ORDER BY b.en",
            self.bodega
        );
        filas(&self.admin, consulta).await
    }

    /// Las marcas de una venta: solo están en la base, porque son para el dueño.
    async fn marcas(&self, n: u32) -> String {
        let consulta = format!(
            "SELECT array_to_string(ARRAY(SELECT unnest(marcas) ORDER BY 1), ' ') FROM ventas
              WHERE bodega_id = '{}' AND id = '{}'",
            self.bodega,
            id(n)
        );
        filas(&self.admin, consulta).await.concat()
    }

    /// «Siempre cuadra» de la 010: la deuda es la suma del libro y `ultima_vez` su hora más alta;
    /// cada fiado tiene una fila igual a él, y ninguna otra venta la tiene.
    async fn cuadra(&self) {
        let bodega = self.bodega;
        let consulta = format!(
            "SELECT 'el cliente ' || right(c.id::text, 4) || ' debe ' || c.deuda
                    || ' y su libro dice ' || l.suma
               FROM clientes c, LATERAL (
                    SELECT coalesce(sum(cambio), 0) AS suma, max(hora) AS ultima
                      FROM movimientos_cuenta m
                     WHERE m.bodega_id = c.bodega_id AND m.cliente_id = c.id) l
              WHERE c.bodega_id = '{bodega}'
                AND (c.deuda <> l.suma OR c.ultima_vez IS DISTINCT FROM l.ultima)
             UNION ALL
             SELECT 'la venta ' || right(coalesce(v.id, m.venta_id)::text, 4) || ' y su fila'
               FROM (SELECT * FROM ventas WHERE bodega_id = '{bodega}' AND medio = 'fiado') v
               FULL JOIN (SELECT * FROM movimientos_cuenta
                           WHERE bodega_id = '{bodega}' AND tipo = 'fiado') m
                      ON m.venta_id = v.id
              WHERE (v.cliente_id, v.total, v.hora, v.version, v.usuario_id)
                    IS DISTINCT FROM (m.cliente_id, m.cambio, m.hora, m.version, m.usuario_id)"
        );
        assert_eq!(filas(&self.admin, consulta).await, [""; 0], "no cuadra");
    }
}

struct Pagina {
    cliente: Value,
    movimientos: Vec<(String, i64, i64)>,
    ultimo: Option<String>,
    hay_mas: bool,
}

// --- Escenarios ---

/// CO-06 sin su pago, con otros montos: dos fiados que se llevan al mostrador y tres que llegan
/// atrasados, de un total mal redondeado, de un precio viejo y de un celular con la fecha
/// adelantada, mientras el dueño corrige al cliente (CA-2, CA-3, CA-5, CA-6, CA-12 y CA-14).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_libreta_de_la_semana(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    t.crea(
        1,
        datos("Leche inventada", "unidad", 470),
        Some(40),
        Some(395),
    )
    .await;
    t.crea(2, datos("Gaseosa inventada", "unidad", 320), Some(30), None)
        .await;
    t.crea(
        3,
        datos("Papa inventada", "kilo", 390),
        Some(8000),
        Some(260),
    )
    .await;
    t.crea(4, datos("Pan inventado", "unidad", 35), None, None)
        .await;
    let carmen = json!({ "nombre": "  Carmen \u{202e} Quispe ", "celular": "+51 912-000-417" });
    let r = t.agrega(&vendedor, 1, carmen).await.es(201);
    let mut debe = Debe {
        nombre: "Carmen Quispe",
        celular: Some("912000417"),
        deuda: 0,
        ultima_vez: None,
        edicion: 1,
    };
    quedo(&r, 1, &debe);
    let r = t
        .agrega(&dueno, 2, json!({ "nombre": "Lucía Ñahui" }))
        .await;
    let mut lucia = Debe {
        nombre: "Lucía Ñahui",
        celular: None,
        deuda: 0,
        ultima_vez: None,
        edicion: 1,
    };
    quedo(&r.es(201), 2, &lucia);

    // 4 leches y 463 g de papa: 18.80 + 1.81. En efectivo serían 20.60.
    let del_29 = a_las(FEB_29, 10, 20);
    let primera = boleta(
        101,
        del_29,
        &[unidad(1, 4, 470), peso(3, 463, 390)],
        fiado(1),
        2061,
    );
    debe.deuda = 2061;
    debe.ultima_vez = Some(del_29);
    t.fia(&vendedor, &primera, (201, 2061), (1, &debe)).await;

    // La corrigen, y el celular que no se enteró envía lo siguiente: trae el nombre de ahora. Es la
    // canasta de CO-01 con otros precios: 4.70 + 9.60 + 2.50 + 2.45.
    let nueva = json!({ "nombre": "Carmen del 305", "celular": null, "edicion": 1 });
    let r = t.corrige(&dueno, 1, nueva).await.es(200);
    debe.nombre = "Carmen del 305";
    debe.celular = None;
    debe.edicion = 2;
    quedo(&r, 1, &debe);
    let del_1 = a_las(MAR_1, 19, 45);
    let canasta = [
        unidad(1, 1, 470),
        unidad(2, 3, 320),
        monto(3, 250, 390),
        unidad(4, 7, 35),
    ];
    let segunda = boleta(102, del_1, &canasta, fiado(1), 1925);
    debe.deuda = 3986;
    debe.ultima_vez = Some(del_1);
    t.fia(&dueno, &segunda, (201, 1925), (1, &debe)).await;

    // Una atrasada, de antes de las dos, que el celular redondeó: vale 6.95 y no mueve la última vez.
    let atrasada = boleta(
        103,
        a_las(FEB_28, 18, 5),
        &[unidad(2, 2, 320), otro(55)],
        fiado(1),
        690,
    );
    debe.deuda = 4681;
    t.fia(&vendedor, &atrasada, (201, 695), (1, &debe)).await;
    assert_eq!(t.marcas(103).await, "total_distinto");

    // Con Yape: responde como antes, sin cliente. Se anula y no toca ninguna cuenta.
    let con_yape = boleta(104, del_29 + 60_000, &[unidad(1, 2, 470)], yape(), 940);
    let r = t.envia(&vendedor, &con_yape).await.es(201);
    assert_eq!(r.get("cliente"), None);
    assert_eq!(r.as_object().unwrap().len(), 3, "{r}");
    t.pide_anular(&dueno, 104).await.es(201);

    // Sube la leche, y llega una de antes con el precio viejo, del mismo instante que la primera.
    let ruta = format!("/v1/productos/{}", id(1));
    let mas_cara = con(datos("Leche inventada", "unidad", 490), "edicion", 1);
    t.pedir(&vendedor, "PUT", &ruta, mas_cara).await.es(200);
    let vieja = boleta(105, del_29, &[unidad(1, 1, 470)], fiado(1), 470);
    debe.deuda = 5151;
    t.fia(&vendedor, &vieja, (201, 470), (1, &debe)).await;
    assert_eq!(t.marcas(105).await, "precio_distinto");

    // El celular va tres días adelantado: la venta y su fila quedan en la hora de verdad.
    let de_lucia = a_las(MAR_1, 8, 0);
    let adelantada = boleta(
        106,
        de_lucia + TRES_DIAS,
        &[peso(3, 905, 390)],
        fiado(2),
        353,
    )
    .con("reloj", ahora() + TRES_DIAS);
    let r = t.envia(&vendedor, &adelantada).await.es(201);
    let hora = r["cliente"]["ultima_vez"].as_i64().unwrap();
    assert!((hora - de_lucia).abs() < 60_000, "{hora}");
    lucia.deuda = 353;
    lucia.ultima_vez = Some(hora);
    quedo(&r["cliente"], 2, &lucia);
    assert_eq!(t.ver(106).await["hora"], hora);
    assert_eq!(t.marcas(106).await, "hora_corregida");

    // Nadie se enteró de que todo entró: se repite entero, y no se mueve nada.
    let antes = t.foto().await;
    for (venta, total) in [
        (&atrasada, 695),
        (&segunda, 1925),
        (&vieja, 470),
        (&primera, 2061),
    ] {
        t.fia(&vendedor, venta, (200, total), (1, &debe)).await;
        t.fia(&dueno, venta, (200, total), (1, &debe)).await;
        for otro_pago in [fiado(2), yape(), json!({ "medio": "tarjeta" })] {
            t.envia(&vendedor, &venta.con("pago", otro_pago))
                .await
                .falla(VENTA_YA_GUARDADA, "la misma venta a nombre de otro");
        }
    }
    // Con el total que sí era ya es otra venta.
    t.envia(&vendedor, &atrasada.con("total", 695))
        .await
        .falla(VENTA_YA_GUARDADA, "otro total declarado");
    t.fia(&vendedor, &adelantada, (200, 353), (2, &lucia)).await;
    t.pide_anular(&vendedor, 999)
        .await
        .falla(VENTA_NO_EXISTE, "anular lo que no existe");
    assert_eq!(t.foto().await, antes, "repetir movió algo");

    // La cuenta va por hora, no por llegada. Las dos del mismo instante, en el orden de su `id`.
    let cuenta = t.cuenta(1, None).await;
    quedo(&cuenta.cliente, 1, &debe);
    assert!(!cuenta.hay_mas);
    let hay = cuenta.movimientos;
    assert_eq!(hay.len(), 4);
    assert_eq!(hay[0], (id(102), del_1, 1925));
    let juntas: BTreeSet<_> = hay[1..3].iter().cloned().collect();
    let espera = [(id(101), del_29, 2061), (id(105), del_29, 470)];
    assert_eq!(juntas, BTreeSet::from(espera));
    assert_eq!(hay[3], (id(103), a_las(FEB_28, 18, 5), 695));
    let cuenta = t.cuenta(2, None).await;
    quedo(&cuenta.cliente, 2, &lucia);
    assert_eq!(cuenta.movimientos, [(id(106), hora, 353)]);

    // Cada una en su día, y lo fiado cuenta como vendido. La venta dice a quién, sin su nombre.
    let f = |n, total| (id(n), "fiado".to_owned(), total, false);
    let espera = ([1, 695, 0, 0], vec![f(103, 695)]);
    assert_eq!(t.dia("2024-02-28").await, espera);
    let anulada = (id(104), "yape_plin".to_owned(), 940, true);
    let espera = ([2, 2531, 1, 940], vec![anulada, f(105, 470), f(101, 2061)]);
    assert_eq!(t.dia("2024-02-29").await, espera);
    let espera = ([2, 2278, 0, 0], vec![f(102, 1925), f(106, 353)]);
    assert_eq!(t.dia("2024-03-01").await, espera);
    let detalle = t.ver(103).await;
    let cobro = ["monto_exacto", "redondeo", "total", "pago", "anulada"].map(|c| &detalle[c]);
    let espera = [json!(695), json!(0), json!(695), fiado(1), Value::Null];
    assert_eq!(cobro, espera.each_ref());
    assert!(!detalle.to_string().contains("Carmen"), "{detalle}");

    // 40−4−1−1, 30−3−2, 8 000−463−641−905 y 0−7. Lo anulado volvió.
    t.hay(&[(1, 34), (2, 25), (3, 5991), (4, -7)]).await;

    // Se anula la canasta: vuelve todo lo suyo y se resta de lo que debe. Su última vez no baja.
    debe.deuda = 3226;
    for estado in [201, 200] {
        let r = t.pide_anular(&dueno, 102).await.es(estado);
        quedo(&r["cliente"], 1, &debe);
    }
    t.hay(&[(1, 35), (2, 28), (3, 6632), (4, 0)]).await;
    let (suma, _) = t.dia("2024-03-01").await;
    assert_eq!(suma, [1, 353, 1, 1925]);
    assert_eq!(
        t.anotado().await,
        [
            "cliente_creado 1 vendedor",
            "cliente_creado 2 dueno",
            "cliente_corregido 1 dueno",
        ]
    );
    t.cuadra().await;
}

/// CO-09 con fiados: seis ventas que llegan varias veces a la vez por dos servidores, cada una a
/// nombre de dos personas y también como pagada. Vale una sola versión de cada una y nadie debe
/// de más (CA-3, CA-4 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_envio_doble_a_nombre_de_otro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let servidores = [
        t.clone(),
        Tienda {
            app: servidor(&conexion),
            ..t.clone()
        },
    ];
    t.crea(
        1,
        datos("Arroz inventado", "unidad", 565),
        Some(31),
        Some(430),
    )
    .await;
    for (n, nombre) in [(1, "Doña Meche"), (2, "Don Toño")] {
        t.agrega(&t.vendedor, n, json!({ "nombre": nombre }))
            .await
            .es(201);
    }
    // Un arroz y un «Otro monto» distinto en cada venta: 5.65 + 0.11, 0.12…
    let total = |v: u32| 565 + 11 + i64::from(v);
    let pagos = [fiado(1), fiado(2), yape()];
    let mut todos: JoinSet<(u32, usize, u16)> = JoinSet::new();
    for v in 0..6 {
        for vez in 0..4 {
            for (p, pago) in pagos.iter().enumerate() {
                let hora = a_las(DIC_31, 9, i64::from(v));
                let lineas = [unidad(1, 1, 565), otro(11 + i64::from(v))];
                let venta = boleta(200 + v, hora, &lineas, pago.clone(), total(v));
                let t = servidores[(p + vez) % 2].clone();
                let token = [&t.vendedor, &t.dueno][vez % 2].clone();
                todos.spawn(async move { (v, p, t.envia(&token, &venta).await.estado) });
            }
        }
    }
    let mut estados: BTreeMap<(u32, usize), Vec<u16>> = BTreeMap::new();
    while let Some(listo) = todos.join_next().await {
        let (v, p, estado) = listo.unwrap();
        estados.entry((v, p)).or_default().push(estado);
    }
    let mut deudas = [0; 3];
    let mut suyas: [Vec<(String, i64, i64)>; 3] = Default::default();
    for v in (0..6).rev() {
        let mut ganaron = Vec::new();
        for p in 0..3 {
            let mut hay = estados.remove(&(v, p)).unwrap();
            hay.sort_unstable();
            if hay == [200, 200, 200, 201] {
                ganaron.push(p);
            } else {
                assert_eq!(hay, [409; 4], "la venta {v} con el pago {p}");
            }
        }
        assert_eq!(ganaron.len(), 1, "la venta {v}: {ganaron:?}");
        let p = ganaron[0];
        assert_eq!(t.ver(200 + v).await["pago"], pagos[p]);
        deudas[p] += total(v);
        suyas[p].push((id(200 + v), a_las(DIC_31, 9, i64::from(v)), total(v)));
    }
    for (n, p) in [(1, 0), (2, 1)] {
        let cuenta = t.cuenta(n, None).await;
        assert_eq!(cuenta.cliente["deuda"], deudas[p], "el cliente {n}");
        assert_eq!(cuenta.cliente["edicion"], 1);
        assert_eq!(cuenta.movimientos, suyas[p], "el cliente {n}");
    }

    // Una sola venta de cada una, valga quien valga: 6 × 5.76 + 0.15, y 31 − 6 arroces.
    let (suma, ventas) = t.dia("2024-12-31").await;
    assert_eq!((suma, ventas.len()), ([6, 3471, 0, 0], 6));
    t.hay(&[(1, 25)]).await;
    t.cuadra().await;
}

/// Dos celulares que pasaron el día sin internet envían su cola a la vez, cada venta dos veces, a
/// las mismas tres personas; el dueño corrige a una desde dos celulares, se crean ocho personas y
/// un cuarto celular va bajando la lista (CA-3 a CA-5, CA-7 y CA-8; CO-10 con fiados).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn vuelve_la_senal(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let otro_servidor = Tienda {
        app: servidor(&conexion),
        ..t.clone()
    };
    let servidores = [t.clone(), otro_servidor];
    t.crea(1, datos("Aceite inventado", "unidad", 565), Some(50), None)
        .await;
    for (n, nombre) in [(1, "Nélida"), (2, "Rufino"), (3, "Yéssica")] {
        t.agrega(&t.dueno, n, json!({ "nombre": nombre }))
            .await
            .es(201);
    }

    let mut todos: JoinSet<()> = JoinSet::new();
    for (p, t) in servidores.iter().cloned().enumerate() {
        todos.spawn(async move {
            let token = [&t.dueno, &t.vendedor][p].clone();
            for i in 0..15_u32 {
                let k = i64::from(i);
                // La cola del segundo es de antes y va de la más nueva a la más antigua.
                let hora = if p == 0 {
                    a_las(DIC_31, 10, k)
                } else {
                    a_las(DIC_31, 9, 59 - 2 * k)
                };
                let cliente = 1 + (i + u32::try_from(p).unwrap()) % 3;
                let total = (1 + k % 3) * 565 + 10 * k + 3;
                let lineas = [unidad(1, 1 + k % 3, 565), otro(10 * k + 3)];
                let n = 300 + 100 * u32::try_from(p).unwrap() + i;
                let venta = boleta(n, hora, &lineas, fiado(cliente), total);
                let r = t.envia(&token, &venta).await.es(201);
                let otra_vez = t.envia(&token, &venta).await.es(200);
                assert_eq!(
                    (&r["total"], &otra_vez["total"]),
                    (&json!(total), &json!(total))
                );
                for r in [&r, &otra_vez] {
                    assert_eq!(r["cliente"]["id"], id(cliente));
                }
                let deuda = |r: &Value| r["cliente"]["deuda"].as_i64().unwrap();
                assert!(deuda(&r) >= total && deuda(&otra_vez) >= deuda(&r));
            }
        });
    }
    // Cinco correcciones, cada una desde los dos celulares del dueño: gana una, y la otra se entera
    // de cómo quedó.
    let correcciones = servidores.clone();
    todos.spawn(async move {
        for edicion in 1..=5 {
            let celular = |quien: usize| format!("9310000{quien}{edicion}");
            let cuerpo = |quien| {
                json!({ "nombre": "Nélida", "celular": celular(quien), "edicion": edicion })
            };
            let [a, b] = &correcciones;
            let (uno, dos) = tokio::join!(
                a.corrige(&a.dueno, 1, cuerpo(1)),
                b.corrige(&b.dueno_en_otro, 1, cuerpo(2)),
            );
            let (gana, pierde, quien) = if uno.estado == 200 {
                (uno.es(200), dos, 1)
            } else {
                (dos.es(200), uno, 2)
            };
            assert_eq!(gana["celular"], celular(quien));
            assert_eq!(gana["edicion"], edicion + 1);
            let choque = pierde.es(409);
            assert_eq!(
                (&choque["codigo"], &choque["mensaje"]),
                (&json!(CAMBIADO.0), &json!(CAMBIADO.1))
            );
            assert_eq!(choque["cliente"]["celular"], celular(quien));
            assert_eq!(choque["cliente"]["edicion"], edicion + 1);
        }
    });
    for n in 11..19 {
        let [a, b] = servidores.clone();
        todos.spawn(async move {
            // El mismo pedido por los dos lados: uno la crea y el otro la encuentra.
            let nuevo = json!({ "nombre": format!("Persona {n}"), "celular": "940000011" });
            let (uno, dos) = tokio::join!(
                a.agrega(&a.vendedor, n, nuevo.clone()),
                b.agrega(&b.dueno, n, nuevo),
            );
            let mut estados = [uno.estado, dos.estado];
            estados.sort_unstable();
            assert_eq!(estados, [200, 201], "la persona {n}");
            assert_eq!(uno.cuerpo, dos.cuerpo);
        });
    }
    // El que solo mira: nunca ve bajar una deuda ni una edición.
    let mira = servidores[1].clone();
    let mut bajando = JoinSet::new();
    bajando.spawn(async move {
        let mut desde = 0;
        let mut copia: BTreeMap<String, Value> = BTreeMap::new();
        for _ in 0..40 {
            for cliente in mira.bajada(desde).await.0 {
                desde = cliente["version"].as_i64().unwrap();
                let id = cliente["id"].as_str().unwrap().to_owned();
                if let Some(antes) = copia.insert(id, cliente.clone()) {
                    for campo in ["deuda", "edicion", "version"] {
                        assert!(antes[campo].as_i64() <= cliente[campo].as_i64(), "{campo}");
                    }
                }
            }
        }
        (desde, copia)
    });
    while let Some(listo) = todos.join_next().await {
        listo.unwrap();
    }
    let (desde, mut copia) = bajando.join_next().await.unwrap().unwrap();

    // Con lo último que falte, lo que bajó de a pocos es lo mismo que la lista entera.
    for cliente in t.bajada(desde).await.0 {
        copia.insert(cliente["id"].as_str().unwrap().to_owned(), cliente);
    }
    let (entera, hay_mas) = t.bajada(0).await;
    assert!(!hay_mas);
    assert_eq!(entera.len(), 11);
    for cliente in &entera {
        assert_eq!(&copia[cliente["id"].as_str().unwrap()], cliente);
    }
    assert_eq!(copia.len(), 11);

    for (n, nombre, edicion, deuda, minuto) in ESPERADAS {
        let cuenta = t.cuenta(n, None).await;
        let cliente = &cuenta.cliente;
        assert_eq!(cliente["nombre"], nombre);
        assert_eq!(cliente["edicion"], edicion);
        assert_eq!(cliente["deuda"], deuda, "{nombre}");
        assert_eq!(cliente["ultima_vez"], a_las(DIC_31, 10, minuto), "{nombre}");
        assert_eq!((cuenta.movimientos.len(), cuenta.hay_mas), (10, false));
        let suma: i64 = cuenta.movimientos.iter().map(|(_, _, cambio)| cambio).sum();
        assert_eq!(suma, deuda);
    }
    let (suma, _) = t.dia("2024-12-31").await;
    assert_eq!(suma, [30, 36_090, 0, 0]);
    // Había 50 y se llevaron 60: ninguna venta se rechaza por eso.
    t.hay(&[(1, -10)]).await;
    let anotado = t.anotado().await;
    assert_eq!(anotado.len(), 11 + 5, "{anotado:?}");
    t.cuadra().await;
}

/// Lo que debe cada uno al final de `vuelve_la_senal`, de un script aparte: cliente, nombre,
/// edición, deuda y el minuto de las diez de su último fiado.
const ESPERADAS: [(u32, &str, i64, i64, i64); 3] = [
    (1, "Nélida", 6, 12_030, 12),
    (2, "Rufino", 1, 9155, 13),
    (3, "Yéssica", 1, 14_905, 14),
];

/// Una cuenta de 107 fiados con dos grupos del mismo instante justo en los bordes de página, a la
/// que le entran dos atrasados entre una página y otra; una de 50 justos; una deuda que no cabe en
/// 32 bits; y más de 200 personas que se bajan mientras le fían a una de la primera página (CA-5,
/// CA-8 y CA-9).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_cuenta_larga(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let vendedor = t.vendedor.clone();
    for (n, nombre) in [(1, "Pensión Inventada"), (2, "Obra"), (3, "Mayorista")] {
        t.agrega(&vendedor, n, json!({ "nombre": nombre }))
            .await
            .es(201);
    }
    // De la más nueva, la 0, a la más antigua. Del 47 al 53 y del 98 al 102, el mismo instante.
    let hora = |k: i64| {
        let k = match k {
            47..=53 => 47,
            98..=102 => 98,
            _ => k,
        };
        a_las(FEB_29, 23, 0) - k * 600_000
    };
    let fila = |k: u32| (id(1000 + k), hora(i64::from(k)), 101 + i64::from(k));
    // Llegan revueltas, como de varios celulares.
    for k in (0..107).map(|j| j * 40 % 107) {
        let (_, hora, total) = fila(k);
        let venta = boleta(1000 + k, hora, &[otro(total)], fiado(1), total);
        t.envia(&vendedor, &venta).await.es(201);
    }
    for k in 0..50 {
        let venta = boleta(2000 + k, MAR_1, &[otro(9)], fiado(2), 9);
        t.envia(&t.dueno, &venta).await.es(201);
    }

    let primera = t.cuenta(1, None).await;
    assert_eq!((primera.movimientos.len(), primera.hay_mas), (50, true));
    assert_eq!(primera.cliente["deuda"], 16_478);
    // Una por encima de lo ya visto y otra por debajo.
    let arriba = (id(3001), hora(20) - 300_000, 25);
    let abajo = (id(3002), hora(70) - 300_000, 26);
    for (n, (_, hora, total)) in [(3001, &arriba), (3002, &abajo)] {
        let venta = boleta(n, *hora, &[otro(*total)], fiado(1), *total);
        t.envia(&vendedor, &venta).await.es(201);
    }
    let segunda = t.cuenta(1, primera.ultimo.as_deref()).await;
    assert_eq!((segunda.movimientos.len(), segunda.hay_mas), (50, true));
    assert_eq!(segunda.cliente["deuda"], 16_529);
    let tercera = t.cuenta(1, segunda.ultimo.as_deref()).await;
    assert_eq!((tercera.movimientos.len(), tercera.hay_mas), (8, false));
    let nada = t.cuenta(1, tercera.ultimo.as_deref()).await;
    assert_eq!((nada.movimientos.len(), nada.hay_mas), (0, false));

    // Cada una, una sola vez; la de arriba no estorba a lo que falta.
    assert!(segunda.movimientos.contains(&abajo));
    let mut vistas = primera.movimientos.clone();
    vistas.extend(segunda.movimientos);
    vistas.extend(tercera.movimientos);
    assert_eq!(vistas.len(), 108);
    let mut espera: BTreeSet<_> = (0..107).map(fila).collect();
    espera.insert(abajo);
    assert_eq!(vistas.into_iter().collect::<BTreeSet<_>>(), espera);
    let de_nuevo = t.cuenta(1, None).await;
    assert_eq!(de_nuevo.movimientos[21], arriba);
    assert_eq!(de_nuevo.movimientos[..21], primera.movimientos[..21]);
    assert_eq!(de_nuevo.movimientos[22..], primera.movimientos[21..49]);

    // Con 50 justas no falta otra página, y el movimiento de otra persona no sirve para seguir.
    let obra = t.cuenta(2, None).await;
    assert_eq!((obra.movimientos.len(), obra.hay_mas), (50, false));
    assert_eq!(obra.cliente["deuda"], 450);
    let de_obra = obra.ultimo.unwrap();
    let ruta = format!("/v1/clientes/{}/cuenta", id(1));
    for (desde, fallo) in [
        (de_obra.as_str(), CLIENTE_NO_EXISTE),
        (&id(1000), CLIENTE_NO_EXISTE),
        (&id(1), CLIENTE_NO_EXISTE),
        ("", PEDIDO_INVALIDO),
        ("50", PEDIDO_INVALIDO),
    ] {
        t.trae(&format!("{ruta}?despues_de={desde}"))
            .await
            .falla(fallo, desde);
    }

    // 22 fiados del monto más alto que admite una venta. No hay tope de deuda.
    let mut lineas = vec![otro(9_999_999); 10];
    lineas.push(otro(9));
    for k in 0..22_u32 {
        let venta = boleta(
            4000 + k,
            FEB_28 + i64::from(k),
            &lineas,
            fiado(3),
            99_999_999,
        );
        t.envia(&vendedor, &venta).await.es(201);
    }
    assert_eq!(t.cuenta(3, None).await.cliente["deuda"], 2_199_999_978_i64);

    // 203 personas: mientras baja la primera página le fían a la primera que venía en ella.
    for n in 0..200 {
        let nuevo = json!({ "nombre": format!("Persona {n}") });
        t.agrega(&vendedor, 5000 + n, nuevo).await.es(201);
    }
    let (pagina, hay_mas) = t.bajada(0).await;
    assert_eq!((pagina.len(), hay_mas), (200, true));
    let ids = |clientes: &[Value]| -> Vec<String> {
        let ids = clientes
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_owned());
        ids.collect()
    };
    let mut espera = vec![id(2), id(1), id(3)];
    espera.extend((0..197).map(|n| id(5000 + n)));
    assert_eq!(ids(&pagina), espera);
    let venta = boleta(3003, MAR_1, &[otro(71)], fiado(1), 71);
    t.envia(&vendedor, &venta).await.es(201);
    let ultima = pagina[199]["version"].as_i64().unwrap();
    let (resto, hay_mas) = t.bajada(ultima).await;
    assert_eq!(ids(&resto), [id(5197), id(5198), id(5199), id(1)]);
    assert!(!hay_mas);
    assert_eq!(resto[3]["deuda"], 16_600);
    let (nada, hay_mas) = t.bajada(resto[3]["version"].as_i64().unwrap()).await;
    assert_eq!((nada.len(), hay_mas), (0, false));
    t.cuadra().await;
}

/// Dos bodegas con los mismos identificadores que solo se distinguen en que una sabe sus costos: el
/// mismo cliente se llama distinto en cada una, y nada de una llega a la otra (CA-6, CA-7 y CA-14).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn las_bodegas_gemelas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let mundo = mundo(&conexion);
    let mia = tienda(&mundo, MIA, 1).await;
    let vecina = tienda(&mundo, VECINA, 2).await;
    for (t, costo) in [(&mia, Some(480)), (&vecina, None)] {
        t.crea(1, datos("Yuca inventada", "kilo", 640), Some(9000), costo)
            .await;
    }
    mia.crea(2, datos("Solo en la mía", "unidad", 100), Some(5), None)
        .await;

    // El mismo identificador en las dos, y otro que solo está en la mía.
    let ana = json!({ "nombre": "Ana", "celular": "955000101" });
    let r = mia.agrega(&mia.vendedor, 1, ana.clone()).await.es(201);
    let r_vecina = vecina.agrega(&vecina.vendedor, 1, ana).await.es(201);
    assert_eq!((&r["nombre"], &r["deuda"]), (&json!("Ana"), &json!(0)));
    assert_eq!(r_vecina["nombre"], r["nombre"]);
    mia.agrega(&mia.dueno, 7, json!({ "nombre": "Ana" }))
        .await
        .es(201);
    let deja = json!({ "nombre": "Ana de la vecina", "celular": "955000101", "edicion": 1 });
    vecina.corrige(&vecina.dueno, 1, deja).await.es(200);

    // Desde la vecina, el que solo está en la mía es como uno que no existe.
    let yuca = [peso(1, 388, 640), peso(1, 1235, 640)];
    let hora = a_las(DIC_31, 23, 59);
    let antes = [mia.foto().await, vecina.foto().await];
    for ajeno in [7, 8] {
        let que = format!("el cliente {ajeno}");
        let venta = boleta(500, hora, &yuca, fiado(ajeno), 1038);
        vecina
            .envia(&vecina.vendedor, &venta)
            .await
            .falla(CLIENTE_NO_EXISTE, &que);
        let ruta = format!("/v1/clientes/{}/cuenta", id(ajeno));
        vecina.trae(&ruta).await.falla(CLIENTE_NO_EXISTE, &que);
        let cuerpo = json!({ "nombre": "Mía", "edicion": 1 });
        vecina
            .corrige(&vecina.dueno, ajeno, cuerpo.clone())
            .await
            .falla(CLIENTE_NO_EXISTE, &que);
        vecina
            .corrige(&vecina.vendedor, ajeno, cuerpo)
            .await
            .falla(SOLO_DUENO, &que);
        // Si tampoco está el producto, se dice primero el producto.
        let venta = boleta(500, hora, &[unidad(2, 1, 100)], fiado(ajeno), 100);
        vecina
            .envia(&vecina.vendedor, &venta)
            .await
            .falla(PRODUCTO_NO_EXISTE, &que);
    }
    let buena = boleta(500, hora, &yuca, fiado(1), 1038);
    for pago in [
        json!({ "medio": "fiado" }),
        json!({ "medio": "fiado", "cliente_id": null }),
        json!({ "medio": "fiado", "cliente_id": "Ana" }),
        json!({ "medio": "fiado", "cliente_id": id(1), "paga_con": 1038 }),
        json!({ "medio": "fiado", "cliente_id": id(1), "nombre": "Ana" }),
        json!({ "medio": "yape_plin", "cliente_id": id(1) }),
        json!({ "medio": "efectivo", "paga_con": 2000, "cliente_id": id(1) }),
    ] {
        let que = pago.to_string();
        mia.envia(&mia.vendedor, &buena.con("pago", pago))
            .await
            .falla(PEDIDO_INVALIDO, &que);
    }
    for (cuerpo, fallo) in [
        (json!({ "nombre": "", "celular": "123" }), NOMBRE_INVALIDO),
        (json!({ "nombre": "\u{1f35e}" }), NOMBRE_INVALIDO),
        (json!({ "nombre": "ñ".repeat(41) }), NOMBRE_INVALIDO),
        (json!({ "nombre": "Ana\u{7}" }), NOMBRE_INVALIDO),
        (json!({ "nombre": "Ana", "celular": "" }), CELULAR_INVALIDO),
        (
            json!({ "nombre": "Ana", "celular": "855000101" }),
            CELULAR_INVALIDO,
        ),
        (
            json!({ "nombre": "Ana", "celular": 955_000_101 }),
            PEDIDO_INVALIDO,
        ),
        (json!({ "nombre": "Ana", "deuda": 0 }), PEDIDO_INVALIDO),
        (json!({ "celular": "955000101" }), PEDIDO_INVALIDO),
    ] {
        let que = cuerpo.to_string();
        mia.agrega(&mia.vendedor, 9, cuerpo.clone())
            .await
            .falla(fallo, &que);
        mia.corrige(&mia.dueno, 1, con(cuerpo, "edicion", 1))
            .await
            .falla(fallo, &que);
    }
    assert_eq!(
        [mia.foto().await, vecina.foto().await],
        antes,
        "algo cambió"
    );

    // La misma venta en las dos: 388 g y 1 235 g a 6.40 son 2.48 y 7.90. Una sola pesada
    // daría 10.39.
    for (t, nombre, edicion) in [(&mia, "Ana", 1), (&vecina, "Ana de la vecina", 2)] {
        let debe = Debe {
            nombre,
            celular: Some("955000101"),
            deuda: 1038,
            ultima_vez: Some(hora),
            edicion,
        };
        t.fia(&t.vendedor, &buena, (201, 1038), (1, &debe)).await;
        t.fia(&t.dueno, &buena, (200, 1038), (1, &debe)).await;
        t.hay(if t.bodega == MIA {
            &[(1, 7377), (2, 5)]
        } else {
            &[(1, 7377)]
        })
        .await;
    }
    let quieta = mia.foto().await;
    for (n, total) in [(501, 1), (502, 2499)] {
        let venta = boleta(n, hora - 1, &[otro(total)], fiado(1), total);
        vecina.envia(&vecina.dueno, &venta).await.es(201);
    }
    assert_eq!(vecina.cuenta(1, None).await.cliente["deuda"], 3538);
    // Un movimiento de la vecina, con el mismo cliente, no sirve en la mía.
    let suyo = vecina.cuenta(1, None).await.ultimo.unwrap();
    let ruta = format!("/v1/clientes/{}/cuenta?despues_de={suyo}", id(1));
    mia.trae(&ruta)
        .await
        .falla(CLIENTE_NO_EXISTE, "un movimiento de otra bodega");
    assert_eq!(mia.foto().await, quieta, "fiar en una tocó la otra");

    // Fiar no subió la edición. Se corrige con la vieja, con la de ahora y otra vez igual.
    let escrito = json!({ "nombre": "Ana María", "celular": "955 000 202", "edicion": 1 });
    let ahora_es = vecina.cuenta(1, None).await.cliente;
    vecina
        .corrige(&vecina.dueno, 1, escrito.clone())
        .await
        .choca(CAMBIADO, &ahora_es);
    let otra_vez = con(escrito.clone(), "edicion", 2);
    let r = vecina.corrige(&vecina.dueno, 1, otra_vez).await.es(200);
    let debe = Debe {
        nombre: "Ana María",
        celular: Some("955000202"),
        deuda: 3538,
        ultima_vez: Some(hora),
        edicion: 3,
    };
    quedo(&r, 1, &debe);
    let antes = vecina.foto().await;
    // Ya está así: 200 con cualquier edición, y no cuenta como otra corrección.
    let igual = vecina.corrige(&vecina.dueno_en_otro, 1, escrito).await;
    assert_eq!(igual.es(200), r);
    // El celular que la creó no supo que entró: vuelve a enviar lo primero, y ya es otra.
    let ana = json!({ "nombre": "Ana", "celular": "955000101" });
    vecina
        .agrega(&vecina.vendedor, 1, ana.clone())
        .await
        .choca(YA_GUARDADO, &r);
    let de_ahora = json!({ "nombre": " Ana  María", "celular": "+51955000202" });
    let igual = vecina.agrega(&vecina.vendedor, 1, de_ahora).await;
    assert_eq!(igual.es(200), r);
    assert_eq!(vecina.foto().await, antes, "repetir movió algo");
    let en_la_mia = mia.agrega(&mia.vendedor, 1, ana).await.es(200);
    assert_eq!(en_la_mia, mia.cuenta(1, None).await.cliente);
    // Sin celular, se lo quita.
    let r = vecina
        .corrige(
            &vecina.dueno,
            1,
            json!({ "nombre": "Ana María", "edicion": 3 }),
        )
        .await
        .es(200);
    let sin_celular = Debe {
        celular: None,
        edicion: 4,
        ..debe
    };
    quedo(&r, 1, &sin_celular);

    assert_eq!(
        vecina.anotado().await,
        [
            "cliente_creado 1 vendedor",
            "cliente_corregido 1 dueno",
            "cliente_corregido 1 dueno",
            "cliente_corregido 1 dueno",
        ]
    );
    assert_eq!(
        mia.anotado().await,
        ["cliente_creado 1 vendedor", "cliente_creado 7 dueno"]
    );
    mia.cuadra().await;
    vecina.cuadra().await;
}
