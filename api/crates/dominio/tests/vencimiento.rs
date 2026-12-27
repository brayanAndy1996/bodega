//! Spec 017: la fecha de vencimiento que queda y los topes (CA-2 y CA-3; `contrato/valores.md`,
//! «Topes» y «Al recibir»). Las filas van escritas a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::dia::Dia;
use dominio::stock::cantidad_de_aviso;
use dominio::vencimiento::{queda, vencimiento_vale};

fn dia(texto: &str) -> Option<Dia> {
    (!texto.is_empty()).then(|| Dia::leer(texto).unwrap())
}

/// CA-3, «Qué fecha queda»: había, contado, vencía, se escribe y queda. Vacío es «—».
#[test]
fn ca_03_que_fecha_queda_fila_por_fila() {
    const DIC: &str = "2026-12-24";
    const ENE: &str = "2027-01-10";
    for (habia, contado, vencia, escrita, esperada) in [
        (46, true, DIC, ENE, DIC),
        (46, true, ENE, DIC, DIC),
        (46, true, DIC, "", DIC),
        (46, true, "", ENE, ENE),
        (0, true, DIC, ENE, ENE),
        (0, true, DIC, "", ""),
        (-2, true, DIC, "", ""),
        (0, false, DIC, ENE, DIC),
        (-3, false, DIC, ENE, DIC),
        // La regla escrita bajo la tabla: la más próxima, también sin contar y con algo.
        (-2, true, DIC, ENE, ENE),
        (0, true, "", "", ""),
        (1, true, ENE, DIC, DIC),
        (1, true, DIC, ENE, DIC),
        (0, false, "", ENE, ENE),
        (46, false, ENE, DIC, DIC),
        (46, true, "", "", ""),
    ] {
        assert_eq!(
            queda(dia(vencia), dia(escrita), habia, contado),
            dia(esperada),
            "había {habia} (contado: {contado}), vencía «{vencia}», se escribe «{escrita}»"
        );
    }
}

/// CA-2, «Topes»: de 2020-01-01 a 2099-12-31.
#[test]
fn ca_02_los_topes_de_la_fecha() {
    for (texto, vale) in [
        ("1970-01-01", false),
        ("2019-12-31", false),
        ("2020-01-01", true),
        ("2026-12-24", true),
        ("2099-12-31", true),
        ("2100-01-01", false),
        ("9999-12-31", false),
    ] {
        assert_eq!(vencimiento_vale(dia(texto).unwrap()), vale, "{texto}");
    }
}

/// CA-2, «Topes»: el mínimo va de 1 a 99 999 unidades, o a 9 999 999 gramos.
#[test]
fn ca_02_los_topes_del_minimo() {
    for (minimo, por_kilo, vale) in [
        (i64::MIN, false, false),
        (-1, false, false),
        (0, false, false),
        (1, false, true),
        (99_999, false, true),
        (100_000, false, false),
        (-1, true, false),
        (0, true, false),
        (1, true, true),
        (100_000, true, true),
        (9_999_999, true, true),
        (10_000_000, true, false),
        (i64::MAX, true, false),
    ] {
        let esperado = vale.then_some(minimo);
        assert_eq!(
            cantidad_de_aviso(minimo, por_kilo),
            esperado,
            "{minimo}, por kilo: {por_kilo}"
        );
    }
}
