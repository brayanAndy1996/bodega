//! Qué puede hacer cada persona de una bodega (RF-061, ADR 0008 y 0017).

use crate::{Base, Cierre, Escritura, Quien};

/// Qué es una persona en su bodega. Nadie cambia de rol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rol {
    Dueno,
    Vendedor,
}

/// Quién puede guardar algo. Lo dice cada ruta al empezar a guardar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puede {
    /// Quien tenga acceso.
    Cualquiera,
    Dueno,
}

/// Por qué no se guardó, mirado ya con el candado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPuede {
    /// La persona ya no tiene acceso, y por qué se cerró su celular.
    SinAcceso(Option<Cierre>),
    NoEsDueno,
}

/// Lleva el [`NoPuede`] dentro de un [`crate::Error`]; se reconoce con [`ya_no_puede`].
#[derive(Debug)]
struct YaNoPuede(NoPuede);

impl std::fmt::Display for YaNoPuede {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("la persona ya no puede guardar eso")
    }
}

impl std::error::Error for YaNoPuede {}

/// Lo que contesta [`Base::escribir_como`] a quien ya no puede.
fn no_se_guarda(por_que: NoPuede) -> sqlx::Error {
    sqlx::Error::Decode(YaNoPuede(por_que).into())
}

/// Si algo no se guardó porque la persona ya no puede. No es una falla.
pub fn ya_no_puede(error: &crate::Error) -> Option<NoPuede> {
    match error {
        sqlx::Error::Decode(causa) => causa.downcast_ref::<YaNoPuede>().map(|no| no.0),
        _ => None,
    }
}

impl Base {
    /// Como [`Base::escribir`], y ya con el candado mira que `quien` siga con acceso y, si hace falta, que
    /// sea el dueño. Si no, falla: se reconoce con [`ya_no_puede`]. Toda ruta que guarda empieza aquí, menos
    /// vender.
    pub async fn escribir_como(
        &self,
        quien: Quien,
        puede: Puede,
    ) -> Result<Escritura, sqlx::Error> {
        let _ = (quien, puede, no_se_guarda as fn(NoPuede) -> sqlx::Error);
        todo!("spec 023, B1")
    }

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
