//! Las dependencias entre crates van en un solo sentido (ADR 0001).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;

use serde_json::Value;

fn metadatos() -> Value {
    let salida = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(salida.status.success(), "cargo metadata falló");
    serde_json::from_slice(&salida.stdout).unwrap()
}

/// Dependencias de un crate. Las de desarrollo solo cuentan si `todas`.
fn dependencias(metadatos: &Value, crate_: &str, todas: bool) -> Vec<String> {
    metadatos["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == crate_)
        .unwrap_or_else(|| panic!("no existe el crate {crate_}"))["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| todas || d["kind"] != "dev")
        .map(|d| d["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn dominio_no_tiene_dependencias() {
    let ninguna = Vec::<String>::new();
    assert_eq!(dependencias(&metadatos(), "dominio", false), ninguna);
}

#[test]
fn contratos_solo_depende_de_dominio_entre_los_propios() {
    let propias = dependencias(&metadatos(), "contratos", true);
    for otro in ["datos", "servidor"] {
        assert!(!propias.iter().any(|d| d == otro), "contratos usa {otro}");
    }
}

#[test]
fn datos_no_depende_de_contratos_ni_del_servidor() {
    let propias = dependencias(&metadatos(), "datos", true);
    for otro in ["contratos", "servidor"] {
        assert!(!propias.iter().any(|d| d == otro), "datos usa {otro}");
    }
}
