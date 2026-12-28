//! Cálculos puros de Mi Bodega. Sin red, base de datos ni reloj.
//!
//! El dinero va en céntimos enteros y el peso en gramos enteros. «Redondear» es
//! al entero más cercano y la mitad sube.

#![deny(
    clippy::float_arithmetic,
    clippy::disallowed_types,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]

pub mod acceso;
pub mod barras;
pub mod celulares;
pub mod clientes;
pub mod cupo;
pub mod dia;
pub mod gasto;
pub mod horas;
pub mod nombre_de_fuera;
pub mod pagos;
pub mod productos;
pub mod stock;
pub mod suscripcion;
pub mod vencimiento;
pub mod ventas;

/// Dinero que se cobra o se paga, en céntimos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dinero(i64);

/// Lo que le costó la mercadería al dueño, en céntimos. No se mezcla con `Dinero`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Costo(i64);

/// Peso en gramos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Gramos(i64);

impl Dinero {
    pub const fn centimos(centimos: i64) -> Self {
        Self(centimos)
    }

    pub const fn en_centimos(self) -> i64 {
        self.0
    }
}

impl Costo {
    pub const fn centimos(centimos: i64) -> Self {
        Self(centimos)
    }

    pub const fn en_centimos(self) -> i64 {
        self.0
    }
}

impl Gramos {
    pub const fn nuevo(gramos: i64) -> Self {
        Self(gramos)
    }

    pub const fn valor(self) -> i64 {
        self.0
    }
}

/// Importe de lo que se vende por peso (regla 2).
///
/// `None` si algún dato es negativo o el resultado no cabe.
pub fn por_peso(gramos: Gramos, precio_kilo: Dinero) -> Option<Dinero> {
    if gramos.0 < 0 || precio_kilo.0 < 0 {
        return None;
    }
    let importe = (i128::from(gramos.0) * i128::from(precio_kilo.0) + 500) / 1000;
    i64::try_from(importe).ok().map(Dinero)
}

/// Gramos que corresponden a un importe pedido, como mínimo 1 (regla 3).
///
/// `None` si el monto o el precio no son mayores que cero, o si el resultado no cabe.
pub fn por_monto(monto: Dinero, precio_kilo: Dinero) -> Option<Gramos> {
    if monto.0 <= 0 || precio_kilo.0 <= 0 {
        return None;
    }
    let precio = i128::from(precio_kilo.0);
    let gramos = (i128::from(monto.0) * 2000 + precio) / (2 * precio);
    i64::try_from(gramos.max(1)).ok().map(Gramos)
}

/// Total en efectivo: baja a la decena de céntimos (regla 5). Una vez por venta.
pub fn redondeo_efectivo(monto_exacto: Dinero) -> Dinero {
    Dinero(monto_exacto.0.saturating_sub(monto_exacto.0.rem_euclid(10)))
}
