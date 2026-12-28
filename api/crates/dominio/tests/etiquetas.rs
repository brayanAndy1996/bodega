//! Spec 018: las barras de una etiqueta (CA-3), cuántos nombres se preguntan afuera (CA-12) y el
//! nombre que llega (CA-8). Lo esperado se copia de `contrato/valores.md`, o se escribe a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::barras::barras;
use dominio::cupo::{Cupo, tomar};
use dominio::nombre_de_fuera::{DeFuera, nombre_de_fuera};
use dominio::productos::Codigo;

// --- CA-3: «Barras», módulo por módulo ---

#[test]
fn ca_03_los_tres_codigos_de_la_tabla() {
    for (codigo, esperado) in [
        (
            "2123450000012",
            "10100110010010011010000100111010110001010011101010111001011100101110010111001011001101101100101",
        ),
        (
            "7751271021975",
            "10101110110111001001100100110110111011011001101010111001011011001100110111010010001001001110101",
        ),
        (
            "96385074",
            "1010001011010111101111010110111010101001110111001010001001011100101",
        ),
    ] {
        assert_eq!(barras(&Codigo::leer(codigo).unwrap()), esperado, "{codigo}");
    }
}

// --- CA-12: «Cuánto se pregunta y se recuerda», con el segundo como dato ---

/// Cuántas de `intentos` preguntas seguidas de esa bodega pasan en ese segundo.
fn pasan(cupo: &mut Cupo, bodega: u128, segundo: u64, intentos: usize) -> usize {
    (0..intentos)
        .filter(|_| tomar(cupo, bodega, segundo))
        .count()
}

#[test]
fn ca_12_una_bodega_pregunta_5_en_60_segundos() {
    let mut cupo = Cupo::default();
    assert_eq!(pasan(&mut cupo, 1, 0, 20), 5);
    assert_eq!(pasan(&mut cupo, 1, 59, 20), 0);
    assert_eq!(pasan(&mut cupo, 1, 60, 20), 5);
}

#[test]
fn ca_12_el_servidor_pregunta_12_en_60_segundos() {
    let mut cupo = Cupo::default();
    for bodega in 1..=12 {
        assert!(tomar(&mut cupo, bodega, 0), "{bodega}");
    }
    assert!(!tomar(&mut cupo, 13, 0));
    assert!(!tomar(&mut cupo, 13, 59));
    assert!(tomar(&mut cupo, 13, 60));
}

/// En cualquier tramo de 60 segundos, no por minuto de reloj: si no, saldrían 24 seguidos.
#[test]
fn ca_12_el_tramo_se_corre_con_el_reloj() {
    let mut cupo = Cupo::default();
    let entre = |cupo: &mut Cupo, desde: u128, segundo| {
        (desde..desde + 6)
            .filter(|&bodega| tomar(cupo, bodega, segundo))
            .count()
    };
    assert_eq!(entre(&mut cupo, 100, 30), 6);
    assert_eq!(entre(&mut cupo, 200, 59), 6);
    for segundo in [60, 61, 89] {
        assert_eq!(entre(&mut cupo, 300, segundo), 0, "{segundo}");
    }
    assert_eq!(entre(&mut cupo, 400, 90), 6);
    assert_eq!(entre(&mut cupo, 500, 118), 0);
    assert_eq!(entre(&mut cupo, 600, 119), 6);
}

/// Lo que no pasa no gasta: ni del servidor ni de la bodega.
#[test]
fn ca_12_lo_rechazado_no_cuenta() {
    let mut cupo = Cupo::default();
    assert_eq!(pasan(&mut cupo, 1, 0, 100), 5);
    for bodega in 2..=8 {
        assert!(tomar(&mut cupo, bodega, 0), "{bodega}");
    }
    assert!(!tomar(&mut cupo, 9, 0));

    // La 9 quedó fuera por el tope del servidor: en el día no gastó ninguna.
    assert_eq!(pasan(&mut cupo, 9, 1, 100), 0);
    let en_el_dia = (0..200)
        .filter(|i| tomar(&mut cupo, 9, 100 + i * 61))
        .count();
    assert_eq!(en_el_dia, 200);
}

#[test]
fn ca_12_una_bodega_pregunta_200_en_24_horas_desde_la_primera() {
    let mut cupo = Cupo::default();
    let primera = 1_000;
    let hechas = (0..200)
        .filter(|i| tomar(&mut cupo, 1, primera + i * 61))
        .count();
    assert_eq!(hechas, 200);
    for segundo in [13_200, 50_000, primera + 86_399] {
        assert!(!tomar(&mut cupo, 1, segundo), "{segundo}");
    }
    // Las demás bodegas siguen con lo suyo.
    assert_eq!(pasan(&mut cupo, 2, primera + 86_399, 20), 5);
    // A las 24 horas de la primera, otra vez.
    assert!(tomar(&mut cupo, 1, primera + 86_400));

    let mas = (1..300)
        .filter(|i| tomar(&mut cupo, 1, primera + 86_400 + i * 61))
        .count();
    assert_eq!(mas, 199, "con la primera del segundo día, 200");
}

// --- CA-8: «Nombre que llega» ---

fn llega(en_espanol: &str, general: &str, marcas: &str, cantidad: &str) -> Option<String> {
    let campo = |texto: &str| (!texto.is_empty()).then(|| texto.to_owned());
    let (es, gen_, marcas, cantidad) = (
        campo(en_espanol),
        campo(general),
        campo(marcas),
        campo(cantidad),
    );
    nombre_de_fuera(DeFuera {
        en_espanol: es.as_deref(),
        general: gen_.as_deref(),
        marcas: marcas.as_deref(),
        cantidad: cantidad.as_deref(),
    })
    .map(|nombre| nombre.texto().to_owned())
}

/// Las filas de la tabla se prueban en el servidor, con el simulador. Aquí, sus bordes.
#[test]
fn ca_08_los_bordes_de_las_reglas() {
    // La cantidad: empieza en cifra, lleva una letra y tiene 12 caracteres o menos.
    for (cantidad, esperado) in [
        ("123456789 ml", "Agua 123456789 ml"),
        ("1234567890 ml", "Agua"),
        ("500", "Agua"),
        ("x 500 ml", "Agua"),
    ] {
        assert_eq!(llega("Agua", "", "", cantidad).as_deref(), Some(esperado));
    }
    // «Ya está» se mira sin espacios ni mayúsculas.
    assert_eq!(
        llega("Arroz CRUJIX 1 KG", "", "Crujix", "1kg").as_deref(),
        Some("Arroz CRUJIX 1 KG")
    );
    // Cada una entra solo si cabe en 60.
    let largo = "a".repeat(55);
    assert_eq!(
        llega(&largo, "", "Sol", "400 g"),
        Some(format!("{largo} Sol"))
    );
    // Con 60 justos ya no entra la cantidad.
    assert_eq!(
        llega(&largo, "", "Luna", "4g"),
        Some(format!("{largo} Luna"))
    );
    // El nombre y la marca necesitan dos letras.
    assert_eq!(llega("Té", "", "X", "").as_deref(), Some("Té"));
    assert_eq!(llega("7 7 7", "", "Sol", "400 g"), None);
    // Si el de español no sirve, el general.
    for no_sirve in ["A", "<i>Pan</i>", "Pan &#39; duro", "Хлеб"] {
        assert_eq!(
            llega(no_sirve, "Pan", "", "").as_deref(),
            Some("Pan"),
            "{no_sirve}"
        );
    }
    // Un «&» suelto no es marcado.
    assert_eq!(
        llega("Sal & pimienta", "", "", "").as_deref(),
        Some("Sal & pimienta")
    );
    // Solo los primeros 1 000 caracteres.
    let escondido = format!("Pan {}<b>", " ".repeat(1_000));
    assert_eq!(llega(&escondido, "", "", "").as_deref(), Some("Pan"));
    // Fuera las marcas invisibles.
    assert_eq!(
        llega("Le\u{200b}che\u{202e}", "", "", "").as_deref(),
        Some("Leche")
    );
}

/// La segunda vez son 24 horas justas con preguntas de hace menos de un minuto: las del último minuto
/// todavía cuentan. Si se olvidaran, esa bodega haría 10 en 11 segundos.
#[test]
fn ca_12_al_cumplirse_las_24_horas_siguen_contando_las_del_ultimo_minuto() {
    let primera = 1_000;
    let cumple = primera + 86_400;
    let mut cupo = Cupo::default();
    assert!(tomar(&mut cupo, 1, primera));
    assert_eq!(pasan(&mut cupo, 1, cumple - 10, 20), 5);
    assert_eq!(pasan(&mut cupo, 1, cumple, 20), 0);
    assert_eq!(pasan(&mut cupo, 1, cumple + 49, 20), 0);
    assert_eq!(pasan(&mut cupo, 1, cumple + 50, 20), 5);
}

/// 55 letras, el espacio y la marca: con 4 son 60 justos, y con 5 son 61.
#[test]
fn ca_08_la_marca_entra_con_60_justos_y_con_61_no() {
    let largo = "a".repeat(55);
    let justo = format!("{largo} Luna");
    assert_eq!(justo.len(), 60);
    assert_eq!(llega(&largo, "", "Luna", ""), Some(justo));
    assert_eq!(llega(&largo, "", "Aurea", ""), Some(largo.clone()));
    // Lo mismo con la cantidad.
    assert_eq!(llega(&largo, "", "", "10kg"), Some(format!("{largo} 10kg")));
    assert_eq!(llega(&largo, "", "", "10 kg"), Some(largo));
}

/// Entre el «&» y el «;» no hay nada: no es marcado, y el nombre sirve.
#[test]
fn ca_08_un_nombre_con_y_punto_y_coma_no_es_marcado() {
    for nombre in ["Sal &; pimienta", "Sal &#; pimienta"] {
        assert_eq!(
            llega(nombre, "Otro nombre", "", "").as_deref(),
            Some("Sal & pimienta"),
            "{nombre}"
        );
    }
}
