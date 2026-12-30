//! Escenarios de la spec 005: cada uno junta varios criterios, como en un día real.
//!
//! De `comun/` solo usa `Prueba`, que al terminar comprueba que el stock y las ventas cuadran. Todos
//! los datos son inventados y los montos esperados están calculados a mano. Todo lo que se vende, por
//! unidad o por kilo, va por su ruta.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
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

const MIA: &str = "0b0de6a0-0000-4000-8000-0000000005a1";
const VECINA: &str = "0b0de6a0-0000-4000-8000-0000000005b2";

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
    /// El número de la siguiente venta.
    ventas: Arc<AtomicU32>,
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

/// Un identificador de los que crea el celular.
fn id(n: u32) -> String {
    format!("5e5e5e00-0000-4000-8000-{n:012}")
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
        let base = Base::desde_grupos(grupo("mb_tienda", 6), grupo("mb_plataforma", 6));
        let ajustes = Ajustes {
            clave_pin: SecretString::from("clave-inventada-para-los-escenarios-reservados"),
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
        let mut orden =
            format!("INSERT INTO bodegas (id, nombre) VALUES ('{bodega}', 'Inventada');");
        for (rol, token, k) in [("dueno", &dueno, 1), ("vendedor", &vendedor, 2)] {
            orden += &format!(
                "WITH u AS (INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
                            VALUES ('{bodega}', '9005550{n}{k}', '{rol}', 'inventado') RETURNING id)
                 INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
                 SELECT '{bodega}', id, gen_random_uuid(), sha256('{token}') FROM u;"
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
            ventas: Arc::new(AtomicU32::new(1_000)),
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

    /// Vende unidades por la ruta, como el vendedor, al precio de ahora y con Yape. Lo que no cabe en
    /// una línea va en varias.
    async fn vende(&self, n: u32, cantidad: i64) {
        self.vende_en(n, cantidad, "unidad", |cuanto, precio| cuanto * precio)
            .await;
    }

    /// Lo mismo con uno por kilo: pesadas que suman esos gramos. Cada una se redondea al céntimo y la
    /// mitad sube.
    async fn vende_por_kilo(&self, n: u32, gramos: i64) {
        let importe = |cuanto, precio| (cuanto * precio + 500) / 1000;
        self.vende_en(n, gramos, "peso", importe).await;
    }

    async fn vende_en(&self, n: u32, cantidad: i64, modo: &str, importe: fn(i64, i64) -> i64) {
        let (campo, tope) = match modo {
            "peso" => ("gramos", 999_999),
            _ => ("cantidad", 9_999),
        };
        let consulta = format!(
            "SELECT precio::text FROM productos WHERE bodega_id = '{}' AND id = '{}'",
            self.bodega,
            id(n)
        );
        let precio: i64 = filas(&self.admin, consulta).await[0].parse().unwrap();
        let mut lineas = Vec::new();
        let mut falta = cantidad;
        let mut total = 0;
        while falta > 0 {
            let van = falta.min(tope);
            lineas.push(json!({
                "modo": modo, "producto_id": id(n), campo: van, "precio": precio,
            }));
            falta -= van;
            total += importe(van, precio);
        }
        let venta = self.ventas.fetch_add(1, Ordering::SeqCst);
        let reloj = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let reloj = i64::try_from(reloj.as_millis()).unwrap();
        let cuerpo = json!({
            "lineas": lineas, "pago": { "medio": "yape_plin" }, "total": total,
            "hora": reloj, "reloj": reloj,
        });
        let r = self.pone("ventas", venta, cuerpo).await.es(201);
        assert_eq!(r["id"], id(venta));
        assert_eq!(r["total"], total);
        assert_eq!(r["productos"].as_array().unwrap().len(), 1);
        assert_eq!(r["productos"][0]["id"], id(n));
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

    /// Los costos que se guardaron de un producto: `pagado/llegó forma`, en orden.
    async fn costos(&self, n: u32) -> Vec<String> {
        filas(
            &self.admin,
            format!(
                "SELECT pagado || '/' || cantidad || CASE WHEN por_kilo THEN ' kilo' ELSE ' unidad' END
                   FROM costos WHERE bodega_id = '{}' AND producto_id = '{}' ORDER BY version",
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
    /// tiene lo mismo que la base.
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
        // Cada venta del libro es de su línea, y ninguna quedó marcada: aquí nada sale raro.
        let sueltas = filas(
            &self.admin,
            format!(
                "SELECT m.id::text FROM movimientos_stock m
                   LEFT JOIN venta_lineas l ON l.bodega_id = m.bodega_id AND l.movimiento_id = m.id
                        AND l.producto_id = m.producto_id AND l.cantidad = -m.cambio
                        AND m.por_kilo = (l.modo <> 'unidad')
                  WHERE m.bodega_id = '{0}' AND m.tipo = 'venta' AND l.numero IS NULL
                 UNION ALL
                 SELECT id::text FROM ventas WHERE bodega_id = '{0}' AND marcas <> '{{}}'",
                self.bodega
            ),
        )
        .await;
        assert_eq!(sueltas, [""; 0], "las ventas no cuadran");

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

/// Una semana de un producto que compran el dueño y su vendedor, con ventas de por medio y con
/// respuestas que se pierden y se repiten días después (CA-2, 3, 4, 5, 7, 11, 14 y 17; CO-05 y
/// CO-08 con otros números).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_semana_del_yogur(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let yogur = id(1);
    let nuevo = con(datos("Yogur inventado", "unidad", 520), "stock", 8);
    let creado = json!({ "datos": nuevo, "costo": 410 });
    let r = t.pone_dueno("productos", 1, creado.clone()).await.es(201);
    assert_eq!(resumen(&r["producto"]), (8, true, 520, 1));
    assert_eq!(r["costo"], costo(410, 1));

    // Se venden 11 y solo había 8 anotados. Llegan 6 que anota el vendedor.
    t.vende(1, 11).await;
    let del_vendedor = llegada(&yogur, "unidad", 6);
    let r = t.pone("llegadas", 10, del_vendedor.clone()).await.es(201);
    assert_eq!(resumen(&r), (3, true, 520, 1));
    let visto = t.ve(1).await;
    assert_eq!(visto, json!({ "producto": r, "costo": costo(410, 1) }));

    // El dueño recibe 6 por S/ 25.05: cada uno sale a 4.175, que se ve como S/ 4.18.
    let del_dueno = json!({
        "llegada": con(llegada(&yogur, "unidad", 6), "precio", 540),
        "pagado": 2505, "proveedor": "  Lácteos   Inventados ",
    });
    let r = t
        .pone_dueno("llegadas", 11, del_dueno.clone())
        .await
        .es(201);
    assert_eq!(resumen(&r["producto"]), (9, true, 540, 2));
    assert_eq!(r["costo"], costo(2505, 6));
    let limpio = con(del_dueno.clone(), "proveedor", "Lácteos Inventados");
    let otra = sin_cambios!(t, t.pone_dueno("llegadas", 11, limpio)).es(200);
    assert_eq!(otra, r);
    t.cuadra().await;

    // Cambia el nombre y la app envía el costo que se ve: el exacto no se pierde.
    let renombrado = con(datos("Yogur inventado 1 L", "unidad", 540), "edicion", 2);
    let r = t
        .pone_dueno("productos", 1, json!({ "datos": renombrado, "costo": 418 }))
        .await
        .es(200);
    assert_eq!(resumen(&r["producto"]), (9, true, 540, 3));
    assert_eq!(r["costo"], costo(2505, 6));
    assert_eq!(t.costos(1).await, ["410/1 unidad", "2505/6 unidad"]);

    // Ahora corrige solo el costo. Dice cuál veía: sin eso, o con otro, no entra. No es una
    // edición ni sube la versión: el vendedor no se entera.
    let version = r["producto"]["version"].as_i64().unwrap();
    let solo_costo = con(datos("Yogur inventado 1 L", "unidad", 540), "edicion", 3);
    let solo_costo = json!({ "datos": solo_costo, "costo": 430 });
    let choque = sin_cambios!(t, t.pone_dueno("productos", 1, solo_costo.clone()));
    assert_eq!(choque.falla(409, "producto_cambiado"), r["producto"]);
    let otro_visto = con(solo_costo.clone(), "costo_visto", costo(410, 1));
    let choque = sin_cambios!(t, t.pone_dueno("productos", 1, otro_visto));
    assert_eq!(choque.falla(409, "producto_cambiado"), r["producto"]);
    let solo_costo = con(solo_costo, "costo_visto", costo(2505, 6));
    let r = t
        .pone_dueno("productos", 1, solo_costo.clone())
        .await
        .es(200);
    assert_eq!(resumen(&r["producto"]), (9, true, 540, 3));
    assert_eq!(r["costo"], costo(430, 1));
    assert_eq!(r["producto"]["version"].as_i64().unwrap(), version);
    let otra = sin_cambios!(t, t.pone_dueno("productos", 1, solo_costo)).es(200);
    assert_eq!(otra, r);
    t.cuadra().await;

    // Vuelve la señal y se repiten las dos llegadas: ni suman ni reviven el costo de antes.
    let repetida = sin_cambios!(t, t.pone("llegadas", 10, del_vendedor.clone())).es(200);
    assert_eq!(repetida, r["producto"]);
    let repetida = sin_cambios!(t, t.pone_dueno("llegadas", 11, del_dueno.clone())).es(200);
    assert_eq!(repetida, r);

    // El vendedor baja el precio. La llegada que traía el de antes ya no es la misma, y no lo
    // repone.
    let rebajado = con(datos("Yogur inventado 1 L", "unidad", 500), "edicion", 3);
    let r = t.pone("productos", 1, rebajado).await.es(200);
    assert_eq!(resumen(&r), (9, true, 500, 4));
    let choque = sin_cambios!(t, t.pone_dueno("llegadas", 11, del_dueno.clone()));
    assert_eq!(choque.falla(409, "ya_guardado"), r);
    assert_eq!(t.ve(1).await["costo"], costo(430, 1));

    // Otra compra igual a la anterior sí es otra compra. Después llega una sin lo pagado.
    let igual = json!({ "llegada": llegada(&yogur, "unidad", 6), "pagado": 2505 });
    let r = t.pone_dueno("llegadas", 12, igual).await.es(201);
    assert_eq!(resumen(&r["producto"]), (15, true, 500, 4));
    assert_eq!(r["costo"], costo(2505, 6));
    let sin_pago = json!({
        "llegada": con(llegada(&yogur, "unidad", 2), "precio", 500), "proveedor": "Don Inventado",
    });
    let r = t.pone_dueno("llegadas", 13, sin_pago.clone()).await.es(201);
    assert_eq!(resumen(&r["producto"]), (17, true, 500, 4));
    assert_eq!(r["costo"], costo(2505, 6));
    let con_pago = con(sin_pago, "pagado", 900);
    let choque = sin_cambios!(t, t.pone_dueno("llegadas", 13, con_pago));
    assert_eq!(choque.falla(409, "ya_guardado"), r["producto"]);

    // Y hasta el pedido con el que se creó, de hace una semana.
    let choque = sin_cambios!(t, t.pone_dueno("productos", 1, creado));
    assert_eq!(choque.falla(409, "producto_cambiado"), r["producto"]);

    t.cuadra().await;
    assert_eq!(
        t.libro(1).await,
        [
            "dueno correccion:al_crear unidad 8",
            "vendedor venta unidad -11",
            "vendedor llegada unidad 6",
            "dueno llegada unidad 6",
            "dueno llegada unidad 6",
            "dueno llegada unidad 2",
        ]
    );
    assert_eq!(
        t.costos(1).await,
        [
            "410/1 unidad",
            "2505/6 unidad",
            "430/1 unidad",
            "2505/6 unidad"
        ]
    );
    let compras = "SELECT concat_ws('|', right(id::text, 2), coalesce(proveedor, '-'),
                          coalesce(pagado::text, '-')) FROM compras ORDER BY id";
    assert_eq!(
        filas(&t.admin, compras.to_owned()).await,
        [
            "11|Lácteos Inventados|2505",
            "12|-|2505",
            "13|Don Inventado|-"
        ]
    );
    assert_eq!(
        t.bitacora(1).await,
        [
            "dueno costo_cambiado ->-",
            "dueno mercaderia_recibida 15>17",
            "dueno mercaderia_recibida 3>9",
            "dueno mercaderia_recibida 9>15",
            "dueno nombre_cambiado ->-",
            "dueno precio_cambiado 520>540",
            "dueno producto_creado ->520",
            "vendedor mercaderia_recibida -3>3",
            "vendedor precio_cambiado 540>500",
        ]
    );
}

/// El queso que se vendía por molde pasa a kilo y después vuelve, con pedidos de antes que llegan
/// tarde (CA-4, 5, 8, 9, 12, 14, 17 y 25).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_queso_pasa_a_kilo_y_vuelve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let queso = id(1);
    let nuevo = con(datos("Queso inventado", "unidad", 1290), "stock", 14);
    t.pone_dueno("productos", 1, json!({ "datos": nuevo, "costo": 935 }))
        .await
        .es(201);
    t.vende(1, 5).await;
    // 4 moldes por S/ 39.10: 9.775 cada uno, se ve S/ 9.78.
    let moldes = json!({ "llegada": llegada(&queso, "unidad", 4), "pagado": 3910 });
    t.pone_dueno("llegadas", 10, moldes.clone()).await.es(201);
    let malogrado = conteo(&queso, "unidad", 13, 12, Some("se_malogro"));
    let r = t.pone("correcciones", 20, malogrado.clone()).await.es(201);
    assert_eq!(resumen(&r), (12, true, 1290, 1));

    // Pasa a kilo, y el kilo cuesta justo lo mismo que se veía por molde: igual hay que guardarlo.
    let por_kilo = con(datos("Queso inventado", "kilo", 2450), "edicion", 1);
    let por_kilo = json!({ "datos": por_kilo, "costo": 978 });
    let r = t.pone_dueno("productos", 1, por_kilo.clone()).await.es(200);
    assert_eq!(resumen(&r["producto"]), (0, false, 2450, 2));
    assert_eq!(r["costo"], costo(978, 1000));
    let otra = sin_cambios!(t, t.pone_dueno("productos", 1, por_kilo)).es(200);
    assert_eq!(otra, r);
    t.cuadra().await;

    // Lo que ya estaba guardado por molde se reconoce, aunque ahora se venda por kilo.
    let repetida = sin_cambios!(t, t.pone_dueno("llegadas", 10, moldes.clone())).es(200);
    assert_eq!(repetida, r);
    let repetida = sin_cambios!(t, t.pone("correcciones", 20, malogrado.clone())).es(200);
    assert_eq!(repetida, r["producto"]);
    // Con la forma cambiada ya es otra cosa.
    let otra = json!({ "llegada": llegada(&queso, "kilo", 4), "pagado": 3910 });
    let choque = sin_cambios!(t, t.pone_dueno("llegadas", 10, otra));
    assert_eq!(choque.falla(409, "ya_guardado"), r["producto"]);
    // Y lo nuevo que venía por molde no entra como gramos.
    let choque = sin_cambios!(t, t.pone("llegadas", 11, llegada(&queso, "unidad", 3)));
    assert_eq!(choque.falla(409, "forma_cambiada"), r["producto"]);
    let vieja = conteo(&queso, "unidad", 0, 9, None);
    let choque = sin_cambios!(t, t.pone("correcciones", 21, vieja));
    assert_eq!(choque.falla(409, "forma_cambiada"), r["producto"]);

    // Es otra vez la primera vez que se cuenta: no pide motivo.
    let primero = conteo(&queso, "kilo", 0, 3250, None);
    let r = t.pone("correcciones", 21, primero).await.es(201);
    assert_eq!(resumen(&r), (3250, true, 2450, 2));
    // 5.4 kg por S/ 125.50: S/ 23.2407 el kilo, se ve S/ 23.24.
    let en_kilos = json!({ "llegada": llegada(&queso, "kilo", 5400), "pagado": 12550 });
    let r = t.pone_dueno("llegadas", 11, en_kilos.clone()).await.es(201);
    assert_eq!(resumen(&r["producto"]), (8650, true, 2450, 2));
    assert_eq!(r["costo"], costo(12550, 5400));
    let fresco = con(datos("Queso fresco inventado", "kilo", 2450), "edicion", 2);
    let r = t
        .pone_dueno("productos", 1, json!({ "datos": fresco, "costo": 2324 }))
        .await
        .es(200);
    assert_eq!(r["costo"], costo(12550, 5400));
    t.vende_por_kilo(1, 9000).await;
    t.cuadra().await;

    // El vendedor lo vuelve a poner por molde. Faltaban registrar 350 g, que también se dejan en
    // 0; reaparece el último costo por molde, no el primero ni el del kilo.
    let por_molde = con(
        datos("Queso fresco inventado", "unidad", 1350),
        "edicion",
        3,
    );
    let r = t.pone("productos", 1, por_molde).await.es(200);
    assert_eq!(resumen(&r), (0, false, 1350, 4));
    let visto = t.ve(1).await;
    assert_eq!(visto, json!({ "producto": r, "costo": costo(3910, 4) }));
    let repetida = sin_cambios!(t, t.pone_dueno("llegadas", 11, en_kilos)).es(200);
    assert_eq!(repetida, visto);
    let r = t
        .pone("llegadas", 12, llegada(&queso, "unidad", 7))
        .await
        .es(201);
    assert_eq!(resumen(&r), (7, true, 1350, 4));

    t.cuadra().await;
    assert_eq!(
        t.libro(1).await,
        [
            "dueno correccion:al_crear unidad 14",
            "vendedor venta unidad -5",
            "dueno llegada unidad 4",
            "vendedor correccion:se_malogro unidad -1",
            "dueno correccion:cambio_de_forma unidad -12",
            "vendedor correccion:primer_conteo kilo 3250",
            "dueno llegada kilo 5400",
            "vendedor venta kilo -9000",
            "vendedor correccion:cambio_de_forma kilo 350",
            "vendedor llegada unidad 7",
        ]
    );
    assert_eq!(
        t.costos(1).await,
        [
            "935/1 unidad",
            "3910/4 unidad",
            "978/1000 kilo",
            "12550/5400 kilo"
        ]
    );
    assert_eq!(
        t.bitacora(1).await,
        [
            "dueno costo_cambiado ->-",
            "dueno forma_de_venta_cambiada 0>1",
            "dueno mercaderia_recibida 3250>8650",
            "dueno mercaderia_recibida 9>13",
            "dueno nombre_cambiado ->-",
            "dueno precio_cambiado 1290>2450",
            "dueno producto_creado ->1290",
            "dueno stock_corregido 12>-",
            "vendedor forma_de_venta_cambiada 1>0",
            "vendedor mercaderia_recibida ->7",
            "vendedor precio_cambiado 2450>1350",
            "vendedor stock_corregido -350>-",
            "vendedor stock_corregido ->3250",
            "vendedor stock_corregido 13>12",
        ]
    );

    // Tres que pasan a kilo sin haberse contado de verdad: uno ya vendido, uno contado en 0 y uno
    // que nadie tocó.
    t.pone("productos", 2, datos("Papa inventada", "unidad", 90))
        .await
        .es(201);
    t.vende(2, 6).await;
    let en_cero = con(datos("Camote inventado", "unidad", 80), "stock", 0);
    t.pone("productos", 3, en_cero).await.es(201);
    t.pone("productos", 4, datos("Olluco inventado", "unidad", 70))
        .await
        .es(201);
    for (n, nombre, precio) in [
        (2, "Papa inventada", 350),
        (3, "Camote inventado", 280),
        (4, "Olluco inventado", 520),
    ] {
        let a_kilo = con(datos(nombre, "kilo", precio), "edicion", 1);
        let r = t.pone("productos", n, a_kilo).await.es(200);
        assert_eq!(resumen(&r), (0, false, precio, 2), "{nombre}");
    }
    t.cuadra().await;
    assert_eq!(
        t.libro(2).await,
        [
            "vendedor venta unidad -6",
            "vendedor correccion:cambio_de_forma unidad 6"
        ]
    );
    assert_eq!(
        t.libro(3).await,
        [
            "vendedor correccion:al_crear unidad 0",
            "vendedor correccion:cambio_de_forma unidad 0"
        ]
    );
    assert_eq!(t.libro(4).await, [""; 0]);
    let corregido = |anotado: Vec<String>| {
        anotado
            .into_iter()
            .filter(|fila| fila.contains("stock_corregido"))
            .collect::<Vec<_>>()
    };
    assert_eq!(corregido(t.bitacora(2).await), [""; 0]);
    assert_eq!(
        corregido(t.bitacora(3).await),
        ["vendedor stock_corregido 0>-"]
    );
    assert_eq!(corregido(t.bitacora(4).await), [""; 0]);
}

/// El inventario del domingo: dos personas cuentan, se equivocan, lo arreglan y repiten pedidos
/// (CA-5, 8, 9, 13, 14, 17 y 25).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_inventario_del_domingo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let atun = id(1);
    t.pone("productos", 1, datos("Atún inventado", "unidad", 610))
        .await
        .es(201);
    t.vende(1, 4).await;

    // La hoja se abrió antes de la venta. El rechazo no gasta el identificador.
    let sin_ver = conteo(&atun, "unidad", 0, 20, None);
    let choque = sin_cambios!(t, t.pone("correcciones", 20, sin_ver));
    let ahora = choque.falla(409, "stock_cambiado");
    assert_eq!(resumen(&ahora), (-4, false, 610, 1));
    let primero = conteo(&atun, "unidad", -4, 20, None);
    let r = t.pone("correcciones", 20, primero.clone()).await.es(201);
    assert_eq!(resumen(&r), (20, true, 610, 1));
    assert_eq!(
        sin_cambios!(t, t.pone("correcciones", 20, primero.clone())).es(200),
        r
    );
    // La diferencia es lo que se guardó: la misma, vista de otra forma, es el mismo pedido.
    let misma = conteo(&atun, "unidad", 0, 24, None);
    assert_eq!(
        sin_cambios!(t, t.pone("correcciones", 20, misma)).es(200),
        r
    );
    let con_motivo = conteo(&atun, "unidad", -4, 20, Some("conteo"));
    let choque = sin_cambios!(t, t.pone("correcciones", 20, con_motivo));
    assert_eq!(choque.falla(409, "ya_guardado"), r);

    // El otro celular tampoco sabía que ya estaba contado, aunque acierte cuánto había.
    let sin_motivo = conteo(&atun, "unidad", 20, 19, None);
    let choque = sin_cambios!(t, t.pone("correcciones", 21, sin_motivo));
    assert_eq!(choque.falla(409, "stock_cambiado"), r);

    // Se quitan 3 por error y se devuelven. Repetir la primera, con otra vez 20, no las quita.
    let perdidos = conteo(&atun, "unidad", 20, 17, Some("se_perdio"));
    t.pone("correcciones", 21, perdidos.clone()).await.es(201);
    let devueltos = conteo(&atun, "unidad", 17, 20, Some("mal_anotado"));
    let r = t.pone("correcciones", 22, devueltos).await.es(201);
    assert_eq!(resumen(&r), (20, true, 610, 1));
    assert_eq!(
        sin_cambios!(t, t.pone("correcciones", 21, perdidos)).es(200),
        r
    );

    // Contar y que cuadre también se anota, una vez.
    let cuadro = conteo(&atun, "unidad", 20, 20, Some("conteo"));
    let r = t.pone("correcciones", 23, cuadro.clone()).await.es(201);
    assert_eq!(resumen(&r), (20, true, 610, 1));
    assert_eq!(
        sin_cambios!(t, t.pone("correcciones", 23, cuadro)).es(200),
        r
    );

    // Un identificador de una corrección no sirve para una llegada, ni al revés.
    let choque = sin_cambios!(t, t.pone("llegadas", 20, llegada(&atun, "unidad", 24)));
    assert_eq!(choque.falla(409, "ya_guardado"), r);
    let r = t
        .pone("llegadas", 30, llegada(&atun, "unidad", 5))
        .await
        .es(201);
    let como_conteo = conteo(&atun, "unidad", 25, 30, Some("conteo"));
    let choque = sin_cambios!(t, t.pone("correcciones", 30, como_conteo));
    assert_eq!(choque.falla(409, "ya_guardado"), r);

    // Un `habia` imposible es solo uno que ya no es.
    for habia in [i64::MIN, i64::MIN + 1, -1, i64::MAX] {
        for hay in [0, 99_999] {
            let raro = conteo(&atun, "unidad", habia, hay, Some("conteo"));
            let choque = sin_cambios!(t, t.pone("correcciones", 24, raro.clone()));
            assert_eq!(choque.falla(409, "stock_cambiado"), r, "{habia} {hay}");
            let choque = sin_cambios!(t, t.pone("correcciones", 23, raro));
            assert_eq!(choque.falla(409, "ya_guardado"), r, "{habia} {hay}");
        }
    }
    t.cuadra().await;
    assert_eq!(
        t.libro(1).await,
        [
            "vendedor venta unidad -4",
            "vendedor correccion:primer_conteo unidad 24",
            "vendedor correccion:se_perdio unidad -3",
            "vendedor correccion:mal_anotado unidad 3",
            "vendedor correccion:conteo unidad 0",
            "vendedor llegada unidad 5",
        ]
    );
    assert_eq!(
        t.bitacora(1).await,
        [
            "vendedor mercaderia_recibida 20>25",
            "vendedor producto_creado ->610",
            "vendedor stock_corregido ->20",
            "vendedor stock_corregido 17>20",
            "vendedor stock_corregido 20>17",
            "vendedor stock_corregido 20>20",
        ]
    );

    // El tope es de lo que se escribe, no de la suma: en el depósito puede haber más, y de ahí se
    // corrige. Se prueba con las dos formas de vender.
    for (n, forma, tope, llega) in [
        (2, "unidad", 99_999, 9_999),
        (3, "kilo", 9_999_999, 999_999),
    ] {
        let producto = id(n);
        let lleno = con(datos("Arroz inventado", forma, 480), "stock", tope);
        t.pone("productos", n, lleno).await.es(201);
        let r = t
            .pone("llegadas", 40 + n, llegada(&producto, forma, llega))
            .await
            .es(201);
        assert_eq!(resumen(&r), (tope + llega, true, 480, 1));
        let de_mas = conteo(&producto, forma, tope + llega, tope + 1, Some("conteo"));
        sin_cambios!(t, t.pone("correcciones", 50 + n, de_mas)).falla(422, "cantidad_invalida");
        let mucho = llegada(&producto, forma, llega + 1);
        sin_cambios!(t, t.pone("llegadas", 60 + n, mucho)).falla(422, "cantidad_invalida");
        let bien = conteo(&producto, forma, tope + llega, tope, Some("uso_propio"));
        let r = t.pone("correcciones", 50 + n, bien).await.es(201);
        assert_eq!(resumen(&r), (tope, true, 480, 1));

        // Se acaba todo: 0 y contado. Un primer conteo ya no corresponde.
        if forma == "kilo" {
            t.vende_por_kilo(n, tope).await;
        } else {
            t.vende(n, tope).await;
        }
        let sin_motivo = conteo(&producto, forma, 0, 3, None);
        let choque = sin_cambios!(t, t.pone("correcciones", 70 + n, sin_motivo));
        let ahora = choque.falla(409, "stock_cambiado");
        assert_eq!(resumen(&ahora), (0, true, 480, 1));
    }
    t.cuadra().await;
}

/// El dueño y el vendedor anotan lo mismo sin saberlo, y la bodega de al lado usa los mismos
/// identificadores (CA-5, 7, 11, 13, 14 y 15).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_dueno_el_vendedor_y_la_vecina(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let (t, vecina) = (mundo.tienda(MIA, 1).await, mundo.tienda(VECINA, 2).await);
    let (aceite, solo_vecina) = (id(1), id(9));

    // El mismo identificador en las dos bodegas son dos productos.
    let nuevo = con(datos("Aceite inventado", "unidad", 890), "stock", 21);
    t.pone_dueno("productos", 1, json!({ "datos": nuevo, "costo": 702 }))
        .await
        .es(201);
    let suyo = con(datos("Vela inventada", "unidad", 150), "stock", 33);
    vecina
        .pone_dueno("productos", 1, json!({ "datos": suyo, "costo": 61 }))
        .await
        .es(201);
    vecina
        .pone_dueno(
            "productos",
            9,
            json!({ "datos": datos("Fósforo inventado", "unidad", 40) }),
        )
        .await
        .es(201);
    let suya = json!({ "llegada": llegada(&aceite, "unidad", 12), "pagado": 700 });
    vecina.pone_dueno("llegadas", 10, suya).await.es(201);
    let foto_vecina = vecina.foto().await;

    // El vendedor anota lo que llegó y pone un precio bajo el costo: se acepta.
    let del_vendedor = con(llegada(&aceite, "unidad", 10), "precio", 640);
    let r = t.pone("llegadas", 10, del_vendedor.clone()).await.es(201);
    assert_eq!(resumen(&r), (31, true, 640, 2));
    assert_eq!(t.ve(1).await["costo"], costo(702, 1));
    // Repetir la llegada no la completa: ni suma otra vez ni cambia el costo. Para eso hay otra ruta (spec 023).
    for cuerpo in [
        json!({ "llegada": del_vendedor, "pagado": 7100 }),
        json!({ "llegada": del_vendedor, "proveedor": "Don Inventado" }),
    ] {
        let choque = sin_cambios!(t, t.pone_dueno("llegadas", 10, cuerpo));
        assert_eq!(choque.falla(409, "ya_guardado"), r);
    }
    // Sin decir nada más, es la misma.
    let sin_decir = json!({ "llegada": del_vendedor });
    let repetida = sin_cambios!(t, t.pone_dueno("llegadas", 10, sin_decir)).es(200);
    assert_eq!(repetida["producto"], r);

    // Un vendedor que repite la del dueño recibe lo mismo que si fuera suya: nada le dice que hubo un pago.
    for (n, cuerpo) in [
        (
            11,
            json!({ "llegada": llegada(&aceite, "unidad", 7), "pagado": 5005 }),
        ),
        (12, json!({ "llegada": llegada(&aceite, "unidad", 7) })),
    ] {
        let r = t.pone_dueno("llegadas", n, cuerpo.clone()).await.es(201);
        let repite = llegada(&aceite, "unidad", 7);
        let repetida = sin_cambios!(t, t.pone("llegadas", n, repite)).es(200);
        assert_eq!(repetida, r["producto"]);
        assert_eq!(
            sin_cambios!(t, t.pone_dueno("llegadas", n, cuerpo)).es(200),
            r
        );
    }
    assert_eq!(t.ve(1).await["costo"], costo(5005, 7));

    // El vendedor no entra a lo del dueño, exista o no lo que pide, ni para repetir lo suyo.
    let mut negado = Vec::new();
    for n in [1, 9, 99] {
        let ruta = format!("/v1/dueno/productos/{}", id(n));
        negado.push(sin_cambios!(t, t.pedir(&t.vendedor, "GET", &ruta, None)));
        let otro = con(datos("Aceite inventado", "unidad", 640), "edicion", 2);
        let cuerpo = json!({ "datos": otro, "costo": 1 });
        negado.push(sin_cambios!(
            t,
            t.pedir(&t.vendedor, "PUT", &ruta, Some(cuerpo))
        ));
    }
    for n in [10, 11, 99] {
        let ruta = format!("/v1/dueno/llegadas/{}", id(n));
        let cuerpo = json!({ "llegada": llegada(&aceite, "unidad", 7), "pagado": 5005 });
        negado.push(sin_cambios!(
            t,
            t.pedir(&t.vendedor, "PUT", &ruta, Some(cuerpo))
        ));
    }
    for respuesta in negado {
        assert_eq!(
            respuesta.es(403),
            json!({ "codigo": "solo_dueno", "mensaje": "Eso solo lo puede ver el dueño." })
        );
    }
    // Tampoco cuela un costo por la suya.
    let con_costo = con(datos("Aceite inventado", "unidad", 640), "costo", 1);
    sin_cambios!(t, t.pone("productos", 1, con_costo)).falla(400, "pedido_invalido");
    let con_pago = con(llegada(&aceite, "unidad", 7), "pagado", 1);
    sin_cambios!(t, t.pone("llegadas", 13, con_pago)).falla(400, "pedido_invalido");

    // Cuando el vendedor edita, el costo exacto sigue ahí: 5005 entre 7.
    let editado = con(datos("Aceite inventado 1 L", "unidad", 930), "edicion", 2);
    let r = t.pone("productos", 1, editado).await.es(200);
    assert_eq!(resumen(&r), (45, true, 930, 3));
    let visto = t.ve(1).await;
    assert_eq!(visto, json!({ "producto": r, "costo": costo(5005, 7) }));
    assert_eq!(t.costos(1).await, ["702/1 unidad", "5005/7 unidad"]);

    // Lo de la vecina no existe aquí, ni para el dueño.
    let ruta = format!("/v1/dueno/productos/{solo_vecina}");
    let ajeno = sin_cambios!(t, t.pedir(&t.dueno, "GET", &ruta, None));
    ajeno.falla(404, "producto_no_existe");
    let ajena = json!({ "llegada": llegada(&solo_vecina, "unidad", 3), "pagado": 90 });
    sin_cambios!(t, t.pone_dueno("llegadas", 14, ajena)).falla(404, "producto_no_existe");
    let ajena = conteo(&solo_vecina, "unidad", 0, 3, None);
    sin_cambios!(t, t.pone("correcciones", 15, ajena)).falla(404, "producto_no_existe");

    assert_eq!(vecina.foto().await, foto_vecina);
    let suyo = vecina.ve(1).await;
    assert_eq!(resumen(&suyo["producto"]), (45, true, 150, 1));
    assert_eq!(suyo["costo"], costo(700, 12));
    t.cuadra().await;
    vecina.cuadra().await;
}

/// Sábado a mediodía: llegan pedidos repetidos y contradictorios mientras se vende y otro celular
/// baja los cambios (CA-4, 5, 6, 7, 9, 14 y 16).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_sabado_a_mediodia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let cerveza = id(1);
    let nuevo = con(datos("Cerveza inventada", "unidad", 650), "stock", 30);
    t.pone_dueno("productos", 1, json!({ "datos": nuevo, "costo": 480 }))
        .await
        .es(201);

    let mut todos = JoinSet::new();
    let lanzar =
        |todos: &mut JoinSet<(String, u16, Value)>, clave: String, dueno, que, n, cuerpo| {
            let t = t.clone();
            todos.spawn(async move {
                let r = if dueno {
                    t.pone_dueno(que, n, cuerpo).await
                } else {
                    t.pone(que, n, cuerpo).await
                };
                (clave, r.estado, r.cuerpo)
            });
        };
    // Ocho llegadas de 1 a 8, tres veces cada una. Las pares las paga el dueño, a 100 y pico.
    for _ in 0..3 {
        for n in 1..=8_i64 {
            let cuerpo = llegada(&cerveza, "unidad", n);
            let dueno = n % 2 == 0;
            let cuerpo = if dueno {
                json!({ "llegada": cuerpo, "pagado": 100 * n + 1 })
            } else {
                cuerpo
            };
            let id = 10 + u32::try_from(n).unwrap();
            lanzar(
                &mut todos,
                format!("llegada {n}"),
                dueno,
                "llegadas",
                id,
                cuerpo,
            );
        }
    }
    // Un mismo identificador con dos cantidades: entra una.
    for cantidad in [40, 50] {
        let cuerpo = llegada(&cerveza, "unidad", cantidad);
        lanzar(
            &mut todos,
            "contradictoria".into(),
            false,
            "llegadas",
            30,
            cuerpo,
        );
    }
    // Tres cuentan a la vez desde lo que había al empezar: entra una como mucho.
    for (n, hay) in [(40, 25), (41, 26), (42, 27)] {
        let cuerpo = conteo(&cerveza, "unidad", 30, hay, Some("conteo"));
        lanzar(
            &mut todos,
            "conteo".into(),
            false,
            "correcciones",
            n,
            cuerpo,
        );
    }
    // Dos cambian el nombre desde la misma edición. Mover el stock no estorba a quien edita.
    for nombre in ["Cerveza inventada rubia", "Cerveza inventada negra"] {
        let cuerpo = con(datos(nombre, "unidad", 650), "edicion", 1);
        lanzar(&mut todos, "edición".into(), false, "productos", 1, cuerpo);
    }
    for _ in 0..5 {
        let t = t.clone();
        todos.spawn(async move {
            t.vende(1, 2).await;
            ("venta".into(), 201, Value::Null)
        });
    }
    let bajando = {
        let t = t.clone();
        tokio::spawn(async move {
            for _ in 0..15 {
                t.baja_una_pagina().await;
            }
        })
    };

    let mut estados: BTreeMap<String, Vec<u16>> = BTreeMap::new();
    let mut esperado = 30 + 36 - 10;
    while let Some(respuesta) = todos.join_next().await {
        let (clave, estado, cuerpo) = respuesta.unwrap();
        if clave == "conteo" && estado == 201 {
            // Solo pudo entrar si nada se había movido: lo que quedó es lo que contó.
            esperado += cuerpo["stock"].as_i64().unwrap() - 30;
        }
        match (clave.as_str(), estado) {
            ("contradictoria", 409) => assert_eq!(cuerpo["codigo"], "ya_guardado"),
            ("conteo", 409) => assert_eq!(cuerpo["codigo"], "stock_cambiado"),
            ("edición", 409) => assert_eq!(cuerpo["codigo"], "producto_cambiado"),
            _ => {}
        }
        estados.entry(clave).or_default().push(estado);
    }
    bajando.await.unwrap();
    for (clave, estados) in &mut estados {
        estados.sort_unstable();
        match clave.as_str() {
            "venta" => assert_eq!(*estados, [201; 5]),
            "contradictoria" => assert_eq!(*estados, [201, 409]),
            "edición" => assert_eq!(*estados, [200, 409]),
            "conteo" => assert!(
                matches!(estados[..], [201, 409, 409] | [409, 409, 409]),
                "{estados:?}"
            ),
            _ => assert_eq!(*estados, [200, 200, 201], "{clave}"),
        }
    }
    let libro = t.libro(1).await;
    let contradictoria = libro
        .iter()
        .find(|fila| fila.ends_with(" 40") || fila.ends_with(" 50"));
    esperado += if contradictoria.unwrap().ends_with("40") {
        40
    } else {
        50
    };
    let ahora = t.ve(1).await;
    assert_eq!(resumen(&ahora["producto"]), (esperado, true, 650, 2));
    t.cuadra().await;

    // Vale el costo de la última llegada pagada que entró.
    let ultima = filas(
        &t.admin,
        "SELECT m.cambio::text FROM movimientos_stock m JOIN compras c USING (bodega_id, id)
          WHERE c.pagado IS NOT NULL ORDER BY m.version DESC LIMIT 1"
            .to_owned(),
    )
    .await;
    let ultima: i64 = ultima[0].parse().unwrap();
    assert_eq!(ahora["costo"], costo(100 * ultima + 1, ultima));

    // Sin nada más moviéndose, de tres que cuentan a la vez entra uno, y solo ese cuenta. Dos
    // precios a la vez: valen los dos, y queda el último.
    let mut todos = JoinSet::new();
    for (n, hay) in [(50, 61), (51, 62), (52, 63)] {
        let cuerpo = conteo(&cerveza, "unidad", esperado, hay, Some("conteo"));
        lanzar(
            &mut todos,
            "conteo".into(),
            false,
            "correcciones",
            n,
            cuerpo,
        );
    }
    let mut entraron = Vec::new();
    while let Some(respuesta) = todos.join_next().await {
        let (_, estado, cuerpo) = respuesta.unwrap();
        if estado == 201 {
            entraron.push(cuerpo["stock"].as_i64().unwrap());
        } else {
            assert_eq!((estado, &cuerpo["codigo"]), (409, &json!("stock_cambiado")));
        }
    }
    assert_eq!(entraron.len(), 1, "{entraron:?}");
    let mut todos = JoinSet::new();
    for (n, precio) in [(60, 670), (61, 690)] {
        let cuerpo = con(llegada(&cerveza, "unidad", 1), "precio", precio);
        lanzar(&mut todos, "precio".into(), false, "llegadas", n, cuerpo);
    }
    let mut ultimo = Value::Null;
    while let Some(respuesta) = todos.join_next().await {
        let (_, estado, cuerpo) = respuesta.unwrap();
        assert_eq!(estado, 201, "{cuerpo}");
        if ultimo.is_null() || cuerpo["version"].as_i64() > ultimo["version"].as_i64() {
            ultimo = cuerpo;
        }
    }
    let ahora = t.ve(1).await;
    assert_eq!(ahora["producto"], ultimo);
    let precio = ultimo["precio"].as_i64().unwrap();
    assert_eq!(resumen(&ultimo), (entraron[0] + 2, true, precio, 4));
    t.cuadra().await;
}

/// Crear productos con mala señal: el pedido se repite cuando el producto ya se vendió, se recibió
/// o se corrigió (CA-7, 9, 10, 11, 13, 14, 17 y 25).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn crear_con_mala_senal(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mundo = Mundo::nuevo(&conexion);
    let t = mundo.tienda(MIA, 1).await;
    let (galleta, sal, fideo) = (id(1), id(2), id(3));
    let sin_stock = con(
        datos("Galleta inventada", "unidad", 110),
        "codigo",
        "7750000000014",
    );
    let nueva = con(sin_stock.clone(), "stock", 36);
    let creada = json!({ "datos": nueva, "costo": 75 });
    let r = t.pone_dueno("productos", 1, creada.clone()).await.es(201);
    assert_eq!(resumen(&r["producto"]), (36, true, 110, 1));
    assert_eq!(r["costo"], costo(75, 1));

    // Antes de que se repita: se venden 5, llegan 12 y se cuenta uno menos.
    t.vende(1, 5).await;
    t.pone("llegadas", 10, llegada(&galleta, "unidad", 12))
        .await
        .es(201);
    let contado = conteo(&galleta, "unidad", 43, 42, Some("se_perdio"));
    let ahora = t.pone("correcciones", 20, contado).await.es(201);
    assert_eq!(resumen(&ahora), (42, true, 110, 1));
    let r = sin_cambios!(t, t.pone_dueno("productos", 1, creada.clone())).es(200);
    assert_eq!(r, json!({ "producto": ahora, "costo": costo(75, 1) }));
    let sin_costo = json!({ "datos": nueva });
    assert_eq!(
        sin_cambios!(t, t.pone_dueno("productos", 1, sin_costo)).es(200),
        r
    );
    assert_eq!(
        sin_cambios!(t, t.pone("productos", 1, nueva.clone())).es(200),
        ahora
    );
    // Lo que se compara es con cuánto se creó, no cuánto hay.
    for datos in [
        sin_stock.clone(),
        con(sin_stock.clone(), "stock", 42),
        con(sin_stock.clone(), "stock", 0),
    ] {
        let choque = sin_cambios!(t, t.pone("productos", 1, datos));
        assert_eq!(choque.falla(409, "producto_cambiado"), ahora);
    }
    // Editar con la edición de antes sirve si solo se movió el stock; con stock no se edita.
    let con_todo = con(nueva.clone(), "edicion", 1);
    sin_cambios!(t, t.pone("productos", 1, con_todo)).falla(400, "pedido_invalido");
    let editada = con(sin_stock.clone(), "edicion", 1);
    let subida = con(editada.clone(), "precio", 120);
    let r = t.pone("productos", 1, subida.clone()).await.es(200);
    assert_eq!(resumen(&r), (42, true, 120, 2));
    // Con la edición vieja, un costo distinto no entra aunque lo demás sea igual.
    let viejo = json!({ "datos": subida, "costo": 80 });
    let choque = sin_cambios!(t, t.pone_dueno("productos", 1, viejo.clone()));
    assert_eq!(choque.falla(409, "producto_cambiado"), r);
    let viejo = con(viejo, "costo_visto", costo(75, 1));
    let choque = sin_cambios!(t, t.pone_dueno("productos", 1, viejo));
    assert_eq!(choque.falla(409, "producto_cambiado"), r);
    // 100 por S/ 0.30: menos de un céntimo cada una. Un céntimo sí es otro costo.
    let regalo = json!({ "llegada": llegada(&galleta, "unidad", 100), "pagado": 30 });
    let r = t.pone_dueno("llegadas", 11, regalo).await.es(201);
    assert_eq!(r["costo"], costo(30, 100));
    let un_centimo = con(con(sin_stock.clone(), "precio", 120), "edicion", 2);
    let un_centimo = json!({ "datos": un_centimo, "costo": 1 });
    let choque = sin_cambios!(t, t.pone_dueno("productos", 1, un_centimo.clone()));
    assert_eq!(choque.falla(409, "producto_cambiado"), r["producto"]);
    let un_centimo = con(un_centimo, "costo_visto", costo(30, 100));
    let r = t.pone_dueno("productos", 1, un_centimo).await.es(200);
    assert_eq!(resumen(&r["producto"]), (142, true, 120, 2));
    assert_eq!(r["costo"], costo(1, 1));
    let choque = sin_cambios!(t, t.pone_dueno("productos", 1, creada));
    assert_eq!(choque.falla(409, "producto_cambiado"), r["producto"]);
    t.cuadra().await;

    // Se crea otro con el código de la galleta: no queda ni el stock ni el costo a medias, y el
    // mismo identificador sirve después. Se crea en 0, que no es lo mismo que sin contar.
    let repetido = con(con(sin_stock, "nombre", "Sal inventada"), "stock", 15);
    let choque = sin_cambios!(
        t,
        t.pone_dueno("productos", 2, json!({ "datos": repetido, "costo": 90 }))
    );
    assert_eq!(choque.falla(409, "codigo_repetido"), r["producto"]);
    let sin_contar = datos("Sal inventada", "unidad", 160);
    let en_cero = con(sin_contar.clone(), "stock", 0);
    let r = t.pone("productos", 2, en_cero.clone()).await.es(201);
    assert_eq!(resumen(&r), (0, true, 160, 1));
    assert_eq!(sin_cambios!(t, t.pone("productos", 2, en_cero)).es(200), r);
    let choque = sin_cambios!(t, t.pone("productos", 2, sin_contar));
    assert_eq!(choque.falla(409, "producto_cambiado"), r);
    let sin_motivo = conteo(&sal, "unidad", 0, 4, None);
    let choque = sin_cambios!(t, t.pone("correcciones", 21, sin_motivo));
    assert_eq!(choque.falla(409, "stock_cambiado"), r);

    // Y uno que nadie contó al crearlo: eso no cambia porque después se cuente.
    let sin_contar = datos("Fideo inventado", "unidad", 310);
    let en_cero = con(sin_contar.clone(), "stock", 0);
    let r = t.pone("productos", 3, sin_contar.clone()).await.es(201);
    assert_eq!(resumen(&r), (0, false, 310, 1));
    let choque = sin_cambios!(t, t.pone("productos", 3, en_cero.clone()));
    assert_eq!(choque.falla(409, "producto_cambiado"), r);
    let r = t
        .pone("correcciones", 22, conteo(&fideo, "unidad", 0, 0, None))
        .await
        .es(201);
    assert_eq!(resumen(&r), (0, true, 310, 1));
    assert_eq!(
        sin_cambios!(t, t.pone("productos", 3, sin_contar.clone())).es(200),
        r
    );
    let choque = sin_cambios!(t, t.pone("productos", 3, en_cero));
    assert_eq!(choque.falla(409, "producto_cambiado"), r);
    let r = t
        .pone("llegadas", 12, llegada(&fideo, "unidad", 9))
        .await
        .es(201);
    assert_eq!(
        sin_cambios!(t, t.pone("productos", 3, sin_contar)).es(200),
        r
    );

    t.cuadra().await;
    assert_eq!(
        t.bitacora(1).await,
        [
            "dueno costo_cambiado ->-",
            "dueno mercaderia_recibida 42>142",
            "dueno producto_creado ->110",
            "vendedor mercaderia_recibida 31>43",
            "vendedor precio_cambiado 110>120",
            "vendedor stock_corregido 43>42",
        ]
    );
    assert_eq!(
        t.costos(1).await,
        ["75/1 unidad", "30/100 unidad", "1/1 unidad"]
    );
    assert_eq!(t.libro(2).await, ["vendedor correccion:al_crear unidad 0"]);
    assert_eq!(t.bitacora(2).await, ["vendedor producto_creado ->160"]);
    assert_eq!(
        t.bitacora(3).await,
        [
            "vendedor mercaderia_recibida 0>9",
            "vendedor producto_creado ->310",
            "vendedor stock_corregido ->0",
        ]
    );
}
