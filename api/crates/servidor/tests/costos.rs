//! Control del contrato: lo que cuesta la mercadería solo aparece en las rutas del dueño (spec 005,
//! CA-15; S7 y S8). Corre sin base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;

use comun::*;
use serde_json::{Value, json};

/// Textos y ejemplos: explican, pero no son datos que se envíen.
const PROSA: [&str; 8] = [
    "description",
    "summary",
    "example",
    "examples",
    "enum",
    "operationId",
    "tags",
    "title",
];

/// Agrega a `hallados` todo nombre de costos que alcance `parte`, siguiendo sus referencias.
fn recorrer(
    openapi: &Value,
    parte: &Value,
    vistos: &mut BTreeSet<String>,
    hallados: &mut BTreeSet<String>,
) {
    let mut anotar = |nombre: &str| {
        if es_de_costos(nombre) {
            hallados.insert(nombre.to_owned());
        }
    };
    let Some(campos) = parte.as_object() else {
        for elemento in parte.as_array().into_iter().flatten() {
            recorrer(openapi, elemento, vistos, hallados);
        }
        return;
    };
    // El nombre de un parámetro, de cada campo, de cada cabecera y del tipo al que se refiere.
    if let Some(nombre) = campos.get("name").and_then(Value::as_str) {
        anotar(nombre);
    }
    for con_nombres in ["properties", "headers"] {
        let nombres = campos.get(con_nombres).and_then(Value::as_object);
        for (nombre, _) in nombres.into_iter().flatten() {
            anotar(nombre);
        }
    }
    if let Some(referencia) = campos.get("$ref").and_then(Value::as_str) {
        anotar(referencia.rsplit('/').next().unwrap());
        if vistos.insert(referencia.to_owned()) {
            let destino = openapi.pointer(referencia.trim_start_matches('#')).unwrap();
            recorrer(openapi, destino, vistos, hallados);
        }
    }
    for (campo, valor) in campos {
        if matches!(campo.as_str(), "properties" | "headers") {
            for (_, valor) in valor.as_object().into_iter().flatten() {
                recorrer(openapi, valor, vistos, hallados);
            }
        } else if !PROSA.contains(&campo.as_str()) {
            recorrer(openapi, valor, vistos, hallados);
        }
    }
}

/// Lo de costos que se puede enviar o recibir fuera de las rutas del dueño.
fn fugas(openapi: &Value) -> Vec<String> {
    let mut lista = Vec::new();
    for (metodo, ruta, operacion) in operaciones(openapi) {
        if ruta.starts_with(DEL_DUENO) {
            continue;
        }
        let mut hallados = BTreeSet::new();
        recorrer(openapi, operacion, &mut BTreeSet::new(), &mut hallados);
        // Los parámetros que comparten todos los métodos de una ruta van aparte.
        let comunes = &openapi["paths"][&ruta]["parameters"];
        recorrer(openapi, comunes, &mut BTreeSet::new(), &mut hallados);
        lista.extend(hallados.iter().map(|n| format!("{metodo} {ruta}: {n}")));
    }
    lista
}

#[test]
fn ca_15_ningun_costo_fuera_de_las_rutas_del_dueno() {
    assert_eq!(fugas(&contrato()), Vec::<String>::new());
}

/// Lo que ya está en las rutas del dueño, puesto en otra dirección, se denuncia: el recorrido sí
/// llega a esos nombres.
#[test]
fn ca_15_una_ruta_del_dueno_mudada_se_denuncia() {
    let mut contrato = contrato();
    let rutas = contrato["paths"].as_object_mut().unwrap();
    let llegadas = rutas.remove("/v1/dueno/llegadas/{llegada_id}").unwrap();
    let productos = rutas.remove("/v1/dueno/productos/{producto_id}").unwrap();
    rutas.insert("/v1/compras/{llegada_id}".to_owned(), llegadas);
    // Tampoco vale una que solo se le parece.
    rutas.insert("/v1/duenos".to_owned(), productos);
    assert_eq!(
        fugas(&contrato),
        [
            "PUT /v1/compras/{llegada_id}: Costo",
            "PUT /v1/compras/{llegada_id}: costo",
            "PUT /v1/compras/{llegada_id}: pagado",
            "PUT /v1/compras/{llegada_id}: proveedor",
            "GET /v1/duenos: Costo",
            "GET /v1/duenos: costo",
            "GET /v1/duenos: pagado",
            "PUT /v1/duenos: Costo",
            "PUT /v1/duenos: costo",
            "PUT /v1/duenos: costo_visto",
            "PUT /v1/duenos: pagado",
        ]
    );
}

/// Un nombre sembrado en cada lugar donde podría esconderse.
#[test]
fn ca_15_un_costo_sembrado_se_denuncia() {
    let costo = json!({ "$ref": "#/components/schemas/Costo" });
    let numero = json!({ "type": "integer" });
    let anidado = json!({
        "type": "object",
        "additionalProperties": {
            "anyOf": [{ "type": "null" }, { "properties": { "Ganancia_total": numero } }]
        }
    });
    let lista = "/v1/productos";
    let esquema = "/components/schemas/ListaProductos/properties";
    let respuesta = "/paths/~1v1~1productos/get/responses/200";
    let get = "/paths/~1v1~1productos/get";
    for (donde, campo, valor, espera) in [
        // En la respuesta de la lista, con otro nombre pero con el tipo.
        (esquema, "extra", costo.clone(), vec!["Costo", "pagado"]),
        (
            esquema,
            "extras",
            json!({ "type": "array", "items": { "allOf": [costo] } }),
            vec!["Costo", "pagado"],
        ),
        (esquema, "proveedor", numero.clone(), vec!["proveedor"]),
        (
            esquema,
            "costo_unitario",
            numero.clone(),
            vec!["costo_unitario"],
        ),
        (esquema, "resumen", anidado, vec!["Ganancia_total"]),
        (
            respuesta,
            "headers",
            json!({ "X-Pagado": { "schema": numero } }),
            vec!["X-Pagado"],
        ),
        (
            get,
            "parameters",
            json!([{ "name": "proveedor", "in": "query", "schema": numero }]),
            vec!["proveedor"],
        ),
        (
            get,
            "requestBody",
            json!({ "content": { "application/json": {
                "schema": { "properties": { "ganancia": numero } }
            } } }),
            vec!["ganancia"],
        ),
        (
            "/paths/~1v1~1productos",
            "parameters",
            json!([{ "name": "costo", "in": "query", "schema": numero }]),
            vec!["costo"],
        ),
    ] {
        let mut contrato = contrato();
        contrato.pointer_mut(donde).unwrap()[campo] = valor;
        let espera: Vec<String> = espera
            .iter()
            .map(|nombre| format!("GET {lista}: {nombre}"))
            .collect();
        assert_eq!(fugas(&contrato), espera, "{donde} {campo}");
    }

    // En el producto, que sale de casi todas: aparece en cada una.
    let mut contrato = contrato();
    contrato["components"]["schemas"]["Producto"]["properties"]["costo"] = numero;
    assert_eq!(
        fugas(&contrato),
        [
            "PUT /v1/correcciones/{correccion_id}: costo",
            "PUT /v1/llegadas/{llegada_id}: costo",
            "GET /v1/productos: costo",
            "PUT /v1/productos/{producto_id}: costo",
            "DELETE /v1/productos/{producto_id}/foto/{foto_id}: costo",
            "PUT /v1/productos/{producto_id}/foto/{foto_id}: costo",
            "PUT /v1/ventas/{venta_id}: costo",
            "PUT /v1/ventas/{venta_id}/anulacion: costo",
        ]
    );
}

/// Spec 016, CA-7: el control del contrato falla si alguien agrega los gastos a `GET /v1/resumen`, o
/// a cualquier ruta que no sea del dueño.
#[test]
fn ca_07_un_gasto_sembrado_se_denuncia() {
    let numero = json!({ "type": "integer" });
    let mut contrato_con = contrato();
    let campos = contrato_con
        .pointer_mut("/components/schemas/Resumen/properties")
        .unwrap();
    campos["gastos"] = numero.clone();
    assert_eq!(fugas(&contrato_con), ["GET /v1/resumen: gastos"]);

    // La suma de un mes se llama `gastado`: suelta, también se nota.
    let mut contrato_con = contrato();
    let campos = contrato_con
        .pointer_mut("/components/schemas/Resumen/properties")
        .unwrap();
    campos["gastado"] = numero.clone();
    assert_eq!(fugas(&contrato_con), ["GET /v1/resumen: gastado"]);

    // Con otro nombre pero con su tipo: se nota por el tipo y por lo que lleva dentro.
    let mut contrato_con = contrato();
    let campos = contrato_con
        .pointer_mut("/components/schemas/Resumen/properties")
        .unwrap();
    campos["extra"] = json!({ "$ref": "#/components/schemas/GastosDelMes" });
    let dicho = fugas(&contrato_con);
    for nombre in ["GastosDelMes", "Gasto", "gastos", "gastado"] {
        let linea = format!("GET /v1/resumen: {nombre}");
        assert!(dicho.contains(&linea), "{nombre}: {dicho:?}");
    }

    // Y las cuatro rutas, mudadas fuera de `/v1/dueno/`, se denuncian todas.
    let mut contrato_con = contrato();
    let rutas = contrato_con["paths"].as_object_mut().unwrap();
    for ruta in [
        "/v1/dueno/gastos",
        "/v1/dueno/gastos/{gasto_id}",
        "/v1/dueno/gastos/{gasto_id}/anulacion",
        "/v1/dueno/compras",
    ] {
        let movida = rutas.remove(ruta).unwrap();
        rutas.insert(ruta.replace("/dueno", ""), movida);
    }
    let dicho = fugas(&contrato_con);
    for ruta in [
        "GET /v1/gastos:",
        "PUT /v1/gastos/{gasto_id}:",
        "PUT /v1/gastos/{gasto_id}/anulacion:",
        "GET /v1/compras:",
    ] {
        assert!(
            dicho.iter().any(|fuga| fuga.starts_with(ruta)),
            "{ruta}: {dicho:?}"
        );
    }
}

/// Vender es de todos: ni lo que pide, ni lo que responde, ni sus errores tienen dónde llevar un
/// costo, y ningún vendedor recibe «solo el dueño» (spec 006, CA-10). Tampoco los modos de la spec
/// 008 (CA-11).
#[test]
fn ca_10_vender_no_lleva_costos_ni_es_solo_del_dueno() {
    let contrato = contrato();
    let vender = &contrato["paths"]["/v1/ventas/{venta_id}"]["put"];
    let estados: Vec<&String> = vender["responses"].as_object().unwrap().keys().collect();
    assert_eq!(
        estados,
        [
            "200", "201", "400", "401", "404", "409", "422", "429", "503"
        ]
    );
    let campos: Vec<&String> = contrato["components"]["schemas"]["VentaGuardada"]["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    // Tampoco las marcas, que son para el dueño. El cliente solo va en un fiado (spec 010).
    assert_eq!(campos, ["cliente", "id", "productos", "total"]);
    let obligatorios = &contrato["components"]["schemas"]["VentaGuardada"]["required"];
    assert_eq!(*obligatorios, json!(["id", "total", "productos"]));
    // Los cuatro modos, cada uno solo con lo que pasó en el mostrador.
    let modos: Vec<(&Value, Vec<&String>)> =
        contrato["components"]["schemas"]["LineaDeVenta"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|modo| {
                let campos = modo["properties"].as_object().unwrap().keys().collect();
                (&modo["properties"]["modo"]["enum"][0], campos)
            })
            .collect();
    let con_producto = |cuanto: &'static str| ["modo", "precio", "producto_id", cuanto];
    for (modo, mut esperados) in [
        ("unidad", con_producto("cantidad").to_vec()),
        ("peso", con_producto("gramos").to_vec()),
        ("monto", con_producto("monto").to_vec()),
        ("otro", vec!["modo", "monto"]),
    ] {
        esperados.sort_unstable();
        let (_, campos) = modos.iter().find(|(nombre, _)| *nombre == modo).unwrap();
        assert_eq!(*campos, esperados, "{modo}");
    }
    assert_eq!(modos.len(), 4);
    let solo_al_vender = ["PUT /v1/ventas/{venta_id}: costo"].as_slice();
    // El pago también sale al ver una venta y al anularla (spec 009).
    let con_el_pago = [
        "GET /v1/ventas/{venta_id}: costo",
        "PUT /v1/ventas/{venta_id}: costo",
        "PUT /v1/ventas/{venta_id}/anulacion: costo",
    ]
    .as_slice();
    for (donde, sale) in [
        ("LineaDeVenta/oneOf/0", solo_al_vender),
        ("LineaDeVenta/oneOf/1", solo_al_vender),
        ("LineaDeVenta/oneOf/2", solo_al_vender),
        ("LineaDeVenta/oneOf/3", solo_al_vender),
        ("Pago/oneOf/0", con_el_pago),
        ("VentaGuardada", solo_al_vender),
    ] {
        let mut contrato = contrato.clone();
        let esquema = format!("/components/schemas/{donde}/properties");
        contrato.pointer_mut(&esquema).unwrap()["costo"] = json!({ "type": "integer" });
        assert_eq!(fugas(&contrato), sale, "{donde}");
    }
    // Uno puesto en los errores, que comparten todas las rutas, también se nota en esta.
    let mut contrato = contrato.clone();
    let error = contrato.pointer_mut("/components/schemas/ErrorApi/properties");
    error.unwrap()["costo"] = json!({ "type": "integer" });
    let en_vender = "PUT /v1/ventas/{venta_id}: costo".to_owned();
    assert!(fugas(&contrato).contains(&en_vender));
}

/// Ver ventas y anular son de los dos (spec 009, CA-9): sus respuestas no tienen dónde decir un costo,
/// una marca, el precio del catálogo, lo que declaró el celular ni quién vendió o anuló.
#[test]
fn ca_09_las_ventas_hechas_solo_dicen_esto() {
    let contrato = contrato();
    let campos = |esquema: &Value| -> Vec<String> {
        let campos = esquema["properties"].as_object().unwrap().keys();
        let mut campos: Vec<String> = campos.cloned().collect();
        campos.sort();
        campos
    };
    let esquemas = &contrato["components"]["schemas"];
    for (cual, dice) in [
        (
            "VentasDelDia",
            [
                "anterior",
                "dia",
                "hay_mas",
                "hoy",
                "siguiente",
                "suma",
                "ventas",
            ]
            .as_slice(),
        ),
        ("SumaDelDia", &["anuladas", "anulado", "vendido", "ventas"]),
        (
            "VentaDeLista",
            &[
                "anulada", "hora", "id", "lineas", "medio", "primero", "total",
            ],
        ),
        (
            "VentaDetalle",
            &[
                "anulada",
                "hora",
                "id",
                "lineas",
                "monto_exacto",
                "pago",
                "redondeo",
                "total",
            ],
        ),
        ("VentaAnulada", &["cliente", "productos", "venta"]),
        ("DatosAnulacion", &["hora"]),
    ] {
        assert_eq!(campos(&esquemas[cual]), dice, "{cual}");
    }
    let modos = esquemas["LineaGuardada"]["oneOf"].as_array().unwrap();
    let modos: Vec<Vec<String>> = modos.iter().map(campos).collect();
    let con_producto = |cuanto: &'static str| {
        let mut campos = ["al_anular", "importe", "modo", "nombre", "precio", cuanto];
        campos.sort_unstable();
        campos.to_vec()
    };
    assert_eq!(
        modos,
        [
            con_producto("cantidad"),
            con_producto("gramos"),
            con_producto("gramos"),
            vec!["importe", "modo"],
        ]
    );
    for (ruta, metodo, contesta) in [
        (
            "/v1/ventas",
            "get",
            ["200", "400", "401", "404", "503"].as_slice(),
        ),
        (
            "/v1/ventas/{venta_id}",
            "get",
            &["200", "400", "401", "404", "503"],
        ),
        (
            "/v1/ventas/{venta_id}/anulacion",
            "put",
            &["200", "201", "400", "401", "403", "404", "409", "503"],
        ),
    ] {
        let respuestas = contrato["paths"][ruta][metodo]["responses"].as_object();
        let estados: Vec<&String> = respuestas.unwrap().keys().collect();
        assert_eq!(estados, contesta, "{ruta}");
    }
}

/// Las rutas del dueño que no entran en «Solo ver» (spec 022, `valores.md`).
const DEL_DUENO_QUE_NO_ENTRAN: [&str; 8] = [
    "PUT /v1/dueno/clientes/{cliente_id}",
    "PUT /v1/dueno/compras/{compra_id}/anulacion",
    "PUT /v1/dueno/compras/{compra_id}/pagado",
    "PUT /v1/dueno/gastos/{gasto_id}",
    "PUT /v1/dueno/gastos/{gasto_id}/anulacion",
    "PUT /v1/dueno/llegadas/{llegada_id}",
    "PUT /v1/dueno/pagos/{pago_id}/anulacion",
    "PUT /v1/dueno/productos/{producto_id}",
];

/// Las que además piden el PIN del dueño: las dos que dan un código, y con él un acceso (spec 023, CA-11). En «Solo
/// ver» no entra lo que daría un acceso nuevo.
const CON_SU_PIN: [&str; 2] = [
    "POST /v1/dueno/vendedores/{vendedor_id}/codigos-de-pin",
    "PUT /v1/dueno/vendedores/{vendedor_id}",
];

/// La app sabe por el contrato qué rutas pueden dar «solo el dueño», y en cuáles de ellas también
/// «Solo ver» (spec 022, CA-2).
#[test]
fn ca_15_toda_ruta_del_dueno_avisa_su_403() {
    let contrato = contrato();
    let (mut del_dueno, mut sin_entrar, mut con_pin) = (0, 0, 0);
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        if ruta.starts_with(DEL_DUENO) {
            let avisa = &operacion["responses"]["403"]["description"];
            let pedido = format!("{metodo} {ruta}");
            let esperado = if DEL_DUENO_QUE_NO_ENTRAN.contains(&pedido.as_str()) {
                sin_entrar += 1;
                "solo_dueno o solo_ver"
            } else if CON_SU_PIN.contains(&pedido.as_str()) {
                con_pin += 1;
                "solo_dueno, pin_actual_errado o solo_ver"
            } else {
                "solo_dueno"
            };
            assert_eq!(avisa, esperado, "{pedido}");
            assert!(!operacion["security"].is_null(), "{metodo} {ruta}");
            del_dueno += 1;
        }
    }
    assert!(del_dueno >= 3, "solo encontró {del_dueno}");
    assert_eq!(sin_entrar, DEL_DUENO_QUE_NO_ENTRAN.len());
    assert_eq!(con_pin, CON_SU_PIN.len());
}
