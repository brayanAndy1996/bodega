//! Spec 013: qué plan permite cuántos celulares (CA-1 a CA-4) y qué modelo se guarda (CA-11). Los
//! ejemplos salen de «Qué plan tiene una bodega» y «El modelo» de `contrato/valores.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::celulares::{Modelo, Plan};

/// El modelo como queda.
fn guardado(texto: &str) -> Option<String> {
    Modelo::leer(texto).map(|m| m.texto().to_owned())
}

#[test]
fn ca_01_ca_03_el_tope_de_cada_plan() {
    for (texto, plan, tope) in [("basico", Plan::Basico, 1), ("negocio", Plan::Negocio, 5)] {
        assert_eq!(Plan::leer(texto), Some(plan), "{texto}");
        assert_eq!(plan.tope_de_celulares(), tope, "{texto}");
    }
}

/// Spec 023, CA-10 y RF-102: cuántos vendedores con acceso lleva cada plan. La prueba gratis es Negocio.
#[test]
fn ca_10_cuantos_vendedores_lleva_cada_plan() {
    for (texto, tope) in [("basico", 0), ("negocio", 10)] {
        let plan = Plan::leer(texto).unwrap();
        assert_eq!(plan.tope_de_vendedores(), tope, "{texto}");
    }
}

/// Un plan que no se conoce nunca es Negocio.
#[test]
fn ca_04_un_plan_que_no_se_conoce_no_es_ninguno() {
    for texto in [
        "",
        "Negocio",
        "BASICO",
        "básico",
        " negocio",
        "negocio\n",
        "oro",
        "5",
    ] {
        assert_eq!(Plan::leer(texto), None, "{texto:?}");
    }
}

#[test]
fn ca_11_los_modelos_de_la_tabla() {
    let a = |cuantas| "a".repeat(cuantas);
    for (llega, queda) in [
        (
            "  Samsung   SM-A145M ".to_owned(),
            "Samsung SM-A145M".to_owned(),
        ),
        ("Moto\u{202e}rola".to_owned(), "Motorola".to_owned()),
        (a(45), a(40)),
        (format!("{} bc", a(39)), a(39)),
        // Los que arma la app, tal cual.
        ("Redmi 23053RN02A".to_owned(), "Redmi 23053RN02A".to_owned()),
        (
            "Motorola moto g54".to_owned(),
            "Motorola moto g54".to_owned(),
        ),
        ("OPPO A17".to_owned(), "OPPO A17".to_owned()),
        ("Infinix".to_owned(), "Infinix".to_owned()),
    ] {
        assert_eq!(guardado(&llega), Some(queda), "{llega:?}");
    }
}

#[test]
fn ca_11_sin_nada_que_leer_no_se_guarda() {
    for llega in [
        "",
        "   ",
        "---",
        "\u{1f4f1}\u{1f4f1}",
        "Moto\0rola",
        "\0",
        "\u{200b}\u{202e}",
    ] {
        assert_eq!(guardado(llega), None, "{llega:?}");
    }
}

/// Se corta después de limpiar, y se cuentan letras, no bytes.
#[test]
fn ca_11_el_corte_en_cuarenta() {
    let a = |cuantas| "a".repeat(cuantas);
    for (que, llega, queda) in [
        ("justo 40", a(40), a(40)),
        ("41", a(41), a(40)),
        ("40, un espacio y más", format!("{} b", a(40)), a(40)),
        (
            "38, un espacio y más",
            format!("{} bcd", a(38)),
            format!("{} b", a(38)),
        ),
        ("con tilde", "ñ".repeat(45), "ñ".repeat(40)),
        ("10 000 letras", a(10_000), a(40)),
        (
            "con 50 marcas y 50 espacios delante",
            format!("{}{}Moto", "\u{200b}".repeat(50), " ".repeat(50)),
            "Moto".to_owned(),
        ),
    ] {
        assert_eq!(guardado(&llega), Some(queda), "{que}");
    }
    // Lo único que se lee queda después del corte.
    assert_eq!(guardado(&format!("{}A17", "-".repeat(40))), None);
}

/// Lo que manda una app alterada se guarda como texto cualquiera: nadie lo interpreta.
#[test]
fn ca_11_lo_raro_queda_como_texto() {
    for (llega, queda) in [
        ("<b>Moto</b>", "<b>Moto</b>"),
        ("Moto \u{1f4f1}", "Moto \u{1f4f1}"),
        ("Moto\ng54\t5G", "Moto g54 5G"),
        ("'; DROP TABLE x; --", "'; DROP TABLE x; --"),
    ] {
        assert_eq!(guardado(llega).as_deref(), Some(queda), "{llega:?}");
    }
}
