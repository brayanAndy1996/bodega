//! Los celulares con la sesión abierta en una bodega, con el rol `mb_plataforma` (spec 013,
//! ADR 0008). Un celular es un `dispositivo`, aunque tenga varias sesiones o entren varias personas.

use uuid::Uuid;

use crate::{Base, Huella, Quien};

/// Un celular con alguna sesión que sirve. No dice su `dispositivo`: quien lo copie entraría como él.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CelularAbierto {
    /// El de su sesión más nueva.
    pub id: Uuid,
    pub modelo: Option<String>,
    /// Cuándo empezó esa sesión: milisegundos desde 1970.
    pub entro: i64,
    /// El último uso de cualquiera de sus sesiones: milisegundos desde 1970.
    pub usado: i64,
    /// Es el que lo pregunta.
    pub este: bool,
}

/// Los de una bodega, como los ve el dueño: primero el suyo y después del último usado al más
/// antiguo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Abiertos {
    pub celulares: Vec<CelularAbierto>,
    pub tope: u32,
}

/// Qué pasó al cerrar un celular.
#[derive(Debug, PartialEq, Eq)]
pub enum Cerrado {
    /// Los que quedan. También si ya estaba cerrado.
    Listo(Abiertos),
    /// La bodega nunca tuvo esa sesión.
    NoExiste,
    /// Quien lo pide ya no tiene la suya: alguien lo cerró mientras esperaba. No se cerró nada.
    SesionCerrada,
}

/// Por qué se cerró una sesión, cuando a la persona le sirve saberlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cierre {
    /// Plan Básico: entraron desde otro celular.
    OtroCelular,
    /// El dueño lo cerró desde otro.
    Dueno,
}

impl Base {
    /// Los celulares abiertos de la bodega de `quien`. `sesion` dice cuál es el suyo.
    pub async fn celulares(
        &self,
        _quien: Quien,
        _sesion: &Huella,
    ) -> Result<Abiertos, sqlx::Error> {
        todo!("spec 013")
    }

    /// Cierra todas las sesiones del celular de `celular` y lo anota (`valores.md`, «Cerrar un
    /// celular»).
    pub async fn cerrar_celular(
        &self,
        _quien: Quien,
        _sesion: &Huella,
        _celular: Uuid,
    ) -> Result<Cerrado, sqlx::Error> {
        todo!("spec 013")
    }

    /// Por qué ya no sirve ese token, si hay algo que contar y la persona sigue activa.
    pub async fn por_que_se_cerro(&self, _sesion: &Huella) -> Result<Option<Cierre>, sqlx::Error> {
        todo!("spec 013")
    }
}
