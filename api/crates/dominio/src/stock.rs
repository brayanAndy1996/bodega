//! Cantidades, lo pagado y el costo (RF-016, RF-017, RF-095 y regla 6).
//!
//! Una cantidad son unidades, o gramos si el producto es por kilo.

use crate::Costo;

/// Lo que se pagó y lo que llegó, sin dividir (regla 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Compra {
    pub pagado: Costo,
    pub cantidad: i64,
}

/// A quién se le compra: de 1 a 60 caracteres, limpio como el nombre de un producto.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proveedor(String);

impl Proveedor {
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!("spec 005")
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Costo de `cantidad`: cantidad × lo pagado ÷ lo que llegó, redondeado al céntimo (regla 6).
///
/// `None` si `cantidad` o lo pagado son negativos, si no llegó nada o si no cabe.
pub fn costo_de(_cantidad: i64, _compra: Compra) -> Option<Costo> {
    todo!("spec 005")
}

/// Lo que se compra o se muestra de a uno: 1 unidad, o 1 000 gramos si es por kilo.
pub fn uno(_por_kilo: bool) -> i64 {
    todo!("spec 005")
}

/// Lo que llega de una vez: de 1 a 9 999 unidades, o a 999 999 gramos (RF-095).
pub fn cantidad_que_llega(_cantidad: i64, _por_kilo: bool) -> Option<i64> {
    todo!("spec 005")
}

/// Lo que hay al contar: de 0 a 99 999 unidades, o a 9 999 999 gramos.
pub fn cantidad_contada(_cantidad: i64, _por_kilo: bool) -> Option<i64> {
    todo!("spec 005")
}

/// Lo que se pagó, de S/ 0.01 a S/ 99 999.99.
pub fn lo_pagado(_centimos: i64) -> Option<Costo> {
    todo!("spec 005")
}
