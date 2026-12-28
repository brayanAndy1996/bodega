//! Hasta cuándo está cubierta una bodega y qué pasa al activarla (spec 020, RF-070, RF-071 y S1).
//! Las reglas y sus ejemplos, F1 a F12, están en `contrato/valores.md` de la spec 020.

use crate::dia::Dia;

/// Los días que siguen al último cubierto, en los que todavía se vende.
pub const DIAS_DE_GRACIA: i32 = 5;

/// Lo más que se puede activar de una vez.
pub const MESES_POR_PAGO: u32 = 12;

/// Hasta cuántos meses desde hoy puede quedar pagada una bodega.
pub const TOPE_DE_MESES: u32 = 24;

/// Lo que cubre a una bodega. Cada día es el primero que **ya no** está cubierto: su 00:00 de Lima es
/// lo que guarda la base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plazo {
    pub prueba: Dia,
    /// Vacío: nunca pagó.
    pub pago: Option<Dia>,
}

/// Cómo está una bodega un día.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Situacion {
    Prueba,
    Activa,
    Gracia,
    SoloVer,
}

impl Plazo {
    /// Cómo está `hoy` (`valores.md`, «Estado»).
    pub fn situacion(self, hoy: Dia) -> Situacion {
        let _ = hoy;
        todo!("spec 020, B1")
    }

    /// El último día cubierto, entero. Si hay prueba y pago, manda el más lejano.
    pub fn ultimo_dia(self) -> Dia {
        todo!("spec 020, B1")
    }

    /// Cómo queda `pago` si se activa `hoy` por esos meses (`valores.md`, «Fechas al activar»): el
    /// primer día que ya no cubre.
    ///
    /// `None` si no son de 1 a [`MESES_POR_PAGO`] o si pasa de [`TOPE_DE_MESES`].
    pub fn al_activar(self, hoy: Dia, meses: u32) -> Option<Dia> {
        let _ = (hoy, meses);
        todo!("spec 020, B1")
    }
}
