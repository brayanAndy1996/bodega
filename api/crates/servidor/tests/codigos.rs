//! Spec 020: los códigos de la app del administrador (`valores.md`, «La cuenta del administrador»; CA-1 y
//! CA-3). La hora se les pasa. Lo esperado sale de la norma RFC 6238 y de un script de Python aparte.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::CLAVE;
use comun::panel::{codigo_a_las, codigo_malo, de_base32};
use secrecy::{ExposeSecret, SecretString};
use servidor::{codigo_de_pin, paso_del_codigo, semilla};

/// La clave de los ejemplos de la norma: `12345678901234567890`.
const DE_LA_NORMA: [u8; 20] = *b"12345678901234567890";

/// Los seis de la norma, con las últimas 6 de sus 8 cifras: hora, paso y código.
const EJEMPLOS: [(u64, i64, &str); 6] = [
    (59, 1, "287082"),
    (1_111_111_109, 37_037_036, "081804"),
    (1_111_111_111, 37_037_037, "050471"),
    (1_234_567_890, 41_152_263, "005924"),
    (2_000_000_000, 66_666_666, "279037"),
    (20_000_000_000, 666_666_666, "353130"),
];

fn sal_de_cuenta() -> [u8; 16] {
    std::array::from_fn(|n| u8::try_from(n).unwrap())
}

/// La clave de los códigos: los primeros 20 bytes de `SHA-256(clave | "|totp|" | sal)`. Cambia con la
/// sal y con la clave del servidor.
#[test]
fn ca_01_la_semilla_sale_de_la_clave_del_servidor_y_de_la_sal() {
    let otra = format!("otra-{CLAVE}");
    for (clave, sal, en_base32) in [
        (CLAVE, sal_de_cuenta(), "UDTFNYHLFYQMADJECUDHBHK2DN6LCYG6"),
        (CLAVE, [0xFF; 16], "SKVTDDA3IH37BDAABOATBWGFELOAXGWC"),
        (&otra, sal_de_cuenta(), "SZSKZE3QUIGV6FMJSDNHHJJZ7LYJMZ2Q"),
    ] {
        let sale = semilla(&SecretString::from(clave.to_owned()), &sal);
        assert_eq!(sale, de_base32(en_base32), "{clave}");
    }
}

/// El montaje calcula lo mismo que la norma: si no, las demás pruebas no dirían nada.
#[test]
fn el_montaje_da_los_codigos_de_la_norma() {
    for (hora, _, codigo) in EJEMPLOS {
        assert_eq!(codigo_a_las(&DE_LA_NORMA, hora), codigo);
    }
}

#[test]
fn ca_01_los_seis_ejemplos_de_la_norma() {
    for (hora, paso, codigo) in EJEMPLOS {
        let dice = paso_del_codigo(&DE_LA_NORMA, codigo, hora);
        assert_eq!(dice, Some(paso), "a los {hora}");
    }
}

/// Vale desde 30 segundos antes hasta 30 después de los suyos, y siempre dice de qué paso es.
#[test]
fn ca_03_cada_codigo_vale_noventa_segundos() {
    let semilla = de_base32("UDTFNYHLFYQMADJECUDHBHK2DN6LCYG6");
    // Los de los pasos 59 999 999, 60 000 000 y 60 000 001, según el script.
    for (paso, codigo) in [
        (59_999_999, "407778"),
        (60_000_000, "867448"),
        (60_000_001, "760570"),
    ] {
        let empieza = u64::try_from(paso).unwrap() * 30;
        for (hora, vale) in [
            (empieza - 31, false),
            (empieza - 30, true),
            (empieza - 1, true),
            (empieza, true),
            (empieza + 29, true),
            (empieza + 30, true),
            (empieza + 59, true),
            (empieza + 60, false),
        ] {
            let dice = paso_del_codigo(&semilla, codigo, hora);
            assert_eq!(dice, vale.then_some(paso), "{codigo} a los {hora}");
        }
    }
}

/// Cerca de 1970 no hay paso anterior: no falla.
#[test]
fn ca_03_a_las_cero_horas_tampoco_falla() {
    let codigo = codigo_a_las(&DE_LA_NORMA, 0);
    assert_eq!(paso_del_codigo(&DE_LA_NORMA, &codigo, 0), Some(0));
    let malo = codigo_malo(&DE_LA_NORMA, 0);
    assert_eq!(paso_del_codigo(&DE_LA_NORMA, &malo, 0), None);
}

/// Solo las seis cifras, y solo con su clave.
#[test]
fn ca_02_lo_que_no_es_el_codigo_no_vale() {
    let (hora, paso, codigo) = EJEMPLOS[1];
    let otra = de_base32("SKVTDDA3IH37BDAABOATBWGFELOAXGWC");
    assert_eq!(paso_del_codigo(&otra, codigo, hora), None);
    let malo = codigo_malo(&DE_LA_NORMA, hora);
    for texto in [
        malo.as_str(),
        "",
        "81804",
        "0081804",
        "07081804",
        "08180",
        "-81804",
        "+81804",
        "08180a",
        "081804\0",
        "٠٨١٨٠٤",
        "０８１８０４",
    ] {
        let dice = paso_del_codigo(&DE_LA_NORMA, texto, hora);
        assert_eq!(dice, None, "{texto:?}");
    }
    assert_eq!(paso_del_codigo(&DE_LA_NORMA, codigo, hora), Some(paso));
}

/// Un sorteo de 64 bits da un código por sus 40 de arriba, o ninguno si pasan de 12 cifras. Con el resto de
/// una división, los que empiezan en 0 saldrían el doble (spec 021, CA-1).
#[test]
fn ca_01_lo_que_sobra_del_sorteo_se_descarta() {
    let codigo = |arriba: u64, abajo: u64| {
        let sorteado = codigo_de_pin(arriba << 24 | abajo);
        sorteado.map(|codigo| codigo.expose_secret().to_owned())
    };
    for abajo in [0, 0xFF_FFFF] {
        for (arriba, esperado) in [
            (0, "000000000000"),
            (7, "000000000007"),
            (99_511_627_775, "099511627775"),
            (123_456_789_012, "123456789012"),
            (999_999_999_999, "999999999999"),
        ] {
            assert_eq!(codigo(arriba, abajo).as_deref(), Some(esperado));
        }
        // 2^40 es 1 099 511 627 776.
        for sobra in [1_000_000_000_000, 1_000_000_000_007, 1_099_511_627_775] {
            assert_eq!(codigo(sobra, abajo), None, "{sobra}");
        }
    }
}
