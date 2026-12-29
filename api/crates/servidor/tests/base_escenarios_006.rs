//! Escenarios de la spec 006: cada uno junta varios criterios, como en un día real.
//!
//! De `comun/` solo usa `Prueba`, que al terminar comprueba que el stock y las ventas cuadran. Todos
//! los datos son inventados y los montos esperados están calculados a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

const MIA: &str = "0b0de6a0-0000-4000-8000-0000000006a1";
const VECINA: &str = "0b0de6a0-0000-4000-8000-0000000006b2";

/// Lo que nunca puede salir fuera de `/v1/dueno/`, ni en un error.
const DE_COSTOS: [&str; 4] = ["costo", "pagado", "proveedor", "ganancia"];

// --- Montaje ---

struct Mundo {
    app: Router,
    admin: PgPool,
    /// Al terminar comprueba que el stock y las ventas cuadran, como en todas las pruebas con base.
    _al_final: Prueba,
}

/// Una bodega con su dueño, su vendedor y un tercer celular que baja los cambios de a pocos.
#[derive(Clone)]
struct Tienda {
    app: Router,
    admin: PgPool,
    bodega: &'static str,
    dueno: String,
    vendedor: String,
    copia: Arc<Mutex<BTreeMap<String, Value>>>,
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

    /// Un error, por su código. En los 409 devuelve el producto que trae.
    #[track_caller]
    fn falla(self, estado: u16, codigo: &str) -> Value {
        assert_eq!(self.estado, estado, "{}", self.cuerpo);
        assert_eq!(self.cuerpo["codigo"], codigo, "{}", self.cuerpo);
        self.cuerpo["producto"].clone()
    }
}

/// Lo que importa de un producto: stock, contado, precio y edición.
fn resumen(producto: &Value) -> (i64, bool, i64, i64) {
    (
        producto["stock"].as_i64().unwrap(),
        producto["contado"].as_bool().unwrap(),
        producto["precio"].as_i64().unwrap(),
        producto["edicion"].as_i64().unwrap(),
    )
}

/// Lo que importa de un producto que se vendió: su número, stock y si está contado.
type Quedan = (u32, i64, bool);

/// Un identificador de los que crea el celular.
fn id(n: u32) -> String {
    format!("5e5e5e06-0000-4000-8000-{n:012}")
}

fn costo(pagado: i64, cantidad: i64) -> Value {
    json!({ "pagado": pagado, "cantidad": cantidad })
}

/// Un producto por escribir, sin código ni nada opcional.
fn datos(nombre: &str, forma: &str, precio: i64) -> Value {
    json!({ "nombre": nombre, "se_vende_por": forma, "precio": precio })
}

fn llegada(producto: &str, forma: &str, cantidad: i64) -> Value {
    json!({ "producto_id": producto, "se_vende_por": forma, "cantidad": cantidad })
}

fn conteo(producto: &str, forma: &str, habia: i64, hay: i64, motivo: Option<&str>) -> Value {
    let mut cuerpo =
        json!({ "producto_id": producto, "se_vende_por": forma, "habia": habia, "hay": hay });
    if let Some(motivo) = motivo {
        cuerpo["motivo"] = motivo.into();
    }
    cuerpo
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

impl Mundo {
    fn nuevo(conexion: &PgConnectOptions) -> Self {
        let grupo = |rol: &str, maximo| {
            PgPoolOptions::new()
                .max_connections(maximo)
                .connect_lazy_with(conexion.clone().username(rol))
        };
        let base = Base::desde_grupos(grupo("mb_tienda", 8), grupo("mb_plataforma", 6));
        let ajustes = Ajustes {
            clave_pin: SecretString::from("clave-inventada-para-los-escenarios"),
            proxy: None,
            nombres: None,
            archivos: comun::fotos::Disco::nuevo(),
            contacto: None,
        };
        Self {
            app: servidor::rutas(base, ajustes).unwrap(),
            admin: PgPoolOptions::new()
                .max_connections(4)
                .connect_lazy_with(conexion.clone()),
            _al_final: Prueba::nueva(conexion.clone()),
        }
    }

    /// `n` distingue los celulares y las sesiones de cada bodega.
    async fn tienda(&self, bodega: &'static str, n: u32) -> Tienda {
        let token = |rol: u32| format!("{:064x}", n * 10 + rol);
        let (dueno, vendedor) = (token(1), token(2));
        let mut orden = format!(
            "INSERT INTO bodegas (id, nombre, creada_en)
                     VALUES ('{bodega}', 'Inventada', now() - interval '40 days');"
        );
        for (rol, token, k) in [("dueno", &dueno, 1), ("vendedor", &vendedor, 2)] {
            orden += &format!(
                "WITH u AS (INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
                            VALUES ('{bodega}', '9005560{n}{k}', '{rol}', 'inventado') RETURNING id)
                 INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en)
                 SELECT b.id, u.id, gen_random_uuid(), sha256('{token}'), b.creada_en
                   FROM u JOIN bodegas b ON b.id = '{bodega}';"
            );
        }
        sql(&self.admin, orden).await;
        Tienda {
            app: self.app.clone(),
            admin: self.admin.clone(),
            bodega,
            dueno,
            vendedor,
            copia: Arc::default(),
        }
    }
}

impl Tienda {
    async fn pedir(
        &self,
        token: &str,
        metodo: &str,
        ruta: &str,
        cuerpo: Option<Value>,
    ) -> Respuesta {
        let pedido = Request::builder()
            .method(metodo)
            .uri(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(cuerpo.map_or_else(Body::empty, |json| Body::from(json.to_string())))
            .unwrap();
        let respuesta = self.app.clone().oneshot(pedido).await.unwrap();
        let estado = respuesta.status().as_u16();
        let bytes = to_bytes(respuesta.into_body(), 4 * 1024 * 1024)
            .await
            .unwrap();
        let cuerpo: Value = serde_json::from_slice(&bytes).unwrap();
        // Los errores no llevan costos por ninguna ruta; los textos de los 422 y 403 son fijos.
        if estado == 409 || (estado < 300 && !ruta.starts_with("/v1/dueno/")) {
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
        self.pedir(&self.vendedor, "PUT", &ruta, Some(cuerpo)).await
    }

    /// Un `PUT` del dueño, por sus rutas.
    async fn pone_dueno(&self, que: &str, n: u32, cuerpo: Value) -> Respuesta {
        let ruta = format!("/v1/dueno/{que}/{}", id(n));
        self.pedir(&self.dueno, "PUT", &ruta, Some(cuerpo)).await
    }

    /// El producto y su costo, como los ve el dueño.
    async fn ve(&self, n: u32) -> Value {
        let ruta = format!("/v1/dueno/productos/{}", id(n));
        self.pedir(&self.dueno, "GET", &ruta, None).await.es(200)
    }

    /// Un `PUT` de cualquiera de los dos, por las rutas de todos.
    async fn vende(&self, token: &str, n: u32, cuerpo: Value) -> Respuesta {
        let ruta = format!("/v1/ventas/{}", id(n));
        self.pedir(token, "PUT", &ruta, Some(cuerpo)).await
    }

    /// La venta como quedó: `quién medio exacto-redondeo=total declarado pagó [marcas]`.
    async fn venta(&self, n: u32) -> String {
        let consulta = format!(
            "SELECT concat_ws(' ', u.rol, v.medio,
                              v.monto_exacto || '-' || v.redondeo || '=' || v.total,
                              v.total_declarado, coalesce(v.paga_con::text, '-'),
                              '[' || (SELECT coalesce(string_agg(m, ' ' ORDER BY m), '')
                                        FROM unnest(v.marcas) m) || ']')
               FROM ventas v JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
              WHERE v.bodega_id = '{}' AND v.id = '{}'",
            self.bodega,
            id(n)
        );
        filas(&self.admin, consulta).await.concat()
    }

    /// Sus líneas: `producto cantidad×precio(catálogo) costo`, y `quieta` si no movió el stock.
    async fn lineas(&self, n: u32) -> Vec<String> {
        let consulta = format!(
            "SELECT concat_ws(' ', right(l.producto_id::text, 2)::int,
                              l.cantidad || 'x' || l.precio
                                  || '(' || coalesce(l.precio_catalogo::text, '-') || ')',
                              coalesce(l.costo::text, '-'),
                              CASE WHEN l.movimiento_id IS NULL THEN 'quieta' END)
               FROM venta_lineas l WHERE l.bodega_id = '{}' AND l.venta_id = '{}' ORDER BY l.numero",
            self.bodega,
            id(n)
        );
        filas(&self.admin, consulta).await
    }

    /// La ganancia de una venta con la cuenta de `valores.md`; `-` si no se sabe ningún costo.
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
        let mut foto = Vec::new();
        for (tabla, columna) in [
            ("bodegas", "id"),
            ("productos", "bodega_id"),
            ("movimientos_stock", "bodega_id"),
            ("costos", "bodega_id"),
            ("compras", "bodega_id"),
            ("bitacora", "bodega_id"),
            ("ventas", "bodega_id"),
            ("venta_lineas", "bodega_id"),
        ] {
            let consulta = format!(
                "SELECT '{tabla} ' || t::text FROM {tabla} t WHERE {columna} = '{}' ORDER BY 1",
                self.bodega
            );
            foto.extend(filas(&self.admin, consulta).await);
        }
        foto
    }

    /// El libro de un producto: `quién tipo:motivo forma cambio`, en orden.
    async fn libro(&self, n: u32) -> Vec<String> {
        filas(
            &self.admin,
            format!(
                "SELECT concat_ws(' ', u.rol, m.tipo || coalesce(':' || m.motivo, ''),
                                  CASE WHEN m.por_kilo THEN 'kilo' ELSE 'unidad' END, m.cambio)
                   FROM movimientos_stock m
                   JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id
                  WHERE m.bodega_id = '{}' AND m.producto_id = '{}' ORDER BY m.version",
                self.bodega,
                id(n)
            ),
        )
        .await
    }

    /// Lo anotado de un producto: `quién acción antes>después`, con `-` si va vacío. Ordenado como
    /// texto, porque el orden dentro de una escritura no está en el contrato.
    async fn bitacora(&self, n: u32) -> Vec<String> {
        let mut anotado = filas(
            &self.admin,
            format!(
                "SELECT concat_ws(' ', u.rol, b.accion,
                                  coalesce(b.antes::text, '-') || '>' || coalesce(b.despues::text, '-'))
                   FROM bitacora b
                   JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
                  WHERE b.bodega_id = '{}' AND b.objeto = '{}'",
                self.bodega,
                id(n)
            ),
        )
        .await;
        anotado.sort();
        anotado
    }

    /// Un paso de la descarga del tercer celular. Devuelve si falta pedir más.
    async fn baja_una_pagina(&self) -> bool {
        let desde = {
            let copia = self.copia.lock().unwrap();
            copia
                .values()
                .map(|p| p["version"].as_i64().unwrap())
                .max()
                .unwrap_or(0)
        };
        let ruta = format!("/v1/productos?desde={desde}");
        let lista = self.pedir(&self.vendedor, "GET", &ruta, None).await.es(200);
        let mut copia = self.copia.lock().unwrap();
        for producto in lista["productos"].as_array().unwrap() {
            copia.insert(
                producto["id"].as_str().unwrap().to_owned(),
                producto.clone(),
            );
        }
        lista["hay_mas"].as_bool().unwrap()
    }

    /// Lo que siempre debe cumplirse: el stock es la suma de su libro en la forma de hoy, la otra
    /// forma suma 0, `contado` es lo que dice el libro, y el celular que baja solo lo que cambió
    /// tiene lo mismo que la base. Y cada venta cumple «Siempre cuadra», con el costo de cada línea
    /// sacado aparte de la última compra anterior a ella contada como se vendió.
    async fn cuadra(&self) {
        let descuadres = filas(
            &self.admin,
            format!(
                "SELECT p.nombre || ': ' || p.stock || ' ' || p.contado || ' y el libro dice '
                        || l.suma || ' ' || l.contado || ', de otra forma ' || l.otra
                   FROM productos p, LATERAL (
                        SELECT coalesce(sum(cambio) FILTER
                                   (WHERE m.por_kilo = (p.se_vende_por = 'kilo')), 0) AS suma,
                               coalesce(sum(cambio) FILTER
                                   (WHERE m.por_kilo <> (p.se_vende_por = 'kilo')), 0) AS otra,
                               coalesce((array_agg(m.motivo IS DISTINCT FROM 'cambio_de_forma'
                                                   ORDER BY m.version DESC)
                                         FILTER (WHERE m.tipo IN ('llegada', 'correccion')))[1],
                                        false) AS contado
                          FROM movimientos_stock m
                         WHERE m.bodega_id = p.bodega_id AND m.producto_id = p.id) l
                  WHERE p.bodega_id = '{}'
                    AND (p.stock <> l.suma OR l.otra <> 0 OR p.contado <> l.contado)",
                self.bodega
            ),
        )
        .await;
        assert_eq!(descuadres, [""; 0], "el stock no cuadra con su libro");
        self.cuadran_las_ventas().await;

        while self.baja_una_pagina().await {}
        let hay: Vec<Value> = filas(
            &self.admin,
            format!(
                "SELECT json_build_object('id', id, 'codigo', codigo, 'nombre', nombre,
                            'se_vende_por', se_vende_por, 'precio', precio, 'stock', stock,
                            'contado', contado, 'version', version, 'edicion', edicion)::text
                   FROM productos WHERE bodega_id = '{}' ORDER BY id::text",
                self.bodega
            ),
        )
        .await
        .iter()
        .map(|fila| serde_json::from_str(fila).unwrap())
        .collect();
        let copia: Vec<Value> = self.copia.lock().unwrap().values().cloned().collect();
        assert_eq!(copia, hay, "el celular que baja los cambios se quedó atrás");
    }

    async fn cuadran_las_ventas(&self) {
        let bodega = self.bodega;
        let malas = filas(
            &self.admin,
            format!(
                "SELECT 'venta ' || right(v.id::text, 3) || ' ' || v.marcas::text
                   FROM ventas v, LATERAL (
                        SELECT count(*) AS n, min(l.numero) AS desde, max(l.numero) AS hasta,
                               sum(l.importe) AS suma,
                               bool_or(l.movimiento_id IS NULL) AS quieta,
                               coalesce(bool_or(l.precio <> l.precio_catalogo), false) AS otro
                          FROM venta_lineas l
                         WHERE l.bodega_id = v.bodega_id AND l.venta_id = v.id) l
                  WHERE v.bodega_id = '{bodega}'
                    AND (l.n = 0 OR l.desde <> 1 OR l.hasta <> l.n OR l.suma <> v.monto_exacto
                         OR l.quieta <> ('forma_cambiada' = ANY (v.marcas))
                         OR l.otro <> ('precio_distinto' = ANY (v.marcas))
                         OR (v.total <> v.total_declarado) <> ('total_distinto' = ANY (v.marcas))
                         OR (v.hora - v.hora_celular NOT BETWEEN interval '-5 min' AND interval '5 min')
                            <> ('hora_corregida' = ANY (v.marcas))
                         OR cardinality(v.marcas) <> (SELECT count(DISTINCT m) FROM unnest(v.marcas) m))"
            ),
        )
        .await;
        assert_eq!(malas, [""; 0], "ventas que no cuadran");
        let malas = filas(
            &self.admin,
            format!(
                "SELECT 'venta ' || right(l.venta_id::text, 3) || ' línea ' || l.numero || ' costo '
                        || coalesce(l.costo::text, '-')
                   FROM venta_lineas l
                   JOIN ventas v ON v.bodega_id = l.bodega_id AND v.id = l.venta_id
                   LEFT JOIN movimientos_stock m
                     ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
                   LEFT JOIN LATERAL (
                        SELECT (2 * l.cantidad * c.pagado + c.cantidad) / (2 * c.cantidad) AS costo
                          FROM costos c
                         WHERE c.bodega_id = l.bodega_id AND c.producto_id = l.producto_id
                           AND c.por_kilo = (l.modo IN ('peso', 'monto')) AND c.version < v.version
                         ORDER BY c.version DESC LIMIT 1) c ON true
                  WHERE l.bodega_id = '{bodega}'
                    AND (l.costo IS DISTINCT FROM c.costo
                         OR (l.movimiento_id IS NULL) <> (l.precio_catalogo IS NULL)
                         OR (l.movimiento_id IS NOT NULL
                             AND (m.tipo, m.producto_id, m.por_kilo, m.cambio, m.version, m.usuario_id)
                                 IS DISTINCT FROM ('venta', l.producto_id, l.modo IN ('peso', 'monto'),
                                                   -l.cantidad, v.version, v.usuario_id)))
                 UNION ALL
                 SELECT 'movimiento de ninguna venta ' || m.cambio FROM movimientos_stock m
                  WHERE m.bodega_id = '{bodega}' AND m.tipo = 'venta'
                    AND NOT EXISTS (SELECT FROM venta_lineas l
                                     WHERE l.bodega_id = m.bodega_id AND l.movimiento_id = m.id)"
            ),
        )
        .await;
        assert_eq!(malas, [""; 0], "líneas que no cuadran");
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

/// Lo que envía un celular con la hora bien: cada línea es producto, cantidad y precio.
fn venta(lineas: &[(u32, i64, i64)], pago: Value, total: i64) -> Value {
    let lineas: Vec<Value> = lineas
        .iter()
        .map(|&(n, cantidad, precio)| {
            json!({ "modo": "unidad", "producto_id": id(n), "cantidad": cantidad, "precio": precio })
        })
        .collect();
    let hora = ahora() - 45_000;
    json!({ "lineas": lineas, "pago": pago, "total": total, "hora": hora, "reloj": hora + 45_000 })
}

/// El mismo pedido, enviado `segundos` después.
fn mas_tarde(cuerpo: &Value, segundos: i64) -> Value {
    let reloj = cuerpo["reloj"].as_i64().unwrap() + segundos * 1000;
    con(cuerpo.clone(), "reloj", reloj)
}

/// La respuesta de vender lleva tres campos: esa venta, ese total y esos productos en ese orden.
#[track_caller]
fn responde(cuerpo: &Value, n: u32, total: i64, productos: &[Quedan]) {
    assert_eq!(cuerpo.as_object().unwrap().len(), 3, "{cuerpo}");
    assert_eq!(
        (&cuerpo["id"], &cuerpo["total"]),
        (&json!(id(n)), &json!(total))
    );
    let hay: Vec<(Value, i64, bool)> = cuerpo["productos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["id"].clone(), resumen(p).0, resumen(p).1))
        .collect();
    let esperados: Vec<(Value, i64, bool)> = productos
        .iter()
        .map(|&(n, stock, contado)| (json!(id(n)), stock, contado))
        .collect();
    assert_eq!(hay, esperados);
}

/// Hace un pedido que no debe guardar nada: ni una fila, ni una versión, ni un número de código.
macro_rules! sin_cambios {
    ($tienda:expr, $pedido:expr) => {{
        let antes = $tienda.foto().await;
        let respuesta = $pedido.await;
        assert_eq!($tienda.foto().await, antes, "no debía cambiar nada");
        respuesta
    }};
}

// --- Escenarios ---

/// Dos semanas de un producto que se vende, se compra a un monto que no se divide exacto y se cuenta,
/// con respuestas que se pierden y ventas que llegan tarde (CO-05, CO-08 y CO-09 encadenados; CA-3,
/// 4, 5, 7, 9, 12 y 31).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_quincena_del_aceite(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let aceite = id(1);
    let nuevo = con(datos("Aceite inventado", "unidad", 895), "stock", 6);
    t.pone_dueno("productos", 1, json!({ "datos": nuevo, "costo": 710 }))
        .await
        .es(201);

    // El vendedor vende 2. La respuesta se pierde.
    let primera = venta(&[(1, 2, 895)], efectivo(2000), 1790);
    let r = t.vende(&vendedor, 101, primera.clone()).await.es(201);
    responde(&r, 101, 1790, &[(1, 4, true)]);

    // Llegan 7 por S/ 50.25, y el dueño sube el precio. Su celular es el que repite la venta.
    let compra = json!({
        "llegada": con(llegada(&aceite, "unidad", 7), "precio", 920), "pagado": 5025,
    });
    let r = t.pone_dueno("llegadas", 201, compra.clone()).await.es(201);
    assert_eq!(resumen(&r["producto"]), (11, true, 920, 2));
    let otra = sin_cambios!(t, t.vende(&dueno, 101, mas_tarde(&primera, 7200))).es(200);
    responde(&otra, 101, 1790, &[(1, 11, true)]);
    assert_eq!(otra["productos"][0], r["producto"]);

    // 9 × 50.25 ÷ 7 es 64.607: se redondea la línea, no cada uno. Vender no anota nada.
    let anotado = t.bitacora(1).await;
    let segunda = venta(&[(1, 9, 920)], yape(), 8280);
    let r = t.vende(&dueno, 102, segunda.clone()).await.es(201);
    responde(&r, 102, 8280, &[(1, 2, true)]);
    assert_eq!(resumen(&r["productos"][0]), (2, true, 920, 2));

    // El vendedor aún veía el precio de antes, y se lleva más de lo que hay.
    let tercera = venta(&[(1, 5, 895)], efectivo(5000), 4470);
    let r = t.vende(&vendedor, 103, tercera.clone()).await.es(201);
    responde(&r, 103, 4470, &[(1, -3, true)]);
    assert_eq!(
        resumen(&r["productos"][0]).2,
        920,
        "vender no cambia el precio"
    );
    assert_eq!(t.bitacora(1).await, anotado);
    t.cuadra().await;

    // Estaba contado: de −3, con 12 queda en 9.
    let r = t
        .pone("llegadas", 202, llegada(&aceite, "unidad", 12))
        .await
        .es(201);
    assert_eq!(resumen(&r), (9, true, 920, 2));

    // Quien contó antes de las ventas no las borra. Con lo que hay ahora, sí corrige.
    let atrasado = conteo(&aceite, "unidad", 11, 8, Some("conteo"));
    let choque = sin_cambios!(t, t.pone("correcciones", 301, atrasado));
    assert_eq!(resumen(&choque.falla(409, "stock_cambiado")).0, 9);
    let al_dia = conteo(&aceite, "unidad", 9, 8, Some("se_malogro"));
    t.pone("correcciones", 301, al_dia.clone()).await.es(201);

    // Una venta de antes del conteo llega después: resta igual, y se marca (spec 014).
    let mut tardia = venta(&[(1, 3, 920)], tarjeta(), 2760);
    tardia["hora"] = (ahora() - 5 * 3_600_000).into();
    let r = t.vende(&vendedor, 104, tardia.clone()).await.es(201);
    responde(&r, 104, 2760, &[(1, 5, true)]);

    // Se vendió mucho desde que el dueño abrió la hoja, y su edición sigue valiendo.
    let editado = con(
        datos("Aceite inventado 900 ml", "unidad", 920),
        "edicion",
        2,
    );
    let editado = json!({ "datos": editado, "costo": 735, "costo_visto": costo(5025, 7) });
    let r = t.pone_dueno("productos", 1, editado).await.es(200);
    assert_eq!(resumen(&r["producto"]), (5, true, 920, 3));
    let quinta = venta(&[(1, 1, 920)], efectivo(920), 920);
    t.vende(&vendedor, 105, quinta.clone()).await.es(201);

    // Vuelve la señal y se repite todo: nada se mueve.
    for (n, total, cuerpo) in [
        (101, 1790, &primera),
        (102, 8280, &segunda),
        (103, 4470, &tercera),
        (104, 2760, &tardia),
        (105, 920, &quinta),
    ] {
        let r = sin_cambios!(t, t.vende(&vendedor, n, mas_tarde(cuerpo, 90_000))).es(200);
        responde(&r, n, total, &[(1, 4, true)]);
    }
    sin_cambios!(t, t.pone_dueno("llegadas", 201, compra)).es(200);
    sin_cambios!(t, t.pone("correcciones", 301, al_dia)).es(200);

    for (n, quedo, linea, ganancia) in [
        (
            101,
            "vendedor efectivo 1790-0=1790 1790 2000 []",
            "1 2x895(895) 1420",
            "370",
        ),
        (
            102,
            "dueno yape_plin 8280-0=8280 8280 - []",
            "1 9x920(920) 6461",
            "1819",
        ),
        (
            103,
            "vendedor efectivo 4475-5=4470 4470 5000 [precio_distinto]",
            "1 5x895(920) 3589",
            "881",
        ),
        (
            104,
            "vendedor tarjeta 2760-0=2760 2760 - [llego_tras_contar]",
            "1 3x920(920) 2154",
            "606",
        ),
        (
            105,
            "vendedor efectivo 920-0=920 920 920 []",
            "1 1x920(920) 735",
            "185",
        ),
    ] {
        assert_eq!(t.venta(n).await, quedo);
        assert_eq!(t.lineas(n).await, [linea]);
        assert_eq!(t.ganancia(n).await, ganancia);
    }
    let nombres = "SELECT nombre FROM venta_lineas l JOIN ventas v
                       ON v.bodega_id = l.bodega_id AND v.id = l.venta_id ORDER BY v.version";
    let nombres = filas(&t.admin, nombres.to_owned()).await;
    assert_eq!(nombres[..4], ["Aceite inventado"; 4]);
    assert_eq!(nombres[4..], ["Aceite inventado 900 ml"]);
    assert_eq!(
        t.libro(1).await,
        [
            "dueno correccion:al_crear unidad 6",
            "vendedor venta unidad -2",
            "dueno llegada unidad 7",
            "dueno venta unidad -9",
            "vendedor venta unidad -5",
            "vendedor llegada unidad 12",
            "vendedor correccion:se_malogro unidad -1",
            "vendedor venta unidad -3",
            "vendedor venta unidad -1",
        ]
    );
    t.cuadra().await;
}

/// La misma cosa en dos líneas, unas con costo y otras sin él, con el total mal sacado por el
/// celular, y lo que después se intenta con ese mismo identificador (CA-3 a CA-7 y CA-31; el
/// redondeo de CO-02 con otros números).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_cuenta_del_cumpleanos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    for (n, nombre, precio) in [
        (1, "Gaseosa inventada", 129),
        (2, "Vasos inventados", 98),
        (3, "Globo inventado", 57),
        (4, "Caramelo inventado", 8),
    ] {
        t.pone("productos", n, datos(nombre, "unidad", precio))
            .await
            .es(201);
    }
    let compra = json!({ "llegada": llegada(&id(1), "unidad", 4), "pagado": 333 });
    t.pone_dueno("llegadas", 201, compra).await.es(201);

    // 4.11 + 0.98 + 2.58 = 7.67: cobra 7.60 aunque el celular diga 7.67 y anote que pagaron menos.
    let lineas = [(1, 3, 137), (2, 1, 98), (1, 2, 129)];
    let fiesta = venta(&lineas, efectivo(700), 767);
    let r = t.vende(&vendedor, 101, fiesta.clone()).await.es(201);
    responde(&r, 101, 760, &[(1, -1, true), (2, -1, false)]);
    let quedo = "vendedor efectivo 767-7=760 767 700 [precio_distinto total_distinto]";
    let sus_lineas = ["1 3x137(129) 250", "2 1x98(98) -", "1 2x129(129) 167"];
    assert_eq!(t.venta(101).await, quedo);
    assert_eq!(t.lineas(101).await, sus_lineas);
    assert_eq!(t.ganancia(101).await, "245");

    // Lo mismo otra vez es la misma. Cualquier otra cosa es otra venta, y no entra.
    let r = sin_cambios!(t, t.vende(&dueno, 101, mas_tarde(&fiesta, 86_400))).es(200);
    responde(&r, 101, 760, &[(1, -1, true), (2, -1, false)]);
    let hora = fiesta["hora"].as_i64().unwrap();
    let otras = |lineas: &[(u32, i64, i64)]| {
        let otra = venta(lineas, efectivo(700), 767);
        con(con(otra, "hora", hora), "reloj", hora + 60_000)
    };
    for (que, otra) in [
        (
            "el total que ya corrigió el servidor",
            con(fiesta.clone(), "total", 760),
        ),
        (
            "otro monto entregado",
            con(fiesta.clone(), "pago", efectivo(1000)),
        ),
        ("otro medio", con(fiesta.clone(), "pago", yape())),
        ("otra hora", con(fiesta.clone(), "hora", hora + 1)),
        ("otro orden", otras(&[(1, 2, 129), (2, 1, 98), (1, 3, 137)])),
        ("juntas", otras(&[(1, 5, 137), (2, 1, 98)])),
        ("una de menos", otras(&lineas[..2])),
        (
            "una de más",
            otras(&[lineas[0], lineas[1], lineas[2], lineas[1]]),
        ),
        (
            "un producto que no existe",
            otras(&[lineas[0], (77, 1, 98), lineas[2]]),
        ),
    ] {
        let choque = sin_cambios!(t, t.vende(&vendedor, 101, otra));
        assert_eq!(choque.cuerpo["codigo"], "venta_ya_guardada", "{que}");
        choque.falla(409, "venta_ya_guardada");
    }
    let sin_nada = otras(&[(1, 0, 137)]);
    sin_cambios!(t, t.vende(&vendedor, 101, sin_nada)).falla(422, "venta_invalida");

    // Otro cliente se lleva exactamente lo mismo a la misma hora: sí es otra venta.
    let r = t.vende(&vendedor, 102, fiesta.clone()).await.es(201);
    responde(&r, 102, 760, &[(1, -6, true), (2, -2, false)]);

    // Los vasos nadie los contó: al llegar 6, hay 6. La gaseosa sí: de −6 pasa a 4.
    let compra = json!({ "llegada": llegada(&id(2), "unidad", 6), "pagado": 432 });
    let r = t.pone_dueno("llegadas", 202, compra.clone()).await.es(201);
    assert_eq!(resumen(&r["producto"]), (6, true, 98, 1));
    assert_eq!(r["costo"], costo(432, 6));
    let otra = sin_cambios!(t, t.pone_dueno("llegadas", 202, compra)).es(200);
    assert_eq!(otra, r);
    let r = t
        .pone("llegadas", 203, llegada(&id(1), "unidad", 10))
        .await
        .es(201);
    assert_eq!(resumen(&r), (4, true, 129, 1));
    assert_eq!(
        t.libro(2).await,
        [
            "vendedor venta unidad -1",
            "vendedor venta unidad -1",
            "dueno correccion:al_recibir unidad 2",
            "dueno llegada unidad 6",
        ]
    );
    let de_stock: Vec<String> = t.bitacora(2).await;
    let de_stock: Vec<&String> = de_stock
        .iter()
        .filter(|fila| fila.contains("mercaderia") || fila.contains("stock"))
        .collect();
    assert_eq!(de_stock, ["dueno mercaderia_recibida ->6"]);
    t.cuadra().await;

    // Con Yape no se perdona nada, y ahora los vasos ya tienen costo.
    let r = t
        .vende(&dueno, 103, venta(&[(2, 5, 98), (1, 1, 129)], yape(), 619))
        .await
        .es(201);
    responde(&r, 103, 619, &[(2, 1, true), (1, 3, true)]);
    assert_eq!(t.venta(103).await, "dueno yape_plin 619-0=619 619 - []");
    assert_eq!(t.lineas(103).await, ["2 5x98(98) 360", "1 1x129(129) 83"]);
    assert_eq!(t.ganancia(103).await, "176");

    // Sin saber qué costó, la venta no gana ni pierde: tampoco los 7 céntimos perdonados.
    let r = t
        .vende(&vendedor, 104, venta(&[(3, 1, 57)], efectivo(50), 50))
        .await
        .es(201);
    responde(&r, 104, 50, &[(3, -1, false)]);
    assert_eq!(t.ganancia(104).await, "-");

    // Un caramelo de 8 céntimos no se puede cobrar en efectivo. Con otro medio, la misma venta sí.
    let uno = venta(&[(4, 1, 8)], efectivo(10), 0);
    sin_cambios!(t, t.vende(&vendedor, 105, uno.clone())).falla(422, "venta_invalida");
    let uno = con(con(uno, "pago", tarjeta()), "total", 8);
    let r = t.vende(&vendedor, 105, uno).await.es(201);
    responde(&r, 105, 8, &[(4, -1, false)]);

    // Las primeras siguen como el primer día, con los vasos sin costo.
    for n in [101, 102] {
        assert_eq!(t.venta(n).await, quedo);
        assert_eq!(t.lineas(n).await, sus_lineas);
        assert_eq!(t.ganancia(n).await, "245");
    }
    t.cuadra().await;
}

/// Un producto pasa a kilo y vuelve a unidad mientras hay ventas suyas en camino (CA-3, 4, 5, 9 y
/// 31).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_frejol_pasa_a_kilo_y_vuelve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let (dueno, vendedor) = (t.dueno.clone(), t.vendedor.clone());
    let frejol = id(1);
    let nuevo = con(datos("Frejol inventado", "unidad", 640), "stock", 9);
    t.pone_dueno("productos", 1, json!({ "datos": nuevo, "costo": 480 }))
        .await
        .es(201);
    let jabon = con(datos("Jabón inventado", "unidad", 350), "stock", 5);
    t.pone("productos", 2, jabon).await.es(201);

    let antes = venta(&[(1, 2, 640), (2, 1, 350)], tarjeta(), 1630);
    let r = t.vende(&vendedor, 101, antes.clone()).await.es(201);
    responde(&r, 101, 1630, &[(1, 7, true), (2, 4, true)]);

    // Ahora va por kilo, con su costo y su stock.
    let por_kilo = con(datos("Frejol inventado", "kilo", 1250), "edicion", 1);
    t.pone_dueno("productos", 1, json!({ "datos": por_kilo, "costo": 900 }))
        .await
        .es(200);
    let compra = json!({ "llegada": llegada(&frejol, "kilo", 5000), "pagado": 4300 });
    let r = t.pone_dueno("llegadas", 201, compra).await.es(201);
    assert_eq!(resumen(&r["producto"]), (5000, true, 1250, 2));
    let a_kilo = r["producto"].clone();

    // Llega una venta de cuando iba por unidad: se cobra entera y solo baja el jabón.
    let en_camino = venta(&[(1, 3, 640), (2, 2, 350)], yape(), 2620);
    let r = t.vende(&vendedor, 102, en_camino.clone()).await.es(201);
    responde(&r, 102, 2620, &[(1, 5000, true), (2, 2, true)]);
    assert_eq!(r["productos"][0], a_kilo, "el frejol no cambió en nada");
    let quedo = "vendedor yape_plin 2620-0=2620 2620 - [forma_cambiada]";
    let sus_lineas = ["1 3x640(-) 1440 quieta", "2 2x350(350) -"];
    assert_eq!(t.venta(102).await, quedo);
    assert_eq!(t.lineas(102).await, sus_lineas);
    for (n, total, cuerpo) in [(101, 1630, &antes), (102, 2620, &en_camino)] {
        let r = sin_cambios!(t, t.vende(&dueno, n, mas_tarde(cuerpo, 600))).es(200);
        responde(&r, n, total, &[(1, 5000, true), (2, 2, true)]);
    }
    let cuenta = conteo(&frejol, "kilo", 5000, 4200, Some("conteo"));
    t.pone("correcciones", 301, cuenta).await.es(201);

    // Y se vende por kilo: 1.2 kg y «5 soles», que son 400 g. Un kilo cuesta 0.86.
    let mut por_kilo = venta(&[], efectivo(2000), 2000);
    por_kilo["lineas"] = json!([
        { "modo": "peso", "producto_id": frejol, "gramos": 1200, "precio": 1250 },
        { "modo": "monto", "producto_id": frejol, "monto": 500, "precio": 1250 },
    ]);
    let r = t.vende(&vendedor, 105, por_kilo.clone()).await.es(201);
    responde(&r, 105, 2000, &[(1, 2600, true)]);
    let en_gramos = ["1 1200x1250(1250) 1032", "1 400x1250(1250) 344"];
    assert_eq!(t.lineas(105).await, en_gramos);
    assert_eq!(t.ganancia(105).await, "624");
    t.cuadra().await;

    // Vuelve a unidad, sin contar. Repetir la venta que no movió stock sigue sin moverlo.
    let por_unidad = con(datos("Frejol inventado", "unidad", 660), "edicion", 2);
    let r = t.pone("productos", 1, por_unidad).await.es(200);
    assert_eq!(resumen(&r), (0, false, 660, 3));
    let r = sin_cambios!(t, t.vende(&vendedor, 102, mas_tarde(&en_camino, 900))).es(200);
    responde(&r, 102, 2620, &[(1, 0, false), (2, 2, true)]);

    let r = sin_cambios!(t, t.vende(&dueno, 105, mas_tarde(&por_kilo, 900))).es(200);
    responde(&r, 105, 2000, &[(1, 0, false)]);

    // Vale otra vez el último costo por unidad, no el del kilo.
    let r = t
        .vende(&vendedor, 103, venta(&[(1, 4, 640)], efectivo(2560), 2560))
        .await
        .es(201);
    responde(&r, 103, 2560, &[(1, -4, false)]);
    assert_eq!(t.lineas(103).await, ["1 4x640(660) 1920"]);
    assert_eq!(t.ganancia(103).await, "640");

    // Una llegada por kilo ya no vale, y no deja nada a medias. La que va por unidad parte de 0.
    let choque = sin_cambios!(t, t.pone("llegadas", 202, llegada(&frejol, "kilo", 3000)));
    assert_eq!(resumen(&choque.falla(409, "forma_cambiada")).0, -4);
    let compra = json!({ "llegada": llegada(&frejol, "unidad", 10), "pagado": 4777 });
    let r = t.pone_dueno("llegadas", 202, compra.clone()).await.es(201);
    assert_eq!(resumen(&r["producto"]), (10, true, 660, 3));

    // Otra de antes de esa compra, que llega después: resta, y cuesta lo de la compra.
    let mut tardia = venta(&[(1, 3, 640)], efectivo(2000), 1920);
    tardia["hora"] = (ahora() - 9 * 3_600_000).into();
    let r = t.vende(&dueno, 104, tardia).await.es(201);
    responde(&r, 104, 1920, &[(1, 7, true)]);
    assert_eq!(t.lineas(104).await, ["1 3x640(660) 1433"]);
    assert_eq!(t.ganancia(104).await, "487");

    let r = sin_cambios!(t, t.pone_dueno("llegadas", 202, compra)).es(200);
    assert_eq!(resumen(&r["producto"]), (7, true, 660, 3));
    sin_cambios!(t, t.vende(&vendedor, 101, antes)).es(200);
    assert_eq!(t.venta(102).await, quedo);
    assert_eq!(t.lineas(102).await, sus_lineas);
    assert_eq!(
        t.libro(1).await,
        [
            "dueno correccion:al_crear unidad 9",
            "vendedor venta unidad -2",
            "dueno correccion:cambio_de_forma unidad -7",
            "dueno llegada kilo 5000",
            "vendedor correccion:conteo kilo -800",
            "vendedor venta kilo -1200",
            "vendedor venta kilo -400",
            "vendedor correccion:cambio_de_forma kilo -2600",
            "vendedor venta unidad -4",
            "dueno correccion:al_recibir unidad 4",
            "dueno llegada unidad 10",
            "dueno venta unidad -3",
        ]
    );
    t.cuadra().await;
}

/// Vuelve la señal después de dos días y envían varios celulares, cada uno con su hora (CA-3, 4, 5
/// y 8).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn dos_dias_sin_senal(_: PgPoolOptions, conexion: PgConnectOptions) {
    const MINUTO: i64 = 60_000;
    const HORA: i64 = 60 * MINUTO;
    const DIA: i64 = 24 * HORA;
    /// El último milisegundo que acepta el contrato.
    const LO_ULTIMO: i64 = 253_402_300_799_999;

    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let nuevo = con(datos("Café inventado", "unidad", 1150), "stock", 20);
    t.pone_dueno("productos", 1, json!({ "datos": nuevo, "costo": 800 }))
        .await
        .es(201);
    let compra = json!({
        "llegada": con(llegada(&id(1), "unidad", 10), "precio", 1190), "pagado": 9030,
    });
    t.pone_dueno("llegadas", 201, compra).await.es(201);

    // Cada una: cuántos, qué hora y qué reloj envía, en qué momento de verdad queda y si se marca.
    let ya = ahora();
    let creada = filas(
        &t.admin,
        "SELECT floor(extract(epoch FROM creada_en) * 1000)::bigint::text FROM bodegas".to_owned(),
    )
    .await;
    let creada: i64 = creada[0].parse().unwrap();
    // Diez minutos antes de la última medianoche de Lima.
    let anoche = (ya - 5 * HORA).div_euclid(DIA) * DIA + 5 * HORA - 10 * MINUTO;
    let ano = 365 * DIA;
    let enviadas = [
        // Con la hora bien, de hace más de dos días.
        (2, ya - 50 * HORA, ya, ya - 50 * HORA, false),
        // Atrasado 3 horas.
        (
            1,
            ya - 3 * HORA - 20 * MINUTO,
            ya - 3 * HORA,
            ya - 20 * MINUTO,
            true,
        ),
        // Se quedó sin batería y al enviar cree que es 1970; y al revés.
        (1, ya - 30 * MINUTO, 3 * MINUTO, ya, true),
        (1, MINUTO, ya, creada, true),
        // Adelantado 4 minutos y 6 minutos.
        (
            3,
            ya + 4 * MINUTO - 26 * HORA,
            ya + 4 * MINUTO,
            // Con 5 minutos o menos, vale la hora del celular, tal cual.
            ya + 4 * MINUTO - 26 * HORA,
            false,
        ),
        (
            1,
            ya + 6 * MINUTO - 26 * HORA,
            ya + 6 * MINUTO,
            ya - 26 * HORA,
            true,
        ),
        // Lo más raro que cabe en el contrato.
        (1, 0, LO_ULTIMO, creada, true),
        (1, LO_ULTIMO, 0, ya, true),
        // Adelantado un año, y enviada al instante.
        (1, ya + ano, ya + ano, ya, true),
        // De anoche, casi a medianoche, con el celular 8 horas adelantado.
        (1, anoche + 8 * HORA, ya + 8 * HORA, anoche, true),
    ];
    let mut quedan = 30;
    for (n, &(cantidad, hora, reloj, _, _)) in (101..).zip(&enviadas) {
        let cuerpo = venta(&[(1, cantidad, 1150)], yape(), cantidad * 1150);
        let cuerpo = con(con(cuerpo, "hora", hora), "reloj", reloj);
        let quien = if n % 2 == 0 { &t.dueno } else { &t.vendedor };
        quedan -= cantidad;
        let r = t.vende(quien, n, cuerpo).await.es(201);
        responde(&r, n, cantidad * 1150, &[(1, quedan, true)]);
    }
    assert_eq!(quedan, 17);

    // Se repiten con el reloj ya arreglado: ni la hora ni las marcas se vuelven a calcular.
    for (n, &(cantidad, hora, _, _, _)) in (101..).zip(&enviadas) {
        let cuerpo = venta(&[(1, cantidad, 1150)], yape(), cantidad * 1150);
        let cuerpo = con(cuerpo, "hora", hora);
        sin_cambios!(t, t.vende(&t.vendedor, n, cuerpo)).es(200);
    }
    // Con la hora que le puso el servidor, ya no es la misma.
    let cuerpo = venta(&[(1, 1, 1150)], yape(), 1150);
    let cuerpo = con(cuerpo, "hora", ya - 20 * MINUTO);
    sin_cambios!(t, t.vende(&t.vendedor, 102, cuerpo)).falla(409, "venta_ya_guardada");

    let demora = ahora() - ya;
    for (n, &(cantidad, hora, reloj, de_verdad, marcada)) in (101..).zip(&enviadas) {
        let fila = filas(
            &t.admin,
            format!(
                "SELECT concat_ws(' ', round(extract(epoch FROM hora) * 1000)::bigint,
                                  round(extract(epoch FROM hora_celular) * 1000)::bigint,
                                  round(extract(epoch FROM reloj_celular) * 1000)::bigint,
                                  dia - date '1970-01-01',
                                  (hora <= recibida_en)::int)
                   FROM ventas WHERE id = '{}'",
                id(n)
            ),
        )
        .await;
        let fila: Vec<i64> = fila[0].split(' ').map(|x| x.parse().unwrap()).collect();
        assert_eq!(fila[1..3], [hora, reloj], "venta {n}");
        let corrida = fila[0] - de_verdad;
        assert!(
            (-2..=demora + 2).contains(&corrida),
            "venta {n}: {corrida} ms"
        );
        if !marcada {
            assert_eq!(
                fila[0], hora,
                "venta {n}: sin marca vale la del celular, tal cual"
            );
        }
        assert_eq!(fila[3], (fila[0] - 5 * HORA).div_euclid(DIA), "venta {n}");
        assert_eq!(fila[4], 1, "venta {n}: del futuro");
        let marcas = if marcada {
            "hora_corregida precio_distinto"
        } else {
            "precio_distinto"
        };
        let quien = if n % 2 == 0 { "dueno" } else { "vendedor" };
        let total = cantidad * 1150;
        assert_eq!(
            t.venta(n).await,
            format!("{quien} yape_plin {total}-0={total} {total} - [{marcas}]")
        );
        // El costo es el de la compra que ya había cuando llegaron.
        let costo = 903 * cantidad;
        assert_eq!(
            t.lineas(n).await,
            [format!("1 {cantidad}x1150(1190) {costo}")]
        );
    }
    t.cuadra().await;
}

/// Todo a la vez: ventas repetidas, cortadas y contradictorias, compras, conteos y una llegada de
/// algo sin contar que está bajo cero (CA-3, 4, 7, 9, 14 y 31).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_noche_del_partido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let vecina = mundo.tienda(VECINA, 2).await;
    for t in [&t, &vecina] {
        let nuevo = con(datos("Cerveza inventada", "unidad", 730), "stock", 24);
        t.pone_dueno("productos", 1, json!({ "datos": nuevo, "costo": 505 }))
            .await
            .es(201);
        t.pone("productos", 2, datos("Hielo inventado", "unidad", 310))
            .await
            .es(201);
        t.vende(&t.dueno, 100, venta(&[(2, 3, 310)], yape(), 930))
            .await
            .es(201);
    }

    let mut todos: JoinSet<(String, u16, Value)> = JoinSet::new();
    let lanzar =
        |todos: &mut JoinSet<_>, t: &Tienda, clave: String, dueno: bool, que, n, cuerpo| {
            let t = t.clone();
            todos.spawn(async move {
                let r = match que {
                    "ventas" if dueno => t.vende(&t.dueno, n, cuerpo).await,
                    "compras" => t.pone_dueno("llegadas", n, cuerpo).await,
                    _ => t.pone(que, n, cuerpo).await,
                };
                (clave, r.estado, r.cuerpo)
            });
        };
    // Ocho ventas de dos cosas, tres veces cada una y desde los dos celulares.
    let mut cervezas = 0;
    let mut hielos = 0;
    let mut ventas = Vec::new();
    for n in 1..=8_u32 {
        let lleva = i64::from(n % 3) + 1;
        cervezas += lleva + 1;
        hielos += 1;
        let total = (lleva + 1) * 730 + 310;
        let lineas = [(1, lleva, 730), (2, 1, 310), (1, 1, 730)];
        ventas.push((100 + n, total, venta(&lineas, efectivo(total), total)));
    }
    for vez in 0..3 {
        for (n, _, cuerpo) in &ventas {
            let cuerpo = mas_tarde(cuerpo, vez);
            let clave = format!("venta {n}");
            lanzar(&mut todos, &t, clave, vez == 1, "ventas", *n, cuerpo);
        }
        // Compras de 6 y de 11, y la única llegada del hielo.
        for (n, cantidad, pagado) in [(201, 6, 3101), (202, 11, 5507)] {
            let cuerpo =
                json!({ "llegada": llegada(&id(1), "unidad", cantidad), "pagado": pagado });
            let clave = format!("compra {n}");
            lanzar(&mut todos, &t, clave, true, "compras", n, cuerpo);
        }
        let cuerpo = llegada(&id(2), "unidad", 20);
        lanzar(
            &mut todos,
            &t,
            "hielo".into(),
            false,
            "llegadas",
            203,
            cuerpo,
        );
    }
    // Un mismo identificador con dos cantidades: entra una.
    for cantidad in [5, 6] {
        let cuerpo = venta(&[(1, cantidad, 730)], yape(), cantidad * 730);
        lanzar(
            &mut todos,
            &t,
            "contradictoria".into(),
            false,
            "ventas",
            120,
            cuerpo,
        );
    }
    // Dos cuentan a la vez desde lo que había al empezar.
    for (n, hay) in [(301, 21), (302, 22)] {
        let cuerpo = conteo(&id(1), "unidad", 24, hay, Some("conteo"));
        lanzar(
            &mut todos,
            &t,
            "conteo".into(),
            false,
            "correcciones",
            n,
            cuerpo,
        );
    }
    // En la vecina, los mismos identificadores.
    for (n, _, cuerpo) in &ventas {
        let clave = "vecina".to_owned();
        lanzar(
            &mut todos,
            &vecina,
            clave,
            true,
            "ventas",
            *n,
            cuerpo.clone(),
        );
    }
    // Seis ventas que se cortan en distintos momentos y se repiten hasta que entran.
    for k in 0..6_u32 {
        let t = t.clone();
        cervezas += 2;
        todos.spawn(async move {
            let cuerpo = venta(&[(1, 1, 730), (1, 1, 730)], tarjeta(), 1460);
            for vez in 0..3_u32 {
                let (otro, cuerpo) = (t.clone(), cuerpo.clone());
                let pedido = tokio::spawn(async move {
                    otro.vende(&otro.vendedor, 130 + k, cuerpo).await;
                });
                tokio::time::sleep(Duration::from_millis(u64::from(3 + 9 * k + 5 * vez))).await;
                pedido.abort();
            }
            let r = t.vende(&t.vendedor, 130 + k, cuerpo).await;
            ("cortada".to_owned(), r.estado, r.cuerpo)
        });
    }

    let mut estados: BTreeMap<String, Vec<u16>> = BTreeMap::new();
    let mut esperado = 24 + 6 + 11;
    while let Some(respuesta) = todos.join_next().await {
        let (clave, estado, cuerpo) = respuesta.unwrap();
        match (clave.as_str(), estado) {
            // Solo pudo entrar si nada se había movido: lo que quedó es lo que contó.
            ("conteo", 201) => esperado += cuerpo["stock"].as_i64().unwrap() - 24,
            ("conteo", 409) => assert_eq!(cuerpo["codigo"], "stock_cambiado"),
            ("contradictoria", 201) => {
                esperado -= cuerpo["total"].as_i64().unwrap() / 730;
            }
            ("contradictoria", 409) => assert_eq!(cuerpo["codigo"], "venta_ya_guardada"),
            _ => assert!(matches!(estado, 200 | 201), "{clave}: {estado} {cuerpo}"),
        }
        estados.entry(clave).or_default().push(estado);
    }
    for (clave, estados) in &mut estados {
        estados.sort_unstable();
        match clave.as_str() {
            "cortada" => assert_eq!(estados.len(), 6),
            "vecina" => assert_eq!(*estados, [201; 8]),
            "contradictoria" => assert_eq!(*estados, [201, 409]),
            "conteo" => assert!(
                matches!(estados[..], [201, 409] | [409, 409]),
                "{estados:?}"
            ),
            _ => assert_eq!(*estados, [200, 200, 201], "{clave}"),
        }
    }
    let cerveza = t.ve(1).await["producto"].clone();
    assert_eq!(resumen(&cerveza), (esperado - cervezas, true, 730, 1));
    t.cuadra().await;
    vecina.cuadra().await;

    // El hielo: lo que faltaba al llegar se perdona una vez, y desde ahí solo cuentan los 20.
    let libro = t.libro(2).await;
    let llego = libro
        .iter()
        .position(|fila| fila == "vendedor llegada unidad 20")
        .unwrap();
    let vendidas = |filas: &[String]| {
        let filas = filas.iter().filter(|fila| fila.contains(" venta "));
        -filas
            .map(|fila| fila.rsplit(' ').next().unwrap().parse::<i64>().unwrap())
            .sum::<i64>()
    };
    let perdonado: Vec<&String> = libro.iter().filter(|f| f.contains("correccion")).collect();
    let antes = vendidas(&libro);
    assert_eq!(antes, 3 + hielos);
    // Las dos filas de la llegada comparten versión, así que pueden salir en cualquier orden.
    let despues = vendidas(&libro[llego..]);
    let bajo_cero = antes - despues;
    assert_eq!(
        perdonado,
        [&format!(
            "vendedor correccion:al_recibir unidad {bajo_cero}"
        )]
    );
    let hielo = t.ve(2).await["producto"].clone();
    assert_eq!(resumen(&hielo), (20 - despues, true, 310, 1));

    // Lo de la vecina es solo suyo: 24 − 25 cervezas y su hielo sin contar.
    let (cerveza, hielo) = (vecina.ve(1).await, vecina.ve(2).await);
    assert_eq!(resumen(&cerveza["producto"]), (-1, true, 730, 1));
    assert_eq!(resumen(&hielo["producto"]), (-11, false, 310, 1));

    // Al día siguiente se repite todo: 200 y nada se mueve.
    for (n, total, cuerpo) in &ventas {
        let r = sin_cambios!(t, t.vende(&t.dueno, *n, mas_tarde(cuerpo, 86_400))).es(200);
        assert_eq!(r["total"], *total);
        let lineas = filas(
            &t.admin,
            format!(
                "SELECT bodega_id || ' ' || count(*) || ' ' || count(movimiento_id)
                   FROM venta_lineas WHERE venta_id = '{}' GROUP BY bodega_id ORDER BY 1",
                id(*n)
            ),
        )
        .await;
        assert_eq!(lineas, [format!("{MIA} 3 3"), format!("{VECINA} 3 3")]);
    }
}

/// Un código que empieza en 775, con su cifra de control.
fn codigo(n: u32) -> String {
    let doce = format!("775{n:09}");
    let suma: u32 = doce
        .chars()
        .zip([1, 3].into_iter().cycle())
        .map(|(cifra, peso)| cifra.to_digit(10).unwrap() * peso)
        .sum();
    format!("{doce}{}", (10 - suma % 10) % 10)
}

/// Dos bodegas con los mismos productos e identificadores. En una vende el vendedor y se sabe lo que
/// cuesta todo; en la otra vende el dueño y no se sabe nada. Contestan igual, letra por letra (CA-3,
/// 5, 6, 9 y 10).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_bodega_de_al_lado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let mia = mundo.tienda(MIA, 1).await;
    let vecina = mundo.tienda(VECINA, 2).await;
    for (t, con_costo) in [(&mia, true), (&vecina, false)] {
        for (n, nombre, precio, cuesta) in [
            (1, "Arroz inventado", 575, 411),
            (2, "Atún inventado", 619, 498),
            (3, "Fósforos inventados", 33, 19),
        ] {
            let nuevo = con(datos(nombre, "unidad", precio), "codigo", codigo(n));
            let nuevo = json!({ "datos": nuevo, "costo": con_costo.then_some(cuesta) });
            t.pone_dueno("productos", n, nuevo).await.es(201);
        }
        let pagado = con_costo.then_some(16_490);
        let llegan = json!({ "llegada": llegada(&id(1), "unidad", 40), "pagado": pagado });
        t.pone_dueno("llegadas", 10, llegan).await.es(201);
    }
    // Uno que solo tiene la mía.
    agregar_vino(&mia).await;

    /// El mismo pedido en las dos, con la misma respuesta.
    async fn igual(mia: &Tienda, vecina: &Tienda, n: u32, cuerpo: Value) -> Respuesta {
        let una = mia.vende(&mia.vendedor, n, cuerpo.clone()).await;
        let otra = vecina.vende(&vecina.dueno, n, cuerpo).await;
        // La versión sale de otra cuenta en cada bodega: la mía tiene un producto más.
        let sin_version = |mut cuerpo: Value| {
            for producto in cuerpo["productos"].as_array_mut().into_iter().flatten() {
                producto["version"] = 0.into();
            }
            cuerpo
        };
        assert_eq!(una.estado, otra.estado, "{} {}", una.cuerpo, otra.cuerpo);
        assert_eq!(sin_version(una.cuerpo.clone()), sin_version(otra.cuerpo));
        una
    }

    let v = venta(&[(2, 2, 619), (1, 7, 575)], efectivo(10_000), 5260);
    let r = igual(&mia, &vecina, 101, v.clone()).await.es(201);
    responde(&r, 101, 5260, &[(2, -2, false), (1, 33, true)]);
    let r = igual(&mia, &vecina, 101, mas_tarde(&v, 60)).await.es(200);
    responde(&r, 101, 5260, &[(2, -2, false), (1, 33, true)]);
    assert_eq!(
        mia.lineas(101).await,
        ["2 2x619(619) 996", "1 7x575(575) 2886"]
    );
    assert_eq!(
        vecina.lineas(101).await,
        ["2 2x619(619) -", "1 7x575(575) -"]
    );

    // El identificador de una venta no choca con el de una llegada ni con el de un producto.
    for (n, quedan) in [(10, 32), (1, 31)] {
        let v = venta(&[(1, 1, 575)], tarjeta(), 575);
        let r = igual(&mia, &vecina, n, v).await.es(201);
        responde(&r, n, 575, &[(1, quedan, true)]);
    }
    let cuenta = conteo(&id(1), "unidad", 31, 30, Some("se_perdio"));
    for t in [&mia, &vecina] {
        t.pone("correcciones", 101, cuenta.clone()).await.es(201);
    }

    // Lo ajeno va al medio de la venta: no entra nada, ni las líneas buenas. Corregida, entra.
    let ajena = venta(&[(1, 2, 575), (5, 1, 940), (3, 1, 33)], yape(), 2123);
    let de_la_mia = mia.foto().await;
    let r = sin_cambios!(vecina, vecina.vende(&vecina.dueno, 102, ajena));
    r.falla(404, "producto_no_existe");
    assert_eq!(mia.foto().await, de_la_mia);
    let propia = venta(&[(1, 2, 575), (3, 1, 33)], yape(), 1183);
    let r = igual(&mia, &vecina, 102, propia).await.es(201);
    responde(&r, 102, 1183, &[(1, 28, true), (3, -1, false)]);

    // En el tope justo entra, y un céntimo más no. Declarar un disparate solo la marca.
    let tope = [(2, 9999, 10_001)];
    let v = venta(&tope, efectivo(99_999_999), i64::MAX);
    let r = igual(&mia, &vecina, 103, v).await.es(201);
    responde(&r, 103, 99_999_990, &[(2, -10_001, false)]);
    let v = venta(&[tope[0], (3, 1, 1)], yape(), 100_000_000);
    let no_entran = [
        (422, v),
        (422, venta(&[], yape(), 0)),
        (422, venta(&[(1, 10_000, 1)], yape(), 10_000)),
        (422, venta(&[(1, -3, 575)], yape(), -1725)),
        (422, venta(&[(1, 1, 575), (3, 5, 0)], yape(), 575)),
        (422, venta(&[(3, 1, 10_000_000)], yape(), 10_000_000)),
        (422, venta(&[(1, 1, 575)], efectivo(100_000_000), 570)),
        (422, venta(&[(1, 1, 575)], efectivo(0), 570)),
        (422, venta(&[(3, 1, 33); 201], yape(), 6633)),
        // El tope se mira antes que el producto.
        (422, venta(&[(77, 0, 575)], yape(), 575)),
        (404, venta(&[(77, 1, 575)], yape(), 575)),
        (
            400,
            venta(&[(1, 1, 575)], json!({ "medio": "efectivo" }), 570),
        ),
        (
            400,
            venta(
                &[(1, 1, 575)],
                json!({ "medio": "yape_plin", "paga_con": 575 }),
                575,
            ),
        ),
        (400, con(venta(&[(1, 1, 575)], yape(), 575), "costo", 411)),
        (400, con(venta(&[(1, 1, 575)], yape(), 575), "hora", -1)),
    ];
    for (estado, cuerpo) in no_entran {
        let que = cuerpo.to_string().chars().take(200).collect::<String>();
        let antes = (mia.foto().await, vecina.foto().await);
        let r = igual(&mia, &vecina, 104, cuerpo).await;
        assert_eq!(r.estado, estado, "{que}: {}", r.cuerpo);
        assert_eq!((mia.foto().await, vecina.foto().await), antes, "{que}");
    }

    // Una compra enorme de 200 líneas de tres cosas: los tres productos, una vez cada uno.
    let lineas: Vec<(u32, i64, i64)> = (0..200_i64)
        .map(|k| match k % 3 {
            0 => (3, 1000 + k, 33),
            1 => (1, 1000 + k, 575),
            _ => (2, 1000 + k, 619),
        })
        .collect();
    // 67 de cada uno de los primeros, que llevan 73 633 y 73 700, y 66 del último: 72 567.
    let total = 73_633 * 33 + 73_700 * 575 + 72_567 * 619;
    let v = venta(&lineas, efectivo(total), total - total % 10);
    assert!(v.to_string().len() > 16 * 1024);
    let quedan = [
        (3, -73_634, false),
        (1, 28 - 73_700, true),
        (2, -82_568, false),
    ];
    let r = igual(&mia, &vecina, 105, v.clone()).await.es(201);
    responde(&r, 105, total - total % 10, &quedan);
    let r = igual(&mia, &vecina, 105, mas_tarde(&v, 3)).await.es(200);
    responde(&r, 105, total - total % 10, &quedan);

    // Lo que hay por debajo tampoco se distingue, salvo quién vendió.
    for (n, exacto) in [(101, 5263), (102, 1183), (103, 99_999_999), (105, total)] {
        let (una, otra) = (mia.venta(n).await, vecina.venta(n).await);
        assert_eq!(una.strip_prefix("vendedor"), otra.strip_prefix("dueno"));
        assert!(una.contains(&format!(" {exacto}-")), "{una}");
    }
    assert!(
        mia.venta(103)
            .await
            .ends_with("[precio_distinto total_distinto]")
    );
    for t in [&mia, &vecina] {
        t.cuadra().await;
    }
}

async fn agregar_vino(mia: &Tienda) {
    let nuevo = con(datos("Vino inventado", "unidad", 940), "stock", 3);
    mia.pone("productos", 5, nuevo).await.es(201);
}
