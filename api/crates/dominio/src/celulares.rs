//! Cuántos celulares usa una bodega a la vez y cómo se reconoce cada uno (RF-085 y RF-086).

use crate::acceso::limpiar_nombre;

/// Lo más largo que se guarda de un modelo, en caracteres.
const MAXIMO_DEL_MODELO: usize = 40;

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
    pub fn leer(texto: &str) -> Option<Self> {
        match texto {
            "basico" => Some(Self::Basico),
            "negocio" => Some(Self::Negocio),
            _ => None,
        }
    }

    /// Al revés que [`Plan::leer`].
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Basico => "basico",
            Self::Negocio => "negocio",
        }
    }

    /// Cuántos celulares pueden tener la sesión abierta a la vez (S10).
    pub fn tope_de_celulares(self) -> u32 {
        match self {
            Self::Basico => 1,
            Self::Negocio => 5,
        }
    }

    /// Cuántos vendedores pueden tener acceso a la vez (RF-102).
    pub fn tope_de_vendedores(self) -> u32 {
        match self {
            Self::Basico => 0,
            Self::Negocio => 10,
        }
    }
}

impl Modelo {
    /// Limpio como un nombre y cortado en 40. `None` si no queda nada que leer: no saber el modelo
    /// no impide entrar.
    pub fn leer(texto: &str) -> Option<Self> {
        let limpio = limpiar_nombre(texto, usize::MAX)?;
        let corte: String = limpio.chars().take(MAXIMO_DEL_MODELO).collect();
        // Otra vez: el corte puede dejar un espacio al final, o solo signos.
        limpiar_nombre(&corte, MAXIMO_DEL_MODELO).map(Self)
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}
