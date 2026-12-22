//! Celular, nombre de la bodega y PIN: qué se acepta (RF-001, RF-002 y RF-083).

/// Celular peruano: 9 cifras que empiezan en 9. Sin `Debug`: no debe llegar a un registro.
#[derive(Clone, PartialEq, Eq)]
pub struct Celular(String);

/// Nombre de una bodega: de 1 a 40 caracteres, sin espacios de sobra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NombreBodega(String);

/// Por qué no se acepta un PIN nuevo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinRechazado {
    /// No son 6 cifras.
    Invalido,
    /// Está en la lista de PIN fáciles.
    Facil,
}

impl Celular {
    /// Acepta espacios, guiones, puntos, paréntesis y el prefijo 51 o +51.
    pub fn leer(texto: &str) -> Option<Self> {
        todo!()
    }

    /// Las 9 cifras.
    pub fn cifras(&self) -> &str {
        &self.0
    }
}

impl NombreBodega {
    pub fn leer(texto: &str) -> Option<Self> {
        todo!()
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// `true` si son 6 cifras.
pub fn tiene_forma_de_pin(pin: &str) -> bool {
    todo!()
}

/// Decide si `pin` sirve como PIN nuevo de la persona con ese `celular`.
pub fn revisar_pin_nuevo(pin: &str, celular: &Celular) -> Result<(), PinRechazado> {
    todo!()
}
