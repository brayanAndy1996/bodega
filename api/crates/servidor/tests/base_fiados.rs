//! Fiar por la ruta, con la base en marcha (spec 010: CA-2 a CA-6, CA-11, CA-12, CA-14 y CA-15;
//! `contrato/valores.md`, «Vender fiado»). Los clientes y su cuenta están en `base_clientes.rs`, y lo
//! que no llega a la base, en `ventas.rs`. Los montos esperados están sacados a mano.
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
const OTRO_VENDEDOR: &str = "900480320";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NADA: [&str; 0] = [];
const DIA: i64 = 86_400_000;

/// Los del mostrador, del 1 al 4: código, nombre, cómo se vende, precio y lo que hay.
const MOSTRADOR: [(&str, &str, &str, i64, i64); 4] = [
    ("7751271021975", "Leche Gloria 400 g", "unidad", 450, 24),
    ("96385074", "Gaseosa 500 ml", "unidad", 300, 24),
    ("7750000000014", "Pan francés", "unidad", 30, 24),
    ("2413860000017", "Papa amarilla", "kilo", 350, 3_000),
];
const LECHE: u32 = 1;
const GASEOSA: u32 = 2;
const PAN: u32 = 3;
const PAPA: u32 = 4;
const CARMEN: u32 = 1;
const LUCIA: u32 = 2;

/// Uno del mostrador, como sale en una respuesta.
fn visto(n: u32, stock: i64, version: i64) -> Value {
    let (codigo, nombre, forma, precio, _) = MOSTRADOR[n as usize - 1];
    json!({
        "id": id(n), "codigo": codigo, "nombre": nombre, "se_vende_por": forma, "precio": precio,
        "stock": stock, "contado": true, "version": version, "edicion": 1,
    })
}

/// Pone los cuatro en la base de esa bodega, que existe desde hace 90 días, y a Carmen y a Lucía sin
/// deuda. Queda en la versión 10.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    productos(prueba, bodega).await;
    prueba
        .cliente(bodega, CARMEN, "Sra. Carmen", Some("987654321"))
        .await;
    prueba.cliente(bodega, LUCIA, "Lucía del 302", None).await;
}

async fn productos(prueba: &Prueba, bodega: &str) {
    for (n, (codigo, nombre, forma, precio, hay)) in (1..).zip(MOSTRADOR) {
        prueba
            .producto(bodega, &id(n), codigo, nombre, forma, precio)
            .await;
        prueba
            .mover(bodega, &id(n), "correccion", "conteo", hay)
            .await;
    }
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '90 days' WHERE id = '{bodega}'"
        ))
        .await;
}

async fn con_mostrador(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    sembrar(prueba, BODEGA).await;
    (app, token)
}

fn carmen() -> Value {
    sin_deuda(CARMEN, "Sra. Carmen", Some("987654321"), 9)
}

fn lucia() -> Value {
    sin_deuda(LUCIA, "Lucía del 302", None, 10)
}

/// CO-01, S/ 17.00: 1 leche, 3 gaseosas, «2 soles de papa» (571 g) y 5 panes.
fn co_01(pago: Value) -> Value {
    let lineas = [
        linea(LECHE, 1, 450),
        linea(GASEOSA, 3, 300),
        por_monto(PAPA, 200, 350),
        linea(PAN, 5, 30),
    ];
    venta(&lineas, pago, 1_700)
}

/// S/ 1.00 sin producto, fiado a ese cliente.
fn un_sol(n: u32) -> Value {
    venta(&[otro_monto(100)], fiado(n), 100)
}

fn tarjeta() -> Value {
    json!({ "medio": "tarjeta" })
}

// --- CA-2 ---

/// CO-06 sin su pago: 5 leches y CO-01 a Carmen, que no debía nada. S/ 22.50 y después S/ 39.50.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_06_dos_fiados_a_carmen(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let leches = venta(&[linea(LECHE, 5, 450)], fiado(CARMEN), 2_250);
    assert_eq!(
        vender(&app, &token, 1, leches.clone()).await.json(201),
        json!({
            "id": venta_id(1), "total": 2_250, "productos": [visto(LECHE, 19, 11)],
            "cliente": debe(&carmen(), 2_250, &leches["hora"], 11),
        })
    );
    let hora = leches["hora"].as_i64().unwrap() + 1;
    let segunda = con(co_01(fiado(CARMEN)), "hora", hora);
    let productos = [
        visto(LECHE, 18, 12),
        visto(GASEOSA, 21, 12),
        visto(PAPA, 2_429, 12),
        visto(PAN, 19, 12),
    ];
    let queda = debe(&carmen(), 3_950, &segunda["hora"], 12);
    assert_eq!(
        vender(&app, &token, 2, segunda.clone()).await.json(201),
        json!({ "id": venta_id(2), "total": 1_700, "productos": productos, "cliente": queda })
    );
    assert_eq!(
        prueba.cuentas_de_clientes().await,
        [
            format!("01|fiado|01|2250|11|{CELULAR}"),
            format!("01|fiado|02|1700|12|{CELULAR}"),
        ]
    );
    assert_eq!(
        prueba.ventas().await,
        [
            format!("01|fiado|2250|0|2250|2250|-|{{}}|11|{CELULAR}"),
            format!("02|fiado|1700|0|1700|1700|-|{{}}|12|{CELULAR}"),
        ]
    );
    // A Lucía no se le movió nada, y fiar no se anota en la bitácora: lo dice la venta.
    assert_eq!(prueba.deudas().await, ["01|3950|12|1", "02|0|10|1"]);
    assert_eq!(prueba.anotado(0).await, NADA);

    // Se ve en su cuenta, y cada venta dice a quién, sin su nombre.
    let cuenta = ver_cuenta(&app, &token, CARMEN, None).await.json(200);
    assert_eq!(cuenta["cliente"], queda);
    let suyas: Vec<Value> = cuenta["movimientos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| json!([m["tipo"], m["hora"], m["cambio"], m["venta_id"]]))
        .collect();
    assert_eq!(
        suyas,
        [
            json!(["fiado", segunda["hora"], 1_700, venta_id(2)]),
            json!(["fiado", leches["hora"], 2_250, venta_id(1)]),
        ]
    );
}

/// Un fiado no se redondea, por peso ni en «Otro monto». La misma venta en efectivo, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_ca_02_un_fiado_no_se_redondea(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let papa = [por_peso(PAPA, 677, 350)];
    let fiada = venta(&papa, fiado(LUCIA), 237);
    let fiada = vender(&app, &token, 1, fiada).await.json(201);
    assert_eq!(
        (&fiada["total"], &fiada["cliente"]["deuda"]),
        (&json!(237), &json!(237))
    );
    let pagada = venta(&papa, efectivo(230), 230);
    assert_eq!(
        vender(&app, &token, 2, pagada).await.json(201)["total"],
        230
    );
    // Tres céntimos también se deben; en efectivo serían S/ 0.00.
    let poco = venta(&[otro_monto(3)], fiado(LUCIA), 3);
    let poco = vender(&app, &token, 3, poco).await.json(201);
    assert_eq!(poco["cliente"]["deuda"], 240);
    assert_eq!(
        prueba.ventas().await,
        [
            format!("01|fiado|237|0|237|237|-|{{}}|11|{CELULAR}"),
            format!("02|efectivo|237|7|230|230|230|{{}}|12|{CELULAR}"),
            format!("03|fiado|3|0|3|3|-|{{}}|13|{CELULAR}"),
        ]
    );
}

/// Sin tope: la venta más grande que hay entra, y queda a nombre de quien la fió.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_ca_14_una_suma_enorme_entra_con_su_autor(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, _) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    // Diez de S/ 99 999.99 y S/ 0.09: S/ 999 999.99.
    let mut lineas = vec![otro_monto(9_999_999); 10];
    lineas.push(otro_monto(9));
    let enorme = venta(&lineas, fiado(LUCIA), 99_999_999);
    for (v, deuda) in [(1, 99_999_999), (2, 199_999_998)] {
        let fiada = vender(&app, &vendedor, v, enorme.clone()).await.json(201);
        assert_eq!(fiada["cliente"]["deuda"], deuda);
    }
    lineas.push(otro_monto(1));
    let de_mas = venta(&lineas, fiado(LUCIA), 100_000_000);
    assert_eq!(
        vender(&app, &vendedor, 3, de_mas).await.par(),
        VENTA_INVALIDA
    );
    assert_eq!(
        prueba.cuentas_de_clientes().await,
        [
            format!("02|fiado|01|99999999|11|{VENDEDOR}"),
            format!("02|fiado|02|99999999|12|{VENDEDOR}"),
        ]
    );
}

// --- CA-3 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_repetirla_no_suma(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let original = co_01(fiado(CARMEN));
    let guardada = vender(&app, &dueno, 1, original.clone()).await.json(201);
    let foto = prueba.foto(None).await;
    for (token, reloj) in [(&dueno, 0), (&vendedor, reloj() + DIA)] {
        let otra = con(original.clone(), "reloj", reloj);
        assert_eq!(vender(&app, token, 1, otra).await.json(200), guardada);
        assert_eq!(prueba.foto(None).await, foto);
    }
    // El identificador del cliente, en mayúsculas, es el mismo.
    let mayusculas = json!({ "medio": "fiado", "cliente_id": cliente_id(CARMEN).to_uppercase() });
    let otra = con(original.clone(), "pago", mayusculas);
    assert_eq!(vender(&app, &dueno, 1, otra).await.json(200), guardada);

    // Después de otras cosas, el cliente va como está ahora.
    let sol = un_sol(CARMEN);
    vender(&app, &dueno, 2, sol.clone()).await.json(201);
    let nuevo = datos_de_cliente("Carmen Rojas", None);
    let corregido = corregir_cliente(&app, &dueno, CARMEN, nuevo, 1)
        .await
        .json(200);
    let foto = prueba.foto(None).await;
    let repetida = vender(&app, &dueno, 1, original).await.json(200);
    assert_eq!(repetida["cliente"], corregido);
    assert_eq!(corregido["deuda"], 1_800);
    assert_eq!(repetida["total"], 1_700);
    assert_eq!(prueba.foto(None).await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_ca_04_veinte_a_la_vez_son_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let cuerpo = co_01(fiado(CARMEN));
    let ventas = vec![(token.as_str(), 1, cuerpo.clone()); 20];
    let respuestas = vender_a_la_vez(&prueba, &servidores, ventas).await;
    let mut esperados = vec![200; 19];
    esperados.push(201);
    assert_eq!(estados(&respuestas), esperados);
    let queda = debe(&carmen(), 1_700, &cuerpo["hora"], 11);
    for respuesta in respuestas {
        assert_eq!(respuesta.json(respuesta.estado)["cliente"], queda);
    }
    assert_eq!(
        prueba.cuentas_de_clientes().await,
        [format!("01|fiado|01|1700|11|{CELULAR}")]
    );
}

/// El mismo identificador con otro cliente, exista o no, o con otro medio: 409, y ninguna deuda cambia.
/// Tampoco una pagada se vuelve fiada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_a_nombre_de_otro_da_409(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let a_carmen = co_01(fiado(CARMEN));
    let con_yape = co_01(yape());
    vender(&app, &token, 1, a_carmen.clone()).await.json(201);
    vender(&app, &token, 2, con_yape.clone()).await.json(201);
    let foto = prueba.foto(None).await;
    for (v, original, pago) in [
        (1, &a_carmen, fiado(LUCIA)),
        // El 409 va antes que el 404.
        (1, &a_carmen, fiado(9)),
        (1, &a_carmen, yape()),
        (1, &a_carmen, tarjeta()),
        (1, &a_carmen, efectivo(1_700)),
        (2, &con_yape, fiado(CARMEN)),
        (2, &con_yape, fiado(9)),
    ] {
        let otra = con(original.clone(), "pago", pago.clone());
        let respuesta = vender(&app, &token, v, otra).await;
        assert_eq!(respuesta.par(), VENTA_YA_GUARDADA, "{v} {pago}");
        assert_eq!(prueba.foto(None).await, foto, "{v} {pago}");
    }
    vender(&app, &token, 1, a_carmen).await.json(200);
    assert_eq!(prueba.deudas().await, ["01|1700|11|1", "02|0|10|1"]);
}

/// La misma venta a la vez a nombre de dos: entra una, y la otra lo sabe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_a_dos_personas_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let hora = reloj() - 1_000;
    let ventas = [CARMEN, LUCIA].map(|n| (token.as_str(), 1, con(un_sol(n), "hora", hora)));
    let respuestas = vender_a_la_vez(&prueba, &servidores, ventas.to_vec()).await;
    assert_eq!(estados(&respuestas), [201, 409]);
    let gano = usize::from(respuestas[0].estado == 409);
    assert_eq!(respuestas[1 - gano].par(), VENTA_YA_GUARDADA);
    let esperadas = [["01|100|11|1", "02|0|10|1"], ["01|0|9|1", "02|100|11|1"]];
    assert_eq!(prueba.deudas().await, esperadas[gano]);
}

// --- CA-4 ---

/// Dos celulares le fían 40 ventas distintas a la vez a la misma persona: ni una se pierde, y cada
/// respuesta dice la deuda de ese momento.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cuarenta_a_la_vez_son_cuarenta_soles(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    prueba.fiado(BODEGA, CARMEN, 90, 1_250, reloj() - DIA).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let ventas = (1..=40)
        .map(|v| {
            let token = if v % 2 == 0 { &dueno } else { &vendedor };
            (token.as_str(), v, un_sol(CARMEN))
        })
        .collect();
    let respuestas = vender_a_la_vez(&prueba, &servidores, ventas).await;
    let mut deudas: Vec<i64> = respuestas
        .iter()
        .map(|r| r.json(201)["cliente"]["deuda"].as_i64().unwrap())
        .collect();
    deudas.sort_unstable();
    let esperadas: Vec<i64> = (1..=40).map(|n| 1_250 + 100 * n).collect();
    assert_eq!(deudas, esperadas);
    assert_eq!(prueba.deudas().await, ["01|5250|51|1", "02|0|10|1"]);
    assert_eq!(prueba.cuentas_de_clientes().await.len(), 41);
}

/// La señal se corta en un momento distinto cada vez, y el celular repite: una sola, con su fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cortada_y_repetida_queda_una_sola(_: PgPoolOptions, conexion: PgConnectOptions) {
    const CUANTAS: u32 = 30;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let mut ya_estaban = 0;
    for n in 0..CUANTAS {
        let cuerpo = co_01(fiado(CARMEN));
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
        assert_eq!(
            respuesta.json(respuesta.estado)["cliente"]["deuda"],
            1_700 * i64::from(n + 1)
        );
    }
    assert!(ya_estaban < CUANTAS, "ningún corte llegó a tiempo");
    assert_eq!(prueba.ventas().await.len(), 30);
    assert_eq!(prueba.cuentas_de_clientes().await.len(), 30);
}

/// Si falla cualquiera de sus partes no queda ninguna, y el identificador sigue libre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_entera_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let foto = prueba.foto(None).await;
    // La última es la deuda, que la mueve el libro al agregar la fila.
    for tabla in [
        "ventas",
        "venta_lineas",
        "movimientos_stock",
        "movimientos_cuenta",
        "clientes",
    ] {
        if tabla == "clientes" {
            romper_cambios(&prueba, tabla).await;
        } else {
            romper(&prueba, tabla).await;
        }
        let respuesta = vender(&app, &token, 1, co_01(fiado(CARMEN))).await;
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{tabla}");
        assert_eq!(prueba.foto(None).await, foto, "{tabla}");
        reparar(&prueba, tabla).await;
    }
    // Fiar no escribe en la bitácora: que esté llena no la frena.
    romper(&prueba, "bitacora").await;
    let fiada = vender(&app, &token, 1, co_01(fiado(CARMEN))).await;
    assert_eq!(fiada.json(201)["cliente"]["deuda"], 1_700);
}

// --- CA-5 ---

/// La tabla «Vender fiado» de Lucía: el total es el del servidor, y una de hace dos días que llega hoy
/// entra en su día, suma y sale en su lugar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_una_atrasada_y_una_con_otro_total(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let ya = reloj();
    let a_las = |cuerpo: Value, hora: i64| con(con(cuerpo, "hora", hora), "reloj", ya);
    let papa = [por_peso(PAPA, 677, 350)];
    let (una, otra, antes) = (ya - 60_000, ya - 30_000, ya - 2 * DIA);
    for (v, cuerpo, total, deuda, ultima_vez) in [
        (
            1,
            a_las(venta(&papa, fiado(LUCIA), 237), una),
            237,
            237,
            una,
        ),
        (
            2,
            a_las(venta(&papa, fiado(LUCIA), 230), otra),
            237,
            474,
            otra,
        ),
        (
            3,
            a_las(venta(&[linea(LECHE, 1, 450)], fiado(LUCIA), 450), antes),
            450,
            924,
            otra,
        ),
    ] {
        let fiada = vender(&app, &token, v, cuerpo).await.json(201);
        assert_eq!(fiada["total"], total, "{v}");
        let queda = debe(&lucia(), deuda, &json!(ultima_vez), 10 + i64::from(v));
        assert_eq!(fiada["cliente"], queda, "{v}");
    }
    assert_eq!(
        prueba.ventas().await,
        [
            format!("01|fiado|237|0|237|237|-|{{}}|11|{CELULAR}"),
            format!("02|fiado|237|0|237|230|-|{{total_distinto}}|12|{CELULAR}"),
            format!("03|fiado|450|0|450|450|-|{{}}|13|{CELULAR}"),
        ]
    );
    let cuenta = ver_cuenta(&app, &token, LUCIA, None).await.json(200);
    let suyas: Vec<Value> = cuenta["movimientos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| json!([m["venta_id"], m["cambio"], m["hora"]]))
        .collect();
    assert_eq!(
        suyas,
        [
            json!([venta_id(2), 237, otra]),
            json!([venta_id(1), 237, una]),
            json!([venta_id(3), 450, antes]),
        ]
    );
    // En la lista de su día, y en ninguna otra.
    let dia =
        format!("SELECT (to_timestamp({antes} / 1000.0) AT TIME ZONE 'America/Lima')::date::text");
    let dia = prueba.filas(&dia).await.remove(0);
    let lista = ventas_del_dia(&app, &token, &format!("dia={dia}"))
        .await
        .json(200);
    assert_eq!(
        lista["ventas"],
        json!([{
            "id": venta_id(3), "hora": antes, "primero": "Leche Gloria 400 g", "lineas": 1,
            "medio": "fiado", "total": 450, "anulada": false,
        }])
    );
    assert_eq!(lista["suma"]["vendido"], 450);
}

// --- CA-6 ---

/// Un cliente ajeno y uno que no existe responden igual, y no se guarda nada. Falta un producto: eso va
/// antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_cliente_ajeno_da_404(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba.cliente(OTRA_BODEGA, 5, "Doña Rosa", None).await;
    let foto = prueba.foto(None).await;
    for n in [5, 9] {
        for cuerpo in [
            co_01(fiado(n)),
            un_sol(n),
            con(un_sol(n), "total", 7),
            con(un_sol(n), "hora", reloj() - 2 * DIA),
        ] {
            let respuesta = vender(&app, &token, 1, cuerpo).await;
            assert_eq!(respuesta.par(), CLIENTE_NO_EXISTE, "{n}");
        }
        let sin_producto = venta(&[linea(8, 1, 450)], fiado(n), 450);
        let respuesta = vender(&app, &token, 1, sin_producto).await;
        assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{n}");
        let vacia = venta(&[], fiado(n), 450);
        assert_eq!(vender(&app, &token, 1, vacia).await.par(), VENTA_INVALIDA);
    }
    // Un producto que falta con un cliente que sí está.
    let sin_producto = venta(&[linea(LECHE, 1, 450), linea(8, 1, 1)], fiado(CARMEN), 451);
    let respuesta = vender(&app, &token, 1, sin_producto).await;
    assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE);
    assert_eq!(prueba.foto(None).await, foto);
    // El identificador de la venta sigue libre.
    vender(&app, &token, 1, un_sol(CARMEN)).await.json(201);
}

/// Lo corrigieron entre la venta y su llegada: entra, y trae el nombre de ahora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_corregido_despues_de_vender_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let cuerpo = con(un_sol(CARMEN), "hora", reloj() - 3_600_000);
    // Cambia en la base, como lo dejaría la ruta del dueño.
    prueba
        .sql(&format!(
            "UPDATE bodegas SET version = 11;
             UPDATE clientes SET nombre = 'Carmen Rojas', celular = NULL, version = 11, edicion = 2
              WHERE id = '{}'",
            cliente_id(CARMEN)
        ))
        .await;
    let ahora = con(sin_deuda(CARMEN, "Carmen Rojas", None, 11), "edicion", 2);
    let fiada = vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    assert_eq!(fiada["cliente"], debe(&ahora, 100, &cuerpo["hora"], 12));
    assert_eq!(
        prueba.ventas().await,
        [format!("01|fiado|100|0|100|100|-|{{}}|12|{CELULAR}")]
    );
}

// --- CA-11 ---

/// Los descuadres que trae fiar, sembrados uno por uno: cada uno hace fallar la comprobación que corre
/// al terminar cada prueba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cada_descuadre_nuevo_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion.clone());
    let (app, token) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let hora = reloj() - DIA;
    for (n, v, total) in [(CARMEN, 1, 1_250), (CARMEN, 2, 1_700), (LUCIA, 3, 500)] {
        prueba.fiado(BODEGA, n, v, total, hora + i64::from(v)).await;
    }
    prueba.cliente(BODEGA, 3, "Don Julio", None).await;
    let con_yape = venta(&[otro_monto(300)], yape(), 300);
    vender(&app, &token, 4, con_yape).await.json(201);

    // Deja la deuda y la última vez como dice el libro: así solo falla lo que se cambió en él.
    let cuadrar = "UPDATE clientes c SET (deuda, ultima_vez) =
                       (SELECT coalesce(sum(cambio), 0), max(hora) FROM movimientos_cuenta m
                         WHERE m.cliente_id = c.id)";
    let del_libro = |que: &str| {
        let venta = venta_id(2);
        format!("UPDATE movimientos_cuenta SET {que} WHERE venta_id = '{venta}'; {cuadrar}")
    };
    let de_cliente = |que: &str, n: u32| {
        let cliente = cliente_id(n);
        format!("UPDATE clientes SET {que} WHERE id = '{cliente}'")
    };
    let casos = [
        (
            de_cliente("deuda = deuda + 1", CARMEN),
            "cliente 01: debe 2951 y su libro suma 2950",
        ),
        (
            de_cliente("deuda = -1", 3),
            "cliente 03: debe -1 y su libro suma 0",
        ),
        (
            de_cliente("ultima_vez = ultima_vez - interval '1 ms'", CARMEN),
            "cliente 01: su última vez no es la de su libro",
        ),
        (
            de_cliente("ultima_vez = NULL", LUCIA),
            "cliente 02: su última vez no es la de su libro",
        ),
        (
            de_cliente("ultima_vez = now()", 3),
            "cliente 03: su última vez no es la de su libro",
        ),
        (
            format!(
                "DELETE FROM movimientos_cuenta WHERE venta_id = '{}'; {cuadrar}",
                venta_id(2)
            ),
            "venta 02: es fiado y tiene 0 filas en la cuenta",
        ),
        // Pasa por el disparador, que suma los S/ 3.00.
        (
            format!(
                "INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, venta_id, cambio, hora,
                                                 version, usuario_id)
                 SELECT bodega_id, '{}', 'fiado', id, total, hora, version, usuario_id FROM ventas
                  WHERE id = '{}'",
                cliente_id(CARMEN),
                venta_id(4)
            ),
            "venta 04: es yape_plin y tiene 1 filas en la cuenta",
        ),
        (
            del_libro(&format!("cliente_id = '{}'", cliente_id(LUCIA))),
            "venta 02: su fila en la cuenta no es igual en cliente",
        ),
        (
            del_libro("cambio = 1701"),
            "venta 02: su fila en la cuenta no es igual en total",
        ),
        (
            del_libro("hora = hora + interval '1 ms'"),
            "venta 02: su fila en la cuenta no es igual en hora",
        ),
        (
            del_libro("version = version + 1"),
            "venta 02: su fila en la cuenta no es igual en versión",
        ),
        (
            del_libro("usuario_id = (SELECT id FROM usuarios WHERE rol = 'vendedor')"),
            "venta 02: su fila en la cuenta no es igual en persona",
        ),
        (
            format!(
                "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                          version)
                 SELECT bodega_id, id, usuario_id, dispositivo, now(), 90 FROM ventas
                  WHERE id = '{}'",
                venta_id(2)
            ),
            "venta 02: es un fiado y está anulada",
        ),
    ];
    for tabla in ["clientes", "movimientos_cuenta"] {
        prueba
            .sql(&format!(
                "CREATE TABLE antes_{tabla} AS SELECT * FROM {tabla}"
            ))
            .await;
    }
    let regreso = "
        DELETE FROM anulaciones;
        DELETE FROM movimientos_cuenta;
        ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda;
        INSERT INTO movimientos_cuenta SELECT * FROM antes_movimientos_cuenta;
        ALTER TABLE movimientos_cuenta ENABLE TRIGGER mover_deuda;
        UPDATE clientes c SET (deuda, ultima_vez, version) = (a.deuda, a.ultima_vez, a.version)
          FROM antes_clientes a WHERE a.id = c.id;";
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    for (cambio, dice) in casos {
        assert_eq!(soltar(), None, "antes de: {cambio}");
        prueba.sql(&cambio).await;
        let fallo = soltar().unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(fallo.contains("las deudas no cuadran"), "{cambio}: {fallo}");
        // Solo esa: las comillas cierran la única fila.
        assert!(
            fallo.contains(&format!("[\"{dice}\"]")),
            "{cambio}: {fallo}"
        );
        prueba.sql(regreso).await;
    }
    assert_eq!(soltar(), None);
}

// --- CA-12 ---

/// Lo que se ve de un fiado puesto en la base: el medio y a quién, y nunca su nombre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_fiado_se_ve_como_fiado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let hora = reloj() - 60_000;
    prueba.fiado(BODEGA, CARMEN, 1, 237, hora).await;
    let vista = ver_venta(&app, &token, 1).await;
    assert_eq!(
        vista.json(200),
        json!({
            "id": venta_id(1), "hora": hora, "lineas": [{ "modo": "otro", "importe": 237 }],
            "pago": { "medio": "fiado", "cliente_id": cliente_id(CARMEN) },
            "monto_exacto": 237, "redondeo": 0, "total": 237, "anulada": null,
        })
    );
    let lista = "SELECT (to_timestamp(hora) AT TIME ZONE 'America/Lima')::date::text
                   FROM (SELECT extract(epoch FROM hora) AS hora FROM ventas) v";
    let dia = prueba.filas(lista).await.remove(0);
    let lista = ventas_del_dia(&app, &token, &format!("dia={dia}")).await;
    assert_eq!(lista.json(200)["ventas"][0]["medio"], "fiado");
    for respuesta in [&vista, &lista] {
        assert!(!respuesta.texto.contains("Carmen"), "{}", respuesta.texto);
        assert!(!respuesta.texto.contains("987654321"));
    }
}

/// Anular un fiado que ya está en la base: 409, lo pida quien lo pida, y nada cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_fiado_no_se_anula(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    prueba.fiado(BODEGA, CARMEN, 1, 1_250, reloj() - DIA).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba.cliente(OTRA_BODEGA, 5, "Doña Rosa", None).await;
    prueba.fiado(OTRA_BODEGA, 5, 50, 700, reloj() - DIA).await;
    let foto = prueba.foto(None).await;
    for token in [&dueno, &vendedor, &dueno] {
        let respuesta = anular(&app, token, 1).await;
        assert_eq!(respuesta.par(), FIADO_NO_SE_ANULA);
        assert_eq!(prueba.foto(None).await, foto);
    }
    // El 400 va antes, y un fiado ajeno es como si no existiera.
    let mal = json!({ "hora": -1 });
    let respuesta = poner(&app, &dueno, &ruta_anulacion(1), mal).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    for v in [50, 9] {
        assert_eq!(anular(&app, &dueno, v).await.par(), VENTA_NO_EXISTE, "{v}");
    }
    assert_eq!(prueba.foto(None).await, foto);
    assert_eq!(
        ver_venta(&app, &dueno, 1).await.json(200)["anulada"],
        Value::Null
    );
}

/// Con productos y por la ruta: no vuelve ninguno. Una pagada, igual por lo demás, se sigue anulando.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_una_pagada_se_sigue_anulando(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    vender(&app, &token, 1, co_01(yape())).await.json(201);
    vender(&app, &token, 2, co_01(fiado(CARMEN)))
        .await
        .json(201);
    let foto = prueba.foto(None).await;
    assert_eq!(anular(&app, &token, 2).await.par(), FIADO_NO_SE_ANULA);
    assert_eq!(prueba.foto(None).await, foto);
    let anulada = anular(&app, &token, 1).await.json(201);
    let vuelven = [
        visto(LECHE, 23, 13),
        visto(GASEOSA, 21, 13),
        visto(PAPA, 2_429, 13),
        visto(PAN, 19, 13),
    ];
    assert_eq!(anulada["productos"], json!(vuelven));
    assert_eq!(anulada["venta"]["pago"], yape());
    // Y repetirla desde el mismo celular, igual que antes.
    let repetida = anular(&app, &token, 1).await.json(200);
    assert_eq!(repetida, anulada);
    assert_eq!(prueba.deudas().await, ["01|1700|12|1", "02|0|10|1"]);
}

// --- CA-14 ---

/// Una venta que no es fiada responde letra por letra lo de la 009: sin `cliente`, ni vacío.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_lo_que_no_es_fiado_responde_igual(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    for (v, pago) in (1..).zip([efectivo(500), yape(), tarjeta()]) {
        let cuerpo = venta(&[linea(LECHE, 1, 450)], pago, 450);
        let espera = format!(
            r#"{{"id":"{}","total":450,"productos":[{{"id":"{}","codigo":"7751271021975","nombre":"Leche Gloria 400 g","se_vende_por":"unidad","precio":450,"stock":{},"contado":true,"version":{},"edicion":1}}]}}"#,
            venta_id(v),
            id(LECHE),
            24 - v,
            10 + v
        );
        for estado in [201, 200] {
            let respuesta = vender(&app, &token, v, cuerpo.clone()).await;
            assert_eq!(respuesta.par(), (estado, espera.as_str()));
        }
    }
    let suelta = venta(&[otro_monto(150)], yape(), 150);
    let suelta = vender(&app, &token, 9, suelta).await;
    let espera = format!(r#"{{"id":"{}","total":150,"productos":[]}}"#, venta_id(9));
    assert_eq!(suelta.par(), (201, espera.as_str()));
}

/// Sin lo único que pone la base al azar: el identificador de cada movimiento.
fn sin_azar(respuesta: &Respuesta) -> String {
    let cuerpo: Value = serde_json::from_str(&respuesta.texto).unwrap();
    let mut texto = respuesta.texto.clone();
    for movimiento in cuerpo["movimientos"].as_array().into_iter().flatten() {
        texto = texto.replace(movimiento["id"].as_str().unwrap(), "azar");
    }
    texto
}

/// Dos bodegas iguales, salvo que en una hay costos. El vendedor y el dueño de cada una hacen lo mismo
/// y leen lo mismo, letra por letra, también en los errores.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_nada_delata_que_hay_costos(_: PgPoolOptions, conexion: PgConnectOptions) {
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
    // La leche se vende perdiendo dinero, y la papa va por kilo.
    prueba.costo(BODEGA, &id(LECHE), 7_319, 1).await;
    prueba.costo(BODEGA, &id(PAPA), 250, 1_000).await;
    let lee = |ruta: String| ("GET", ruta, None);
    let cuenta = |n: u32| format!("{}/cuenta", ruta_cliente(n));
    let julio = datos_de_cliente("Don Julio", None);
    // Un segundo antes que la otra: con la misma hora, el orden lo daría el azar.
    let rara = venta(&[linea(LECHE, 2, 50)], fiado(CARMEN), 5);
    let rara = con(rara, "hora", reloj() - 2_000);
    let mut vistos = Vec::new();
    for (metodo, ruta, cuerpo) in [
        ("PUT", ruta_cliente(3), Some(julio.clone())),
        (
            "PUT",
            ruta_cliente(3),
            Some(con(julio.clone(), "nombre", "Ana")),
        ),
        ("PUT", ruta_cliente(4), Some(con(julio, "nombre", ""))),
        ("PUT", ruta_venta(1), Some(co_01(fiado(CARMEN)))),
        ("PUT", ruta_venta(2), Some(rara.clone())),
        ("PUT", ruta_venta(2), Some(con(rara, "pago", fiado(LUCIA)))),
        ("PUT", ruta_venta(3), Some(co_01(fiado(9)))),
        ("PUT", ruta_venta(3), Some(venta(&[], fiado(CARMEN), 0))),
        lee("/v1/clientes".to_owned()),
        lee("/v1/clientes?desde=10&orden=costo".to_owned()),
        lee("/v1/clientes?desde=costo".to_owned()),
        lee(cuenta(CARMEN)),
        lee(format!("{}?orden=ganancia", cuenta(CARMEN))),
        lee(cuenta(LUCIA)),
        lee(cuenta(9)),
        lee(format!("{}?despues_de={}", cuenta(CARMEN), id(9))),
        lee(ruta_venta(1)),
        lee(ruta_venta(2)),
        ("PUT", ruta_anulacion(1), Some(json!({ "hora": 0 }))),
    ] {
        let mut textos = Vec::new();
        for suyos in &tokens {
            let mut leido = Vec::new();
            for token in suyos {
                let respuesta = pedir(&app, metodo, &ruta, Some(token), cuerpo.clone()).await;
                vistos.push(respuesta.estado);
                leido.push(sin_azar(&respuesta));
            }
            assert_eq!(leido[0], leido[1], "{metodo} {ruta}");
            textos.push(leido.remove(0));
        }
        assert_eq!(textos[0], textos[1], "{metodo} {ruta}");
        for palabra in [
            "costo", "7319", "ganancia", "marcas", "distint", "usuario", "vendedor", "dueno",
        ] {
            assert!(!textos[0].contains(palabra), "{palabra}: {}", textos[0]);
        }
    }
    vistos.sort_unstable();
    vistos.dedup();
    assert_eq!(vistos, [200, 201, 400, 404, 409, 422]);
    let quienes = "SELECT DISTINCT u.rol FROM movimientos_cuenta m
                     JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id";
    assert_eq!(
        prueba.filas(quienes).await,
        ["vendedor"],
        "es de quien la envió primero"
    );
}

// --- CA-15 ---

/// La base se queda trabada: 503 en 3 segundos en las cuatro rutas y al fiar, y nada queda a medias.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_si_la_base_no_responde(_: PgPoolOptions, conexion: PgConnectOptions) {
    const TRES_SEGUNDOS: Duration = Duration::from_secs(3);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let foto = prueba.foto(None).await;
    let julio = datos_de_cliente("Don Julio", None);
    let pedidos = [
        ("PUT", ruta_venta(1), Some(co_01(fiado(CARMEN)))),
        ("PUT", ruta_cliente(3), Some(julio.clone())),
        (
            "PUT",
            ruta_cliente_dueno(CARMEN),
            Some(con(julio, "edicion", 1)),
        ),
        ("GET", "/v1/clientes".to_owned(), None),
        ("GET", format!("{}/cuenta", ruta_cliente(CARMEN)), None),
    ];
    // Con la bodega tomada, lo que escribe; con la tabla trabada, todo.
    for (candado, cuantos) in [
        ("SELECT id FROM bodegas FOR UPDATE", 3),
        ("LOCK TABLE clientes IN ACCESS EXCLUSIVE MODE", 5),
    ] {
        let mut fuera = desde_fuera(&prueba).await;
        sqlx::raw_sql(candado).execute(&mut *fuera).await.unwrap();
        // Cada uno en su servidor: así ninguno hace fila detrás de otro.
        let juntos: Vec<_> = pedidos[..cuantos]
            .iter()
            .cloned()
            .map(|(metodo, ruta, cuerpo)| {
                let (app, token) = (prueba.servidor(CLAVE), token.clone());
                tokio::spawn(async move {
                    let inicio = Instant::now();
                    let respuesta = pedir(&app, metodo, &ruta, Some(&token), cuerpo).await;
                    (ruta, respuesta, inicio.elapsed())
                })
            })
            .collect();
        for uno in juntos {
            let (ruta, respuesta, tardo) = uno.await.unwrap();
            assert_eq!(respuesta.par(), NO_DISPONIBLE, "{ruta}, {candado}");
            assert!(tardo <= TRES_SEGUNDOS, "{ruta} tardó {tardo:?}");
        }
        fuera.rollback().await.unwrap();
        assert_eq!(prueba.foto(None).await, foto, "{candado}");
    }
    // Al volver, sirve.
    for (metodo, ruta, cuerpo) in pedidos {
        let respuesta = pedir(&app, metodo, &ruta, Some(&token), cuerpo).await;
        assert!(respuesta.estado < 300, "{ruta}: {}", respuesta.texto);
    }
}

/// Una base de la 009 con ventas de los tres medios, una anulada: migrarla no cambia ninguna fila, sus
/// ventas se ven y se reconocen igual, y enseguida se fía. Borrar una bodega se lleva a sus clientes.
#[sqlx::test(migrations = false)]
async fn ca_15_migrar_una_base_de_la_009(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(8, &prueba.admin).await.unwrap();
    let viejas = [
        co_01(efectivo(2_000)),
        co_01(yape()),
        venta(&[por_peso(PAPA, 677, 350)], tarjeta(), 237),
    ];
    // Como las guardó la 009: el servidor de ahora ya no vende en esa base.
    let de_co_01 = [
        (Some(1), 450, None),
        (Some(3), 900, None),
        (Some(571), 200, None),
        (Some(5), 150, None),
    ];
    let quedaron = [
        ([1_700, 0], de_co_01.as_slice()),
        ([1_700, 0], &de_co_01),
        ([237, 0], &[(Some(677), 237, None)]),
    ];
    let mut tokens = Vec::new();
    for (n, bodega, celular) in [(1, BODEGA, CELULAR), (2, OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
        let token = prueba.sesion(celular, DISPOSITIVO, n).await;
        productos(&prueba, bodega).await;
        for (v, (cuerpo, (cobro, lineas))) in (1..).zip(viejas.iter().zip(quedaron)) {
            let vieja = VentaVieja {
                id: venta_id(v),
                rol: "dueno",
                cuerpo,
                cobro,
                lineas,
                marcas: "{}",
            };
            vender_a_mano(&prueba.admin, bodega, vieja).await;
        }
        // La segunda, anulada.
        prueba
            .sql(&format!(
                "UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}';
                 INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                          version)
                 SELECT v.bodega_id, v.id, v.usuario_id, v.dispositivo, now(), b.version
                   FROM ventas v JOIN bodegas b ON b.id = v.bodega_id
                  WHERE b.id = '{bodega}' AND v.id = '{venta}';
                 INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, por_kilo, cambio,
                                                version, usuario_id, anula)
                 SELECT m.bodega_id, m.producto_id, 'anulacion', m.por_kilo, -m.cambio, a.version,
                        a.usuario_id, m.id
                   FROM anulaciones a
                   JOIN venta_lineas l ON l.bodega_id = a.bodega_id AND l.venta_id = a.venta_id
                   JOIN movimientos_stock m ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
                  WHERE a.bodega_id = '{bodega}'",
                venta = venta_id(2)
            ))
            .await;
        tokens.push(token);
    }
    let antes = prueba.foto(None).await;
    let de_ventas = antes.iter().filter(|f| f.starts_with("venta")).count();
    assert_eq!(de_ventas, 2 * (3 + 9));

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    let antes = con_la_columna_de_la_010(antes);
    assert_eq!(prueba.foto(None).await, antes);
    let app = prueba.servidor(CLAVE);
    for token in &tokens {
        for (v, cuerpo) in (1..).zip(&viejas) {
            let repetida = vender(&app, token, v, cuerpo.clone()).await.json(200);
            assert_eq!(repetida.as_object().unwrap().len(), 3, "sin cliente");
            let vista = ver_venta(&app, token, v).await.json(200);
            assert_eq!(vista["pago"], cuerpo["pago"]);
            assert_eq!(vista["anulada"].is_null(), v != 2);
        }
        // Repetir la anulación desde el mismo celular, también.
        anular(&app, token, 2).await.json(200);
        assert_eq!(
            listar_clientes(&app, token, 0).await.json(200)["clientes"],
            json!([])
        );
    }
    assert_eq!(prueba.foto(None).await, antes);
    for token in &tokens {
        let nueva = datos_de_cliente("Sra. Carmen", None);
        let creada = crear_cliente(&app, token, CARMEN, nueva).await.json(201);
        // 8 del mostrador, 3 ventas y una anulación.
        assert_eq!(creada, sin_deuda(CARMEN, "Sra. Carmen", None, 13));
        let fiada = vender(&app, token, 4, co_01(fiado(CARMEN))).await.json(201);
        assert_eq!(fiada["cliente"]["deuda"], 1_700);
        assert_eq!(fiada["productos"][0], visto(LECHE, 22, 14));
        anular(&app, token, 1).await.json(201);
    }

    let ajena = prueba.foto(Some(OTRA_BODEGA)).await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{BODEGA}'"))
        .await;
    assert_eq!(prueba.foto(Some(BODEGA)).await, NADA);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, ajena);
}

/// Con 5 000 clientes y 200 000 movimientos, 195 001 de ellos de una sola persona, toda página, crear,
/// corregir y fiar tardan medio segundo o menos. Se siembra con el disparador apagado: encendido
/// cambiaría 195 001 veces la misma fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_15_cinco_mil_clientes_y_doscientos_mil_fiados(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const MEDIO_SEGUNDO: Duration = Duration::from_millis(500);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    productos(&prueba, BODEGA).await;
    // Los clientes son del 1 al 5 000. Los fiados, del 1 al 200 000 y uno por minuto: los primeros
    // 195 001 son del 1, y después va uno de cada uno de los demás.
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '1100 days', version = 200000;
             INSERT INTO clientes (bodega_id, id, nombre, celular, version)
             SELECT '{BODEGA}', ('c11e27e0-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    rpad('Cliente inventado ' || n, 40, 'ñ'), (900000000 + n)::text,
                    195000 + n
               FROM generate_series(1, 5000) n;
             INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, cliente_id, monto_exacto, redondeo,
                  total, total_declarado, hora_celular, reloj_celular, hora, marcas, version)
             SELECT '{BODEGA}', ('7e47a000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid, u.id,
                    '{DISPOSITIVO}', 'fiado',
                    ('c11e27e0-0000-4000-8000-'
                     || lpad(greatest(1, n - 195000)::text, 12, '0'))::uuid,
                    100, 0, 100, 100, h.hora, h.hora, h.hora, '{{}}', n
               FROM usuarios u, generate_series(1, 200000) n,
                    LATERAL (SELECT date_trunc('minute', now())
                                    - (200001 - n) * interval '1 minute' AS hora) h;
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', 100 FROM ventas;
             ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda;
             INSERT INTO movimientos_cuenta
                 (bodega_id, id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)
             SELECT bodega_id, ('c0e27a00' || substr(id::text, 9))::uuid, cliente_id, 'fiado', id,
                    total, hora, version, usuario_id
               FROM ventas;
             ALTER TABLE movimientos_cuenta ENABLE TRIGGER mover_deuda;
             UPDATE clientes c SET (deuda, ultima_vez) = (l.suma, l.ultima)
               FROM (SELECT cliente_id, sum(cambio) AS suma, max(hora) AS ultima
                       FROM movimientos_cuenta GROUP BY cliente_id) l
              WHERE l.cliente_id = c.id"
        ))
        .await;
    let cuantos = "SELECT concat_ws('|', (SELECT count(*) FROM clientes),
                                         (SELECT count(*) FROM movimientos_cuenta),
                                         (SELECT max(deuda) FROM clientes))";
    assert_eq!(prueba.filas(cuantos).await, ["5000|200000|19500100"]);
    // En producción la base saca sus cuentas sola cada tanto.
    prueba.sql("ANALYZE").await;

    let mut peor = (Duration::ZERO, String::new());
    let mut medida = async |metodo: &str, ruta: String, cuerpo: Option<Value>| {
        let inicio = Instant::now();
        let respuesta = pedir(&app, metodo, &ruta, Some(&token), cuerpo).await;
        let tardo = inicio.elapsed();
        if tardo > peor.0 {
            peor = (tardo, format!("{metodo} {ruta}"));
        }
        assert!(respuesta.estado < 300, "{ruta}: {}", respuesta.texto);
        respuesta.json(respuesta.estado)
    };
    // La lista entera, como la baja un celular nuevo.
    let (mut desde, mut bajados) = (0, 0);
    loop {
        let pagina = medida("GET", format!("/v1/clientes?desde={desde}"), None).await;
        let clientes = pagina["clientes"].as_array().unwrap();
        bajados += clientes.len();
        if let Some(ultimo) = clientes.last() {
            desde = ultimo["version"].as_i64().unwrap();
        }
        if pagina["hay_mas"] == false {
            break;
        }
    }
    assert_eq!(bajados, 5_000);
    // La cuenta larga desde el principio, en medio y al final; y las cortas.
    let cuenta = |n: u32, despues_de: Option<u32>| {
        let sigue = despues_de.map(|v| format!("?despues_de={}", movimiento_id(v)));
        format!("{}/cuenta{}", ruta_cliente(n), sigue.unwrap_or_default())
    };
    for (n, despues_de, hay, primera) in [
        (1, None, 50, 195_001),
        (1, Some(195_001), 50, 195_000),
        (1, Some(100_000), 50, 99_999),
        (1, Some(51), 50, 50),
        (1, Some(21), 20, 20),
        (2, None, 1, 195_002),
        (5_000, None, 1, 200_000),
    ] {
        let pagina = medida("GET", cuenta(n, despues_de), None).await;
        let movimientos = pagina["movimientos"].as_array().unwrap();
        assert_eq!(movimientos.len(), hay, "{n} {despues_de:?}");
        assert_eq!(movimientos[0]["venta_id"], venta_id(primera));
        assert_eq!(pagina["hay_mas"], hay == 50 && despues_de != Some(51));
    }
    // Fiar a quien más debe y a quien debe poco, repetirlo, crear y corregir.
    for (v, n, deuda) in [(300_001, 1, 19_501_800), (300_002, 5_000, 1_800)] {
        let cuerpo = co_01(fiado(n));
        for _ in 0..2 {
            let fiada = medida("PUT", ruta_venta(v), Some(cuerpo.clone())).await;
            assert_eq!(fiada["cliente"]["deuda"], deuda);
        }
    }
    let nuevo = datos_de_cliente("Don Julio", None);
    medida("PUT", ruta_cliente(5_001), Some(nuevo.clone())).await;
    let corregido = con(nuevo, "edicion", 1);
    medida("PUT", ruta_cliente_dueno(1), Some(corregido)).await;
    let (tardo, cual) = peor;
    assert!(tardo <= MEDIO_SEGUNDO, "{cual} tardó {tardo:?}");
}
