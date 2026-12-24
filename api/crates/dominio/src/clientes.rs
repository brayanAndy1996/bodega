//! Nombre de un cliente: qué se acepta (RF-030). El celular es el de `acceso`.

use crate::acceso::limpiar_nombre;

/// De 1 a 40 caracteres, sin marcas invisibles ni espacios de sobra. Sin `Debug`: no debe llegar a
/// un registro.
#[derive(Clone, PartialEq, Eq)]
pub struct NombreCliente(String);

impl NombreCliente {
    pub fn leer(texto: &str) -> Option<Self> {
        limpiar_nombre(texto, 40).map(Self)
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}
