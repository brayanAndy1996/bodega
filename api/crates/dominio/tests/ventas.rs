//! Spec 006: lo que se cobra por una venta (CA-1). Los ejemplos salen de `vectores/calculo.json`
//! y de las tablas de `contrato/valores.md`. Spec 010, CA-1: fiar cobra el monto exacto.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::Dinero;
use dominio::ventas::{LINEAS_MAXIMAS, Medio, cuenta, por_unidad};
use serde_json::Value;

const MEDIOS: [Medio; 4] = [
    Medio::Efectivo,
    Medio::YapePlin,
    Medio::Tarjeta,
    Medio::Fiado,
];

/// El tope del monto exacto: S/ 999 999.99.
const TOPE: i64 = 99_999_999;

fn importe(cantidad: i64, precio: i64) -> Option<i64> {
    por_unidad(cantidad, Dinero::centimos(precio)).map(Dinero::en_centimos)
}

/// `(monto exacto, redondeo, total)`.
fn cobro(importes: &[i64], medio: Medio) -> Option<(i64, i64, i64)> {
    let importes: Vec<Dinero> = importes.iter().copied().map(Dinero::centimos).collect();
    let cuenta = cuenta(&importes, medio)?;
    Some((
        cuenta.monto_exacto.en_centimos(),
        cuenta.redondeo.en_centimos(),
        cuenta.total.en_centimos(),
    ))
}

#[test]
fn ca_01_los_vectores_de_la_venta() {
    let ruta = format!(
        "{}/../../../vectores/calculo.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let json: Value = serde_json::from_str(&std::fs::read_to_string(ruta).unwrap()).unwrap();
    let casos: Vec<&Value> = json["casos"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|caso| caso["regla"] == "venta")
        .collect();
    assert_eq!(casos.len(), 214);
    for caso in casos {
        let medio = match caso["entrada"]["medio"].as_str().unwrap() {
            "efectivo" => Medio::Efectivo,
            "yape_plin" => Medio::YapePlin,
            "tarjeta" => Medio::Tarjeta,
            "fiado" => Medio::Fiado,
            otro => panic!("medio desconocido: {otro}"),
        };
        let importes: Vec<i64> = caso["entrada"]["lineas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| importe(l[0].as_i64().unwrap(), l[1].as_i64().unwrap()).unwrap())
            .collect();
        let esperado = |campo: &str| caso["esperado"][campo].as_i64().unwrap();
        assert_eq!(
            cobro(&importes, medio),
            Some((
                esperado("monto_exacto"),
                esperado("redondeo"),
                esperado("total")
            )),
            "{caso}"
        );
    }
}

/// CO-01 por unidad y CO-08, y de CO-02 el redondeo.
#[test]
fn ca_01_los_casos_de_oro() {
    let co_01 = [(1, 450, 450), (3, 300, 900), (5, 30, 150)];
    for (cantidad, precio, esperado) in co_01 {
        assert_eq!(importe(cantidad, precio), Some(esperado));
    }
    let suma = cobro(&[450, 900, 150], Medio::Efectivo);
    assert_eq!(suma, Some((1500, 0, 1500)));
    assert_eq!(importe(2, 560), Some(1120));
    for (medio, esperado) in MEDIOS
        .into_iter()
        .zip([(7, 230), (0, 237), (0, 237), (0, 237)])
    {
        let (redondeo, total) = esperado;
        assert_eq!(cobro(&[237], medio), Some((237, redondeo, total)));
    }
}

#[test]
fn ca_01_la_cantidad_va_de_1_a_9999_y_el_precio_no_es_negativo() {
    for (cantidad, precio, esperado) in [
        (1, 30, 30),
        (9_999, 30, 299_970),
        (9_999, 9_999_999, 99_989_990_001),
        (1, 0, 0),
        (1, i64::MAX, i64::MAX),
        // El mayor que cabe: 9 999 × 922 429 446 630 141 = 9 223 372 036 854 779 859 ya no.
        (9_999, 922_429_446_630_140, 9_223_372_036_854_769_860),
    ] {
        let hay = importe(cantidad, precio);
        assert_eq!(hay, Some(esperado), "{cantidad} × {precio}");
    }
    for (cantidad, precio) in [
        (0, 30),
        (-1, 30),
        (-3, 30),
        (10_000, 30),
        (999_999_999, 30),
        (i64::MIN, 30),
        (i64::MAX, 30),
        (1, -1),
        (1, i64::MIN),
        // Dos negativos no se compensan.
        (-1, -30),
        // No cabe.
        (2, i64::MAX),
        (9_999, 922_429_446_630_141),
    ] {
        assert_eq!(importe(cantidad, precio), None, "{cantidad} × {precio}");
    }
}

#[test]
fn ca_01_una_venta_tiene_de_1_a_200_lineas() {
    assert_eq!(LINEAS_MAXIMAS, 200);
    for medio in MEDIOS {
        assert_eq!(cobro(&[], medio), None, "{medio:?}");
        assert_eq!(cobro(&[10; 200], medio), Some((2000, 0, 2000)));
        assert_eq!(cobro(&[10; 201], medio), None, "{medio:?}");
    }
}

/// Si se cobraría S/ 0.00 no hay venta. En efectivo pasa con menos de 10 céntimos.
#[test]
fn ca_01_en_cero_no_hay_venta() {
    for (importes, efectivo, otro) in [
        (&[0][..], None, None),
        (&[0, 0], None, None),
        (&[1], None, Some((1, 0, 1))),
        (&[5], None, Some((5, 0, 5))),
        (&[9], None, Some((9, 0, 9))),
        (&[4, 5], None, Some((9, 0, 9))),
        (&[10], Some((10, 0, 10)), Some((10, 0, 10))),
        (&[5, 5], Some((10, 0, 10)), Some((10, 0, 10))),
        (&[19], Some((19, 9, 10)), Some((19, 0, 19))),
        (&[0, 450], Some((450, 0, 450)), Some((450, 0, 450))),
    ] {
        for (medio, esperado) in MEDIOS.into_iter().zip([efectivo, otro, otro, otro]) {
            assert_eq!(cobro(importes, medio), esperado, "{importes:?} {medio:?}");
        }
    }
}

/// El tope es del monto exacto: bajar a la decena no hace entrar lo que se pasa.
#[test]
fn ca_01_el_monto_llega_hasta_999999_99() {
    for (medio, redondeo, total) in [
        (Medio::Efectivo, 9, 99_999_990),
        (Medio::YapePlin, 0, TOPE),
        (Medio::Tarjeta, 0, TOPE),
        (Medio::Fiado, 0, TOPE),
    ] {
        let justo = Some((TOPE, redondeo, total));
        assert_eq!(cobro(&[TOPE], medio), justo, "{medio:?}");
        assert_eq!(cobro(&[TOPE - 1, 1], medio), justo, "{medio:?}");
        for importes in [
            &[TOPE + 1][..],
            &[TOPE, 1],
            &[TOPE, 6],
            &[i64::MAX],
            // Al sumar no caben, y dan la vuelta hasta un número que parece bueno.
            &[i64::MAX, i64::MAX],
            &[i64::MAX, i64::MAX, 452],
        ] {
            assert_eq!(cobro(importes, medio), None, "{importes:?} {medio:?}");
        }
    }
}

#[test]
fn ca_01_un_importe_negativo_no_se_compensa() {
    for medio in MEDIOS {
        for importes in [
            &[-1][..],
            &[-450],
            &[450, -1],
            &[-10, 450],
            &[TOPE + 10, -10],
            &[i64::MIN, 450],
            &[i64::MIN, i64::MIN, 450],
        ] {
            assert_eq!(cobro(importes, medio), None, "{importes:?} {medio:?}");
        }
    }
}
