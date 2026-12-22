//! Spec 005: costo, topes y proveedor (CA-1 a CA-3 y CA-13). Los ejemplos salen de
//! `contrato/valores.md`, y el costo, de `vectores/calculo.json`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::Costo;
use dominio::stock::{
    Compra, Proveedor, cantidad_contada, cantidad_que_llega, costo_de, lo_pagado, uno,
};
use serde_json::Value;

/// Lo que cuestan `cantidad` si `llego` costó `pagado`, en céntimos.
fn costo(cantidad: i64, pagado: i64, llego: i64) -> Option<i64> {
    let compra = Compra {
        pagado: Costo::centimos(pagado),
        cantidad: llego,
    };
    costo_de(cantidad, compra).map(Costo::en_centimos)
}

fn proveedor(texto: &str) -> Option<String> {
    Proveedor::leer(texto).map(|p| p.texto().to_owned())
}

// --- Costo ---

#[test]
fn ca_01_los_vectores_del_costo() {
    let ruta = format!(
        "{}/../../../vectores/calculo.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let json: Value = serde_json::from_str(&std::fs::read_to_string(ruta).unwrap()).unwrap();
    let casos: Vec<&Value> = json["casos"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|caso| caso["regla"] == "costo")
        .collect();
    assert_eq!(casos.len(), 211);
    for caso in casos {
        let entrada = |campo: &str| caso["entrada"][campo].as_i64().unwrap();
        assert_eq!(
            costo(entrada("cantidad"), entrada("pagado"), entrada("llego")),
            caso["esperado"]["costo"].as_i64(),
            "{caso}"
        );
    }
}

#[test]
fn ca_01_sin_resultado() {
    for (cantidad, pagado, llego) in [
        (-1, 1000, 3),
        (i64::MIN, 1000, 3),
        (1, -1, 3),
        (1, i64::MIN, 3),
        (1, 1000, 0),
        (0, 0, 0),
        (1, 1000, -3),
        // Dos negativos no se compensan.
        (-1, -1000, 3),
        (1, -1000, -3),
        // No cabe.
        (i64::MAX, 2, 1),
        (i64::MAX, i64::MAX, 1),
        // Solo deja de caber al redondear: da el mayor entero y medio.
        (439_125_228_929, 42_007_935, 2),
    ] {
        assert_eq!(
            costo(cantidad, pagado, llego),
            None,
            "{cantidad} × {pagado} ÷ {llego}"
        );
    }
}

#[test]
fn ca_01_en_los_bordes_si_hay_resultado() {
    for (cantidad, pagado, llego, esperado) in [
        (0, 0, 1, 0),
        (5, 0, 3, 0),
        (i64::MAX, 1, 1, i64::MAX),
        (i64::MAX, i64::MAX, i64::MAX, i64::MAX),
        (1, i64::MAX, i64::MAX, 1),
        // 4 611 686 018 427 387 903.5: la mitad sube.
        (1, i64::MAX, 2, 4_611_686_018_427_387_904),
        // Con un divisor impar no hay mitad justa: 2/3 sube y 1/3 baja.
        (1, 2, 3, 1),
        (1, 1, 3, 0),
        (1, 1, i64::MAX, 0),
    ] {
        assert_eq!(
            costo(cantidad, pagado, llego),
            Some(esperado),
            "{cantidad} × {pagado} ÷ {llego}"
        );
    }
}

/// `valores.md`, tabla «Costo»: lo que se muestra y lo que se gana con cada uno.
#[test]
fn ca_02_la_tabla_del_costo() {
    for (pagado, llego, por_kilo, precio, cuesta, gana) in [
        (1000, 50, false, 30, 20, 10),
        (1000, 3, false, 350, 333, 17),
        (1000, 12, false, 100, 83, 17),
        (4500, 20_000, true, 350, 225, 125),
        (1750, 50, false, 30, 35, -5),
        (1500, 50, false, 30, 30, 0),
        (30, 100, false, 10, 0, 10),
    ] {
        let de_uno = costo(uno(por_kilo), pagado, llego).unwrap();
        assert_eq!(
            (de_uno, precio - de_uno),
            (cuesta, gana),
            "{pagado}/{llego}"
        );
    }
    // Las tres gaseosas juntas cuestan lo que se pagó.
    assert_eq!(costo(3, 1000, 3), Some(1000));
}

#[test]
fn ca_03_co_05_el_costo_pasa_a_4_20() {
    assert_eq!(costo(1, 380, 1), Some(380));
    assert_eq!(costo(1, 4200, 10), Some(420));
    assert_eq!(costo(3, 4200, 10), Some(1260));
}

#[test]
fn ca_02_uno_es_una_unidad_o_mil_gramos() {
    assert_eq!(uno(false), 1);
    assert_eq!(uno(true), 1000);
}

// --- Topes ---

/// Comprueba que `leer` acepta de `minimo` a `maximo` y nada más.
fn acepta_solo(leer: impl Fn(i64) -> Option<i64>, minimo: i64, maximo: i64) {
    for valor in [minimo, minimo + 1, 46, maximo - 1, maximo] {
        assert_eq!(leer(valor), Some(valor), "{valor}");
    }
    for valor in [i64::MIN, -46, minimo - 1, maximo + 1, i64::MAX] {
        assert_eq!(leer(valor), None, "{valor}");
    }
}

#[test]
fn ca_13_lo_que_llega_de_una_vez() {
    acepta_solo(|n| cantidad_que_llega(n, false), 1, 9_999);
    acepta_solo(|n| cantidad_que_llega(n, true), 1, 999_999);
}

#[test]
fn ca_13_lo_que_hay_al_contar() {
    acepta_solo(|n| cantidad_contada(n, false), 0, 99_999);
    acepta_solo(|n| cantidad_contada(n, true), 0, 9_999_999);
}

#[test]
fn ca_13_lo_pagado_va_de_un_centimo_a_99999_99() {
    acepta_solo(|n| lo_pagado(n).map(Costo::en_centimos), 1, 9_999_999);
}

// --- Proveedor ---

#[test]
fn ca_13_el_proveedor_se_limpia_como_un_nombre() {
    for (texto, esperado) in [
        ("  Distribuidora   de ejemplo ", "Distribuidora de ejemplo"),
        ("Doña\u{200b} Inventada", "Doña Inventada"),
        ("Molino\u{3164}inventado", "Molino inventado"),
        ("\tMolino\nInventado\r\n", "Molino Inventado"),
        ("7", "7"),
        ("¡Ñ!", "¡Ñ!"),
    ] {
        assert_eq!(proveedor(texto).as_deref(), Some(esperado), "{texto:?}");
    }
}

#[test]
fn ca_13_el_proveedor_tiene_60_caracteres_como_maximo() {
    let sesenta = "ñ".repeat(60);
    assert_eq!(proveedor(&sesenta), Some(sesenta.clone()));
    assert_eq!(proveedor(&format!("  {sesenta}\u{200b} ")), Some(sesenta));
    assert_eq!(proveedor(&"ñ".repeat(61)), None);
}

#[test]
fn ca_13_proveedores_rechazados() {
    for texto in [
        "",
        "   ",
        "\u{3164}",
        "\u{200b}\u{200b}",
        "\u{1f69a}",
        "¡!",
        "Molino\u{0}",
        "Molino\u{7f}",
    ] {
        assert_eq!(proveedor(texto), None, "{texto:?}");
    }
}
