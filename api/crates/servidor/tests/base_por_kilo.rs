//! Vender por kilo, por monto y «Otro monto» por la ruta, con la base en marcha (spec 008: CA-2 a
//! CA-9 y CA-11 a CA-13; `contrato/valores.md`). Lo que no llega a la base está en `ventas.rs`, y lo
//! que se vende por unidad, en `base_ventas.rs`. Los montos esperados están sacados a mano.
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

/// Los del mostrador, del 1 al 5: código, nombre, cómo se vende y precio.
const MOSTRADOR: [(&str, &str, &str, i64); 5] = [
    ("7751271021975", "Leche Gloria 400 g", "unidad", 450),
    ("96385074", "Gaseosa inventada", "unidad", 300),
    ("7750000000014", "Pan francés", "unidad", 30),
    ("2413860000017", "Papa amarilla", "kilo", 350),
    ("2413860000024", "Queso fresco", "kilo", 2_200),
];
const PAPA: u32 = 4;
const QUESO: u32 = 5;

fn tarjeta() -> Value {
    json!({ "medio": "tarjeta" })
}

/// Uno del mostrador, como sale en una respuesta, ya contado.
fn visto(n: u32, stock: i64, version: i64) -> Value {
    let (codigo, nombre, forma, precio) = MOSTRADOR[n as usize - 1];
    json!({
        "id": id(n), "codigo": codigo, "nombre": nombre, "se_vende_por": forma,
        "precio": precio, "stock": stock, "contado": true, "version": version, "edicion": 1,
    })
}

/// Pone los cinco en la base de esa bodega, que existe desde hace 30 días: 24 leches, 10 gaseosas,
/// 3 kilos de papa, 3 de queso y el pan sin contar. Queda en la versión 9.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for (n, (codigo, nombre, forma, precio)) in (1..).zip(MOSTRADOR) {
        prueba
            .producto(bodega, &id(n), codigo, nombre, forma, precio)
            .await;
    }
    for (n, hay) in [(1, 24), (2, 10), (PAPA, 3_000), (QUESO, 3_000)] {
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

/// CO-01 completo: 1 leche, 3 gaseosas, «2 soles de papa» y 5 panes, y paga con S/ 20.
fn co_01() -> Value {
    let lineas = [
        linea(1, 1, 450),
        linea(2, 3, 300),
        por_monto(PAPA, 200, 350),
        linea(3, 5, 30),
    ];
    venta(&lineas, efectivo(2_000), 1_700)
}

/// El producto `n`, como sale en la lista.
async fn ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(n)).unwrap().clone()
}

/// Lo que se escribe al editar uno que se ve como `hoy`. El código propio se conserva sin escribirlo.
fn edicion(hoy: &Value, precio: i64, forma: &str) -> Value {
    let codigo = hoy["codigo"]
        .as_str()
        .filter(|codigo| !codigo.starts_with('2'));
    json!({
        "codigo": codigo, "nombre": hoy["nombre"], "se_vende_por": forma,
        "precio": precio, "edicion": hoy["edicion"],
    })
}

/// Edita el producto por la ruta de todos: cambia su precio y cómo se vende.
async fn editar(app: &Router, token: &str, n: u32, precio: i64, forma: &str) -> Value {
    let hoy = ahora(app, token, n).await;
    guardar(app, token, &id(n), edicion(&hoy, precio, forma))
        .await
        .json(200)
}

/// Lo que llega de uno que va por kilo, en gramos.
fn llega_en_kilos(n: u32, gramos: i64) -> Value {
    con(llegada(n, gramos), "se_vende_por", "kilo")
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

/// Las líneas de la venta `v`, sin su número: ver [`Prueba::lineas_enteras`].
async fn lineas_de(prueba: &Prueba, v: u32) -> Vec<String> {
    let suyas = format!("{v:02}.");
    prueba
        .lineas_enteras()
        .await
        .iter()
        .filter(|fila| fila.starts_with(&suyas))
        .map(|fila| fila.split_once('|').unwrap().1.to_owned())
        .collect()
}

/// Las marcas de la última venta que llegó.
async fn marcas(prueba: &Prueba) -> String {
    let fila = prueba.ventas().await.pop().unwrap();
    fila.split('|').nth(7).unwrap().to_owned()
}

// --- CA-2 ---

/// CO-01, completo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_01_con_dos_soles_de_papa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let respuesta = vender(&app, &token, 1, co_01()).await.json(201);
    let pan = con(visto(3, -5, 10), "contado", false);
    let productos = [
        visto(1, 23, 10),
        visto(2, 7, 10),
        visto(PAPA, 2_429, 10),
        pan,
    ];
    assert_eq!(
        respuesta,
        json!({ "id": venta_id(1), "total": 1_700, "productos": productos })
    );
    // Los demás celulares ven lo mismo.
    assert_eq!(ahora(&app, &token, PAPA).await, visto(PAPA, 2_429, 10));
    assert_eq!(
        prueba.ventas().await,
        ["01|efectivo|1700|0|1700|1700|2000|{}|10|900480317"]
    );
    assert_eq!(
        prueba.lineas_enteras().await,
        [
            "01.1|unidad|01|1|450|450|450|-|-1@10|Leche Gloria 400 g",
            "01.2|unidad|02|3|300|300|900|-|-3@10|Gaseosa inventada",
            "01.3|monto|04|571|350|350|200|-|-571kg@10|Papa amarilla",
            "01.4|unidad|03|5|30|30|150|-|-5@10|Pan francés",
        ]
    );
    let mut libro = prueba.libro().await.split_off(4);
    libro.sort();
    assert_eq!(
        libro,
        [
            "venta|-|01|unidad|-1|10|900480317",
            "venta|-|02|unidad|-3|10|900480317",
            "venta|-|03|unidad|-5|10|900480317",
            "venta|-|04|kilo|-571|10|900480317",
        ]
    );
    assert_eq!(prueba.anotado(0).await, NADA, "vender no se anota");
}

// --- CA-3 ---

/// CO-02, CO-03 y CO-04, y las dos de 157 g de `ATAQUES.md`: cada pesada se redondea sola, y el
/// efectivo, una vez por venta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_co_02_co_03_co_04(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let pesada = |gramos: i64| por_peso(PAPA, gramos, 350);
    for (v, lineas, pago, total, producto, queda) in [
        (1, vec![pesada(677)], efectivo(500), 230, PAPA, 2_323),
        (2, vec![pesada(677)], yape(), 237, PAPA, 1_646),
        (3, vec![pesada(677)], tarjeta(), 237, PAPA, 969),
        (
            4,
            vec![pesada(150), pesada(150)],
            efectivo(100),
            100,
            PAPA,
            669,
        ),
        (5, vec![pesada(150), pesada(150)], yape(), 106, PAPA, 369),
        (
            6,
            vec![por_monto(QUESO, 500, 2_200)],
            efectivo(500),
            500,
            QUESO,
            2_773,
        ),
        (
            7,
            vec![pesada(157), pesada(157)],
            efectivo(200),
            110,
            PAPA,
            55,
        ),
    ] {
        let cuerpo = venta(&lineas, pago, total);
        let guardada = vender(&app, &token, v, cuerpo).await.json(201);
        let quedan = [visto(producto, queda, 9 + i64::from(v))];
        assert_eq!(
            guardada,
            json!({ "id": venta_id(v), "total": total, "productos": quedan })
        );
    }
    assert_eq!(
        prueba.ventas().await,
        [
            "01|efectivo|237|7|230|230|500|{}|10|900480317",
            "02|yape_plin|237|0|237|237|-|{}|11|900480317",
            "03|tarjeta|237|0|237|237|-|{}|12|900480317",
            "04|efectivo|106|6|100|100|100|{}|13|900480317",
            "05|yape_plin|106|0|106|106|-|{}|14|900480317",
            "06|efectivo|500|0|500|500|500|{}|15|900480317",
            "07|efectivo|110|0|110|110|200|{}|16|900480317",
        ]
    );
    // Dos pesadas son dos líneas, cada una con su movimiento.
    let pesadas = prueba.lineas_enteras().await;
    assert_eq!(
        pesadas[3..5],
        [
            "04.1|peso|04|150|350|350|53|-|-150kg@13|Papa amarilla",
            "04.2|peso|04|150|350|350|53|-|-150kg@13|Papa amarilla",
        ]
    );
    assert_eq!(
        pesadas[7..],
        [
            "06.1|monto|05|227|2200|2200|500|-|-227kg@15|Queso fresco",
            "07.1|peso|04|157|350|350|55|-|-157kg@16|Papa amarilla",
            "07.2|peso|04|157|350|350|55|-|-157kg@16|Papa amarilla",
        ]
    );
    assert_eq!(prueba.libro().await.len(), 4 + 10);
}

/// Las tablas de `valores.md`, «Tablas de cálculo», enteras: por peso y por monto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_las_tablas_de_calculo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // Gramos e importe, a S/ 3.50 el kilo.
    let pesos = [
        (100, 35),
        (250, 88),
        (500, 175),
        (750, 263),
        (1_000, 350),
        (1_250, 438),
        (2_500, 875),
        (677, 237),
        (2, 1),
    ];
    let lineas = pesos.map(|(gramos, _)| por_peso(PAPA, gramos, 350));
    let cuerpo = venta(&lineas, yape(), 2_462);
    let guardada = vender(&app, &token, 1, cuerpo).await.json(201);
    assert_eq!(guardada["total"], 2_462);
    assert_eq!(guardada["productos"], json!([visto(PAPA, -4_029, 10)]));
    assert_eq!(
        lineas_de(&prueba, 1).await,
        pesos.map(|(g, i)| format!("peso|04|{g}|350|350|{i}|-|-{g}kg@10|Papa amarilla"))
    );
    // Monto y gramos. El último es el azafrán: le toca 1 gramo, aunque sea menos.
    let montos = [
        (50, 143),
        (100, 286),
        (150, 429),
        (200, 571),
        (300, 857),
        (500, 1_429),
        (1_000, 2_857),
    ];
    let mut lineas = montos.map(|(m, _)| por_monto(PAPA, m, 350)).to_vec();
    lineas.push(por_monto(QUESO, 10, 900_000));
    let cuerpo = venta(&lineas, yape(), 2_310);
    let guardada = vender(&app, &token, 2, cuerpo).await.json(201);
    let quedan = [visto(PAPA, -10_601, 11), visto(QUESO, 2_999, 11)];
    assert_eq!(guardada["total"], 2_310);
    assert_eq!(guardada["productos"], json!(quedan));
    let mut esperadas = montos
        .map(|(m, g)| format!("monto|04|{g}|350|350|{m}|-|-{g}kg@11|Papa amarilla"))
        .to_vec();
    esperadas.push("monto|05|1|900000|2200|10|-|-1kg@11|Queso fresco".to_owned());
    assert_eq!(lineas_de(&prueba, 2).await, esperadas);
}

// --- CA-4 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_repetirla_no_mueve_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let pesadas = [por_peso(PAPA, 150, 350), por_peso(PAPA, 150, 350)];
    let ventas = [
        (1, co_01()),
        (2, venta(&pesadas, efectivo(100), 100)),
        (3, venta(&[por_monto(QUESO, 500, 2_200)], yape(), 500)),
        (4, venta(&[otro_monto(305)], efectivo(300), 300)),
    ];
    let mut contestadas = Vec::new();
    for (v, cuerpo) in &ventas {
        let nueva = vender(&app, &dueno, *v, cuerpo.clone()).await.json(201);
        // Enseguida, con otro reloj y desde otro celular: la misma respuesta.
        let foto = prueba.foto(None).await;
        for (token, reloj) in [(&dueno, 0), (&vendedor, reloj() + 60_000)] {
            let otra = con(cuerpo.clone(), "reloj", reloj);
            assert_eq!(vender(&app, token, *v, otra).await.json(200), nueva);
            assert_eq!(prueba.foto(None).await, foto, "{v}");
        }
        contestadas.push(nueva);
    }

    // Cuando ya cambió el precio, lo que cuesta y hasta cómo se vende, sigue siendo la misma: con el
    // total de entonces y los productos de ahora.
    let compra_cara = compra(llega_en_kilos(QUESO, 500), Some(9_000), None);
    comprar(&app, &dueno, 1, compra_cara).await.json(201);
    editar(&app, &dueno, QUESO, 2_600, "kilo").await;
    editar(&app, &dueno, PAPA, 500, "unidad").await;
    let foto = prueba.foto(None).await;
    for ((v, cuerpo), antes) in ventas.iter().zip(&contestadas) {
        let mut hoy = antes.clone();
        for producto in hoy["productos"].as_array_mut().unwrap() {
            let n = producto["id"].as_str().unwrap()[34..].parse().unwrap();
            *producto = ahora(&app, &dueno, n).await;
        }
        assert_eq!(
            vender(&app, &vendedor, *v, cuerpo.clone()).await.json(200),
            hoy
        );
        assert_eq!(prueba.foto(None).await, foto, "{v}");
    }
}

/// «2 soles», 571 g y «Otro monto» de S/ 2.00 cobran lo mismo, y no son la misma venta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_los_mismos_numeros_con_otro_modo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let [monto, peso, otro] = [
        por_monto(PAPA, 200, 350),
        por_peso(PAPA, 571, 350),
        otro_monto(200),
    ];
    let tres = venta(&[monto.clone(), peso.clone(), otro.clone()], yape(), 600);
    let azafran = venta(&[por_monto(QUESO, 10, 900_000)], yape(), 10);
    let completa = co_01();
    vender(&app, &token, 1, tres.clone()).await.json(201);
    vender(&app, &token, 2, completa.clone()).await.json(201);
    vender(&app, &token, 3, azafran.clone()).await.json(201);
    let foto = prueba.foto(None).await;

    let con_lineas = |lineas: &[&Value]| con(tres.clone(), "lineas", json!(lineas));
    let mut en_gramos = completa.clone();
    en_gramos["lineas"][2] = peso.clone();
    for (que, v, cuerpo) in [
        ("571 g por 2 soles", 1, con_lineas(&[&peso, &peso, &otro])),
        ("2 soles por 571 g", 1, con_lineas(&[&monto, &monto, &otro])),
        ("sin producto", 1, con_lineas(&[&otro, &peso, &otro])),
        ("con producto", 1, con_lineas(&[&monto, &peso, &monto])),
        ("cambiadas", 1, con_lineas(&[&peso, &monto, &otro])),
        (
            "«Otro monto» primero",
            1,
            con_lineas(&[&otro, &monto, &peso]),
        ),
        // También valen S/ 2.00.
        (
            "570 g",
            1,
            con_lineas(&[&monto, &por_peso(PAPA, 570, 350), &otro]),
        ),
        (
            "a 3.51 el kilo",
            1,
            con_lineas(&[&monto, &por_peso(PAPA, 571, 351), &otro]),
        ),
        (
            "de queso, por peso",
            1,
            con_lineas(&[&monto, &por_peso(QUESO, 571, 350), &otro]),
        ),
        (
            "de queso, por monto",
            1,
            con_lineas(&[&por_monto(QUESO, 200, 350), &peso, &otro]),
        ),
        (
            "una unidad a 2 soles",
            1,
            con_lineas(&[&linea(PAPA, 1, 200), &peso, &otro]),
        ),
        // El 409 va antes que el 404.
        (
            "de uno que no existe",
            1,
            con_lineas(&[&por_monto(8, 200, 350), &peso, &otro]),
        ),
        (
            "otro importe sin producto",
            1,
            con_lineas(&[&monto, &peso, &otro_monto(201)]),
        ),
        ("sin «Otro monto»", 1, con_lineas(&[&monto, &peso])),
        (
            "dos «Otro monto»",
            1,
            con_lineas(&[&monto, &peso, &otro, &otro]),
        ),
        ("CO-01 en gramos", 2, en_gramos),
        // Con otro precio también le toca 1 gramo.
        (
            "azafrán a otro precio",
            3,
            con(
                azafran.clone(),
                "lineas",
                json!([por_monto(QUESO, 10, 900_001)]),
            ),
        ),
    ] {
        let respuesta = vender(&app, &token, v, cuerpo).await;
        assert_eq!(respuesta.par(), VENTA_YA_GUARDADA, "{que}");
        assert_eq!(prueba.foto(None).await, foto, "{que}");
    }
    // Vale la primera.
    vender(&app, &token, 1, tres).await.json(200);
    vender(&app, &token, 2, completa).await.json(200);
    vender(&app, &token, 3, azafran).await.json(200);
    assert_eq!(prueba.foto(None).await, foto);
}

/// CO-09 completo, veinte veces a la vez entre dos servidores; después, dos ventas distintas con las
/// mismas dos pesadas; y al final «2 soles» y 571 g con el mismo identificador.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_co_09_muchas_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let iguales = vec![(token.as_str(), 1, co_01()); 20];
    let respuestas = vender_a_la_vez(&prueba, &servidores, iguales).await;
    let mut esperados = vec![200; 19];
    esperados.push(201);
    assert_eq!(estados(&respuestas), esperados);
    for respuesta in &respuestas {
        assert_eq!(respuesta.texto, respuestas[0].texto);
    }
    let papa = visto(PAPA, 2_429, 10);
    assert_eq!(ahora(&servidores[0], &token, PAPA).await, papa);
    assert_eq!(prueba.ventas().await.len(), 1);
    assert_eq!(prueba.lineas_enteras().await.len(), 4);
    assert_eq!(prueba.libro().await.len(), 8);

    let pesadas = [por_peso(PAPA, 150, 350), por_peso(PAPA, 150, 350)];
    let cuerpo = venta(&pesadas, efectivo(100), 100);
    let dos = [2, 3].map(|v| (token.as_str(), v, cuerpo.clone())).to_vec();
    let respuestas = vender_a_la_vez(&prueba, &servidores, dos).await;
    let mut quedan: Vec<_> = respuestas
        .iter()
        .map(|r| r.json(201)["productos"].clone())
        .collect();
    quedan.sort_by_key(|p| p[0]["stock"].as_i64());
    assert_eq!(
        quedan,
        [
            json!([visto(PAPA, 1_829, 12)]),
            json!([visto(PAPA, 2_129, 11)])
        ]
    );
    assert_eq!(prueba.lineas_enteras().await.len(), 8);

    let en_soles = venta(&[por_monto(PAPA, 200, 350)], yape(), 200);
    let en_gramos = con(
        en_soles.clone(),
        "lineas",
        json!([por_peso(PAPA, 571, 350)]),
    );
    let mismas = vec![
        (token.as_str(), 4, en_soles),
        (token.as_str(), 4, en_gramos),
    ];
    let respuestas = vender_a_la_vez(&prueba, &servidores, mismas).await;
    assert_eq!(estados(&respuestas), [201, 409]);
    let gano = usize::from(respuestas[0].estado == 409);
    assert_eq!(respuestas[1 - gano].par(), VENTA_YA_GUARDADA);
    assert_eq!(
        respuestas[gano].json(201)["productos"],
        json!([visto(PAPA, 1_258, 13)])
    );
    let modo = ["monto", "peso"][gano];
    assert_eq!(
        lineas_de(&prueba, 4).await,
        [format!(
            "{modo}|04|571|350|350|200|-|-571kg@13|Papa amarilla"
        )]
    );
}

// --- CA-5 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_otro_monto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    for (n, pagado, cantidad) in [(1, 380, 1), (PAPA, 250, 1_000), (QUESO, 4_500, 3_000)] {
        prueba.costo(BODEGA, &id(n), pagado, cantidad).await;
    }
    let libro = prueba.libro().await;
    for (v, pago, declara, total, guardada) in [
        (
            1,
            efectivo(500),
            300,
            300,
            "01|efectivo|305|5|300|300|500|{}|10|900480317",
        ),
        (
            2,
            yape(),
            305,
            305,
            "02|yape_plin|305|0|305|305|-|{}|11|900480317",
        ),
        // Con otro total lleva esa marca, y ninguna más.
        (
            3,
            tarjeta(),
            1,
            305,
            "03|tarjeta|305|0|305|1|-|{total_distinto}|12|900480317",
        ),
    ] {
        let respuesta = vender(&app, &token, v, venta(&[otro_monto(305)], pago, declara)).await;
        assert_eq!(
            respuesta.json(201),
            json!({ "id": venta_id(v), "total": total, "productos": [] })
        );
        assert_eq!(prueba.ventas().await.pop().unwrap(), guardada);
        assert_eq!(
            lineas_de(&prueba, v).await,
            ["otro|-|-|-|-|305|-|-|Otro monto"]
        );
    }
    assert_eq!(prueba.libro().await, libro);
    let ruta = "/v1/productos?desde=9";
    let baja = pedir(&app, "GET", ruta, Some(&token), None).await;
    assert_eq!(baja.par(), SIN_PRODUCTOS, "ningún producto cambió");

    // Entre otras líneas no les cambia nada: ni el producto, ni el costo, ni lo que mueven.
    let suyas = [
        linea(1, 1, 450),
        por_peso(PAPA, 677, 350),
        por_monto(QUESO, 500, 2_200),
    ];
    let [leche, papa, queso] = suyas.clone();
    let mezcla = [
        otro_monto(150),
        leche,
        otro_monto(5),
        otro_monto(10),
        papa,
        queso,
        otro_monto(150),
    ];
    let mezclada = venta(&mezcla, efectivo(2_000), 1_500);
    let guardada = vender(&app, &token, 4, mezclada).await.json(201);
    let quedan = [
        visto(1, 23, 13),
        visto(PAPA, 2_323, 13),
        visto(5, 2_773, 13),
    ];
    assert_eq!(guardada["total"], 1_500);
    assert_eq!(guardada["productos"], json!(quedan));
    let de_productos = |version: i64| {
        [
            format!("unidad|01|1|450|450|450|380|-1@{version}|Leche Gloria 400 g"),
            format!("peso|04|677|350|350|237|169|-677kg@{version}|Papa amarilla"),
            format!("monto|05|227|2200|2200|500|341|-227kg@{version}|Queso fresco"),
        ]
    };
    let sin_producto = |monto: i64| format!("otro|-|-|-|-|{monto}|-|-|Otro monto");
    let [leche, papa, queso] = de_productos(13);
    assert_eq!(
        lineas_de(&prueba, 4).await,
        [
            sin_producto(150),
            leche,
            sin_producto(5),
            sin_producto(10),
            papa,
            queso,
            sin_producto(150),
        ]
    );
    assert_eq!(
        prueba.ventas().await[3],
        "04|efectivo|1502|2|1500|1500|2000|{}|13|900480317"
    );
    // Las mismas sin «Otro monto» quedan igual.
    let solas = venta(&suyas, yape(), 1_187);
    vender(&app, &token, 5, solas).await.json(201);
    assert_eq!(lineas_de(&prueba, 5).await, de_productos(14));
}

// --- CA-6 ---

/// La tabla «Costo y ganancia», entera. Lo que se compra después no la cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_la_tabla_de_costo_y_ganancia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // Primero otro costo, para que valga el último.
    for (l, n, gramos, pagado) in [
        (1, PAPA, 1_000, 777),
        (2, PAPA, 2_000, 500),
        (3, QUESO, 1_000, 60),
        (4, QUESO, 3_000, 4_500),
    ] {
        let cuerpo = compra(llega_en_kilos(n, gramos), Some(pagado), None);
        comprar(&app, &token, l, cuerpo).await.json(201);
    }
    let papa = || por_peso(PAPA, 677, 350);
    let queso = || por_monto(QUESO, 500, 2_200);
    let mut vendidas = Vec::new();
    for (v, lineas, pago, total) in [
        (1, vec![papa()], efectivo(500), 230),
        (2, vec![papa()], yape(), 237),
        (3, vec![queso()], efectivo(500), 500),
        (4, vec![papa(), otro_monto(150)], efectivo(380), 380),
        (5, vec![otro_monto(305)], efectivo(300), 300),
    ] {
        let cuerpo = venta(&lineas, pago, total);
        let guardada = vender(&app, &token, v, cuerpo.clone()).await.json(201);
        assert_eq!(guardada["total"], total, "{v}");
        vendidas.push((v, cuerpo));
    }
    let ganadas = ["01|61", "02|68", "03|159", "04|61", "05|-"];
    assert_eq!(ganancias(&prueba).await, ganadas);
    let costos = "SELECT coalesce(l.costo::text, '-') FROM venta_lineas l
                    JOIN ventas v ON v.id = l.venta_id ORDER BY v.version, l.numero";
    let guardados = ["169", "169", "341", "169", "-", "-"];
    assert_eq!(prueba.filas(costos).await, guardados);

    // Otra compra, otro costo escrito a mano y repetirlas: nada de eso las cambia.
    let lineas = prueba.lineas_enteras().await;
    let cara = compra(llega_en_kilos(PAPA, 1_000), Some(9_000), None);
    comprar(&app, &token, 5, cara).await.json(201);
    let hoy = ahora(&app, &token, QUESO).await;
    let datos = edicion(&hoy, 2_200, "kilo");
    cambiar_costo(&app, &token, QUESO, datos, 10, Some((4_500, 3_000)))
        .await
        .json(200);
    for (v, cuerpo) in vendidas {
        vender(&app, &token, v, cuerpo).await.json(200);
    }
    assert_eq!(prueba.lineas_enteras().await, lineas);
    assert_eq!(ganancias(&prueba).await, ganadas);
    // La siguiente sí usa lo nuevo: 677 × 90.00 ÷ 1000 y 227 × 0.10 ÷ 1000.
    let siguiente = venta(&[papa(), queso()], yape(), 737);
    vender(&app, &token, 6, siguiente).await.json(201);
    assert_eq!(prueba.filas(costos).await[6..], ["6093", "2"]);
}

/// Una compra por unidad nunca da costo a una pesada, ni al revés, tampoco en una misma venta ni
/// cuando el producto ya se vende de la otra forma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_cada_forma_con_su_costo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.costo(BODEGA, &id(1), 700, 1).await;
    // La otra bodega tiene los mismos identificadores y sus propios costos.
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    prueba.costo(OTRA_BODEGA, &id(PAPA), 7_777, 1_000).await;
    let mut v = 0;
    let mut vende = async |lineas: &[Value], total: i64| {
        v += 1;
        let cuerpo = venta(lineas, yape(), total);
        let guardada = vender(&app, &token, v, cuerpo).await.json(201);
        assert_eq!(guardada["total"], total, "{v}");
        let costos = format!(
            "SELECT coalesce(costo::text, '-') FROM venta_lineas WHERE venta_id = '{}'
              ORDER BY numero",
            venta_id(v)
        );
        prueba.filas(&costos).await.join(" ")
    };
    let medio_kilo = por_peso(1, 500, 900);
    let nueve_soles = por_monto(1, 900, 900);
    let dos = linea(1, 2, 450);
    assert_eq!(vende(&[por_peso(PAPA, 1_000, 350)], 350).await, "-");

    // Por unidad, con el costo de una; lo pesado no tiene ninguno todavía.
    let las_tres = [dos.clone(), medio_kilo.clone(), nueve_soles.clone()];
    assert_eq!(vende(&las_tres, 2_250).await, "1400 - -");
    // Pasa a kilo sin comprar: tampoco.
    editar(&app, &token, 1, 900, "kilo").await;
    assert_eq!(vende(&las_tres, 2_250).await, "1400 - -");
    // 2 kilos por S/ 5.00.
    let cuerpo = compra(llega_en_kilos(1, 2_000), Some(500), None);
    comprar(&app, &token, 1, cuerpo).await.json(201);
    assert_eq!(vende(&las_tres, 2_250).await, "1400 125 250");
    // 3, 2 y 1 gramos: 0.75, 0.5 y 0.25. Costar 0 no es lo mismo que no saberlo.
    let gramos = [3, 2, 1].map(|gramos| por_peso(1, gramos, 900));
    assert_eq!(vende(&gramos, 6).await, "1 1 0");
    // De vuelta por unidad, con una compra más: cada una sigue con lo suyo.
    editar(&app, &token, 1, 450, "unidad").await;
    assert_eq!(vende(&las_tres, 2_250).await, "1400 125 250");
    let cuerpo = compra(llegada(1, 10), Some(8_005), None);
    comprar(&app, &token, 2, cuerpo).await.json(201);
    assert_eq!(vende(&las_tres, 2_250).await, "1601 125 250");
}

// --- CA-7 ---

/// Cada fila de la lista, y los topes de `valores.md`: el primero que ya no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_que_no_entra_no_guarda_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let foto = prueba.foto(None).await;
    let papa = |gramos: i64| vec![por_peso(PAPA, gramos, 350)];
    let en_soles = |monto: i64| vec![por_monto(PAPA, monto, 350)];
    let otro = |monto: i64| vec![otro_monto(monto)];
    let mut casos = vec![
        ("0 g", papa(0), yape()),
        ("-5 g", papa(-5), yape()),
        ("1 000 000 g", papa(1_000_000), yape()),
        ("1 g de papa", papa(1), yape()),
        ("monto 0", en_soles(0), yape()),
        ("monto -5", en_soles(-5), yape()),
        ("un millón de gramos", en_soles(350_000), yape()),
        ("S/ 100 000 sin producto", otro(10_000_000), yape()),
        ("«Otro monto» de 0", otro(0), yape()),
        ("«Otro monto» de -5", otro(-5), yape()),
        // 1000 g justos, pero S/ 100 000.00.
        (
            "S/ 100 000 de algo",
            vec![por_monto(PAPA, 10_000_000, 9_999_999)],
            yape(),
        ),
        // 999 999.5 g, que redondean a un millón.
        (
            "medio gramo de más",
            vec![por_monto(PAPA, 1_999_999, 2_000)],
            yape(),
        ),
        // 0.499 céntimos.
        ("casi un céntimo", vec![por_peso(PAPA, 1, 499)], yape()),
        // En efectivo quedaría en S/ 0.00.
        ("2 g en efectivo", papa(2), efectivo(10)),
        ("S/ 0.09 sin producto", otro(9), efectivo(10)),
        ("S/ 0.05 de papa", en_soles(5), efectivo(5)),
        // Una mala entre buenas.
        (
            "un peso malo entre buenos",
            vec![
                por_peso(PAPA, 677, 350),
                por_peso(PAPA, 0, 350),
                otro_monto(10),
            ],
            yape(),
        ),
        // La venta suma, pero una de sus líneas saldría gratis.
        (
            "1 g de papa entre buenos",
            vec![por_peso(PAPA, 677, 350), por_peso(PAPA, 1, 350)],
            yape(),
        ),
        (
            "un «Otro monto» negativo no rebaja",
            vec![linea(1, 1, 450), otro_monto(-100)],
            yape(),
        ),
        // Un céntimo sobre el tope de la venta.
        (
            "venta muy grande",
            [vec![otro_monto(9_999_999); 10], otro(10)].concat(),
            yape(),
        ),
        (
            "una pesada muy cara",
            vec![por_peso(PAPA, 999_999, 9_999_999)],
            yape(),
        ),
        ("201 pesadas", vec![por_peso(PAPA, 100, 350); 201], yape()),
        ("201 sin producto", vec![otro_monto(1); 201], yape()),
        // Lo más largo que se puede escribir cabe en el pedido.
        (
            "200 de las más largas",
            vec![por_monto(PAPA, 9_999_999, 9_999_999); 200],
            yape(),
        ),
    ];
    for precio in [0, -350, 10_000_000, i64::MIN, i64::MAX] {
        casos.push(("precio por peso", vec![por_peso(PAPA, 677, precio)], yape()));
        casos.push((
            "precio por monto",
            vec![por_monto(PAPA, 200, precio)],
            yape(),
        ));
    }
    for raro in [i64::MIN, i64::MAX] {
        for lineas in [papa(raro), en_soles(raro), otro(raro)] {
            casos.push(("sin fondo", lineas, yape()));
        }
    }
    for (que, lineas, pago) in casos {
        let cuerpo = venta(&lineas, pago, 230);
        assert!(cuerpo.to_string().len() < 32_768, "{que}");
        let respuesta = vender(&app, &token, 1, cuerpo).await;
        assert_eq!(respuesta.par(), VENTA_INVALIDA, "{que}: {:?}", lineas[0]);
        assert_eq!(prueba.foto(None).await, foto, "{que}");
    }
    // Lo que no se entiende. La lista larga está en `ventas.rs`.
    for linea in [
        con(otro_monto(150), "producto_id", id(PAPA)),
        con(por_monto(PAPA, 200, 350), "gramos", 571),
        con(por_peso(PAPA, 677, 350), "gramos", 0.677),
        con(por_peso(PAPA, 677, 350), "gramos", 677.0),
    ] {
        let cuerpo = con(venta(&[], yape(), 200), "lineas", json!([linea]));
        let respuesta = vender(&app, &token, 1, cuerpo).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{linea}");
        assert_eq!(prueba.foto(None).await, foto, "{linea}");
    }
}

/// Uno de otra bodega y uno que no existe dan lo mismo, por peso o por monto y entre otras líneas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_producto_ajeno_da_404(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let codigo = "2413860000031";
    prueba
        .producto(OTRA_BODEGA, &id(9), codigo, "Yuca ajena", "kilo", 380)
        .await;
    prueba.costo(OTRA_BODEGA, &id(9), 260, 1_000).await;
    let foto = prueba.foto(None).await;
    for n in [8, 9] {
        for ajena in [por_peso(n, 500, 380), por_monto(n, 190, 380)] {
            for lineas in [
                vec![ajena.clone()],
                vec![ajena.clone(), por_peso(PAPA, 677, 350)],
                vec![otro_monto(150), por_monto(PAPA, 200, 350), ajena.clone()],
            ] {
                let respuesta = vender(&app, &token, 1, venta(&lineas, yape(), 190)).await;
                assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{lineas:?}");
                assert_eq!(prueba.foto(None).await, foto, "{lineas:?}");
            }
        }
    }
    // El identificador no quedó gastado, y los topes van antes que buscar el producto.
    let en_cero = venta(&[por_peso(9, 0, 380)], yape(), 0);
    assert_eq!(vender(&app, &token, 1, en_cero).await.par(), VENTA_INVALIDA);
    vender(&app, &token, 1, co_01()).await.json(201);
}

/// Los topes de `valores.md`: lo último que sí entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_que_justo_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    for (v, lineas, pago, total, guardada) in [
        // El azafrán, a S/ 9 000 el kilo.
        (
            1,
            vec![por_monto(PAPA, 10, 900_000)],
            efectivo(10),
            10,
            "monto|04|1|900000|350|10",
        ),
        (
            2,
            vec![por_peso(PAPA, 2, 350)],
            yape(),
            1,
            "peso|04|2|350|350|1",
        ),
        (
            3,
            vec![por_peso(PAPA, 1, 500)],
            yape(),
            1,
            "peso|04|1|500|350|1",
        ),
        (
            4,
            vec![por_peso(PAPA, 999_999, 350)],
            efectivo(350_000),
            350_000,
            "peso|04|999999|350|350|350000",
        ),
        (
            5,
            vec![por_peso(PAPA, 1, 9_999_999)],
            yape(),
            10_000,
            "peso|04|1|9999999|350|10000",
        ),
        (
            6,
            vec![por_monto(PAPA, 349_999, 350)],
            yape(),
            349_999,
            "monto|04|999997|350|350|349999",
        ),
        (
            7,
            vec![por_monto(PAPA, 1_999_998, 2_000)],
            yape(),
            1_999_998,
            "monto|04|999999|2000|350|1999998",
        ),
        (
            8,
            vec![por_monto(PAPA, 9_999_999, 9_999_999)],
            tarjeta(),
            9_999_999,
            "monto|04|1000|9999999|350|9999999",
        ),
        (
            9,
            vec![por_monto(PAPA, 1, 1)],
            yape(),
            1,
            "monto|04|1000|1|350|1",
        ),
        (
            10,
            vec![otro_monto(1)],
            yape(),
            1,
            "otro|-|-|-|-|1|-|-|Otro monto",
        ),
        (
            11,
            vec![otro_monto(9_999_999)],
            efectivo(99_999_999),
            9_999_990,
            "otro|-|-|-|-|9999999|-|-|Otro monto",
        ),
        // Justo el tope de la venta.
        (
            12,
            [vec![otro_monto(9_999_999); 10], vec![otro_monto(9)]].concat(),
            yape(),
            99_999_999,
            "otro|-|-|-|-|9999999|-|-|Otro monto",
        ),
        // Lo que no se cobra por separado se junta: 10 de un céntimo son S/ 0.10.
        (
            13,
            vec![por_peso(PAPA, 2, 350); 10],
            efectivo(10),
            10,
            "peso|04|2|350|350|1",
        ),
    ] {
        let respuesta = vender(&app, &token, v, venta(&lineas, pago, total)).await;
        assert_eq!(respuesta.json(201)["total"], total, "{v}");
        let filas = lineas_de(&prueba, v).await;
        assert_eq!(filas.len(), lineas.len(), "{v}");
        assert!(filas[0].starts_with(guardada), "{v}: {}", filas[0]);
    }
}

// --- CA-8 ---

/// Lo que se vendió de una forma y llega cuando el producto ya va de la otra, en los dos sentidos:
/// se cobra, no mueve ese stock y queda marcado. Las demás líneas mueven lo suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_lo_que_llega_de_la_otra_forma(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.costo(BODEGA, &id(PAPA), 250, 1_000).await;
    // La papa pasa a venderse por bolsa. Su stock se cuenta de nuevo.
    editar(&app, &token, PAPA, 500, "unidad").await;
    let bolsas = recibir(&app, &token, 1, llegada(PAPA, 8)).await.json(201);
    let libro = prueba.libro().await;

    let pesada = |gramos: i64| por_peso(PAPA, gramos, 350);
    let dos_soles = || por_monto(PAPA, 200, 350);
    let solas = venta(&[pesada(677), dos_soles()], efectivo(500), 430);
    let respuesta = vender(&app, &token, 1, solas.clone()).await.json(201);
    // El producto no cambia en nada, ni siquiera su versión.
    let esperada = json!({ "id": venta_id(1), "total": 430, "productos": [bolsas] });
    assert_eq!(respuesta, esperada);
    assert_eq!(prueba.libro().await, libro);
    assert_eq!(vender(&app, &token, 1, solas).await.json(200), esperada);
    // El precio del kilo no se compara con el de la bolsa. El costo sí es el del kilo.
    assert_eq!(marcas(&prueba).await, "{forma_cambiada}");
    assert_eq!(
        lineas_de(&prueba, 1).await,
        [
            "peso|04|677|350|-|237|169|-|Papa amarilla",
            "monto|04|571|350|-|200|143|-|Papa amarilla",
        ]
    );

    // En una misma venta con las dos, la que coincide sí mueve, y también las de otros productos.
    let version = respuesta["productos"][0]["version"].as_i64().unwrap() + 2;
    let mezcla = [
        pesada(677),
        linea(PAPA, 2, 500),
        otro_monto(150),
        por_peso(QUESO, 100, 2_200),
        dos_soles(),
    ];
    let guardada = vender(&app, &token, 2, venta(&mezcla, yape(), 1_807)).await;
    let guardada = guardada.json(201);
    let quedan_seis = con(con(bolsas, "stock", 6), "version", version);
    assert_eq!(guardada["total"], 1_807);
    assert_eq!(
        guardada["productos"],
        json!([quedan_seis, visto(QUESO, 2_900, version)])
    );
    assert_eq!(marcas(&prueba).await, "{forma_cambiada}");
    assert_eq!(
        lineas_de(&prueba, 2).await,
        [
            "peso|04|677|350|-|237|169|-|Papa amarilla".to_owned(),
            format!("unidad|04|2|500|500|1000|-|-2@{version}|Papa amarilla"),
            "otro|-|-|-|-|150|-|-|Otro monto".to_owned(),
            format!("peso|05|100|2200|2200|220|-|-100kg@{version}|Queso fresco"),
            "monto|04|571|350|-|200|143|-|Papa amarilla".to_owned(),
        ]
    );
    // Si además la que coincide se cobró a otro precio, lleva las dos.
    let dos_marcas = venta(&[pesada(677), linea(PAPA, 1, 450)], yape(), 687);
    vender(&app, &token, 3, dos_marcas).await.json(201);
    assert_eq!(marcas(&prueba).await, "{forma_cambiada,precio_distinto}");

    // Vuelve a kilo, a otro precio. Ahora mueve la pesada, y no la bolsa que venía en camino.
    editar(&app, &token, PAPA, 400, "kilo").await;
    let version = ahora(&app, &token, PAPA).await["version"].as_i64().unwrap() + 1;
    let al_reves = venta(
        &[linea(PAPA, 2, 500), por_peso(PAPA, 677, 400)],
        yape(),
        1_271,
    );
    let guardada = vender(&app, &token, 4, al_reves).await.json(201);
    let productos = guardada["productos"].as_array().unwrap();
    assert_eq!(productos.len(), 1);
    assert_eq!(
        (&productos[0]["stock"], &productos[0]["contado"]),
        (&json!(-677), &json!(false))
    );
    assert_eq!(marcas(&prueba).await, "{forma_cambiada}");
    assert_eq!(
        lineas_de(&prueba, 4).await,
        [
            "unidad|04|2|500|-|1000|-|-|Papa amarilla".to_owned(),
            format!("peso|04|677|400|400|271|169|-677kg@{version}|Papa amarilla"),
        ]
    );
}

/// Si volvió a su forma antes de llegar, mueve y no se marca por eso. `precio_distinto` compara el
/// kilo con el kilo, y «Otro monto» no marca nunca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_volvio_a_su_forma_no_se_marca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    editar(&app, &token, PAPA, 500, "unidad").await;
    editar(&app, &token, PAPA, 350, "kilo").await;
    let papa = |precio: i64| por_peso(PAPA, 100, precio);
    let en_soles = |precio: i64| por_monto(PAPA, 200, precio);
    let mut queda = 0;
    for (v, lineas, total, gramos, lleva) in [
        (1, vec![papa(350)], 35, 100, "{}"),
        (2, vec![en_soles(350)], 200, 571, "{}"),
        // A S/ 4.00: 40 céntimos, y 500 g por S/ 2.00.
        (3, vec![papa(400)], 40, 100, "{precio_distinto}"),
        (4, vec![en_soles(400)], 200, 500, "{precio_distinto}"),
        (
            5,
            vec![papa(350), otro_monto(400), en_soles(350)],
            635,
            671,
            "{}",
        ),
        // Basta una.
        (
            6,
            vec![papa(350), otro_monto(400), en_soles(400)],
            635,
            600,
            "{precio_distinto}",
        ),
    ] {
        let respuesta = vender(&app, &token, v, venta(&lineas, yape(), total)).await;
        let respuesta = respuesta.json(201);
        queda -= gramos;
        assert_eq!(respuesta["total"], total, "{v}");
        let papa = &respuesta["productos"][0];
        assert_eq!(
            (&papa["stock"], &papa["contado"], &papa["precio"]),
            (&json!(queda), &json!(false), &json!(350)),
            "{v}"
        );
        assert_eq!(marcas(&prueba).await, lleva, "{v}");
    }
}

/// Contar, recibir, cambiar el precio o la forma mientras entra una venta por kilo de 677 g y «2
/// soles», que son 1 248 g: en los dos órdenes la venta entra entera y el libro cuadra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_una_venta_por_kilo_cruzada_nunca_se_pierde(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let hoy = json!({ "codigo": null, "nombre": "Yuca inventada", "edicion": 1 });
    let ruta = |n: u32| format!("/v1/productos/{}", id(n));
    let a_unidad = |n: u32| (ruta(n), edicion(&hoy, 350, "unidad"));
    let a_kilo = |n: u32| (ruta(n), edicion(&hoy, 350, "kilo"));
    let mas_caro = |n: u32| (ruta(n), edicion(&hoy, 400, "kilo"));
    let cuenta = |n: u32| {
        let cuenta = correccion(n, 3_000, 2_000, Some("conteo"));
        (ruta_correccion(n), con(cuenta, "se_vende_por", "kilo"))
    };
    let llega = |n: u32| (ruta_llegada(n), llega_en_kilos(n, 500));
    // Cada caso con su producto, del que hay 3 000: cómo se vendía, qué se cruza, si va antes que la
    // venta, su estado, el stock que queda y las marcas.
    for (n, (forma, otra, antes, estado, queda, lleva)) in (40..).zip([
        (
            "kilo",
            &cuenta as &dyn Fn(u32) -> (String, Value),
            true,
            201,
            752,
            "{}",
        ),
        ("kilo", &cuenta, false, 409, 1_752, "{}"),
        ("kilo", &llega, true, 201, 2_252, "{}"),
        ("kilo", &llega, false, 201, 2_252, "{}"),
        ("kilo", &mas_caro, true, 200, 1_752, "{precio_distinto}"),
        ("kilo", &mas_caro, false, 200, 1_752, "{}"),
        ("kilo", &a_unidad, true, 200, 0, "{forma_cambiada}"),
        ("kilo", &a_unidad, false, 200, 0, "{}"),
        // La papa pesada antes de pasar a unidad, y que vuelve a kilo justo ahora.
        ("unidad", &a_kilo, true, 200, -1_248, "{}"),
        ("unidad", &a_kilo, false, 200, 0, "{forma_cambiada}"),
    ]) {
        let codigo = format!("24138600{n:05}");
        prueba
            .producto(BODEGA, &id(n), &codigo, "Yuca inventada", forma, 350)
            .await;
        prueba
            .mover(BODEGA, &id(n), "correccion", "conteo", 3_000)
            .await;
        let lineas = [por_peso(n, 677, 350), por_monto(n, 200, 350)];
        let mut pedidos = [otra(n), (ruta_venta(n), venta(&lineas, yape(), 437))];
        let mut esperados = [estado, 201];
        if !antes {
            pedidos.reverse();
            esperados.reverse();
        }
        let envios = pedidos.map(|(ruta, cuerpo)| (token.as_str(), ruta, cuerpo));
        let respuestas = poner_en_orden(&prueba, &app, envios).await;
        assert_eq!(
            [0, 1].map(|k: usize| respuestas[k].estado),
            esperados,
            "{n}"
        );
        assert_eq!(ahora(&app, &token, n).await["stock"], queda, "{n}");
        let fila = prueba.ventas().await.pop().unwrap();
        let empieza = format!("{n}|yape_plin|437|0|437|437|-|{lleva}|");
        assert!(fila.starts_with(&empieza), "{fila}");
    }
}

// --- CA-9 ---

/// Los descuadres que trae la venta por kilo, sembrados uno por uno: cada uno hace fallar la
/// comprobación que corre al terminar cada prueba. Los de la 006 están en `base_ventas.rs`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cada_descuadre_nuevo_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion.clone());
    let (app, token) = con_mostrador(&prueba).await;
    // Tres bien hechas: una con los cuatro modos; una pesada de algo que pasó a unidad, con «Otro
    // monto»; y una de solo «Otro monto».
    let cuatro = [
        por_peso(PAPA, 677, 350),
        por_monto(QUESO, 500, 2_200),
        otro_monto(150),
        linea(1, 1, 450),
    ];
    let cuatro = venta(&cuatro, yape(), 1_337);
    vender(&app, &token, 1, cuatro).await.json(201);
    prueba
        .producto(BODEGA, &id(6), "2413860000031", "Yuca", "unidad", 500)
        .await;
    let de_antes = venta(&[por_peso(6, 500, 380), otro_monto(100)], yape(), 290);
    vender(&app, &token, 2, de_antes).await.json(201);
    let suelta = venta(&[otro_monto(305)], yape(), 305);
    vender(&app, &token, 3, suelta).await.json(201);

    let (papa, queso) = (id(PAPA), id(QUESO));
    let [primera, segunda, tercera] = [1, 2, 3].map(venta_id);
    // Donde cambia el libro también cambia el stock: así solo se nota lo de las ventas.
    let mueve = |que: &str, producto: &str, gramos: i64| {
        format!(
            "UPDATE movimientos_stock SET {que} WHERE tipo = 'venta' AND producto_id = '{producto}';
             UPDATE productos SET stock = stock + {gramos} WHERE id = '{producto}'"
        )
    };
    let marca = |venta: &str, marcas: &str| {
        format!("UPDATE ventas SET marcas = '{{{marcas}}}' WHERE id = '{venta}'")
    };
    let de_la_primera = |que: &str, numero: u32| {
        format!("UPDATE venta_lineas SET {que} WHERE venta_id = '{primera}' AND numero = {numero}")
    };
    let casos = [
        (
            mueve("por_kilo = false", &papa, 677),
            "venta 01, línea 1: 677 de 04 y en el libro venta -677 de 04 por unidad",
        ),
        (
            mueve("por_kilo = false", &queso, 227),
            "venta 01, línea 2: 227 de 05 y en el libro venta -227 de 05 por unidad",
        ),
        (
            mueve("cambio = -676", &papa, 1),
            "venta 01, línea 1: 677 de 04 y en el libro venta -676 de 04 por kilo",
        ),
        (
            mueve("cambio = -228", &queso, -1),
            "venta 01, línea 2: 227 de 05 y en el libro venta -228 de 05 por kilo",
        ),
        // Una línea con producto y sin movimiento lleva su marca; «Otro monto», nunca.
        (
            marca(&segunda, ""),
            "venta 02: lleva {} y le tocan {forma_cambiada}",
        ),
        (
            marca(&primera, "forma_cambiada"),
            "venta 01: lleva {forma_cambiada} y le tocan {}",
        ),
        (
            marca(&tercera, "forma_cambiada"),
            "venta 03: lleva {forma_cambiada} y le tocan {}",
        ),
        (
            de_la_primera("movimiento_id = NULL, precio_catalogo = NULL", 1),
            "venta 01: lleva {} y le tocan {forma_cambiada}",
        ),
        (
            de_la_primera("movimiento_id = NULL, precio_catalogo = NULL", 2),
            "el libro vende -227 de 05 sin ninguna venta",
        ),
        (
            de_la_primera("precio_catalogo = NULL", 1),
            "venta 01, línea 1: el precio del catálogo y el movimiento van los dos o ninguno",
        ),
        (
            de_la_primera("precio_catalogo = 2100", 2),
            "venta 01: lleva {} y le tocan {precio_distinto}",
        ),
        // «Otro monto» también cuenta en la suma y en la numeración.
        (
            de_la_primera("importe = 151", 3),
            "venta 01: cobra 1337 y sus líneas suman 1338",
        ),
        (
            format!("DELETE FROM venta_lineas WHERE venta_id = '{primera}' AND numero = 3"),
            "venta 01: tiene 3 líneas y la última es la 4",
        ),
    ];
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
        UPDATE movimientos_stock m SET (por_kilo, cambio) = (a.por_kilo, a.cambio)
          FROM antes_movimientos_stock a WHERE a.id = m.id;
        UPDATE productos p SET stock = a.stock FROM antes_productos a WHERE a.id = p.id;
        UPDATE ventas v SET marcas = a.marcas FROM antes_ventas a WHERE a.id = v.id;
        INSERT INTO venta_lineas SELECT * FROM antes_venta_lineas;";
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    for (cambio, dice) in casos {
        assert_eq!(soltar(), None, "antes de: {cambio}");
        prueba.sql(&cambio).await;
        let fallo = soltar().unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(fallo.contains("las ventas no cuadran"), "{cambio}: {fallo}");
        assert!(fallo.contains(dice), "{cambio}: {fallo}");
        prueba.sql(regreso).await;
    }
}

// --- CA-11 ---

/// Dos bodegas iguales, salvo que en una se sabe lo que cuesta el kilo. Un vendedor de cada una hace
/// lo mismo y lee lo mismo, letra por letra; y el dueño, lo mismo que su vendedor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_nada_delata_lo_que_cuesta_un_kilo(_: PgPoolOptions, conexion: PgConnectOptions) {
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
    // La papa se vende perdiendo dinero y el queso casi no cuesta.
    prueba.costo(BODEGA, &id(PAPA), 7_319, 1_000).await;
    prueba.costo(BODEGA, &id(QUESO), 1, 999_999).await;
    let papa = || por_peso(PAPA, 1_000, 350);
    let barata = [papa(), por_monto(QUESO, 500, 2_000), otro_monto(150)];
    let otra_forma = [por_peso(1, 500, 900), linea(PAPA, 2, 500), papa()];
    let mut vistos = Vec::new();
    for (v, cuerpo) in [
        (1, co_01()),
        (2, venta(&barata, efectivo(1_000), 5)),
        (3, venta(&otra_forma, yape(), 1_800)),
        (4, venta(&[otro_monto(305)], efectivo(300), 300)),
        (1, con(co_01(), "total", 1)),
        (5, venta(&[papa(), por_monto(8, 1, 1)], yape(), 351)),
        (5, venta(&[por_peso(PAPA, 1, 350)], yape(), 0)),
        (5, venta(&[con(papa(), "costo", 250)], yape(), 350)),
        (5, venta(&[con(otro_monto(1), "costo", 1)], yape(), 1)),
    ] {
        let mut textos = Vec::new();
        for [vendedor, dueno] in &tokens {
            // El vendedor, y después el dueño con lo mismo: la segunda ya está guardada.
            let primera = vender(&app, vendedor, v, cuerpo.clone()).await;
            let segunda = vender(&app, dueno, v, cuerpo.clone()).await;
            vistos.push(primera.estado);
            vistos.push(segunda.estado);
            assert_eq!(primera.texto, segunda.texto);
            for palabra in ["costo", "7319", "4179", "ganancia", "marcas", "cambiada"] {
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
    // Los dos ven la misma lista de productos.
    let mut listas = Vec::new();
    for token in tokens.iter().flatten() {
        listas.push(listar(&app, token).await.texto);
    }
    listas.dedup();
    assert_eq!(listas.len(), 1);
    // Y los costos sí se guardaron: 571 g, y dos veces 1 kilo. El queso cuesta 0.
    let costos = "SELECT concat_ws('|', count(costo), sum(costo)) FROM venta_lineas
                   GROUP BY bodega_id ORDER BY bodega_id";
    assert_eq!(prueba.filas(costos).await, ["4|18817", "0"]);
}

// --- CA-12 ---

/// Una base de la 006 con ventas, una de ellas marcada: migrarla no cambia ninguna fila, sus ventas
/// se siguen reconociendo, y enseguida se vende por kilo.
#[sqlx::test(migrations = false)]
async fn ca_12_migrar_una_base_de_la_006(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(6, &prueba.admin).await.unwrap();
    let mut tokens = Vec::new();
    for (n, bodega, celular) in [(1, BODEGA, CELULAR), (2, OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
        tokens.push(prueba.sesion(celular, DISPOSITIVO, n).await);
        sembrar(&prueba, bodega).await;
        prueba.costo(bodega, &id(PAPA), 250, 1_000).await;
        // Como las dejó la 006: 2 leches y 3 gaseosas en efectivo, y 4 papas de cuando iban por
        // unidad, que no movieron stock.
        for (n, cambio) in [(1, -2), (2, -3)] {
            prueba.mover(bodega, &id(n), "venta", "", cambio).await;
        }
        prueba
            .sql(&format!(
                "INSERT INTO ventas
                     (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                      total_declarado, paga_con, hora_celular, reloj_celular, hora, marcas, version)
                 SELECT u.bodega_id, v.id::uuid, u.id, '{DISPOSITIVO}', v.medio, v.monto, 0, v.monto,
                        v.monto, v.paga_con, to_timestamp(v.hora), to_timestamp(v.hora),
                        to_timestamp(v.hora), v.marcas::text[], v.version
                   FROM usuarios u, (VALUES
                        ('{}', 'efectivo', 1800, 2000, 1797000000, '{{}}', 11),
                        ('{}', 'yape_plin', 400, NULL, 1797000060, '{{forma_cambiada}}', 12)
                    ) AS v (id, medio, monto, paga_con, hora, marcas, version)
                  WHERE u.bodega_id = '{bodega}';
                 INSERT INTO venta_lineas
                     (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad, precio,
                      precio_catalogo, importe, costo, movimiento_id)
                 SELECT p.bodega_id, l.venta::uuid, l.numero, p.id, p.nombre, 'unidad', l.cantidad,
                        l.precio, l.catalogo, l.cantidad * l.precio, l.costo, m.id
                   FROM (VALUES ('{}', 1, 1, 2, 450, 450, 760), ('{}', 2, 2, 3, 300, 300, NULL),
                                ('{}', 1, 4, 4, 100, NULL, NULL)
                        ) AS l (venta, numero, producto, cantidad, precio, catalogo, costo)
                   JOIN productos p ON p.bodega_id = '{bodega}'
                                   AND right(p.id::text, 1) = l.producto::text
                   LEFT JOIN movimientos_stock m ON m.bodega_id = p.bodega_id
                                                AND m.producto_id = p.id AND m.tipo = 'venta';
                 UPDATE bodegas SET version = 12 WHERE id = '{bodega}'",
                venta_id(1),
                venta_id(2),
                venta_id(1),
                venta_id(1),
                venta_id(2),
            ))
            .await;
    }
    // Se contó antes de vender: si no, la 014 habría marcado esas ventas al llegar.
    prueba.anotado_a_las(1_796_900_000_000).await;
    let antes = prueba.foto(None).await;
    let de_ventas = |foto: &[String]| foto.iter().filter(|f| f.starts_with("venta")).count();
    assert_eq!(de_ventas(&antes), 10);

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    let antes = con_la_columna_de_la_010(con_la_columna_de_la_009(antes));
    let antes =
        con_las_columnas_de_la_017(con_las_columnas_de_la_014(con_la_columna_de_la_013(antes)));
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        antes
    );
    let app = prueba.servidor(CLAVE);
    let vieja = |lineas: &[Value], pago: Value, total: i64, hora: i64| {
        con(venta(lineas, pago, total), "hora", hora)
    };
    let primera = vieja(
        &[linea(1, 2, 450), linea(2, 3, 300)],
        efectivo(2_000),
        1_800,
        1_797_000_000_000,
    );
    let segunda = vieja(&[linea(PAPA, 4, 100)], yape(), 400, 1_797_000_060_000);
    for token in &tokens {
        for (v, cuerpo, total) in [(1, &primera, 1_800), (2, &segunda, 400)] {
            let repetida = vender(&app, token, v, cuerpo.clone()).await.json(200);
            assert_eq!(repetida["total"], total);
        }
    }
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        antes
    );
    for token in &tokens {
        // 23 leches: había 24 y se vendieron 2 antes. La versión siguiente es la 13.
        let guardada = vender(&app, token, 3, co_01()).await.json(201);
        assert_eq!(guardada["total"], 1_700);
        assert_eq!(guardada["productos"][0], visto(1, 21, 13));
        assert_eq!(guardada["productos"][2], visto(PAPA, 2_429, 13));
        let suelto = venta(&[otro_monto(305)], efectivo(300), 300);
        vender(&app, token, 4, suelto).await.json(201);
    }

    // Borrar una bodega con los cuatro modos se lleva todo lo suyo, y nada de la otra.
    let ajena = prueba.foto(Some(OTRA_BODEGA)).await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{BODEGA}'"))
        .await;
    assert_eq!(prueba.foto(Some(BODEGA)).await, NADA);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, ajena);
}

/// La app de la 006 contra este servidor. Los cuerpos son, letra por letra, los que envían sus
/// pruebas (`app/src/ventas/cliente.test.ts` y `envio.test.ts`), con sus productos y su hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_la_app_de_la_006_sigue_vendiendo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    // Leche, gaseosa y pan, con el identificador que les pone `unProducto`.
    let del_celular = |n: u32| format!("00000000-0000-4000-9000-{n:012}");
    let productos = [
        (40, "7750000000403", "Leche Gloria 400 g", 450, 24),
        (23, "7750000000236", "Gaseosa 500 ml", 300, 24),
        (20, "2413860000017", "Pan francés", 30, 46),
    ];
    for (n, codigo, nombre, precio, hay) in productos {
        let suyo = del_celular(n);
        prueba
            .producto(BODEGA, &suyo, codigo, nombre, "unidad", precio)
            .await;
        prueba
            .mover(BODEGA, &suyo, "correccion", "conteo", hay)
            .await;
    }
    let enviada = |n: u32, cantidad: i64, precio: i64| {
        format!(
            r#"{{"modo":"unidad","producto_id":"{}","cantidad":{cantidad},"precio":{precio}}}"#,
            del_celular(n)
        )
    };
    let [leche, gaseosas, panes] = [enviada(40, 1, 450), enviada(23, 3, 300), enviada(20, 5, 30)];
    let co_01 = format!("{leche},{gaseosas},{panes}");
    let efectivo = |con: i64| format!(r#"{{"medio":"efectivo","paga_con":{con}}}"#);
    let yape = r#"{"medio":"yape_plin"}"#.to_owned();
    let tarjeta = r#"{"medio":"tarjeta"}"#.to_owned();
    // 2026-12-22 a las 15:42 y a las 15:52, en UTC.
    let (hora, reloj) = (1_797_954_120_000_i64, 1_797_954_720_000_i64);
    let envia = async |v: u32, lineas: &str, pago: &str, total: i64, hora: i64, reloj: i64| {
        let cuerpo = format!(
            r#"{{"lineas":[{lineas}],"pago":{pago},"total":{total},"hora":{hora},"reloj":{reloj}}}"#
        );
        let pedido = Request::builder()
            .method("PUT")
            .uri(format!("/v1/ventas/00000000-0000-4000-8000-{v:012}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(cuerpo))
            .unwrap();
        enviar(&app, pedido).await
    };
    // Lo que queda de cada uno, con su contestación completa.
    let mut hay = productos.map(|(n, _, _, _, hay)| (n, hay));
    let mut version = 6;
    for (v, lineas, pago, total, vende) in [
        (
            123,
            co_01.clone(),
            efectivo(2_000),
            1_500,
            vec![(40, 1), (23, 3), (20, 5)],
        ),
        (
            124,
            co_01.clone(),
            yape.clone(),
            1_500,
            vec![(40, 1), (23, 3), (20, 5)],
        ),
        (
            125,
            co_01.clone(),
            tarjeta.clone(),
            1_500,
            vec![(40, 1), (23, 3), (20, 5)],
        ),
        (
            126,
            enviada(40, 2, 450),
            efectivo(1_000),
            900,
            vec![(40, 2)],
        ),
        (127, enviada(40, 1, 237), efectivo(230), 230, vec![(40, 1)]),
        (128, enviada(40, 1, 237), yape.clone(), 237, vec![(40, 1)]),
        (129, enviada(40, 1, 5), yape.clone(), 5, vec![(40, 1)]),
        (130, enviada(40, 2, 560), yape.clone(), 1_120, vec![(40, 2)]),
    ] {
        version += 1;
        let mut quedan = Vec::new();
        for (n, cantidad) in vende {
            let (k, _) = hay.iter().enumerate().find(|(_, p)| p.0 == n).unwrap();
            hay[k].1 -= cantidad;
            let (_, codigo, nombre, precio, _) = productos[k];
            quedan.push(json!({
                "id": del_celular(n), "codigo": codigo, "nombre": nombre, "se_vende_por": "unidad",
                "precio": precio, "stock": hay[k].1, "contado": true, "version": version,
                "edicion": 1,
            }));
        }
        let id = format!("00000000-0000-4000-8000-{v:012}");
        let contesta = json!({ "id": id, "total": total, "productos": quedan });
        let nueva = envia(v, &lineas, &pago, total, hora, reloj).await;
        assert_eq!(nueva.json(201), contesta, "{v}");
        // La de su cola, que ya había entrado, con el reloj de otro intento.
        let repetida = envia(v, &lineas, &pago, total, hora, reloj + 300_000).await;
        assert_eq!(repetida.json(200), contesta, "{v}");
    }
    let guardado = "SELECT concat_ws('|', count(*), min(l.modo), max(l.modo), sum(l.importe))
                      FROM venta_lineas l";
    assert_eq!(prueba.filas(guardado).await, ["14|unidad|unidad|6999"]);

    // Lo que no le aceptaban, tampoco ahora, y con el mismo mensaje.
    let foto = prueba.foto(None).await;
    let inexistente = format!("{leche},{}", enviada(999, 1, 1_099));
    let otra_cantidad = format!("{},{gaseosas},{panes}", enviada(40, 2, 450));
    let otro_precio = format!("{},{gaseosas},{panes}", enviada(40, 1, 500));
    let al_reves = format!("{panes},{gaseosas},{leche}");
    let una_menos = format!("{gaseosas},{panes}");
    let con_20 = efectivo(2_000);
    for (que, v, lineas, pago, total, hora, falla) in [
        (
            "otra cantidad",
            123,
            &otra_cantidad,
            &con_20,
            1_500,
            hora,
            VENTA_YA_GUARDADA,
        ),
        (
            "otro precio",
            123,
            &otro_precio,
            &con_20,
            1_500,
            hora,
            VENTA_YA_GUARDADA,
        ),
        (
            "otro orden",
            123,
            &al_reves,
            &con_20,
            1_500,
            hora,
            VENTA_YA_GUARDADA,
        ),
        (
            "una línea menos",
            123,
            &una_menos,
            &con_20,
            1_500,
            hora,
            VENTA_YA_GUARDADA,
        ),
        (
            "otro medio",
            123,
            &co_01,
            &yape,
            1_500,
            hora,
            VENTA_YA_GUARDADA,
        ),
        (
            "otro pago",
            123,
            &co_01,
            &efectivo(5_000),
            1_500,
            hora,
            VENTA_YA_GUARDADA,
        ),
        (
            "otro total",
            123,
            &co_01,
            &con_20,
            1_490,
            hora,
            VENTA_YA_GUARDADA,
        ),
        (
            "otra hora",
            123,
            &co_01,
            &con_20,
            1_500,
            hora + 1,
            VENTA_YA_GUARDADA,
        ),
        (
            "uno que no está",
            200,
            &inexistente,
            &con_20,
            1_549,
            hora,
            PRODUCTO_NO_EXISTE,
        ),
        (
            "S/ 0.05 en efectivo",
            200,
            &enviada(40, 1, 5),
            &con_20,
            5,
            hora,
            VENTA_INVALIDA,
        ),
    ] {
        let respuesta = envia(v, lineas, pago, total, hora, reloj).await;
        assert_eq!(respuesta.par(), falla, "{que}");
        assert_eq!(prueba.foto(None).await, foto, "{que}");
    }
}

// --- CA-13 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_13_doscientas_pesadas_del_mismo(_: PgPoolOptions, conexion: PgConnectOptions) {
    const UN_SEGUNDO: Duration = Duration::from_secs(1);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.costo(BODEGA, &id(PAPA), 250, 1_000).await;
    // De 101 a 300 gramos: 40 100 en total. A S/ 4.00 el kilo cada importe es gramos × 2 ÷ 5; ninguno
    // cae en la mitad. La suma está hecha aparte: S/ 160.40.
    let lineas: Vec<Value> = (101..=300).map(|g| por_peso(PAPA, g, 400)).collect();
    let cuerpo = venta(&lineas, yape(), 16_040);
    for (estado, que) in [(201, "nueva"), (200, "repetida")] {
        let inicio = Instant::now();
        let respuesta = vender(&app, &token, 1, cuerpo.clone()).await;
        let tardo = inicio.elapsed();
        assert!(tardo <= UN_SEGUNDO, "{que} tardó {tardo:?}");
        assert_eq!(
            respuesta.json(estado),
            json!({
                "id": venta_id(1), "total": 16_040, "productos": [visto(PAPA, -37_100, 10)],
            })
        );
    }
    let libro = format!(
        "SELECT concat_ws('|', count(*), count(DISTINCT id), sum(cambio)) FROM movimientos_stock
          WHERE producto_id = '{}' AND tipo = 'venta' AND por_kilo",
        id(PAPA)
    );
    assert_eq!(prueba.filas(&libro).await, ["200|200|-40100"]);
    // En su orden, cada una con lo suyo.
    let filas = prueba.lineas_enteras().await;
    assert_eq!(filas.len(), 200);
    assert_eq!(
        [&filas[0], &filas[199]],
        [
            "01.1|peso|04|101|400|350|40|25|-101kg@10|Papa amarilla",
            "01.200|peso|04|300|400|350|120|75|-300kg@10|Papa amarilla",
        ]
    );
}
