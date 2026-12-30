//! Vender por la ruta, con la base en marcha (spec 006: CA-2 a CA-14 y CA-31;
//! `contrato/valores.md`). Lo que no llega a la base está en `ventas.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_VENDEDOR: &str = "900480320";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NADA: [&str; 0] = [];

/// Los tres del mostrador: código, nombre y precio. Son los productos 1, 2 y 3.
const MOSTRADOR: [(&str, &str, i64); 3] = [
    ("7751271021975", "Leche Gloria 400 g", 450),
    ("96385074", "Gaseosa inventada", 300),
    ("7750000000014", "Pan francés", 30),
];

fn tarjeta() -> Value {
    json!({ "medio": "tarjeta" })
}

/// Uno del mostrador, como sale en una respuesta. `stock` nulo: sin contar y en 0.
fn visto(n: usize, stock: impl Into<Value>, version: i64) -> Value {
    let (codigo, nombre, precio) = MOSTRADOR[n - 1];
    let stock = stock.into();
    json!({
        "id": id(u32::try_from(n).unwrap()), "codigo": codigo, "nombre": nombre,
        "se_vende_por": "unidad", "precio": precio, "stock": stock.as_i64().unwrap_or(0),
        "contado": !stock.is_null(), "version": version, "edicion": 1,
    })
}

/// Lo mismo, vendido sin haberlo contado.
fn sin_contar(n: usize, stock: i64, version: i64) -> Value {
    con(visto(n, stock, version), "contado", false)
}

/// Pone los tres en la base de esa bodega, que existe desde hace 30 días: 24 leches, 10 gaseosas y
/// el pan sin contar. Queda en la versión 5.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for (n, (codigo, nombre, precio)) in (1..).zip(MOSTRADOR) {
        prueba
            .producto(bodega, &id(n), codigo, nombre, "unidad", precio)
            .await;
    }
    for (n, hay) in [(1, 24), (2, 10)] {
        prueba
            .mover(bodega, &id(n), "correccion", "conteo", hay)
            .await;
    }
    prueba.desde_hace(bodega, "30 days").await;
}

async fn con_mostrador(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    sembrar(prueba, BODEGA).await;
    (app, token)
}

/// Otro producto por unidad, el `n`, con un código propio y lo que hay si alguien lo contó.
async fn otro(prueba: &Prueba, n: u32, nombre: &str, precio: i64, stock: Option<i64>) {
    let codigo = format!("24138600{n:05}");
    prueba
        .producto(BODEGA, &id(n), &codigo, nombre, "unidad", precio)
        .await;
    if let Some(stock) = stock {
        prueba
            .mover(BODEGA, &id(n), "correccion", "conteo", stock)
            .await;
    }
}

/// CO-01, lo que es por unidad: 1 leche, 3 gaseosas y 5 panes, y paga con S/ 20.
fn co_01() -> Value {
    let lineas = [linea(1, 1, 450), linea(2, 3, 300), linea(3, 5, 30)];
    venta(&lineas, efectivo(2_000), 1_500)
}

/// El producto `n`, como sale en la lista.
async fn ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(n)).unwrap().clone()
}

/// Edita el producto por la ruta de todos: cambia su precio y cómo se vende.
async fn editar(app: &Router, token: &str, n: u32, precio: i64, forma: &str) -> Value {
    let hoy = ahora(app, token, n).await;
    poner(
        app,
        token,
        &format!("/v1/productos/{}", id(n)),
        edicion(&hoy, precio, forma),
    )
    .await
    .json(200)
}

/// Lo que se escribe al editar uno que se ve como `hoy`. Sin escribir ningún código, el propio se
/// conserva.
fn edicion(hoy: &Value, precio: i64, forma: &str) -> Value {
    let codigo = hoy["codigo"]
        .as_str()
        .filter(|codigo| !codigo.starts_with('2'));
    json!({
        "codigo": codigo, "nombre": hoy["nombre"], "se_vende_por": forma,
        "precio": precio, "edicion": hoy["edicion"],
    })
}

/// Lo que se ganó en cada venta, con la cuenta de `valores.md`; `-` si ninguna línea tiene costo.
async fn ganancias(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas(
            "SELECT right(v.id::text, 2) || '|'
                    || coalesce((sum(l.importe - l.costo) - v.redondeo)::text, '-')
               FROM ventas v JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
              GROUP BY v.bodega_id, v.id ORDER BY v.version",
        )
        .await
}

// --- CA-2 ---

/// CO-01 por unidad y CO-09.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_01_co_09_vender_tres_productos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let respuesta = vender(&app, &token, 1, co_01()).await;
    // Todo cambió en la misma escritura. Van en el orden de las líneas.
    let productos = [visto(1, 23, 6), visto(2, 7, 6), sin_contar(3, -5, 6)];
    assert_eq!(
        respuesta.json(201),
        json!({ "id": venta_id(1), "total": 1_500, "productos": productos })
    );
    assert_eq!(
        prueba.ventas().await,
        ["01|efectivo|1500|0|1500|1500|2000|{}|6|900480317"]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "01.1|01|1|450|450|450|-|-1@6",
            "01.2|02|3|300|300|900|-|-3@6",
            "01.3|03|5|30|30|150|-|-5@6",
        ]
    );
    let mut libro = prueba.libro().await.split_off(2);
    libro.sort();
    assert_eq!(
        libro,
        [
            "venta|-|01|unidad|-1|6|900480317",
            "venta|-|02|unidad|-3|6|900480317",
            "venta|-|03|unidad|-5|6|900480317",
        ]
    );
    // El nombre lo pone el servidor, y el celular es el de la sesión.
    let resto = "SELECT concat_ws('|', l.nombre, l.modo, v.dispositivo)
                   FROM venta_lineas l JOIN ventas v ON v.id = l.venta_id ORDER BY l.numero";
    assert_eq!(
        prueba.filas(resto).await,
        MOSTRADOR.map(|(_, nombre, _)| format!("{nombre}|unidad|{DISPOSITIVO}"))
    );
}

/// CO-02, el redondeo: 2.37 cobra 2.30 en efectivo y 2.37 con otro medio.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_02_solo_el_efectivo_se_redondea(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    otro(&prueba, 4, "Queso cortado inventado", 79, None).await;
    // Dos líneas del mismo: cada una mueve lo suyo, y en la respuesta va una vez.
    let lineas = [linea(4, 1, 79), linea(1, 1, 450), linea(4, 2, 79)];
    for (v, pago, total) in [
        (1, efectivo(680), 680),
        (2, yape(), 687),
        (3, tarjeta(), 687),
    ] {
        let cuerpo = venta(&lineas, pago, total);
        let guardada = vender(&app, &token, v, cuerpo).await.json(201);
        assert_eq!(guardada["total"], total);
        let productos = guardada["productos"].as_array().unwrap();
        let ids: Vec<&Value> = productos.iter().map(|p| &p["id"]).collect();
        assert_eq!(ids, [&json!(id(4)), &json!(id(1))]);
        assert_eq!(productos[0]["stock"], -3 * i64::from(v));
    }
    assert_eq!(
        prueba.ventas().await,
        [
            "01|efectivo|687|7|680|680|680|{}|7|900480317",
            "02|yape_plin|687|0|687|687|-|{}|8|900480317",
            "03|tarjeta|687|0|687|687|-|{}|9|900480317",
        ]
    );
    assert_eq!(
        prueba.lineas().await[..3],
        [
            "01.1|04|1|79|79|79|-|-1@7",
            "01.2|01|1|450|450|450|-|-1@7",
            "01.3|04|2|79|79|158|-|-2@7",
        ]
    );
}

// --- CA-3 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_repetirla_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let original = con(co_01(), "total", 1_490);
    let primera = vender(&app, &dueno, 1, original.clone()).await;
    let guardada = primera.json(201);
    assert_eq!(guardada["total"], 1_500);

    // Con otro `reloj`, o si la envía otra persona, es la misma. El total es el que valió.
    let foto = prueba.foto(None).await;
    for (token, reloj) in [
        (&dueno, original["reloj"].clone()),
        (&dueno, json!(0)),
        (&dueno, json!(reloj() + 86_400_000)),
        (&vendedor, json!(reloj())),
    ] {
        let otra = con(original.clone(), "reloj", reloj);
        assert_eq!(vender(&app, token, 1, otra).await.json(200), guardada);
        assert_eq!(prueba.foto(None).await, foto);
    }

    // Después de otras cosas, los productos van como están ahora; la venta, como se guardó.
    recibir(&app, &dueno, 1, llegada(2, 5)).await.json(201);
    let leche = editar(&app, &dueno, 1, 500, "unidad").await;
    let pan = editar(&app, &dueno, 3, 900, "kilo").await;
    let foto = prueba.foto(None).await;
    let productos = [leche, visto(2, 12, 7), pan];
    assert_eq!(
        vender(&app, &dueno, 1, original).await.json(200),
        json!({ "id": venta_id(1), "total": 1_500, "productos": productos })
    );
    assert_eq!(prueba.foto(None).await, foto);
}

/// Veinte iguales a la vez, repartidas entre dos servidores que comparten la base.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_co_09_veinte_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let ventas = vec![(token.as_str(), 1, co_01()); 20];
    let respuestas = vender_a_la_vez(&prueba, &servidores, ventas).await;
    let mut esperados = vec![200; 19];
    esperados.push(201);
    assert_eq!(estados(&respuestas), esperados);
    let productos = [visto(1, 23, 6), visto(2, 7, 6), sin_contar(3, -5, 6)];
    let guardada = json!({ "id": venta_id(1), "total": 1_500, "productos": productos });
    for respuesta in respuestas {
        assert_eq!(respuesta.json(respuesta.estado), guardada);
    }
    assert_eq!(prueba.ventas().await.len(), 1);
    assert_eq!(prueba.lineas().await.len(), 3);
    assert_eq!(prueba.libro().await.len(), 5);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_con_otros_datos_queda_la_primera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let original = co_01();
    vender(&app, &token, 1, original.clone()).await.json(201);
    let con_yape = venta(&[linea(1, 1, 450), linea(1, 2, 450)], yape(), 1_350);
    vender(&app, &token, 2, con_yape.clone()).await.json(201);
    let foto = prueba.foto(None).await;

    let [leche, gaseosas, panes] = [linea(1, 1, 450), linea(2, 3, 300), linea(3, 5, 30)];
    let lineas = |lineas: &[&Value]| con(original.clone(), "lineas", json!(lineas));
    let hora = original["hora"].as_i64().unwrap();
    for (que, v, cuerpo) in [
        (
            "producto",
            1,
            lineas(&[&leche, &gaseosas, &linea(1, 5, 30)]),
        ),
        (
            "cantidad",
            1,
            lineas(&[&leche, &gaseosas, &linea(3, 6, 30)]),
        ),
        ("precio", 1, lineas(&[&leche, &gaseosas, &linea(3, 5, 31)])),
        // Suman lo mismo: 5 panes a 0.30 y 3 a 0.50, o dos precios intercambiados.
        ("reparto", 1, lineas(&[&leche, &gaseosas, &linea(3, 3, 50)])),
        ("orden", 1, lineas(&[&gaseosas, &leche, &panes])),
        ("una menos", 1, lineas(&[&leche, &gaseosas])),
        ("una más", 1, lineas(&[&leche, &gaseosas, &panes, &panes])),
        // El 409 va antes que el 404.
        (
            "inexistente",
            1,
            lineas(&[&leche, &gaseosas, &linea(8, 5, 30)]),
        ),
        (
            "paga con",
            1,
            con(original.clone(), "pago", efectivo(1_500)),
        ),
        ("medio", 1, con(original.clone(), "pago", yape())),
        ("total", 1, con(original.clone(), "total", 1_501)),
        ("hora después", 1, con(original.clone(), "hora", hora + 1)),
        ("hora antes", 1, con(original.clone(), "hora", hora - 1)),
        // Las dos líneas del mismo producto, al revés o juntas en una.
        (
            "orden del mismo",
            2,
            con(con_yape.clone(), "lineas", json!([linea(1, 2, 450), leche])),
        ),
        (
            "juntas",
            2,
            con(con_yape.clone(), "lineas", json!([linea(1, 3, 450)])),
        ),
        (
            "de yape a tarjeta",
            2,
            con(con_yape.clone(), "pago", tarjeta()),
        ),
        ("la otra venta", 2, original.clone()),
    ] {
        let respuesta = vender(&app, &token, v, cuerpo).await;
        assert_eq!(respuesta.par(), VENTA_YA_GUARDADA, "{que}");
        assert_eq!(prueba.foto(None).await, foto, "{que}");
    }
    // Lo que no entraría nunca se dice antes que el choque.
    let vacia = con(original.clone(), "lineas", json!([]));
    assert_eq!(vender(&app, &token, 1, vacia).await.par(), VENTA_INVALIDA);
    // La primera sigue siendo la que es.
    vender(&app, &token, 1, original).await.json(200);
    vender(&app, &token, 2, con_yape).await.json(200);
    assert_eq!(prueba.foto(None).await, foto);
}

/// Dos ventas distintas con el mismo identificador a la vez: entra una, y la otra lo sabe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_distintas_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let ventas = [1, 2].map(|n| {
        (
            token.as_str(),
            1,
            venta(&[linea(1, n, 450)], yape(), n * 450),
        )
    });
    let respuestas = vender_a_la_vez(&prueba, &servidores, ventas.to_vec()).await;
    assert_eq!(estados(&respuestas), [201, 409]);
    let gano = usize::from(respuestas[0].estado == 409);
    assert_eq!(respuestas[1 - gano].par(), VENTA_YA_GUARDADA);
    let cantidad = [1, 2][gano];
    assert_eq!(respuestas[gano].json(201)["total"], 450 * cantidad);
    assert_eq!(
        ahora(&servidores[0], &token, 1).await,
        visto(1, 24 - cantidad, 6)
    );
}

// --- CA-4 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_co_05_cada_linea_guarda_su_costo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    otro(&prueba, 4, "Leche inventada", 450, Some(10)).await;
    prueba.costo(BODEGA, &id(4), 380, 1).await;
    let leches = |cantidad: i64| venta(&[linea(4, cantidad, 450)], yape(), cantidad * 450);

    vender(&app, &token, 1, leches(1)).await.json(201);
    let llegan = compra(llegada(4, 10), Some(4_200), None);
    comprar(&app, &token, 1, llegan).await.json(201);
    let guardada = vender(&app, &token, 2, leches(3)).await.json(201);
    assert_eq!(guardada["productos"][0]["stock"], 16);
    // Sin costo conocido queda vacío, y el redondeo se resta una vez: (455 − 380) − 7.
    otro(&prueba, 5, "Yogur inventado", 455, None).await;
    prueba.costo(BODEGA, &id(5), 380, 1).await;
    otro(&prueba, 6, "Chicle inventado", 102, None).await;
    let mezcla = venta(&[linea(5, 1, 455), linea(6, 1, 102)], efectivo(550), 550);
    vender(&app, &token, 3, mezcla).await.json(201);
    vender(&app, &token, 4, co_01()).await.json(201);
    let costos = async || {
        prueba
            .filas(
                "SELECT concat_ws('|', right(venta_id::text, 2), numero, coalesce(costo::text, '-'))
                   FROM venta_lineas ORDER BY 1",
            )
            .await
    };
    let guardados = [
        "01|1|380",
        "02|1|1260",
        "03|1|380",
        "03|2|-",
        "04|1|-",
        "04|2|-",
        "04|3|-",
    ];
    assert_eq!(costos().await, guardados);
    let ganadas = ["01|70", "02|90", "03|68", "04|-"];
    assert_eq!(ganancias(&prueba).await, ganadas);

    // Ni otra compra, ni otro costo, ni el primero de uno que no tenía, ni repetir la venta.
    let lineas = prueba.lineas().await;
    let cara = compra(llegada(4, 2), Some(9_000), None);
    comprar(&app, &token, 2, cara).await.json(201);
    let chicle = edicion(&ahora(&app, &token, 6).await, 102, "unidad");
    guardar_con_costo(&app, &token, 6, chicle, Some(50))
        .await
        .json(200);
    let repetida = venta(&[linea(4, 1, 450)], yape(), 450);
    assert_eq!(
        vender(&app, &token, 1, repetida).await.par(),
        VENTA_YA_GUARDADA,
        "tiene otra hora"
    );
    assert_eq!(prueba.lineas().await, lineas);
    assert_eq!(ganancias(&prueba).await, ganadas);
}

/// Regla 6: se multiplica antes de dividir y la mitad sube. Vale el último costo por unidad, aunque
/// entretanto se haya vendido por kilo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_costo_es_el_ultimo_por_unidad(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // La otra bodega tiene un producto con el mismo identificador y su propio costo.
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    prueba.costo(OTRA_BODEGA, &id(3), 7_777, 1).await;
    // 100 céntimos entre 40 panes: 2.5 cada uno.
    let mut v = 0;
    let mut vende = async |cantidad: i64| {
        v += 1;
        let cuerpo = venta(&[linea(3, cantidad, 30)], yape(), cantidad * 30);
        vender(&app, &token, v, cuerpo).await.json(201);
        let costo = "SELECT coalesce(costo::text, '-') FROM venta_lineas l
                       JOIN ventas v ON v.id = l.venta_id ORDER BY v.version DESC LIMIT 1";
        prueba.filas(costo).await.remove(0)
    };
    assert_eq!(vende(1).await, "-");
    for (l, pagado, cantidad) in [(1, 900, 3), (2, 100, 40)] {
        let cuerpo = compra(llegada(3, cantidad), Some(pagado), None);
        comprar(&app, &token, l, cuerpo).await.json(201);
    }
    assert_eq!(vende(1).await, "3");
    assert_eq!(vende(3).await, "8");
    assert_eq!(vende(2).await, "5");
    assert_eq!(vende(9_999).await, "24998");
    // Por kilo cuesta otra cosa; lo vendido por unidad sigue costando lo que costaba una.
    editar(&app, &token, 3, 900, "kilo").await;
    let en_kilos = con(llegada(3, 1_000), "se_vende_por", "kilo");
    let cuerpo = compra(en_kilos, Some(650), None);
    comprar(&app, &token, 3, cuerpo).await.json(201);
    assert_eq!(vende(4).await, "10");
    editar(&app, &token, 3, 30, "unidad").await;
    assert_eq!(vende(4).await, "10");
}

// --- CA-5 ---

/// La tabla «Marcas»: cada una sola, y lo que no se marca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_entra_y_queda_marcada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let leche = [linea(1, 1, 450)];
    let normal = |pago: Value, total: i64| venta(&leche, pago, total);
    for (v, cuerpo, total, guardada) in [
        // El total declarado puede ser cualquier entero, y vale el del servidor.
        (
            1,
            normal(efectivo(450), 100),
            450,
            "450|0|450|100|450|{total_distinto}",
        ),
        (2, normal(yape(), 0), 450, "450|0|450|0|-|{total_distinto}"),
        (
            3,
            normal(yape(), -1),
            450,
            "450|0|450|-1|-|{total_distinto}",
        ),
        (
            4,
            normal(yape(), i64::MAX),
            450,
            "450|0|450|9223372036854775807|-|{total_distinto}",
        ),
        (
            5,
            normal(yape(), i64::MIN),
            450,
            "450|0|450|-9223372036854775808|-|{total_distinto}",
        ),
        // Declarar el monto sin redondear también es otro total.
        (
            6,
            venta(&[linea(1, 1, 457)], efectivo(500), 457),
            450,
            "457|7|450|457|500|{precio_distinto,total_distinto}",
        ),
        // Subió o bajó: basta una línea.
        (
            7,
            venta(
                &[linea(2, 1, 300), linea(1, 1, 400), linea(3, 1, 30)],
                yape(),
                730,
            ),
            730,
            "730|0|730|730|-|{precio_distinto}",
        ),
        // Vender más de lo que hay no se marca, ni pagar con menos: se guardan como llegaron.
        (
            8,
            venta(&[linea(2, 50, 300)], yape(), 15_000),
            15_000,
            "15000|0|15000|15000|-|{}",
        ),
        (9, normal(efectivo(20), 450), 450, "450|0|450|450|20|{}"),
    ] {
        let respuesta = vender(&app, &token, v, cuerpo.clone()).await.json(201);
        assert_eq!(respuesta["total"], total, "{v}");
        // Las marcas son para el dueño: no van en la respuesta.
        let campos: Vec<&String> = respuesta.as_object().unwrap().keys().collect();
        assert_eq!(campos, ["id", "productos", "total"], "{v}");
        let fila = prueba.ventas().await.pop().unwrap();
        assert!(fila.contains(&format!("|{guardada}|")), "{v}: {fila}");
        // Repetirla no la marca otra vez.
        assert_eq!(vender(&app, &token, v, cuerpo).await.json(200), respuesta);
    }
    assert_eq!(
        prueba
            .lineas()
            .await
            .iter()
            .filter(|fila| fila.starts_with("07"))
            .collect::<Vec<_>>(),
        [
            "07.1|02|1|300|300|300|-|-1@12",
            "07.2|01|1|400|450|400|-|-1@12",
            "07.3|03|1|30|30|30|-|-1@12",
        ]
    );
}

/// Un producto que pasó a kilo: se cobró, y no mueve ningún stock.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_lo_que_paso_a_kilo_no_mueve_stock(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.costo(BODEGA, &id(2), 200, 1).await;
    editar(&app, &token, 2, 900, "kilo").await;
    let en_kilos = con(llegada(2, 2_500), "se_vende_por", "kilo");
    let gaseosa = recibir(&app, &token, 1, en_kilos).await.json(201);
    let libro = prueba.libro().await;

    // Sola: el producto no cambia, ni siquiera su versión.
    let sola = venta(&[linea(2, 3, 300)], yape(), 900);
    let respuesta = vender(&app, &token, 1, sola.clone()).await;
    let esperada = json!({ "id": venta_id(1), "total": 900, "productos": [gaseosa] });
    assert_eq!(respuesta.json(201), esperada);
    assert_eq!(prueba.libro().await, libro);
    assert_eq!(vender(&app, &token, 1, sola).await.json(200), esperada);
    // Con otra que sí se mueve, y con todas las marcas a la vez.
    let mezcla = venta(
        &[linea(2, 1, 300), linea(1, 2, 400), linea(2, 1, 300)],
        yape(),
        1,
    );
    let reloj_loco = con(con(mezcla, "hora", 60_000), "reloj", 60_000);
    let guardada = vender(&app, &token, 2, reloj_loco).await.json(201);
    assert_eq!(guardada["productos"], json!([gaseosa, visto(1, 22, 9)]));
    assert_eq!(
        prueba.ventas().await,
        [
            "01|yape_plin|900|0|900|900|-|{forma_cambiada}|8|900480317",
            "02|yape_plin|1400|0|1400|1|-|\
             {forma_cambiada,hora_corregida,precio_distinto,total_distinto}|9|900480317",
        ]
    );
    // Lleva su costo por unidad, y nada del catálogo de hoy.
    assert_eq!(
        prueba.lineas().await,
        [
            "01.1|02|3|300|-|900|600|-",
            "02.1|02|1|300|-|300|200|-",
            "02.2|01|2|400|450|800|-|-2@9",
            "02.3|02|1|300|-|300|200|-",
        ]
    );
}

/// Con el programa de verdad: al registro van las dos cifras y nada más, y un error de la base, que
/// trae la fila entera, no dice qué se vendió, quién ni cuánto costó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ca_10_lo_que_queda_en_el_registro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, token) = con_mostrador(&prueba).await;
    prueba.costo(BODEGA, &id(1), 7_319, 1).await;
    let clave = archivo_de_clave("p006-registro.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "p006-registro",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave)],
    );
    programa.esperar_que_escuche();
    let vende = |v: u32, declarado: i64| {
        let cuerpo = venta(&[linea(1, 11, 611)], yape(), declarado);
        programa.pedir("PUT", &ruta_venta(v), Some(&token), Some(cuerpo))
    };
    let al_arrancar = programa.registro();
    vende(1, 6_721).json(201);
    assert_eq!(programa.registro(), al_arrancar, "el total era el mismo");
    vende(2, 5_843).json(201);
    let registro = programa.registro();
    let con_dos_cifras = registro.strip_prefix(&al_arrancar).unwrap();
    // En céntimos o en soles.
    let cifras = con_dos_cifras.replace('.', "");
    assert!(
        cifras.contains("5843") && cifras.contains("6721"),
        "{registro}"
    );

    let mut textos = vec![con_dos_cifras.to_owned()];
    for tabla in ["ventas", "venta_lineas"] {
        romper(&prueba, tabla).await;
        let respuesta = vende(3, 6_721);
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{tabla}");
        prueba
            .sql(&format!("DROP TRIGGER rechazar ON {tabla}"))
            .await;
    }
    textos.push(programa.registro());
    assert_ne!(textos[1], registro, "el fallo no quedó registrado");
    let textos = textos.join("\n");
    for dato in [
        "7319",
        "73.19",
        "80509",
        "805.09",
        "Leche",
        "7751271021975",
        CELULAR,
        &token,
        &id(1),
        &venta_id(2),
        &venta_id(3),
        BODEGA,
        DISPOSITIVO,
    ] {
        assert!(!textos.contains(dato), "{dato}: {textos}");
    }
}

/// De `ATAQUES.md`: bajar el precio, vender y reponerlo. La venta queda a 0.50 y con su autor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ca_10_vender_a_medio_sol_y_reponer_el_precio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, _) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    editar(&app, &vendedor, 1, 50, "unidad").await;
    let barata = venta(&[linea(1, 2, 50)], efectivo(100), 100);
    vender(&app, &vendedor, 1, barata).await.json(201);
    editar(&app, &vendedor, 1, 450, "unidad").await;
    assert_eq!(
        prueba.ventas().await,
        ["01|efectivo|100|0|100|100|100|{}|7|900480319"]
    );
    assert_eq!(prueba.lineas().await, ["01.1|01|2|50|50|100|-|-2@7"]);
    let celular = "SELECT dispositivo::text FROM ventas";
    assert_eq!(prueba.filas(celular).await, [OTRO_DISPOSITIVO]);
    assert_eq!(
        prueba.anotado(0).await,
        [
            "precio_cambiado|900480319|01|450|50",
            "precio_cambiado|900480319|01|50|450",
        ]
    );
}

// --- CA-6 ---

/// Uno de otra bodega y uno que no existe dan lo mismo, letra por letra, aunque los demás estén.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_producto_ajeno_da_404(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba
        .producto(
            OTRA_BODEGA,
            &id(9),
            "2413860000017",
            "Yuca ajena",
            "unidad",
            380,
        )
        .await;
    let foto = prueba.foto(None).await;
    for n in [8, 9] {
        for lineas in [
            vec![linea(n, 1, 380)],
            vec![linea(1, 1, 450), linea(n, 1, 380)],
            vec![linea(n, 1, 380), linea(1, 1, 450)],
        ] {
            let respuesta = vender(&app, &token, 1, venta(&lineas, yape(), 830)).await;
            assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{lineas:?}");
            assert_eq!(prueba.foto(None).await, foto, "{lineas:?}");
        }
    }
    // El identificador no quedó gastado. Los topes van antes que buscar el producto.
    let en_cero = venta(&[linea(9, 0, 380)], yape(), 0);
    assert_eq!(vender(&app, &token, 1, en_cero).await.par(), VENTA_INVALIDA);
    vender(&app, &token, 1, co_01()).await.json(201);
}

/// La tabla «Topes»: lo que justo entra y lo que sigue. De `ATAQUES.md`: −3 y 999 999 999 unidades,
/// y S/ 0.05 en efectivo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_los_topes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let foto = prueba.foto(None).await;
    let una = |cantidad: i64, precio: i64| vec![linea(1, cantidad, precio)];
    let mut casos = vec![
        (vec![], yape()),
        (vec![linea(1, 1, 450); 201], yape()),
        // 99 999 990 y 10 más: un céntimo sobre el tope.
        (vec![linea(1, 10, 9_999_999), linea(1, 10, 1)], yape()),
        (vec![linea(1, 10, 9_999_999), linea(1, 10, 1)], efectivo(1)),
        (una(9_999, 9_999_999), yape()),
        (vec![linea(1, 9_999, 9_999_999); 200], yape()),
        // En efectivo quedaría en S/ 0.00.
        (una(1, 5), efectivo(5)),
        (una(9, 1), efectivo(10)),
        // Una mala entre buenas.
        (vec![linea(1, 1, 450), linea(2, -1, 300)], yape()),
        (vec![linea(1, 1, 450), linea(2, 1, 0)], yape()),
    ];
    for cantidad in [0, -3, 10_000, 999_999_999, i64::MIN, i64::MAX] {
        casos.push((una(cantidad, 450), yape()));
    }
    for precio in [0, -450, 10_000_000, i64::MIN, i64::MAX] {
        casos.push((una(1, precio), yape()));
    }
    for paga_con in [0, -1, 100_000_000, i64::MIN, i64::MAX] {
        casos.push((una(1, 450), efectivo(paga_con)));
    }
    for (lineas, pago) in casos {
        let cuerpo = venta(&lineas, pago, 450);
        let respuesta = vender(&app, &token, 1, cuerpo.clone()).await;
        let primeras = &lineas[..lineas.len().min(2)];
        assert_eq!(
            respuesta.par(),
            VENTA_INVALIDA,
            "{primeras:?} {}",
            cuerpo["pago"]
        );
        assert_eq!(prueba.foto(None).await, foto, "{primeras:?}");
    }

    for (v, lineas, pago, total) in [
        (1, una(1, 1), yape(), 1),
        (2, una(1, 5), tarjeta(), 5),
        (3, una(1, 10), efectivo(1), 10),
        (4, una(9_999, 1), efectivo(99_999_999), 9_990),
        (5, una(1, 9_999_999), yape(), 9_999_999),
        // Justo el tope: 99 999 990 y 9.
        (
            6,
            vec![linea(1, 10, 9_999_999), linea(1, 9, 1)],
            yape(),
            99_999_999,
        ),
        (
            7,
            vec![linea(1, 10, 9_999_999), linea(1, 9, 1)],
            efectivo(99_999_990),
            99_999_990,
        ),
        (8, vec![linea(1, 1, 450); 200], yape(), 90_000),
    ] {
        let guardada = vender(&app, &token, v, venta(&lineas, pago, total)).await;
        assert_eq!(guardada.json(201)["total"], total, "{v}");
    }
    assert_eq!(prueba.lineas().await.len(), 209);
}

/// `valores.md`, «Errores nuevos»: una línea o un pago en forma de lista vale igual que el objeto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_en_forma_de_lista_es_la_misma(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let original = venta(&[linea(1, 2, 450)], efectivo(1_000), 900);
    let lineas = json!([["unidad", id(1), 2, 450]]);
    let en_lista = con(original.clone(), "lineas", lineas);
    let en_lista = con(en_lista, "pago", json!(["efectivo", 1_000]));
    let guardada = vender(&app, &token, 1, en_lista).await.json(201);
    assert_eq!(vender(&app, &token, 1, original).await.json(200), guardada);
}

// --- CA-7 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_co_08_vender_sin_stock(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    otro(&prueba, 4, "Arroz inventado", 560, Some(0)).await;
    let dos = venta(&[linea(4, 2, 560)], yape(), 1_120);
    let guardada = vender(&app, &token, 1, dos).await.json(201);
    assert_eq!(guardada["total"], 1_120);
    let arroz = &guardada["productos"][0];
    assert_eq!(
        (&arroz["stock"], &arroz["contado"]),
        (&json!(-2), &json!(true))
    );
    let queda = recibir(&app, &token, 1, llegada(4, 10)).await.json(201);
    assert_eq!(
        (&queda["stock"], &queda["contado"]),
        (&json!(8), &json!(true))
    );
}

/// De `ATAQUES.md`: queda una gaseosa y dos celulares la venden a la vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_dos_celulares_venden_la_ultima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    otro(&prueba, 4, "Gaseosa de litro", 300, Some(1)).await;
    let celular = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    let una = || venta(&[linea(4, 1, 300)], yape(), 300);
    // En el mismo servidor y en dos: primero la última, después la que ya no hay.
    for (vez, servidores) in [vec![app.clone()], vec![app.clone(), prueba.servidor(CLAVE)]]
        .into_iter()
        .enumerate()
    {
        let v = u32::try_from(vez).unwrap() * 2;
        let ventas = vec![(token.as_str(), v, una()), (celular.as_str(), v + 1, una())];
        let respuestas = vender_a_la_vez(&prueba, &servidores, ventas).await;
        let mut quedan: Vec<i64> = respuestas
            .iter()
            .map(|r| r.json(201)["productos"][0]["stock"].as_i64().unwrap())
            .collect();
        quedan.sort_unstable();
        let habia = 1 - 2 * i64::try_from(vez).unwrap();
        assert_eq!(quedan, [habia - 2, habia - 1]);
        assert_eq!(ahora(&app, &token, 4).await["stock"], habia - 2);
    }
    assert_eq!(prueba.ventas().await.len(), 4);
}

/// Corregir, recibir, cambiar el precio o la forma mientras entra una venta de 2: en los dos órdenes
/// la venta entra entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_una_venta_cruzada_nunca_se_pierde(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let hoy = json!({ "codigo": null, "nombre": "Atún inventado", "edicion": 1 });
    let ruta = |n: u32| format!("/v1/productos/{}", id(n));
    let a_kilo = |n: u32| (ruta(n), edicion(&hoy, 700, "kilo"));
    let mas_caro = |n: u32| (ruta(n), edicion(&hoy, 750, "unidad"));
    let cuenta = |n: u32| (ruta_correccion(n), correccion(n, 10, 7, Some("conteo")));
    let llega = |n: u32| (ruta_llegada(n), llegada(n, 5));
    // Cada caso con su producto: qué se cruza, si va antes que la venta, su estado, el stock que
    // queda y las marcas.
    for (n, (otra, antes, estado, queda, marcas)) in (10..).zip([
        (
            &cuenta as &dyn Fn(u32) -> (String, Value),
            true,
            201,
            5,
            "{}",
        ),
        // Contó 7 donde había 10 y ya había 8: se le dice, y no pisa la venta.
        (&cuenta, false, 409, 8, "{}"),
        (&llega, true, 201, 13, "{}"),
        (&llega, false, 201, 13, "{}"),
        (&mas_caro, true, 200, 8, "{precio_distinto}"),
        (&mas_caro, false, 200, 8, "{}"),
        (&a_kilo, true, 200, 0, "{forma_cambiada}"),
        (&a_kilo, false, 200, 0, "{}"),
    ]) {
        otro(&prueba, n, "Atún inventado", 700, Some(10)).await;
        let suya = (ruta_venta(n), venta(&[linea(n, 2, 700)], yape(), 1_400));
        let mut pedidos = [otra(n), suya];
        let mut esperados = vec![estado, 201];
        if !antes {
            pedidos.reverse();
            esperados.reverse();
        }
        let envios = pedidos.map(|(ruta, cuerpo)| (token.as_str(), ruta, cuerpo));
        let respuestas = poner_en_orden(&prueba, &app, envios).await;
        let vistos: Vec<u16> = respuestas.iter().map(|r| r.estado).collect();
        assert_eq!(vistos, esperados, "{n}");
        assert_eq!(ahora(&app, &token, n).await["stock"], queda, "{n}");
        let fila = prueba.ventas().await.pop().unwrap();
        assert!(
            fila.starts_with(&format!("{n}|yape_plin|1400|0|1400|1400|-|{marcas}|")),
            "{fila}"
        );
    }
}

// --- CA-8 ---

/// La tabla «Hora», el borde de los 5 minutos y los relojes imposibles.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_la_hora_que_vale(_: PgPoolOptions, conexion: PgConnectOptions) {
    const MINUTO: i64 = 60_000;
    const DIA: i64 = 86_400_000;
    const ULTIMO: i64 = 253_402_300_799_999;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let ya = reloj();
    // Venta y envío según el celular, hace cuánto queda en segundos, y si va marcada. Las leches se
    // contaron al empezar: lo que se vendió más de 5 minutos antes llegó tras contar (spec 014).
    for (v, (que, hora, envio, hace, marcada)) in (1..).zip([
        ("bien", ya - 10 * MINUTO, ya, 600, false),
        (
            "adelantado 2 años",
            ya + 730 * DIA - 10 * MINUTO,
            ya + 730 * DIA,
            600,
            true,
        ),
        (
            "atrasado 2 años",
            ya - 730 * DIA - 10 * MINUTO,
            ya - 730 * DIA,
            600,
            true,
        ),
        ("corregido entre los dos", ya + 730 * DIA, ya, 0, true),
        ("sin internet dos días", ya - 2 * DIA, ya, 172_800, false),
        ("el reloj volvió un segundo", ya + 1_000, ya, 0, false),
        ("adelantado 4:50", ya + 290_000, ya + 290_000, 0, false),
        ("adelantado 5:10", ya + 310_000, ya + 310_000, 0, true),
        // Con menos de 5 minutos de diferencia vale la del celular: así tampoco cuenta lo que
        // tarda el pedido en llegar y en esperar su turno.
        ("atrasado 4:50", ya - 290_000, ya - 290_000, 290, false),
        ("tardó 10 s en llegar", ya - 10_000, ya - 10_000, 10, false),
        ("atrasado 5:10", ya - 310_000, ya - 310_000, 0, true),
        // La bodega existe desde hace 30 días.
        ("antes de la bodega", ya - 31 * DIA, ya, 2_592_000, true),
        ("de punta a punta", 0, ULTIMO, 2_592_000, true),
        ("al revés", ULTIMO, 0, 0, true),
        ("en 1970", 0, 0, 0, true),
        ("en el año 9999", ULTIMO, ULTIMO, 0, true),
    ]) {
        let cuerpo = venta(&[linea(1, 1, 450)], yape(), 450);
        let cuerpo = con(con(cuerpo, "hora", hora), "reloj", envio);
        vender(&app, &token, v, cuerpo).await.json(201);
        let fila = prueba
            .filas(
                "SELECT concat_ws('|', extract(epoch FROM recibida_en - hora)::bigint,
                                  ARRAY(SELECT unnest(marcas) ORDER BY 1)::text, (extract(epoch FROM hora_celular) * 1000)::bigint,
                                  (extract(epoch FROM reloj_celular) * 1000)::bigint,
                                  hora <= recibida_en)
                   FROM ventas ORDER BY version DESC LIMIT 1",
            )
            .await;
        let (quedo, resto) = fila[0].split_once('|').unwrap();
        // El servidor y la base pueden mirar la hora con un instante de diferencia.
        let error = quedo.parse::<i64>().unwrap() - hace;
        assert!((0..=5).contains(&error), "{que}: quedó hace {quedo} s");
        let mut esperadas = Vec::new();
        esperadas.extend(marcada.then_some("hora_corregida"));
        esperadas.extend((hace > 300).then_some("llego_tras_contar"));
        let marcas = format!("{{{}}}", esperadas.join(","));
        assert_eq!(resto, format!("{marcas}|{hora}|{envio}|t"), "{que}");
    }
}

/// El día es el de Lima: cambia a las 05:00:00 UTC.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_dia_es_el_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    const DIA: i64 = 86_400_000;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let utc = "to_char(hora AT TIME ZONE 'UTC', 'HH24:MI:SS')";
    let consulta = format!(
        "SELECT concat_ws(' ', {utc}, dia - (hora AT TIME ZONE 'UTC')::date) FROM ventas
          ORDER BY version DESC LIMIT 1"
    );
    for (v, segundos, esperado) in [
        (100, 5 * 3_600 - 1, "04:59:59 -1"),
        (200, 5 * 3_600, "05:00:00 0"),
        (300, 0, "00:00:00 -1"),
        (400, 86_399, "23:59:59 0"),
    ] {
        // La hora se cuenta desde que llega: si la máquina se demora, cae en el segundo siguiente
        // y se vende otra vez.
        let mut quedo = String::new();
        for intento in 0..10 {
            let ya = reloj();
            let hora = (ya / DIA - 1) * DIA + segundos * 1_000;
            let cuerpo = venta(&[linea(1, 1, 450)], yape(), 450);
            let cuerpo = con(con(cuerpo, "hora", hora), "reloj", ya);
            vender(&app, &token, v + intento, cuerpo).await.json(201);
            quedo = prueba.filas(&consulta).await.remove(0);
            if quedo[..8] == esperado[..8] {
                break;
            }
        }
        assert_eq!(quedo, esperado);
    }
}

// --- CA-9 ---

/// La comprobación de ventas que corre al terminar cada prueba, con cada descuadre sembrado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cada_descuadre_hace_fallar_la_prueba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    let (app, token) = con_mostrador(&prueba).await;
    // Dos bien hechas: la primera con tres líneas, y la segunda de uno que pasó a kilo.
    vender(&app, &token, 1, co_01()).await.json(201);
    otro(&prueba, 4, "Queso inventado", 700, None).await;
    editar(&app, &token, 4, 900, "kilo").await;
    let de_antes = venta(&[linea(4, 1, 700)], yape(), 700);
    vender(&app, &token, 2, de_antes).await.json(201);
    // Donde cambia el libro también cambia el stock: así solo se nota lo de las ventas.
    let (leche, gaseosa) = (id(1), id(2));
    let (primera, segunda) = (venta_id(1), venta_id(2));
    let de_leche = "UPDATE movimientos_stock SET";
    let la_venta = format!("WHERE tipo = 'venta' AND producto_id = '{leche}'");
    let linea_1 = format!("WHERE venta_id = '{primera}' AND numero = 1");
    let mal =
        |v: u32, lleva: &str, tocan: &str| format!("venta 0{v}: lleva {lleva} y le tocan {tocan}");
    let casos = [
        (
            format!("DELETE FROM venta_lineas WHERE venta_id = '{segunda}'"),
            "venta 02: tiene 0 líneas y la última es la 0".to_owned(),
        ),
        (
            format!(
                "UPDATE venta_lineas SET numero = 4 WHERE venta_id = '{primera}' AND numero = 2"
            ),
            "venta 01: tiene 3 líneas y la última es la 4".to_owned(),
        ),
        (
            format!("UPDATE venta_lineas SET numero = 2 WHERE venta_id = '{segunda}'"),
            "venta 02: tiene 1 líneas y la última es la 2".to_owned(),
        ),
        (
            "UPDATE ventas SET monto_exacto = 1510, total = 1510, total_declarado = 1510
              WHERE medio = 'efectivo'"
                .to_owned(),
            "venta 01: cobra 1510 y sus líneas suman 1500".to_owned(),
        ),
        (
            format!("UPDATE venta_lineas SET producto_id = '{gaseosa}' {linea_1}"),
            "venta 01, línea 1: 1 de 02 y en el libro venta -1 de 01 por unidad".to_owned(),
        ),
        (
            format!(
                "{de_leche} cambio = -2 {la_venta};
                 UPDATE productos SET stock = stock - 1 WHERE id = '{leche}'"
            ),
            "venta 01, línea 1: 1 de 01 y en el libro venta -2 de 01 por unidad".to_owned(),
        ),
        (
            // Devuelta por sí misma: la base no deja una anulación que no diga cuál devuelve.
            format!("{de_leche} tipo = 'anulacion', anula = id {la_venta}"),
            "venta 01, línea 1: 1 de 01 y en el libro anulacion -1 de 01 por unidad".to_owned(),
        ),
        (
            format!(
                "{de_leche} por_kilo = true {la_venta};
                 UPDATE productos SET stock = stock + 1 WHERE id = '{leche}'"
            ),
            "venta 01, línea 1: 1 de 01 y en el libro venta -1 de 01 por kilo".to_owned(),
        ),
        // Sin su línea: el movimiento queda suelto.
        (
            format!(
                "UPDATE venta_lineas SET movimiento_id = NULL, precio_catalogo = NULL {linea_1};
                 UPDATE ventas SET marcas = '{{forma_cambiada}}' WHERE id = '{primera}'"
            ),
            "el libro vende -1 de 01 sin ninguna venta".to_owned(),
        ),
        (
            format!("UPDATE venta_lineas SET precio_catalogo = NULL {linea_1}"),
            "venta 01, línea 1: el precio del catálogo y el movimiento van los dos o ninguno"
                .to_owned(),
        ),
        // Cada marca: la que falta y la que sobra.
        (
            format!("UPDATE ventas SET marcas = '{{}}' WHERE id = '{segunda}'"),
            mal(2, "{}", "{forma_cambiada}"),
        ),
        (
            format!("UPDATE ventas SET marcas = '{{forma_cambiada}}' WHERE id = '{primera}'"),
            mal(1, "{forma_cambiada}", "{}"),
        ),
        (
            format!("UPDATE ventas SET total_declarado = 1 WHERE id = '{primera}'"),
            mal(1, "{}", "{total_distinto}"),
        ),
        (
            format!("UPDATE ventas SET marcas = '{{total_distinto}}' WHERE id = '{primera}'"),
            mal(1, "{total_distinto}", "{}"),
        ),
        (
            format!("UPDATE venta_lineas SET precio_catalogo = 451 {linea_1}"),
            mal(1, "{}", "{precio_distinto}"),
        ),
        (
            format!("UPDATE ventas SET marcas = '{{precio_distinto}}' WHERE id = '{primera}'"),
            mal(1, "{precio_distinto}", "{}"),
        ),
        (
            format!(
                "UPDATE ventas SET hora_celular = hora + interval '301 seconds' WHERE id = '{primera}'"
            ),
            mal(1, "{}", "{hora_corregida}"),
        ),
        (
            format!("UPDATE ventas SET marcas = '{{hora_corregida}}' WHERE id = '{primera}'"),
            mal(1, "{hora_corregida}", "{}"),
        ),
    ];
    // Cómo estaba todo, para dejarlo igual después de cada uno.
    let tablas = ["productos", "movimientos_stock", "ventas", "venta_lineas"];
    for tabla in tablas {
        prueba
            .sql(&format!(
                "CREATE TABLE antes_{tabla} AS SELECT * FROM {tabla}"
            ))
            .await;
    }
    let regreso = "
        DELETE FROM venta_lineas;
        UPDATE movimientos_stock m SET (producto_id, tipo, por_kilo, cambio, anula)
             = (a.producto_id, a.tipo, a.por_kilo, a.cambio, a.anula)
          FROM antes_movimientos_stock a WHERE a.id = m.id;
        UPDATE productos p SET stock = a.stock FROM antes_productos a WHERE a.id = p.id;
        UPDATE ventas v SET (monto_exacto, total, total_declarado, hora_celular, marcas)
             = (a.monto_exacto, a.total, a.total_declarado, a.hora_celular, a.marcas)
          FROM antes_ventas a WHERE a.id = v.id;
        INSERT INTO venta_lineas SELECT * FROM antes_venta_lineas;";
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    for (cambio, dice) in casos {
        assert_eq!(soltar(), None, "antes de: {cambio}");
        prueba.sql(&cambio).await;
        let fallo = soltar().unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(fallo.contains("las ventas no cuadran"), "{cambio}: {fallo}");
        assert!(fallo.contains(&dice), "{cambio}: {fallo}");
        prueba.sql(regreso).await;
    }
    // Y uno del stock, con ventas de por medio, se sigue notando.
    prueba
        .sql("UPDATE productos SET stock = stock + 1 WHERE precio = 450")
        .await;
    let fallo = soltar().unwrap();
    assert!(fallo.contains("el stock no cuadra con su libro"), "{fallo}");
    prueba.sql(regreso).await;
}

// --- CA-10 ---

/// Dos bodegas iguales, salvo que en una hay costos. Un vendedor de cada una hace lo mismo y lee lo
/// mismo, letra por letra; y el dueño, lo mismo que su vendedor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_nada_delata_que_hay_costos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut tokens = Vec::new();
    for (n, bodega, celular, del_vendedor) in [
        (1, BODEGA, CELULAR, VENDEDOR),
        (2, OTRA_BODEGA, OTRO_CELULAR, OTRO_VENDEDOR),
    ] {
        prueba.cuenta(bodega, celular).await;
        prueba.vendedor(bodega, del_vendedor).await;
        sembrar(&prueba, bodega).await;
        tokens.push([
            prueba.sesion(del_vendedor, OTRO_DISPOSITIVO, n).await,
            prueba.sesion(celular, DISPOSITIVO, n + 10).await,
        ]);
    }
    // Uno se vende perdiendo dinero y otro no cuesta casi nada.
    prueba.costo(BODEGA, &id(1), 7_319, 1).await;
    prueba.costo(BODEGA, &id(2), 1, 100).await;
    let barata = venta(&[linea(1, 1, 50), linea(2, 1, 300)], yape(), 5);
    let mut vistos = Vec::new();
    for (v, cuerpo) in [
        (1, co_01()),
        (2, barata),
        (1, con(co_01(), "total", 1)),
        (3, venta(&[linea(1, 1, 450), linea(8, 1, 1)], yape(), 451)),
        (3, venta(&[linea(1, 0, 450)], yape(), 0)),
        (3, con(co_01(), "costo", 380)),
    ] {
        let mut textos = Vec::new();
        for [vendedor, dueno] in &tokens {
            // El vendedor, y después el dueño con lo mismo: la segunda ya está guardada.
            let primera = vender(&app, vendedor, v, cuerpo.clone()).await;
            let segunda = vender(&app, dueno, v, cuerpo.clone()).await;
            vistos.push(primera.estado);
            vistos.push(segunda.estado);
            assert_eq!(primera.texto, segunda.texto);
            for palabra in ["costo", "7319", "ganancia", "marcas", "distinto"] {
                assert!(
                    !primera.texto.contains(palabra),
                    "{palabra}: {}",
                    primera.texto
                );
            }
            textos.push(primera.texto);
        }
        assert_eq!(textos[0], textos[1], "{cuerpo}");
    }
    vistos.sort_unstable();
    vistos.dedup();
    assert_eq!(vistos, [200, 201, 400, 404, 409, 422]);
    // Quién la hizo es quien la envió primero, también si es un vendedor.
    let quienes = "SELECT DISTINCT u.rol FROM ventas v
                     JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id";
    assert_eq!(prueba.filas(quienes).await, ["vendedor"]);
    let costos = format!(
        "SELECT coalesce(sum(costo), 0)::text FROM venta_lineas WHERE bodega_id = '{BODEGA}'"
    );
    assert_eq!(prueba.filas(&costos).await, ["14638"], "sí se guardaron");
}

// --- CA-11 ---

/// 200 líneas de productos distintos, 9 999 de cada uno.
fn enorme() -> Value {
    let lineas: Vec<Value> = (1_001..=1_200).map(|n| linea(n, 9_999, 50)).collect();
    let cuerpo = venta(&lineas, efectivo(99_999_990), 99_990_000);
    // No cabe en los 16 KB de las demás rutas.
    assert!(cuerpo.to_string().len() > 16_384);
    cuerpo
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_11_cien_ventas_enormes_no_frenan_a_otra_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const UN_SEGUNDO: Duration = Duration::from_secs(1);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT '{BODEGA}', ('94094c70-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    lpad(n::text, 13, '0'), repeat('ñ', 60), 'unidad', 50, 5
               FROM generate_series(1001, 1200) n;
             INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id)
             SELECT p.bodega_id, p.id, 9999999, 9999, false, c, u.id
               FROM productos p, generate_series(1, 5) c, usuarios u WHERE p.precio = 50;"
        ))
        .await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    let otra = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;

    let inicio = Instant::now();
    let guardada = vender(&app, &token, 0, enorme()).await.json(201);
    let tardo = inicio.elapsed();
    assert!(tardo <= UN_SEGUNDO, "sola tardó {tardo:?}");
    assert_eq!(guardada["total"], 99_990_000);
    assert_eq!(guardada["productos"].as_array().unwrap().len(), 200);

    let avalancha: Vec<_> = (1..=100)
        .map(|v| {
            // Escritos antes de empezar: lo que tarda la prueba en armarlos no es del servidor.
            let pedido = Request::builder()
                .method("PUT")
                .uri(ruta_venta(v))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(enorme().to_string()))
                .unwrap();
            let app = app.clone();
            tokio::spawn(async move {
                let inicio = Instant::now();
                let respuesta = enviar(&app, pedido).await;
                (respuesta, inicio.elapsed())
            })
        })
        .collect();
    let (mut peor, mut veces) = (Duration::ZERO, 0);
    while avalancha.iter().any(|venta| !venta.is_finished()) {
        let inicio = Instant::now();
        vender(&app, &otra, veces, co_01()).await.json(201);
        peor = peor.max(inicio.elapsed());
        veces += 1;
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(peor <= UN_SEGUNDO, "la otra bodega esperó {peor:?}");
    assert!(veces >= 10, "no se cruzaron: {veces}");
    let mut entraron = 1;
    for venta in avalancha {
        let (respuesta, tardo) = venta.await.unwrap();
        if respuesta.estado == 503 {
            // En una máquina lenta no alcanza el turno para todas: 5 segundos y ni uno más.
            assert_eq!(respuesta.par(), NO_DISPONIBLE);
            assert!(tardo >= Duration::from_secs(5), "se rindió a los {tardo:?}");
        } else {
            assert_eq!(respuesta.estado, 201, "{}", respuesta.texto);
            entraron += 1;
        }
        assert!(tardo <= Duration::from_secs(8), "tardó {tardo:?}");
    }
    assert!(entraron > 20, "solo entraron {entraron}");
    let stock = ahora(&app, &token, 1_200).await["stock"].clone();
    assert_eq!(stock, -9_999 * entraron);
}

// --- CA-12 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_otro_celular_baja_el_stock_nuevo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let otro_celular = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    let baja = async |desde: i64| {
        let ruta = format!("/v1/productos?desde={desde}");
        pedir(&app, "GET", &ruta, Some(&otro_celular), None).await
    };
    assert_eq!(baja(5).await.par(), SIN_PRODUCTOS);

    let cuerpo = venta(&[linea(3, 2, 30), linea(1, 1, 400)], yape(), 460);
    vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    // Solo los que se vendieron. El precio sigue en 450, el pan sigue sin contar y las ediciones
    // no se mueven.
    let lista = baja(5).await.json(200);
    let mut productos = lista["productos"].as_array().unwrap().clone();
    productos.sort_by_key(|p| p["id"].to_string());
    assert_eq!(productos, [visto(1, 23, 6), sin_contar(3, -2, 6)]);
    assert_eq!(baja(6).await.par(), SIN_PRODUCTOS);
    // Repetirla no hace bajar nada.
    vender(&app, &token, 1, cuerpo).await.json(200);
    assert_eq!(baja(6).await.par(), SIN_PRODUCTOS);
    assert_eq!(prueba.anotado(0).await, NADA);
    // Quien estaba editando guarda sin ningún choque.
    let editado = edicion(&visto(1, 24, 4), 480, "unidad");
    let ruta = format!("/v1/productos/{}", id(1));
    let guardado = poner(&app, &otro_celular, &ruta, editado).await.json(200);
    assert_eq!(
        (&guardado["stock"], &guardado["precio"]),
        (&json!(23), &json!(480))
    );
}

// --- CA-13 ---

#[sqlx::test(migrations = false)]
async fn ca_13_migrar_una_base_de_la_005(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(5, &prueba.admin).await.unwrap();
    let mut tokens = Vec::new();
    for (n, bodega, celular) in [(1, BODEGA, CELULAR), (2, OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
        tokens.push(prueba.sesion(celular, DISPOSITIVO, n).await);
        sembrar(&prueba, bodega).await;
        prueba.costo(bodega, &id(1), 380, 1).await;
        // En la 005 ya podía haber quedado uno sin contar y bajo cero.
        prueba
            .mover(bodega, &id(3), "correccion", "cambio_de_forma", -14)
            .await;
        prueba
            .sql(&format!(
                "INSERT INTO compras (bodega_id, id, pagado)
                 SELECT bodega_id, id, 700 FROM movimientos_stock
                  WHERE bodega_id = '{bodega}' AND cambio = 10;
                 INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
                 SELECT bodega_id, id, '{DISPOSITIVO}', 'ingreso' FROM usuarios
                  WHERE bodega_id = '{bodega}'"
            ))
            .await;
    }
    let antes = prueba.foto(None).await;
    assert_eq!(antes.len(), 24);

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    let antes = con_la_columna_de_la_013(con_la_columna_de_la_009(antes));
    let antes = con_las_columnas_de_la_017(con_las_columnas_de_la_014(antes));
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        antes
    );
    let app = prueba.servidor(CLAVE);
    for token in &tokens {
        let guardada = vender(&app, token, 1, co_01()).await.json(201);
        let productos = [visto(1, 23, 7), visto(2, 7, 7), sin_contar(3, -19, 7)];
        assert_eq!(guardada["productos"], json!(productos));
        let llega = recibir(&app, token, 1, llegada(3, 50)).await.json(201);
        assert_eq!(llega, visto(3, 50, 8));
    }

    // Borrar una bodega con ventas se lleva todo lo suyo, y nada de la otra.
    let ajena = prueba.foto(Some(OTRA_BODEGA)).await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{BODEGA}'"))
        .await;
    assert_eq!(prueba.foto(Some(BODEGA)).await, NADA);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, ajena);
    let quedan = "SELECT count(DISTINCT v.bodega_id) || '/' || count(*)
                    FROM ventas v JOIN venta_lineas l ON l.venta_id = v.id";
    assert_eq!(prueba.filas(quedan).await, ["1/3"]);
}

// --- CA-14 ---

/// La base se queda trabada con una venta adentro: a esa le toca 503 en 3 segundos, y a las que
/// esperaban su turno también, y no una tras otra. Lo demás está en
/// `la_base_se_congela_con_conexiones_abiertas`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_si_la_base_no_responde_nadie_espera_de_mas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let foto = prueba.foto(None).await;
    let candado = con_candado(&prueba).await;
    let inicio = Instant::now();
    let ventas: Vec<_> = (1..=8)
        .map(|v| {
            let (app, token) = (app.clone(), token.clone());
            tokio::spawn(async move {
                let respuesta = vender(&app, &token, v, co_01()).await;
                (respuesta, inicio.elapsed())
            })
        })
        .collect();
    assert!(detenidos(&prueba, 1, &ventas).await);
    // Aunque sean ocho, ocupan una sola conexión de la bodega.
    tokio::time::sleep(Duration::from_millis(150)).await;
    let ocupadas = "SELECT count(*)::text FROM pg_stat_activity
                     WHERE datname = current_database() AND usename = 'mb_tienda'
                       AND wait_event_type = 'Lock'";
    assert_eq!(prueba.filas(ocupadas).await, ["1"]);
    for venta in ventas {
        let (respuesta, tardo) = venta.await.unwrap();
        assert_eq!(respuesta.par(), NO_DISPONIBLE);
        assert!(tardo <= Duration::from_secs(3), "tardó {tardo:?}");
    }
    candado.rollback().await.unwrap();
    assert_eq!(prueba.foto(None).await, foto);
    // Al volver, sirve, y ninguno de esos identificadores quedó gastado.
    for v in 1..=8 {
        vender(&app, &token, v, co_01()).await.json(201);
    }
}

/// La señal se corta en un momento distinto cada vez, y el celular repite.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_cortada_y_repetida_queda_una_sola(_: PgPoolOptions, conexion: PgConnectOptions) {
    const CUANTAS: u32 = 30;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let mut ya_estaban = 0;
    for n in 0..CUANTAS {
        let cuerpo = co_01();
        let cortada = tokio::spawn({
            let (app, token, cuerpo) = (app.clone(), token.clone(), cuerpo.clone());
            async move { vender(&app, &token, n, cuerpo).await }
        });
        tokio::time::sleep(Duration::from_micros(u64::from(n) * 400)).await;
        cortada.abort();
        let respuesta = vender(&app, &token, n, cuerpo).await;
        assert!(
            matches!(respuesta.estado, 200 | 201),
            "{n}: {}",
            respuesta.texto
        );
        ya_estaban += u32::from(respuesta.estado == 200);
        let leche = 23 - i64::from(n);
        assert_eq!(
            respuesta.json(respuesta.estado)["productos"][0]["stock"],
            leche
        );
    }
    assert!(ya_estaban < CUANTAS, "ningún corte llegó a tiempo");
    assert_eq!(prueba.ventas().await.len(), 30);
    assert_eq!(prueba.lineas().await.len(), 90);

    // Cortadas adentro y en la fila: no queda nada tomado, y la siguiente pasa enseguida.
    let candado = con_candado(&prueba).await;
    let cortadas: Vec<_> = (100..103)
        .map(|v| {
            let (app, token) = (app.clone(), token.clone());
            tokio::spawn(async move { vender(&app, &token, v, co_01()).await })
        })
        .collect();
    let detenida = detenidos(&prueba, 1, &cortadas).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    // Primero las que hacen fila detrás.
    for cortada in cortadas.iter().rev() {
        cortada.abort();
    }
    candado.rollback().await.unwrap();
    assert!(detenida, "las ventas no llegaron a cruzarse");
    for v in 100..103 {
        vender(&app, &token, v, co_01()).await.json(201);
    }
    assert_eq!(prueba.ventas().await.len(), 33);
}

/// Si falla cualquiera de sus partes no queda ninguna, y el identificador sigue libre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_entera_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let foto = prueba.foto(None).await;
    for tabla in ["ventas", "venta_lineas", "movimientos_stock"] {
        romper(&prueba, tabla).await;
        let respuesta = vender(&app, &token, 1, co_01()).await;
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{tabla}");
        assert_eq!(prueba.foto(None).await, foto, "{tabla}");
        prueba
            .sql(&format!("DROP TRIGGER rechazar ON {tabla}"))
            .await;
    }
    // Vender no escribe en la bitácora: que esté llena no la frena.
    romper(&prueba, "bitacora").await;
    vender(&app, &token, 1, co_01()).await.json(201);
}

// --- CA-31 ---

/// La tabla «Al recibir», por las dos rutas, y por kilo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_31_lo_que_llega_a_uno_sin_contar_parte_de_0(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let catorce = venta(&[linea(3, 14, 30)], yape(), 420);
    let guardada = vender(&app, &token, 1, catorce).await.json(201);
    assert_eq!(guardada["productos"], json!([sin_contar(3, -14, 6)]));

    let llegan = llegada(3, 50);
    let queda = recibir(&app, &token, 1, llegan.clone()).await.json(201);
    assert_eq!(queda, visto(3, 50, 7));
    let en_el_libro = async |vistas: usize| {
        let mut libro = prueba.libro().await.split_off(vistas);
        libro.sort();
        libro
    };
    assert_eq!(
        en_el_libro(3).await,
        [
            "correccion|al_recibir|03|unidad|14|7|900480317",
            "llegada|-|03|unidad|50|7|900480317",
        ]
    );
    assert_eq!(
        prueba.anotado(0).await,
        ["mercaderia_recibida|900480317|03|-|50"]
    );
    let foto = prueba.foto(None).await;
    for _ in 0..2 {
        assert_eq!(
            recibir(&app, &token, 1, llegan.clone()).await.json(200),
            queda
        );
        assert_eq!(prueba.foto(None).await, foto);
    }
    // Ya contado, bajo cero no se vuelve a partir de 0.
    let cincuenta_y_dos = venta(&[linea(3, 52, 30)], yape(), 1_560);
    vender(&app, &token, 2, cincuenta_y_dos).await.json(201);
    let queda = recibir(&app, &token, 2, llegada(3, 10)).await.json(201);
    assert_eq!(queda, visto(3, 8, 9));
    assert_eq!(en_el_libro(6).await, ["llegada|-|03|unidad|10|9|900480317"]);

    // Por la ruta del dueño, el costo sale de lo que llegó. En 0 sin contar no hay qué corregir.
    for (n, vendidas) in [(4, 14), (5, 0)] {
        otro(&prueba, n, "Vela inventada", 100, None).await;
        if vendidas > 0 {
            let cuerpo = venta(&[linea(n, vendidas, 100)], yape(), vendidas * 100);
            vender(&app, &token, n, cuerpo).await.json(201);
        }
        let vistas = prueba.libro().await.len();
        let cuerpo = compra(llegada(n, 50), Some(3_000), None);
        let respuesta = comprar(&app, &token, n, cuerpo.clone()).await;
        let queda = respuesta.json(201);
        assert_eq!(queda["producto"]["stock"], 50);
        assert_eq!(queda["costo"], json!({ "pagado": 3_000, "cantidad": 50 }));
        assert_eq!(comprar(&app, &token, n, cuerpo).await.json(200), queda);
        let filas = 1 + usize::from(vendidas > 0);
        assert_eq!(en_el_libro(vistas).await.len(), filas, "{n}");
    }
    // Por kilo, también: se vendió medio kilo sin haberlo contado.
    prueba
        .producto(
            BODEGA,
            &id(6),
            "2413860000017",
            "Papa inventada",
            "kilo",
            350,
        )
        .await;
    let medio_kilo = venta(&[por_peso(6, 500, 350)], yape(), 175);
    let guardada = vender(&app, &token, 6, medio_kilo).await.json(201);
    let papa = &guardada["productos"][0];
    assert_eq!(
        (&papa["stock"], &papa["contado"]),
        (&json!(-500), &json!(false))
    );
    let vistas = prueba.libro().await.len();
    let en_kilos = con(llegada(6, 2_000), "se_vende_por", "kilo");
    let queda = recibir(&app, &token, 6, en_kilos).await.json(201);
    assert_eq!(
        (&queda["stock"], &queda["contado"]),
        (&json!(2_000), &json!(true))
    );
    let libro = en_el_libro(vistas).await;
    assert_eq!(libro.len(), 2);
    assert!(
        libro[0].starts_with("correccion|al_recibir|06|kilo|500|"),
        "{libro:?}"
    );
}

/// Una llegada que no entra no deja la corrección suelta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_31_una_llegada_que_falla_no_deja_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let catorce = venta(&[linea(3, 14, 30)], yape(), 420);
    vender(&app, &token, 1, catorce).await.json(201);
    let foto = prueba.foto(None).await;
    romper(&prueba, "bitacora").await;
    let respuesta = recibir(&app, &token, 1, llegada(3, 50)).await;
    assert_eq!(respuesta.par(), NO_DISPONIBLE);
    assert_eq!(prueba.foto(None).await, foto);
    prueba.sql("DROP TRIGGER rechazar ON bitacora").await;
    let en_kilos = con(llegada(3, 50), "se_vende_por", "kilo");
    let respuesta = recibir(&app, &token, 1, en_kilos).await;
    choque(&respuesta, FORMA_CAMBIADA, &sin_contar(3, -14, 6));
    assert_eq!(prueba.foto(None).await, foto);
    let queda = recibir(&app, &token, 1, llegada(3, 50)).await.json(201);
    assert_eq!(queda, visto(3, 50, 7));
}

/// Una venta de 2 a la vez que la llegada, en los dos órdenes, y todo repetido tres veces: queda en
/// 48 o en 50, según cuál pase primero.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_31_recibir_vender_y_repetir_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // Cada pedido va por su servidor: en uno solo esperarían en la fila, antes de la base.
    let servidores: Vec<_> = (0..6).map(|_| prueba.servidor(CLAVE)).collect();
    for (n, vende_primero, queda, corrige) in [(10, true, 50, 16), (11, false, 48, 14)] {
        otro(&prueba, n, "Fósforo inventado", 40, None).await;
        let antes = venta(&[linea(n, 14, 40)], yape(), 560);
        vender(&app, &token, n, antes).await.json(201);
        let suya = venta(&[linea(n, 2, 40)], yape(), 80);
        let pedidos = [
            (ruta_venta(n + 10), suya),
            (ruta_llegada(n), llegada(n, 50)),
        ];
        let candado = con_candado(&prueba).await;
        let mut juntos = Vec::new();
        for (k, servidor) in servidores.iter().cloned().enumerate() {
            // Solo importa cuál va primero.
            let (ruta, cuerpo) = pedidos[(k + usize::from(!vende_primero)) % 2].clone();
            let token = token.clone();
            juntos.push(tokio::spawn(async move {
                poner(&servidor, &token, &ruta, cuerpo).await.estado
            }));
            assert!(detenidos(&prueba, k + 1, &juntos).await);
        }
        candado.rollback().await.unwrap();
        let mut estados = Vec::new();
        for pedido in juntos {
            estados.push(pedido.await.unwrap());
        }
        assert_eq!(estados[0], 201, "{estados:?}");
        // De tres iguales entra una, la que sea.
        for uno in [0, 1] {
            let mut iguales = [estados[uno], estados[uno + 2], estados[uno + 4]];
            iguales.sort_unstable();
            assert_eq!(iguales, [200, 200, 201]);
        }
        let producto = ahora(&app, &token, n).await;
        assert_eq!(
            (&producto["stock"], &producto["contado"]),
            (&json!(queda), &json!(true))
        );
        let libro = prueba.libro().await;
        let corregido: Vec<&String> = libro
            .iter()
            .filter(|fila| fila.contains(&format!("al_recibir|{n}|unidad|{corrige}|")))
            .collect();
        assert_eq!(corregido.len(), 1, "{corregido:?}");
    }
    // Dos llegadas distintas a la vez: solo la primera parte de 0.
    otro(&prueba, 12, "Vela inventada", 100, None).await;
    let antes = venta(&[linea(12, 14, 100)], yape(), 1_400);
    vender(&app, &token, 12, antes).await.json(201);
    let envios = [(12, 50), (13, 30)]
        .map(|(l, cuantas)| (token.as_str(), ruta_llegada(l), llegada(12, cuantas)));
    let respuestas = poner_en_orden(&prueba, &app, envios).await;
    assert_eq!(respuestas[0].json(201)["stock"], 50);
    assert_eq!(respuestas[1].json(201)["stock"], 80);
}
