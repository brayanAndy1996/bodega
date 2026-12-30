//! El dueño ve las ventas raras, con su motivo, y dice que ya las revisó (spec 014, CA-9 a CA-15).
//! Los motivos y las reglas son los de `contrato/valores.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480319";
const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const HORA: i64 = 60 * MINUTO;
const NADA: [&str; 0] = [];

const LECHE: u32 = 1;
const GASEOSA: u32 = 2;
const PAN: u32 = 3;
const ARROZ: u32 = 4;
const PAPA: u32 = 5;
const QUESO: u32 = 6;

/// Los seis, sin contar.
const MOSTRADOR: [(&str, &str, &str, i64); 6] = [
    ("7751271021975", "Leche Gloria 400 g", "unidad", 450),
    ("96385074", "Gaseosa inventada", "unidad", 300),
    ("7750000000017", "Pan francés", "unidad", 30),
    ("7750000000024", "Arroz inventado", "unidad", 500),
    ("7750000000031", "Papa amarilla", "kilo", 400),
    ("7750000000048", "Queso inventado", "kilo", 2_800),
];

async fn productos(prueba: &Prueba, bodega: &str) {
    for (n, (codigo, nombre, forma, precio)) in (1..).zip(MOSTRADOR) {
        prueba
            .producto(bodega, &id(n), codigo, nombre, forma, precio)
            .await;
    }
}

/// Una bodega de hace 90 días. Da el servidor y dos tokens abiertos desde entonces: el del dueño, en el
/// celular 1, y el de un vendedor, en el 2.
async fn bodega(prueba: &Prueba) -> (Router, String, String) {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.desde_hace(BODEGA, "90 days").await;
    productos(prueba, BODEGA).await;
    prueba.cliente(BODEGA, 1, "Clienta inventada", None).await;
    let dueno = prueba.sesion(CELULAR, &aparato(1), 1).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(2), 2).await;
    (prueba.servidor(CLAVE), dueno, vendedor)
}

/// Pone un conteo en la base, anotado a esa hora: quedan `cambio` más.
async fn contado(prueba: &Prueba, n: u32, motivo: &str, cambio: i64, hora: i64) {
    prueba
        .mover(BODEGA, &id(n), "correccion", motivo, cambio)
        .await;
    prueba
        .sql(&format!(
            "UPDATE movimientos_stock SET en = timestamptz 'epoch' + {hora} * interval '1 ms'
              WHERE version = (SELECT version FROM bodegas WHERE id = '{BODEGA}')"
        ))
        .await;
}

/// Un «Otro monto» de S/ 1.00 en el que el celular dijo S/ 9.00: lleva `total_distinto`.
fn rara() -> Value {
    venta(&[otro_monto(100)], yape(), 900)
}

/// Lo que no tiene nada raro.
fn normal() -> Value {
    venta(&[otro_monto(100)], yape(), 100)
}

async fn marcadas(app: &Router, token: &str) -> Value {
    ver_marcadas(app, token, None).await.json(200)
}

/// Las ventas de una página, por su número en [`venta_id`], y si son nuevas.
fn cuales_son(pagina: &Value) -> Vec<(u32, bool)> {
    let ventas = pagina["ventas"].as_array().unwrap().iter();
    ventas
        .map(|m| {
            let id = m["venta"]["id"].as_str().unwrap();
            let v = id.rsplit('-').next().unwrap().parse().unwrap();
            (v, m["nueva"].as_bool().unwrap())
        })
        .collect()
}

/// `nuevas`, después de revisar hasta ahí.
async fn revisa(app: &Router, token: &str, hasta: &Value) -> Value {
    let r = revisar_marcadas(app, token, hasta.clone()).await.json(200);
    assert_eq!(r.as_object().unwrap().len(), 1, "{r}");
    r["nuevas"].clone()
}

// --- CA-9 ---

/// 2 leches vendidas a las 9:00, contadas en 40 a las 10:00 desde otro celular y llegadas a las 11:00:
/// quedan 38, y el dueño lo ve (CO-10 y después un conteo).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_llego_despues_de_contar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = bodega(&prueba).await;
    let las_11 = reloj();
    // El dueño contó por su ruta; se le pone la hora a la que lo hizo.
    corregir(&app, &dueno, 1, correccion(LECHE, 0, 40, Some("conteo")))
        .await
        .json(201);
    prueba.anotado_a_las(las_11 - HORA).await;
    let dos = venta(&[linea(LECHE, 2, 450)], efectivo(1_000), 900);
    let dos = hecha_a_las(dos, las_11 - 2 * HORA);
    let r = vender(&app, &vendedor, 1, dos.clone()).await.json(201);
    assert_eq!(r["productos"][0]["stock"], 38);
    let quedo = prueba.quedo(1).await.unwrap();
    assert_eq!(quedo.marcas, ["llego_tras_contar"]);
    assert_eq!(quedo.hora, las_11 - 2 * HORA);
    let version = prueba.filas("SELECT version::text FROM ventas").await;
    let version: i64 = version[0].parse().unwrap();
    assert_eq!(
        marcadas(&app, &dueno).await,
        json!({
            "ventas": [{
                "venta": {
                    "id": venta_id(1), "hora": las_11 - 2 * HORA, "primero": "Leche Gloria 400 g",
                    "lineas": 1, "medio": "efectivo", "total": 900, "anulada": false,
                },
                "nueva": true,
                "motivos": [{
                    "motivo": "llego_tras_contar", "mas": 0,
                    "productos": [{
                        "nombre": "Leche Gloria 400 g", "se_vende_por": "unidad", "cantidad": 2,
                    }],
                }],
            }],
            "nuevas": 1, "hasta": version, "hay_mas": false,
        })
    );
    // Contar otra vez, ya con ella dentro, no cambia lo que se dijo, y repetirla tampoco.
    contado(&prueba, LECHE, "conteo", -1, las_11).await;
    vender(&app, &vendedor, 1, dos).await.json(200);
    assert_eq!(prueba.quedo(1).await.unwrap(), quedo);
}

/// Qué cuenta y qué no. La hora del conteo se pone justa: a los 5 minutos no se marca, y un milisegundo
/// después, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_que_conteos_la_marcan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    let hora = reloj() - 2 * HORA;
    let cinco = 5 * MINUTO;
    for (v, (tipo, motivo, despues, marcada)) in (1..).zip([
        ("correccion", "conteo", -HORA, false),
        ("correccion", "conteo", 0, false),
        ("correccion", "conteo", cinco, false),
        ("correccion", "conteo", cinco + 1, true),
        ("correccion", "se_malogro", HORA, true),
        ("correccion", "se_perdio", HORA, true),
        ("correccion", "uso_propio", HORA, true),
        ("correccion", "mal_anotado", HORA, true),
        ("correccion", "primer_conteo", HORA, true),
        // Solo llegó mercadería, o lo anotó la app sola.
        ("llegada", "", HORA, false),
        ("correccion", "al_recibir", HORA, false),
        ("correccion", "cambio_de_forma", HORA, false),
    ]) {
        // Cada caso, con todo lo anterior anotado mucho antes.
        prueba.anotado_a_las(hora - 30 * DIA).await;
        prueba.mover(BODEGA, &id(LECHE), tipo, motivo, 5).await;
        prueba
            .sql(&format!(
                "UPDATE movimientos_stock
                    SET en = timestamptz 'epoch' + {} * interval '1 ms'
                  WHERE version = (SELECT version FROM bodegas WHERE id = '{BODEGA}')",
                hora + despues
            ))
            .await;
        let una = venta(&[linea(LECHE, 1, 450)], yape(), 450);
        vender(&app, &dueno, v, hecha_a_las(una, hora))
            .await
            .json(201);
        let marcas = if marcada {
            &["llego_tras_contar"][..]
        } else {
            &NADA
        };
        let quedo = prueba.quedo(v).await.unwrap();
        assert_eq!(quedo.marcas, marcas, "{tipo} {motivo} {despues}");
        // La comprobación de siempre mira las horas del libro, y aquí se cambian en cada vuelta.
        prueba
            .sql("DELETE FROM ventas; DELETE FROM movimientos_stock WHERE tipo = 'venta'")
            .await;
    }
    prueba
        .sql(
            "UPDATE productos p SET stock = (SELECT coalesce(sum(cambio), 0) FROM movimientos_stock m
                                              WHERE m.bodega_id = p.bodega_id AND m.producto_id = p.id)",
        )
        .await;
}

/// No marca el conteo con el que se crea un producto, ni «Otro monto», ni lo que no restó porque ya se
/// vende de otra forma, ni que se contara otro producto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_que_ventas_no_se_marcan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    let hora = reloj() - 2 * HORA;
    // El 7 se crea ahora, con lo que hay. Los demás se cuentan ahora, menos la gaseosa.
    let nuevo = con(datos(None, "Atún inventado", 700), "stock", 12);
    guardar(&app, &dueno, &id(7), nuevo).await.json(201);
    contado(&prueba, LECHE, "conteo", 24, reloj()).await;
    contado(&prueba, QUESO, "conteo", 5_000, reloj()).await;
    for (v, que, lineas, total, marcas) in [
        (1, "recién creado", vec![linea(7, 1, 700)], 700, &NADA[..]),
        (2, "otro monto", vec![otro_monto(100)], 100, &NADA),
        (3, "sin contar", vec![linea(GASEOSA, 1, 300)], 300, &NADA),
        (
            4,
            "no restó",
            vec![linea(QUESO, 1, 700)],
            700,
            &["forma_cambiada"],
        ),
        (
            5,
            "uno de varios sí",
            vec![
                otro_monto(100),
                linea(GASEOSA, 1, 300),
                linea(LECHE, 1, 450),
            ],
            850,
            &["llego_tras_contar"],
        ),
    ] {
        let cuerpo = hecha_a_las(venta(&lineas, yape(), total), hora);
        vender(&app, &dueno, v, cuerpo).await.json(201);
        assert_eq!(prueba.quedo(v).await.unwrap().marcas, marcas, "{que}");
    }
    let vistas = marcadas(&app, &dueno).await;
    assert_eq!(cuales_son(&vistas), [(5, true), (4, true)]);
    // De la 5, solo la leche.
    assert_eq!(
        vistas["ventas"][0]["motivos"],
        json!([{
            "motivo": "llego_tras_contar", "mas": 0,
            "productos": [{
                "nombre": "Leche Gloria 400 g", "se_vende_por": "unidad", "cantidad": 1,
            }],
        }])
    );
}

// --- CA-10 ---

/// Una venta con los seis motivos: salen todos, en su orden, con lo que dice «Marcas». Los productos, sin
/// repetir, en el orden de las líneas, 3 como máximo, y cuántos no salen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_los_seis_motivos_en_su_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    const DOS_ANOS: i64 = 730 * DIA;
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    let ya = reloj();
    let cierre = ya - DIA;
    let abierta = Abierta {
        n: 3,
        celular: VENDEDOR,
        aparato: 3,
        modelo: None,
        entro: ya - 10 * DIA,
        usado: ya - 2 * DIA,
    };
    let cerrado = prueba.abrir(&abierta).await;
    prueba.cerrada(3, "cerrado_por_el_dueno", cierre).await;
    // Se hizo hace 20 horas, 4 después del cierre, y se contó hace 10: la leche y la papa.
    contado(&prueba, LECHE, "conteo", 24, ya - 10 * HORA).await;
    contado(&prueba, PAPA, "conteo", 5_000, ya - 10 * HORA).await;
    let lineas = [
        linea(LECHE, 2, 50),
        linea(GASEOSA, 1, 250),
        linea(LECHE, 1, 50),
        linea(PAN, 5, 30),
        linea(ARROZ, 1, 510),
        por_peso(PAPA, 1_000, 350),
        // Cuando se vendió iba por unidad.
        linea(QUESO, 1, 700),
    ];
    // 1.00 + 2.50 + 0.50 + 1.50 + 5.10 + 3.50 + 7.00. El celular dijo S/ 0.01, y va 2 años adelantado.
    let cuerpo = venta(&lineas, yape(), 1);
    let al_vender = ya + DOS_ANOS - 20 * HORA;
    let cuerpo = con(con(cuerpo, "hora", al_vender), "reloj", ya + DOS_ANOS);
    entregada(&vender(&app, &cerrado, 1, cuerpo).await, 201, 1, 2_110);

    let vistas = marcadas(&app, &dueno).await;
    let marcada = &vistas["ventas"][0];
    let hora = marcada["venta"]["hora"].as_i64().unwrap();
    let corrida = hora - (ya - 20 * HORA);
    assert!((-2..MINUTO).contains(&corrida), "corrida {corrida} ms");
    let vendida = json!({
        "id": venta_id(1), "hora": hora, "primero": "Leche Gloria 400 g", "lineas": 7,
        "medio": "yape_plin", "total": 2_110, "anulada": false,
    });
    let motivos = json!([
        { "motivo": "tras_un_cierre", "cierre": cierre, "despues": true },
        { "motivo": "hora_corregida", "hora_celular": al_vender },
        { "motivo": "total_distinto", "declarado": 1 },
        {
            "motivo": "precio_distinto", "mas": 1,
            "productos": [
                {
                    "nombre": "Leche Gloria 400 g", "se_vende_por": "unidad", "cobrado": 50,
                    "catalogo": 450,
                },
                {
                    "nombre": "Gaseosa inventada", "se_vende_por": "unidad", "cobrado": 250,
                    "catalogo": 300,
                },
                {
                    "nombre": "Arroz inventado", "se_vende_por": "unidad", "cobrado": 510,
                    "catalogo": 500,
                },
            ],
        },
        {
            "motivo": "forma_cambiada", "mas": 0,
            "productos": [{ "nombre": "Queso inventado", "se_vendio_por": "unidad" }],
        },
        {
            "motivo": "llego_tras_contar", "mas": 0,
            "productos": [
                { "nombre": "Leche Gloria 400 g", "se_vende_por": "unidad", "cantidad": 3 },
                { "nombre": "Papa amarilla", "se_vende_por": "kilo", "cantidad": 1_000 },
            ],
        },
    ]);
    assert_eq!(
        *marcada,
        json!({ "venta": vendida, "nueva": true, "motivos": motivos })
    );
    assert_eq!(vistas["ventas"].as_array().unwrap().len(), 1);
}

/// Con más de tres productos en cada motivo, salen tres y `mas` cuenta los demás, una vez cada uno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_tres_productos_y_cuantos_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    let ya = reloj();
    for n in [LECHE, GASEOSA, PAN, ARROZ, PAPA] {
        contado(&prueba, n, "conteo", 9_000, ya - HORA).await;
    }
    // Las cinco contadas, dos veces cada una y en otro orden que el catálogo.
    let contadas = [
        linea(ARROZ, 1, 500),
        por_peso(PAPA, 250, 400),
        linea(LECHE, 1, 450),
        linea(PAN, 1, 30),
        linea(GASEOSA, 1, 300),
    ];
    let dos_veces: Vec<Value> = contadas.iter().chain(&contadas).cloned().collect();
    // 2 × (5.00 + 1.00 + 4.50 + 0.30 + 3.00)
    let primera = hecha_a_las(venta(&dos_veces, yape(), 2_760), ya - 2 * HORA);
    vender(&app, &dueno, 1, primera).await.json(201);
    // Lo que va por unidad, vendido por kilo: cambió de forma.
    let por_kilo: Vec<Value> = [PAN, LECHE, ARROZ, GASEOSA, PAN]
        .map(|n| por_peso(n, 100, 1_000))
        .to_vec();
    let segunda = venta(&por_kilo, yape(), 500);
    vender(&app, &dueno, 2, segunda).await.json(201);

    let vistas = marcadas(&app, &dueno).await;
    let motivos = |i: usize| vistas["ventas"][i]["motivos"].clone();
    let contado = |nombre: &str, forma: &str, cantidad: i64| json!({ "nombre": nombre, "se_vende_por": forma, "cantidad": cantidad });
    assert_eq!(
        motivos(1),
        json!([{
            "motivo": "llego_tras_contar", "mas": 2,
            "productos": [
                contado("Arroz inventado", "unidad", 2),
                contado("Papa amarilla", "kilo", 500),
                contado("Leche Gloria 400 g", "unidad", 2),
            ],
        }])
    );
    let nombres = ["Pan francés", "Leche Gloria 400 g", "Arroz inventado"];
    let de_kilo = nombres.map(|nombre| json!({ "nombre": nombre, "se_vendio_por": "kilo" }));
    assert_eq!(
        motivos(0),
        json!([{ "motivo": "forma_cambiada", "mas": 1, "productos": de_kilo }])
    );
}

/// De un celular al que le quitaron el acceso, lo de antes dice que fue antes. La anulada y la fiada
/// salen igual, y ninguna venta sin marca aparece. La última que llegó va primero, no la última que se
/// hizo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_salen_todas_las_marcadas_y_ninguna_mas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = bodega(&prueba).await;
    assert_eq!(
        marcadas(&app, &dueno).await,
        json!({ "ventas": [], "nuevas": 0, "hasta": 0, "hay_mas": false })
    );
    let ya = reloj();
    let papa = venta(&[por_peso(PAPA, 1_000, 350)], fiado(1), 350);
    vender(&app, &vendedor, 1, hecha_a_las(papa, ya - HORA))
        .await
        .json(201);
    vender(&app, &vendedor, 2, normal()).await.json(201);
    vender(&app, &vendedor, 3, hecha_a_las(rara(), ya - 3 * DIA))
        .await
        .json(201);
    anular(&app, &dueno, 3).await.json(201);
    vender(&app, &vendedor, 4, normal()).await.json(201);
    anular(&app, &dueno, 4).await.json(201);
    let cierre = ya - DIA;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET motivo_cierre = 'cerrado_por_el_dueno',
                    cerrada_en = timestamptz 'epoch' + {cierre} * interval '1 ms'
              WHERE dispositivo = '{}'",
            aparato(2)
        ))
        .await;
    let de_antes = hecha_a_las(normal(), ya - 2 * DIA);
    entregada(&vender(&app, &vendedor, 5, de_antes).await, 201, 5, 100);

    let vistas = marcadas(&app, &dueno).await;
    let de_lista = |v: u32, hora: i64, primero: &str, medio: &str, total: i64, anulada: bool| {
        json!({
            "id": venta_id(v), "hora": hora, "primero": primero, "lineas": 1, "medio": medio,
            "total": total, "anulada": anulada,
        })
    };
    let esperadas = json!([
        {
            "venta": de_lista(5, ya - 2 * DIA, "Otro monto", "yape_plin", 100, false),
            "nueva": true,
            "motivos": [{ "motivo": "tras_un_cierre", "cierre": cierre, "despues": false }],
        },
        {
            "venta": de_lista(3, ya - 3 * DIA, "Otro monto", "yape_plin", 100, true),
            "nueva": true,
            "motivos": [{ "motivo": "total_distinto", "declarado": 900 }],
        },
        {
            "venta": de_lista(1, ya - HORA, "Papa amarilla", "fiado", 350, false),
            "nueva": true,
            "motivos": [{
                "motivo": "precio_distinto", "mas": 0,
                "productos": [{
                    "nombre": "Papa amarilla", "se_vende_por": "kilo", "cobrado": 350,
                    "catalogo": 400,
                }],
            }],
        },
    ]);
    assert_eq!(vistas["ventas"], esperadas);
    assert_eq!(
        (&vistas["nuevas"], &vistas["hay_mas"]),
        (&json!(3), &json!(false))
    );
    // `hasta` es la versión de la última marcada, y no la de lo último que pasó.
    let version = format!(
        "SELECT version::text FROM ventas WHERE id = '{}'",
        venta_id(5)
    );
    assert_eq!(vistas["hasta"].to_string(), prueba.filas(&version).await[0]);
    let hasta = vistas["hasta"].clone();
    vender(&app, &dueno, 6, normal()).await.json(201);
    assert_eq!(marcadas(&app, &dueno).await["hasta"], hasta);
}

/// 45 marcadas llegan en 20, 20 y 5, cada una una vez, aunque entre otra en medio. Las que no tienen
/// nada raro no ocupan lugar, y con 20 justas no falta ninguna.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_cuarenta_y_cinco_en_tres_paginas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    let ya = reloj();
    for v in 1..=45_u32 {
        // Llegan en un orden y se hicieron en otro.
        let hora = ya - i64::from(v * 7 % 46) * HORA;
        vender(&app, &dueno, v, hecha_a_las(rara(), hora))
            .await
            .json(201);
        if v % 3 == 0 {
            vender(&app, &dueno, 100 + v, normal()).await.json(201);
        }
        if v == 20 {
            let justas = marcadas(&app, &dueno).await;
            assert_eq!(cuales_son(&justas).len(), 20);
            assert_eq!(justas["hay_mas"], false);
        }
    }
    let primera = marcadas(&app, &dueno).await;
    assert_eq!(primera["nuevas"], 45);
    // Entra otra después de la primera página.
    vender(&app, &dueno, 46, rara()).await.json(201);
    let mut paginas = vec![primera];
    while paginas.last().unwrap()["hay_mas"] == true {
        let (ultima, _) = *cuales_son(paginas.last().unwrap()).last().unwrap();
        let r = ver_marcadas(&app, &dueno, Some(&venta_id(ultima))).await;
        paginas.push(r.json(200));
        assert!(paginas.len() <= 5, "no termina");
    }
    let cuantas: Vec<_> = paginas.iter().map(|p| cuales_son(p).len()).collect();
    assert_eq!(cuantas, [20, 20, 5]);
    // En cada página, las de toda la bodega ahora.
    assert_eq!(
        (&paginas[1]["nuevas"], &paginas[2]["nuevas"]),
        (&json!(46), &json!(46))
    );
    let vistas: Vec<_> = paginas.iter().flat_map(cuales_son).collect();
    let todas: Vec<_> = (1..=45).rev().map(|v| (v, true)).collect();
    assert_eq!(vistas, todas);
    // Después de la última no hay nada, y desde el principio va primero la nueva.
    let r = ver_marcadas(&app, &dueno, Some(&venta_id(1)))
        .await
        .json(200);
    assert_eq!((cuales_son(&r).len(), &r["hay_mas"]), (0, &json!(false)));
    assert_eq!(cuales_son(&marcadas(&app, &dueno).await)[0], (46, true));
}

// --- CA-11 ---

/// Con 3 nuevas, revisar hasta la que vio deja 0. Si llegó otra antes de tocar, queda 1. Repetirlo o
/// enviar un `hasta` menor no cambia nada, y uno enorme no esconde la siguiente.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_revisar_hasta_donde_vio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = bodega(&prueba).await;
    // Sin ninguna, tampoco falla.
    assert_eq!(revisa(&app, &dueno, &json!(0)).await, 0);
    let vende = async |v: u32| {
        let r = vender(&app, &vendedor, v, rara()).await;
        r.json(201);
    };
    for v in 1..=3 {
        vende(v).await;
    }
    let vio = marcadas(&app, &dueno).await;
    assert_eq!(cuales_son(&vio), [(3, true), (2, true), (1, true)]);
    assert_eq!(vio["nuevas"], 3);
    assert_eq!(revisa(&app, &dueno, &vio["hasta"]).await, 0);
    let despues = marcadas(&app, &dueno).await;
    // Siguen en la lista, ya revisadas.
    assert_eq!(cuales_son(&despues), [(3, false), (2, false), (1, false)]);
    assert_eq!(
        (&despues["nuevas"], &despues["hasta"]),
        (&json!(0), &vio["hasta"])
    );

    // Llega la 5 después de lo que vio y antes de tocar.
    vende(4).await;
    let vio_la_4 = marcadas(&app, &dueno).await;
    assert_eq!(vio_la_4["nuevas"], 1);
    vende(5).await;
    let quedan = [(5, true), (4, false), (3, false), (2, false), (1, false)];
    for hasta in [
        &vio_la_4["hasta"],
        // Repetido, menores, y desde otro celular que tenía la lista de antes.
        &vio_la_4["hasta"],
        &vio["hasta"],
        &json!(1),
        &json!(0),
    ] {
        assert_eq!(revisa(&app, &dueno, hasta).await, 1, "{hasta}");
        let vistas = marcadas(&app, &dueno).await;
        assert_eq!(cuales_son(&vistas), quedan, "{hasta}");
        assert_eq!(vistas["nuevas"], 1, "{hasta}");
    }

    // De 9 trillones: vale hasta ahora, y la siguiente sigue siendo nueva.
    assert_eq!(revisa(&app, &dueno, &json!(i64::MAX)).await, 0);
    vende(6).await;
    let vistas = marcadas(&app, &dueno).await;
    assert_eq!(vistas["nuevas"], 1);
    assert_eq!(cuales_son(&vistas)[..2], [(6, true), (5, false)]);
}

/// El dueño toca mientras una venta rara hace fila en la base: entra después de lo que vio, y queda
/// nueva.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_una_que_entra_a_la_vez_queda_nueva(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = bodega(&prueba).await;
    let revision = |hasta: &Value| {
        let ruta = "/v1/dueno/ventas-marcadas/revision".to_owned();
        (&*dueno, ruta, json!({ "hasta": hasta }))
    };
    for (primero, v) in [("la venta", 2), ("la revisión", 3)] {
        vender(&app, &vendedor, 10 + v, rara()).await.json(201);
        let vio = marcadas(&app, &dueno).await["hasta"].clone();
        let llega = (&*vendedor, ruta_venta(v), rara());
        let en_orden = if primero == "la venta" {
            [llega, revision(&vio)]
        } else {
            [revision(&vio), llega]
        };
        let r = poner_en_orden(&prueba, &app, en_orden).await;
        assert_eq!(estados(&r), [200, 201], "{primero}");
        let vistas = marcadas(&app, &dueno).await;
        assert_eq!(vistas["nuevas"], 1, "{primero}");
        assert_eq!(cuales_son(&vistas)[..2], [(v, true), (10 + v, false)]);
        revisa(&app, &dueno, &vistas["hasta"]).await;
    }
}

/// Lo que no se entiende da 400 y no cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_un_hasta_que_no_se_entiende(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    vender(&app, &dueno, 1, rara()).await.json(201);
    let antes = prueba.foto(None).await;
    for cuerpo in [
        json!({}),
        json!({ "hasta": -1 }),
        json!({ "hasta": i64::MIN }),
        json!({ "hasta": 1.5 }),
        json!({ "hasta": "1" }),
        json!({ "hasta": null }),
        json!({ "hasta": 9_223_372_036_854_775_808_u64 }),
        json!({ "hasta": 1, "ventas": [venta_id(1)] }),
    ] {
        let ruta = "/v1/dueno/ventas-marcadas/revision";
        let r = poner(&app, &dueno, ruta, cuerpo.clone()).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    for mal in ["1", "", "la-ultima", &venta_id(1)[..35]] {
        let r = ver_marcadas(&app, &dueno, Some(mal)).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{mal}");
    }
    assert_eq!(prueba.foto(None).await, antes);
}

// --- CA-12 ---

/// Un vendedor recibe 403 en las dos, después del 400 y del 401, y nada cambia. Una venta ajena da lo
/// mismo que una que no existe. Lo que ve cada dueño es solo lo suyo, sin costos ni quién vendió.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_solo_el_dueno_y_solo_lo_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = bodega(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    productos(&prueba, OTRA_BODEGA).await;
    // El vecino, en un celular con el mismo `dispositivo`.
    let vecino = prueba.sesion(OTRO_CELULAR, &aparato(2), 9).await;
    prueba.costo(BODEGA, &id(LECHE), 7_319, 1).await;
    let barata = venta(&[linea(LECHE, 1, 50)], yape(), 50);
    vender(&app, &vendedor, 1, barata).await.json(201);
    vender(&app, &vecino, 2, rara()).await.json(201);
    vender(&app, &vecino, 3, rara()).await.json(201);
    let antes = prueba.foto(None).await;

    let inventado = "f".repeat(64);
    for (token, esperado) in [(&vendedor, SOLO_DUENO), (&inventado, SESION_CERRADA)] {
        for despues_de in [
            None,
            Some(venta_id(1)),
            Some(venta_id(2)),
            Some(venta_id(99)),
        ] {
            let r = ver_marcadas(&app, token, despues_de.as_deref()).await;
            assert_eq!(r.par(), esperado, "{despues_de:?}");
        }
        assert_eq!(
            revisar_marcadas(&app, token, i64::MAX).await.par(),
            esperado
        );
        // Lo que no se entiende se dice antes.
        let r = ver_marcadas(&app, token, Some("1")).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO);
        let r = revisar_marcadas(&app, token, "todas").await;
        assert_eq!(r.par(), PEDIDO_INVALIDO);
    }
    for v in [2, 3, 99] {
        let r = ver_marcadas(&app, &dueno, Some(&venta_id(v))).await;
        assert_eq!(r.par(), VENTA_NO_EXISTE, "{v}");
    }
    assert_eq!(prueba.foto(None).await, antes);

    let mia = ver_marcadas(&app, &dueno, None).await;
    assert_eq!(cuales_son(&mia.json(200)), [(1, true)]);
    let suyas = marcadas(&app, &vecino).await;
    assert_eq!(cuales_son(&suyas), [(3, true), (2, true)]);
    assert_eq!(suyas["nuevas"], 2);
    // Ni quién, ni desde dónde, ni cuánto costó.
    let texto = mia.texto.to_lowercase();
    for palabra in [
        "costo",
        "7319",
        "ganancia",
        "usuario",
        "vendedor",
        "dueno",
        "dispositivo",
        "modelo",
        VENDEDOR,
        &aparato(2),
    ] {
        assert!(!texto.contains(palabra), "{palabra}: {texto}");
    }
    // Revisar lo mío no toca lo del vecino.
    let del_vecino = prueba.foto(Some(OTRA_BODEGA)).await;
    assert_eq!(revisa(&app, &dueno, &json!(i64::MAX)).await, 0);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, del_vecino);
    assert_eq!(marcadas(&app, &vecino).await, suyas);
}

/// Con la sesión cerrada, ni el dueño: 401 en las dos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_dueno_con_la_sesion_cerrada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    vender(&app, &dueno, 1, rara()).await.json(201);
    assert_eq!(salir(&app, &dueno).await.estado, 204);
    let antes = prueba.foto(None).await;
    assert_eq!(ver_marcadas(&app, &dueno, None).await.par(), SESION_CERRADA);
    let r = revisar_marcadas(&app, &dueno, i64::MAX).await;
    assert_eq!(r.par(), SESION_CERRADA);
    assert_eq!(prueba.foto(None).await, antes);
}

// --- CA-13 ---

/// «Siempre cuadra», que corre al terminar cada prueba, nota la marca nueva que falta y la que sobra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_un_descuadre_de_las_marcas_nuevas_se_nota(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion.clone());
    let (app, dueno, _) = bodega(&prueba).await;
    let ya = reloj();
    contado(&prueba, LECHE, "conteo", 24, ya - HORA).await;
    let de_leche = |hora| hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 450), hora);
    // La 1 llegó tras contar, y la 2 se hizo después.
    vender(&app, &dueno, 1, de_leche(ya - 2 * HORA))
        .await
        .json(201);
    vender(&app, &dueno, 2, de_leche(ya)).await.json(201);
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    let (primera, segunda) = (venta_id(1), venta_id(2));
    for (cambio, regreso, dice) in [
        (
            format!("UPDATE ventas SET marcas = '{{}}' WHERE id = '{primera}'"),
            format!("UPDATE ventas SET marcas = '{{llego_tras_contar}}' WHERE id = '{primera}'"),
            "venta 01: lleva {} y le tocan {llego_tras_contar}",
        ),
        (
            format!("UPDATE ventas SET marcas = '{{llego_tras_contar}}' WHERE id = '{segunda}'"),
            format!("UPDATE ventas SET marcas = '{{}}' WHERE id = '{segunda}'"),
            "venta 02: lleva {llego_tras_contar} y le tocan {}",
        ),
        // La base no deja una sin la otra: se quita su regla para ver que la comprobación también.
        (
            format!(
                "ALTER TABLE ventas DROP CONSTRAINT ventas_cierre_check;
                 UPDATE ventas SET marcas = '{{tras_un_cierre}}' WHERE id = '{segunda}'"
            ),
            format!("UPDATE ventas SET marcas = '{{}}' WHERE id = '{segunda}'"),
            "venta 02: lleva {tras_un_cierre} y le tocan {}",
        ),
        (
            format!("UPDATE ventas SET cierre = now() WHERE id = '{segunda}'"),
            format!("UPDATE ventas SET cierre = NULL WHERE id = '{segunda}'"),
            "venta 02: lleva {} y le tocan {tras_un_cierre}",
        ),
    ] {
        assert_eq!(soltar(), None, "antes de: {cambio}");
        prueba.sql(&cambio).await;
        let fallo = soltar().unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(fallo.contains(dice), "{cambio}: {fallo}");
        prueba.sql(&regreso).await;
    }
}

// --- CA-14 ---

/// 200 000 ventas, 20 000 de ellas marcadas, y 50 000 sesiones en un celular: ver cualquier página,
/// revisar y vender una atrasada toman 0.5 segundos o menos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_14_doscientas_mil_ventas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    prueba.desde_hace(BODEGA, "1100 days").await;
    contado(&prueba, LECHE, "conteo", 9_000, reloj() - HORA).await;
    // Una venta cada 5 minutos, y una rara de cada 10. Las sesiones del celular 7 se abrieron cada 20
    // minutos y duraron 10: a la hora de la atrasada no había ninguna abierta.
    prueba
        .sql(&format!(
            "INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                  total_declarado, hora_celular, reloj_celular, hora, marcas, version)
             SELECT u.bodega_id, ('7e47a000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid, u.id,
                    '{DISPOSITIVO}', 'yape_plin', 100, 0, 100,
                    CASE WHEN n % 10 = 0 THEN 900 ELSE 100 END, h.hora, h.hora, h.hora,
                    CASE WHEN n % 10 = 0 THEN ARRAY['total_distinto'] ELSE '{{}}' END, 100 + n
               FROM usuarios u, generate_series(1, 200000) n,
                    LATERAL (SELECT now() - (200001 - n) * interval '5 minutes' AS hora) h
              WHERE u.rol = 'dueno';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', 100 FROM ventas;
             UPDATE bodegas SET version = 300000;
             INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en, usada_en,
                                   cerrada_en, motivo_cierre)
             SELECT u.bodega_id, u.id, '{}', sha256(('vieja ' || n)::bytea), h.entro, h.entro,
                    h.entro + interval '10 minutes', 'salir'
               FROM usuarios u, generate_series(1, 50000) n,
                    LATERAL (SELECT now() - n * interval '20 minutes' - interval '1 day' AS entro) h
              WHERE u.rol = 'vendedor'",
            aparato(7)
        ))
        .await;
    // En producción la base saca sus cuentas sola cada tanto.
    prueba.sql("ANALYZE").await;
    let ya = reloj();
    let abierta = Abierta {
        n: 7,
        celular: CELULAR,
        aparato: 7,
        modelo: None,
        entro: ya - HORA,
        usado: ya,
    };
    let atrasado = prueba.abrir(&abierta).await;

    let vistas = marcadas(&app, &dueno).await;
    assert_eq!(
        (&vistas["nuevas"], &vistas["hasta"]),
        (&json!(20_000), &json!(200_100))
    );
    let mut tiempos = [const { Vec::new() }; 4];
    for n in 0..5_u32 {
        let inicio = Instant::now();
        marcadas(&app, &dueno).await;
        tiempos[0].push(inicio.elapsed());

        // Una página de cualquier parte.
        let despues_de = venta_id(180_000 - 40_000 * n);
        let inicio = Instant::now();
        let r = ver_marcadas(&app, &dueno, Some(&despues_de)).await;
        tiempos[1].push(inicio.elapsed());
        assert_eq!(cuales_son(&r.json(200))[0].0, 180_000 - 40_000 * n - 10);

        // De la versión 101 en adelante, una marcada de cada 10. Y las atrasadas de las otras vueltas.
        let hasta = json!(100 + 40_000 * (n + 1));
        let inicio = Instant::now();
        let nuevas = revisa(&app, &dueno, &hasta).await;
        tiempos[2].push(inicio.elapsed());
        assert_eq!(nuevas, 20_000 - 4_000 * (n + 1) + n, "{n}");

        // Hecha hace dos días en otra sesión de ese celular, antes de contar.
        let una = venta(&[linea(LECHE, 1, 450)], yape(), 450);
        let una = hecha_a_las(una, ya - 2 * DIA - i64::from(n) * 100 * MINUTO);
        let v = 900_001 + n;
        let inicio = Instant::now();
        vender(&app, &atrasado, v, una).await.json(201);
        tiempos[3].push(inicio.elapsed());
        let quedo = prueba.quedo(v).await.unwrap();
        assert_eq!(quedo.persona, VENDEDOR);
        assert!(quedo.marcas.contains(&"llego_tras_contar".to_owned()));
    }
    let [ver, seguir, revisar, vender] = tiempos.map(mediana);
    let medio = Duration::from_millis(500);
    assert!(
        [ver, seguir, revisar, vender].iter().all(|t| *t <= medio),
        "ver {ver:?}, otra página {seguir:?}, revisar {revisar:?}, vender {vender:?}"
    );
}

/// La base deja de contestar: ver, revisar y entregar con un token cerrado dan 503 en 3 segundos. Lo
/// mismo si otro tiene el candado de la bodega, para lo que escribe. Nada cambia, y al volver sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_14_con_la_base_congelada(_: PgPoolOptions, conexion: PgConnectOptions) {
    const PLAZO: Duration = Duration::from_secs(3);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let (_, dueno, vendedor) = bodega(&prueba).await;
    let (puerto, congelado) = paso_congelable(conexion.get_port());
    let url = |rol| {
        let base = conexion.get_database().unwrap();
        SecretString::from(format!("postgres://{rol}@127.0.0.1:{puerto}/{base}"))
    };
    let base = Base::perezosa(&url("mb_tienda"), &url("mb_plataforma")).unwrap();
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    vender(&app, &vendedor, 1, rara()).await.json(201);
    assert_eq!(salir(&app, &vendedor).await.estado, 204);
    let hasta = marcadas(&app, &dueno).await["hasta"].clone();
    let antes = prueba.foto(None).await;

    let medir = async |caso: &str, metodo: &str, ruta: String, token: &str, cuerpo| {
        let inicio = Instant::now();
        let pedido = pedir(&app, metodo, &ruta, Some(token), cuerpo);
        let r = tokio::time::timeout(Duration::from_secs(12), pedido)
            .await
            .unwrap();
        let tardo = inicio.elapsed();
        assert_eq!(r.par(), NO_DISPONIBLE, "{caso}");
        assert!(tardo <= PLAZO, "{caso} tardó {tardo:?}");
    };
    let lista = "/v1/dueno/ventas-marcadas".to_owned();
    let escribir = async |cuando: &str| {
        let revision = Some(json!({ "hasta": hasta }));
        let ruta = format!("{lista}/revision");
        medir(&format!("revisar, {cuando}"), "PUT", ruta, &dueno, revision).await;
        let caso = format!("entregar, {cuando}");
        medir(&caso, "PUT", ruta_venta(2), &vendedor, Some(rara())).await;
    };
    congelado.store(true, Ordering::SeqCst);
    medir("ver, sin contestar", "GET", lista.clone(), &dueno, None).await;
    escribir("sin contestar").await;
    congelado.store(false, Ordering::SeqCst);
    let candado = con_candado(&prueba).await;
    escribir("con el candado tomado").await;
    candado.rollback().await.unwrap();
    assert_eq!(prueba.foto(None).await, antes);

    // Las conexiones cortadas a medias se cierran, y las nuevas sirven.
    let vuelve = Instant::now();
    while ver_marcadas(&app, &dueno, None).await.estado == 503 {
        assert!(vuelve.elapsed() < Duration::from_secs(10), "no volvió");
    }
    assert_eq!(revisa(&app, &dueno, &hasta).await, 0);
    entregada(&vender(&app, &vendedor, 2, rara()).await, 201, 2, 100);
    assert_eq!(marcadas(&app, &dueno).await["nuevas"], 1);
}

// --- CA-15 ---

/// Una base de la 013 con ventas marcadas de las cuatro formas de entonces, otra normal y otra bodega:
/// migrarla no cambia ninguna fila, las que ya estaban marcadas salen como nuevas, y el celular que se
/// cerró antes de actualizar entrega lo suyo.
#[sqlx::test(migrations = false)]
async fn ca_15_migrar_una_base_de_la_013(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(11, &prueba.admin).await.unwrap();
    let (_, dueno, vendedor) = bodega(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let vecino = prueba.sesion(OTRO_CELULAR, &aparato(9), 9).await;
    let ya = reloj();
    let al_vender = ya - 3 * DIA;
    let cuerpos = [
        // El celular dijo S/ 1.00.
        hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 100), al_vender),
        hecha_a_las(normal(), al_vender),
        hecha_a_las(venta(&[linea(GASEOSA, 1, 300)], yape(), 300), al_vender),
        hecha_a_las(venta(&[linea(QUESO, 1, 700)], yape(), 700), al_vender),
        hecha_a_las(venta(&[linea(PAN, 1, 30)], yape(), 30), al_vender),
    ];
    for (v, cuerpo, importe, marcas) in [
        (1, &cuerpos[0], 450, "{total_distinto}"),
        (2, &cuerpos[1], 100, "{}"),
        (3, &cuerpos[2], 300, "{}"),
        (4, &cuerpos[3], 700, "{forma_cambiada}"),
        (5, &cuerpos[4], 30, "{}"),
    ] {
        let vieja = VentaVieja {
            id: venta_id(v),
            rol: "vendedor",
            cuerpo,
            cobro: [importe, 0],
            lineas: &[((v != 2).then_some(1), importe, None)],
            marcas,
        };
        vender_a_mano(&prueba.admin, BODEGA, vieja).await;
    }
    // La 3 cobró otro precio, y en la 5 el celular iba un día adelantado.
    prueba
        .sql(&format!(
            "UPDATE venta_lineas SET precio_catalogo = 350 WHERE venta_id = '{}';
             UPDATE ventas SET marcas = '{{precio_distinto}}' WHERE id = '{}';
             UPDATE ventas SET marcas = '{{hora_corregida}}',
                               hora_celular = hora_celular + interval '1 day',
                               reloj_celular = reloj_celular + interval '1 day' WHERE id = '{}';
             UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'otro_celular'
              WHERE dispositivo = '{}'",
            venta_id(3),
            venta_id(3),
            venta_id(5),
            aparato(2)
        ))
        .await;
    let antes = prueba.foto(None).await;
    assert_eq!(
        antes.iter().filter(|f| f.starts_with("ventas (")).count(),
        5
    );
    assert_eq!(
        antes.iter().filter(|f| f.starts_with("bodegas (")).count(),
        2
    );

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        con_las_columnas_de_la_017(con_las_columnas_de_la_014(antes))
    );
    let app = prueba.servidor(CLAVE);
    let vistas = marcadas(&app, &dueno).await;
    let motivos: Vec<_> = vistas["ventas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["motivos"].clone())
        .collect();
    assert_eq!(
        cuales_son(&vistas),
        [(5, true), (4, true), (3, true), (1, true)]
    );
    assert_eq!(
        motivos,
        [
            json!([{ "motivo": "hora_corregida", "hora_celular": al_vender + DIA }]),
            json!([{
                "motivo": "forma_cambiada", "mas": 0,
                "productos": [{ "nombre": "Queso inventado", "se_vendio_por": "unidad" }],
            }]),
            json!([{
                "motivo": "precio_distinto", "mas": 0,
                "productos": [{
                    "nombre": "Gaseosa inventada", "se_vende_por": "unidad", "cobrado": 300,
                    "catalogo": 350,
                }],
            }]),
            json!([{ "motivo": "total_distinto", "declarado": 100 }]),
        ]
    );
    assert_eq!(vistas["nuevas"], 4);
    assert_eq!(marcadas(&app, &vecino).await["nuevas"], 0);
    assert_eq!(revisa(&app, &dueno, &vistas["hasta"]).await, 0);

    // El celular cerrado antes de actualizar: repite una de entonces y entrega otra.
    let r = vender(&app, &vendedor, 2, cuerpos[1].clone()).await;
    entregada(&r, 200, 2, 100);
    let r = vender(&app, &vendedor, 6, hecha_a_las(normal(), ya - DIA)).await;
    entregada(&r, 201, 6, 100);
    assert_eq!(prueba.quedo(6).await.unwrap().marcas, NADA);
}
