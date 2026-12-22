//! Guardar un producto y bajar lo que cambió, por las rutas y con la base en marcha (spec 004,
//! CA-1 a CA-9; `contrato/valores.md`).
//!
//! En la bodega `0b0de6a0-…-00000000000a` los códigos propios son 2413860000017, …024, …031.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::{JoinHandle, JoinSet};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";

const CODIGO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"codigo_invalido","mensaje":"Ese código está incompleto o tiene un número mal. Revísalo, o déjalo vacío y la app crea uno."}"#,
);
const DE_OTRA_TIENDA: Fallo = (
    422,
    r#"{"codigo":"codigo_de_otra_tienda","mensaje":"Ese código lo puso otra tienda y puede repetirse. Déjalo vacío y la app crea uno."}"#,
);
const NOMBRE_DE_PRODUCTO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"nombre_de_producto_invalido","mensaje":"Escribe el nombre del producto con letras o números, 60 como máximo."}"#,
);
const PRECIO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"precio_invalido","mensaje":"El precio va de S/ 0.01 a S/ 99999.99."}"#,
);
const PRODUCTO_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"producto_no_existe","mensaje":"Ese producto ya no está en tu bodega."}"#,
);
/// Los dos 409: código y mensaje. Su cuerpo lleva además el producto que choca.
const CODIGO_REPETIDO: (&str, &str) = (
    "codigo_repetido",
    "Otro de tus productos ya tiene ese código.",
);
const PRODUCTO_CAMBIADO: (&str, &str) = (
    "producto_cambiado",
    "Este producto cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.",
);

fn id(n: u32) -> String {
    format!("94094c70-0000-4000-8000-{n:012}")
}

/// Un producto por unidad, como lo devuelve la API.
fn producto(n: u32, codigo: &str, nombre: &str, precio: i64, version: i64, edicion: i32) -> Value {
    json!({
        "id": id(n), "codigo": codigo, "nombre": nombre, "se_vende_por": "unidad",
        "precio": precio, "version": version, "edicion": edicion,
    })
}

fn con(mut cuerpo: Value, campo: &str, valor: impl Into<Value>) -> Value {
    cuerpo[campo] = valor.into();
    cuerpo
}

#[track_caller]
fn choque(respuesta: &Respuesta, (codigo, mensaje): (&str, &str), producto: &Value) {
    assert_eq!(
        respuesta.json(409),
        json!({ "codigo": codigo, "mensaje": mensaje, "producto": producto })
    );
}

/// Una bodega con su dueño y su sesión, sin calcular ningún PIN.
async fn tienda(prueba: &Prueba) -> (Router, String) {
    prueba.cuenta(BODEGA, CELULAR).await;
    let token = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    (prueba.servidor(CLAVE), token)
}

/// `versión | códigos propios usados | productos | anotaciones` de la bodega.
async fn estado(prueba: &Prueba) -> String {
    prueba
        .filas(&format!(
            "SELECT concat_ws('|', version, codigos_propios,
                              (SELECT count(*) FROM productos WHERE bodega_id = b.id),
                              (SELECT count(*) FROM bitacora WHERE bodega_id = b.id))
               FROM bodegas b WHERE id = '{BODEGA}'"
        ))
        .await
        .remove(0)
}

async fn bajar(app: &Router, token: &str, desde: i64) -> (Vec<Value>, bool) {
    let ruta = format!("/v1/productos?desde={desde}");
    let cuerpo = pedir(app, "GET", &ruta, Some(token), None).await.json(200);
    let productos = cuerpo["productos"].as_array().unwrap().clone();
    (productos, cuerpo["hay_mas"].as_bool().unwrap())
}

fn version(producto: &Value) -> i64 {
    producto["version"].as_i64().unwrap()
}

fn texto<'a>(producto: &'a Value, campo: &str) -> &'a str {
    producto[campo].as_str().unwrap()
}

// --- Cruces ---

/// Una transacción ajena al servidor, para tomar candados.
async fn desde_fuera(prueba: &Prueba) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let fuera = PgPool::connect(&prueba.url("mb_migra")).await.unwrap();
    fuera.begin().await.unwrap()
}

/// Espera a que `cuantos` pedidos estén detenidos en un candado, o a que alguno termine. Da
/// `true` en el primer caso.
async fn detenidos<T>(prueba: &Prueba, cuantos: usize, pedidos: &[JoinHandle<T>]) -> bool {
    let consulta = "SELECT count(*)::text FROM pg_stat_activity
                     WHERE datname = current_database() AND usename = 'mb_tienda'
                       AND wait_event_type = 'Lock'";
    let inicio = Instant::now();
    // Menos que el plazo de la base: al soltar, los detenidos todavía esperan.
    while inicio.elapsed() < Duration::from_secs(2) {
        if prueba.filas(consulta).await[0].parse::<usize>().unwrap() >= cuantos {
            return true;
        }
        if pedidos.iter().any(JoinHandle::is_finished) {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    false
}

fn lanzar(app: &Router, token: &str, n: u32, cuerpo: Value) -> JoinHandle<Respuesta> {
    let (app, token) = (app.clone(), token.to_owned());
    tokio::spawn(async move { guardar(&app, &token, &id(n), cuerpo).await })
}

/// Guarda todos a la vez, y asegura el cruce: toma desde fuera el candado de la bodega y solo
/// lo suelta cuando ya hay tantos detenidos en él como conexiones tiene `mb_tienda`.
async fn a_la_vez(
    prueba: &Prueba,
    app: &Router,
    pedidos: Vec<(&str, u32, Value)>,
) -> Vec<Respuesta> {
    let mut candado = desde_fuera(prueba).await;
    sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let cuantos = pedidos.len().min(4);
    let juntos: Vec<_> = pedidos
        .into_iter()
        .map(|(token, n, cuerpo)| lanzar(app, token, n, cuerpo))
        .collect();
    let cruzados = detenidos(prueba, cuantos, &juntos).await;
    candado.rollback().await.unwrap();
    let mut respuestas = Vec::new();
    for pedido in juntos {
        respuestas.push(pedido.await.unwrap());
    }
    assert!(cruzados, "los pedidos no llegaron a cruzarse");
    respuestas
}

/// Los estados, de menor a mayor.
fn estados(respuestas: &[Respuesta]) -> Vec<u16> {
    let mut estados: Vec<u16> = respuestas.iter().map(|r| r.estado).collect();
    estados.sort_unstable();
    estados
}

// --- CA-1 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_crear_y_repetir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;

    let creado = producto(1, "7751271021975", "Leche Gloria 400 g", 450, 1, 1);
    assert_eq!(
        guardar(&app, &token, &id(1), leche()).await.json(201),
        creado
    );
    assert_eq!(estado(&prueba).await, "1|0|1|1");

    // El mismo pedido, o los mismos datos escritos de otra forma y con cualquier edición.
    let foto = prueba.foto(None).await;
    let escrito = datos(Some("775 1271-021975"), "  Leche   Gloria 400 g ", 450);
    for cuerpo in [
        leche(),
        escrito,
        con(leche(), "edicion", 1),
        con(leche(), "edicion", 7),
    ] {
        let respuesta = guardar(&app, &token, &id(1), cuerpo.clone()).await;
        assert_eq!(respuesta.json(200), creado, "{cuerpo}");
        assert_eq!(prueba.foto(None).await, foto, "{cuerpo}");
    }
    assert_eq!(
        listar(&app, &token).await.json(200),
        json!({ "productos": [creado], "hay_mas": false })
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_veinte_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;

    // Con su código de fábrica, y sin código: los reintentos tampoco gastan uno propio.
    let pan = datos(None, "Pan francés", 30);
    for (n, cuerpo, codigo, despues) in [
        (1, leche(), "7751271021975", "1|0|1|1"),
        (2, pan, "2413860000017", "2|1|2|2"),
    ] {
        let pedidos = vec![(token.as_str(), n, cuerpo); 20];
        let respuestas = a_la_vez(&prueba, &app, pedidos).await;
        let mut esperados = vec![200; 19];
        esperados.push(201);
        assert_eq!(estados(&respuestas), esperados, "{}", respuestas[0].texto);
        let primero = respuestas[0].json(respuestas[0].estado);
        assert_eq!(primero["codigo"], codigo);
        assert_eq!(primero["edicion"], 1);
        for respuesta in &respuestas {
            assert_eq!(respuesta.json(respuesta.estado), primero);
        }
        assert_eq!(estado(&prueba).await, despues);
    }
}

// --- CA-2 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_editar_y_chocar_desde_dos_celulares(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    let con_precio =
        |precio: i64, edicion: i32| con(con(leche(), "precio", precio), "edicion", edicion);
    let de_leche = |precio, version, edicion| {
        let nombre = "Leche Gloria 400 g";
        producto(1, "7751271021975", nombre, precio, version, edicion)
    };
    guardar(&app, &token, &id(1), leche()).await.json(201);

    let respuesta = guardar(&app, &token, &id(1), con_precio(480, 1)).await;
    assert_eq!(respuesta.json(200), de_leche(480, 2, 2));
    let foto = prueba.foto(None).await;
    let repetido = guardar(&app, &token, &id(1), con_precio(480, 1)).await;
    assert_eq!(repetido.json(200), de_leche(480, 2, 2));
    assert_eq!(prueba.foto(None).await, foto, "repetir no cambia nada");

    // Datos distintos sin la edición actual.
    let sin_edicion = con(leche(), "precio", 490);
    for cuerpo in [
        sin_edicion,
        con_precio(490, 0),
        con_precio(490, 1),
        con_precio(490, 3),
    ] {
        let respuesta = guardar(&app, &token, &id(1), cuerpo).await;
        choque(&respuesta, PRODUCTO_CAMBIADO, &de_leche(480, 2, 2));
    }
    assert_eq!(prueba.foto(None).await, foto);

    let precios = [500, 520];
    let pedidos = vec![
        (token.as_str(), 1, con_precio(precios[0], 2)),
        (otro.as_str(), 1, con_precio(precios[1], 2)),
    ];
    let respuestas = a_la_vez(&prueba, &app, pedidos).await;
    assert_eq!(estados(&respuestas), [200, 409]);
    let gano = usize::from(respuestas[0].estado != 200);
    let perdio = 1 - gano;
    let guardado = de_leche(precios[gano], 3, 3);
    assert_eq!(respuestas[gano].json(200), guardado);
    choque(&respuestas[perdio], PRODUCTO_CAMBIADO, &guardado);

    // Quien perdió lo reenvía con la edición que acaba de ver.
    let respuesta = guardar(&app, &token, &id(1), con_precio(precios[perdio], 3)).await;
    let final_ = de_leche(precios[perdio], 4, 4);
    assert_eq!(respuesta.json(200), final_);
    assert_eq!(
        listar(&app, &token).await.json(200),
        json!({ "productos": [final_], "hay_mas": false })
    );
    assert_eq!(estado(&prueba).await, "4|0|1|4");
}

// --- CA-3 ---

fn vectores() -> Value {
    let ruta = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../vectores/codigos.json"
    );
    let texto = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("{ruta}: {e}"));
    serde_json::from_str(&texto).unwrap()
}

/// Cada texto de `vectores/codigos.json`, escrito en el formulario de un producto nuevo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_los_codigos_de_los_vectores(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let vectores = vectores();
    // El primer producto que se guardó con cada código.
    let mut guardados: BTreeMap<String, Value> = BTreeMap::new();
    for (n, caso) in (1..).zip(vectores["leer"].as_array().unwrap()) {
        let escrito = caso["texto"].as_str().unwrap();
        let cuerpo = datos(Some(escrito), &format!("Producto {n}"), 100);
        let respuesta = guardar(&app, &token, &id(n), cuerpo).await;
        let visto = (respuesta.estado, respuesta.texto.as_str());
        match caso["codigo"].as_str() {
            None => assert_eq!(visto, CODIGO_INVALIDO, "{escrito:?}"),
            Some(codigo) if codigo.starts_with('2') => {
                assert_eq!(visto, DE_OTRA_TIENDA, "{escrito:?}");
            }
            Some(codigo) => match guardados.get(codigo) {
                Some(primero) => choque(&respuesta, CODIGO_REPETIDO, primero),
                None => {
                    let creado = respuesta.json(201);
                    assert_eq!(creado["codigo"], codigo, "{escrito:?}");
                    guardados.insert(codigo.to_owned(), creado);
                }
            },
        }
    }
    let codigos: Vec<&str> = guardados.keys().map(String::as_str).collect();
    assert_eq!(
        codigos,
        [
            "0036000291452",
            "01234565",
            "4006381333931",
            "7751271021975",
            "96385074"
        ]
    );
}

/// Los códigos propios de `vectores/codigos.json`: cada bodega, con su número anterior puesto
/// en la base.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_ca_04_los_codigos_propios_de_los_vectores(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut sesiones = BTreeMap::new();
    let vectores = vectores();
    let mut probados = 0;
    for (n, caso) in (1..).zip(vectores["propio"].as_array().unwrap()) {
        // Los de `codigo` nulo son números que no existen: la API no permite pedirlos.
        let Some(codigo) = caso["codigo"].as_str() else {
            continue;
        };
        let bodega = caso["bodega"].as_str().unwrap();
        if !sesiones.contains_key(bodega) {
            let celular = format!("9111000{n:02}");
            prueba.cuenta(bodega, &celular).await;
            let token = prueba.sesion(&celular, DISPOSITIVO, n).await;
            sesiones.insert(bodega, token);
        }
        let anterior = caso["numero"].as_u64().unwrap() - 1;
        prueba
            .sql(&format!(
                "UPDATE bodegas SET codigos_propios = {anterior} WHERE id = '{bodega}'"
            ))
            .await;
        let cuerpo = datos(None, "Pan inventado", 30);
        let respuesta = guardar(&app, &sesiones[bodega], &id(n), cuerpo).await;
        assert_eq!(respuesta.json(201)["codigo"], codigo, "{caso}");
        probados += 1;
    }
    assert_eq!(probados, 6);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_celulares_con_el_mismo_codigo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;

    // Al crear: el mismo UPC-A, escrito con 12 cifras y con 13.
    let pedidos = vec![
        (
            token.as_str(),
            1,
            datos(Some("036000291452"), "Piña en almíbar", 600),
        ),
        (
            otro.as_str(),
            2,
            datos(Some("0036000291452"), "Durazno en almíbar", 650),
        ),
    ];
    let respuestas = a_la_vez(&prueba, &app, pedidos).await;
    assert_eq!(estados(&respuestas), [201, 409]);
    let gano = usize::from(respuestas[0].estado != 201);
    let creado = respuestas[gano].json(201);
    assert_eq!(creado["codigo"], "0036000291452");
    choque(&respuestas[1 - gano], CODIGO_REPETIDO, &creado);
    assert_eq!(estado(&prueba).await, "1|0|1|1");

    // Al editar: dos productos distintos piden a la vez el mismo código nuevo.
    for (n, codigo) in [(3, "96385074"), (4, "4006381333931")] {
        let cuerpo = datos(Some(codigo), "Galleta inventada", 100);
        guardar(&app, &token, &id(n), cuerpo).await.json(201);
    }
    let cambio = con(
        datos(Some("7751271021975"), "Galleta inventada", 100),
        "edicion",
        1,
    );
    let pedidos = vec![
        (token.as_str(), 3, cambio.clone()),
        (otro.as_str(), 4, cambio),
    ];
    let respuestas = a_la_vez(&prueba, &app, pedidos).await;
    assert_eq!(estados(&respuestas), [200, 409]);
    let gano = usize::from(respuestas[0].estado != 200);
    let editado = respuestas[gano].json(200);
    assert_eq!(editado["codigo"], "7751271021975");
    choque(&respuestas[1 - gano], CODIGO_REPETIDO, &editado);
    assert_eq!(estado(&prueba).await, "4|0|3|4");
}

// --- CA-4 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_codigo_propio_no_se_reutiliza(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let pan = |precio, edicion: i32| con(datos(None, "Pan francés", precio), "edicion", edicion);
    let de_pan = |codigo, precio, version, edicion| {
        producto(1, codigo, "Pan francés", precio, version, edicion)
    };

    // Sin la clave `codigo` y con `codigo` nulo: las dos piden uno.
    let sin_clave = json!({ "nombre": "Pan francés", "se_vende_por": "unidad", "precio": 30 });
    let primero = de_pan("2413860000017", 30, 1, 1);
    let respuesta = guardar(&app, &token, &id(1), sin_clave.clone()).await;
    assert_eq!(respuesta.json(201), primero);
    let cuerpo = datos(None, "Pan de yema", 35);
    let respuesta = guardar(&app, &token, &id(2), cuerpo).await;
    assert_eq!(
        respuesta.json(201),
        producto(2, "2413860000024", "Pan de yema", 35, 2, 1)
    );
    let foto = prueba.foto(None).await;
    for cuerpo in [sin_clave, pan(30, 9)] {
        let respuesta = guardar(&app, &token, &id(1), cuerpo).await;
        assert_eq!(respuesta.json(200), primero);
    }
    assert_eq!(prueba.foto(None).await, foto, "repetir no gasta códigos");

    // Quien ya tiene uno propio lo conserva, lo mande o no.
    let respuesta = guardar(&app, &token, &id(1), pan(40, 1)).await;
    assert_eq!(respuesta.json(200), de_pan("2413860000017", 40, 3, 2));
    let suyo = con(pan(45, 2), "codigo", "2413860000017");
    let respuesta = guardar(&app, &token, &id(1), suyo).await;
    assert_eq!(respuesta.json(200), de_pan("2413860000017", 45, 4, 3));

    // Se le pone el de fábrica.
    let de_fabrica = con(pan(45, 3), "codigo", "7751271021975");
    let respuesta = guardar(&app, &token, &id(1), de_fabrica).await;
    let con_fabrica = de_pan("7751271021975", 45, 5, 4);
    assert_eq!(respuesta.json(200), con_fabrica);
    // Sin código ya no «es igual»: el guardado no empieza en 2.
    let respuesta = guardar(&app, &token, &id(1), datos(None, "Pan francés", 45)).await;
    choque(&respuesta, PRODUCTO_CAMBIADO, &con_fabrica);
    // El que dejó no vuelve: ni escrito a mano ni asignado.
    let viejo = datos(Some("2413860000017"), "Pan de molde", 50);
    assert_eq!(
        guardar(&app, &token, &id(3), viejo).await.par(),
        DE_OTRA_TIENDA
    );
    let de_vuelta = con(pan(45, 4), "codigo", "2413860000017");
    assert_eq!(
        guardar(&app, &token, &id(1), de_vuelta).await.par(),
        DE_OTRA_TIENDA
    );
    let cuerpo = datos(None, "Pan de molde", 50);
    let respuesta = guardar(&app, &token, &id(3), cuerpo).await;
    assert_eq!(
        respuesta.json(201),
        producto(3, "2413860000031", "Pan de molde", 50, 6, 1)
    );
    // El de fábrica, guardado sin código, recibe uno nuevo.
    let respuesta = guardar(&app, &token, &id(1), pan(45, 4)).await;
    assert_eq!(respuesta.json(200), de_pan("2413860000048", 45, 7, 5));
    assert_eq!(estado(&prueba).await, "7|4|3|7");

    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    let cuerpo = datos(None, "Pan francés", 30);
    let respuesta = guardar(&app, &ajeno, &id(1), cuerpo).await;
    assert_eq!(respuesta.json(201)["codigo"], "2413870000014");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_veinte_codigos_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let pedidos = (1..=20)
        .map(|n| (token.as_str(), n, datos(None, "Pan inventado", 30)))
        .collect();
    let respuestas = a_la_vez(&prueba, &app, pedidos).await;

    let (mut codigos, mut versiones) = (Vec::new(), Vec::new());
    for respuesta in &respuestas {
        let creado = respuesta.json(201);
        codigos.push(texto(&creado, "codigo").to_owned());
        versiones.push(version(&creado));
    }
    codigos.sort();
    versiones.sort_unstable();
    let esperados = [
        "2413860000017",
        "2413860000024",
        "2413860000031",
        "2413860000048",
        "2413860000055",
        "2413860000062",
        "2413860000079",
        "2413860000086",
        "2413860000093",
        "2413860000109",
        "2413860000116",
        "2413860000123",
        "2413860000130",
        "2413860000147",
        "2413860000154",
        "2413860000161",
        "2413860000178",
        "2413860000185",
        "2413860000192",
        "2413860000208",
    ];
    assert_eq!(codigos, esperados);
    assert_eq!(versiones, (1..=20).collect::<Vec<i64>>());
    assert_eq!(estado(&prueba).await, "20|20|20|20");
}

/// Con los 999 999 usados no se guarda nada, ni se vuelve a empezar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_sin_codigos_propios_da_503(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba
        .sql("UPDATE bodegas SET codigos_propios = 999999")
        .await;
    let foto = prueba.foto(None).await;
    let pan = datos(None, "Pan francés", 30);
    let respuesta = guardar(&app, &token, &id(1), pan).await;
    assert_eq!(respuesta.par(), NO_DISPONIBLE);
    assert_eq!(prueba.foto(None).await, foto);
    // Con código de fábrica se sigue guardando.
    guardar(&app, &token, &id(1), leche()).await.json(201);
}

// --- CA-5 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_codigos_que_empiezan_en_2(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba
        .producto(
            OTRA_BODEGA,
            &id(9),
            "2413870000014",
            "Yuca ajena",
            "kilo",
            380,
        )
        .await;
    let propio = guardar(&app, &token, &id(1), datos(None, "Pan francés", 30))
        .await
        .json(201);
    guardar(&app, &token, &id(2), leche()).await.json(201);
    let foto = prueba.foto(None).await;

    // Ningún producto de la bodega lo tiene: de fábrica nunca, de otra bodega, o uno que la
    // app todavía no asignó.
    for codigo in [
        "2000000000015",
        "20000004",
        "2413870000014",
        "2413860000024",
    ] {
        let nuevo = datos(Some(codigo), "Queso fresco", 900);
        let respuesta = guardar(&app, &token, &id(3), nuevo).await;
        assert_eq!(respuesta.par(), DE_OTRA_TIENDA, "{codigo}");
        let cambio = con(con(leche(), "codigo", codigo), "edicion", 1);
        let respuesta = guardar(&app, &token, &id(2), cambio).await;
        assert_eq!(respuesta.par(), DE_OTRA_TIENDA, "{codigo} al editar");
    }
    // El propio de otro producto de la bodega: se dice cuál es.
    let nuevo = datos(Some("2413860000017"), "Queso fresco", 900);
    choque(
        &guardar(&app, &token, &id(3), nuevo).await,
        CODIGO_REPETIDO,
        &propio,
    );
    let cambio = con(con(leche(), "codigo", "2413860000017"), "edicion", 1);
    choque(
        &guardar(&app, &token, &id(2), cambio).await,
        CODIGO_REPETIDO,
        &propio,
    );
    assert_eq!(prueba.foto(None).await, foto);

    // El que ya tiene ese producto se acepta.
    let cambio = con(
        datos(Some("2413860000017"), "Pan francés", 40),
        "edicion",
        1,
    );
    let respuesta = guardar(&app, &token, &id(1), cambio).await;
    assert_eq!(
        respuesta.json(200),
        producto(1, "2413860000017", "Pan francés", 40, 3, 2)
    );
    assert_eq!(estado(&prueba).await, "3|1|2|3");
}

// --- CA-6 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_lo_que_no_vale_no_guarda_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba
        .producto(
            OTRA_BODEGA,
            &id(9),
            "4006381333931",
            "Yuca ajena",
            "kilo",
            380,
        )
        .await;
    let la_leche = guardar(&app, &token, &id(1), leche()).await.json(201);
    let galleta = datos(Some("96385074"), "Galleta inventada", 100);
    let la_galleta = guardar(&app, &token, &id(2), galleta.clone())
        .await
        .json(201);
    let foto = prueba.foto(None).await;

    // El 400 va antes que todo: código, nombre y precio también están mal.
    let mal = json!({ "codigo": "1", "nombre": "¡!", "se_vende_por": "unidad", "precio": 0 });
    let sin = |campo: &str| {
        let mut cuerpo = mal.clone();
        cuerpo.as_object_mut().unwrap().remove(campo);
        cuerpo
    };
    for cuerpo in [
        con(mal.clone(), "precio", 4.5),
        con(mal.clone(), "precio", "450"),
        con(mal.clone(), "precio", Value::Null),
        con(mal.clone(), "precio", 9_223_372_036_854_775_808_u64),
        con(mal.clone(), "codigo", 7_751_271_021_975_u64),
        con(mal.clone(), "se_vende_por", "litro"),
        con(mal.clone(), "edicion", 1.5),
        con(mal.clone(), "edicion", 2_147_483_648_u64),
        sin("nombre"),
        sin("precio"),
        sin("se_vende_por"),
        json!([]),
    ] {
        let respuesta = guardar(&app, &token, &id(3), cuerpo.clone()).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    let respuesta = guardar(&app, &token, "7751271021975", leche()).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "identificador");

    // Sin sesión: primero el 400, después el 401, y los 422 al final.
    let ruta = format!("/v1/productos/{}", id(3));
    let respuesta = pedir(&app, "PUT", &ruta, None, Some(mal.clone())).await;
    assert_eq!(respuesta.par(), SESION_CERRADA);
    let roto = con(mal.clone(), "precio", 4.5);
    let respuesta = pedir(&app, "PUT", &ruta, None, Some(roto)).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);

    // Código, nombre y precio, en ese orden.
    let bien = datos(Some("7750000000014"), "Fideo inventado", 100);
    let mut casos = vec![
        (mal.clone(), CODIGO_INVALIDO),
        (
            con(mal.clone(), "codigo", "01234565"),
            NOMBRE_DE_PRODUCTO_INVALIDO,
        ),
        (con(bien.clone(), "precio", 0), PRECIO_INVALIDO),
    ];
    for precio in [-1, 10_000_000, i64::MAX, i64::MIN] {
        casos.push((con(bien.clone(), "precio", precio), PRECIO_INVALIDO));
    }
    for codigo in ["", "7751271021970", "775127102197", "sin codigo"] {
        casos.push((con(bien.clone(), "codigo", codigo), CODIGO_INVALIDO));
    }
    let largo = "ñ".repeat(61);
    for nombre in [
        "", "   ", "🍞", "¡!", "\u{3164}", "\u{200b}", "Pan\u{7}", "Pan\u{0}", &largo,
    ] {
        casos.push((
            con(bien.clone(), "nombre", nombre),
            NOMBRE_DE_PRODUCTO_INVALIDO,
        ));
    }
    for (cuerpo, esperado) in casos {
        let respuesta = guardar(&app, &token, &id(3), cuerpo.clone()).await;
        assert_eq!(respuesta.par(), esperado, "{cuerpo}");
        // Al editar, igual; y antes que el 404.
        for n in [1, 8] {
            let cambio = con(cuerpo.clone(), "edicion", 1);
            let respuesta = guardar(&app, &token, &id(n), cambio).await;
            assert_eq!(respuesta.par(), esperado, "{n}: {cuerpo}");
        }
    }

    // Editar lo que esta bodega no tiene: antes que mirar su código.
    for n in [8, 9] {
        for cuerpo in [
            bien.clone(),
            leche(),
            con(bien.clone(), "codigo", "2000000000015"),
        ] {
            let cambio = con(cuerpo, "edicion", 1);
            let respuesta = guardar(&app, &token, &id(n), cambio.clone()).await;
            assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{n}: {cambio}");
        }
    }
    // Con la edición vieja se avisa del cambio antes que del código.
    for codigo in ["7751271021975", "2000000000015"] {
        let cambio = con(con(galleta.clone(), "codigo", codigo), "edicion", 9);
        let respuesta = guardar(&app, &token, &id(2), cambio).await;
        choque(&respuesta, PRODUCTO_CAMBIADO, &la_galleta);
    }

    assert_eq!(prueba.foto(None).await, foto, "nada se guardó");
    assert_eq!(
        listar(&app, &token).await.json(200),
        json!({ "productos": [la_leche, la_galleta], "hay_mas": false })
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_lo_que_si_vale_al_limite(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let sesenta = "ñ".repeat(60);
    let entre_marcas = format!("\u{200b}{sesenta}\u{202e}");
    let casos = [
        ("  Leche   Gloria ", "Leche Gloria", 1),
        ("Leche\u{200b} Gloria", "Leche Gloria", 9_999_999),
        ("\u{202e}Gloria", "Gloria", 100),
        ("Pan\u{3164}francés", "Pan francés", 100),
        ("Pan\tde\nyema\r\n", "Pan de yema", 100),
        ("Pan 👨\u{200d}👩\u{200d}👧", "Pan 👨👩👧", 100),
        (&sesenta, &sesenta, 100),
        (&entre_marcas, &sesenta, 100),
        ("7", "7", 100),
    ];
    for (n, (escrito, queda, precio)) in (1..).zip(casos) {
        let creado = guardar(&app, &token, &id(n), datos(None, escrito, precio))
            .await
            .json(201);
        assert_eq!(creado["nombre"], queda, "{escrito:?}");
        assert_eq!(creado["precio"], precio, "{escrito:?}");
        let guardado = prueba
            .filas(&format!(
                "SELECT nombre FROM productos WHERE id = '{}'",
                id(n)
            ))
            .await;
        assert_eq!(guardado, [queda], "{escrito:?}");
    }
    // Se vende por kilo, ida y vuelta.
    let queso = con(datos(None, "Queso fresco", 2_800), "se_vende_por", "kilo");
    let creado = guardar(&app, &token, &id(20), queso).await.json(201);
    assert_eq!(creado["se_vende_por"], "kilo");
}

// --- CA-7 ---

/// Los productos como `(versión, nombre)`. Comprueba que lleguen de menor a mayor versión; entre
/// los de una misma, el orden es libre.
#[track_caller]
fn en_orden(productos: &[Value]) -> Vec<(i64, String)> {
    assert!(
        productos.is_sorted_by_key(version),
        "fuera de orden: {productos:?}"
    );
    let mut lista: Vec<_> = productos
        .iter()
        .map(|p| (version(p), texto(p, "nombre").to_owned()))
        .collect();
    lista.sort();
    lista
}

/// `n` productos puestos en la base, con la versión que diga `version` para cada `n`.
async fn sembrar(prueba: &Prueba, bodega: &str, cuantos: u32, version: &str) {
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT '{bodega}', ('94094c70-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    lpad(n::text, 13, '0'), 'Producto ' || n, 'unidad', n, {version}
               FROM generate_series(1, {cuantos}) n;
             UPDATE bodegas SET version = {cuantos} WHERE id = '{bodega}';"
        ))
        .await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_desde_da_solo_lo_posterior(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    assert_eq!(listar(&app, &token).await.par(), SIN_PRODUCTOS);
    // Sin orden por nombre ni por identificador, y con un empate.
    let filas = [
        (1, "0000000000001", "Arroz", 5),
        (2, "0000000000002", "Yuca", 1),
        (3, "0000000000003", "Papa", 3),
        (4, "0000000000004", "Oca", 3),
        (5, "0000000000005", "Camote", 2),
    ];
    for (n, codigo, nombre, version) in filas {
        prueba
            .sql(&format!(
                "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
                 VALUES ('{BODEGA}', '{}', '{codigo}', '{nombre}', 'unidad', 100, {version})",
                id(n)
            ))
            .await;
    }
    prueba
        .sql(&format!(
            "UPDATE bodegas SET version = 5 WHERE id = '{BODEGA}'"
        ))
        .await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA, 201, "n").await;
    let todos = [
        (1, "Yuca"),
        (2, "Camote"),
        (3, "Oca"),
        (3, "Papa"),
        (5, "Arroz"),
    ]
    .map(|(version, nombre)| (version, nombre.to_owned()));

    let sin_desde = listar(&app, &token).await.json(200);
    assert_eq!(sin_desde["hay_mas"], false);
    assert_eq!(en_orden(sin_desde["productos"].as_array().unwrap()), todos);
    for (desde, quedan) in [
        (0, 5),
        (1, 4),
        (2, 3),
        (3, 1),
        (4, 1),
        (5, 0),
        (i64::MAX, 0),
    ] {
        let (productos, hay_mas) = bajar(&app, &token, desde).await;
        assert_eq!(en_orden(&productos), todos[5 - quedan..], "desde {desde}");
        assert!(!hay_mas, "desde {desde}");
    }
    let (ultimo, _) = bajar(&app, &token, 3).await;
    assert_eq!(ultimo, [producto(1, "0000000000001", "Arroz", 100, 5, 1)]);
    for desde in ["-1", "abc", "1.5", "", "99999999999999999999"] {
        let ruta = format!("/v1/productos?desde={desde}");
        let respuesta = pedir(&app, "GET", &ruta, Some(&token), None).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "desde={desde}");
    }

    // Lo editado vuelve a salir, con la versión de ahora.
    let cambio = con(datos(Some("0000000000017"), "Yuca", 120), "edicion", 1);
    let editado = guardar(&app, &token, &id(2), cambio).await.json(200);
    assert_eq!(version(&editado), 6);
    assert_eq!(bajar(&app, &token, 5).await, (vec![editado], false));

    // La bodega de 201: de a 200, y `hay_mas` desde que van 200.
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    for (desde, cuantos, mas) in [
        (0, 200, true),
        (1, 200, true),
        (2, 199, false),
        (200, 1, false),
        (201, 0, false),
    ] {
        let (productos, hay_mas) = bajar(&app, &ajeno, desde).await;
        let versiones: Vec<i64> = productos.iter().map(version).collect();
        let esperadas: Vec<i64> = (desde + 1..=desde + cuantos).collect();
        assert_eq!(versiones, esperadas, "desde {desde}");
        assert_eq!(hay_mas, mas, "desde {desde}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_tres_mil_mientras_otro_crea(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    // Del 191 al 220 comparten versión: el empate cruza el final de la primera página.
    sembrar(
        &prueba,
        BODEGA,
        3000,
        "CASE WHEN n BETWEEN 191 AND 220 THEN 191 ELSE n END",
    )
    .await;

    let (mut desde, mut creados, mut paginas) = (0, 0, 0);
    let mut vistos = Vec::new();
    loop {
        // Cada página se pide mientras el otro celular guarda cuatro.
        let cuantos = 4.min(60 - creados);
        let mut nuevos = JoinSet::new();
        for n in creados..creados + cuantos {
            let (app, otro) = (app.clone(), otro.clone());
            nuevos.spawn(async move {
                let cuerpo = datos(None, "Recién llegado", 100);
                guardar(&app, &otro, &id(5000 + n), cuerpo).await.estado
            });
        }
        let ((pagina, hay_mas), estados) =
            tokio::join!(bajar(&app, &token, desde), nuevos.join_all());
        assert!(estados.iter().all(|estado| *estado == 201), "{estados:?}");
        creados += cuantos;
        paginas += 1;
        if paginas == 1 {
            assert_eq!((pagina.len(), hay_mas), (220, true));
        }
        en_orden(&pagina);
        if let Some(ultimo) = pagina.last() {
            assert!(version(&pagina[0]) > desde);
            desde = version(ultimo);
        }
        vistos.extend(pagina);
        if !hay_mas && creados == 60 {
            break;
        }
        assert!(paginas < 40, "la bajada no termina");
    }
    vistos.extend(bajar(&app, &token, desde).await.0);

    let unicos: BTreeSet<&str> = vistos.iter().map(|p| texto(p, "id")).collect();
    assert_eq!((vistos.len(), unicos.len()), (3060, 3060));
}

/// Un guardado que se demora en confirmar, y otro que llega después: quien baja en ese momento
/// no puede quedarse sin ninguno de los dos.
/// Con su código de fábrica: el contador de códigos propios no los pone en fila por su cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_guardado_lento_no_se_pierde(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba
        .sql(
            "CREATE FUNCTION demorar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN PERFORM pg_advisory_xact_lock(4004); RETURN NEW; END $$;
             CREATE TRIGGER demorar BEFORE INSERT ON productos
                 FOR EACH ROW WHEN (NEW.nombre = 'Producto lento')
                 EXECUTE FUNCTION demorar();",
        )
        .await;
    let mut candado = desde_fuera(&prueba).await;
    sqlx::raw_sql("SELECT pg_advisory_xact_lock(4004)")
        .execute(&mut *candado)
        .await
        .unwrap();

    let mut juntos = vec![lanzar(
        &app,
        &token,
        1,
        datos(Some("96385074"), "Producto lento", 100),
    )];
    assert!(detenidos(&prueba, 1, &juntos).await, "el lento no llegó");
    juntos.push(lanzar(
        &app,
        &token,
        2,
        datos(Some("4006381333931"), "Producto veloz", 100),
    ));
    // El veloz queda en la fila, o termina antes que el lento.
    let en_fila = detenidos(&prueba, 2, &juntos).await;
    assert!(en_fila || juntos[1].is_finished(), "el veloz no llegó");
    let (antes, _) = bajar(&app, &token, 0).await;
    candado.rollback().await.unwrap();
    for pedido in juntos {
        pedido.await.unwrap().json(201);
    }

    let desde = antes.iter().map(version).max().unwrap_or(0);
    let (despues, _) = bajar(&app, &token, desde).await;
    let mut nombres: Vec<&str> = antes
        .iter()
        .chain(&despues)
        .map(|p| texto(p, "nombre"))
        .collect();
    nombres.sort_unstable();
    assert_eq!(nombres, ["Producto lento", "Producto veloz"]);
}

// --- CA-8 ---

/// Las filas nuevas, como `acción|celular|dispositivo|producto|antes|después`.
async fn anotado(prueba: &Prueba) -> Vec<String> {
    let filas = prueba
        .filas(
            "SELECT concat_ws('|', b.accion, u.celular, right(b.dispositivo::text, 1),
                              coalesce(right(b.objeto::text, 2), '-'),
                              coalesce(b.antes::text, '-'), coalesce(b.despues::text, '-'))
               FROM bitacora b JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
              WHERE NOT EXISTS (SELECT FROM vistas v WHERE v.id = b.id)
              ORDER BY b.en, b.accion",
        )
        .await;
    prueba
        .sql("INSERT INTO vistas SELECT id FROM bitacora ON CONFLICT DO NOTHING")
        .await;
    filas
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cada_cambio_deja_su_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = tienda(&prueba).await;
    prueba
        .sql(&format!(
            "CREATE TEMPORARY TABLE vistas (id uuid PRIMARY KEY);
             INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('{BODEGA}', '{VENDEDOR}', 'vendedor', '{HASH_DE_PIN}')"
        ))
        .await;
    // El vendedor crea y cambia igual que el dueño, desde su celular.
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let uno = id(1);
    const NADA: [&str; 0] = [];

    let mut actual = leche();
    guardar(&app, &dueno, &uno, actual.clone()).await.json(201);
    assert_eq!(
        anotado(&prueba).await,
        ["producto_creado|900480317|1|01|-|450"]
    );
    guardar(&app, &dueno, &uno, actual.clone()).await.json(200);
    assert_eq!(anotado(&prueba).await, NADA);

    // Un dato por vez.
    let pasos: [(&str, &str, Value, &str); 4] = [
        (
            &vendedor,
            "precio",
            json!(480),
            "precio_cambiado|900480319|2|01|450|480",
        ),
        (
            &dueno,
            "codigo",
            json!("036000291452"),
            "codigo_cambiado|900480317|1|01|7751271021975|36000291452",
        ),
        (
            &vendedor,
            "nombre",
            json!("Leche Gloria 390 g"),
            "nombre_cambiado|900480319|2|01|-|-",
        ),
        (
            &dueno,
            "se_vende_por",
            json!("kilo"),
            "forma_de_venta_cambiada|900480317|1|01|0|1",
        ),
    ];
    for (edicion, (token, campo, valor, fila)) in (1..).zip(pasos) {
        actual[campo] = valor;
        let cuerpo = con(actual.clone(), "edicion", edicion);
        guardar(&app, token, &uno, cuerpo).await.json(200);
        assert_eq!(anotado(&prueba).await, [fila]);
    }

    // Los cuatro a la vez: una fila por cada uno. Sin código, recibe uno propio.
    let todo = con(datos(None, "Queso fresco", 500), "edicion", 5);
    let respuesta = guardar(&app, &vendedor, &uno, todo.clone()).await;
    assert_eq!(respuesta.json(200)["codigo"], "2413860000017");
    assert_eq!(
        anotado(&prueba).await,
        [
            "codigo_cambiado|900480319|2|01|36000291452|2413860000017",
            "forma_de_venta_cambiada|900480319|2|01|1|0",
            "nombre_cambiado|900480319|2|01|-|-",
            "precio_cambiado|900480319|2|01|480|500",
        ]
    );

    let dos = id(2);
    let pan = datos(None, "Pan francés", 30);
    guardar(&app, &vendedor, &dos, pan.clone()).await.json(201);
    assert_eq!(
        anotado(&prueba).await,
        ["producto_creado|900480319|2|02|-|30"]
    );

    // Lo repetido o rechazado no anota nada.
    let escrito_distinto = con(todo.clone(), "nombre", " Queso\u{200b}  fresco ");
    for (n, cuerpo, estado) in [
        (1, todo.clone(), 200),
        (1, escrito_distinto, 200),
        (2, pan.clone(), 200),
        (2, con(pan.clone(), "precio", 35), 409),
        (2, con(con(pan.clone(), "precio", 0), "edicion", 1), 422),
        (8, con(pan.clone(), "edicion", 1), 404),
        (3, con(pan.clone(), "codigo", "2413860000017"), 409),
        (3, con(pan, "codigo", "2000000000015"), 422),
    ] {
        let respuesta = guardar(&app, &dueno, &id(n), cuerpo.clone()).await;
        assert_eq!(respuesta.estado, estado, "{cuerpo}: {}", respuesta.texto);
    }
    assert_eq!(anotado(&prueba).await, NADA);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_sin_su_fila_no_se_guarda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    guardar(&app, &token, &id(1), leche()).await.json(201);
    prueba
        .sql(
            "CREATE FUNCTION rechazar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'no cabe'; END $$;
             CREATE TRIGGER rechazar BEFORE INSERT ON bitacora
                 FOR EACH ROW EXECUTE FUNCTION rechazar();",
        )
        .await;
    let foto = prueba.foto(None).await;
    let pan = datos(None, "Pan francés", 30);
    let cambio = con(con(leche(), "precio", 480), "edicion", 1);
    for (n, cuerpo) in [(2, pan.clone()), (1, cambio.clone())] {
        let respuesta = guardar(&app, &token, &id(n), cuerpo).await;
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{n}");
        assert_eq!(prueba.foto(None).await, foto, "{n}");
    }
    // Al volver, ni la versión ni el código quedaron gastados.
    prueba.sql("DROP TRIGGER rechazar ON bitacora").await;
    assert_eq!(
        guardar(&app, &token, &id(2), pan).await.json(201),
        producto(2, "2413860000017", "Pan francés", 30, 2, 1)
    );
    assert_eq!(
        guardar(&app, &token, &id(1), cambio).await.json(200),
        producto(1, "7751271021975", "Leche Gloria 400 g", 480, 3, 2)
    );
}

// --- Límite de la 002: 503 en 3 segundos ---

/// La sesión responde, pero la escritura o la lectura de productos se quedan esperando.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_503_la_base_se_traba_al_guardar_o_al_bajar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    let foto = prueba.foto(None).await;
    // La primera bodega queda tomada; a la segunda se le traba la tabla.
    let mut candado = desde_fuera(&prueba).await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "SELECT id FROM bodegas WHERE id = '{BODEGA}' FOR UPDATE;
         LOCK TABLE productos IN ACCESS EXCLUSIVE MODE;"
    )))
    .execute(&mut *candado)
    .await
    .unwrap();
    let inicio = Instant::now();
    let (bodega, escritura, lectura) = tokio::time::timeout(Duration::from_secs(8), async {
        let (uno, dos) = (id(1), id(2));
        tokio::join!(
            guardar(&app, &token, &uno, leche()),
            guardar(&app, &ajeno, &dos, leche()),
            listar(&app, &ajeno),
        )
    })
    .await
    .expect("algún pedido no tiene plazo");
    let tardo = inicio.elapsed();
    candado.rollback().await.unwrap();
    for (caso, respuesta) in [
        ("con la bodega tomada", bodega),
        ("guardar con la tabla trabada", escritura),
        ("bajar con la tabla trabada", lectura),
    ] {
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{caso}");
    }
    assert!(tardo <= Duration::from_secs(3), "{tardo:?}");
    assert_eq!(prueba.foto(None).await, foto, "nada quedó a medias");
    guardar(&app, &token, &id(1), leche()).await.json(201);
    guardar(&app, &ajeno, &id(2), leche()).await.json(201);
}

// --- CA-9 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_registrarse_deja_la_lista_vacia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let clave = archivo_de_clave("p004-ca09.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "p004-ca09",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave), ("DATOS_DE_EJEMPLO", "si")],
    );
    programa.esperar_que_escuche();
    let ruta = format!("/v1/bodegas/{BODEGA}");
    // Al crearla y al repetirlo.
    for estado in [201, 200] {
        let token = programa
            .pedir("PUT", &ruta, None, Some(registro_ca_01()))
            .token(estado);
        let lista = programa.pedir("GET", "/v1/productos", Some(&token), None);
        assert_eq!(lista.par(), SIN_PRODUCTOS);
    }
    assert_eq!(
        prueba.filas("SELECT count(*)::text FROM productos").await,
        ["0"]
    );
}

/// Todo lo que había antes de la migración de productos, menos los productos.
async fn lo_demas(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas(
            "SELECT 'bodegas ' || (to_jsonb(t) - 'codigos_propios')::text FROM bodegas t
             UNION ALL SELECT 'usuarios ' || t::text FROM usuarios t
             UNION ALL SELECT 'sesiones ' || t::text FROM sesiones t
             UNION ALL SELECT 'bitacora ' || t::text FROM bitacora t
             ORDER BY 1",
        )
        .await
}

#[sqlx::test(migrations = false)]
async fn ca_09_migrar_conserva_todo_menos_la_leche(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(3, &prueba.admin).await.unwrap();
    let mut sesiones = Vec::new();
    for (n, bodega, celular) in [(1, BODEGA, CELULAR), (2, OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
        sesiones.push(prueba.sesion(celular, DISPOSITIVO, n).await);
        prueba
            .sql(&format!(
                "INSERT INTO productos (bodega_id, nombre, se_vende_por, precio)
                 VALUES ('{bodega}', 'Leche de ejemplo', 'unidad', 450);
                 INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
                 SELECT bodega_id, id, '{DISPOSITIVO}', 'ingreso' FROM usuarios
                  WHERE bodega_id = '{bodega}';
                 UPDATE bodegas SET version = 7 WHERE id = '{bodega}';"
            ))
            .await;
    }
    let antes = lo_demas(&prueba).await;
    assert_eq!(antes.len(), 8);

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(lo_demas(&prueba).await, antes);
    assert_eq!(
        prueba.filas("SELECT count(*)::text FROM productos").await,
        ["0"]
    );
    let app = prueba.servidor(CLAVE);
    for (token, codigo) in sesiones.iter().zip(["2413860000017", "2413870000014"]) {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
        let cuerpo = datos(None, "Pan francés", 30);
        let respuesta = guardar(&app, token, &id(1), cuerpo).await;
        assert_eq!(
            respuesta.json(201),
            producto(1, codigo, "Pan francés", 30, 8, 1)
        );
    }
}
