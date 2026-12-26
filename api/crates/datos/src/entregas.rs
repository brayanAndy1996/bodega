//! Con qué sesión llega una venta y con cuál se hizo, con el rol `mb_plataforma` (spec 014,
//! ADR 0006 y 0008). Una sesión cerrada todavía entrega lo que vendió, y no recibe nada.

use dominio::horas::Tramo;

use crate::{Base, Huella, Quien};

/// Quién envía una venta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entrega {
    pub quien: Quien,
    pub sesion: Tramo,
    /// Cuándo se le quitó el acceso, si fue el dueño y no la propia persona.
    pub apartado: Option<i64>,
    /// La hora de la base al llegar el pedido.
    pub ahora: i64,
}

impl Entrega {
    /// Solo una sesión abierta recibe datos.
    pub fn abierta(&self) -> bool {
        self.sesion.cierre.is_none()
    }
}

impl Base {
    /// De quién es el token con el que llega una venta, aunque la sesión ya esté cerrada. `None` si
    /// no existe, venció, o al cambiar el PIN dejó de ser conocida.
    pub async fn entrega(&self, _huella: &Huella) -> Result<Option<Entrega>, sqlx::Error> {
        todo!("spec 014")
    }

    /// Quién vendió a esa hora desde ese celular, y en qué sesión: la que envía, si ya había
    /// empezado; si no, la que estaba abierta, o la última en cerrarse antes (`valores.md`, «De qué
    /// sesión es una venta»). Sin ninguna, la que envía.
    pub async fn quien_vendio(
        &self,
        _entrega: &Entrega,
        _calculada: i64,
    ) -> Result<(Quien, Tramo), sqlx::Error> {
        todo!("spec 014")
    }
}
