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
        // Pasado el año 9999 no hay un día en que se acabe la gracia.
        let en_gracia = |fin: Dia| fin.mas_dias(DIAS_DE_GRACIA).is_none_or(|acaba| hoy < acaba);
        if self.pago.is_some_and(|pago| hoy < pago) {
            Situacion::Activa
        } else if hoy < self.prueba {
            Situacion::Prueba
        } else if en_gracia(self.fin()) {
            Situacion::Gracia
        } else {
            Situacion::SoloVer
        }
    }

    /// El último día cubierto, entero. Si hay prueba y pago, manda el más lejano.
    pub fn ultimo_dia(self) -> Dia {
        let fin = self.fin();
        fin.mas_dias(-1).unwrap_or(fin)
    }

    /// El último día en que todavía se vende: el último de la gracia.
    pub fn vende_hasta(self) -> Dia {
        let ultimo = self.ultimo_dia();
        ultimo.mas_dias(DIAS_DE_GRACIA).unwrap_or(ultimo)
    }

    /// Cuántos días faltan para [`Plazo::ultimo_dia`]; 0 es ese mismo día. `None` si ya pasó.
    pub fn quedan(self, hoy: Dia) -> Option<u32> {
        hoy.faltan_para(self.ultimo_dia())
    }

    /// El primer día que ya no cubre nada.
    fn fin(self) -> Dia {
        self.pago.map_or(self.prueba, |pago| pago.max(self.prueba))
    }

    /// Cómo queda `pago` si se activa `hoy` por esos meses (`valores.md`, «Fechas al activar»): el
    /// primer día que ya no cubre.
    ///
    /// `None` si no son de 1 a [`MESES_POR_PAGO`] o si pasa de [`TOPE_DE_MESES`].
    pub fn al_activar(self, hoy: Dia, meses: u32) -> Option<Dia> {
        if !(1..=MESES_POR_PAGO).contains(&meses) {
            return None;
        }
        let desde = match self.situacion(hoy) {
            Situacion::SoloVer => hoy,
            _ => self.fin(),
        };
        let queda = desde.mas_meses(meses)?;
        (queda <= hoy.mas_meses(TOPE_DE_MESES)?).then_some(queda)
    }
}
