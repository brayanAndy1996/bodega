//! Spec 008: lo que se cobra por peso, por monto y por «Otro monto» (CA-1, y los topes de CA-7).
//! Los ejemplos salen de `vectores/calculo.json` y de las tablas de `contrato/valores.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::ventas::{Medio, cuenta, linea_por_monto, linea_por_peso, monto_pedido, por_unidad};
use dominio::{Dinero, Gramos, por_monto, por_peso};
use serde_json::Value;

/// 999.999 kilos.
const GRAMOS: i64 = 999_999;
/// S/ 99 999.99.
const MONTO: i64 = 9_999_999;

fn peso(gramos: i64, precio: i64) -> Option<i64> {
    linea_por_peso(Gramos::nuevo(gramos), Dinero::centimos(precio)).map(Dinero::en_centimos)
}

fn monto(monto: i64, precio: i64) -> Option<i64> {
    linea_por_monto(Dinero::centimos(monto), Dinero::centimos(precio)).map(Gramos::valor)
}

fn pedido(centimos: i64) -> Option<i64> {
    monto_pedido(centimos).map(Dinero::en_centimos)
}

fn los_vectores(regla: &str) -> Vec<Value> {
    let ruta = format!(
        "{}/../../../vectores/calculo.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let json: Value = serde_json::from_str(&std::fs::read_to_string(ruta).unwrap()).unwrap();
    let mut casos = json["casos"].as_array().unwrap().clone();
    casos.retain(|caso| caso["regla"] == regla);
    casos
}

// --- Las reglas 2 y 3, solas ---

/// Todos los del archivo, también los que no tienen resultado.
#[test]
fn ca_01_los_vectores_de_por_peso_y_por_monto() {
    for (regla, campo, da, cuantos) in [
        ("por_peso", "gramos", "importe", 208),
        ("por_monto", "monto", "gramos", 211),
    ] {
        let casos = los_vectores(regla);
        assert_eq!(casos.len(), cuantos, "{regla}");
        for caso in casos {
            let cantidad = caso["entrada"][campo].as_i64().unwrap();
            let precio = Dinero::centimos(caso["entrada"]["precio_kilo"].as_i64().unwrap());
            let hay = if regla == "por_peso" {
                por_peso(Gramos::nuevo(cantidad), precio).map(Dinero::en_centimos)
            } else {
                por_monto(Dinero::centimos(cantidad), precio).map(Gramos::valor)
            };
            assert!(caso["esperado"].is_null() || caso["esperado"][da].is_i64());
            assert_eq!(hay, caso["esperado"][da].as_i64(), "{caso}");
        }
    }
}

/// Nada, gratis y negativo no son lo mismo. Dos negativos no se compensan.
#[test]
fn ca_01_por_peso_con_cero_y_con_negativos() {
    for (gramos, precio, esperado) in [
        (0, 0, Some(0)),
        (0, 350, Some(0)),
        (677, 0, Some(0)),
        (1, 1, Some(0)),
        (0, i64::MAX, Some(0)),
        (-1, 0, None),
        (-1, 350, None),
        (-677, 350, None),
        (i64::MIN, 350, None),
        (0, -1, None),
        (677, -1, None),
        (677, -350, None),
        (677, i64::MIN, None),
        (-1, -1, None),
        (-677, -350, None),
        (i64::MIN, i64::MIN, None),
    ] {
        let hay = por_peso(Gramos::nuevo(gramos), Dinero::centimos(precio));
        assert_eq!(
            hay.map(Dinero::en_centimos),
            esperado,
            "{gramos} g a {precio}"
        );
    }
}

#[test]
fn ca_01_por_monto_con_cero_y_con_negativos() {
    for (monto, precio, esperado) in [
        (0, 0, None),
        (0, 350, None),
        (200, 0, None),
        (-1, 350, None),
        (-200, 350, None),
        (i64::MIN, 350, None),
        (200, -1, None),
        (200, -350, None),
        (200, i64::MIN, None),
        (-1, -1, None),
        (-200, -350, None),
        (0, -350, None),
        (-200, 0, None),
        (1, 1, Some(1_000)),
        (1, i64::MAX, Some(1)),
    ] {
        let hay = por_monto(Dinero::centimos(monto), Dinero::centimos(precio));
        assert_eq!(
            hay.map(Gramos::valor),
            esperado,
            "{monto} céntimos a {precio}"
        );
    }
}

// --- Una línea de la venta ---

/// Los 212 de `venta_mixta`: el importe y los gramos de cada línea, y lo que se cobra.
#[test]
fn ca_01_los_vectores_de_la_venta_mixta() {
    let casos = los_vectores("venta_mixta");
    assert_eq!(casos.len(), 212);
    for caso in casos {
        let mut importes = Vec::new();
        let mut gramos = Vec::new();
        for linea in caso["entrada"]["lineas"].as_array().unwrap() {
            let dato = |campo: &str| linea[campo].as_i64().unwrap();
            let (importe, pesa) = match linea["modo"].as_str().unwrap() {
                "unidad" => {
                    let precio = Dinero::centimos(dato("precio"));
                    let importe = por_unidad(dato("cantidad"), precio);
                    (importe.map(Dinero::en_centimos), None)
                }
                "peso" => (peso(dato("gramos"), dato("precio")), Some(dato("gramos"))),
                "monto" => {
                    let pesa = monto(dato("monto"), dato("precio"));
                    assert!(pesa.is_some(), "{caso}");
                    (Some(dato("monto")), pesa)
                }
                "otro" => (pedido(dato("monto")), None),
                modo => panic!("modo desconocido: {modo}"),
            };
            importes.push(importe.unwrap());
            gramos.push(pesa);
        }
        let medio = match caso["entrada"]["medio"].as_str().unwrap() {
            "efectivo" => Medio::Efectivo,
            "yape_plin" => Medio::YapePlin,
            "tarjeta" => Medio::Tarjeta,
            medio => panic!("medio desconocido: {medio}"),
        };
        let dineros: Vec<Dinero> = importes.iter().copied().map(Dinero::centimos).collect();
        let cobrado = cuenta(&dineros, medio).unwrap();
        let hay = serde_json::json!({
            "importes": importes,
            "gramos": gramos,
            "monto_exacto": cobrado.monto_exacto.en_centimos(),
            "redondeo": cobrado.redondeo.en_centimos(),
            "total": cobrado.total.en_centimos(),
        });
        assert_eq!(hay, caso["esperado"], "{}", caso["id"]);
    }
}

/// Las dos tablas de `valores.md`, con la papa a S/ 3.50 el kilo.
#[test]
fn ca_01_las_tablas_de_la_papa() {
    for (gramos, importe) in [
        (100, 35),
        (250, 88),
        (500, 175),
        (750, 263),
        (1_000, 350),
        (1_250, 438),
        (2_500, 875),
        (677, 237),
        (150, 53),
        (157, 55),
        (2, 1),
    ] {
        assert_eq!(peso(gramos, 350), Some(importe), "{gramos} g");
    }
    for (pide, gramos) in [
        (50, 143),
        (100, 286),
        (150, 429),
        (200, 571),
        (300, 857),
        (500, 1_429),
        (1_000, 2_857),
    ] {
        assert_eq!(monto(pide, 350), Some(gramos), "{pide} céntimos");
    }
    // CO-04, y S/ 0.10 de azafrán.
    assert_eq!(monto(500, 2_200), Some(227));
    assert_eq!(monto(10, 900_000), Some(1));
}

/// De 1 a 999 999 gramos, con precio, y nunca S/ 0.00.
#[test]
fn ca_07_los_topes_de_una_linea_por_peso() {
    for (gramos, precio, importe) in [
        (GRAMOS, 1, 1_000),
        (GRAMOS, 350, 350_000),
        // 999 999 × 9 999 999 ÷ 1 000 = 9 999 989 000.001: el tope de la venta es otro.
        (GRAMOS, MONTO, 9_999_989_000),
        (1, 500, 1),
        (1, MONTO, 10_000),
        (500, 1, 1),
    ] {
        assert_eq!(peso(gramos, precio), Some(importe), "{gramos} g a {precio}");
    }
    for (gramos, precio) in [
        (0, 350),
        (-1, 350),
        (-5, 350),
        (i64::MIN, 350),
        (GRAMOS + 1, 350),
        (i64::MAX, 350),
        // Saldría S/ 0.00.
        (1, 350),
        (1, 499),
        (499, 1),
        (1, 0),
        (677, 0),
        (677, -1),
        (677, -350),
        (-677, -350),
        (GRAMOS, i64::MIN),
    ] {
        assert_eq!(peso(gramos, precio), None, "{gramos} g a {precio}");
    }
    // El importe más grande que cabe, y uno que ya no.
    assert_eq!(peso(1_000, i64::MAX), Some(i64::MAX));
    assert_eq!(peso(1_001, i64::MAX), None);
}

/// El monto va de S/ 0.01 a S/ 99 999.99, y sus gramos no pasan de 999 999.
#[test]
fn ca_07_los_topes_de_una_linea_por_monto() {
    for (pide, precio, gramos) in [
        (1, 350, 3),
        (1, 1, 1_000),
        (1, MONTO, 1),
        (MONTO, MONTO, 1_000),
        // 9 999 999 × 1 000 ÷ 10 000 = 999 999.9 sube a un millón; con un céntimo más de precio, no.
        (MONTO, 10_001, 999_900),
        (9_999_990, 10_000, GRAMOS),
        // 999 999.4 baja y 999 999.5 sube.
        (9_999_994, 10_000, GRAMOS),
        (999_999, 1_000, GRAMOS),
        (999, 1, 999_000),
    ] {
        let hay = monto(pide, precio);
        assert_eq!(hay, Some(gramos), "{pide} céntimos a {precio}");
    }
    for (pide, precio) in [
        (0, 350),
        (-1, 350),
        (-5, 350),
        (i64::MIN, 350),
        (MONTO + 1, 350_000),
        (MONTO + 1, MONTO),
        (i64::MAX, i64::MAX),
        (200, 0),
        (200, -1),
        (200, -350),
        (-200, -350),
        (0, 0),
        // Serían demasiados gramos.
        (9_999_995, 10_000),
        (MONTO, 10_000),
        (1_000, 1),
        (1_000_000, 1_000),
        (MONTO, 1),
    ] {
        assert_eq!(monto(pide, precio), None, "{pide} céntimos a {precio}");
    }
}

#[test]
fn ca_07_los_topes_de_un_monto_pedido() {
    for centimos in [1, 5, 305, MONTO - 1, MONTO] {
        assert_eq!(pedido(centimos), Some(centimos));
    }
    for centimos in [0, -1, -5, MONTO + 1, 99_999_999, i64::MIN, i64::MAX] {
        assert_eq!(pedido(centimos), None, "{centimos}");
    }
}

/// 571 g y «2 soles» dan los mismos números, y el importe de un monto no se recalcula: por su
/// peso, S/ 5.00 de queso serían S/ 4.99.
#[test]
fn ca_01_un_monto_y_su_peso_no_siempre_dan_lo_mismo() {
    assert_eq!((peso(571, 350), monto(200, 350)), (Some(200), Some(571)));
    assert_eq!(monto(500, 2_200), Some(227));
    assert_eq!(peso(227, 2_200), Some(499));
}
