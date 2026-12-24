//! Cuántos celulares usa una bodega a la vez y cómo se reconoce cada uno (RF-085 y RF-086).

/// Lo que alquila la bodega.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Basico,
    Negocio,
}

/// Marca y modelo de un celular, según él mismo: de 1 a 40 caracteres. Sirve para reconocerlo, no
/// para probar nada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modelo(String);

impl Plan {
    /// Como está guardado: `basico` o `negocio`.
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!("spec 013")
    }

    /// Cuántos celulares pueden tener la sesión abierta a la vez (S10).
    pub fn tope_de_celulares(self) -> u32 {
        todo!("spec 013")
    }
}

impl Modelo {
    /// Limpio como un nombre y cortado en 40. `None` si no queda nada que leer: no saber el modelo
    /// no impide entrar.
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!("spec 013")
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}
