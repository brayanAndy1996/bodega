//! Escribe `vectores/calculo.json`, los casos que Rust y TypeScript deben pasar.
//!
//! `cargo run -p dominio --example vectores -- [--salida RUTA]`, desde `api/`.

#[path = "../tests/comun/vectores.rs"]
mod vectores;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let salida = match argumentos.as_slice() {
        [] => PathBuf::from("../vectores/calculo.json"),
        [opcion, ruta] if opcion == "--salida" => PathBuf::from(ruta),
        _ => return Err("uso: vectores [--salida RUTA]".into()),
    };
    if let Some(carpeta) = salida.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    std::fs::write(&salida, vectores::generar())?;
    println!("Vectores escritos en {}", salida.display());
    Ok(())
}
