//! Qué puede hacer cada persona de una bodega (RF-061, ADR 0008).

use crate::{Base, Quien};

impl Base {
    /// `true` si es el dueño y sigue activo.
    pub async fn es_dueno(&self, quien: Quien) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM usuarios
                               WHERE bodega_id = $1 AND id = $2 AND rol = 'dueno' AND activo)
                   AS "es_dueno!""#,
            quien.bodega,
            quien.usuario
        )
        .fetch_one(&self.plataforma)
        .await
    }
}
