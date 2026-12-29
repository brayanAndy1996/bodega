//! Spec 021, CA-15: a quién escribirle si no se puede entrar (`contrato/valores.md`, «El contacto»). Corre
//! sin base: la ayuda no la toca. El contacto de ejemplo no es de nadie.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::pin::AYUDA;
use comun::*;
use datos::Base;
use dominio::acceso::Celular;
use secrecy::SecretString;
use servidor::Ajustes;

const SIN_BASE: [&str; 2] = [
    "postgres://mb_tienda@127.0.0.1:1/mi_bodega",
    "postgres://mb_plataforma@127.0.0.1:1/mi_bodega",
];

fn con_contacto(contacto: Option<&str>) -> Router {
    let [tienda, plataforma] = SIN_BASE.map(SecretString::from);
    let base = Base::perezosa(&tienda, &plataforma).unwrap();
    let ajustes = Ajustes {
        contacto: contacto.map(|texto| Celular::leer(texto).unwrap()),
        ..ajustes(CLAVE)
    };
    servidor::rutas(base, ajustes).unwrap()
}

/// Con contacto, sus 9 cifras; sin él, vacío. Con cualquier token o ninguno, y con la base caída.
#[tokio::test]
async fn ca_15_la_ayuda_dice_el_contacto_si_hay() {
    for (contacto, esperado) in [
        (Some("900000009"), r#"{"whatsapp":"900000009"}"#),
        (Some("+51 900 000 009"), r#"{"whatsapp":"900000009"}"#),
        (None, r#"{"whatsapp":null}"#),
    ] {
        let app = con_contacto(contacto);
        for token in [None, Some("f".repeat(64)), Some(String::new())] {
            let r = pedir(&app, "GET", AYUDA, token.as_deref(), None).await;
            assert_eq!(r.par(), (200, esperado), "{contacto:?}");
        }
    }
}

fn arrancar(nombre: &str, contacto: Option<&str>) -> Programa {
    let clave = archivo_de_clave(&format!("{nombre}.clave"), CLAVE);
    let mut extra = vec![("CLAVE_PIN_ARCHIVO", clave.as_str())];
    extra.extend(contacto.map(|contacto| ("CONTACTO_WHATSAPP", contacto)));
    Programa::arrancar(nombre, SIN_BASE[0], SIN_BASE[1], &extra)
}

/// Con el programa de verdad: sin `CONTACTO_WHATSAPP`, vacío o con solo espacios, la ayuda va sin número. Con uno, lo dice, y
/// no lo escribe en el registro.
#[test]
fn ca_15_el_programa_lee_su_contacto() {
    for (nombre, contacto, esperado) in [
        ("ca15-sin", None, r#"{"whatsapp":null}"#),
        ("ca15-vacio", Some(""), r#"{"whatsapp":null}"#),
        ("ca15-espacios", Some("  \t "), r#"{"whatsapp":null}"#),
        ("ca15-con", Some("900000009"), r#"{"whatsapp":"900000009"}"#),
        (
            "ca15-suelto",
            Some("+51 900 000 009"),
            r#"{"whatsapp":"900000009"}"#,
        ),
    ] {
        let mut programa = arrancar(nombre, contacto);
        programa.esperar_que_escuche();
        let r = programa.pedir("GET", AYUDA, None, None);
        assert_eq!(r.par(), (200, esperado), "{nombre}");
        let registro = programa.registro();
        for dato in ["900000009", "900 000 009"] {
            assert!(!registro.contains(dato), "{nombre}: {registro}");
        }
    }
}

/// Mal escrito, el servidor no arranca: dice qué variable es y no muestra su valor.
#[test]
fn ca_15_mal_escrito_no_arranca() {
    let mut programas = Vec::new();
    for (n, contacto) in (0..).zip([
        "90000000",
        "9000000091",
        "800000009",
        "escribir-aqui",
        "https://wa.me/900",
    ]) {
        programas.push((contacto, arrancar(&format!("ca15-mal-{n}"), Some(contacto))));
    }
    for (contacto, programa) in &mut programas {
        let estado = programa.esperar_que_termine();
        let estado = estado.unwrap_or_else(|| panic!("arrancó con {contacto:?}"));
        assert!(!estado.success(), "{contacto}");
        let registro = programa.registro();
        assert!(
            registro.contains("CONTACTO_WHATSAPP no sirve: escribe un celular de 9 números"),
            "{contacto}: {registro}"
        );
        assert!(!registro.contains(*contacto), "{contacto}: {registro}");
    }
}
