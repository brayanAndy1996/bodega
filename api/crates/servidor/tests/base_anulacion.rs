//! Anular por la ruta, con la base en marcha (spec 009: CA-1 a CA-4, CA-8, CA-9 y CA-11 a CA-14;
//! `contrato/valores.md`). La lista de ventas está en `base_lista.rs`, y lo que no llega a la base, en
//! `hechas.rs`. Los montos esperados están sacados a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NADA: [&str; 0] = [];

/// Los del mostrador, del 1 al 5: código, nombre, cómo se vende, precio y lo que hay si se contó.
const MOSTRADOR: [(&str, &str, &str, i64, Option<i64>); 5] = [
    (
        "7751271021975",
        "Leche Gloria 400 g",
        "unidad",
        450,
        Some(24),
    ),
    ("96385074", "Gaseosa 500 ml", "unidad", 300, Some(24)),
    ("7750000000014", "Pan francés", "unidad", 30, Some(24)),
    ("2413860000017", "Papa amarilla", "kilo", 350, Some(3_000)),
    ("0036000291452", "Vela inventada", "unidad", 100, None),
];
const LECHE: u32 = 1;
const PAN: u32 = 3;
const PAPA: u32 = 4;
const VELA: u32 = 5;

/// Pone los cinco en la base de esa bodega, que existe desde hace 30 días. Queda en la versión 9.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for (n, (codigo, nombre, forma, precio, _)) in (1..).zip(MOSTRADOR) {
        prueba
            .producto(bodega, &id(n), codigo, nombre, forma, precio)
            .await;
    }
    for (n, (_, _, _, _, hay)) in (1..).zip(MOSTRADOR) {
        if let Some(hay) = hay {
            prueba
                .mover(bodega, &id(n), "correccion", "conteo", hay)
                .await;
        }
    }
    prueba.desde_hace(bodega, "30 days").await;
}

async fn con_mostrador(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    sembrar(prueba, BODEGA).await;
    (app, token)
}

/// Uno del mostrador, como sale en una respuesta, ya contado.
fn visto(n: u32, stock: i64, version: i64) -> Value {
    let (codigo, nombre, forma, precio, _) = MOSTRADOR[n as usize - 1];
    json!({
        "id": id(n), "codigo": codigo, "nombre": nombre, "se_vende_por": forma,
        "precio": precio, "stock": stock, "contado": true, "version": version, "edicion": 1,
    })
}

/// CO-01: 1 leche, 3 gaseosas, «2 soles de papa» y 5 panes, y paga con S/ 20.
fn co_01() -> Value {
    let lineas = [
        linea(LECHE, 1, 450),
        linea(2, 3, 300),
        por_monto(PAPA, 200, 350),
        linea(PAN, 5, 30),
    ];
    venta(&lineas, efectivo(2_000), 1_700)
}

fn una_leche() -> Value {
    venta(&[linea(LECHE, 1, 450)], yape(), 450)
}

/// CO-02 pesado: 677 g de papa son S/ 2.37, y en efectivo S/ 2.30.
fn papa_en_efectivo() -> Value {
    venta(&[por_peso(PAPA, 677, 350)], efectivo(500), 230)
}

/// El producto `n`, como sale en la lista.
async fn ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(n)).unwrap().clone()
}

/// Lo que se escribe al editar uno que se ve como `hoy`. El código propio se conserva sin escribirlo.
fn edicion(hoy: &Value, forma: &str) -> Value {
    let codigo = hoy["codigo"]
        .as_str()
        .filter(|codigo| !codigo.starts_with('2'));
    json!({
        "codigo": codigo, "nombre": hoy["nombre"], "se_vende_por": forma,
        "precio": hoy["precio"], "edicion": hoy["edicion"],
    })
}

/// Cambia la forma de venta por la ruta de todos.
async fn pasa_a(app: &Router, token: &str, n: u32, forma: &str) {
    let hoy = ahora(app, token, n).await;
    guardar(app, token, &id(n), edicion(&hoy, forma))
        .await
        .json(200);
}

/// Lo que hay del producto `n`: su stock y si está contado.
async fn hay(app: &Router, token: &str, n: u32) -> (i64, bool) {
    let hoy = ahora(app, token, n).await;
    (hoy["stock"].as_i64().unwrap(), hoy["contado"] == true)
}

/// `al_anular` de cada línea; `-` si no lleva.
fn al_anular(venta: &Value) -> Vec<String> {
    let lineas = venta["lineas"].as_array().unwrap();
    lineas
        .iter()
        .map(|linea| linea["al_anular"].as_str().unwrap_or("-").to_owned())
        .collect()
}

/// La foto de lo que anular no debe tocar: ni las ventas, ni los costos, ni la bitácora, ni nada de
/// los productos que no sea su stock y su versión.
async fn lo_que_no_cambia(prueba: &Prueba) -> Vec<String> {
    let mut foto = prueba.foto(None).await;
    foto.retain(|fila| {
        [
            "ventas ",
            "venta_lineas ",
            "costos ",
            "compras ",
            "bitacora ",
            "usuarios ",
        ]
        .iter()
        .any(|tabla| fila.starts_with(tabla))
    });
    let productos =
        "SELECT concat_ws('|', id, codigo, nombre, se_vende_por, precio, contado, edicion)
                       FROM productos ORDER BY bodega_id, id";
    foto.extend(prueba.filas(productos).await);
    // Y del libro, lo que ya estaba.
    let libro = "SELECT m::text FROM movimientos_stock m WHERE tipo <> 'anulacion' ORDER BY 1";
    foto.extend(prueba.filas(libro).await);
    foto
}

// --- CA-1 ---

/// CO-01 vendida y anulada, con todo lo que contesta y todo lo que se guarda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_co_01_anulada_vuelve_todo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let cuerpo = co_01();
    let vendida = vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    assert_eq!(
        vendida["productos"],
        json!([
            visto(1, 23, 10),
            visto(2, 21, 10),
            visto(PAPA, 2_429, 10),
            visto(PAN, 19, 10),
        ])
    );
    let mut esperada = json!({
        "id": venta_id(1),
        "hora": cuerpo["hora"],
        "lineas": [
            {
                "modo": "unidad", "nombre": "Leche Gloria 400 g", "cantidad": 1, "precio": 450,
                "importe": 450, "al_anular": "vuelve",
            },
            {
                "modo": "unidad", "nombre": "Gaseosa 500 ml", "cantidad": 3, "precio": 300,
                "importe": 900, "al_anular": "vuelve",
            },
            {
                "modo": "monto", "nombre": "Papa amarilla", "gramos": 571, "precio": 350,
                "importe": 200, "al_anular": "vuelve",
            },
            {
                "modo": "unidad", "nombre": "Pan francés", "cantidad": 5, "precio": 30,
                "importe": 150, "al_anular": "vuelve",
            },
        ],
        "pago": { "medio": "efectivo", "paga_con": 2_000 },
        "monto_exacto": 1_700,
        "redondeo": 0,
        "total": 1_700,
        "anulada": null,
    });
    assert_eq!(ver_venta(&app, &token, 1).await.json(200), esperada);

    let quieto = lo_que_no_cambia(&prueba).await;
    let libro = prueba.libro().await.len();
    let antes = reloj();
    // Lo que marca el celular puede estar mal: solo se guarda.
    let hora = json!({ "hora": 1_797_957_720_123_i64 });
    let respuesta = poner(&app, &token, &ruta_anulacion(1), hora).await;
    let despues = reloj();
    let respuesta = respuesta.json(201);
    let cuando = respuesta["venta"]["anulada"].as_i64().unwrap();
    // La hora la pone el servidor.
    assert!((antes..=despues).contains(&cuando), "{cuando}");
    esperada["anulada"] = json!(cuando);
    let productos = [
        visto(1, 24, 11),
        visto(2, 24, 11),
        visto(PAPA, 3_000, 11),
        visto(PAN, 24, 11),
    ];
    assert_eq!(
        respuesta,
        json!({ "venta": esperada, "productos": productos })
    );
    assert_eq!(ver_venta(&app, &token, 1).await.json(200), esperada);
    assert_eq!(ahora(&app, &token, LECHE).await, productos[0]);

    // La venta y sus líneas, iguales. Una fila de anulación, y las cuatro del libro con la suya.
    assert_eq!(lo_que_no_cambia(&prueba).await, quieto);
    assert_eq!(
        prueba.anulaciones().await,
        [format!("01|11|{CELULAR}|{DISPOSITIVO}|1797957720123")]
    );
    let en = "SELECT floor(extract(epoch FROM en) * 1000)::bigint::text FROM anulaciones";
    assert_eq!(prueba.filas(en).await, [cuando.to_string()]);
    assert_eq!(
        prueba.devuelto().await,
        [
            "01.1|01|1@11",
            "01.2|02|3@11",
            "01.3|04|571kg@11",
            "01.4|03|5@11"
        ]
    );
    let mut nuevas = prueba.libro().await.split_off(libro);
    nuevas.sort();
    assert_eq!(
        nuevas,
        [
            "anulacion|-|01|unidad|1|11|900480317",
            "anulacion|-|02|unidad|3|11|900480317",
            "anulacion|-|03|unidad|5|11|900480317",
            "anulacion|-|04|kilo|571|11|900480317",
        ]
    );
}

/// CO-02 pesado, en efectivo y con Yape: la venta dice el total, que es lo que se devuelve. En una
/// marcada vale el del servidor, y de eso no dice nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_co_02_dice_lo_que_se_cobro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let pesada = |pago: Value, total: i64| venta(&[por_peso(PAPA, 677, 350)], pago, total);
    let tarjeta = json!({ "medio": "tarjeta" });
    for (v, cuerpo, pago, redondeo, total) in [
        (1, pesada(efectivo(500), 230), efectivo(500), 7, 230),
        (2, pesada(yape(), 237), yape(), 0, 237),
        (3, pesada(tarjeta.clone(), 237), tarjeta, 0, 237),
        // El celular dijo otro total.
        (4, pesada(efectivo(300), 200), efectivo(300), 7, 230),
    ] {
        vender(&app, &token, v, cuerpo.clone()).await.json(201);
        let anulada = anular(&app, &token, v).await.json(201);
        let suya = &anulada["venta"];
        let esperada = json!({
            "id": venta_id(v), "hora": cuerpo["hora"],
            "lineas": [{
                "modo": "peso", "nombre": "Papa amarilla", "gramos": 677, "precio": 350,
                "importe": 237, "al_anular": "vuelve",
            }],
            "pago": pago, "monto_exacto": 237, "redondeo": redondeo, "total": total,
            "anulada": suya["anulada"],
        });
        assert!(suya["anulada"].is_i64(), "{v}");
        assert_eq!(*suya, esperada, "{v}");
        let version = 9 + i64::from(v) * 2;
        assert_eq!(anulada["productos"], json!([visto(PAPA, 3_000, version)]));
    }
}

// --- CA-2 ---

/// La misma persona desde el mismo celular la repite; cualquier otro recibe 409 y no cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_repetirla_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    // El mismo celular que el del dueño, que prestó el suyo, y otro.
    let vendedor = prueba.sesion(VENDEDOR, DISPOSITIVO, 2).await;
    let vendedor_en_otro = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 3).await;
    let dueno_en_otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 4).await;
    // Cerró la app y volvió a entrar.
    let dueno_otra_vez = prueba.sesion(CELULAR, DISPOSITIVO, 5).await;

    vender(&app, &vendedor, 1, una_leche()).await.json(201);
    let primera = anular(&app, &dueno, 1).await.json(201);
    let foto = prueba.foto(None).await;
    let hora = |hora: i64| json!({ "hora": hora });
    for (token, cuerpo) in [
        (&dueno, hora(0)),
        (&dueno, hora(253_402_300_799_999)),
        (&dueno_otra_vez, hora(reloj())),
    ] {
        let repetida = poner(&app, token, &ruta_anulacion(1), cuerpo).await;
        assert_eq!(repetida.json(200), primera);
        assert_eq!(prueba.foto(None).await, foto);
    }
    for token in [&vendedor, &vendedor_en_otro, &dueno_en_otro] {
        let negada = anular(&app, token, 1).await;
        assert_eq!(negada.par(), VENTA_YA_ANULADA);
        assert_eq!(prueba.foto(None).await, foto);
    }
    // Después de moverse el producto, repetirla lo trae como está ahora.
    vender(&app, &vendedor, 2, una_leche()).await.json(201);
    let repetida = anular(&app, &dueno, 1).await.json(200);
    assert_eq!(repetida["venta"], primera["venta"]);
    assert_eq!(repetida["productos"], json!([visto(LECHE, 23, 12)]));
}

/// CO-09 con la anulación en lugar de la venta: veinte veces a la vez desde un celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_09_veinte_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    vender(&app, &token, 1, co_01()).await.json(201);
    let envios = (0..20)
        .map(|n| {
            let cuerpo = json!({ "hora": reloj() + n });
            (token.as_str(), ruta_anulacion(1), cuerpo)
        })
        .collect();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let mut esperados = [200; 20];
    esperados[19] = 201;
    assert_eq!(estados(&respuestas), esperados);
    for respuesta in &respuestas {
        assert_eq!(respuesta.texto, respuestas[0].texto);
    }
    for (n, queda) in [(LECHE, 24), (2, 24), (PAPA, 3_000), (PAN, 24)] {
        assert_eq!(hay(&app, &token, n).await, (queda, true));
    }
    assert_eq!(prueba.anulaciones().await.len(), 1);
    assert_eq!(prueba.devuelto().await.len(), 4);
}

/// Dos celulares a la vez, diez veces cada uno: gana uno, y al otro nunca se le dice que salió.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_desde_dos_celulares_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let otros = [
        prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await,
        prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 3).await,
    ];
    for (v, otro) in (1..).zip(&otros) {
        vender(&app, &dueno, v, co_01()).await.json(201);
        let envios = (0..20)
            .map(|n| {
                let token = if n % 2 == 0 { &dueno } else { otro };
                (
                    token.as_str(),
                    ruta_anulacion(v),
                    json!({ "hora": reloj() }),
                )
            })
            .collect();
        let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
        let (suyas, ajenas): (Vec<_>, Vec<_>) =
            (0..).zip(respuestas).partition(|(n, _)| n % 2 == 0);
        let de_cada_uno = [suyas, ajenas].map(|suyas| {
            let suyas: Vec<Respuesta> = suyas.into_iter().map(|(_, r)| r).collect();
            estados(&suyas)
        });
        let mut gano = vec![200; 9];
        gano.push(201);
        let perdio = vec![409; 10];
        let como = [[gano.clone(), perdio.clone()], [perdio, gano]];
        assert!(como.contains(&de_cada_uno), "{de_cada_uno:?}");
        assert_eq!(hay(&app, &dueno, LECHE).await, (24, true));
        assert_eq!(hay(&app, &dueno, PAPA).await, (3_000, true));
    }
    assert_eq!(prueba.anulaciones().await.len(), 2);
    assert_eq!(prueba.devuelto().await.len(), 8);
}

/// La señal se corta en un momento distinto cada vez, y el celular repite.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_cortada_y_repetida_queda_una_entera(_: PgPoolOptions, conexion: PgConnectOptions) {
    const CUANTAS: u32 = 30;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let mut ya_estaban = 0;
    for n in 0..CUANTAS {
        vender(&app, &token, n, co_01()).await.json(201);
        let cortada = tokio::spawn({
            let (app, token) = (app.clone(), token.clone());
            async move { anular(&app, &token, n).await }
        });
        tokio::time::sleep(Duration::from_micros(u64::from(n) * 400)).await;
        cortada.abort();
        let respuesta = anular(&app, &token, n).await;
        assert!(
            matches!(respuesta.estado, 200 | 201),
            "{n}: {}",
            respuesta.texto
        );
        ya_estaban += u32::from(respuesta.estado == 200);
        let respuesta = respuesta.json(respuesta.estado);
        let quedan: Vec<_> = (0..4)
            .map(|k| &respuesta["productos"][k]["stock"])
            .collect();
        assert_eq!(quedan, [24, 24, 3_000, 24], "{n}");
    }
    assert!(ya_estaban < CUANTAS, "ningún corte llegó a tiempo");
    assert_eq!(prueba.anulaciones().await.len(), 30);
    assert_eq!(prueba.devuelto().await.len(), 120);
}

/// Si falla cualquiera de sus partes no queda ninguna, y se puede anular después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_entera_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    vender(&app, &token, 1, co_01()).await.json(201);
    let foto = prueba.foto(None).await;
    for tabla in ["anulaciones", "movimientos_stock"] {
        romper(&prueba, tabla).await;
        let respuesta = anular(&app, &token, 1).await;
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{tabla}");
        assert_eq!(prueba.foto(None).await, foto, "{tabla}");
        prueba
            .sql(&format!("DROP TRIGGER rechazar ON {tabla}"))
            .await;
    }
    // No escribe en la bitácora: que esté llena no la frena.
    romper(&prueba, "bitacora").await;
    anular(&app, &token, 1).await.json(201);
}

// --- CA-3 ---

/// Ve la venta, la anula y la vuelve a ver: lo que decía antes es lo que pasó. Da los productos.
async fn anular_mirando(
    prueba: &Prueba,
    app: &Router,
    token: &str,
    v: u32,
    dice: &[&str],
) -> Value {
    let antes = ver_venta(app, token, v).await.json(200);
    assert_eq!(al_anular(&antes), dice, "la {v}, antes");
    let quieto = lo_que_no_cambia(prueba).await;
    let respuesta = anular(app, token, v).await.json(201);
    assert_eq!(lo_que_no_cambia(prueba).await, quieto, "la {v}");
    let esperada = con(antes, "anulada", respuesta["venta"]["anulada"].clone());
    assert_eq!(respuesta["venta"], esperada, "la {v}");
    assert_eq!(ver_venta(app, token, v).await.json(200), esperada, "la {v}");
    respuesta["productos"].clone()
}

/// Las cuatro primeras filas de la tabla «Qué vuelve»: nadie tocó el producto después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_vuelve_lo_que_se_vendio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    for (v, n, vende, total, quedaba, queda) in [
        (1, LECHE, linea(LECHE, 1, 450), 450, 23, 24),
        (2, PAPA, por_peso(PAPA, 677, 350), 237, 2_323, 3_000),
        (3, PAPA, por_monto(PAPA, 200, 350), 200, 2_429, 3_000),
    ] {
        vender(&app, &token, v, venta(&[vende], yape(), total))
            .await
            .json(201);
        assert_eq!(hay(&app, &token, n).await, (quedaba, true));
        let productos = anular_mirando(&prueba, &app, &token, v, &["vuelve"]).await;
        assert_eq!(productos.as_array().unwrap().len(), 1);
        assert_eq!(productos[0], ahora(&app, &token, n).await);
        assert_eq!(hay(&app, &token, n).await, (queda, true));
    }

    // «Otro monto» no mueve nada, solo o con otros.
    let libro = prueba.libro().await;
    vender(&app, &token, 4, venta(&[otro_monto(150)], yape(), 150))
        .await
        .json(201);
    let vista = ver_venta(&app, &token, 4).await.json(200);
    assert_eq!(vista["lineas"], json!([{ "modo": "otro", "importe": 150 }]));
    let productos = anular_mirando(&prueba, &app, &token, 4, &["-"]).await;
    assert_eq!(productos, json!([]));
    assert_eq!(prueba.libro().await, libro);
    assert_eq!(prueba.anulaciones().await.len(), 4);

    let mezcla = [otro_monto(150), linea(LECHE, 2, 450), otro_monto(5)];
    vender(&app, &token, 5, venta(&mezcla, yape(), 1_055))
        .await
        .json(201);
    let productos = anular_mirando(&prueba, &app, &token, 5, &["-", "vuelve", "-"]).await;
    assert_eq!(productos, json!([ahora(&app, &token, LECHE).await]));
    assert_eq!(hay(&app, &token, LECHE).await, (24, true));
}

/// Las filas del cambio de forma. Lo que se cuenta hoy de otra manera no vuelve, y si volvió a la suya,
/// sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_si_cambio_de_forma(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;

    // 4 panes, y después el pan pasó a kilo.
    let panes = venta(&[linea(PAN, 4, 30)], yape(), 120);
    vender(&app, &token, 1, panes.clone()).await.json(201);
    pasa_a(&app, &token, PAN, "kilo").await;
    let libro = prueba.libro().await;
    anular_mirando(&prueba, &app, &token, 1, &["no_vuelve"]).await;
    assert_eq!(hay(&app, &token, PAN).await, (0, false));
    assert_eq!(prueba.libro().await, libro);

    // La que entró con `forma_cambiada`: ya iba por kilo.
    vender(&app, &token, 2, panes).await.json(201);
    anular_mirando(&prueba, &app, &token, 2, &["no_vuelve"]).await;
    assert_eq!(hay(&app, &token, PAN).await, (0, false));

    // 677 g de papa, que pasó a unidad y volvió a kilo. Eso no es haberla contado.
    vender(&app, &token, 3, papa_en_efectivo()).await.json(201);
    // Y otra que se anula mientras va por unidad.
    vender(&app, &token, 4, papa_en_efectivo()).await.json(201);
    pasa_a(&app, &token, PAPA, "unidad").await;
    anular_mirando(&prueba, &app, &token, 4, &["no_vuelve"]).await;
    pasa_a(&app, &token, PAPA, "kilo").await;
    assert_eq!(hay(&app, &token, PAPA).await, (0, false));
    anular_mirando(&prueba, &app, &token, 3, &["vuelve"]).await;
    assert_eq!(hay(&app, &token, PAPA).await, (677, false));

    // Si mientras iba por unidad alguien contó las bolsas, sí se contó, aunque haya vuelto a kilo.
    vender(&app, &token, 5, papa_en_efectivo()).await.json(201);
    pasa_a(&app, &token, PAPA, "unidad").await;
    let bolsas = correccion(PAPA, 0, 8, None);
    corregir(&app, &token, 1, bolsas).await.json(201);
    pasa_a(&app, &token, PAPA, "kilo").await;
    anular_mirando(&prueba, &app, &token, 5, &["vuelve_y_se_conto"]).await;
    assert_eq!(hay(&app, &token, PAPA).await, (677, false));

    // Una ya anulada dice lo que pasó, aunque el producto haya cambiado después.
    let dice = async |v: u32| al_anular(&ver_venta(&app, &token, v).await.json(200));
    assert_eq!(dice(4).await, ["no_vuelve"]);
    pasa_a(&app, &token, PAPA, "unidad").await;
    assert_eq!(dice(3).await, ["vuelve"]);
    pasa_a(&app, &token, PAN, "unidad").await;
    assert_eq!(dice(1).await, ["no_vuelve"]);
    assert_eq!(dice(2).await, ["no_vuelve"]);
    let libro = prueba.libro().await;
    for v in [1, 3] {
        anular(&app, &token, v).await.json(200);
    }
    assert_eq!(prueba.libro().await, libro);
}

/// El mismo producto de las dos formas en una venta: solo vuelve lo que se cuenta como hoy.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_las_dos_formas_en_una_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let lineas = [
        linea(PAPA, 2, 500),
        por_peso(PAPA, 100, 350),
        linea(LECHE, 1, 450),
        por_monto(PAPA, 200, 350),
    ];
    let cuerpo = venta(&lineas, yape(), 1_685);
    vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    vender(&app, &token, 2, cuerpo).await.json(201);
    // 3 000 menos dos veces 671.
    assert_eq!(hay(&app, &token, PAPA).await, (1_658, true));
    let dice = ["no_vuelve", "vuelve", "vuelve", "vuelve"];
    let productos = anular_mirando(&prueba, &app, &token, 1, &dice).await;
    // Una vez cada uno y en el orden de las líneas.
    let esperados = [visto(PAPA, 2_329, 12), visto(LECHE, 23, 12)];
    assert_eq!(productos, json!(esperados));
    // Con la papa por unidad, de la segunda no vuelve ninguna: esas dos bolsas no movieron stock.
    pasa_a(&app, &token, PAPA, "unidad").await;
    let dice = ["no_vuelve", "no_vuelve", "vuelve", "no_vuelve"];
    anular_mirando(&prueba, &app, &token, 2, &dice).await;
    assert_eq!(hay(&app, &token, PAPA).await, (0, false));
    assert_eq!(hay(&app, &token, LECHE).await, (24, true));
}

/// Las filas sin contar: 14 velas, y lo mismo si después llegaron 50.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_sin_contar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let velas = || venta(&[linea(VELA, 14, 100)], yape(), 1_400);
    vender(&app, &token, 1, velas()).await.json(201);
    assert_eq!(hay(&app, &token, VELA).await, (-14, false));
    anular_mirando(&prueba, &app, &token, 1, &["vuelve"]).await;
    assert_eq!(hay(&app, &token, VELA).await, (0, false));

    // Recibir parte de 0 y lo deja contado; esa corrección la pone el servidor, no una persona.
    vender(&app, &token, 2, velas()).await.json(201);
    recibir(&app, &token, 1, llegada(VELA, 50)).await.json(201);
    assert_eq!(hay(&app, &token, VELA).await, (50, true));
    anular_mirando(&prueba, &app, &token, 2, &["vuelve"]).await;
    assert_eq!(hay(&app, &token, VELA).await, (64, true));
}

/// Contar después de la venta avisa; antes, no. Vale el orden en que se guardó y no la hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_si_se_conto_despues(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let cuenta = async |c: u32, n: u32, habia: i64, hay: i64, motivo: Option<&str>| {
        let cuerpo = correccion(n, habia, hay, motivo);
        corregir(&app, &token, c, cuerpo).await.json(201);
    };

    // 2 y 1 leche en dos líneas, y una gaseosa que nadie contó; después se contaron 20 leches.
    let lineas = [linea(LECHE, 2, 450), linea(2, 1, 300), linea(LECHE, 1, 450)];
    vender(&app, &token, 1, venta(&lineas, yape(), 1_650))
        .await
        .json(201);
    cuenta(1, LECHE, 21, 20, Some("conteo")).await;
    // Contada después, pero vendida después de contar.
    vender(&app, &token, 2, una_leche()).await.json(201);
    let se_conto = "vuelve_y_se_conto";
    anular_mirando(&prueba, &app, &token, 1, &[se_conto, "vuelve", se_conto]).await;
    assert_eq!(hay(&app, &token, LECHE).await, (22, true));
    anular_mirando(&prueba, &app, &token, 2, &["vuelve"]).await;
    assert_eq!(hay(&app, &token, LECHE).await, (23, true));

    // Atrasada: se vendió ayer y llegó hoy, ya contada. Lo contado ya la tenía restada.
    let ayer = con(una_leche(), "hora", reloj() - 86_400_000);
    vender(&app, &token, 3, ayer).await.json(201);
    // El producto se cuenta después de anularla: ya no es entre las dos.
    anular_mirando(&prueba, &app, &token, 3, &["vuelve"]).await;
    cuenta(2, LECHE, 23, 23, Some("conteo")).await;
    let vista = ver_venta(&app, &token, 3).await.json(200);
    assert_eq!(al_anular(&vista), ["vuelve"]);
    let vista = ver_venta(&app, &token, 1).await.json(200);
    assert_eq!(al_anular(&vista), [se_conto, "vuelve", se_conto]);

    // Con cualquier motivo que ponga una persona, y también con el primer conteo.
    for (v, motivo) in (10..).zip([
        "conteo",
        "se_malogro",
        "se_perdio",
        "uso_propio",
        "mal_anotado",
    ]) {
        vender(&app, &token, v, una_leche()).await.json(201);
        cuenta(v, LECHE, 22, 20, Some(motivo)).await;
        anular_mirando(&prueba, &app, &token, v, &[se_conto]).await;
        assert_eq!(hay(&app, &token, LECHE).await, (21, true), "{motivo}");
        cuenta(v + 10, LECHE, 21, 23, Some("conteo")).await;
    }
    let velas = venta(&[linea(VELA, 14, 100)], yape(), 1_400);
    vender(&app, &token, 30, velas).await.json(201);
    cuenta(30, VELA, -14, 5, None).await;
    anular_mirando(&prueba, &app, &token, 30, &[se_conto]).await;
    assert_eq!(hay(&app, &token, VELA).await, (19, true));

    // Contado, y después pasó a kilo: no vuelve, y no hay nada que avisar del conteo.
    vender(&app, &token, 31, una_leche()).await.json(201);
    cuenta(31, LECHE, 22, 20, Some("conteo")).await;
    pasa_a(&app, &token, LECHE, "kilo").await;
    anular_mirando(&prueba, &app, &token, 31, &["no_vuelve"]).await;
    assert_eq!(hay(&app, &token, LECHE).await, (0, false));
}

/// Vender, recibir, corregir o cambiar de forma el mismo producto mientras se anula, en los dos
/// órdenes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_anular_cruzada_con_lo_demas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let dos_mas = |n: u32| {
        let cuerpo = venta(&[linea(n, 2, 100)], yape(), 200);
        (ruta_venta(n + 100), cuerpo)
    };
    let otra_vez = |n: u32| (ruta_venta(n), con(tres_de(n), "reloj", reloj()));
    let llega = |n: u32| (ruta_llegada(n), llegada(n, 10));
    let cuenta = |n: u32| (ruta_correccion(n), correccion(n, 21, 20, Some("conteo")));
    let forma = |n: u32, edicion: i32, forma: &str| {
        let cuerpo = json!({
            "codigo": null, "nombre": "Galleta inventada", "se_vende_por": forma, "precio": 100,
            "edicion": edicion,
        });
        (format!("/v1/productos/{}", id(n)), cuerpo)
    };
    let a_kilo = |n: u32| forma(n, 1, "kilo");
    let de_vuelta = |n: u32| forma(n, 2, "unidad");
    // Cada caso con su producto: había 24 y se vendieron 3. Qué se cruza, si va antes que la
    // anulación, su estado, lo que queda y qué pasó con la línea.
    type Cruce<'a> = &'a dyn Fn(u32) -> (String, Value);
    let casos: [(Cruce<'_>, bool, u16, i64, &str); 12] = [
        (&dos_mas, true, 201, 22, "vuelve"),
        (&dos_mas, false, 201, 22, "vuelve"),
        (&otra_vez, true, 200, 24, "vuelve"),
        (&otra_vez, false, 200, 24, "vuelve"),
        (&llega, true, 201, 34, "vuelve"),
        (&llega, false, 201, 34, "vuelve"),
        // 20 contadas y 3 que vuelven; o vuelven antes, y quien contaba tiene que mirar otra vez.
        (&cuenta, true, 201, 23, "vuelve_y_se_conto"),
        (&cuenta, false, 409, 24, "vuelve"),
        (&a_kilo, true, 200, 0, "no_vuelve"),
        (&a_kilo, false, 200, 0, "vuelve"),
        // Iba por kilo y vuelve a unidad justo ahora.
        (&de_vuelta, true, 200, 3, "vuelve"),
        (&de_vuelta, false, 200, 0, "no_vuelve"),
    ];
    for (n, (otra, antes, estado, queda, dice)) in (40..).zip(casos) {
        let codigo = format!("24138600{n:05}");
        prueba
            .producto(BODEGA, &id(n), &codigo, "Galleta inventada", "unidad", 100)
            .await;
        prueba
            .mover(BODEGA, &id(n), "correccion", "conteo", 24)
            .await;
        let vendida = tres_de(n);
        vender(&app, &token, n, vendida).await.json(201);
        if n >= 50 {
            pasa_a(&app, &token, n, "kilo").await;
        }
        let mut pedidos = [otra(n), (ruta_anulacion(n), json!({ "hora": reloj() }))];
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
        assert_eq!(hay(&app, &token, n).await.0, queda, "{n}");
        let vista = ver_venta(&app, &token, n).await.json(200);
        assert_eq!(al_anular(&vista), [dice], "{n}");
    }
}

/// 3 unidades del producto `n` a S/ 1.00, siempre a la misma hora: la misma venta si se repite.
fn tres_de(n: u32) -> Value {
    use std::sync::OnceLock;
    static HORA: OnceLock<i64> = OnceLock::new();
    let hora = *HORA.get_or_init(|| reloj() - 60_000);
    con(venta(&[linea(n, 3, 100)], yape(), 300), "hora", hora)
}

// --- CA-4 ---

/// Vendido y ganado ese día, con la cuenta de `valores.md` sobre las que no están anuladas.
async fn ganado(prueba: &Prueba, dia: &str) -> String {
    let consulta = format!(
        "SELECT coalesce(sum(g.total), 0) || '|' || coalesce(sum(g.ganancia), 0)
           FROM (SELECT v.total, sum(l.importe - l.costo) - v.redondeo AS ganancia
                   FROM ventas v
                   JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                  WHERE v.dia = '{dia}'
                    AND NOT EXISTS (SELECT FROM anulaciones a
                                     WHERE a.bodega_id = v.bodega_id AND a.venta_id = v.id)
                  GROUP BY v.bodega_id, v.id) g"
    );
    prueba.filas(&consulta).await.remove(0)
}

/// CO-05: vendida a las 23:59 y anulada otro día, sale de lo vendido el día en que se vendió. Las
/// ganancias son las de la tabla, y lo que llegue después a otro precio no las mueve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_co_05_se_resta_del_dia_de_la_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // Las 23:59 de tres días distintos, en Lima, y sus días. Hoy se venden otras.
    let noches =
        "SELECT concat_ws('|', d::date, (extract(epoch FROM (d + interval '23 hours 59 minutes')
                                                     AT TIME ZONE 'America/Lima') * 1000)::bigint)
                    FROM generate_series((now() AT TIME ZONE 'America/Lima')::date - 4,
                                         (now() AT TIME ZONE 'America/Lima')::date - 2,
                                         interval '1 day') d";
    let noches = prueba.filas(noches).await;
    let noches: Vec<(&str, i64)> = noches
        .iter()
        .map(|noche| noche.split_once('|').unwrap())
        .map(|(dia, hora)| (dia, hora.parse().unwrap()))
        .collect();
    let hoy = ventas_del_dia(&app, &token, "").await.json(200)["hoy"].clone();
    let hoy = hoy.as_str().unwrap();
    let suma = async |dia: &str| {
        let consulta = format!("dia={dia}");
        ventas_del_dia(&app, &token, &consulta).await.json(200)["suma"].clone()
    };
    let suman = |ventas: i64, vendido: i64, anuladas: i64, anulado: i64| {
        json!({
            "ventas": ventas, "vendido": vendido, "anuladas": anuladas, "anulado": anulado,
        })
    };
    let leches = |cuantas: i64| linea(LECHE, cuantas, 450);
    vender(&app, &token, 1, una_leche()).await.json(201);
    let de_hoy = suma(hoy).await;

    // Dos noches iguales: 1 leche de S/ 3.80, y 3 de S/ 42.00 entre 10. En la segunda llegan otras,
    // a S/ 5.00, antes de anular. Con otro costo ya guardado no cambia ninguna de las dos.
    for (n, llega_antes) in [(0, false), (1, true)] {
        let (dia, hora) = noches[n];
        let v = 10 * (u32::try_from(n).unwrap() + 1);
        for (v, pagado, cantidad, cuantas, total) in
            [(v, 380, 1, 1, 450), (v + 1, 4_200, 10, 3, 1_350)]
        {
            prueba.costo(BODEGA, &id(LECHE), pagado, cantidad).await;
            let cuerpo = venta(&[leches(cuantas)], yape(), total);
            vender(&app, &token, v, con(cuerpo, "hora", hora))
                .await
                .json(201);
        }
        assert_eq!(suma(dia).await, suman(2, 1_800, 0, 0));
        assert_eq!(ganado(&prueba, dia).await, "1800|160");
        if llega_antes {
            let cara = compra(llegada(LECHE, 10), Some(5_000), None);
            comprar(&app, &token, 1, cara).await.json(201);
        }
        anular(&app, &token, v + 1).await.json(201);
        assert_eq!(suma(dia).await, suman(1, 450, 1, 1_350));
        assert_eq!(ganado(&prueba, dia).await, "450|70");
        assert_eq!(suma(hoy).await, de_hoy, "anular no cambia el día de hoy");
    }

    // 677 g de papa en efectivo, a S/ 2.50 el kilo: S/ 2.30, y se ganan 61 céntimos.
    let (dia, hora) = noches[2];
    prueba.costo(BODEGA, &id(PAPA), 250, 1_000).await;
    vender(&app, &token, 30, con(papa_en_efectivo(), "hora", hora))
        .await
        .json(201);
    assert_eq!(suma(dia).await, suman(1, 230, 0, 0));
    assert_eq!(ganado(&prueba, dia).await, "230|61");
    anular(&app, &token, 30).await.json(201);
    assert_eq!(suma(dia).await, suman(0, 0, 1, 230));
    assert_eq!(ganado(&prueba, dia).await, "0|0");
    assert_eq!(suma(hoy).await, de_hoy);
}

// --- CA-8 ---

/// Una venta de otra bodega y una que no existe contestan lo mismo, letra por letra, en las tres
/// rutas, y no cambia nada de nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_una_ajena_es_como_si_no_existiera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    // Aunque sea el mismo celular.
    let ajena = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    vender(&app, &token, 1, una_leche()).await.json(201);
    vender(&app, &ajena, 2, una_leche()).await.json(201);
    vender(&app, &ajena, 3, una_leche()).await.json(201);
    anular(&app, &ajena, 3).await.json(201);
    let foto = prueba.foto(None).await;
    // Sana, anulada e inexistente.
    for v in [2, 3, 99] {
        for (metodo, ruta, cuerpo) in [
            ("GET", ruta_venta(v), None),
            (
                "GET",
                format!("/v1/ventas?despues_de={}", venta_id(v)),
                None,
            ),
            (
                "GET",
                format!("/v1/ventas?dia=2026-12-22&despues_de={}", venta_id(v)),
                None,
            ),
            ("PUT", ruta_anulacion(v), Some(json!({ "hora": 0 }))),
        ] {
            let respuesta = pedir(&app, metodo, &ruta, Some(&token), cuerpo).await;
            assert_eq!(respuesta.par(), VENTA_NO_EXISTE, "{metodo} {ruta}");
        }
        assert_eq!(prueba.foto(None).await, foto);
    }
    // Con sesión, lo que no se entiende también va antes que buscar la venta.
    let mal = poner(&app, &token, &ruta_anulacion(99), json!({ "hora": 2.5 })).await;
    assert_eq!(mal.par(), PEDIDO_INVALIDO);
    let mal = ventas_del_dia(
        &app,
        &token,
        &format!("dia=2026-02-29&despues_de={}", venta_id(99)),
    )
    .await;
    assert_eq!(mal.par(), PEDIDO_INVALIDO);
}

// --- CA-9 ---

/// El vendedor ve y anula las del dueño y el dueño las del vendedor, y ninguno sabe quién fue.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_los_dos_ven_y_anulan_todas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let ids = "SELECT id::text FROM usuarios";
    let mut secretos = prueba.filas(ids).await;
    secretos.extend(
        [
            CELULAR,
            VENDEDOR,
            DISPOSITIVO,
            OTRO_DISPOSITIVO,
            "dueno",
            "vendedor",
            "usuario",
            "marcas",
            "distinto",
            "declarado",
            "catalogo",
        ]
        .map(str::to_owned),
    );
    for (v, vende, anula) in [(1, &dueno, &vendedor), (2, &vendedor, &dueno)] {
        // Marcada, además: a otro precio y con otro total.
        let rara = venta(&[linea(LECHE, 1, 440)], yape(), 400);
        vender(&app, vende, v, rara).await.json(201);
        for mira in [&dueno, &vendedor] {
            let vista = ver_venta(&app, mira, v).await;
            assert_eq!(vista.texto, ver_venta(&app, vende, v).await.texto);
            assert_eq!(vista.json(200)["total"], 440);
        }
        let anulada = anular(&app, anula, v).await;
        anulada.json(201);
        let vista = ver_venta(&app, vende, v).await;
        let lista = ventas_del_dia(&app, vende, "").await;
        assert_eq!(lista.texto, ventas_del_dia(&app, anula, "").await.texto);
        for respuesta in [anulada, vista, lista, anular(&app, vende, v).await] {
            for secreto in &secretos {
                assert!(
                    !respuesta.texto.contains(secreto),
                    "{secreto}: {}",
                    respuesta.texto
                );
            }
        }
    }
    assert_eq!(hay(&app, &dueno, LECHE).await, (24, true));
    let quienes: Vec<String> = prueba
        .anulaciones()
        .await
        .iter()
        .map(|fila| fila.split('|').nth(2).unwrap().to_owned())
        .collect();
    assert_eq!(quienes, [VENDEDOR, CELULAR]);
}

// --- CA-11 ---

/// Los descuadres que trae anular, sembrados uno por uno: cada uno hace fallar la comprobación que
/// corre al terminar cada prueba. Los de vender están en `base_ventas.rs` y `base_por_kilo.rs`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cada_descuadre_nuevo_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion.clone());
    let (app, token) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    // Anuladas: una de leche y papa, y otra de un pan que pasó a kilo. La tercera vale.
    let lineas = [linea(LECHE, 1, 450), por_peso(PAPA, 677, 350)];
    vender(&app, &token, 1, venta(&lineas, yape(), 687))
        .await
        .json(201);
    vender(&app, &token, 2, venta(&[linea(PAN, 4, 30)], yape(), 120))
        .await
        .json(201);
    vender(&app, &token, 3, venta(&[linea(2, 3, 300)], yape(), 900))
        .await
        .json(201);
    pasa_a(&app, &token, PAN, "kilo").await;
    for v in [1, 2] {
        anular(&app, &token, v).await.json(201);
    }
    let del_libro = |que: &str, n: u32| {
        format!(
            "UPDATE movimientos_stock SET {que} WHERE tipo = 'anulacion' AND producto_id = '{}'",
            id(n)
        )
    };
    let stock = |mas: i64, n: u32| {
        format!(
            "UPDATE productos SET stock = stock + {mas} WHERE id = '{}'",
            id(n)
        )
    };
    let de_venta = |n: u32| {
        format!(
            "(SELECT id FROM movimientos_stock WHERE tipo = 'venta' AND producto_id = '{}')",
            id(n)
        )
    };
    let casos = [
        // Devuelta de más: donde cambia el libro también cambia el stock.
        (
            format!("{}; {}", del_libro("cambio = 2", LECHE), stock(1, LECHE)),
            "venta 01, línea 1: vendió -1 de 01 por unidad y volvió 2 de 01 por unidad",
        ),
        (
            format!("{}; {}", del_libro("por_kilo = false", PAPA), stock(-677, PAPA)),
            "venta 01, línea 2: vendió -677 de 04 por kilo y volvió 677 de 04 por unidad",
        ),
        (
            format!(
                "{}; {}; {}",
                del_libro(&format!("producto_id = '{}'", id(2)), LECHE),
                stock(-1, LECHE),
                stock(1, 2)
            ),
            "venta 01, línea 1: vendió -1 de 01 por unidad y volvió 1 de 02 por unidad",
        ),
        (
            del_libro("version = version + 5", LECHE),
            "venta 01, línea 1: volvió en la versión 19 y se anuló en la 14",
        ),
        (
            del_libro(
                "usuario_id = (SELECT id FROM usuarios WHERE rol = 'vendedor')",
                PAPA,
            ),
            "venta 01, línea 2: la devolvió otra persona",
        ),
        // La fila devuelve una venta que vale, o algo que no es una venta.
        (
            format!("{}; UPDATE productos SET stock = stock", del_libro(&format!("anula = {}", de_venta(2)), LECHE)),
            "el libro devuelve 1 de 01 sin ninguna venta anulada",
        ),
        (
            del_libro("anula = id", LECHE),
            "el libro devuelve 1 de 01 sin ninguna venta anulada",
        ),
        (
            format!("DELETE FROM anulaciones WHERE venta_id = '{}'", venta_id(1)),
            "el libro devuelve 1 de 01 sin ninguna venta anulada",
        ),
        // La línea que tenía que volver y no volvió.
        (
            format!(
                "DELETE FROM movimientos_stock WHERE tipo = 'anulacion' AND producto_id = '{}'; {}",
                id(LECHE),
                stock(-1, LECHE)
            ),
            "venta 01, línea 1: no volvió, y su producto no cambió de forma",
        ),
        // El pan cambió de forma después de anular, y no entre la venta y la anulación.
        (
            format!(
                "UPDATE productos SET se_vende_por = 'unidad' WHERE id = '{0}';
                 UPDATE movimientos_stock SET version = 90
                  WHERE motivo = 'cambio_de_forma' AND producto_id = '{0}'",
                id(PAN)
            ),
            "venta 02, línea 1: no volvió, y su producto no cambió de forma",
        ),
        // Anulada a mano, sin tocar el libro.
        (
            format!(
                "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                          version)
                 SELECT bodega_id, '{}', usuario_id, dispositivo, now(), 90 FROM anulaciones
                  WHERE venta_id = '{}'",
                venta_id(3),
                venta_id(1)
            ),
            "venta 03, línea 1: no volvió, y su producto no cambió de forma",
        ),
    ];
    let tablas = ["productos", "movimientos_stock", "anulaciones"];
    for tabla in tablas {
        prueba
            .sql(&format!(
                "CREATE TABLE antes_{tabla} AS SELECT * FROM {tabla}"
            ))
            .await;
    }
    // Las filas que se borraron vuelven sin mover el stock otra vez: se deja como estaba.
    let regreso = "
        DELETE FROM anulaciones;
        INSERT INTO anulaciones SELECT * FROM antes_anulaciones;
        ALTER TABLE movimientos_stock DISABLE TRIGGER mover_stock;
        INSERT INTO movimientos_stock SELECT * FROM antes_movimientos_stock ON CONFLICT DO NOTHING;
        ALTER TABLE movimientos_stock ENABLE TRIGGER mover_stock;
        UPDATE movimientos_stock m
           SET (producto_id, por_kilo, cambio, version, usuario_id, anula)
             = (a.producto_id, a.por_kilo, a.cambio, a.version, a.usuario_id, a.anula)
          FROM antes_movimientos_stock a WHERE a.id = m.id;
        UPDATE productos p SET (stock, se_vende_por) = (a.stock, a.se_vende_por)
          FROM antes_productos a WHERE a.id = p.id;";
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    for (cambio, dice) in casos {
        assert_eq!(soltar(), None, "antes de: {cambio}");
        prueba.sql(&cambio).await;
        let fallo = soltar().unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(
            fallo.contains("las anulaciones no cuadran"),
            "{cambio}: {fallo}"
        );
        assert!(fallo.contains(dice), "{cambio}: {fallo}");
        prueba.sql(regreso).await;
    }

    // Lo vendido de un día se compara con lo que contesta la ruta: aquí, una a la que se le esconde la
    // venta que vale.
    let esconder = format!(
        "CREATE POLICY escondida ON ventas AS RESTRICTIVE TO mb_tienda USING (id <> '{}')",
        venta_id(3)
    );
    prueba.sql(&esconder).await;
    let fallo = soltar().expect("no se notó que la ruta suma otra cosa");
    for parte in [
        "lo vendido de un día no cuadra con la ruta",
        r#"suma {\"anuladas\":2,\"anulado\":807,\"vendido\":900,\"ventas\":1}"#,
    ] {
        assert!(fallo.contains(parte), "{fallo}");
    }
    prueba.sql("DROP POLICY escondida ON ventas").await;
    assert_eq!(soltar(), None);
}

// --- CA-12 ---

/// La cola del celular envía otra vez una que ya se anuló: 200, y sigue anulada. Con otra línea no es
/// la misma, y tampoco cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_reenviar_una_anulada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let cuerpo = co_01();
    vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    let anulada = anular(&app, &token, 1).await.json(201);
    let foto = prueba.foto(None).await;
    for _ in 0..2 {
        let repetida = con(cuerpo.clone(), "reloj", reloj() + 300_000);
        let repetida = vender(&app, &token, 1, repetida).await.json(200);
        // Los productos van como están ahora, ya devueltos.
        assert_eq!(
            repetida,
            json!({
                "id": venta_id(1), "total": 1_700, "productos": anulada["productos"],
            })
        );
        assert_eq!(prueba.foto(None).await, foto);
    }
    let mut otra = cuerpo;
    otra["lineas"][0]["cantidad"] = json!(2);
    otra["total"] = json!(2_150);
    let negada = vender(&app, &token, 1, otra).await;
    assert_eq!(negada.par(), VENTA_YA_GUARDADA);
    assert_eq!(prueba.foto(None).await, foto);
    let vista = ver_venta(&app, &token, 1).await.json(200);
    assert_eq!(vista, anulada["venta"]);
}

// --- CA-13 ---

/// Una de 200 líneas se anula en 1 segundo o menos, y 100 a la vez de una bodega no frenan a otra que
/// vende: ni un 503.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_13_cien_anulaciones_no_frenan_a_otra_bodega(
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
               FROM generate_series(1001, 1200) n"
        ))
        .await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    let otra = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    let lineas: Vec<Value> = (1_001..=1_200).map(|n| linea(n, 3, 50)).collect();
    let enorme = venta(&lineas, yape(), 30_000);
    for v in 0..=100 {
        vender(&app, &token, v, enorme.clone()).await.json(201);
    }

    let inicio = Instant::now();
    let anulada = anular(&app, &token, 0).await.json(201);
    let tardo = inicio.elapsed();
    assert!(tardo <= UN_SEGUNDO, "sola tardó {tardo:?}");
    assert_eq!(anulada["venta"]["lineas"].as_array().unwrap().len(), 200);
    assert_eq!(anulada["productos"].as_array().unwrap().len(), 200);
    assert_eq!(anulada["productos"][199]["stock"], -300);

    let avalancha: Vec<_> = (1..=100)
        .map(|v| {
            let (app, token) = (app.clone(), token.clone());
            tokio::spawn(async move {
                let inicio = Instant::now();
                let respuesta = anular(&app, &token, v).await;
                (respuesta, inicio.elapsed())
            })
        })
        .collect();
    let (mut peor, mut veces) = (Duration::ZERO, 0);
    while avalancha.iter().any(|una| !una.is_finished()) {
        let inicio = Instant::now();
        // La otra bodega sigue vendiendo: nunca 503.
        vender(&app, &otra, veces, una_leche()).await.json(201);
        peor = peor.max(inicio.elapsed());
        veces += 1;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(peor <= UN_SEGUNDO, "la otra bodega esperó {peor:?}");
    assert!(veces >= 10, "no se cruzaron: {veces}");
    let mut entraron = 1;
    for una in avalancha {
        let (respuesta, tardo) = una.await.unwrap();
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
    let queda = hay(&app, &token, 1_200).await.0;
    assert_eq!(queda, -3 * (101 - entraron));
}

// --- CA-14 ---

/// La base se queda trabada con una anulación adentro: a esa y a las que hacían fila, 503 en 3
/// segundos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_si_la_base_no_responde(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    for v in 1..=8 {
        vender(&app, &token, v, una_leche()).await.json(201);
    }
    let foto = prueba.foto(None).await;
    let candado = con_candado(&prueba).await;
    let inicio = Instant::now();
    let anulaciones: Vec<_> = (1..=8)
        .map(|v| {
            let (app, token) = (app.clone(), token.clone());
            tokio::spawn(async move {
                let respuesta = anular(&app, &token, v).await;
                (respuesta, inicio.elapsed())
            })
        })
        .collect();
    let detenida = detenidos(&prueba, 1, &anulaciones).await;
    for anulacion in anulaciones {
        let (respuesta, tardo) = anulacion.await.unwrap();
        assert_eq!(respuesta.par(), NO_DISPONIBLE);
        assert!(tardo <= Duration::from_secs(3), "tardó {tardo:?}");
    }
    candado.rollback().await.unwrap();
    assert!(detenida, "ninguna llegó a la base");
    assert_eq!(prueba.foto(None).await, foto);

    // Leer tampoco espera de más.
    let mut congelada = desde_fuera(&prueba).await;
    sqlx::raw_sql("LOCK TABLE ventas IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *congelada)
        .await
        .unwrap();
    for ruta in ["/v1/ventas".to_owned(), ruta_venta(1)] {
        let inicio = Instant::now();
        let respuesta = pedir(&app, "GET", &ruta, Some(&token), None).await;
        let tardo = inicio.elapsed();
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{ruta}");
        assert!(tardo <= Duration::from_secs(3), "{ruta} tardó {tardo:?}");
    }
    congelada.rollback().await.unwrap();
    // Al volver, sirve.
    for v in 1..=8 {
        anular(&app, &token, v).await.json(201);
    }
    assert_eq!(hay(&app, &token, LECHE).await, (24, true));
}

/// Una base de la 008 con ventas de los cuatro modos, una de ellas marcada: migrarla no cambia ninguna
/// fila, sus ventas se ven, se reenvían y se anulan, y lo que enviaba la app de la 008 entra igual.
#[sqlx::test(migrations = false)]
async fn ca_14_migrar_una_base_de_la_008(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(7, &prueba.admin).await.unwrap();
    let mut tokens = Vec::new();
    let viejas = [
        co_01(),
        papa_en_efectivo(),
        venta(&[otro_monto(150)], yape(), 150),
        venta(&[linea(PAPA, 2, 500)], yape(), 1_000),
    ];
    // Como las guardó la 008. La papa ya iba por kilo: la última no movió stock.
    let de_co_01 = [
        (Some(1), 450, None),
        (Some(3), 900, None),
        (Some(571), 200, None),
        (Some(5), 150, None),
    ];
    let quedaron = [
        ([1_700, 0], de_co_01.as_slice(), "{}"),
        ([237, 7], &[(Some(677), 237, None)], "{}"),
        ([150, 0], &[(None, 150, None)], "{}"),
        ([1_000, 0], &[(Some(2), 1_000, None)], "{forma_cambiada}"),
    ];
    for (n, bodega, celular) in [(1, BODEGA, CELULAR), (2, OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
        let token = prueba.sesion(celular, DISPOSITIVO, n).await;
        sembrar(&prueba, bodega).await;
        for (v, (cuerpo, (cobro, lineas, marcas))) in (1..).zip(viejas.iter().zip(quedaron)) {
            let vieja = VentaVieja {
                id: venta_id(v),
                rol: "dueno",
                cuerpo,
                cobro,
                lineas,
                marcas,
            };
            vender_a_mano(&prueba.admin, bodega, vieja).await;
        }
        tokens.push(token);
    }
    let antes = prueba.foto(None).await;
    let de_ventas = antes.iter().filter(|f| f.starts_with("venta")).count();
    assert_eq!(de_ventas, 2 * (4 + 7));

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    let antes = con_la_columna_de_la_010(con_la_columna_de_la_009(antes));
    let antes =
        con_las_columnas_de_la_017(con_las_columnas_de_la_014(con_la_columna_de_la_013(antes)));
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        antes
    );
    // La estructura cambió debajo de las conexiones abiertas: el servidor nuevo abre las suyas.
    let app = prueba.servidor(CLAVE);
    for token in &tokens {
        for (v, cuerpo) in (1..).zip(&viejas) {
            let total = ver_venta(&app, token, v).await.json(200)["total"].clone();
            let repetida = vender(&app, token, v, cuerpo.clone()).await.json(200);
            assert_eq!(repetida["total"], total, "{v}");
        }
        assert_eq!(
            sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
            antes
        );
    }
    for token in &tokens {
        for (v, dice) in [
            (1, ["vuelve"; 4].as_slice()),
            (2, &["vuelve"]),
            (3, &["-"]),
            (4, &["no_vuelve"]),
        ] {
            anular_mirando(&prueba, &app, token, v, dice).await;
        }
        for (n, queda) in [(LECHE, 24), (2, 24), (PAN, 24), (PAPA, 3_000)] {
            assert_eq!(hay(&app, token, n).await, (queda, true));
        }
        // La app de la 008 sigue vendiendo: la contestación es la de siempre.
        let guardada = vender(&app, token, 5, co_01()).await.json(201);
        let campos: Vec<&String> = guardada.as_object().unwrap().keys().collect();
        assert_eq!(campos, ["id", "productos", "total"]);
        assert_eq!(guardada["total"], 1_700);
        assert_eq!(guardada["productos"][2]["stock"], 2_429);
    }

    // Borrar una bodega con ventas anuladas se lleva todo lo suyo, y nada de la otra.
    let ajena = prueba.foto(Some(OTRA_BODEGA)).await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{BODEGA}'"))
        .await;
    assert_eq!(prueba.foto(Some(BODEGA)).await, NADA);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, ajena);
}
