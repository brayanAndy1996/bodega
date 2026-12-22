//! Spec 004: qué código, nombre y precio de producto se aceptan (CA-3 a CA-6). Los ejemplos
//! salen de `contrato/valores.md` y de `vectores/codigos.json`, que se escribe a mano; los
//! códigos propios que no están ahí se calcularon con un guion aparte en Python.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::productos::{Codigo, NombreProducto, precio_de_venta};
use serde_json::Value;

/// La bodega `0b0de6a0-0000-4000-8000-00000000000a` de `valores.md`.
const BODEGA: u128 = 0x0b0d_e6a0_0000_4000_8000_0000_0000_000a;

fn codigo(texto: &str) -> Option<String> {
    Codigo::leer(texto).map(|c| c.cifras().to_owned())
}

fn propio(bodega: u128, numero: u32) -> Option<String> {
    Codigo::propio(bodega, numero).map(|c| c.cifras().to_owned())
}

fn nombre(texto: &str) -> Option<String> {
    NombreProducto::leer(texto).map(|n| n.texto().to_owned())
}

/// Los casos de una lista de `vectores/codigos.json`.
fn vectores(lista: &str) -> Vec<Value> {
    let ruta = format!(
        "{}/../../../vectores/codigos.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let texto = std::fs::read_to_string(&ruta).expect("falta vectores/codigos.json");
    let json: Value = serde_json::from_str(&texto).unwrap();
    json[lista].as_array().unwrap().clone()
}

// --- Código ---

#[test]
fn ca_03_los_vectores_de_lectura() {
    let casos = vectores("leer");
    assert!(casos.len() >= 22, "faltan casos: {}", casos.len());
    for caso in casos {
        let texto = caso["texto"].as_str().unwrap();
        assert_eq!(
            codigo(texto).as_deref(),
            caso["codigo"].as_str(),
            "{texto:?}"
        );
    }
}

#[test]
fn ca_04_los_vectores_del_codigo_propio() {
    let casos = vectores("propio");
    assert!(casos.len() >= 8, "faltan casos: {}", casos.len());
    for caso in casos {
        let bodega = caso["bodega"].as_str().unwrap().replace('-', "");
        let bodega = u128::from_str_radix(&bodega, 16).unwrap();
        let numero = u32::try_from(caso["numero"].as_u64().unwrap()).unwrap();
        assert_eq!(
            propio(bodega, numero).as_deref(),
            caso["codigo"].as_str(),
            "{caso}"
        );
    }
}

#[test]
fn ca_04_el_codigo_propio_en_los_extremos() {
    for (bodega, numero, esperado) in [
        (0, 999_999, Some("2000009999990")),
        // El mayor identificador termina, en decimal, en 11455.
        (u128::MAX, 1, Some("2114550000019")),
        (BODEGA, 20, Some("2413860000208")),
        (BODEGA, 1_000_001, None),
        (BODEGA, u32::MAX, None),
    ] {
        assert_eq!(
            propio(bodega, numero).as_deref(),
            esperado,
            "{bodega} {numero}"
        );
    }
}

#[test]
fn ca_03_se_quitan_espacios_guiones_y_marcas_de_cualquier_tipo() {
    for texto in [
        "775\u{a0}1271\u{2009}021975",
        "\t7751271021975\n",
        "775\u{2010}1271\u{2013}021\u{2014}975",
        "775\u{2212}1271021975",
        "\u{feff}775\u{200b}1271021975\u{202c}",
    ] {
        assert_eq!(codigo(texto).as_deref(), Some("7751271021975"), "{texto:?}");
    }
}

#[test]
fn ca_03_solo_8_12_o_13_cifras_ascii() {
    // Todo ceros tiene el dígito de control bien a cualquier largo: aquí solo decide el largo.
    for largo in 1..=30 {
        let esperado = match largo {
            8 => Some("0".repeat(8)),
            12 | 13 => Some("0".repeat(13)),
            _ => None,
        };
        assert_eq!(codigo(&"0".repeat(largo)), esperado, "{largo} cifras");
    }
    // Un EAN-13 con las cifras de otro alfabeto, y con una letra del largo justo.
    for texto in [
        "\u{667}751271021975",
        "775127102197\u{665}",
        "a751271021975",
        "ñ51271021975",
        "-",
        "\u{200b}",
    ] {
        assert_eq!(codigo(texto), None, "{texto:?}");
    }
}

#[test]
fn ca_03_de_las_diez_cifras_finales_solo_vale_la_de_control() {
    for (sin_control, control, guardado) in [
        ("775127102197", 5, "7751271021975"),
        ("03600029145", 2, "0036000291452"),
        ("9638507", 4, "96385074"),
        ("241386000001", 7, "2413860000017"),
    ] {
        for cifra in 0..10 {
            let texto = format!("{sin_control}{cifra}");
            let esperado = (cifra == control).then(|| guardado.to_owned());
            assert_eq!(codigo(&texto), esperado, "{texto}");
        }
    }
}

#[test]
fn ca_05_los_que_empiezan_en_2_son_de_tienda() {
    for (texto, de_tienda) in [
        ("2000000000015", true),
        ("20000004", true),
        ("2413860000017", true),
        ("7751271021975", false),
        // Un UPC-A empieza en 0 ya guardado.
        ("036000291452", false),
        ("96385074", false),
    ] {
        let leido = Codigo::leer(texto).unwrap();
        assert_eq!(leido.es_de_tienda(), de_tienda, "{texto}");
    }
    // Uno de 12 cifras que empieza en 2 pasa a empezar en 0: ya no es de tienda.
    let doce = Codigo::leer("200000000004").unwrap();
    assert_eq!(doce.cifras(), "0200000000004");
    assert!(!doce.es_de_tienda());
    assert!(Codigo::propio(BODEGA, 1).unwrap().es_de_tienda());
}

// --- Nombre ---

#[test]
fn ca_06_nombres_que_quedan_limpios() {
    for (texto, esperado) in [
        ("  Leche   Gloria ", "Leche Gloria"),
        ("Leche\u{200b} Gloria", "Leche Gloria"),
        ("\u{202e}Gloria", "Gloria"),
        ("Pan\u{3164}francés", "Pan francés"),
        (
            "Pan \u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
            "Pan \u{1f468}\u{1f469}\u{1f467}",
        ),
        ("Leche Gloria 400 g", "Leche Gloria 400 g"),
        ("¡Ñ!", "¡Ñ!"),
        ("7", "7"),
        ("\tLeche\nGloria\r\n", "Leche Gloria"),
    ] {
        assert_eq!(nombre(texto).as_deref(), Some(esperado), "{texto:?}");
    }
}

#[test]
fn ca_06_cada_marca_invisible_se_quita_y_cada_relleno_es_un_espacio() {
    for marca in [
        '\u{ad}',
        '\u{600}',
        '\u{61c}',
        '\u{180e}',
        '\u{200b}',
        '\u{200d}',
        '\u{200f}',
        '\u{202a}',
        '\u{2060}',
        '\u{2066}',
        '\u{feff}',
        '\u{fff9}',
        '\u{110bd}',
        '\u{e0001}',
        '\u{e007f}',
    ] {
        let texto = format!("{marca}Pan{marca}ñ{marca}");
        assert_eq!(nombre(&texto).as_deref(), Some("Panñ"), "{marca:?}");
    }
    for relleno in ['\u{115f}', '\u{1160}', '\u{3164}', '\u{ffa0}'] {
        let texto = format!("{relleno}Pan{relleno}{relleno}ñ{relleno}");
        assert_eq!(nombre(&texto).as_deref(), Some("Pan ñ"), "{relleno:?}");
    }
}

#[test]
fn ca_06_el_tope_de_60_se_mide_ya_limpio() {
    let sesenta = "ñ".repeat(60);
    let rodeado = format!("   {}\u{200b}{}  \u{feff} ", "ñ".repeat(30), "ñ".repeat(30));
    assert_eq!(nombre(&sesenta), Some(sesenta.clone()));
    assert_eq!(nombre(&rodeado), Some(sesenta.clone()));
    // El espacio de en medio cuenta.
    let justo = format!("{}   {}", "a".repeat(29), "b".repeat(30));
    let esperado = format!("{} {}", "a".repeat(29), "b".repeat(30));
    assert_eq!(nombre(&justo), Some(esperado));
    let pasado = format!("{} {}", "a".repeat(30), "b".repeat(30));
    for texto in [pasado, "ñ".repeat(61)] {
        assert_eq!(nombre(&texto), None, "{texto:?}");
    }
}

#[test]
fn ca_06_nombres_rechazados() {
    for texto in [
        "",
        "   ",
        "\u{3164}",
        "\u{200b}\u{200b}",
        "\u{1f35e}",
        "¡!",
        "Pan\u{0}",
        "Pan\u{7}",
        "Pan\u{7f}",
        "Pan\u{9b}",
    ] {
        assert_eq!(nombre(texto), None, "{texto:?}");
    }
}

// --- Precio ---

#[test]
fn ca_06_el_precio_va_de_un_centimo_a_99999_99() {
    for centimos in [1, 450, 9_999_999] {
        let precio = precio_de_venta(centimos).map(dominio::Dinero::en_centimos);
        assert_eq!(precio, Some(centimos));
    }
    for centimos in [i64::MIN, -450, -1, 0, 10_000_000, i64::MAX] {
        assert_eq!(precio_de_venta(centimos), None, "{centimos}");
    }
}
