//! Lo que no cumple el contrato de ver ventas y anular (spec 009, CA-8; `contrato/valores.md`). Corre
//! sin base: el 400 va antes que mirar la sesión. Los tamaños del cuerpo están en `cuerpos.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::{Value, json};

const ULTIMO_MILISEGUNDO: i64 = 253_402_300_799_999;

/// Lo que no es un identificador.
const NO_SON_IDENTIFICADORES: [&str; 5] = [
    "7751271021975",
    "%20",
    "7e47a000-0000-4000-8000-00000000000",
    "7e47a000-0000-4000-8000-0000000000001",
    "7e47a000-0000-4000-8000-00000000000g",
];

async fn sin_sesion(app: &Router, metodo: &str, ruta: &str, cuerpo: Option<Value>) -> Respuesta {
    pedir(app, metodo, ruta, None, cuerpo).await
}

/// Un día son cuatro, dos y dos cifras, existe, y va del año 1970 al 9999.
#[tokio::test]
async fn ca_08_un_dia_que_no_existe_da_400() {
    let app = sin_base();
    for dia in [
        // No existen.
        "2026-02-29",
        "2100-02-29",
        "2026-02-30",
        "2026-04-31",
        "2026-06-31",
        "2026-09-31",
        "2026-11-31",
        "2026-12-32",
        "2026-12-00",
        "2026-00-10",
        "2026-13-01",
        // Fuera de los años que valen.
        "1969-12-31",
        "0000-01-01",
        "10000-01-01",
        // Mal escritos.
        "",
        "2026-2-3",
        "2026-02-3",
        "2026-2-03",
        "26-12-22",
        "20261222",
        "2026/12/22",
        "22-12-2026",
        "2026-12",
        "2026-12-22T00:00:00",
        "%202026-12-22",
        "2026-12-22%20",
        "2026-12-22%00",
        "%2B026-12-22",
        "-026-12-22",
        "2026-%2B2-22",
        "2026-12--2",
        "2026-12-2a",
        // Las cifras de otro alfabeto, y una letra que ocupa dos lugares.
        "%EF%BC%92%EF%BC%90%EF%BC%92%EF%BC%96-12-22",
        "2026-12-%C3%B1",
        "hoy",
        "null",
        "1797954120000",
    ] {
        let respuesta = sin_sesion(&app, "GET", &format!("/v1/ventas?dia={dia}"), None).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "«{dia}»");
    }
}

#[tokio::test]
async fn ca_08_un_identificador_que_no_lo_es_da_400() {
    let app = sin_base();
    let hora = || Some(json!({ "hora": 0 }));
    for id in NO_SON_IDENTIFICADORES {
        for (metodo, ruta, cuerpo) in [
            ("GET", format!("/v1/ventas?despues_de={id}"), None),
            (
                "GET",
                format!("/v1/ventas?dia=2026-12-22&despues_de={id}"),
                None,
            ),
            ("GET", format!("/v1/ventas/{id}"), None),
            ("PUT", format!("/v1/ventas/{id}/anulacion"), hora()),
        ] {
            let respuesta = sin_sesion(&app, metodo, &ruta, cuerpo).await;
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{metodo} {ruta}");
        }
    }
    // Vacío tampoco es «desde el principio».
    let respuesta = sin_sesion(&app, "GET", "/v1/ventas?despues_de=", None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
}

#[tokio::test]
async fn ca_08_anular_con_un_cuerpo_que_no_se_entiende_da_400() {
    let app = sin_base();
    let mut casos = vec![json!({}), json!({ "hora": null }), json!({ "Hora": 0 })];
    let enorme = json!(9_223_372_036_854_775_808_u64);
    for hora in [json!(2.5), json!(5.0), json!("5"), json!(true), enorme] {
        casos.push(json!({ "hora": hora }));
    }
    for hora in [-1, i64::MIN, ULTIMO_MILISEGUNDO + 1, i64::MAX] {
        casos.push(json!({ "hora": hora }));
    }
    // Un campo de más, también vacío. No hay motivo, y nadie dice por quién anula.
    for (campo, valor) in [
        ("motivo", json!("se equivocó")),
        ("motivo", Value::Null),
        ("reloj", json!(0)),
        ("bodega_id", json!(BODEGA)),
        ("usuario_id", json!(id(1))),
        ("dispositivo", json!(DISPOSITIVO)),
        ("total", json!(230)),
    ] {
        casos.push(con(json!({ "hora": 0 }), campo, valor));
    }
    for cuerpo in casos {
        let respuesta = sin_sesion(&app, "PUT", &ruta_anulacion(1), Some(cuerpo.clone())).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    // Sin cuerpo.
    let respuesta = sin_sesion(&app, "PUT", &ruta_anulacion(1), None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
}

/// Lo que sí cumple el contrato pasa a la siguiente revisión: sin sesión, 401.
#[tokio::test]
async fn ca_08_lo_que_se_entiende_pide_la_sesion() {
    let app = sin_base();
    let mut pedidos = vec![
        ("GET", "/v1/ventas".to_owned(), None),
        ("GET", ruta_venta(1), None),
        ("GET", "/v1/ventas?orden=costo&pagina=7".to_owned(), None),
        (
            "GET",
            format!("/v1/ventas?dia=2026-12-22&despues_de={}", venta_id(1)),
            None,
        ),
    ];
    for dia in [
        "1970-01-01",
        "2000-02-29",
        "2024-02-29",
        "2026-02-28",
        "2026-04-30",
        "2026-12-31",
        "9999-12-31",
    ] {
        pedidos.push(("GET", format!("/v1/ventas?dia={dia}"), None));
    }
    for hora in [0, ULTIMO_MILISEGUNDO] {
        pedidos.push(("PUT", ruta_anulacion(1), Some(json!({ "hora": hora }))));
    }
    for (metodo, ruta, cuerpo) in pedidos {
        let respuesta = sin_sesion(&app, metodo, &ruta, cuerpo).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "{metodo} {ruta}");
    }
}
