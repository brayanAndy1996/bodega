//! Escenarios de la spec 008: cada uno junta varios criterios, como en un día real.
//!
//! De `comun/` usa `Prueba`, que al terminar comprueba que el stock y las ventas cuadran. Todos
//! los datos son inventados y los montos esperados están calculados a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use comun::{
    Prueba, con_la_columna_de_la_009, con_la_columna_de_la_010, con_las_columnas_de_la_014,
    prestar_las_columnas_de_la_017, prestar_las_columnas_de_la_022, prestar_las_columnas_de_la_023,
    quitar_las_columnas_de_la_017, quitar_las_columnas_de_la_022, quitar_las_columnas_de_la_023,
    sin_las_columnas_de_la_022, sin_las_columnas_de_la_023,
};
use datos::{Base, MIGRADOR};
use secrecy::SecretString;
use serde_json::{Value, json};
use servidor::Ajustes;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Row};
use tokio::task::JoinSet;
use tower::ServiceExt;

const MIA: &str = "0b0de8a0-0000-4000-8000-0000000008a1";
const VECINA: &str = "0b0de8a0-0000-4000-8000-0000000008b2";

/// Lo que nunca puede salir fuera de `/v1/dueno/`, ni en un error.
const DE_COSTOS: [&str; 4] = ["costo", "pagado", "proveedor", "ganancia"];

// --- Montaje ---

/// Una bodega con su dueño y su vendedor.
#[derive(Clone)]
struct Tienda {
    app: Router,
    admin: PgPool,
    bodega: &'static str,
    dueno: String,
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

    /// Un error, por su código. `que` dice en qué caso.
    #[track_caller]
    fn falla(self, estado: u16, codigo: &str, que: &str) {
        assert_eq!(self.estado, estado, "{que}: {}", self.cuerpo);
        assert_eq!(self.cuerpo["codigo"], codigo, "{que}: {}", self.cuerpo);
    }
}

/// Lo que importa de un producto que se vendió: su número, stock y si está contado.
type Quedan = (u32, i64, bool);

/// Una venta como debe quedar: número, la venta, sus líneas y su ganancia.
type Queda<'a> = (u32, &'a str, &'a [&'a str], &'a str);

/// Un identificador de los que crea el celular.
fn id(n: u32) -> String {
    format!("8e8e8e08-0000-4000-8000-{n:012}")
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

fn conteo(n: u32, habia: i64, hay: i64, motivo: &str) -> Value {
    json!({
        "producto_id": id(n), "se_vende_por": "kilo", "habia": habia, "hay": hay, "motivo": motivo,
    })
}

fn con(mut cuerpo: Value, campo: &str, valor: impl Into<Value>) -> Value {
    cuerpo[campo] = valor.into();
    cuerpo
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

/// El servidor y una conexión que lo ve todo.
fn mundo(conexion: &PgConnectOptions) -> (Router, PgPool) {
    let grupo = |rol: &str, maximo| {
        PgPoolOptions::new()
            .max_connections(maximo)
            .connect_lazy_with(conexion.clone().username(rol))
    };
    let base = Base::desde_grupos(grupo("mb_tienda", 8), grupo("mb_plataforma", 4));
    let ajustes = Ajustes {
        clave_pin: SecretString::from("clave-inventada-para-los-escenarios"),
        proxy: None,
        nombres: None,
        archivos: comun::fotos::Disco::nuevo(),
        contacto: None,
    };
    let admin = PgPoolOptions::new()
        .max_connections(3)
        .connect_lazy_with(conexion.clone());
    (servidor::rutas(base, ajustes).unwrap(), admin)
}

/// `n` distingue los celulares y las sesiones de cada bodega.
async fn tienda((app, admin): &(Router, PgPool), bodega: &'static str, n: u32) -> Tienda {
    let token = |rol: u32| format!("{:064x}", n * 10 + rol);
    let (dueno, vendedor) = (token(1), token(2));
    let mut orden = format!(
        "INSERT INTO bodegas (id, nombre, creada_en)
                 VALUES ('{bodega}', 'Inventada', now() - interval '40 days');"
    );
    for (rol, token, k) in [("dueno", &dueno, 1), ("vendedor", &vendedor, 2)] {
        orden += &format!(
            "WITH u AS (INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
                        VALUES ('{bodega}', '9005580{n}{k}', '{rol}', 'inventado') RETURNING id)
             INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en)
             SELECT b.id, u.id, gen_random_uuid(), sha256('{token}'), b.creada_en
                   FROM u JOIN bodegas b ON b.id = '{bodega}';"
        );
    }
    sql(admin, orden).await;
    Tienda {
        app: app.clone(),
        admin: admin.clone(),
        bodega,
        dueno,
        vendedor,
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
        if !ruta.starts_with("/v1/dueno/") {
            let texto = cuerpo.to_string();
            for palabra in DE_COSTOS {
                assert!(!texto.contains(palabra), "{metodo} {ruta}: {texto}");
            }
        }
        Respuesta { estado, cuerpo }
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

    /// Una venta nueva que entra: qué cobra y cómo quedan sus productos.
    async fn vende(&self, token: &str, n: u32, cuerpo: &Value, total: i64, quedan: &[Quedan]) {
        let ruta = format!("/v1/ventas/{}", id(n));
        let r = self.pedir(token, "PUT", &ruta, cuerpo.clone()).await;
        responde(&r.es(201), n, total, quedan);
    }

    /// La misma venta otra vez, 7 minutos después y desde el otro celular: no mueve nada.
    async fn repite(&self, n: u32, cuerpo: &Value, total: i64, quedan: &[Quedan]) {
        let antes = self.foto().await;
        let reloj = cuerpo["reloj"].as_i64().unwrap() + 7 * 60_000;
        let ruta = format!("/v1/ventas/{}", id(n));
        let cuerpo = con(cuerpo.clone(), "reloj", reloj);
        let r = self.pedir(&self.dueno, "PUT", &ruta, cuerpo).await;
        assert_eq!(self.foto().await, antes, "repetir {n} movió algo");
        responde(&r.es(200), n, total, quedan);
    }

    /// Una venta que no entra ni deja nada guardado.
    async fn no_entra(&self, n: u32, cuerpo: Value, estado: u16, codigo: &str, que: &str) {
        let antes = self.foto().await;
        self.pone("ventas", n, cuerpo)
            .await
            .falla(estado, codigo, que);
        assert_eq!(self.foto().await, antes, "«{que}» dejó algo guardado");
    }

    /// La venta como quedó: `quién medio exacto-redondeo=total declarado pagó [marcas]`; sus líneas,
    /// `producto modo cantidad×precio(catálogo)=importe costo`, con `quieta` si no movió el stock de
    /// su producto; y la ganancia con la cuenta de `valores.md`, `-` si no se sabe ningún costo.
    async fn quedaron(&self, ventas: &[Queda<'_>]) {
        for &(n, venta, lineas, ganancia) in ventas {
            let de = format!("bodega_id = '{}'", self.bodega);
            let consulta = format!(
                "SELECT concat_ws(' ', u.rol, v.medio,
                                  v.monto_exacto || '-' || v.redondeo || '=' || v.total,
                                  v.total_declarado, coalesce(v.paga_con::text, '-'),
                                  '[' || (SELECT coalesce(string_agg(m, ' ' ORDER BY m), '')
                                            FROM unnest(v.marcas) m) || ']')
                   FROM ventas v JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
                  WHERE v.{de} AND v.id = '{}'",
                id(n)
            );
            assert_eq!(
                filas(&self.admin, consulta).await,
                [venta],
                "la venta {n} quedó así"
            );
            let consulta = format!(
                "SELECT concat_ws(' ', coalesce(right(producto_id::text, 2)::int::text, '-'), modo,
                                  coalesce(cantidad::text, '-') || 'x' || coalesce(precio::text, '-')
                                      || '(' || coalesce(precio_catalogo::text, '-') || ')='
                                      || importe,
                                  coalesce(costo::text, '-'),
                                  CASE WHEN movimiento_id IS NULL AND modo <> 'otro'
                                       THEN 'quieta' END)
                   FROM venta_lineas WHERE {de} AND venta_id = '{}' ORDER BY numero",
                id(n)
            );
            assert_eq!(
                filas(&self.admin, consulta).await,
                lineas,
                "las líneas de {n} quedaron así"
            );
            assert_eq!(self.ganancia(n).await, ganancia, "la ganancia de {n}");
        }
    }

    async fn ganancia(&self, n: u32) -> String {
        let consulta = format!(
            "SELECT coalesce((sum(l.importe - l.costo) - v.redondeo)::text, '-')
               FROM ventas v JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
              WHERE v.bodega_id = '{}' AND v.id = '{}' GROUP BY v.redondeo",
            self.bodega,
            id(n)
        );
        filas(&self.admin, consulta).await.concat()
    }

    /// Todo lo guardado de esta bodega, sin las sesiones.
    async fn foto(&self) -> Vec<String> {
        let mut consulta = format!(
            "SELECT 'bodegas ' || t::text FROM bodegas t WHERE id = '{}'",
            self.bodega
        );
        for tabla in [
            "productos",
            "movimientos_stock",
            "costos",
            "compras",
            "bitacora",
            "ventas",
            "venta_lineas",
        ] {
            consulta += &format!(
                " UNION ALL SELECT '{tabla} ' || t::text FROM {tabla} t WHERE bodega_id = '{}'",
                self.bodega
            );
        }
        filas(&self.admin, consulta + " ORDER BY 1").await
    }

    /// El libro de un producto: `quién tipo:motivo forma cambio`, en orden. Lo de una misma venta va
    /// de más a menos: su orden no está en el contrato.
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

    /// «Siempre cuadra»: el stock es la suma de su libro y la otra forma suma 0; cada venta tiene sus
    /// líneas completas, con su importe, sus gramos y su costo sacados aparte; cada línea movió lo
    /// suyo, y las marcas salen de las columnas.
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
             SELECT 'venta ' || right(v.id::text, 4) || ' ' || v.marcas::text
               FROM ventas v, LATERAL (
                    SELECT count(*) AS n, min(l.numero) AS desde, max(l.numero) AS hasta,
                           sum(l.importe) AS suma,
                           bool_or(l.modo <> 'otro' AND l.movimiento_id IS NULL) AS quieta,
                           coalesce(bool_or(l.precio <> l.precio_catalogo), false) AS otro
                      FROM venta_lineas l
                     WHERE l.bodega_id = v.bodega_id AND l.venta_id = v.id) l
              WHERE v.bodega_id = '{bodega}'
                AND (l.n = 0 OR l.desde <> 1 OR l.hasta <> l.n OR l.suma <> v.monto_exacto
                     OR l.quieta <> ('forma_cambiada' = ANY (v.marcas))
                     OR l.otro <> ('precio_distinto' = ANY (v.marcas))
                     OR (v.total <> v.total_declarado) <> ('total_distinto' = ANY (v.marcas)))
             UNION ALL
             SELECT 'línea ' || l.numero || ' de ' || right(l.venta_id::text, 4) || ' '
                    || concat_ws(' ', l.modo, l.nombre, l.cantidad, l.precio, l.importe, l.costo)
               FROM venta_lineas l
               JOIN ventas v ON v.bodega_id = l.bodega_id AND v.id = l.venta_id
               LEFT JOIN movimientos_stock m
                 ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
               LEFT JOIN LATERAL (
                    SELECT round(l.cantidad::numeric * c.pagado / c.cantidad) AS costo
                      FROM costos c
                     WHERE c.bodega_id = l.bodega_id AND c.producto_id = l.producto_id
                       AND c.por_kilo = (l.modo <> 'unidad') AND c.version < v.version
                     ORDER BY c.version DESC LIMIT 1) c ON true
              WHERE l.bodega_id = '{bodega}'
                AND NOT coalesce(CASE l.modo
                    WHEN 'otro' THEN l.nombre = 'Otro monto'
                         AND num_nonnulls(l.producto_id, l.cantidad, l.precio, l.precio_catalogo,
                                          l.costo, l.movimiento_id) = 0
                    ELSE l.costo IS NOT DISTINCT FROM c.costo
                         AND (l.movimiento_id IS NULL) = (l.precio_catalogo IS NULL)
                         AND (l.movimiento_id IS NULL
                              OR (m.tipo, m.producto_id, m.por_kilo, m.cambio, m.version,
                                  m.usuario_id)
                                 = ('venta', l.producto_id, l.modo <> 'unidad', -l.cantidad,
                                    v.version, v.usuario_id))
                         AND CASE l.modo
                             WHEN 'unidad' THEN l.importe = l.cantidad * l.precio
                             WHEN 'peso' THEN
                                 l.importe = round(l.cantidad::numeric * l.precio / 1000)
                             ELSE l.cantidad =
                                 greatest(1, round(l.importe::numeric * 1000 / l.precio)) END
                    END, false)
             UNION ALL
             SELECT 'movimiento de ninguna venta ' || m.cambio FROM movimientos_stock m
              WHERE m.bodega_id = '{bodega}' AND m.tipo = 'venta'
                AND NOT EXISTS (SELECT FROM venta_lineas l
                                 WHERE l.bodega_id = m.bodega_id AND l.movimiento_id = m.id)"
        );
        assert_eq!(filas(&self.admin, consulta).await, [""; 0], "no cuadra");
    }
}

/// Milisegundos desde 1970.
fn ahora() -> i64 {
    let desde = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(desde.as_millis()).unwrap()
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

/// Lo que envía un celular con la hora bien.
fn venta(lineas: &[Value], pago: Value, total: i64) -> Value {
    let hora = ahora() - 45_000;
    json!({ "lineas": lineas, "pago": pago, "total": total, "hora": hora, "reloj": hora + 45_000 })
}

/// La respuesta de vender lleva tres campos: esa venta, ese total y esos productos en ese orden.
#[track_caller]
fn responde(cuerpo: &Value, n: u32, total: i64, productos: &[Quedan]) {
    assert_eq!(cuerpo.as_object().unwrap().len(), 3, "{cuerpo}");
    assert_eq!(
        (&cuerpo["id"], &cuerpo["total"]),
        (&json!(id(n)), &json!(total))
    );
    let hay: Vec<(Value, Value, Value)> = cuerpo["productos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["id"].clone(), p["stock"].clone(), p["contado"].clone()))
        .collect();
    let esperados: Vec<(Value, Value, Value)> = productos
        .iter()
        .map(|&(n, stock, contado)| (json!(id(n)), json!(stock), json!(contado)))
        .collect();
    assert_eq!(hay, esperados, "la venta {n}");
}

// --- Escenarios ---

/// CO-01 a CO-04 encadenados en una semana: se vende antes de contar, llega mercadería a un precio
/// que no se divide exacto, se corrige, cambia el precio del kilo y se vende más de lo que hay
/// (CA-2, 3, 4, 6 y 9; CO-05, CO-08 y CO-09 por kilo).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_semana_de_la_yuca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let yuca = datos("Yuca inventada", "kilo", 290);
    t.crea(1, yuca, None, None).await;
    let jamonada = datos("Jamonada inventada", "kilo", 2650);
    t.crea(2, jamonada, Some(1800), Some(1980)).await;
    let leche = datos("Leche inventada", "unidad", 460);
    t.crea(3, leche, Some(15), Some(385)).await;
    t.crea(4, datos("Pan inventado", "unidad", 25), None, None)
        .await;

    // S/ 1.80 de yuca son 620.69 g. S/ 4.50 de jamonada son 169.81 g, que pesados darían S/ 4.51.
    let lunes = [
        unidad(3, 2, 460),
        monto(1, 180, 290),
        unidad(4, 7, 25),
        monto(2, 450, 2650),
    ];
    let lunes = venta(&lunes, efectivo(2000), 1720);
    let quedan = [
        (3, 13, true),
        (1, -621, false),
        (4, -7, false),
        (2, 1630, true),
    ];
    t.vende(&vendedor, 101, &lunes, 1720, &quedan).await;
    t.repite(101, &lunes, 1720, &quedan).await;

    // Nadie había contado la yuca: al llegar 12.5 kilos hay 12.5 kilos.
    let entrega = compra(1, "kilo", 12_500, 2130);
    let r = t.pone_dueno("llegadas", 201, entrega).await.es(201);
    assert_eq!(r["producto"]["stock"], 12_500);

    // Dos pesadas iguales de 304.5 céntimos: 305 cada una. Juntas serían 609 y cobrarían 6.00.
    let dos = [peso(1, 1050, 290), peso(1, 1050, 290)];
    let martes = venta(&dos, efectivo(1000), 610);
    t.vende(&dueno, 102, &martes, 610, &[(1, 10_400, true)])
        .await;
    t.pone("correcciones", 301, conteo(1, 10_400, 9800, "se_malogro"))
        .await
        .es(201);

    // Llega más barata y sube el precio. Lo que ya estaba pesado se cobra como se dijo, dos veces:
    // con Yape, y en efectivo.
    let mut entrega = compra(1, "kilo", 8000, 1250);
    entrega["llegada"]["precio"] = 310.into();
    let r = t.pone_dueno("llegadas", 202, entrega).await.es(201);
    assert_eq!(r["producto"]["stock"], 17_800);
    let lineas = [peso(1, 823, 290), monto(2, 370, 2650)];
    let con_yape = venta(&lineas, yape(), 609);
    t.vende(
        &vendedor,
        103,
        &con_yape,
        609,
        &[(1, 16_977, true), (2, 1490, true)],
    )
    .await;
    let contado = venta(&lineas, efectivo(600), 600);
    let quedan = [(1, 16_154, true), (2, 1350, true)];
    t.vende(&vendedor, 104, &contado, 600, &quedan).await;

    // Se lleva más jamonada de la que hay, y después llega.
    let fiesta = venta(&[monto(2, 4100, 2650)], tarjeta(), 4100);
    t.vende(&vendedor, 105, &fiesta, 4100, &[(2, -197, true)])
        .await;
    t.cuadra().await;
    let r = t
        .pone_dueno("llegadas", 203, compra(2, "kilo", 2400, 4999))
        .await
        .es(201);
    assert_eq!(r["producto"]["stock"], 2203);
    let sabado = venta(&[peso(2, 330, 2650)], yape(), 875);
    t.vende(&vendedor, 106, &sabado, 875, &[(2, 1873, true)])
        .await;

    // Quien contó antes de esa pesada no la borra.
    let antes = t.foto().await;
    let atrasado = conteo(2, 2203, 2150, "conteo");
    t.pone("correcciones", 302, atrasado)
        .await
        .falla(409, "stock_cambiado", "conteo atrasado");
    assert_eq!(t.foto().await, antes);
    t.pone("correcciones", 302, conteo(2, 1873, 1900, "conteo"))
        .await
        .es(201);

    // Vuelve la señal y se repite la semana entera.
    let quedan = [
        (3, 13, true),
        (1, 16_154, true),
        (4, -7, false),
        (2, 1900, true),
    ];
    t.repite(101, &lunes, 1720, &quedan).await;
    t.repite(102, &martes, 610, &[quedan[1]]).await;
    t.repite(103, &con_yape, 609, &[quedan[1], quedan[3]]).await;
    t.repite(104, &contado, 600, &[quedan[1], quedan[3]]).await;
    t.repite(105, &fiesta, 4100, &[quedan[3]]).await;
    t.repite(106, &sabado, 875, &[quedan[3]]).await;

    // El costo es el de cuando llegó cada venta; las compras de después no lo cambian.
    let de_yuca = "1 peso 823x290(310)=239 129";
    let de_jamonada = "2 monto 140x2650(2650)=370 277";
    t.quedaron(&[
        (
            101,
            "vendedor efectivo 1725-5=1720 1720 2000 []",
            &[
                "3 unidad 2x460(460)=920 770",
                "1 monto 621x290(290)=180 -",
                "4 unidad 7x25(25)=175 -",
                "2 monto 170x2650(2650)=450 337",
            ],
            "258",
        ),
        (
            102,
            "dueno efectivo 610-0=610 610 1000 []",
            &["1 peso 1050x290(290)=305 179"; 2],
            "252",
        ),
        (
            103,
            "vendedor yape_plin 609-0=609 609 - [precio_distinto]",
            &[de_yuca, de_jamonada],
            "203",
        ),
        (
            104,
            "vendedor efectivo 609-9=600 600 600 [precio_distinto]",
            &[de_yuca, de_jamonada],
            "194",
        ),
        (
            105,
            "vendedor tarjeta 4100-0=4100 4100 - []",
            &["2 monto 1547x2650(2650)=4100 3063"],
            "1037",
        ),
        (
            106,
            "vendedor yape_plin 875-0=875 875 - []",
            &["2 peso 330x2650(2650)=875 687"],
            "188",
        ),
    ])
    .await;
    assert_eq!(
        t.libro(1).await,
        [
            "vendedor venta kilo -621",
            "dueno correccion:al_recibir kilo 621",
            "dueno llegada kilo 12500",
            "dueno venta kilo -1050",
            "dueno venta kilo -1050",
            "vendedor correccion:se_malogro kilo -600",
            "dueno llegada kilo 8000",
            "vendedor venta kilo -823",
            "vendedor venta kilo -823",
        ]
    );
    t.cuadra().await;
}

/// Un producto pasa de kilo a unidad y vuelve, con pesadas y unidades suyas en camino, solas y
/// juntas en una misma venta (CA-4, 6, 8 y 9).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_mortadela_pasa_a_paquete_y_vuelve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let vendedor = t.vendedor.clone();
    let mortadela = |forma, precio| datos("Mortadela inventada", forma, precio);
    t.crea(1, mortadela("kilo", 1890), Some(4300), Some(1345))
        .await;
    let aceituna = |forma, precio| datos("Aceituna inventada", forma, precio);
    t.crea(2, aceituna("kilo", 1640), None, None).await;
    t.crea(3, datos("Galleta inventada", "unidad", 120), Some(10), None)
        .await;
    let pesada = venta(&[peso(1, 260, 1890)], efectivo(500), 490);
    t.vende(&vendedor, 101, &pesada, 490, &[(1, 4040, true)])
        .await;

    // Ahora viene en paquetes, al mismo número que costaba el kilo. La aceituna, en frascos.
    let en_paquete = con(mortadela("unidad", 1890), "edicion", 1);
    let en_paquete = json!({ "datos": en_paquete, "costo": 1400 });
    t.pone_dueno("productos", 1, en_paquete).await.es(200);
    t.pone_dueno("llegadas", 201, compra(1, "unidad", 6, 8250))
        .await
        .es(201);
    let en_frasco = con(aceituna("unidad", 900), "edicion", 1);
    let en_frasco = t.pone("productos", 2, en_frasco).await.es(200);

    // Una venta con las dos formas: solo mueve lo que coincide. El precio de un kilo no se compara
    // con el de un paquete, y cada línea lleva el costo de la forma en que se vendió.
    let mezclada = [
        peso(1, 415, 1890),
        unidad(3, 2, 120),
        monto(1, 600, 1890),
        unidad(1, 1, 1890),
        otro(75),
    ];
    let mezclada = venta(&mezclada, efectivo(4000), 3580);
    t.vende(
        &vendedor,
        102,
        &mezclada,
        3580,
        &[(1, 5, true), (3, 8, true)],
    )
    .await;
    let sola = venta(&[otro(30), peso(2, 125, 1640)], yape(), 235);
    let r = t.pone("ventas", 103, sola.clone()).await.es(201);
    responde(&r, 103, 235, &[(2, 0, false)]);
    assert_eq!(r["productos"][0], en_frasco, "la aceituna no cambió");
    t.cuadra().await;

    // Vuelve a kilo, más caro. Una pesada de antes llega recién: mueve, y no se marca por la forma.
    let a_granel = con(mortadela("kilo", 1950), "edicion", 2);
    let r = t.pone("productos", 1, a_granel).await.es(200);
    assert_eq!((&r["stock"], &r["contado"]), (&json!(0), &json!(false)));
    let tardia = venta(&[peso(1, 505, 1890)], yape(), 954);
    let tardia = con(tardia, "hora", ahora() - 6 * 3_600_000);
    t.vende(&vendedor, 104, &tardia, 954, &[(1, -505, false)])
        .await;
    t.repite(102, &mezclada, 3580, &[(1, -505, false), (3, 8, true)])
        .await;

    // Ahora es el paquete el que no coincide.
    let al_reves = [unidad(1, 2, 1890), monto(1, 250, 1950)];
    let al_reves = venta(&al_reves, tarjeta(), 4030);
    t.vende(&vendedor, 105, &al_reves, 4030, &[(1, -633, false)])
        .await;
    let r = t
        .pone_dueno("llegadas", 202, compra(1, "kilo", 5200, 7010))
        .await
        .es(201);
    assert_eq!(r["producto"]["stock"], 5200);
    // Otra de antes, esta por monto: a S/ 18.90 el kilo le tocan 93 g, no 90.
    let ultima = venta(&[monto(1, 176, 1890), otro(60)], efectivo(230), 230);
    t.vende(&vendedor, 106, &ultima, 230, &[(1, 5107, true)])
        .await;

    let queda = (1, 5107, true);
    t.repite(101, &pesada, 490, &[queda]).await;
    t.repite(102, &mezclada, 3580, &[queda, (3, 8, true)]).await;
    t.repite(103, &sola, 235, &[(2, 0, false)]).await;
    t.repite(104, &tardia, 954, &[queda]).await;
    t.repite(105, &al_reves, 4030, &[queda]).await;
    t.repite(106, &ultima, 230, &[queda]).await;
    t.quedaron(&[
        (
            101,
            "vendedor efectivo 491-1=490 490 500 []",
            &["1 peso 260x1890(1890)=491 350"],
            "140",
        ),
        (
            102,
            "vendedor efectivo 3589-9=3580 3580 4000 [forma_cambiada]",
            &[
                "1 peso 415x1890(-)=784 558 quieta",
                "3 unidad 2x120(120)=240 -",
                "1 monto 317x1890(-)=600 426 quieta",
                "1 unidad 1x1890(1890)=1890 1375",
                "- otro -x-(-)=75 -",
            ],
            "906",
        ),
        (
            103,
            "vendedor yape_plin 235-0=235 235 - [forma_cambiada]",
            &["- otro -x-(-)=30 -", "2 peso 125x1640(-)=205 - quieta"],
            "-",
        ),
        (
            104,
            "vendedor yape_plin 954-0=954 954 - [precio_distinto]",
            &["1 peso 505x1890(1950)=954 679"],
            "275",
        ),
        (
            105,
            "vendedor tarjeta 4030-0=4030 4030 - [forma_cambiada]",
            &[
                "1 unidad 2x1890(-)=3780 2750 quieta",
                "1 monto 128x1950(1950)=250 172",
            ],
            "1108",
        ),
        (
            106,
            "vendedor efectivo 236-6=230 230 230 [precio_distinto]",
            &["1 monto 93x1890(1950)=176 125", "- otro -x-(-)=60 -"],
            "45",
        ),
    ])
    .await;
    assert_eq!(
        t.libro(1).await,
        [
            "dueno correccion:al_crear kilo 4300",
            "vendedor venta kilo -260",
            "dueno correccion:cambio_de_forma kilo -4040",
            "dueno llegada unidad 6",
            "vendedor venta unidad -1",
            "vendedor correccion:cambio_de_forma unidad -5",
            "vendedor venta kilo -505",
            "vendedor venta kilo -128",
            "dueno correccion:al_recibir kilo 633",
            "dueno llegada kilo 5200",
            "vendedor venta kilo -93",
        ]
    );
    t.cuadra().await;
}

/// «Otro monto» al principio, en medio y al final de una venta con todo lo demás; lo que después se
/// intenta con ese identificador sin que cambie ningún total, y lo que no puede ser una venta
/// (CA-4 a CA-7, 9 y 11).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_cuenta_con_cosas_sin_codigo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let mundo = mundo(&conexion);
    let t = tienda(&mundo, MIA, 1).await;
    let vecina = tienda(&mundo, VECINA, 2).await;
    let de_la_vecina = datos("Olluco inventado", "kilo", 240);
    vecina.crea(9, de_la_vecina, Some(5000), None).await;
    let vendedor = t.vendedor.clone();
    t.crea(1, datos("Camote inventado", "kilo", 240), None, None)
        .await;
    t.pone_dueno("llegadas", 201, compra(1, "kilo", 7000, 1033))
        .await
        .es(201);
    // Del ajo solo se sabe lo que costaba cada cabeza: eso no dice lo que cuesta pesado.
    t.crea(2, datos("Ajo inventado", "unidad", 80), None, Some(50))
        .await;
    let ajo = con(datos("Ajo inventado", "kilo", 1380), "edicion", 1);
    t.pone("productos", 2, ajo).await.es(200);
    t.crea(
        3,
        datos("Huevo inventado", "unidad", 55),
        Some(30),
        Some(40),
    )
    .await;

    // S/ 3.20 de camote y 1 333 g de camote dan los mismos números.
    let lineas = [
        otro(135),
        monto(1, 320, 240),
        otro(45),
        unidad(3, 4, 55),
        peso(2, 40, 1380),
        peso(1, 1333, 240),
        otro(139),
    ];
    let buena = venta(&lineas, efectivo(1500), 1230);
    let quedan = [(1, 4334, true), (3, 26, true), (2, -40, false)];
    t.vende(&vendedor, 101, &buena, 1230, &quedan).await;
    t.repite(101, &buena, 1230, &quedan).await;
    t.cuadra().await;

    // Con ese identificador, cualquier otra cosa es otra venta. Casi todas cobrarían lo mismo.
    let cambiada = |cambios: &[(usize, Value)]| {
        let mut otra = buena.clone();
        for (lugar, linea) in cambios {
            otra["lineas"][*lugar] = linea.clone();
        }
        otra
    };
    let mut juntas = buena.clone();
    juntas["lineas"].as_array_mut().unwrap().remove(2);
    juntas["lineas"][0] = otro(180);
    for (que, otra) in [
        (
            "por peso lo que era por monto",
            cambiada(&[(1, peso(1, 1333, 240))]),
        ),
        (
            "por monto lo que era por peso",
            cambiada(&[(5, monto(1, 320, 240))]),
        ),
        (
            "un gramo menos, el mismo importe",
            cambiada(&[(5, peso(1, 1332, 240))]),
        ),
        (
            "el kilo a un céntimo más, el mismo importe",
            cambiada(&[(4, peso(2, 40, 1381))]),
        ),
        ("«Otro monto» en lugar del ajo", cambiada(&[(4, otro(55))])),
        (
            "«Otro monto» en lugar de los huevos",
            cambiada(&[(3, otro(220))]),
        ),
        (
            "los de «Otro monto» cambiados de lugar",
            cambiada(&[(0, otro(139)), (6, otro(135))]),
        ),
        ("dos de «Otro monto» juntos", juntas),
    ] {
        t.no_entra(101, otra, 409, "venta_ya_guardada", que).await;
    }

    // Lo que no puede ser, entre líneas buenas: no entra ni una parte.
    let entre = |mala: Value| {
        venta(
            &[otro(90), unidad(3, 1, 55), mala, peso(1, 500, 240)],
            yape(),
            1,
        )
    };
    let sin_producto = con(peso(1, 500, 240), "producto_id", Value::Null);
    for (que, mala, estado, codigo) in [
        ("0 g", peso(1, 0, 240), 422, "venta_invalida"),
        ("−7 g", peso(1, -7, 240), 422, "venta_invalida"),
        (
            "un gramo de más",
            peso(1, 1_000_000, 240),
            422,
            "venta_invalida",
        ),
        ("pesa S/ 0.00", peso(1, 2, 240), 422, "venta_invalida"),
        ("monto 0", monto(1, 0, 240), 422, "venta_invalida"),
        ("monto −20", monto(1, -20, 240), 422, "venta_invalida"),
        ("mil kilos", monto(1, 240_000, 240), 422, "venta_invalida"),
        ("kilo a S/ 0.00", monto(1, 300, 0), 422, "venta_invalida"),
        ("kilo a −1", peso(1, 300, -1), 422, "venta_invalida"),
        ("otro de 0", otro(0), 422, "venta_invalida"),
        ("otro de −90", otro(-90), 422, "venta_invalida"),
        ("otro alto", otro(10_000_000), 422, "venta_invalida"),
        (
            "los gramos que calculó el celular",
            con(monto(1, 320, 240), "gramos", 1333),
            400,
            "pedido_invalido",
        ),
        (
            "el importe que calculó el celular",
            con(peso(1, 1333, 240), "importe", 320),
            400,
            "pedido_invalido",
        ),
        (
            "otro con producto",
            con(otro(90), "producto_id", id(3)),
            400,
            "pedido_invalido",
        ),
        (
            "medio gramo",
            con(peso(1, 1, 240), "gramos", 40.5),
            400,
            "pedido_invalido",
        ),
        ("sin producto", sin_producto, 400, "pedido_invalido"),
        (
            "gramos como unidades",
            con(unidad(3, 1, 55), "gramos", 500),
            400,
            "pedido_invalido",
        ),
        (
            "el olluco de la vecina, por monto",
            monto(9, 320, 240),
            404,
            "producto_no_existe",
        ),
        (
            "el olluco de la vecina, por peso",
            peso(9, 320, 240),
            404,
            "producto_no_existe",
        ),
    ] {
        t.no_entra(102, entre(mala), estado, codigo, que).await;
    }

    // S/ 0.09 en efectivo es cobrar nada. Con Yape entra, y no trae ningún producto.
    let solo = [otro(4), otro(5)];
    t.no_entra(
        102,
        venta(&solo, efectivo(10), 0),
        422,
        "venta_invalida",
        "S/ 0.09 en efectivo",
    )
    .await;
    let solo = venta(&solo, yape(), 9);
    t.vende(&vendedor, 102, &solo, 9, &[]).await;
    t.repite(102, &solo, 9, &[]).await;
    t.repite(101, &buena, 1230, &quedan).await;
    t.quedaron(&[
        (
            101,
            "vendedor efectivo 1234-4=1230 1230 1500 []",
            &[
                "- otro -x-(-)=135 -",
                "1 monto 1333x240(240)=320 197",
                "- otro -x-(-)=45 -",
                "3 unidad 4x55(55)=220 160",
                "2 peso 40x1380(1380)=55 -",
                "1 peso 1333x240(240)=320 197",
                "- otro -x-(-)=139 -",
            ],
            "302",
        ),
        (
            102,
            "vendedor yape_plin 9-0=9 9 - []",
            &["- otro -x-(-)=4 -", "- otro -x-(-)=5 -"],
            "-",
        ),
    ])
    .await;
    t.cuadra().await;
    vecina.cuadra().await;
}

/// Lo muy caro, lo muy barato y una venta de 200 líneas: donde un gramo o un céntimo se pierden en
/// el redondeo (CA-3, 6, 7 y 9; topes de `valores.md`).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn del_azafran_a_la_sal(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let t = tienda(&mundo(&conexion), MIA, 1).await;
    let vendedor = t.vendedor.clone();
    let azafran = datos("Azafrán inventado", "kilo", 1_250_000);
    t.crea(1, azafran, None, None).await;
    t.crea(2, datos("Sal inventada", "kilo", 30), None, None)
        .await;
    let cafe = datos("Café inventado", "kilo", 20_000);
    t.crea(3, cafe, Some(100), Some(15_000)).await;
    for (n, entrega) in [
        (201, compra(1, "kilo", 40, 31_000)),
        (202, compra(2, "kilo", 30_000, 420)),
    ] {
        t.pone_dueno("llegadas", n, entrega).await.es(201);
    }

    // S/ 0.40 de azafrán son 0.03 g: se lleva 1 y se pierde plata, y así queda anotado.
    let azafranes = venta(
        &[monto(1, 40, 1_250_000), peso(1, 3, 1_250_000)],
        yape(),
        3790,
    );
    t.vende(&vendedor, 101, &azafranes, 3790, &[(1, 36, true)])
        .await;
    // S/ 0.30 y S/ 0.50 de café son 1.5 y 2.5 g: la mitad sube las dos veces.
    let cafes = venta(&[monto(3, 30, 20_000), monto(3, 50, 20_000)], tarjeta(), 80);
    t.vende(&vendedor, 102, &cafes, 80, &[(3, 95, true)]).await;

    // La sal: 17 g son medio céntimo largo y no cuestan nada, que no es lo mismo que no saberlo.
    let nada = venta(&[peso(2, 16, 30)], yape(), 0);
    t.no_entra(103, nada, 422, "venta_invalida", "16 g de sal")
        .await;
    let sal = venta(&[peso(2, 17, 30), peso(2, 50, 30)], yape(), 3);
    t.vende(&vendedor, 103, &sal, 3, &[(2, 29_933, true)]).await;

    // Cien bolsitas de 17 g a S/ 0.01, 99 de S/ 0.07, que son 233 g, y S/ 0.88 de otra cosa.
    let mut lineas = vec![otro(88)];
    for n in 0..199 {
        lineas.push(if n % 2 == 0 {
            peso(2, 17, 30)
        } else {
            monto(2, 7, 30)
        });
    }
    let bolsitas = venta(&lineas, efectivo(1000), 880);
    t.vende(&vendedor, 104, &bolsitas, 880, &[(2, 5166, true)])
        .await;
    t.repite(104, &bolsitas, 880, &[(2, 5166, true)]).await;
    lineas.push(otro(10));
    let llena = venta(&lineas, yape(), 891);
    t.no_entra(105, llena, 422, "venta_invalida", "201 líneas")
        .await;

    // Los topes: el importe de un peso no tiene el del monto, y S/ 99 999.99 es lo más de «Otro».
    let mayorista = venta(&[peso(3, 999_999, 20_000)], yape(), 19_999_980);
    t.vende(
        &vendedor,
        105,
        &mayorista,
        19_999_980,
        &[(3, -999_904, true)],
    )
    .await;
    let sales = venta(&[monto(2, 29_999, 30), otro(9_999_999)], yape(), 10_029_998);
    t.vende(&vendedor, 106, &sales, 10_029_998, &[(2, -994_801, true)])
        .await;
    let mucho = venta(&vec![otro(9_999_999); 11], yape(), 109_999_989);
    t.no_entra(107, mucho, 422, "venta_invalida", "más de un millón")
        .await;

    t.repite(105, &mayorista, 19_999_980, &[(3, -999_904, true)])
        .await;
    t.quedaron(&[
        (
            101,
            "vendedor yape_plin 3790-0=3790 3790 - []",
            &[
                "1 monto 1x1250000(1250000)=40 775",
                "1 peso 3x1250000(1250000)=3750 2325",
            ],
            "690",
        ),
        (
            102,
            "vendedor tarjeta 80-0=80 80 - []",
            &[
                "3 monto 2x20000(20000)=30 30",
                "3 monto 3x20000(20000)=50 45",
            ],
            "5",
        ),
        (
            103,
            "vendedor yape_plin 3-0=3 3 - []",
            &["2 peso 17x30(30)=1 0", "2 peso 50x30(30)=2 1"],
            "2",
        ),
        (
            105,
            "vendedor yape_plin 19999980-0=19999980 19999980 - []",
            &["3 peso 999999x20000(20000)=19999980 14999985"],
            "4999995",
        ),
        (
            106,
            "vendedor yape_plin 10029998-0=10029998 10029998 - []",
            &[
                "2 monto 999967x30(30)=29999 14000",
                "- otro -x-(-)=9999999 -",
            ],
            "15999",
        ),
    ])
    .await;
    assert_eq!(t.ganancia(104).await, "495");
    t.cuadra().await;
}

/// Dos bodegas que solo se distinguen en que una sabe lo que le cuesta el kilo; después, un sábado
/// con todos vendiendo, recibiendo y repitiendo a la vez (CA-4, 9, 11 y 13).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_sabado_del_choclo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let mundo = mundo(&conexion);
    let mia = tienda(&mundo, MIA, 1).await;
    let vecina = tienda(&mundo, VECINA, 2).await;
    // Con código de fábrica: el que crea la app es distinto en cada bodega.
    let choclo = datos("Choclo inventado", "kilo", 330);
    let choclo = con(choclo, "codigo", "7750000000014");
    mia.crea(1, choclo.clone(), Some(40_000), Some(210)).await;
    vecina.crea(1, choclo, Some(40_000), None).await;
    let pagada = compra(1, "kilo", 2500, 611);
    mia.pone_dueno("llegadas", 201, pagada).await.es(201);
    let sin_decir = json!({ "llegada": llegada(1, "kilo", 2500) });
    vecina.pone_dueno("llegadas", 201, sin_decir).await.es(201);

    // Las respuestas son iguales enteras, también cuando no entra.
    let normal = venta(
        &[peso(1, 415, 330), otro(35), monto(1, 290, 330)],
        yape(),
        462,
    );
    let mut con_otro_modo = normal.clone();
    con_otro_modo["lineas"][2] = peso(1, 879, 330);
    let ajeno = venta(&[monto(8, 290, 330)], yape(), 290);
    for (n, cuerpo, estado) in [
        (101, &normal, 201),
        (101, &normal, 200),
        (101, &con_otro_modo, 409),
        (102, &ajeno, 404),
        (102, &venta(&[peso(1, 1, 330)], yape(), 0), 422),
    ] {
        let una = mia.pone("ventas", n, cuerpo.clone()).await.es(estado);
        let otra = vecina.pone("ventas", n, cuerpo.clone()).await.es(estado);
        assert_eq!(una, otra);
        if estado < 300 {
            responde(&una, 101, 462, &[(1, 41_206, true)]);
        }
    }
    // 415 × 611 ÷ 2 500 = 101.4 y 879 × 611 ÷ 2 500 = 214.8.
    assert_eq!(mia.ganancia(101).await, "111");
    assert_eq!(vecina.ganancia(101).await, "-");

    // En la mía: 12 ventas de dos pesadas iguales y 12 de «S/ 1.10» con algo más, dos veces cada
    // una; cuatro llegadas de 1.7 kilos, dos veces; y una venta que un celular manda como 333 g y
    // otro como S/ 1.10. En la vecina, 12 pesadas.
    let mut todos: JoinSet<(u32, Respuesta)> = JoinSet::new();
    let lanzar = |todos: &mut JoinSet<_>, t: &Tienda, grupo: u32, que, n, cuerpo: &Value| {
        let (t, cuerpo) = (t.clone(), cuerpo.clone());
        todos.spawn(async move {
            let r = match que {
                "llegadas" => t.pone_dueno(que, n, cuerpo).await,
                _ => t.pone(que, n, cuerpo).await,
            };
            (grupo, r)
        });
    };
    let iguales = venta(&[peso(1, 265, 330), peso(1, 265, 330)], efectivo(200), 170);
    let pedida = venta(&[otro(20), monto(1, 110, 330)], efectivo(130), 130);
    let una = venta(&[peso(1, 265, 330)], yape(), 87);
    let en_gramos = venta(&[peso(1, 333, 330)], yape(), 110);
    let mut en_soles = en_gramos.clone();
    en_soles["lineas"][0] = monto(1, 110, 330);
    for vez in 0..2 {
        for n in 1000..1012 {
            lanzar(&mut todos, &mia, n, "ventas", n, &iguales);
            lanzar(&mut todos, &mia, n + 50, "ventas", n + 50, &pedida);
            if vez == 0 {
                lanzar(&mut todos, &vecina, 1, "ventas", n, &una);
            }
        }
        for n in 0..4 {
            let entrega = compra(1, "kilo", 1700, 400 + i64::from(n));
            lanzar(&mut todos, &mia, 300 + n, "llegadas", 300 + n, &entrega);
        }
        lanzar(&mut todos, &mia, 2, "ventas", 1100, &en_gramos);
        lanzar(&mut todos, &mia, 3, "ventas", 1100, &en_soles);
    }
    let mut estados: BTreeMap<u32, Vec<u16>> = BTreeMap::new();
    while let Some(listo) = todos.join_next().await {
        let (grupo, r) = listo.unwrap();
        estados.entry(grupo).or_default().push(r.estado);
    }
    for estados in estados.values_mut() {
        estados.sort_unstable();
    }
    assert_eq!(estados.remove(&1).unwrap(), [201; 12]);
    let mut carrera = [estados.remove(&2).unwrap(), estados.remove(&3).unwrap()];
    carrera.sort();
    assert_eq!(carrera, [[200, 201], [409, 409]], "entra una sola forma");
    assert_eq!(estados.len(), 28);
    for (n, estados) in estados {
        assert_eq!(estados, [200, 201], "{n}");
    }

    // 41 206 − 12 × 530 − 12 × 333 − 333 + 4 × 1 700, y 41 206 − 12 × 265.
    let stock = "SELECT stock::text FROM productos ORDER BY bodega_id";
    let stock = filas(&mia.admin, stock.to_owned()).await;
    assert_eq!(stock, ["37317", "38026"]);
    let cobrado = "SELECT sum(total)::text FROM ventas GROUP BY bodega_id ORDER BY bodega_id";
    let cobrado = filas(&mia.admin, cobrado.to_owned()).await;
    // 462 + 12 × 170 + 12 × 130 + 110, y 462 + 12 × 87.
    assert_eq!(cobrado, ["4172", "1506"]);
    mia.cuadra().await;
    vecina.cuadra().await;
}

/// El día que se actualiza el servidor: una base de la 006 con ventas, la app vieja que sigue
/// enviando y la nueva que vende por kilo lo mismo que antes iba en bolsa (CA-4, 6, 8, 9 y 12).
#[sqlx::test(migrations = false)]
async fn el_dia_que_se_actualiza(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _al_final = Prueba::nueva(conexion.clone());
    let mundo = mundo(&conexion);
    MIGRADOR.run_to(6, &mundo.1).await.unwrap();
    prestar_las_columnas_de_la_017(&mundo.1).await;
    prestar_las_columnas_de_la_022(&mundo.1).await;
    prestar_las_columnas_de_la_023(&mundo.1).await;
    let t = tienda(&mundo, MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let arroz = |forma, precio| datos("Arroz inventado", forma, precio);
    t.crea(1, arroz("unidad", 480), Some(12), None).await;
    let bolsas = compra(1, "unidad", 8, 2950);
    t.pone_dueno("llegadas", 201, bolsas).await.es(201);

    // Una venta que guardó la 006: 3 bolsas, que costaron 1106.25.
    let vieja = venta(&[unidad(1, 3, 480)], efectivo(2000), 1440);
    let hora = format!("timestamptz 'epoch' + {} * interval '1 ms'", vieja["hora"]);
    let (bodega, producto, venta_id) = (t.bodega, id(1), id(101));
    sql(
        &t.admin,
        format!(
            "SET app.bodega_id = '{bodega}';
             UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}';
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo,
                                 total, total_declarado, paga_con, hora_celular, reloj_celular, hora,
                                 marcas, version)
             SELECT '{bodega}', '{venta_id}', u.id, gen_random_uuid(), 'efectivo', 1440, 0, 1440, 1440,
                    2000, {hora}, now(), {hora}, '{{}}', b.version
               FROM bodegas b JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'vendedor'
              WHERE b.id = '{bodega}';
             WITH m AS (
                 INSERT INTO movimientos_stock
                     (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
                 SELECT bodega_id, '{producto}', 'venta', false, -3, version, usuario_id FROM ventas
                 RETURNING id)
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad,
                                       precio, precio_catalogo, importe, costo, movimiento_id)
             SELECT '{bodega}', '{venta_id}', 1, '{producto}', 'Arroz inventado', 'unidad', 3, 480, 480,
                    1440, 1106, id FROM m;
             RESET app.bodega_id;"
        ),
    )
    .await;
    quitar_las_columnas_de_la_022(&t.admin).await;
    quitar_las_columnas_de_la_023(&t.admin).await;
    let antes = con_la_columna_de_la_010(con_la_columna_de_la_009(t.foto().await));
    let antes = con_las_columnas_de_la_014(antes);
    quitar_las_columnas_de_la_017(&t.admin).await;
    MIGRADOR.run(&t.admin).await.unwrap();
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(t.foto().await)),
        antes,
        "migrar cambió una fila"
    );
    t.cuadra().await;

    // A la app vieja no le llegó la respuesta: repite. La nueva no la puede volver otra cosa.
    t.repite(101, &vieja, 1440, &[(1, 17, true)]).await;
    let mut otra = vieja.clone();
    otra["lineas"][0] = otro(1440);
    t.no_entra(101, otra, 409, "venta_ya_guardada", "la vieja como «Otro»")
        .await;

    // Ahora va por kilo. La app vieja envía las bolsas que le faltaban: 2 costaron 737.5.
    let a_granel = con(arroz("kilo", 460), "edicion", 1);
    t.pone_dueno("productos", 1, json!({ "datos": a_granel, "costo": 352 }))
        .await
        .es(200);
    let costal = compra(1, "kilo", 20_000, 6870);
    t.pone_dueno("llegadas", 202, costal).await.es(201);
    let faltaba = venta(&[unidad(1, 2, 480)], yape(), 960);
    t.vende(&vendedor, 102, &faltaba, 960, &[(1, 20_000, true)])
        .await;

    // Y la nueva, medio kilo, S/ 3.30 y algo sin código, con el total mal sacado.
    let nueva = [peso(1, 500, 460), monto(1, 330, 460), otro(17)];
    let nueva = venta(&nueva, efectivo(1000), 577);
    t.vende(&dueno, 103, &nueva, 570, &[(1, 18_783, true)])
        .await;
    let queda = [(1, 18_783, true)];
    t.repite(101, &vieja, 1440, &queda).await;
    t.repite(102, &faltaba, 960, &queda).await;
    t.repite(103, &nueva, 570, &queda).await;
    let corregida = con(nueva, "total", 570);
    t.no_entra(103, corregida, 409, "venta_ya_guardada", "otro declarado")
        .await;
    t.quedaron(&[
        (
            101,
            "vendedor efectivo 1440-0=1440 1440 2000 []",
            &["1 unidad 3x480(480)=1440 1106"],
            "334",
        ),
        (
            102,
            "vendedor yape_plin 960-0=960 960 - [forma_cambiada]",
            &["1 unidad 2x480(-)=960 738 quieta"],
            "222",
        ),
        (
            103,
            "dueno efectivo 577-7=570 577 1000 [total_distinto]",
            &[
                "1 peso 500x460(460)=230 172",
                "1 monto 717x460(460)=330 246",
                "- otro -x-(-)=17 -",
            ],
            "135",
        ),
    ])
    .await;
    t.cuadra().await;
}
