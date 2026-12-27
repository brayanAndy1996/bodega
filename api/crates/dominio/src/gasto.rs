//! Lo que se anota de un gasto: qué se acepta (RF-044; spec 016, `valores.md`, «Anotar»).

use crate::Dinero;
use crate::dia::Dia;

/// En qué se gastó: de 1 a 40 caracteres, limpio como el nombre de un producto. Sin `Debug`: puede
/// nombrar a alguien y no debe llegar a un registro.
#[derive(Clone, PartialEq, Eq)]
pub struct Concepto(String);

impl Concepto {
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!("spec 016")
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Lo gastado, de S/ 0.01 a S/ 99 999.99.
pub fn monto_de_gasto(_centimos: i64) -> Option<Dinero> {
    todo!("spec 016")
}

/// Si un gasto de `fecha` se puede anotar cuando es `hoy`: del día 1 del mes pasado a hoy («Qué
/// fechas valen»).
pub fn fecha_de_gasto_vale(_fecha: Dia, _hoy: Dia) -> bool {
    todo!("spec 016")
}
