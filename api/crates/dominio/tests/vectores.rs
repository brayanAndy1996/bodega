#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "comun/vectores.rs"]
mod vectores;

use serde_json::Value;

fn leer(ruta: &str) -> String {
    let ruta = format!("{}/../../../{ruta}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&ruta).unwrap_or_else(|error| panic!("no se pudo leer {ruta}: {error}"))
}

fn casos(texto: &str) -> Vec<Value> {
    let json: Value = serde_json::from_str(texto).unwrap();
    assert_eq!(json["formato"], 1);
    json["casos"].as_array().unwrap().clone()
}

#[test]
fn el_archivo_guardado_es_el_que_se_genera() {
    assert!(
        leer("vectores/calculo.json") == vectores::generar(),
        "vectores/calculo.json está desactualizado. En api/ corre: \
         cargo run -p dominio --example vectores"
    );
}

#[test]
fn contiene_todos_los_casos_de_la_muestra() {
    let generados = casos(&vectores::generar());
    let muestra = casos(&leer(
        "docs/specs/001-montaje/contrato/calculo.muestra.json",
    ));
    assert!(!muestra.is_empty());
    for caso in muestra {
        assert!(generados.contains(&caso), "falta o cambió: {caso}");
    }
}

#[test]
fn hay_200_casos_al_azar_por_regla_dentro_de_los_rangos() {
    let generados = casos(&vectores::generar());
    for regla in ["por_peso", "por_monto", "redondeo_efectivo", "costo"] {
        let prefijo = format!("{regla}-azar-");
        let al_azar: Vec<&Value> = generados
            .iter()
            .filter(|c| c["id"].as_str().unwrap().starts_with(&prefijo))
            .collect();
        assert_eq!(al_azar.len(), 200);
        for caso in al_azar {
            for (campo, valor) in caso["entrada"].as_object().unwrap() {
                let (minimo, maximo) = match campo.as_str() {
                    "monto_exacto" => (0, 10_000_000),
                    _ => (1, 100_000),
                };
                assert!((minimo..=maximo).contains(&valor.as_i64().unwrap()));
            }
        }
    }
}

/// Spec 006, CA-1: por turno los tres medios, de 1 a 6 líneas.
#[test]
fn ca_01_hay_200_ventas_al_azar_con_los_tres_medios() {
    let generados = casos(&vectores::generar());
    let ventas: Vec<&Value> = generados.iter().filter(|c| c["regla"] == "venta").collect();
    assert_eq!(ventas.len(), 209);
    let al_azar = ventas
        .iter()
        .filter(|c| c["id"].as_str().unwrap().starts_with("venta-azar-"));
    let mut por_medio = [0; 3];
    let mut por_lineas = [0; 6];
    for (caso, turno) in al_azar.zip((0..3).cycle()) {
        let entrada = &caso["entrada"];
        assert_eq!(
            entrada["medio"],
            ["efectivo", "yape_plin", "tarjeta"][turno]
        );
        por_medio[turno] += 1;
        let lineas = entrada["lineas"].as_array().unwrap();
        por_lineas[lineas.len() - 1] += 1;
        for linea in lineas {
            let (cantidad, precio) = (linea[0].as_i64().unwrap(), linea[1].as_i64().unwrap());
            assert!((1..=30).contains(&cantidad), "{caso}");
            assert!((10..=5_000).contains(&precio), "{caso}");
        }
    }
    assert_eq!(por_medio, [67, 67, 66]);
    assert!(por_lineas.iter().all(|&n| n > 0), "{por_lineas:?}");
}
