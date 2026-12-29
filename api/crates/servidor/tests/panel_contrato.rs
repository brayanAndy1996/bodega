//! Spec 020: lo que el contrato dice del panel (CA-6 y CA-7). Todo `/v1/panel/` pide su propia sesión, y lo
//! que responde es una lista cerrada, escrita aquí a mano: un campo más es un cambio de la spec.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use comun::panel::DEL_PANEL;
use comun::*;
use serde_json::{Value, json};

/// La única del panel que se usa sin haber entrado.
const ABIERTA: &str = "panel_ingresar";

/// Cada tipo que envía o recibe el panel, con todos sus campos.
const CAMPOS: [(&str, &[&str]); 11] = [
    (
        "Activacion",
        &[
            "administrador",
            "deshecha",
            "dia",
            "id",
            "meses",
            "monto",
            "plan",
            "ultimo_dia",
        ],
    ),
    (
        "AlDeshacer",
        &["activacion_id", "estado", "plan", "ultimo_dia"],
    ),
    (
        "BodegaConPagos",
        &["activaciones", "bodega", "deshacer", "si_activas"],
    ),
    (
        "BodegaDelPanel",
        &[
            "celular",
            "estado",
            "id",
            "nombre",
            "plan",
            "registrada",
            "ultimo_dia",
        ],
    ),
    ("BuscarBodegas", &["filtro", "siguiente", "texto"]),
    ("CodigoDePin", &["codigo", "vence"]),
    ("DatosActivacion", &["meses", "monto", "plan", "ultimo_dia"]),
    ("ErrorApi", &["codigo", "espera_segundos", "mensaje"]),
    ("IngresoDelPanel", &["clave", "codigo", "usuario"]),
    ("ListaDeBodegas", &["bodegas", "hoy", "siguiente"]),
    ("SesionDelPanel", &["anterior", "token", "usuario"]),
];

/// Las rutas del panel que no piden su sesión, y las de fuera que piden la del panel.
fn mal_protegidas(contrato: &Value) -> Vec<String> {
    let del_panel = json!([{ "panel": [] }]);
    let mut malas = Vec::new();
    for (metodo, ruta, operacion) in operaciones(contrato) {
        let abierta = operacion["operationId"] == ABIERTA && operacion["security"].is_null();
        let bien = if ruta.starts_with(DEL_PANEL) {
            abierta || operacion["security"] == del_panel
        } else {
            operacion["security"][0]["panel"].is_null()
        };
        if !bien {
            malas.push(format!("{metodo} {ruta}"));
        }
    }
    malas
}

/// Los campos de cada tipo al que se llega desde ese esquema. Los que no tienen nombre propio van con el de
/// quien los lleva.
fn campos_de(
    contrato: &Value,
    dentro_de: &str,
    esquema: &Value,
    hallados: &mut BTreeMap<String, BTreeSet<String>>,
) {
    if let Some(referencia) = esquema["$ref"].as_str() {
        let nombre = referencia.rsplit('/').next().unwrap();
        if !hallados.contains_key(nombre) {
            hallados.insert(nombre.to_owned(), BTreeSet::new());
            let destino = contrato
                .pointer(referencia.trim_start_matches('#'))
                .unwrap();
            campos_de(contrato, nombre, destino, hallados);
        }
        return;
    }
    // Un objeto sin sus campos dichos dejaría pasar cualquiera.
    let abierto = &esquema["additionalProperties"];
    if !abierto.is_null() && *abierto != false {
        hallados
            .entry(dentro_de.to_owned())
            .or_default()
            .insert("cualquier otro".to_owned());
    }
    for (campo, propio) in esquema["properties"].as_object().into_iter().flatten() {
        let suyos = hallados.entry(dentro_de.to_owned()).or_default();
        suyos.insert(campo.clone());
        campos_de(contrato, dentro_de, propio, hallados);
    }
    if esquema["items"].is_object() {
        campos_de(contrato, dentro_de, &esquema["items"], hallados);
    }
    for variantes in ["oneOf", "anyOf", "allOf"] {
        for variante in esquema[variantes].as_array().into_iter().flatten() {
            campos_de(contrato, dentro_de, variante, hallados);
        }
    }
}

/// Los campos de todo lo que el panel envía y recibe.
fn campos_del_panel(contrato: &Value) -> BTreeMap<String, BTreeSet<String>> {
    let mut hallados = BTreeMap::new();
    for (_, ruta, operacion) in operaciones(contrato) {
        if !ruta.starts_with(DEL_PANEL) {
            continue;
        }
        let nombre = operacion["operationId"].as_str().unwrap();
        let respuestas = operacion["responses"].as_object().unwrap().values();
        for lleva in respuestas.chain([&operacion["requestBody"]]) {
            for contenido in lleva["content"].as_object().into_iter().flatten() {
                campos_de(contrato, nombre, &contenido.1["schema"], &mut hallados);
            }
        }
    }
    // Los que son un texto o un número no llevan campos.
    hallados.retain(|_, campos| !campos.is_empty());
    hallados
}

fn lista_cerrada() -> BTreeMap<String, BTreeSet<String>> {
    let campos = |lista: &[&str]| lista.iter().map(|&campo| campo.to_owned()).collect();
    CAMPOS
        .iter()
        .map(|(tipo, lista)| ((*tipo).to_owned(), campos(lista)))
        .collect()
}

#[test]
fn ca_06_todo_el_panel_pide_su_sesion() {
    let contrato = contrato();
    let del_panel: Vec<String> = operaciones(&contrato)
        .iter()
        .filter(|(_, ruta, _)| ruta.starts_with(DEL_PANEL))
        .map(|(_, _, operacion)| operacion["operationId"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(del_panel.len(), 8, "{del_panel:?}");
    assert_eq!(mal_protegidas(&contrato), Vec::<String>::new());
}

/// Las dos que llevan tope de 20 al día lo dicen (spec 021): el cliente generado sabe que puede esperar.
#[test]
fn ca_12_las_dos_con_tope_dicen_su_429() {
    let contrato = contrato();
    let con_429: Vec<String> = operaciones(&contrato)
        .iter()
        .filter(|(_, ruta, _)| ruta.starts_with(DEL_PANEL))
        .filter(|(_, _, operacion)| {
            let esquema = &operacion["responses"]["429"]["content"]["application/json"]["schema"];
            esquema["$ref"] == "#/components/schemas/ErrorApi"
        })
        .map(|(_, _, operacion)| operacion["operationId"].as_str().unwrap().to_owned())
        .collect();
    let esperadas = [ABIERTA, "panel_crear_codigo_de_pin", "panel_liberar_numero"];
    let en_orden: BTreeSet<String> = con_429.into_iter().collect();
    assert_eq!(en_orden, esperadas.map(str::to_owned).into());
}

/// Si alguien agrega una abierta, o con la sesión de una bodega, se denuncia.
#[test]
fn ca_06_una_ruta_mal_protegida_se_denuncia() {
    let mut contrato = contrato();
    let paths = &mut contrato["paths"];
    paths["/v1/panel/nueva"]["get"] = json!({ "operationId": "panel_nueva" });
    paths["/v1/panel/otra"]["get"] =
        json!({ "operationId": "panel_otra", "security": [{ "sesion": [] }] });
    paths["/v1/ventas"]["get"]["security"] = json!([{ "panel": [] }]);
    paths["/v1/panel/bodegas/{bodega_id}"]["get"]["security"] =
        json!([{ "panel": [] }, { "sesion": [] }]);
    let mut malas = mal_protegidas(&contrato);
    malas.sort();
    assert_eq!(
        malas,
        [
            "GET /v1/panel/bodegas/{bodega_id}",
            "GET /v1/panel/nueva",
            "GET /v1/panel/otra",
            "GET /v1/ventas",
        ]
    );
}

#[test]
fn ca_07_los_campos_del_panel_son_una_lista_cerrada() {
    assert_eq!(campos_del_panel(&contrato()), lista_cerrada());
}

/// Un campo o un tipo de más, por adentro que esté, se denuncia.
#[test]
fn ca_07_un_campo_de_mas_se_denuncia() {
    let texto = json!({ "type": "string" });
    for (donde, campo) in [
        (
            "/components/schemas/BodegaDelPanel/properties",
            "ventas_de_hoy",
        ),
        ("/components/schemas/Activacion/properties", "celular"),
        ("/components/schemas/ErrorApi/properties", "detalle"),
    ] {
        let mut contrato = contrato();
        contrato.pointer_mut(donde).unwrap()[campo] = texto.clone();
        assert_ne!(campos_del_panel(&contrato), lista_cerrada(), "{campo}");
    }
    let mut contrato = contrato();
    contrato["components"]["schemas"]["BodegaDelPanel"]["properties"]["ultima_venta"] =
        json!({ "$ref": "#/components/schemas/VentaDeLista" });
    let campos = campos_del_panel(&contrato);
    assert!(campos.contains_key("VentaDeLista"), "{campos:?}");
    let mut contrato = comun::contrato();
    contrato["components"]["schemas"]["BodegaDelPanel"]["additionalProperties"] = json!(true);
    assert_ne!(campos_del_panel(&contrato), lista_cerrada());
}
