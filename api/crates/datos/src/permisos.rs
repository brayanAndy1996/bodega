//! Qué puede hacer cada persona de una bodega (RF-061, ADR 0008).

use crate::{Base, Quien};

impl Base {
    /// `true` si es el dueño y sigue activo.
    pub async fn es_dueno(&self, _quien: Quien) -> Result<bool, sqlx::Error> {
        todo!("spec 005")
    }
}
