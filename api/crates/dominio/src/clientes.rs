//! Nombre de un cliente: qué se acepta (RF-030). El celular es el de `acceso`.

/// De 1 a 40 caracteres, sin marcas invisibles ni espacios de sobra. Sin `Debug`: no debe llegar a
/// un registro.
#[derive(Clone, PartialEq, Eq)]
pub struct NombreCliente(String);

impl NombreCliente {
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!("spec 010")
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}
