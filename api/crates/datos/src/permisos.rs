//! Qué puede hacer cada persona de una bodega (RF-061, ADR 0008 y 0017).

use crate::celulares::leer_cierre;
use crate::{Base, Cierre, Escritura, Quien};

/// Qué es una persona en su bodega. Nadie cambia de rol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rol {
    Dueno,
    Vendedor,
}

impl Rol {
    /// Como está guardado: la base solo admite esos dos.
    pub(crate) fn leer(texto: &str) -> Self {
        if texto == "dueno" {
            Self::Dueno
        } else {
            Self::Vendedor
        }
    }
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
        let mut escritura = self.escribir(quien.bodega).await?;
        // Aparte del candado: así se ve lo que guardó quien lo tenía.
        let persona = sqlx::query!(
            "SELECT rol, activo FROM usuarios WHERE bodega_id = $1 AND id = $2",
            quien.bodega,
            quien.usuario
        )
        .fetch_optional(&mut *escritura.0.tx)
        .await?;
        let rol = persona.filter(|p| p.activo).map(|p| Rol::leer(&p.rol));
        match (rol, puede) {
            (Some(Rol::Dueno), _) | (Some(Rol::Vendedor), Puede::Cualquiera) => Ok(escritura),
            (Some(Rol::Vendedor), Puede::Dueno) => {
                escritura.0.tx.rollback().await?;
                Err(no_se_guarda(NoPuede::NoEsDueno))
            }
            (None, _) => {
                // Primero se suelta: con la transacción abierta, pedir otra conexión agotaría el grupo.
                escritura.0.tx.rollback().await?;
                let cierre = self.ultimo_cierre(quien).await?;
                Err(no_se_guarda(NoPuede::SinAcceso(cierre)))
            }
        }
    }

    /// Por qué se cerró la última sesión que tuvo esa persona en ese celular.
    async fn ultimo_cierre(&self, quien: Quien) -> Result<Option<Cierre>, sqlx::Error> {
        let sesion = sqlx::query!(
            "SELECT s.motivo_cierre, u.rol, u.activo
               FROM sesiones s
               JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
              WHERE s.bodega_id = $1 AND s.usuario_id = $2 AND s.dispositivo = $3
              ORDER BY s.creada_en DESC, s.id DESC LIMIT 1",
            quien.bodega,
            quien.usuario,
            quien.dispositivo
        )
        .fetch_optional(&self.plataforma)
        .await?;
        Ok(sesion
            .and_then(|s| leer_cierre(s.motivo_cierre.as_deref(), Rol::leer(&s.rol), s.activo)))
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
