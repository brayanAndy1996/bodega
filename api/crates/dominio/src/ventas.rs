//! Lo que se cobra por una venta (reglas 1, 4 y 5, RF-024, RF-094 y RF-095).

use crate::Dinero;

/// Lo más que cabe en una venta.
pub const LINEAS_MAXIMAS: usize = 200;

/// Cómo paga el cliente: uno por venta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medio {
    Efectivo,
    YapePlin,
    Tarjeta,
}

/// Lo que se cobra: `total` es `monto_exacto` menos `redondeo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cuenta {
    pub monto_exacto: Dinero,
    /// Lo que se perdona en efectivo, de 0 a 9 céntimos. Con otro medio, 0.
    pub redondeo: Dinero,
    pub total: Dinero,
}

/// Importe de lo que se vende por unidad (regla 1).
///
/// `None` si la cantidad no va de 1 a 9 999, el precio es negativo o el resultado no cabe.
pub fn por_unidad(cantidad: i64, precio: Dinero) -> Option<Dinero> {
    todo!()
}

/// Suma los importes y, en efectivo, redondea una sola vez (reglas 4 y 5).
///
/// `None` si no hay líneas o pasan de 200, si algún importe es negativo, si se cobraría S/ 0.00 o
/// si el monto pasa de S/ 999 999.99.
pub fn cuenta(importes: &[Dinero], medio: Medio) -> Option<Cuenta> {
    todo!()
}
