//! Escenarios de la spec 009: cada uno junta varios criterios, como en una semana real.
//!
//! De `comun/` solo usa `Prueba`, que al terminar comprueba que el stock y las ventas cuadran. Todos
//! los datos son inventados y los montos esperados están calculados a mano. Los días son de 2024,
//! que es bisiesto: así las respuestas se escriben enteras y no dependen de cuándo se corre.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use comun::{
    Prueba, VentaVieja, prestar_las_columnas_de_la_017, prestar_las_columnas_de_la_022,
    prestar_las_columnas_de_la_023, quitar_las_columnas_de_la_017, quitar_las_columnas_de_la_022,
    quitar_las_columnas_de_la_023, vender_a_mano,
};
use datos::{Base, MIGRADOR};
use secrecy::SecretString;
use serde_json::{Value, json};
use servidor::Ajustes;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Row};
use tokio::task::JoinSet;
use tower::ServiceExt;

const MIA: &str = "0b0de9a0-0000-4000-8000-0000000009a1";
const VECINA: &str = "0b0de9a0-0000-4000-8000-0000000009b2";

/// Lo que nunca puede salir fuera de `/v1/dueno/`, ni en un error.
const DE_COSTOS: [&str; 4] = ["costo", "pagado", "proveedor", "ganancia"];
/// Lo que tampoco dicen las ventas ya hechas: quién, desde dónde y lo que solo mira el dueño.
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
const FEB_24: i64 = 1_708_750_800_000;
const FEB_28: i64 = 1_709_096_400_000;
const FEB_29: i64 = 1_709_182_800_000;
const MAR_1: i64 = 1_709_269_200_000;
const MAR_2: i64 = 1_709_355_600_000;
const DIC_31: i64 = 1_735_621_200_000;

const VUELVE: &str = "vuelve";
const SE_CONTO: &str = "vuelve_y_se_conto";
const NO: &str = "no_vuelve";
/// «Otro monto» no lleva nada.
const NADA: &str = "";

// --- Montaje ---

/// Una bodega con sus sesiones: cada persona en su celular, y las dos cruzadas.
#[derive(Clone)]
struct Tienda {
    app: Router,
    admin: PgPool,
    bodega: &'static str,
    dueno: String,
    vendedor: String,
    /// El vendedor, desde el celular del dueño.
    vendedor_en_otro: String,
    /// El dueño, desde el celular del vendedor.
    dueno_en_otro: String,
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
    fn falla(self, (estado, codigo, mensaje): (u16, &str, &str), que: &str) {
        let error = json!({ "codigo": codigo, "mensaje": mensaje });
        assert_eq!((self.estado, self.cuerpo), (estado, error), "{que}");
    }
}

type Fallo = (u16, &'static str, &'static str);
const PEDIDO_INVALIDO: Fallo = (
    400,
    "pedido_invalido",
    "La app envió algo que el servidor no entiende. Actualiza la app.",
);
const NO_EXISTE: Fallo = (404, "venta_no_existe", "Esa venta no está en tus cuentas.");
const YA_ANULADA: Fallo = (
    409,
    "venta_ya_anulada",
    "Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió.",
);
const YA_GUARDADA: Fallo = (
    409,
    "venta_ya_guardada",
    "Esta venta ya se había guardado con otros datos. Vale la primera.",
);

/// Lo que importa de un producto que se vendió: su número, stock y si está contado.
type Quedan = (u32, i64, bool);

/// Un identificador de los que crea el celular.
fn id(n: u32) -> String {
    format!("9e9e9e09-0000-4000-8000-{n:012}")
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

/// Un producto por escribir, sin código ni nada opcional.
fn datos(nombre: &str, forma: &str, precio: i64) -> Value {
    json!({ "nombre": nombre, "se_vende_por": forma, "precio": precio })
}

fn llegada(n: u32, forma: &str, cantidad: i64) -> Value {
    json!({ "producto_id": id(n), "se_vende_por": forma, "cantidad": cantidad })
}

fn compra(n: u32, forma: &str, cantidad: i64, pagado: i64) -> Value {
    json!({ "llegada": llegada(n, forma, cantidad), "pagado": pagado })
}

fn conteo(n: u32, forma: &str, (habia, hay): (i64, i64), motivo: Option<&str>) -> Value {
    json!({
        "producto_id": id(n), "se_vende_por": forma, "habia": habia, "hay": hay, "motivo": motivo,
    })
}

fn con(mut cuerpo: Value, campo: &str, valor: impl Into<Value>) -> Value {
    cuerpo[campo] = valor.into();
    cuerpo
}

fn efectivo(paga_con: i64) -> Value {
    json!({ "medio": "efectivo", "paga_con": paga_con })
}

fn yape() -> Value {
    json!({ "medio": "yape_plin" })
}

fn tarjeta() -> Value {
    json!({ "medio": "tarjeta" })
}

/// Una línea como viaja al vender y como se lee después.
type Linea = (Value, Value);

fn unidad((n, nombre): (u32, &str), cantidad: i64, precio: i64, importe: i64) -> Linea {
    (
        json!({ "modo": "unidad", "producto_id": id(n), "cantidad": cantidad, "precio": precio }),
        json!({ "modo": "unidad", "nombre": nombre, "cantidad": cantidad, "precio": precio,
                "importe": importe }),
    )
}

fn peso((n, nombre): (u32, &str), gramos: i64, precio: i64, importe: i64) -> Linea {
    (
        json!({ "modo": "peso", "producto_id": id(n), "gramos": gramos, "precio": precio }),
        json!({ "modo": "peso", "nombre": nombre, "gramos": gramos, "precio": precio,
                "importe": importe }),
    )
}

fn monto((n, nombre): (u32, &str), monto: i64, precio: i64, gramos: i64) -> Linea {
    (
        json!({ "modo": "monto", "producto_id": id(n), "monto": monto, "precio": precio }),
        json!({ "modo": "monto", "nombre": nombre, "gramos": gramos, "precio": precio,
                "importe": monto }),
    )
}

fn otro(monto: i64) -> Linea {
    (
        json!({ "modo": "otro", "monto": monto }),
        json!({ "modo": "otro", "importe": monto }),
    )
}

/// Una venta: lo que envía el celular y lo que se lee después.
#[derive(Clone)]
struct Boleta {
    n: u32,
    hora: i64,
    lineas: Vec<Linea>,
    pago: Value,
    /// Monto exacto, redondeo y total.
    cobro: [i64; 3],
}

fn boleta(n: u32, hora: i64, lineas: &[Linea], pago: Value, cobro: [i64; 3]) -> Boleta {
    Boleta {
        n,
        hora,
        lineas: lineas.to_vec(),
        pago,
        cobro,
    }
}

impl Boleta {
    /// Lo que envía un celular con la hora bien, que la tenía por enviar.
    fn cuerpo(&self) -> Value {
        let lineas: Vec<&Value> = self.lineas.iter().map(|(viaja, _)| viaja).collect();
        json!({
            "lineas": lineas, "pago": self.pago, "total": self.cobro[2], "hora": self.hora,
            "reloj": ahora(),
        })
    }

    /// `GET /v1/ventas/{id}` entero, con el `al_anular` de cada línea.
    fn detalle(&self, al_anular: &[&str], anulada: &Value) -> Value {
        assert_eq!(self.lineas.len(), al_anular.len());
        let lineas: Vec<Value> = self
            .lineas
            .iter()
            .zip(al_anular)
            .map(|((_, linea), que)| match *que {
                NADA => linea.clone(),
                que => con(linea.clone(), "al_anular", que),
            })
            .collect();
        json!({
            "id": id(self.n), "hora": self.hora, "lineas": lineas, "pago": self.pago,
            "monto_exacto": self.cobro[0], "redondeo": self.cobro[1], "total": self.cobro[2],
            "anulada": anulada,
        })
    }

    /// Su fila en `GET /v1/ventas`.
    fn en_lista(&self, anulada: bool) -> Value {
        let primero = self.lineas[0].1.get("nombre");
        json!({
            "id": id(self.n), "hora": self.hora, "lineas": self.lineas.len(),
            "primero": primero.cloned().unwrap_or_else(|| "Otro monto".into()),
            "medio": self.pago["medio"], "total": self.cobro[2], "anulada": anulada,
        })
    }
}

/// Lo que se espera de un día: el de antes, el de después («hoy» es el del servidor), la suma
/// (valen, vendido, anuladas, anulado), si falta otra página y las ventas, con las anuladas en
/// `true`.
struct Dia<'a> {
    antes: Option<&'a str>,
    despues: Option<&'a str>,
    suma: [i64; 4],
    hay_mas: bool,
    ventas: Vec<(&'a Boleta, bool)>,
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

/// Una foto de [`Tienda::foto`], por tabla y con cada fila leída.
fn ordenada(foto: Vec<String>) -> Vec<(String, Value)> {
    let leer = |fila: String| {
        let (tabla, datos) = fila.split_once(' ').unwrap();
        (tabla.to_owned(), serde_json::from_str(datos).unwrap())
    };
    let mut filas: Vec<(String, Value)> = foto.into_iter().map(leer).collect();
    filas.sort_by_key(|(tabla, datos)| format!("{tabla} {datos}"));
    filas
}

/// La foto de antes, como debe verse al migrar a la 014: las ventas ganan el cierre, vacío, y la
/// bodega, hasta dónde revisó el dueño, en 0.
fn con_lo_de_la_014(foto: Vec<String>) -> Vec<(String, Value)> {
    let mut filas = ordenada(foto);
    for (tabla, datos) in &mut filas {
        match tabla.as_str() {
            "ventas" => datos["cierre"] = Value::Null,
            "bodegas" => datos["revisadas_hasta"] = json!(0),
            _ => {}
        }
    }
    filas.sort_by_key(|(tabla, datos)| format!("{tabla} {datos}"));
    filas
}

/// La foto de después, sin lo que agrega la 023: vacío en cada persona y en cada venta. Un costo gana su llegada.
fn sin_lo_de_la_023(mut filas: Vec<(String, Value)>) -> Vec<(String, Value)> {
    for (tabla, datos) in &mut filas {
        let nuevas = match tabla.as_str() {
            "usuarios" => [("nombre", Value::Null), ("por_plan", json!(false))].as_slice(),
            "ventas" => &[("entrego_id", Value::Null)],
            "costos" => {
                datos.as_object_mut().unwrap().remove("llegada_id").unwrap();
                &[]
            }
            _ => &[],
        };
        for (campo, vale) in nuevas {
            let suyo = datos.as_object_mut().unwrap().remove(*campo);
            assert_eq!(suyo.as_ref(), Some(vale), "{tabla}: {campo}");
        }
    }
    filas.sort_by_key(|(tabla, datos)| format!("{tabla} {datos}"));
    filas
}

/// `n` distingue los celulares y las sesiones de cada bodega. Existe desde el 1 de febrero.
async fn tienda((app, admin): &(Router, PgPool), bodega: &'static str, n: u32) -> Tienda {
    let token = |rol: u32| format!("{:064x}", n * 10 + rol);
    let mut orden = format!(
        "INSERT INTO bodegas (id, nombre, creada_en)
                 VALUES ('{bodega}', 'Inventada', '2024-02-01T12:00:00-05');"
    );
    for (rol, k) in [("dueno", 1), ("vendedor", 2)] {
        orden += &format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
                  VALUES ('{bodega}', '9005590{n}{k}', '{rol}', 'inventado');"
        );
    }
    for (rol, celular, k) in [
        ("dueno", 1, 1),
        ("vendedor", 2, 2),
        ("vendedor", 1, 3),
        ("dueno", 2, 4),
    ] {
        orden += &format!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en)
             SELECT u.bodega_id, u.id, 'd15{n}0900-0000-4000-8000-00000000000{celular}',
                    sha256('{}'), b.creada_en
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
        vendedor_en_otro: token(3),
        dueno_en_otro: token(4),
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
        if ruta.starts_with("/v1/ventas") {
            for palabra in SOLO_DEL_DUENO {
                assert!(!texto.contains(palabra), "{metodo} {ruta}: {texto}");
            }
        }
        Respuesta { estado, cuerpo }
    }

    async fn trae(&self, ruta: &str) -> Respuesta {
        self.pedir(&self.vendedor, "GET", ruta, json!({})).await
    }

    /// Un `PUT` del vendedor, por las rutas de todos.
    async fn pone(&self, que: &str, n: u32, cuerpo: Value) -> Respuesta {
        let ruta = format!("/v1/{que}/{}", id(n));
        self.pedir(&self.vendedor, "PUT", &ruta, cuerpo).await
    }

    /// Un `PUT` del dueño, por sus rutas.
    async fn pone_dueno(&self, que: &str, n: u32, cuerpo: Value) -> Respuesta {
        let ruta = format!("/v1/dueno/{que}/{}", id(n));
        self.pedir(&self.dueno, "PUT", &ruta, cuerpo).await
    }

    /// El dueño crea un producto, con lo que hay y lo que cuesta si se sabe.
    async fn crea(&self, n: u32, nuevo: Value, stock: Option<i64>, costo: Option<i64>) {
        let nuevo = stock.map_or(nuevo.clone(), |stock| con(nuevo, "stock", stock));
        let mut cuerpo = json!({ "datos": nuevo });
        if let Some(costo) = costo {
            cuerpo["costo"] = costo.into();
        }
        self.pone_dueno("productos", n, cuerpo).await.es(201);
    }

    /// Cómo quedó un producto después de recibir, contar o cambiarlo.
    async fn hay(&self, (n, stock, contado): Quedan) {
        let p = self.en_catalogo(n).await;
        assert_eq!(
            (&p["stock"], &p["contado"]),
            (&json!(stock), &json!(contado)),
            "{p}"
        );
    }

    async fn en_catalogo(&self, n: u32) -> Value {
        let catalogo = self.trae("/v1/productos").await.es(200);
        let mut productos = catalogo["productos"].as_array().unwrap().iter();
        productos.find(|p| p["id"] == id(n)).unwrap().clone()
    }

    /// Los productos de una respuesta: esos, en ese orden, y enteros como los trae el catálogo.
    async fn son(&self, productos: &Value, quedan: &[Quedan]) {
        let productos = productos.as_array().unwrap();
        assert_eq!(productos.len(), quedan.len(), "{productos:?}");
        for (p, &(n, stock, contado)) in productos.iter().zip(quedan) {
            assert_eq!(p, &self.en_catalogo(n).await);
            assert_eq!(
                (&p["stock"], &p["contado"]),
                (&json!(stock), &json!(contado)),
                "{p}"
            );
        }
    }

    async fn envia(&self, token: &str, venta: &Boleta) -> Respuesta {
        let ruta = format!("/v1/ventas/{}", id(venta.n));
        self.pedir(token, "PUT", &ruta, venta.cuerpo()).await
    }

    /// Una venta que entra (201) o que ya estaba (200), y cómo quedan sus productos.
    async fn vende(&self, token: &str, venta: &Boleta, estado: u16, quedan: &[Quedan]) {
        let r = self.envia(token, venta).await.es(estado);
        assert_eq!(r["id"], id(venta.n));
        assert_eq!(r["total"], venta.cobro[2], "la venta {}", venta.n);
        self.son(&r["productos"], quedan).await;
    }

    /// Como `vende`, puesto en una base que todavía no llega a la 010. De cada línea: unidades o gramos,
    /// importe y costo.
    async fn vendio(
        &self,
        rol: &str,
        venta: &Boleta,
        lineas: &[(Option<i64>, i64, Option<i64>)],
        marcas: &str,
    ) {
        let vieja = VentaVieja {
            id: id(venta.n),
            rol,
            cuerpo: &venta.cuerpo(),
            cobro: [venta.cobro[0], venta.cobro[1]],
            lineas,
            marcas,
        };
        vender_a_mano(&self.admin, self.bodega, vieja).await;
    }

    async fn ver(&self, token: &str, n: u32) -> Respuesta {
        let ruta = format!("/v1/ventas/{}", id(n));
        self.pedir(token, "GET", &ruta, json!({})).await
    }

    /// Una venta que vale se lee así, igual el dueño que el vendedor.
    async fn vale(&self, venta: &Boleta, al_anular: &[&str]) {
        for token in [&self.dueno, &self.vendedor] {
            let hay = self.ver(token, venta.n).await.es(200);
            let espera = venta.detalle(al_anular, &Value::Null);
            assert_eq!(hay, espera, "la venta {}", venta.n);
        }
    }

    /// Una anulada dice siempre lo que pasó al anularla.
    async fn quedo_anulada(&self, venta: &Boleta, al_anular: &[&str], cuando: &Value) {
        for token in [&self.dueno, &self.vendedor] {
            let hay = self.ver(token, venta.n).await.es(200);
            assert_eq!(
                hay,
                venta.detalle(al_anular, cuando),
                "la venta {}",
                venta.n
            );
        }
    }

    async fn pide_anular(&self, token: &str, n: u32, hora: i64) -> Respuesta {
        let ruta = format!("/v1/ventas/{}/anulacion", id(n));
        self.pedir(token, "PUT", &ruta, json!({ "hora": hora }))
            .await
    }

    /// Anula una venta que valía: hace lo que el detalle decía, repetirla no mueve nada y nadie más
    /// la puede anular. Da cuándo se anuló.
    async fn anula(
        &self,
        token: &str,
        venta: &Boleta,
        al_anular: &[&str],
        quedan: &[Quedan],
    ) -> Value {
        self.vale(venta, al_anular).await;
        let hora = ahora() - 3_000;
        // Un segundo de holgura: es el reloj de la base.
        let desde = ahora() - 1_000;
        let r = self.pide_anular(token, venta.n, hora).await.es(201);
        let cuando = r["venta"]["anulada"].clone();
        let en = cuando.as_i64().unwrap();
        assert!((desde..=ahora() + 1_000).contains(&en), "se anuló en {en}");
        let espera = venta.detalle(al_anular, &cuando);
        assert_eq!(r["venta"], espera, "la venta {}", venta.n);
        self.son(&r["productos"], quedan).await;
        assert_eq!(r.as_object().unwrap().len(), 2, "{r}");

        let antes = self.foto().await;
        let otra_vez = self.pide_anular(token, venta.n, hora + 60_000).await;
        assert_eq!(otra_vez.es(200), r, "repetir la anulación de {}", venta.n);
        let todos = [
            &self.dueno,
            &self.vendedor,
            &self.dueno_en_otro,
            &self.vendedor_en_otro,
        ];
        for otro in todos.into_iter().filter(|otro| *otro != token) {
            self.pide_anular(otro, venta.n, hora)
                .await
                .falla(YA_ANULADA, "anulada por otro");
        }
        assert_eq!(self.foto().await, antes, "repetir {} movió algo", venta.n);
        let guardada = format!(
            "SELECT round(extract(epoch FROM hora_celular) * 1000)::bigint::text FROM anulaciones
              WHERE bodega_id = '{}' AND venta_id = '{}'",
            self.bodega,
            id(venta.n)
        );
        assert_eq!(filas(&self.admin, guardada).await, [hora.to_string()]);
        self.quedo_anulada(venta, al_anular, &cuando).await;
        cuando
    }

    /// Hoy en Lima, según la base.
    async fn hoy(&self) -> String {
        let hoy = "SELECT (now() AT TIME ZONE 'America/Lima')::date::text";
        filas(&self.admin, hoy.to_owned()).await.concat()
    }

    /// La lista entera de un pedido. `dia` vacío es hoy.
    async fn lista(&self, dia: &str, despues_de: Option<&Boleta>, espera: &Dia<'_>) {
        let mut ruta = "/v1/ventas?orden=costo".to_owned();
        if !dia.is_empty() {
            ruta += &format!("&dia={dia}");
        }
        if let Some(venta) = despues_de {
            ruta += &format!("&despues_de={}", id(venta.n));
        }
        let antes = self.hoy().await;
        let hay = self.trae(&ruta).await.es(200);
        // Si la prueba cruza la medianoche, vale cualquiera de los dos días.
        let hoy = hay["hoy"].as_str().unwrap();
        assert!(hoy == antes || hoy == self.hoy().await, "hoy es {hoy}");
        let ventas: Vec<Value> = espera
            .ventas
            .iter()
            .map(|(venta, anulada)| venta.en_lista(*anulada))
            .collect();
        let [valen, vendido, anuladas, anulado] = espera.suma;
        assert_eq!(
            hay,
            json!({
                "dia": if dia.is_empty() { hoy } else { dia },
                "hoy": hoy,
                "anterior": espera.antes,
                "siguiente": espera.despues.map(|dia| if dia == "hoy" { hoy } else { dia }),
                "suma": { "ventas": valen, "vendido": vendido,
                          "anuladas": anuladas, "anulado": anulado },
                "ventas": ventas,
                "hay_mas": espera.hay_mas,
            }),
            "{ruta}"
        );
        assert_eq!(
            self.pedir(&self.dueno, "GET", &ruta, json!({}))
                .await
                .es(200),
            hay
        );
    }

    /// Un día que cabe en una página.
    async fn dia(
        &self,
        dia: &str,
        (antes, despues): (Option<&str>, Option<&str>),
        suma: [i64; 4],
        ventas: &[(&Boleta, bool)],
    ) {
        let espera = Dia {
            antes,
            despues,
            suma,
            hay_mas: false,
            ventas: ventas.to_vec(),
        };
        self.lista(dia, None, &espera).await;
    }

    /// La ganancia de un día con la cuenta de `valores.md`: las ventas sin anular que tienen algún
    /// costo, menos su redondeo.
    async fn ganancia(&self, dia: &str) -> String {
        let consulta = format!(
            "SELECT coalesce(sum(g.ganancia), 0)::text
               FROM ventas v, LATERAL (
                    SELECT sum(l.importe - l.costo) - v.redondeo AS ganancia FROM venta_lineas l
                     WHERE l.bodega_id = v.bodega_id AND l.venta_id = v.id) g
              WHERE v.bodega_id = '{}' AND v.dia = '{dia}'
                AND NOT EXISTS (SELECT FROM anulaciones a
                                 WHERE a.bodega_id = v.bodega_id AND a.venta_id = v.id)",
            self.bodega
        );
        filas(&self.admin, consulta).await.concat()
    }

    /// Todo lo guardado de esta bodega, sin las sesiones ni la columna `anula`, que no estaba en la
    /// versión anterior.
    async fn foto(&self) -> Vec<String> {
        let tablas = "SELECT table_name::text FROM information_schema.columns
                       WHERE table_schema = 'public' AND column_name = 'bodega_id'
                         AND table_name <> 'sesiones'";
        let mut consulta = format!(
            "SELECT 'bodegas ' || (to_jsonb(t) - 'suscripcion_en' - 'solo_ver_desde')::text
               FROM bodegas t WHERE id = '{}'",
            self.bodega
        );
        for tabla in filas(&self.admin, tablas.to_owned()).await {
            consulta += &format!(
                " UNION ALL SELECT '{tabla} ' || (to_jsonb(t) - 'anula' - 'cliente_id')::text FROM {tabla} t
                   WHERE bodega_id = '{}'",
                self.bodega
            );
        }
        filas(&self.admin, consulta + " ORDER BY 1").await
    }

    /// El libro de un producto: `quién tipo:motivo forma cambio`, en orden. Lo de una misma venta va
    /// de menos a más: su orden no está en el contrato.
    async fn libro(&self, n: u32) -> Vec<String> {
        let consulta = format!(
            "SELECT concat_ws(' ', u.rol, m.tipo || coalesce(':' || m.motivo, ''),
                              CASE WHEN m.por_kilo THEN 'kilo' ELSE 'unidad' END, m.cambio)
               FROM movimientos_stock m
               JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id
              WHERE m.bodega_id = '{}' AND m.producto_id = '{}'
              ORDER BY m.version, m.motivo IS NULL, m.cambio",
            self.bodega,
            id(n)
        );
        filas(&self.admin, consulta).await
    }

    /// Las anulaciones como se guardaron, en orden: `venta quién celular`.
    async fn anulaciones(&self) -> Vec<String> {
        let consulta = format!(
            "SELECT concat_ws(' ', right(a.venta_id::text, 4)::int, u.rol,
                              right(a.dispositivo::text, 1))
               FROM anulaciones a
               JOIN usuarios u ON u.bodega_id = a.bodega_id AND u.id = a.usuario_id
              WHERE a.bodega_id = '{}' ORDER BY a.version",
            self.bodega
        );
        filas(&self.admin, consulta).await
    }

    /// «Siempre cuadra»: el stock es la suma de su libro y la otra forma suma 0; cada línea que
    /// movió tiene su fila `venta`; cada fila `anulacion` devuelve una de una venta anulada, entera
    /// y en la misma escritura; y a una anulada solo le falta si el producto cambió de forma.
    async fn cuadra(&self) {
        let bodega = self.bodega;
        let consulta = format!(
            "SELECT 'stock de ' || p.nombre || ': ' || p.stock || ' y su libro dice ' || l.suma
                    || ', de otra forma ' || l.otra
               FROM productos p, LATERAL (
                    SELECT coalesce(sum(cambio) FILTER
                               (WHERE m.por_kilo = (p.se_vende_por = 'kilo')), 0) AS suma,
                           coalesce(sum(cambio) FILTER
                               (WHERE m.por_kilo <> (p.se_vende_por = 'kilo')), 0) AS otra
                      FROM movimientos_stock m
                     WHERE m.bodega_id = p.bodega_id AND m.producto_id = p.id) l
              WHERE p.bodega_id = '{bodega}' AND (p.stock <> l.suma OR l.otra <> 0)
             UNION ALL
             SELECT 'línea ' || l.numero || ' de ' || right(l.venta_id::text, 4) || ' y su fila '
                    || concat_ws(' ', m.tipo, m.cambio)
               FROM venta_lineas l
               JOIN ventas v ON v.bodega_id = l.bodega_id AND v.id = l.venta_id
               JOIN movimientos_stock m ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
              WHERE l.bodega_id = '{bodega}'
                AND (m.tipo, m.producto_id, m.por_kilo, m.cambio, m.version, m.usuario_id)
                    <> ('venta', l.producto_id, l.modo <> 'unidad', -l.cantidad, v.version,
                        v.usuario_id)
             UNION ALL
             SELECT 'devuelve de más ' || m.cambio
               FROM movimientos_stock m
              WHERE m.bodega_id = '{bodega}' AND m.tipo = 'anulacion'
                AND NOT EXISTS (
                    SELECT FROM movimientos_stock s
                      JOIN venta_lineas l ON l.bodega_id = s.bodega_id AND l.movimiento_id = s.id
                      JOIN anulaciones a ON a.bodega_id = l.bodega_id AND a.venta_id = l.venta_id
                     WHERE s.bodega_id = m.bodega_id AND s.id = m.anula AND s.tipo = 'venta'
                       AND (m.producto_id, m.por_kilo, m.cambio, m.version, m.usuario_id)
                           = (s.producto_id, s.por_kilo, -s.cambio, a.version, a.usuario_id))
             UNION ALL
             SELECT 'no devolvió la línea ' || l.numero || ' de ' || right(l.venta_id::text, 4)
               FROM anulaciones a
               JOIN venta_lineas l ON l.bodega_id = a.bodega_id AND l.venta_id = a.venta_id
               JOIN movimientos_stock s ON s.bodega_id = l.bodega_id AND s.id = l.movimiento_id
              WHERE a.bodega_id = '{bodega}'
                AND NOT EXISTS (SELECT FROM movimientos_stock m
                                 WHERE m.bodega_id = s.bodega_id AND m.anula = s.id)
                AND NOT EXISTS (SELECT FROM movimientos_stock c
                                 WHERE c.bodega_id = s.bodega_id AND c.producto_id = s.producto_id
                                   AND c.motivo = 'cambio_de_forma'
                                   AND c.version > s.version AND c.version < a.version)"
        );
        assert_eq!(filas(&self.admin, consulta).await, [""; 0], "no cuadra");
    }
}

// --- Escenarios ---

/// CO-05, CO-01 y CO-02 en tres días seguidos, uno de ellos el 29 de febrero, y anulados en otro
/// orden, con compras, un conteo y un cambio de forma en medio (CA-1 a CA-4 y CA-7).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn los_casos_de_oro_anulados_en_otro_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let leche = (1, "Leche inventada");
    let gaseosa = (2, "Gaseosa inventada");
    let papa = (3, "Papa inventada");
    let pan = (4, "Pan inventado");
    t.crea(1, datos(leche.1, "unidad", 450), Some(10), Some(380))
        .await;
    t.crea(2, datos(gaseosa.1, "unidad", 300), Some(40), Some(215))
        .await;
    t.crea(3, datos(papa.1, "kilo", 350), Some(5000), Some(250))
        .await;
    t.crea(4, datos(pan.1, "unidad", 30), None, None).await;

    // CO-05: una leche el 28, llegan 10 y se venden 3 el 29. Quedan 16.
    let una = boleta(
        101,
        a_las(FEB_28, 8, 15),
        &[unidad(leche, 1, 450, 450)],
        efectivo(500),
        [450, 0, 450],
    );
    t.vende(&vendedor, &una, 201, &[(1, 9, true)]).await;
    t.pone_dueno("llegadas", 201, compra(1, "unidad", 10, 4200))
        .await
        .es(201);
    let tres = boleta(
        102,
        a_las(FEB_29, 10, 0),
        &[unidad(leche, 3, 450, 1350)],
        yape(),
        [1350, 0, 1350],
    );
    t.vende(&dueno, &tres, 201, &[(1, 16, true)]).await;

    // CO-01 en el último milisegundo del 29; después se cuenta la papa: faltaban 29 g.
    let co_01 = boleta(
        103,
        MAR_1 - 1,
        &[
            unidad(leche, 1, 450, 450),
            unidad(gaseosa, 3, 300, 900),
            monto(papa, 200, 350, 571),
            unidad(pan, 5, 30, 150),
        ],
        efectivo(2000),
        [1700, 0, 1700],
    );
    let quedan = [
        (1, 15, true),
        (2, 37, true),
        (3, 4429, true),
        (4, -5, false),
    ];
    t.vende(&vendedor, &co_01, 201, &quedan).await;
    t.pone(
        "correcciones",
        301,
        conteo(3, "kilo", (4429, 4400), Some("conteo")),
    )
    .await
    .es(201);

    // CO-02 en el primer instante del 1 de marzo, y otra vez con Yape. Llega pan.
    let co_02 = [peso(papa, 677, 350, 237)];
    let contado = boleta(104, MAR_1, &co_02, efectivo(500), [237, 7, 230]);
    t.vende(&vendedor, &contado, 201, &[(3, 3723, true)]).await;
    let con_yape = boleta(105, a_las(MAR_1, 7, 30), &co_02, yape(), [237, 0, 237]);
    t.vende(&vendedor, &con_yape, 201, &[(3, 3046, true)]).await;
    t.pone_dueno("llegadas", 202, compra(4, "unidad", 30, 600))
        .await
        .es(201);
    t.hay((4, 30, true)).await;

    let (d28, d29, d01) = ("2024-02-28", "2024-02-29", "2024-03-01");
    t.dia(d28, (None, Some(d29)), [1, 450, 0, 0], &[(&una, false)])
        .await;
    let del_29 = [(&co_01, false), (&tres, false)];
    t.dia(d29, (Some(d28), Some(d01)), [2, 3050, 0, 0], &del_29)
        .await;
    let del_1 = [(&con_yape, false), (&contado, false)];
    t.dia(d01, (Some(d29), Some("hoy")), [2, 467, 0, 0], &del_1)
        .await;
    // 450 − 380; 1 350 − 1 260 más 30 + 255 + 57; y 61 + 68.
    for (dia, ganancia) in [(d28, "70"), (d29, "432"), (d01, "129")] {
        assert_eq!(t.ganancia(dia).await, ganancia, "{dia}");
    }

    // Primero CO-01. Recibir el pan que ya se había vendido no es contarlo.
    let quedan = [(1, 16, true), (2, 40, true), (3, 3617, true), (4, 35, true)];
    let que = [VUELVE, VUELVE, SE_CONTO, VUELVE];
    let cuando = t.anula(&vendedor, &co_01, &que, &quedan).await;
    let del_29 = [(&co_01, true), (&tres, false)];
    t.dia(d29, (Some(d28), Some(d01)), [1, 1350, 1, 1700], &del_29)
        .await;
    assert_eq!(t.ganancia(d29).await, "90");

    // Una compra más cara no mueve lo ya ganado. Luego, la primera leche.
    t.pone_dueno("llegadas", 203, compra(1, "unidad", 12, 6000))
        .await
        .es(201);
    assert_eq!(t.ganancia(d28).await, "70");
    assert_eq!(t.ganancia(d29).await, "90");
    t.anula(&dueno, &una, &[VUELVE], &[(1, 29, true)]).await;
    t.dia(d28, (None, Some(d29)), [0, 0, 1, 450], &[(&una, true)])
        .await;
    assert_eq!(t.ganancia(d28).await, "0");
    t.cuadra().await;

    // La papa pasa a bolsa: lo pesado ya no vuelve. Otra vez por kilo, sí.
    let en_bolsa = con(datos(papa.1, "unidad", 900), "edicion", 1);
    t.pone("productos", 3, en_bolsa).await.es(200);
    t.hay((3, 0, false)).await;
    let del_contado = t
        .anula(&t.dueno_en_otro, &contado, &[NO], &[(3, 0, false)])
        .await;
    let a_granel = con(datos(papa.1, "kilo", 380), "edicion", 2);
    t.pone("productos", 3, a_granel).await.es(200);
    t.quedo_anulada(&contado, &[NO], &del_contado).await;
    t.anula(&vendedor, &con_yape, &[VUELVE], &[(3, 677, false)])
        .await;
    t.quedo_anulada(&co_01, &que, &cuando).await;

    let del_1 = [(&con_yape, true), (&contado, true)];
    t.dia(d01, (Some(d29), Some("hoy")), [0, 0, 2, 467], &del_1)
        .await;
    assert_eq!(t.ganancia(d01).await, "0");
    t.dia("", (Some(d01), None), [0; 4], &[]).await;
    assert_eq!(
        t.anulaciones().await,
        [
            "103 vendedor 2",
            "101 dueno 1",
            "104 dueno 2",
            "105 vendedor 2"
        ]
    );
    assert_eq!(
        t.libro(3).await,
        [
            "dueno correccion:al_crear kilo 5000",
            "vendedor venta kilo -571",
            "vendedor correccion:conteo kilo -29",
            "vendedor venta kilo -677",
            "vendedor venta kilo -677",
            "vendedor anulacion kilo 571",
            "vendedor correccion:cambio_de_forma kilo -3617",
            "vendedor anulacion kilo 677",
        ]
    );
    t.hay((1, 29, true)).await;
    t.cuadra().await;
}

/// Un queso que va por kilo, pasa a molde y vuelve dos veces, con ventas suyas de las dos formas que
/// se anulan antes, en medio y después, y conteos que unas vieron y otras no (CA-3, CA-5 y CA-11).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_queso_que_va_y_viene(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let queso = (1, "Queso inventado");
    let vela = (2, "Vela inventada");
    t.crea(1, datos(queso.1, "kilo", 2200), Some(3000), Some(1500))
        .await;
    t.crea(2, datos(vela.1, "unidad", 70), None, None).await;
    let hora = |horas, minutos| a_las(MAR_1, horas, minutos);

    let pesada = boleta(
        101,
        hora(9, 0),
        &[peso(queso, 410, 2200, 902)],
        yape(),
        [902, 0, 902],
    );
    t.vende(&vendedor, &pesada, 201, &[(1, 2590, true)]).await;
    let surtida = boleta(
        102,
        hora(10, 0),
        &[
            monto(queso, 500, 2200, 227),
            peso(queso, 333, 2200, 733),
            unidad(vela, 9, 70, 630),
            otro(45),
            peso(queso, 333, 2200, 733),
        ],
        yape(),
        [2641, 0, 2641],
    );
    let quedan = [(1, 1697, true), (2, -9, false)];
    t.vende(&vendedor, &surtida, 201, &quedan).await;
    let velas = boleta(
        103,
        hora(11, 0),
        &[unidad(vela, 4, 70, 280)],
        efectivo(300),
        [280, 0, 280],
    );
    t.vende(&vendedor, &velas, 201, &[(2, -13, false)]).await;
    t.pone("llegadas", 201, llegada(2, "unidad", 25))
        .await
        .es(201);
    t.hay((2, 25, true)).await;

    // Pasa a molde y llegan 6. Entra una venta con el queso de las dos formas.
    let en_molde = con(datos(queso.1, "unidad", 5200), "edicion", 1);
    t.pone("productos", 1, en_molde).await.es(200);
    t.pone_dueno("llegadas", 202, compra(1, "unidad", 6, 27_000))
        .await
        .es(201);
    let de_las_dos = boleta(
        104,
        hora(12, 0),
        &[peso(queso, 250, 2200, 550), unidad(queso, 2, 5200, 10_400)],
        tarjeta(),
        [10_950, 0, 10_950],
    );
    t.vende(&vendedor, &de_las_dos, 201, &[(1, 4, true)]).await;
    t.vale(&de_las_dos, &[NO, VUELVE]).await;
    t.vale(&pesada, &[NO]).await;

    // Se anula la surtida mientras va por molde: solo vuelven las velas.
    let solo_velas = [NO, NO, VUELVE, NADA, NO];
    let quedan = [(1, 4, true), (2, 34, true)];
    let de_surtida = t.anula(&dueno, &surtida, &solo_velas, &quedan).await;
    t.cuadra().await;

    // Otra vez por kilo. Lo que la surtida no devolvió no vuelve nunca.
    let a_granel = con(datos(queso.1, "kilo", 2300), "edicion", 2);
    t.pone("productos", 1, a_granel).await.es(200);
    t.hay((1, 0, false)).await;
    t.quedo_anulada(&surtida, &solo_velas, &de_surtida).await;
    let de_ambas = t
        .anula(&vendedor, &de_las_dos, &[NO, NO], &[(1, 0, false)])
        .await;
    let de_pesada = t
        .anula(&vendedor, &pesada, &[VUELVE], &[(1, 410, false)])
        .await;

    // Una pesada atrasada, el primer conteo, y otra más atrasada que el conteo pero que entra
    // después: ya se restó de lo contado.
    let atrasada = boleta(
        105,
        hora(9, 30),
        &[peso(queso, 120, 2200, 264)],
        yape(),
        [264, 0, 264],
    );
    t.vende(&vendedor, &atrasada, 201, &[(1, 290, false)]).await;
    t.vale(&atrasada, &[VUELVE]).await;
    t.pone("correcciones", 301, conteo(1, "kilo", (290, 260), None))
        .await
        .es(201);
    t.vale(&atrasada, &[SE_CONTO]).await;
    t.quedo_anulada(&pesada, &[VUELVE], &de_pesada).await;
    let mas_atrasada = boleta(
        106,
        hora(9, 45),
        &[monto(queso, 100, 2300, 43)],
        efectivo(100),
        [100, 0, 100],
    );
    t.vende(&vendedor, &mas_atrasada, 201, &[(1, 217, true)])
        .await;
    t.vale(&mas_atrasada, &[VUELVE]).await;
    // Contar y que coincida también es contar.
    t.pone(
        "correcciones",
        302,
        conteo(1, "kilo", (217, 217), Some("conteo")),
    )
    .await
    .es(201);
    let de_mas = t
        .anula(&dueno, &mas_atrasada, &[SE_CONTO], &[(1, 260, true)])
        .await;
    let de_atrasada = t
        .anula(&vendedor, &atrasada, &[SE_CONTO], &[(1, 380, true)])
        .await;

    // Y a molde de nuevo: cada anulada sigue diciendo lo que pasó.
    let en_molde = con(datos(queso.1, "unidad", 5300), "edicion", 3);
    t.pone("productos", 1, en_molde).await.es(200);
    t.hay((1, 0, false)).await;
    t.quedo_anulada(&pesada, &[VUELVE], &de_pesada).await;
    t.quedo_anulada(&surtida, &solo_velas, &de_surtida).await;
    t.quedo_anulada(&de_las_dos, &[NO, NO], &de_ambas).await;
    t.quedo_anulada(&atrasada, &[SE_CONTO], &de_atrasada).await;
    t.quedo_anulada(&mas_atrasada, &[SE_CONTO], &de_mas).await;
    t.vale(&velas, &[VUELVE]).await;

    // Por hora de la venta, no por cuándo llegó: 902 + 2 641 + 10 950 + 264 + 100.
    t.dia(
        "2024-03-01",
        (None, Some("hoy")),
        [1, 280, 5, 14_857],
        &[
            (&de_las_dos, true),
            (&velas, false),
            (&surtida, true),
            (&mas_atrasada, true),
            (&atrasada, true),
            (&pesada, true),
        ],
    )
    .await;
    assert_eq!(
        t.libro(1).await,
        [
            "dueno correccion:al_crear kilo 3000",
            "vendedor venta kilo -410",
            "vendedor venta kilo -333",
            "vendedor venta kilo -333",
            "vendedor venta kilo -227",
            "vendedor correccion:cambio_de_forma kilo -1697",
            "dueno llegada unidad 6",
            "vendedor venta unidad -2",
            "vendedor correccion:cambio_de_forma unidad -4",
            "vendedor anulacion kilo 410",
            "vendedor venta kilo -120",
            "vendedor correccion:primer_conteo kilo -30",
            "vendedor venta kilo -43",
            "vendedor correccion:conteo kilo 0",
            "dueno anulacion kilo 43",
            "vendedor anulacion kilo 120",
            "vendedor correccion:cambio_de_forma kilo -380",
        ]
    );
    assert_eq!(
        t.libro(2).await,
        [
            "vendedor venta unidad -9",
            "vendedor venta unidad -4",
            "vendedor correccion:al_recibir unidad 13",
            "vendedor llegada unidad 25",
            "dueno anulacion unidad 9",
        ]
    );
    t.cuadra().await;
}

/// Un 29 de febrero con 113 ventas, dos grupos en el mismo instante justo en los bordes de página,
/// ventas atrasadas y una anulación entre página y página, y días vecinos vacíos (CA-5 a CA-8).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_dia_largo_y_sus_vecinos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let caramelo = (1, "Caramelo inventado");
    t.crea(1, datos(caramelo.1, "unidad", 100), Some(500), None)
        .await;

    // La `k` es su lugar en la lista, desde la más nueva. Salvo en los grupos, el identificador no
    // sigue a la hora. Cobra 101 + k.
    let hora = |k: u32| match k {
        0 => MAR_1 - 1,
        112 => FEB_29,
        44..=57 => a_las(FEB_29, 12, 0),
        98..=103 => a_las(FEB_29, 3, 0),
        _ => a_las(FEB_29, 20, 0) - i64::from(k) * 600_000,
    };
    let del_dia: Vec<Boleta> = (0..113)
        .map(|k| {
            let n = match k {
                44..=57 | 98..=103 => 1500 - k,
                _ => 2000 + k * 61 % 113,
            };
            let total = 101 + i64::from(k);
            let lineas = match k % 10 {
                0 => vec![unidad(caramelo, 1, 100, 100), otro(total - 100)],
                5 => vec![otro(total - 100), unidad(caramelo, 1, 100, 100)],
                _ => vec![otro(total)],
            };
            let pago = if k % 2 == 0 { yape() } else { tarjeta() };
            boleta(n, hora(k), &lineas, pago, [total, 0, total])
        })
        .collect();
    // Llegan revueltas, como de varios celulares.
    for k in (0..113).map(|j| j * 40 % 113) {
        t.envia(&vendedor, &del_dia[k]).await.es(201);
    }
    let suelta = |n, hora, cobra| boleta(n, hora, &[otro(cobra)], yape(), [cobra, 0, cobra]);
    let del_24 = suelta(4001, a_las(FEB_24, 12, 0), 31);
    let del_28 = suelta(4002, FEB_29 - 1, 30);
    let del_2: Vec<Boleta> = (0..50).map(|i| suelta(5049 - i, MAR_2, 7)).collect();
    for venta in [&del_28, &del_24].into_iter().chain(del_2.iter().rev()) {
        t.envia(&dueno, venta).await.es(201);
    }
    t.hay((1, 477, true)).await;

    // Se anulan cuatro: dos son el borde entre la primera página y la segunda, y otra está en el
    // segundo grupo. 104 + 150 + 151 + 202.
    for k in [49, 101, 3, 50] {
        t.pide_anular(&dueno, del_dia[k].n, ahora()).await.es(201);
    }
    t.hay((1, 478, true)).await;
    let (d24, d28, d29, d02) = ("2024-02-24", "2024-02-28", "2024-02-29", "2024-03-02");
    let vecinos = (Some(d28), Some(d02));
    let mut anuladas = vec![3, 49, 50, 101];
    let tramo = |desde: usize, hasta: usize, anuladas: &[usize]| {
        (desde..hasta)
            .map(|k| (&del_dia[k], anuladas.contains(&k)))
            .collect::<Vec<_>>()
    };
    let pagina = |suma, hay_mas, ventas| Dia {
        antes: vecinos.0,
        despues: vecinos.1,
        suma,
        hay_mas,
        ventas,
    };
    let suma = [109, 17_134, 4, 607];
    let primera = pagina(suma, true, tramo(0, 50, &anuladas));
    t.lista(d29, None, &primera).await;
    // Una de un día de después no quita ninguna; una de antes no deja ninguna.
    t.lista(d29, Some(&del_2[20]), &primera).await;
    t.lista(d29, Some(&del_28), &pagina(suma, false, vec![]))
        .await;

    // Antes de pedir la segunda entran dos atrasadas, una en cada página, y se anula una de la
    // primera, de 111. La suma cambia; las que faltan, no.
    let arriba = suelta(3001, hora(20) - 300_000, 25);
    let abajo = suelta(3002, hora(70) - 300_000, 26);
    for venta in [&arriba, &abajo] {
        t.vende(&vendedor, venta, 201, &[]).await;
    }
    t.pide_anular(&vendedor, del_dia[10].n, ahora())
        .await
        .es(201);
    anuladas.push(10);
    let suma = [110, 17_074, 5, 718];
    let mut ventas = tramo(50, 71, &anuladas);
    ventas.push((&abajo, false));
    ventas.extend(tramo(71, 99, &anuladas));
    t.lista(d29, Some(&del_dia[49]), &pagina(suma, true, ventas))
        .await;
    let ventas = tramo(99, 113, &anuladas);
    t.lista(d29, Some(&del_dia[98]), &pagina(suma, false, ventas))
        .await;
    t.lista(d29, Some(&del_dia[112]), &pagina(suma, false, vec![]))
        .await;
    let mut ventas = tramo(0, 21, &anuladas);
    ventas.push((&arriba, false));
    ventas.extend(tramo(21, 49, &anuladas));
    t.lista(d29, None, &pagina(suma, true, ventas)).await;

    // Los vecinos: saltan los días vacíos. Con 50 justas no falta otra página.
    let todas: Vec<_> = del_2.iter().map(|venta| (venta, false)).collect();
    let (hoy, una) = (Some("hoy"), [1, 30, 0, 0]);
    t.dia(d02, (Some(d29), hoy), [50, 350, 0, 0], &todas).await;
    t.dia("2024-03-01", (Some(d29), Some(d02)), [0; 4], &[])
        .await;
    t.dia(d28, (Some(d24), Some(d29)), una, &[(&del_28, false)])
        .await;
    t.dia("2024-02-26", (Some(d24), Some(d28)), [0; 4], &[])
        .await;
    t.dia(d24, (None, Some(d28)), [1, 31, 0, 0], &[(&del_24, false)])
        .await;
    t.dia("1970-01-01", (None, Some(d24)), [0; 4], &[]).await;
    t.dia("9999-12-31", (Some(d02), None), [0; 4], &[]).await;
    t.dia("", (Some(d02), None), [0; 4], &[]).await;

    for mal in [
        "dia=2100-02-29",
        "dia=2024-02-30",
        "dia=2024-04-31",
        "dia=2024-13-01",
        "dia=2024-00-10",
        "dia=2024-02-00",
        "dia=2024-2-29",
        "dia=24-02-29",
        "dia=1969-12-31",
        "dia=10000-01-01",
        "dia=%2B024-02-29",
        "dia=2024-02-29%20",
        "dia=2024%2F02%2F29",
        "dia=",
        "dia=2024-02-29&despues_de=2000",
        "despues_de=",
    ] {
        t.trae(&format!("/v1/ventas?{mal}"))
            .await
            .falla(PEDIDO_INVALIDO, mal);
    }
    let ninguna = format!("/v1/ventas?dia={d29}&despues_de={}", id(8888));
    t.trae(&ninguna).await.falla(NO_EXISTE, "ninguna venta");
    t.cuadra().await;
}

/// Dos bodegas con los mismos identificadores que solo se distinguen en que una sabe sus costos: lo
/// que pasa en una no toca a la otra y nada delata la diferencia (CA-2, CA-8, CA-9 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn las_bodegas_gemelas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let mundo = mundo(&conexion);
    let mia = tienda(&mundo, MIA, 1).await;
    let vecina = tienda(&mundo, VECINA, 2).await;
    let choclo = (1, "Choclo inventado");
    let huevo = (2, "Huevo inventado");
    for (t, costos) in [(&mia, [Some(210), Some(40)]), (&vecina, [None, None])] {
        let de_choclo = con(datos(choclo.1, "kilo", 330), "codigo", "7750000000014");
        t.crea(1, de_choclo, Some(40_000), costos[0]).await;
        let de_huevo = con(datos(huevo.1, "unidad", 55), "codigo", "7750000000021");
        t.crea(2, de_huevo, Some(90), costos[1]).await;
    }

    let surtida = boleta(
        101,
        a_las(DIC_31, 18, 40),
        &[
            peso(choclo, 415, 330, 137),
            otro(35),
            monto(choclo, 290, 330, 879),
            unidad(huevo, 6, 55, 330),
        ],
        tarjeta(),
        [792, 0, 792],
    );
    // Más nueva y con menor identificador.
    let sin_codigo = boleta(
        100,
        a_las(DIC_31, 18, 41),
        &[otro(75)],
        efectivo(100),
        [75, 5, 70],
    );
    for t in [&mia, &vecina] {
        let quedan = [(1, 38_706, true), (2, 84, true)];
        t.vende(&t.dueno, &surtida, 201, &quedan).await;
        t.vende(&t.vendedor, &sin_codigo, 201, &[]).await;
        let faltan = conteo(2, "unidad", (84, 80), Some("se_perdio"));
        t.pone("correcciones", 301, faltan).await.es(201);
    }
    assert_eq!(mia.ganancia("2024-12-31").await, "245");
    assert_eq!(vecina.ganancia("2024-12-31").await, "0");

    // Se anulan solo en la mía. La vecina sigue igual, y después hace lo mismo.
    let quietas = vecina.foto().await;
    let que = [VUELVE, NADA, VUELVE, SE_CONTO];
    let quedan = [(1, 40_000, true), (2, 86, true)];
    let valen = [(&sin_codigo, false), (&surtida, false)];
    let anuladas = [(&sin_codigo, true), (&surtida, true)];
    let vecinos = (None, Some("hoy"));
    let dia = "2024-12-31";
    let cuando = mia.anula(&mia.vendedor, &surtida, &que, &quedan).await;
    // La hora del celular solo se guarda, aunque marque 1970 o el año 9999.
    let r = mia.pide_anular(&mia.dueno, 100, 0).await.es(201);
    assert_eq!(r["productos"], json!([]));
    let de_la_otra = r["venta"]["anulada"].clone();
    assert_eq!(r["venta"], sin_codigo.detalle(&[NADA], &de_la_otra));
    mia.dia(dia, vecinos, [0, 0, 2, 862], &anuladas).await;
    assert_eq!(vecina.foto().await, quietas, "anular en una tocó la otra");
    vecina.dia(dia, vecinos, [2, 862, 0, 0], &valen).await;
    vecina.vale(&surtida, &que).await;
    let suya = vecina
        .anula(&vecina.vendedor, &surtida, &que, &quedan)
        .await;
    let r = vecina
        .pide_anular(&vecina.dueno, 100, 253_402_300_799_999)
        .await
        .es(201);
    let su_otra = r["venta"]["anulada"].clone();
    vecina.dia(dia, vecinos, [0, 0, 2, 862], &anuladas).await;
    // Después, las dos dicen lo mismo, salvo el momento.
    mia.quedo_anulada(&surtida, &que, &cuando).await;
    vecina.quedo_anulada(&surtida, &que, &suya).await;
    mia.quedo_anulada(&sin_codigo, &[NADA], &de_la_otra).await;
    vecina.quedo_anulada(&sin_codigo, &[NADA], &su_otra).await;
    let productos = mia.trae("/v1/productos").await.es(200);
    assert_eq!(vecina.trae("/v1/productos").await.es(200), productos);
    assert_eq!(mia.anulaciones().await, ["101 vendedor 2", "100 dueno 1"]);
    assert_eq!(vecina.anulaciones().await, mia.anulaciones().await);

    // El celular que vendió no se enteró de nada y envía otra vez: sigue anulada.
    let antes = mia.foto().await;
    mia.vende(&mia.vendedor, &surtida, 200, &quedan).await;
    mia.vende(&mia.dueno, &sin_codigo, 200, &[]).await;
    let mut otra = surtida.clone();
    otra.lineas[2] = peso(choclo, 879, 330, 290);
    mia.envia(&mia.vendedor, &otra)
        .await
        .falla(YA_GUARDADA, "la anulada, con otra línea");
    mia.quedo_anulada(&surtida, &que, &cuando).await;

    // Una que solo tiene la vecina, viva y después anulada: para la mía no existe.
    let ajena = boleta(
        103,
        a_las(DIC_31, 9, 0),
        &[unidad(huevo, 2, 55, 110)],
        yape(),
        [110, 0, 110],
    );
    vecina
        .vende(&vecina.vendedor, &ajena, 201, &[(2, 84, true)])
        .await;
    for anulada in [false, true] {
        for n in [103, 999] {
            let que = format!("la {n}, anulada: {anulada}");
            for token in [&mia.dueno, &mia.vendedor] {
                mia.ver(token, n).await.falla(NO_EXISTE, &que);
                mia.pide_anular(token, n, ahora())
                    .await
                    .falla(NO_EXISTE, &que);
            }
            let despues = format!("/v1/ventas?dia={dia}&despues_de={}", id(n));
            mia.trae(&despues).await.falla(NO_EXISTE, &que);
        }
        if !anulada {
            vecina
                .anula(&vecina.dueno_en_otro, &ajena, &[VUELVE], &[(2, 86, true)])
                .await;
        }
    }

    // Lo que no se entiende, antes de mirar si la venta existe.
    for (que, cuerpo) in [
        ("sin hora", json!({})),
        ("hora vacía", json!({ "hora": null })),
        ("hora con decimales", json!({ "hora": 1.5 })),
        ("hora en texto", json!({ "hora": "1" })),
        ("antes de 1970", json!({ "hora": -1 })),
        ("año 10000", json!({ "hora": 253_402_300_800_000_i64 })),
        ("con motivo", json!({ "hora": 1, "motivo": "error" })),
        ("con la venta", json!({ "hora": 1, "venta_id": id(101) })),
        ("una lista", json!([1])),
    ] {
        for n in [101, 999] {
            let ruta = format!("/v1/ventas/{}/anulacion", id(n));
            mia.pedir(&mia.vendedor, "PUT", &ruta, cuerpo.clone())
                .await
                .falla(PEDIDO_INVALIDO, que);
        }
    }
    let ruta = "/v1/ventas/101/anulacion";
    mia.pedir(&mia.dueno, "PUT", ruta, json!({ "hora": 1 }))
        .await
        .falla(PEDIDO_INVALIDO, "un identificador que no es");
    mia.trae("/v1/ventas/101")
        .await
        .falla(PEDIDO_INVALIDO, "un identificador que no es");
    assert_eq!(mia.foto().await, antes, "algo rechazado dejó algo guardado");
    mia.cuadra().await;
    vecina.cuadra().await;
}

/// Doce ventas equivocadas que se anulan desde dos celulares a la vez, dos veces cada una, mientras
/// se vende, se recibe, se malogra y se mira la lista, con dos servidores (CA-2, CA-11 y CA-12;
/// CO-09 con anulaciones).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todos_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let otro_servidor = Tienda {
        app: servidor(&conexion),
        ..t.clone()
    };
    let servidores = [t.clone(), otro_servidor];
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let arroz = (1, "Arroz inventado");
    let azucar = (2, "Azúcar inventada");
    t.crea(1, datos(arroz.1, "unidad", 560), Some(60), Some(415))
        .await;
    t.crea(2, datos(azucar.1, "kilo", 380), Some(20_000), None)
        .await;
    let equivocadas: Vec<Boleta> = (0..12)
        .map(|i| {
            let lineas = [
                unidad(arroz, 2, 560, 1120),
                peso(azucar, 350, 380, 133),
                monto(azucar, 200, 380, 526),
            ];
            let hora = a_las(DIC_31, 10, i64::from(i));
            boleta(1000 + i, hora, &lineas, yape(), [1453, 0, 1453])
        })
        .collect();
    for venta in &equivocadas {
        t.envia(&vendedor, venta).await.es(201);
    }
    t.hay((1, 36, true)).await;
    t.hay((2, 9488, true)).await;
    let nuevas: Vec<Boleta> = (0..10)
        .map(|i| {
            let lineas = [unidad(arroz, 1, 560, 560), peso(azucar, 350, 380, 133)];
            let hora = a_las(DIC_31, 11, i64::from(i));
            boleta(1100 + i, hora, &lineas, tarjeta(), [693, 0, 693])
        })
        .collect();

    let mut todos: JoinSet<(&str, u32, u16)> = JoinSet::new();
    for vez in 0..2 {
        for (i, venta) in equivocadas.iter().enumerate() {
            let t = servidores[(i + vez) % 2].clone();
            let (n, token) = (venta.n, dueno.clone());
            todos.spawn(async move {
                let r = t.pide_anular(&token, n, ahora()).await;
                ("dueno", n, r.estado)
            });
            // Los seis primeros los anula también el vendedor desde el suyo; los demás los vuelve a
            // enviar, porque no sabe que entraron.
            let t = servidores[(i + vez + 1) % 2].clone();
            let (venta, token) = (venta.clone(), vendedor.clone());
            todos.spawn(async move {
                if i < 6 {
                    let r = t.pide_anular(&token, venta.n, ahora()).await;
                    ("vendedor", venta.n, r.estado)
                } else {
                    ("reenvío", venta.n, t.envia(&token, &venta).await.estado)
                }
            });
        }
        for (i, venta) in nuevas.iter().enumerate() {
            let (t, venta) = (servidores[(i + vez) % 2].clone(), venta.clone());
            let token = vendedor.clone();
            todos.spawn(async move { ("nueva", venta.n, t.envia(&token, &venta).await.estado) });
        }
        for n in 201..204 {
            let t = servidores[vez].clone();
            todos.spawn(async move {
                let r = t.pone("llegadas", n, llegada(1, "unidad", 7)).await;
                ("llegada", n, r.estado)
            });
        }
        // Se malogran 5: si el stock se movió mientras contaba, cuenta otra vez.
        let t = servidores[vez].clone();
        let n = if vez == 0 { 301 } else { 302 };
        todos.spawn(async move {
            for _ in 0..100 {
                let habia = t.en_catalogo(1).await["stock"].as_i64().unwrap();
                let cuenta = conteo(1, "unidad", (habia, habia - 5), Some("se_malogro"));
                let r = t.pone("correcciones", n, cuenta).await;
                if r.estado != 409 {
                    return ("malogro", n, r.estado);
                }
            }
            ("malogro", n, 409)
        });
        // La lista se lee entera en una sola foto: su suma es la de sus filas.
        let t = servidores[vez].clone();
        todos.spawn(async move {
            for _ in 0..15 {
                let hay = t.trae("/v1/ventas?dia=2024-12-31").await.es(200);
                let mut suma = [0; 4];
                for venta in hay["ventas"].as_array().unwrap() {
                    let desde = if venta["anulada"] == true { 2 } else { 0 };
                    suma[desde] += 1;
                    suma[desde + 1] += venta["total"].as_i64().unwrap();
                }
                let suma = json!({ "ventas": suma[0], "vendido": suma[1],
                                   "anuladas": suma[2], "anulado": suma[3] });
                assert_eq!(hay["suma"], suma);
            }
            ("lista", 0, 200)
        });
    }
    let mut estados: BTreeMap<(&str, u32), Vec<u16>> = BTreeMap::new();
    while let Some(listo) = todos.join_next().await {
        let (que, n, estado) = listo.unwrap();
        estados.entry((que, n)).or_default().push(estado);
    }
    for estados in estados.values_mut() {
        estados.sort_unstable();
    }
    for venta in &equivocadas {
        let del_dueno = estados.remove(&("dueno", venta.n)).unwrap();
        if let Some(del_vendedor) = estados.remove(&("vendedor", venta.n)) {
            let mut los_dos = [del_dueno, del_vendedor];
            los_dos.sort();
            assert_eq!(los_dos, [[200, 201], [409, 409]], "{}", venta.n);
        } else {
            assert_eq!(del_dueno, [200, 201], "{}", venta.n);
            let reenvio = estados.remove(&("reenvío", venta.n)).unwrap();
            assert_eq!(reenvio, [200, 200], "{}", venta.n);
        }
    }
    assert_eq!(estados.remove(&("lista", 0)).unwrap(), [200, 200]);
    assert_eq!(estados.remove(&("malogro", 301)).unwrap(), [201]);
    assert_eq!(estados.remove(&("malogro", 302)).unwrap(), [201]);
    assert_eq!(estados.len(), 13);
    for (cual, estados) in estados {
        assert_eq!(estados, [200, 201], "{cual:?}");
    }

    // 36 + 24 − 10 + 21 − 10, y 9 488 + 10 512 − 3 500.
    t.hay((1, 61, true)).await;
    t.hay((2, 16_500, true)).await;
    let mut ventas: Vec<_> = nuevas.iter().rev().map(|venta| (venta, false)).collect();
    ventas.extend(equivocadas.iter().rev().map(|venta| (venta, true)));
    let suma = [10, 6930, 12, 17_436];
    t.dia("2024-12-31", (None, Some("hoy")), suma, &ventas)
        .await;
    assert_eq!(t.anulaciones().await.len(), 12);

    // Solo se avisa del arroz que se malogró entre esa venta y su anulación.
    let contados = format!(
        "SELECT (EXISTS (SELECT FROM movimientos_stock c
                          WHERE c.bodega_id = a.bodega_id AND c.motivo = 'se_malogro'
                            AND c.version < a.version))::text
           FROM anulaciones a WHERE bodega_id = '{}' ORDER BY venta_id",
        t.bodega
    );
    let contados = filas(&t.admin, contados).await;
    for (venta, contado) in equivocadas.iter().zip(contados) {
        let hay = t.ver(&dueno, venta.n).await.es(200);
        let del_arroz = if contado == "true" { SE_CONTO } else { VUELVE };
        let espera = venta.detalle(&[del_arroz, VUELVE, VUELVE], &hay["anulada"]);
        assert_eq!(hay, espera);
    }
    t.cuadra().await;
}

/// El día que se actualiza el servidor: ventas que guardó la 008, una de 200 líneas, se anulan
/// después de un conteo y un cambio de forma que también son de antes (CA-3, CA-12 y CA-14).
#[sqlx::test(migrations = false)]
async fn lo_vendido_antes_de_actualizar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let mundo = mundo(&conexion);
    MIGRADOR.run_to(7, &mundo.1).await.unwrap();
    prestar_las_columnas_de_la_017(&mundo.1).await;
    prestar_las_columnas_de_la_022(&mundo.1).await;
    prestar_las_columnas_de_la_023(&mundo.1).await;
    let t = tienda(&mundo, MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let harina = (1, "Harina inventada");
    let fideo = (2, "Fideo inventado");
    let avena = (3, "Avena inventada");
    t.crea(1, datos(harina.1, "kilo", 420), Some(50_000), Some(300))
        .await;
    t.crea(2, datos(fideo.1, "unidad", 290), Some(100), None)
        .await;
    t.crea(3, datos(avena.1, "unidad", 610), None, None).await;

    // Cien bolsitas de 125 g a S/ 0.53, 60 fideos y 40 cositas de S/ 0.07.
    let tipo = |i: usize| match i % 10 {
        0..=4 => (peso(harina, 125, 420, 53), VUELVE),
        5..=7 => (unidad(fideo, 1, 290, 290), SE_CONTO),
        _ => (otro(7), NADA),
    };
    let (lineas, que): (Vec<Linea>, Vec<&str>) = (0..200).map(tipo).unzip();
    let hora = |horas| a_las(FEB_29, horas, 0);
    let grande = boleta(101, hora(9), &lineas, tarjeta(), [22_980, 0, 22_980]);
    // Como las guardó la 008, a mano: el kilo costaba S/ 3.00, y 125 g son 37.5 céntimos.
    let quedo = |i: usize| match i % 10 {
        0..=4 => (Some(125), 53, Some(38)),
        5..=7 => (Some(1), 290, None),
        _ => (None, 7, None),
    };
    let quedo: Vec<_> = (0..200).map(quedo).collect();
    t.vendio("vendedor", &grande, &quedo, "{}").await;
    let ocho = boleta(
        102,
        hora(10),
        &[unidad(avena, 8, 610, 4880)],
        efectivo(5000),
        [4880, 0, 4880],
    );
    t.vendio("vendedor", &ocho, &[(Some(8), 4880, None)], "{}")
        .await;
    let mixta = boleta(
        103,
        hora(11),
        &[peso(harina, 1010, 420, 424), unidad(avena, 3, 610, 1830)],
        efectivo(2300),
        [2254, 4, 2250],
    );
    let quedo = [(Some(1010), 424, Some(303)), (Some(3), 1830, None)];
    t.vendio("dueno", &mixta, &quedo, "{}").await;
    let a_granel = con(datos(avena.1, "kilo", 900), "edicion", 1);
    t.pone("productos", 3, a_granel).await.es(200);
    t.pone(
        "correcciones",
        301,
        conteo(2, "unidad", (40, 38), Some("conteo")),
    )
    .await
    .es(201);
    let tarde = boleta(
        104,
        hora(12),
        &[unidad(avena, 2, 610, 1220)],
        yape(),
        [1220, 0, 1220],
    );
    t.vendio(
        "vendedor",
        &tarde,
        &[(Some(2), 1220, None)],
        "{forma_cambiada}",
    )
    .await;

    quitar_las_columnas_de_la_023(&t.admin).await;
    let antes = t.foto().await;
    quitar_las_columnas_de_la_017(&t.admin).await;
    quitar_las_columnas_de_la_022(&t.admin).await;
    MIGRADOR.run(&t.admin).await.unwrap();
    let antes = con_lo_de_la_014(antes);
    let quedo = sin_lo_de_la_023(ordenada(t.foto().await));
    assert_eq!(quedo, antes, "migrar cambió una fila");
    t.vende(&vendedor, &ocho, 200, &[(3, 0, false)]).await;
    let vecinos = (None, Some("hoy"));
    let valen = [&tarde, &mixta, &ocho, &grande].map(|venta| (venta, false));
    t.dia("2024-02-29", vecinos, [4, 31_330, 0, 0], &valen)
        .await;

    let quedan = [(1, 48_990, true), (2, 98, true)];
    t.anula(&dueno, &grande, &que, &quedan).await;
    let de_ocho = t.anula(&vendedor, &ocho, &[NO], &[(3, 0, false)]).await;
    let quedan = [(1, 50_000, true), (3, 0, false)];
    t.anula(&vendedor, &mixta, &[VUELVE, NO], &quedan).await;
    // La app de antes la envía otra vez, y la avena vuelve a ir por unidad: no vuelve ninguna.
    t.vende(&vendedor, &ocho, 200, &[(3, 0, false)]).await;
    let en_bolsa = con(datos(avena.1, "unidad", 610), "edicion", 2);
    t.pone("productos", 3, en_bolsa).await.es(200);
    t.vende(&vendedor, &ocho, 200, &[(3, 0, false)]).await;
    t.quedo_anulada(&ocho, &[NO], &de_ocho).await;
    t.vale(&tarde, &[NO]).await;

    let quedan = [
        (&tarde, false),
        (&mixta, true),
        (&ocho, true),
        (&grande, true),
    ];
    t.dia("2024-02-29", vecinos, [1, 1220, 3, 30_110], &quedan)
        .await;
    let devueltas = "SELECT count(*) || ' en ' || count(DISTINCT version)
                       FROM movimientos_stock WHERE tipo = 'anulacion'";
    let devueltas = filas(&t.admin, devueltas.to_owned()).await;
    assert_eq!(devueltas, ["161 en 2"], "100 + 60 y 1");
    t.cuadra().await;
}
