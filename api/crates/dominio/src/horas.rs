//! Cuándo se hizo una venta y si todavía se podía vender (RF-087 y RF-088, ADR 0006).
//!
//! Todas las horas son milisegundos desde 1970. El reloj de un celular no es de fiar: de él solo
//! se usa cuánto tiempo pasó entre vender y enviar.

/// Hasta cuánto pueden diferir dos relojes sin que se diga nada: 5 minutos.
pub const TOLERANCIA: i64 = 5 * 60 * 1000;

/// Hasta cuándo se aceptan las ventas hechas después de cerrarse la sesión: 3 días.
pub const PLAZO: i64 = 3 * 24 * 60 * 60 * 1000;

/// Lo que dicen los dos relojes de una venta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relojes {
    /// El del celular al confirmar y al enviar.
    pub al_vender: i64,
    pub al_enviar: i64,
    /// El del servidor al recibirla.
    pub ahora: i64,
}

/// Una sesión, de cuándo a cuándo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tramo {
    pub inicio: i64,
    /// Vacío: sigue abierta.
    pub cierre: Option<i64>,
}

/// La hora que vale para una venta, y lo que hay que decirle al dueño de ella.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Momento {
    pub hora: i64,
    /// Se aleja más de [`TOLERANCIA`] de la que marcaba el celular.
    pub corregida: bool,
    /// El cierre por el que va marcada «hecha tras un cierre».
    pub cierre: Option<i64>,
}

impl Relojes {
    /// Cuándo se vendió según el servidor: ahora, menos lo que pasó en el celular entre vender y
    /// enviar. Nunca en el futuro.
    pub fn calculada(self) -> i64 {
        todo!("spec 014")
    }
}

/// Sitúa una venta en la sesión en que se hizo (`valores.md` de la 014, «Qué hora vale» y «Tras un
/// cierre»). `None`: se hizo más de [`PLAZO`] después del cierre y no se acepta.
///
/// `apartado` es cuándo se le quitó el acceso a quien la envía. Con él se marca siempre.
pub fn situar(_relojes: Relojes, _sesion: Tramo, _apartado: Option<i64>) -> Option<Momento> {
    todo!("spec 014")
}
