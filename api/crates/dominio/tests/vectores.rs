#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "comun/vectores.rs"]
mod vectores;

use serde_json::{Value, json};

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

/// Spec 006, CA-1: por turno los tres medios de entonces, de 1 a 6 líneas. Las otras 14 son fijas.
#[test]
fn ca_01_hay_200_ventas_al_azar_con_los_tres_medios() {
    let generados = casos(&vectores::generar());
    let ventas: Vec<&Value> = generados.iter().filter(|c| c["regla"] == "venta").collect();
    assert_eq!(ventas.len(), 214);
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

/// Los casos de antes de las specs 008, 010 y 011, tal como los leen Rust y TypeScript: `null` no
/// reemplaza a ningún resultado y ninguno se movió. Cada huella es FNV-1a de 64 bits y salió de otro
/// programa, con los archivos que dejaron la 006, la 009 y la 010.
#[test]
fn ca_01_los_casos_de_antes_no_cambian() {
    let texto = leer("vectores/calculo.json");
    for (cuantos, el_ultimo, esperada) in [
        (1_031, "venta-azar-200", 0x7041_c1c2_2baf_7621),
        (1_255, "venta_mixta-azar-200", 0x7561_359b_0f7f_1cab),
        (1_260, "venta-fiado-el-mayor", 0xc5ac_bf99_2e36_b085),
    ] {
        let de_antes: Vec<&str> = texto
            .lines()
            .skip(3)
            .take(cuantos)
            .map(|linea| linea.trim_end_matches(','))
            .collect();
        let id = format!(r#""id": "{el_ultimo}""#);
        assert!(de_antes[cuantos - 1].contains(&id), "{el_ultimo}");
        let huella = de_antes
            .join("\n")
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325_u64, |huella, byte| {
                (huella ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        assert_eq!(huella, esperada, "{cuantos}");
    }
}

/// Spec 010, CA-1: los cinco fiados van después de las mixtas, con lo que se cobra escrito a mano.
#[test]
fn ca_01_los_cinco_fiados_cobran_el_monto_exacto() {
    let generados = casos(&vectores::generar());
    for (caso, (id, lineas, total)) in generados[1_255..1_260].iter().zip([
        ("venta-fiado-co-06", json!([[5, 450]]), 2_250),
        ("venta-fiado-no-se-redondea", json!([[1, 237]]), 237),
        ("venta-fiado-un-centimo", json!([[1, 1]]), 1),
        ("venta-fiado-suma-antes", json!([[1, 53], [1, 53]]), 106),
        (
            "venta-fiado-el-mayor",
            json!([[10, 9_999_999], [9, 1]]),
            99_999_999,
        ),
    ]) {
        let esperado = json!({
            "id": id,
            "regla": "venta",
            "entrada": {"medio": "fiado", "lineas": lineas},
            "esperado": {"monto_exacto": total, "redondeo": 0, "total": total}
        });
        assert_eq!(*caso, esperado);
    }
}

/// Spec 011, CA-1: los 24 pagos cierran el archivo, cada uno con lo que se perdona y lo que queda
/// escrito a mano.
#[test]
fn ca_01_los_veinticuatro_pagos_van_al_final() {
    let generados = casos(&vectores::generar());
    assert_eq!(generados.len(), 1_284);
    let esperados = [
        ("pago-co-06", "efectivo", 2250, 1000, Some((0, 1250))),
        ("pago-co-07", "efectivo", 1700, 1000, Some((0, 700))),
        ("pago-todo-con-redondeo", "efectivo", 857, 850, Some((7, 0))),
        ("pago-yape-no-redondea", "yape_plin", 857, 850, Some((0, 7))),
        ("pago-todo-con-yape", "yape_plin", 857, 857, Some((0, 0))),
        ("pago-todo-con-tarjeta", "tarjeta", 857, 857, Some((0, 0))),
        (
            "pago-tarjeta-no-redondea",
            "tarjeta",
            857,
            850,
            Some((0, 7)),
        ),
        (
            "pago-parcial-no-redondea",
            "efectivo",
            857,
            840,
            Some((0, 17)),
        ),
        ("pago-falta-una-decena", "efectivo", 860, 850, Some((0, 10))),
        ("pago-ya-exacto", "efectivo", 850, 850, Some((0, 0))),
        ("pago-redondeo-1", "efectivo", 851, 850, Some((1, 0))),
        ("pago-redondeo-9", "efectivo", 859, 850, Some((9, 0))),
        ("pago-efectivo-con-centimos", "efectivo", 857, 857, None),
        ("pago-efectivo-de-mas", "efectivo", 857, 860, None),
        ("pago-yape-de-mas", "yape_plin", 857, 858, None),
        ("pago-siete-centimos-yape", "yape_plin", 7, 7, Some((0, 0))),
        ("pago-siete-centimos-efectivo", "efectivo", 7, 10, None),
        ("pago-cero", "efectivo", 7, 0, None),
        ("pago-negativo", "efectivo", 857, -10, None),
        ("pago-sin-deuda", "yape_plin", 0, 1, None),
        ("pago-con-saldo-a-favor", "yape_plin", -1000, 1, None),
        ("pago-nadie-paga-fiando", "fiado", 857, 857, None),
        (
            "pago-el-mayor",
            "efectivo",
            99_999_999,
            99_999_990,
            Some((9, 0)),
        ),
        (
            "pago-el-mayor-yape",
            "yape_plin",
            99_999_999,
            99_999_999,
            Some((0, 0)),
        ),
    ];
    assert_eq!(esperados.len(), 24);
    for (caso, (id, medio, deuda, monto, da)) in generados[1_260..].iter().zip(esperados) {
        let esperado = json!({
            "id": id,
            "regla": "pago",
            "entrada": {"medio": medio, "deuda": deuda, "monto": monto},
            "esperado": da.map(|(redondeo, queda)| json!({"redondeo": redondeo, "queda": queda}))
        });
        assert_eq!(*caso, esperado);
    }
}

/// Spec 008: 12 de borde y 212 ventas. Hasta la 010 solo siete no tienen resultado: que falte otro es
/// un error. Los de los pagos los dice su propia prueba.
#[test]
fn ca_01_los_224_de_la_008_van_juntos_y_solo_siete_no_tienen_resultado() {
    let generados = casos(&vectores::generar());
    let id = |caso: &Value| caso["id"].as_str().unwrap().to_owned();
    assert_eq!(id(&generados[1_031]), "por_peso-nada");
    let sin_resultado: Vec<String> = generados[..1_260]
        .iter()
        .filter(|caso| caso["esperado"].is_null())
        .map(id)
        .collect();
    assert_eq!(
        sin_resultado,
        [
            "por_peso-negativo",
            "por_peso-precio-negativo",
            "por_monto-monto-cero",
            "por_monto-precio-cero",
            "por_monto-los-dos-cero",
            "por_monto-negativo",
            "por_monto-precio-negativo"
        ]
    );
    let es_mixta = |caso: &Value| caso["regla"] == "venta_mixta";
    assert!(generados[1_043..1_255].iter().all(es_mixta));
    assert!(!generados[..1_043].iter().any(es_mixta));
    assert!(!generados[1_255..].iter().any(es_mixta));
}

/// Por turno los tres medios, de 1 a 6 líneas, y los cuatro modos en sus rangos.
#[test]
fn ca_01_hay_200_ventas_mixtas_al_azar_con_los_cuatro_modos() {
    let generados = casos(&vectores::generar());
    let al_azar: Vec<&Value> = generados
        .iter()
        .filter(|c| c["id"].as_str().unwrap().starts_with("venta_mixta-azar-"))
        .collect();
    assert_eq!(al_azar.len(), 200);
    let mut por_lineas = [0; 6];
    let mut por_modo = [0; 4];
    for (caso, turno) in al_azar.into_iter().zip((0..3).cycle()) {
        let entrada = &caso["entrada"];
        assert_eq!(
            entrada["medio"],
            ["efectivo", "yape_plin", "tarjeta"][turno]
        );
        let lineas = entrada["lineas"].as_array().unwrap();
        por_lineas[lineas.len() - 1] += 1;
        for linea in lineas {
            let en = |campo: &str, minimo: i64, maximo: i64| {
                let valor = linea[campo].as_i64().unwrap();
                assert!((minimo..=maximo).contains(&valor), "{campo}: {caso}");
            };
            let modo = match linea["modo"].as_str().unwrap() {
                "unidad" => {
                    en("cantidad", 1, 30);
                    en("precio", 10, 5_000);
                    0
                }
                "peso" => {
                    en("gramos", 20, 5_000);
                    en("precio", 50, 5_000);
                    1
                }
                "monto" => {
                    en("monto", 10, 5_000);
                    en("precio", 50, 5_000);
                    2
                }
                "otro" => {
                    en("monto", 10, 5_000);
                    3
                }
                que => panic!("modo desconocido: {que}"),
            };
            por_modo[modo] += 1;
        }
    }
    assert_eq!(por_lineas, [32, 35, 40, 39, 21, 33]);
    assert_eq!(por_modo, [185, 163, 177, 156]);
}
