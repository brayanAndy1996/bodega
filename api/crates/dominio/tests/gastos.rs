//! Lo que se acepta de un gasto y qué fechas valen (spec 016, `contrato/valores.md`, «Anotar» y «Qué
//! fechas valen»). Los valores están escritos a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::Dinero;
use dominio::dia::{Dia, Mes};
use dominio::gasto::{Concepto, fecha_de_gasto_vale, monto_de_gasto};

fn dia(anio: i32, mes: i32, dia: i32) -> Dia {
    Dia { anio, mes, dia }
}

fn concepto(texto: &str) -> Option<String> {
    Concepto::leer(texto).map(|c| c.texto().to_owned())
}

/// CA-5: se limpia como el nombre de un producto y va de 1 a 40 caracteres.
#[test]
fn ca_05_conceptos_que_quedan_limpios() {
    for (texto, esperado) in [
        ("Luz", "Luz"),
        ("  Pasajes   al  mercado ", "Pasajes al mercado"),
        ("Luz\u{200b} del local", "Luz del local"),
        ("\u{202e}Agua", "Agua"),
        ("7", "7"),
    ] {
        assert_eq!(concepto(texto).as_deref(), Some(esperado), "{texto:?}");
    }
    // Cuarenta caracteres, también con tilde y con espacios de sobra, entran; uno más, no.
    let cuarenta = "ñ".repeat(40);
    assert_eq!(concepto(&cuarenta), Some(cuarenta.clone()));
    assert_eq!(
        concepto(&format!("   {cuarenta}   ")),
        Some(cuarenta.clone())
    );
    assert_eq!(concepto(&format!("{cuarenta}a")), None);
}

/// CA-5: sin letras ni números no es un concepto.
#[test]
fn ca_05_conceptos_que_no_sirven() {
    for texto in ["", "   ", "\u{200b}\u{200b}", "---", "...", "\n\t"] {
        assert_eq!(concepto(texto), None, "{texto:?}");
    }
}

/// CA-5: de S/ 0.01 a S/ 99 999.99.
#[test]
fn ca_05_montos_de_un_gasto() {
    for (centimos, esperado) in [
        (i64::MIN, None),
        (-1, None),
        (0, None),
        (1, Some(Dinero::centimos(1))),
        (8_640, Some(Dinero::centimos(8_640))),
        (9_999_999, Some(Dinero::centimos(9_999_999))),
        (10_000_000, None),
        (i64::MAX, None),
    ] {
        assert_eq!(monto_de_gasto(centimos), esperado, "{centimos}");
    }
}

/// CA-4: «Qué fechas valen», fila por fila, con sus dos bordes.
#[test]
fn ca_04_que_fechas_valen() {
    for (hoy, fecha, vale) in [
        (dia(2026, 12, 22), dia(2026, 11, 1), true),
        (dia(2026, 12, 22), dia(2026, 12, 22), true),
        (dia(2026, 12, 22), dia(2026, 10, 31), false),
        (dia(2026, 12, 22), dia(2026, 12, 23), false),
        (dia(2027, 1, 3), dia(2026, 12, 1), true),
        (dia(2027, 1, 3), dia(2027, 1, 3), true),
        (dia(2027, 1, 3), dia(2026, 11, 30), false),
        (dia(2027, 3, 1), dia(2027, 2, 1), true),
        (dia(2027, 3, 1), dia(2027, 2, 28), true),
        (dia(2027, 3, 1), dia(2027, 3, 1), true),
        (dia(2027, 3, 1), dia(2027, 1, 31), false),
        // El mismo mes de otro año no es el mes pasado, ni el año que viene.
        (dia(2027, 1, 3), dia(2025, 12, 15), false),
        (dia(2026, 12, 22), dia(2027, 1, 1), false),
    ] {
        assert_eq!(fecha_de_gasto_vale(fecha, hoy), vale, "{hoy:?} {fecha:?}");
    }
}

/// CA-5: un mes es «AAAA-MM» de un mes que existe, del año 1970 al 9999.
#[test]
fn ca_05_como_se_lee_un_mes() {
    for (texto, esperado) in [
        ("2026-12", Some((2026, 12))),
        ("1970-01", Some((1970, 1))),
        ("9999-12", Some((9999, 12))),
        ("1969-12", None),
        ("2026-00", None),
        ("2026-13", None),
        ("2026-1", None),
        ("26-12", None),
        ("2026-12-01", None),
        ("2026/12", None),
        (" 2026-12", None),
        ("+026-12", None),
        ("", None),
    ] {
        let leido = Mes::leer(texto).map(|m| (m.anio, m.mes));
        assert_eq!(leido, esperado, "{texto:?}");
    }
    assert_eq!(Mes::de(dia(2027, 1, 31)), Mes { anio: 2027, mes: 1 });
}
