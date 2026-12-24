//! Lo que no cumple el contrato de pagar y de anular un pago (spec 011, CA-7; `contrato/valores.md`).
//! Corre sin base: el 400 va antes que mirar la sesión, y el 401, antes que el 422 y que el 403. Los
//! tamaños del cuerpo están en `cuerpos.rs`, y lo que dice cada respuesta, en `clientes.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::*;
use serde_json::{Value, json};

/// Lo que no es un identificador. Un nombre o un celular en la dirección tampoco.
const NO_SON_IDENTIFICADORES: [&str; 6] = [
    "987654321",
    "%20",
    "Sra.%20Carmen",
    "9a60a000-0000-4000-8000-00000000000",
    "9a60a000-0000-4000-8000-0000000000001",
    "9a60a000-0000-4000-8000-00000000000g",
];

#[tokio::test]
async fn ca_07_un_pago_que_no_se_entiende_da_400() {
    let app = sin_base();
    let bien = datos_de_pago(1_000, "efectivo");
    let mut casos = vec![
        json!({}),
        json!({ "monto": 1_000 }),
        json!({ "medio": "efectivo" }),
    ];
    // Con decimales, también si es un entero; en texto, y más de lo que cabe.
    for monto in [
        json!(8.5),
        json!(1_000.0),
        json!("1000"),
        json!("S/ 10.00"),
        json!(true),
        json!([1_000]),
        Value::Null,
        json!(9_223_372_036_854_775_808_u64),
    ] {
        casos.push(con(bien.clone(), "monto", monto));
    }
    // Nadie paga fiando, y un medio se escribe de una sola forma.
    for medio in [
        json!("fiado"),
        json!("yape"),
        json!("plin"),
        json!("Efectivo"),
        json!("EFECTIVO"),
        json!("efectivo "),
        json!(""),
        json!(1),
        json!({ "medio": "efectivo" }),
        Value::Null,
    ] {
        casos.push(con(bien.clone(), "medio", medio));
    }
    // Un campo de más, también vacío. Nadie dice la hora, el redondeo ni quién cobró.
    for (campo, valor) in [
        ("redondeo", json!(7)),
        ("redondeo", Value::Null),
        ("hora", json!(reloj())),
        ("deuda", json!(1_000)),
        ("paga_con", json!(2_000)),
        ("cliente_id", json!(cliente_id(1))),
        ("bodega_id", json!(BODEGA)),
        ("usuario_id", json!(id(1))),
        ("nota", json!("a cuenta")),
        ("Monto", json!(1_000)),
    ] {
        casos.push(con(bien.clone(), campo, valor));
    }
    for cuerpo in casos {
        let respuesta = pedir(&app, "PUT", &ruta_pago(1, 1), None, Some(cuerpo.clone())).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    let respuesta = pedir(&app, "PUT", &ruta_pago(1, 1), None, None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "sin cuerpo");
}

#[tokio::test]
async fn ca_07_anular_un_pago_con_algo_en_el_cuerpo_da_400() {
    let app = sin_base();
    for cuerpo in [
        json!({ "hora": reloj() }),
        json!({ "motivo": null }),
        json!({ "monto": 850 }),
        json!({ "bodega_id": BODEGA }),
    ] {
        let respuesta = pedir(
            &app,
            "PUT",
            &ruta_anular_pago(1),
            None,
            Some(cuerpo.clone()),
        )
        .await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    let respuesta = pedir(&app, "PUT", &ruta_anular_pago(1), None, None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "sin cuerpo");
}

#[tokio::test]
async fn ca_07_una_direccion_que_no_se_entiende_da_400() {
    let app = sin_base();
    let pago = || datos_de_pago(1_000, "yape_plin");
    for id in NO_SON_IDENTIFICADORES {
        for (ruta, cuerpo) in [
            (format!("/v1/clientes/{id}/pagos/{}", pago_id(1)), pago()),
            (format!("{}/pagos/{id}", ruta_cliente(1)), pago()),
            (format!("/v1/dueno/pagos/{id}/anulacion"), json!({})),
        ] {
            let respuesta = pedir(&app, "PUT", &ruta, None, Some(cuerpo)).await;
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{ruta}");
        }
    }
}

/// Lo que sí se entiende pasa a la siguiente revisión: sin sesión es 401, no 422.
#[tokio::test]
async fn ca_07_lo_que_se_entiende_pide_la_sesion() {
    let app = sin_base();
    let mut pedidos = vec![(ruta_anular_pago(1), json!({}))];
    for monto in [i64::MIN, -10, 0, 1, 857, 1_000, i64::MAX] {
        for medio in ["efectivo", "yape_plin", "tarjeta"] {
            pedidos.push((ruta_pago(1, 1), datos_de_pago(monto, medio)));
        }
    }
    for (ruta, cuerpo) in pedidos {
        let respuesta = pedir(&app, "PUT", &ruta, None, Some(cuerpo.clone())).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "{ruta} {cuerpo}");
    }
}
