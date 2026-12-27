//! Las barras EAN-13 y EAN-8 de una etiqueta (RF-018; spec 018, `valores.md`, «Medidas»).

use crate::productos::Codigo;

/// Un carácter por módulo: `1` es negro y `0`, blanco. 95 módulos si el código es de 13 cifras y 67 si
/// es de 8, sin los blancos de los lados.
pub fn barras(_codigo: &Codigo) -> String {
    todo!("spec 018")
}
