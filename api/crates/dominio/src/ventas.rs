//! Lo que se cobra por una venta (reglas 1, 4 y 5, RF-024, RF-094 y RF-095).

use crate::{Dinero, Gramos, por_monto, por_peso, redondeo_efectivo};

/// Lo más que cabe en una venta.
pub const LINEAS_MAXIMAS: usize = 200;

/// Lo más que se vende de un producto en una línea.
const CANTIDAD_MAXIMA: i64 = 9_999;

/// Lo más que se pesa en una línea: 999.999 kilos.
const GRAMOS_MAXIMOS: i64 = 999_999;

/// Lo más que se pide en soles en una línea: S/ 99 999.99.
const PEDIDO_MAXIMO: i64 = 9_999_999;

/// Lo más que puede sumar una venta: S/ 999 999.99.
const MONTO_MAXIMO: Dinero = Dinero(99_999_999);

/// Cómo paga el cliente: uno por venta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medio {
    Efectivo,
    YapePlin,
    Tarjeta,
    /// Se anota en la cuenta del cliente.
    Fiado,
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
    if !(1..=CANTIDAD_MAXIMA).contains(&cantidad) || precio.0 < 0 {
        return None;
    }
    cantidad.checked_mul(precio.0).map(Dinero)
}

/// Importe de lo que se vende por peso (regla 2).
///
/// `None` si los gramos no van de 1 a 999 999, el precio del kilo no es mayor que cero o el importe
/// quedaría en S/ 0.00 (RF-094 y RF-095).
pub fn linea_por_peso(gramos: Gramos, precio_kilo: Dinero) -> Option<Dinero> {
    if !(1..=GRAMOS_MAXIMOS).contains(&gramos.0) {
        return None;
    }
    // Con precio 0 también sale S/ 0.00.
    por_peso(gramos, precio_kilo).filter(|importe| importe.0 > 0)
}

/// Gramos de lo que se vende por monto (regla 3). El importe es el monto: no se recalcula.
///
/// `None` si el monto no sirve como [`monto_pedido`], el precio del kilo no es mayor que cero o
/// saldrían más de 999 999 gramos.
pub fn linea_por_monto(monto: Dinero, precio_kilo: Dinero) -> Option<Gramos> {
    por_monto(monto_pedido(monto.0)?, precio_kilo).filter(|gramos| gramos.0 <= GRAMOS_MAXIMOS)
}

/// Lo que pide el cliente en soles, con producto o sin él: de S/ 0.01 a S/ 99 999.99 (RF-095).
pub fn monto_pedido(centimos: i64) -> Option<Dinero> {
    (1..=PEDIDO_MAXIMO)
        .contains(&centimos)
        .then_some(Dinero(centimos))
}

/// Suma los importes y, en efectivo, redondea una sola vez (reglas 4 y 5).
///
/// `None` si no hay líneas o pasan de 200, si algún importe es negativo, si se cobraría S/ 0.00 o
/// si el monto pasa de S/ 999 999.99.
pub fn cuenta(importes: &[Dinero], medio: Medio) -> Option<Cuenta> {
    if importes.len() > LINEAS_MAXIMAS || importes.iter().any(|importe| importe.0 < 0) {
        return None;
    }
    let monto_exacto = importes
        .iter()
        .try_fold(0_i64, |suma, importe| suma.checked_add(importe.0))
        .map(Dinero)?;
    let total = match medio {
        Medio::Efectivo => redondeo_efectivo(monto_exacto),
        Medio::YapePlin | Medio::Tarjeta | Medio::Fiado => monto_exacto,
    };
    // Sin líneas, el total también es 0.
    if monto_exacto > MONTO_MAXIMO || total.0 == 0 {
        return None;
    }
    Some(Cuenta {
        monto_exacto,
        redondeo: Dinero(monto_exacto.0 - total.0),
        total,
    })
}
