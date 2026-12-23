//! Spec 009: qué día se puede pedir en la lista de ventas (CA-8 y «La lista» de `valores.md`).
//! Cuántos días hay en cada tramo se contó aparte, con el calendario de Python.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::dia::Dia;

fn leido(texto: &str) -> Option<(i32, i32, i32)> {
    Dia::leer(texto).map(|d| (d.anio, d.mes, d.dia))
}

#[test]
fn ca_08_lee_un_dia_que_existe() {
    for (texto, esperado) in [
        ("2026-12-22", (2026, 12, 22)),
        ("2026-02-03", (2026, 2, 3)),
        // El primero y el último.
        ("1970-01-01", (1970, 1, 1)),
        ("9999-12-31", (9999, 12, 31)),
        // Bisiestos: cada 4 años, salvo los de cada 100 que no son de cada 400.
        ("2024-02-29", (2024, 2, 29)),
        ("2000-02-29", (2000, 2, 29)),
        ("2400-02-29", (2400, 2, 29)),
    ] {
        assert_eq!(leido(texto), Some(esperado), "{texto}");
    }
}

#[test]
fn ca_08_cada_mes_termina_en_su_dia() {
    for (mes, ultimo) in (1..).zip([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]) {
        let texto = |dia: i32| format!("2026-{mes:02}-{dia:02}");
        assert_eq!(leido(&texto(1)), Some((2026, mes, 1)));
        assert_eq!(leido(&texto(ultimo)), Some((2026, mes, ultimo)));
        assert_eq!(leido(&texto(ultimo + 1)), None, "{}", texto(ultimo + 1));
        assert_eq!(leido(&texto(0)), None, "{}", texto(0));
    }
}

#[test]
fn ca_08_un_dia_que_no_existe_no_se_lee() {
    for texto in [
        "2026-02-29",
        "2100-02-29",
        "2024-02-30",
        "2026-04-31",
        "2026-00-10",
        "2026-13-10",
        "2026-12-32",
        "2026-12-99",
        // Fuera del tramo.
        "1969-12-31",
        "0000-01-01",
        "0001-01-01",
    ] {
        assert_eq!(leido(texto), None, "{texto}");
    }
}

/// Cuatro, dos y dos cifras, y nada más: ni signos, ni espacios, ni cifras de otro alfabeto.
#[test]
fn ca_08_escrito_de_otra_forma_no_se_lee() {
    for texto in [
        "",
        "-",
        "--",
        "2026",
        "2026-12",
        "2026-2-3",
        "2026-02-3",
        "2026-2-03",
        "26-12-22",
        "20261222",
        "2026/12/22",
        "2026.12.22",
        "2026-12/22",
        "22-12-2026",
        "2026-12-22-",
        "2026-12-22-01",
        "2026-12-22T00:00",
        "10000-01-01",
        "02026-12-22",
        "2026-012-22",
        "2026-12-022",
        // Aceptados por quien lee un número con su signo.
        "+026-12-22",
        "2026-+2-03",
        "2026-02-+3",
        "-026-12-22",
        "2026--2-03",
        "2026-02--3",
        " 2026-12-22",
        "2026-12-22 ",
        "2026-12-22\n",
        "2026- 2-03",
        "2026-02- 3",
        "2026-12-22\0",
        "hoy",
        "2026-dic-22",
        "aaaa-bb-cc",
        "0x7E-12-22",
        "null",
        // Con otros anchos y otros guiones: también miden 10 letras o 10 bytes.
        "２０２６-12-22",
        "2026-12-2２",
        "2026−12−22",
        "2026-1ñ-2",
        "202ñ-1-22",
        "٢٠٢٦-١٢-٢٢",
    ] {
        assert_eq!(leido(texto), None, "{texto:?}");
    }
}

/// Todas las combinaciones de 1970 a 2400: 157 420 días, y cada uno se lee como se escribe.
#[test]
fn ca_08_del_1970_al_2400_hay_157_420_dias() {
    let mut cuantos = 0;
    for anio in 1969..=2400 {
        for mes in 0..=13 {
            for dia in 0..=32 {
                if let Some(leido) = leido(&format!("{anio:04}-{mes:02}-{dia:02}")) {
                    assert_eq!(leido, (anio, mes, dia));
                    cuantos += 1;
                }
            }
        }
    }
    assert_eq!(cuantos, 157_420);
}
