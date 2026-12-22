//! Lo que no cumple el contrato de vender (spec 006, CA-6; `contrato/valores.md`, «Errores
//! nuevos»). Corre sin base: el 400 va antes que mirar la sesión, y el 401 antes que los topes. Los
//! tamaños del cuerpo están en `cuerpos.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::*;
use serde_json::{Value, json};

const ULTIMO_MILISEGUNDO: i64 = 253_402_300_799_999;

fn sin(cuerpo: &Value, campo: &str) -> Value {
    let mut cuerpo = cuerpo.clone();
    cuerpo.as_object_mut().unwrap().remove(campo).unwrap();
    cuerpo
}

/// Una venta que además está fuera de todo tope: el 400 va antes que el 422 y que el 401.
fn mala() -> Value {
    venta(&[linea(8, 0, 0)], efectivo(0), 0)
}

#[tokio::test]
async fn ca_06_lo_que_no_se_entiende_da_400() {
    let app = sin_base();
    let base = mala();
    let con_linea = |linea: Value| con(mala(), "lineas", json!([linea]));
    let con_pago = |pago: Value| con(mala(), "pago", pago);
    let una = linea(8, 0, 0);
    let mut casos = Vec::new();

    // Un dato de más: en la venta, en una línea o en el pago. Ninguno se pasa por alto.
    for (campo, valor) in [
        ("costo", json!(380)),
        ("marcas", json!([])),
        ("bodega_id", json!(BODEGA)),
        ("id", json!(venta_id(1))),
        ("nota", Value::Null),
    ] {
        casos.push(con(base.clone(), campo, valor.clone()));
        casos.push(con_linea(con(una.clone(), campo, valor.clone())));
        for pago in [efectivo(0), yape(), json!({ "medio": "tarjeta" })] {
            casos.push(con_pago(con(pago, campo, valor.clone())));
        }
    }
    casos.push(con_linea(con(una.clone(), "importe", 450)));
    // Uno que falta.
    for campo in ["lineas", "pago", "total", "hora", "reloj"] {
        casos.push(sin(&base, campo));
        casos.push(con(base.clone(), campo, Value::Null));
    }
    for campo in ["modo", "producto_id", "cantidad", "precio"] {
        casos.push(con_linea(sin(&una, campo)));
        casos.push(con_linea(con(una.clone(), campo, Value::Null)));
    }
    // Una sola línea mala entre buenas.
    let entre_buenas = json!([linea(1, 1, 450), sin(&una, "precio"), linea(2, 1, 300)]);
    casos.push(con(base.clone(), "lineas", entre_buenas));
    // El medio y el modo.
    for pago in [
        json!({ "medio": "fiado" }),
        json!({ "medio": "Efectivo", "paga_con": 0 }),
        json!({ "medio": "yape" }),
        json!({ "medio": "" }),
        json!({ "medio": null }),
        json!({ "paga_con": 2000 }),
        json!({ "medio": "efectivo" }),
        json!({ "medio": "efectivo", "paga_con": null }),
        json!({ "medio": "yape_plin", "paga_con": 1500 }),
        json!({ "medio": "yape_plin", "paga_con": null }),
        json!({ "medio": "tarjeta", "paga_con": 1500 }),
        json!("efectivo"),
        json!({}),
    ] {
        casos.push(con_pago(pago));
    }
    for modo in ["peso", "monto", "otro", "kilo", ""] {
        casos.push(con_linea(con(una.clone(), "modo", modo)));
    }
    casos.push(con_linea(con(una.clone(), "producto_id", "7751271021975")));
    casos.push(con(base.clone(), "lineas", una.clone()));
    // Lo que no es un entero.
    let enorme = json!(9_223_372_036_854_775_808_u64);
    for raro in [json!(2.5), json!(5.0), json!("5"), json!(true), enorme] {
        for campo in ["total", "hora", "reloj"] {
            casos.push(con(base.clone(), campo, raro.clone()));
        }
        for campo in ["cantidad", "precio"] {
            casos.push(con_linea(con(una.clone(), campo, raro.clone())));
        }
        casos.push(con_pago(json!({ "medio": "efectivo", "paga_con": raro })));
    }
    // Las horas que el contrato no admite.
    for campo in ["hora", "reloj"] {
        for fuera in [-1, i64::MIN, ULTIMO_MILISEGUNDO + 1, i64::MAX] {
            casos.push(con(base.clone(), campo, fuera));
        }
    }

    assert!(casos.len() > 90, "solo hay {}", casos.len());
    for cuerpo in casos {
        let respuesta = pedir(&app, "PUT", &ruta_venta(1), None, Some(cuerpo.clone())).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    for id in [
        "7751271021975",
        "%20",
        "7e47a000-0000-4000-8000-00000000000",
    ] {
        let ruta = format!("/v1/ventas/{id}");
        let respuesta = pedir(&app, "PUT", &ruta, None, Some(base.clone())).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{id}");
    }
}

/// Lo que sí cumple el contrato pasa a la siguiente revisión: sin sesión, 401 y no 422.
#[tokio::test]
async fn ca_06_sin_sesion_da_401_antes_que_los_topes() {
    let app = sin_base();
    let mut casos = vec![mala(), con(mala(), "lineas", json!([]))];
    for hora in [0, ULTIMO_MILISEGUNDO] {
        for reloj in [0, ULTIMO_MILISEGUNDO] {
            casos.push(con(con(mala(), "hora", hora), "reloj", reloj));
        }
    }
    for total in [i64::MIN, -1, i64::MAX] {
        casos.push(con(mala(), "total", total));
    }
    for cuerpo in casos {
        let respuesta = pedir(&app, "PUT", &ruta_venta(1), None, Some(cuerpo.clone())).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "{cuerpo}");
    }
}
