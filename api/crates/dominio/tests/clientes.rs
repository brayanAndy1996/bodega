//! Spec 010, CA-7: qué nombre de cliente se acepta. Los ejemplos salen de «Crear un cliente» de
//! `contrato/valores.md`; el celular es el de `acceso` y se prueba en `acceso.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::acceso::Celular;
use dominio::clientes::NombreCliente;

/// El nombre como queda. `NombreCliente` no tiene `Debug` a propósito.
fn nombre(texto: &str) -> Option<String> {
    NombreCliente::leer(texto).map(|n| n.texto().to_owned())
}

#[test]
fn ca_07_nombres_que_sirven() {
    for (texto, esperado) in [
        ("  Sra.  Carmen ", "Sra. Carmen"),
        ("A\u{202e}na", "Ana"),
        ("Sra. Carmen del 302", "Sra. Carmen del 302"),
        ("ñ", "ñ"),
        ("7", "7"),
        // Un emoji con una letra al lado sirve.
        ("Lucía \u{1f337}", "Lucía \u{1f337}"),
        ("Don\tJulio\r\ndel 302\n", "Don Julio del 302"),
        ("=Ana", "=Ana"),
    ] {
        assert_eq!(nombre(texto).as_deref(), Some(esperado), "{texto:?}");
    }
}

#[test]
fn ca_07_nombres_rechazados() {
    for texto in [
        "",
        "   ",
        "\u{1f337}",
        "\u{1f337} \u{1f337}",
        ".",
        "¡!",
        "\u{200b}",
        "\u{202e} \u{feff}",
        "\u{3164}\u{3164}",
        "Car\u{0}men",
        "Car\u{7}men",
        "Carmen\u{7f}",
        "Carmen\u{9b}",
    ] {
        assert_eq!(nombre(texto), None, "{texto:?}");
    }
}

/// El nombre se limpia como el de una bodega: lo que no se ve no distingue a dos personas.
#[test]
fn ca_07_no_quedan_marcas_invisibles_ni_rellenos() {
    for marca in [
        '\u{ad}', '\u{200b}', '\u{200d}', '\u{202e}', '\u{2066}', '\u{feff}',
    ] {
        let texto = format!("{marca}Car{marca}{marca}men{marca}");
        assert_eq!(nombre(&texto).as_deref(), Some("Carmen"), "{marca:?}");
    }
    for relleno in ['\u{a0}', '\u{115f}', '\u{1160}', '\u{3164}', '\u{ffa0}'] {
        let texto = format!("{relleno}Don{relleno}{relleno}Julio{relleno}");
        assert_eq!(nombre(&texto).as_deref(), Some("Don Julio"), "{relleno:?}");
    }
}

/// 40 caracteres, no bytes, y ya limpio.
#[test]
fn ca_07_el_tope_de_40_se_mide_ya_limpio() {
    let cuarenta = "ñ".repeat(40);
    let rodeado = format!("  {}\u{200b}{} \u{feff} ", "ñ".repeat(20), "ñ".repeat(20));
    assert_eq!(nombre(&cuarenta), Some(cuarenta.clone()));
    assert_eq!(nombre(&rodeado), Some(cuarenta));
    // El espacio de en medio cuenta.
    let justo = format!("{}   {}", "a".repeat(19), "b".repeat(20));
    let esperado = format!("{} {}", "a".repeat(19), "b".repeat(20));
    assert_eq!(nombre(&justo), Some(esperado));
    let pasado = format!("{} {}", "a".repeat(20), "b".repeat(20));
    for texto in [pasado, "ñ".repeat(41), "a".repeat(41), "a".repeat(10_000)] {
        assert_eq!(nombre(&texto), None, "{} caracteres", texto.chars().count());
    }
}

/// Lo que ya se guardó se vuelve a leer igual: repetir el pedido es repetir.
#[test]
fn ca_07_limpiar_dos_veces_es_limpiar_una() {
    let texto = " Sra.\u{200b}  \u{3164}Carmen\t ";
    let una = nombre(texto).unwrap();
    assert_eq!(una, "Sra. Carmen");
    assert_eq!(nombre(&una), Some(una));
}

/// La fila de la tabla que trae celular, y las que no se aceptan.
#[test]
fn ca_07_el_celular_de_un_cliente() {
    let celular = |texto: &str| Celular::leer(texto).map(|c| c.cifras().to_owned());
    assert_eq!(celular("+51 987-654-321").as_deref(), Some("987654321"));
    for texto in ["", "123", "887654321"] {
        assert_eq!(celular(texto), None, "{texto:?}");
    }
}
