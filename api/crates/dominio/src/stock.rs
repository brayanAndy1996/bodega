//! Cantidades, lo pagado y el costo (RF-016, RF-017, RF-095 y regla 6).
//!
//! Una cantidad son unidades, o gramos si el producto es por kilo.

use crate::Costo;
use crate::acceso::limpiar_nombre;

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
    pub fn leer(texto: &str) -> Option<Self> {
        limpiar_nombre(texto, 60).map(Self)
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Costo de `cantidad`: cantidad × lo pagado ÷ lo que llegó, redondeado al céntimo (regla 6).
///
/// `None` si `cantidad` o lo pagado son negativos, si no llegó nada o si no cabe.
pub fn costo_de(cantidad: i64, compra: Compra) -> Option<Costo> {
    let pagado = compra.pagado.en_centimos();
    if cantidad < 0 || pagado < 0 || compra.cantidad <= 0 {
        return None;
    }
    let total = i128::from(cantidad) * i128::from(pagado);
    let llego = i128::from(compra.cantidad);
    // Si lo que sobra es la mitad o más, sube.
    let sube = i128::from(total % llego * 2 >= llego);
    i64::try_from(total / llego + sube).ok().map(Costo)
}

/// Lo que se compra o se muestra de a uno: 1 unidad, o 1 000 gramos si es por kilo.
pub fn uno(por_kilo: bool) -> i64 {
    if por_kilo { 1000 } else { 1 }
}

/// Lo que llega de una vez: de 1 a 9 999 unidades, o a 999 999 gramos (RF-095).
pub fn cantidad_que_llega(cantidad: i64, por_kilo: bool) -> Option<i64> {
    let maximo = if por_kilo { 999_999 } else { 9_999 };
    (1..=maximo).contains(&cantidad).then_some(cantidad)
}

/// Lo que hay al contar: de 0 a 99 999 unidades, o a 9 999 999 gramos.
pub fn cantidad_contada(cantidad: i64, por_kilo: bool) -> Option<i64> {
    let maximo = if por_kilo { 9_999_999 } else { 99_999 };
    (0..=maximo).contains(&cantidad).then_some(cantidad)
}

/// Con cuánto se avisa que se acaba: de 1 a 99 999 unidades, o a 9 999 999 gramos (RF-012).
pub fn cantidad_de_aviso(minimo: i64, por_kilo: bool) -> Option<i64> {
    cantidad_contada(minimo, por_kilo).filter(|&minimo| minimo > 0)
}

/// Lo que se pagó, de S/ 0.01 a S/ 99 999.99.
pub fn lo_pagado(centimos: i64) -> Option<Costo> {
    (1..=9_999_999)
        .contains(&centimos)
        .then_some(Costo(centimos))
}
