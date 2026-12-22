//! CA-2 de la spec 002: qué celular, nombre y PIN se aceptan. Los ejemplos y los
//! totales salen de `contrato/valores.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use dominio::acceso::{Celular, NombreBodega, PinRechazado, revisar_pin_nuevo, tiene_forma_de_pin};

/// Las cifras aceptadas. `Celular` no tiene `Debug` a propósito.
fn celular(texto: &str) -> Option<String> {
    Celular::leer(texto).map(|c| c.cifras().to_owned())
}

fn nombre(texto: &str) -> Option<String> {
    NombreBodega::leer(texto).map(|n| n.texto().to_owned())
}

fn revisar(pin: &str, celular: &str) -> Result<(), PinRechazado> {
    revisar_pin_nuevo(pin, &Celular::leer(celular).unwrap())
}

#[test]
fn ca_02_celulares_que_sirven() {
    for texto in [
        "987654321",
        "987 654 321",
        "+51 987 654 321",
        "51987654321",
        "+51-987-654-321",
        "(+51) 987.654.321",
        // Espacios de cualquier tipo: duro, fino y tabulador.
        "\u{a0}987\u{2009}654\t321 ",
    ] {
        assert_eq!(celular(texto).as_deref(), Some("987654321"), "{texto:?}");
    }
}

#[test]
fn ca_02_celulares_rechazados() {
    for texto in [
        "",
        "+51",
        "98765432",
        "9876543210",
        "887654321",
        "51987654",
        "0051987654321",
        "+5151987654321",
        "987654321a",
        "\u{ff19}87654321",
        // Con 11 cifras, solo se quita 51.
        "52987654321",
        "+987654321",
    ] {
        assert_eq!(celular(texto), None, "{texto:?}");
    }
}

#[test]
fn ca_02_nombres_que_sirven() {
    let cuarenta = "ñ".repeat(40);
    for (texto, esperado) in [
        ("  Bodega   inventada  ", "Bodega inventada"),
        ("Bodega inventada", "Bodega inventada"),
        ("ñ", "ñ"),
        ("7", "7"),
        ("¡Ñ!", "¡Ñ!"),
        (cuarenta.as_str(), cuarenta.as_str()),
    ] {
        assert_eq!(nombre(texto).as_deref(), Some(esperado), "{texto:?}");
    }
    // El tope se mide sin los espacios de sobra: aquí llegan 46 caracteres.
    let con_espacios = format!("  {}    {}  ", "ñ".repeat(19), "a".repeat(20));
    let esperado = format!("{} {}", "ñ".repeat(19), "a".repeat(20));
    assert_eq!(nombre(&con_espacios), Some(esperado));
}

#[test]
fn ca_02_nombres_rechazados() {
    let largo = "ñ".repeat(41);
    for texto in [
        "",
        "   ",
        "¡!",
        largo.as_str(),
        "Bodega\u{0}inventada",
        "Bodega\u{7}inventada",
        "Bodega \u{7f}",
    ] {
        assert_eq!(nombre(texto), None, "{texto:?}");
    }
}

/// Spec 004, CA-6: las marcas invisibles ya no rechazan el nombre de la bodega; se quitan.
#[test]
fn ca_06_004_el_nombre_de_la_bodega_pierde_las_marcas_invisibles() {
    let cuarenta = "ñ".repeat(40);
    let con_marcas = format!("\u{202e}{}\u{200b}{} ", "ñ".repeat(20), "ñ".repeat(20));
    for (texto, esperado) in [
        ("Bodega\u{200b} Rosa", "Bodega Rosa"),
        ("\u{202e}Bodega\u{feff}", "Bodega"),
        ("Bodega\u{3164}Rosa", "Bodega Rosa"),
        (" \u{ffa0}Bodega \u{115f} \u{1160}Rosa ", "Bodega Rosa"),
        (con_marcas.as_str(), cuarenta.as_str()),
    ] {
        assert_eq!(nombre(texto).as_deref(), Some(esperado), "{texto:?}");
    }
    let largo = format!("\u{200b}{}", "ñ".repeat(41));
    for texto in ["\u{200b}", "\u{3164}\u{3164}", "¡\u{200d}!", largo.as_str()] {
        assert_eq!(nombre(texto), None, "{texto:?}");
    }
}

#[test]
fn ca_02_un_pin_son_seis_cifras_ascii() {
    // Un PIN fácil también tiene forma de PIN: el ingreso no mira la lista.
    for pin in ["480216", "000000", "123456"] {
        assert!(tiene_forma_de_pin(pin), "{pin}");
    }
    for pin in [
        "",
        "48021",
        "4802160",
        "48021a",
        " 48021",
        "480216 ",
        "+48021",
        "-48021",
        "48.216",
        "48021\u{ff16}",
        "\u{664}80216",
        // Dos letras ñ y dos cifras: 6 bytes, 4 caracteres.
        "ññ16",
    ] {
        assert!(!tiene_forma_de_pin(pin), "{pin:?}");
        assert_eq!(
            revisar(pin, "900480317"),
            Err(PinRechazado::Invalido),
            "{pin:?}"
        );
    }
}

#[test]
fn ca_02_pin_que_sirven_y_pin_faciles() {
    for pin in ["480216", "123457", "112234", "135790"] {
        assert_eq!(revisar(pin, "900480317"), Ok(()), "{pin}");
    }
    for pin in [
        "000000", "123456", "890123", "987654", "210987", "121212", "480480", "112233", "111222",
        "147258", "258369", "147369", "159357", "159753", "789456", "456123", "123321", "480317",
    ] {
        assert_eq!(revisar(pin, "900480317"), Err(PinRechazado::Facil), "{pin}");
    }
    // Las últimas cifras solo importan en el celular propio, escrito como sea.
    assert_eq!(revisar("480317", "987654321"), Ok(()));
    assert_eq!(
        revisar("480317", "+51 900-480-317"),
        Err(PinRechazado::Facil)
    );
}

/// Los PIN fáciles, armados regla por regla en vez de preguntar PIN por PIN.
/// Un guion aparte en Python da los mismos totales: 2198 sin contar el celular.
fn faciles(ultimas_del_celular: &str) -> BTreeSet<String> {
    let mut lista: BTreeSet<String> = [
        "147258", "258369", "147369", "159357", "159753", "789456", "456123", "123321",
    ]
    .map(str::to_owned)
    .into();
    lista.insert(ultimas_del_celular.to_owned());
    for inicio in 0..10 {
        lista.insert("01234567890123456789"[inicio..inicio + 6].to_owned());
        lista.insert("98765432109876543210"[inicio..inicio + 6].to_owned());
    }
    for n in 0..100 {
        let [a, b] = [n / 10, n % 10];
        lista.insert(format!("{a}{b}{a}{b}{a}{b}"));
        lista.insert(format!("{a}{a}{a}{b}{b}{b}"));
    }
    for n in 0..1000 {
        let [a, b, c] = [n / 100, n / 10 % 10, n % 10];
        lista.insert(format!("{a}{b}{c}{a}{b}{c}"));
        lista.insert(format!("{a}{a}{b}{b}{c}{c}"));
    }
    lista
}

#[test]
fn ca_02_del_millon_se_rechazan_2199() {
    for (texto, ultimas, total) in [("900480317", "480317", 2199), ("987654321", "654321", 2198)] {
        let celular = Celular::leer(texto).unwrap();
        let rechazados: BTreeSet<String> = (0..1_000_000)
            .map(|n| format!("{n:06}"))
            .filter(|pin| revisar_pin_nuevo(pin, &celular) == Err(PinRechazado::Facil))
            .collect();
        let esperados = faciles(ultimas);
        let distintos: Vec<_> = rechazados.symmetric_difference(&esperados).collect();
        assert!(distintos.is_empty(), "no coinciden: {distintos:?}");
        assert_eq!(rechazados.len(), total);
    }
}
