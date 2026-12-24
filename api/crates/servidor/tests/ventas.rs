//! Lo que no cumple el contrato de vender (spec 006, CA-6, y spec 008, CA-7; `contrato/valores.md`). Corre sin base: el 400 va antes que mirar la sesión, y el 401 antes que los topes. Los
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

/// Los tres modos de la spec 008. Viaja lo que pasó y nada de lo que se calcula: un campo de más, uno
/// que falta o uno de otro modo dan 400, aunque las cuentas cuadren.
#[tokio::test]
async fn ca_07_por_kilo_y_por_monto_lo_que_no_se_entiende_da_400() {
    let app = sin_base();
    let modos = [
        por_peso(8, 677, 350),
        por_monto(8, 200, 350),
        otro_monto(150),
    ];
    let todos = ["producto_id", "cantidad", "gramos", "monto", "precio"];
    let mut casos = Vec::new();
    for bien in &modos {
        // Lo suyo: si falta, si va vacío o si no es un entero.
        for (campo, valor) in bien.as_object().unwrap() {
            casos.push(sin(bien, campo));
            casos.push(con(bien.clone(), campo, Value::Null));
            if valor.is_number() {
                let enorme = json!(9_223_372_036_854_775_808_u64);
                for raro in [
                    json!(0.677),
                    json!(677.0),
                    json!("677"),
                    json!(true),
                    enorme,
                ] {
                    casos.push(con(bien.clone(), campo, raro));
                }
            }
        }
        // Lo de otro modo, con un valor que serviría allí, o vacío; y lo que nadie debe mandar.
        for campo in todos {
            if bien[campo].is_null() {
                let suyo = if campo == "producto_id" {
                    json!(id(8))
                } else {
                    json!(571)
                };
                casos.push(con(bien.clone(), campo, suyo));
                casos.push(con(bien.clone(), campo, Value::Null));
            }
        }
        for campo in ["importe", "costo", "nombre", "clave", "se_vende_por"] {
            casos.push(con(bien.clone(), campo, 571));
        }
        // El modo de otro, con los campos de este.
        for modo in ["unidad", "peso", "monto", "otro", "kilo", "Peso", ""] {
            if bien["modo"] != modo {
                casos.push(con(bien.clone(), "modo", modo));
            }
        }
    }
    casos.push(con(modos[0].clone(), "producto_id", "2413860000017"));

    assert!(casos.len() > 80, "solo hay {}", casos.len());
    for mala in casos {
        // Sola y entre buenas.
        let lineas = json!([modos[0], mala, modos[2]]);
        for lineas in [json!([mala]), lineas] {
            let cuerpo = con(venta(&[], yape(), 200), "lineas", lineas);
            let respuesta = pedir(&app, "PUT", &ruta_venta(1), None, Some(cuerpo)).await;
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{mala}");
        }
    }
}

/// Un fiado dice a quién y nada más, y el cliente no va en otro medio (spec 010, CA-6). La venta es
/// buena: lo único malo es el pago.
#[tokio::test]
async fn ca_06_un_fiado_mal_dicho_da_400() {
    let app = sin_base();
    let envia = async |pago: &Value| {
        let cuerpo = venta(&[linea(1, 1, 450)], pago.clone(), 450);
        pedir(&app, "PUT", &ruta_venta(1), None, Some(cuerpo)).await
    };
    let mut casos = vec![
        json!({ "medio": "fiado" }),
        json!({ "medio": "Fiado", "cliente_id": cliente_id(1) }),
    ];
    for raro in [
        Value::Null,
        json!(""),
        json!("987654321"),
        json!("Sra. Carmen"),
        json!(1),
        json!([cliente_id(1)]),
        json!({ "id": cliente_id(1) }),
    ] {
        casos.push(con(fiado(1), "cliente_id", raro));
    }
    for (campo, valor) in [
        ("paga_con", json!(450)),
        ("paga_con", json!(0)),
        ("paga_con", Value::Null),
        ("nombre", json!("Sra. Carmen")),
        ("cliente", json!(cliente_id(1))),
        ("deuda", json!(450)),
    ] {
        casos.push(con(fiado(1), campo, valor));
    }
    for pago in [efectivo(450), yape(), json!({ "medio": "tarjeta" })] {
        casos.push(con(pago.clone(), "cliente_id", cliente_id(1)));
        casos.push(con(pago, "cliente_id", Value::Null));
    }
    for pago in casos {
        assert_eq!(envia(&pago).await.par(), PEDIDO_INVALIDO, "{pago}");
    }
    // El cliente va en el pago, no en la venta.
    let suelto = con(
        venta(&[linea(1, 1, 450)], yape(), 450),
        "cliente_id",
        cliente_id(1),
    );
    let respuesta = pedir(&app, "PUT", &ruta_venta(1), None, Some(suelto)).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    // Bien dicho pasa a la siguiente revisión.
    assert_eq!(envia(&fiado(1)).await.par(), SESION_CERRADA);
}

/// Lo que sí cumple el contrato pasa a la siguiente revisión: sin sesión, 401 y no 422.
#[tokio::test]
async fn ca_06_sin_sesion_da_401_antes_que_los_topes() {
    let app = sin_base();
    let mut casos = vec![mala(), con(mala(), "lineas", json!([]))];
    // Los otros tres modos, bien y fuera de tope.
    for n in [0, 200, i64::MIN, i64::MAX] {
        for linea in [por_peso(8, n, n), por_monto(8, n, n), otro_monto(n)] {
            casos.push(con(mala(), "lineas", json!([linea])));
        }
    }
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
