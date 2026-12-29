//! Lo que no cumple el contrato de los clientes y de su cuenta (spec 010, CA-6 y CA-7;
//! `contrato/valores.md`). Corre sin base: el 400 va antes que mirar la sesión, y el 401 antes que los
//! topes. Vender fiado está en `ventas.rs`, y los tamaños del cuerpo, en `cuerpos.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::{Value, json};

/// Lo que no es un identificador. Un nombre o un celular en la dirección tampoco.
const NO_SON_IDENTIFICADORES: [&str; 6] = [
    "987654321",
    "%20",
    "Sra.%20Carmen",
    "c11e27e0-0000-4000-8000-00000000000",
    "c11e27e0-0000-4000-8000-0000000000001",
    "c11e27e0-0000-4000-8000-00000000000g",
];

async fn sin_sesion(app: &Router, metodo: &str, ruta: &str, cuerpo: Option<Value>) -> Respuesta {
    pedir(app, metodo, ruta, None, cuerpo).await
}

/// Lo que está mal para las dos rutas que guardan. Todo lo demás de cada cuerpo sería un 422.
fn malos(bien: &Value) -> Vec<Value> {
    let mut casos = vec![json!({}), con(bien.clone(), "nombre", Value::Null)];
    let mut sin_nombre = bien.clone();
    sin_nombre.as_object_mut().unwrap().remove("nombre");
    casos.push(sin_nombre);
    for raro in [json!(7), json!(true), json!(["Ana"]), json!({ "a": 1 })] {
        casos.push(con(bien.clone(), "nombre", raro.clone()));
        casos.push(con(bien.clone(), "celular", raro));
    }
    casos.push(con(bien.clone(), "celular", 987_654_321));
    // Un campo de más, también vacío. Nadie escribe la deuda ni dice de qué bodega es.
    for (campo, valor) in [
        ("deuda", json!(0)),
        ("deuda", Value::Null),
        ("ultima_vez", Value::Null),
        ("version", json!(1)),
        ("id", json!(cliente_id(1))),
        ("bodega_id", json!(BODEGA)),
        ("tope", json!(5_000)),
        ("Nombre", json!("Ana")),
    ] {
        casos.push(con(bien.clone(), campo, valor));
    }
    casos
}

#[tokio::test]
async fn ca_07_lo_que_no_se_entiende_da_400() {
    let app = sin_base();
    let nuevo = json!({ "nombre": "", "celular": "1" });
    let corregido = con(nuevo.clone(), "edicion", 1);
    let mut casos: Vec<(String, Value)> = Vec::new();
    casos.extend(malos(&nuevo).into_iter().map(|m| (ruta_cliente(1), m)));
    // Al crear no hay ninguna edición que se estuviera viendo.
    casos.push((ruta_cliente(1), corregido.clone()));
    let dueno = || ruta_cliente_dueno(1);
    casos.extend(malos(&corregido).into_iter().map(|m| (dueno(), m)));
    casos.push((dueno(), nuevo.clone()));
    for edicion in [
        Value::Null,
        json!("1"),
        json!(1.5),
        json!(true),
        json!(2_147_483_648_i64),
        json!(-2_147_483_649_i64),
    ] {
        casos.push((dueno(), con(nuevo.clone(), "edicion", edicion)));
    }
    assert!(casos.len() > 40, "solo hay {}", casos.len());
    for (ruta, cuerpo) in casos {
        let respuesta = sin_sesion(&app, "PUT", &ruta, Some(cuerpo.clone())).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{ruta} {cuerpo}");
    }
    for ruta in [ruta_cliente(1), dueno()] {
        let respuesta = sin_sesion(&app, "PUT", &ruta, None).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{ruta} sin cuerpo");
    }
}

#[tokio::test]
async fn ca_07_ca_09_una_direccion_que_no_se_entiende_da_400() {
    let app = sin_base();
    let nuevo = || json!({ "nombre": "Ana" });
    for id in NO_SON_IDENTIFICADORES {
        for (metodo, ruta, cuerpo) in [
            ("PUT", format!("/v1/clientes/{id}"), Some(nuevo())),
            (
                "PUT",
                format!("/v1/dueno/clientes/{id}"),
                Some(con(nuevo(), "edicion", 1)),
            ),
            ("GET", format!("/v1/clientes/{id}/cuenta"), None),
            (
                "GET",
                format!("{}/cuenta?despues_de={id}", ruta_cliente(1)),
                None,
            ),
        ] {
            let respuesta = sin_sesion(&app, metodo, &ruta, cuerpo).await;
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{metodo} {ruta}");
        }
    }
    // Vacío no es «desde el principio».
    let ruta = format!("{}/cuenta?despues_de=", ruta_cliente(1));
    let respuesta = sin_sesion(&app, "GET", &ruta, None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
}

#[tokio::test]
async fn ca_08_un_desde_que_no_se_entiende_da_400() {
    let app = sin_base();
    for desde in ["-1", "abc", "1.5", "", "%2010", "99999999999999999999"] {
        let ruta = format!("/v1/clientes?desde={desde}");
        let respuesta = sin_sesion(&app, "GET", &ruta, None).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{ruta}");
    }
}

/// Lo que sí cumple el contrato pasa a la siguiente revisión: sin sesión, 401 y no 422.
#[tokio::test]
async fn ca_07_lo_que_se_entiende_pide_la_sesion() {
    let app = sin_base();
    let mut pedidos = vec![
        ("GET", "/v1/clientes".to_owned(), None),
        ("GET", format!("/v1/clientes?desde={}", i64::MAX), None),
        ("GET", "/v1/clientes?orden=deuda&buscar=7".to_owned(), None),
        ("GET", format!("{}/cuenta", ruta_cliente(1)), None),
        (
            "GET",
            format!("{}/cuenta?despues_de={}", ruta_cliente(1), id(1)),
            None,
        ),
    ];
    for cuerpo in [
        json!({ "nombre": "Ana" }),
        json!({ "nombre": "Ana", "celular": null }),
        json!({ "nombre": "", "celular": "" }),
        json!({ "nombre": "a".repeat(41), "celular": "123" }),
    ] {
        pedidos.push(("PUT", ruta_cliente(1), Some(cuerpo.clone())));
        for edicion in [i32::MIN, 0, 1, i32::MAX] {
            let cuerpo = con(cuerpo.clone(), "edicion", edicion);
            pedidos.push(("PUT", ruta_cliente_dueno(1), Some(cuerpo)));
        }
    }
    for (metodo, ruta, cuerpo) in pedidos {
        let respuesta = sin_sesion(&app, metodo, &ruta, cuerpo).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "{metodo} {ruta}");
    }
}

/// Lo que dice el contrato de cada respuesta: ni quién anotó un fiado, ni un costo, y en qué casos.
#[test]
fn ca_14_los_clientes_solo_dicen_esto() {
    let contrato = contrato();
    let esquemas = &contrato["components"]["schemas"];
    for (cual, dice) in [
        (
            "Cliente",
            [
                "celular",
                "deuda",
                "edicion",
                "id",
                "nombre",
                "ultima_vez",
                "version",
            ]
            .as_slice(),
        ),
        ("ListaClientes", &["clientes", "hay_mas"]),
        ("CuentaCliente", &["cliente", "hay_mas", "movimientos"]),
        (
            "MovimientoDeCuenta",
            &[
                "anulado", "cambio", "hora", "id", "medio", "redondeo", "tipo", "venta_id",
            ],
        ),
        ("ChoqueCliente", &["cliente", "codigo", "mensaje"]),
        ("DatosPago", &["medio", "monto"]),
        ("PagoGuardado", &["cliente", "pago"]),
        ("DatosCliente", &["celular", "nombre"]),
        ("DatosClienteDueno", &["celular", "edicion", "nombre"]),
    ] {
        let campos: Vec<&String> = esquemas[cual]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .collect();
        assert_eq!(campos, dice, "{cual}");
    }
    for (ruta, metodo, contesta) in [
        (
            "/v1/clientes",
            "get",
            ["200", "400", "401", "503"].as_slice(),
        ),
        (
            "/v1/clientes/{cliente_id}",
            "put",
            &["200", "201", "400", "401", "403", "409", "422", "503"],
        ),
        (
            "/v1/dueno/clientes/{cliente_id}",
            "put",
            &["200", "400", "401", "403", "404", "409", "422", "503"],
        ),
        (
            "/v1/clientes/{cliente_id}/cuenta",
            "get",
            &["200", "400", "401", "404", "503"],
        ),
        (
            "/v1/clientes/{cliente_id}/pagos/{pago_id}",
            "put",
            &[
                "200", "201", "400", "401", "403", "404", "409", "422", "503",
            ],
        ),
        (
            "/v1/dueno/pagos/{pago_id}/anulacion",
            "put",
            &["200", "201", "400", "401", "403", "404", "503"],
        ),
    ] {
        let respuestas = contrato["paths"][ruta][metodo]["responses"].as_object();
        let estados: Vec<&String> = respuestas.unwrap().keys().collect();
        assert_eq!(estados, contesta, "{ruta}");
    }
}

/// Lo que se imprime de un cliente al fallar una prueba o en un registro no dice de quién es.
#[test]
fn ca_13_imprimir_un_cliente_no_dice_quien_es() {
    let cliente: contratos::Cliente = serde_json::from_value(serde_json::json!({
        "id": "00000000-0000-4000-b000-000000000001",
        "nombre": "Sra. Carmen",
        "celular": "987654321",
        "deuda": 2950,
        "ultima_vez": null,
        "version": 3,
        "edicion": 2
    }))
    .expect("un cliente");
    let lista = contratos::ListaClientes {
        clientes: vec![cliente.clone()],
        hay_mas: false,
    };
    let dice = format!("{cliente:?} {cliente:#?} {lista:?}");
    assert!(dice.contains("2950"), "{dice}");
    for suyo in ["Carmen", "987654321"] {
        assert!(!dice.contains(suyo), "{suyo}: {dice}");
    }
}
