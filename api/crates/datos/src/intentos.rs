//! Cuentas de intentos con tope (RF-080 a RF-082, ADR 0008). Viven en la base: ni reiniciar el
//! servidor ni enviar varios a la vez las evita.

use std::time::Duration;

use dominio::acceso::Celular;
use uuid::Uuid;

use crate::{Base, Huella};

/// Cuántos intentos se aceptan en una cuenta.
pub struct Tope {
    /// Qué se cuenta, sin decir de quién: una huella hecha con la clave del servidor.
    pub clave: Huella,
    pub maximo: i32,
    /// Solo cuentan los de este último tiempo.
    pub ventana: Duration,
    /// Lo que se espera al llegar al máximo; después se empieza de cero. Sin bloqueo, se espera
    /// a que el más viejo salga de la ventana.
    pub bloqueo: Option<Duration>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Conteo {
    /// Quedó contado en todos los topes. `bloquea`: con este se llegó a un máximo con bloqueo.
    Contado { bloquea: bool },
    /// No se contó en ninguno. `cual` es el primer tope lleno.
    Rechazado { cual: usize, espera: Duration },
}

impl Base {
    /// Cuenta un intento **antes** de comprobarlo, en todos los topes o en ninguno.
    pub async fn contar_intento(&self, topes: &[Tope]) -> Result<Conteo, sqlx::Error> {
        todo!()
    }

    /// El intento no era un error: quita uno de cada cuenta, y el bloqueo que haya causado.
    pub async fn devolver_intento(&self, claves: &[Huella]) -> Result<(), sqlx::Error> {
        todo!()
    }

    /// Deja una cuenta en cero.
    pub async fn olvidar_intentos(&self, clave: &Huella) -> Result<(), sqlx::Error> {
        todo!()
    }

    /// Anota un bloqueo en la cuenta activa de ese celular. Sin cuenta, no hace nada.
    /// `desde` es el celular conocido; `None` si nunca entró.
    pub async fn anotar_bloqueo(
        &self,
        celular: &Celular,
        desde: Option<Uuid>,
    ) -> Result<(), sqlx::Error> {
        todo!()
    }
}
