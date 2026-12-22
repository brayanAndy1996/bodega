//! Código, nombre y precio de un producto: qué se acepta (RF-012, RF-014, RF-095 y RF-098).

use crate::Dinero;

/// Código de barras de 13 u 8 cifras, con su dígito de control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Codigo(String);

/// Nombre de un producto: de 1 a 60 caracteres, sin marcas invisibles ni espacios de sobra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NombreProducto(String);

impl Codigo {
    /// EAN-13, EAN-8 o UPC-A, con espacios o guiones. El UPC-A, de 12 cifras, pasa a 13 con un
    /// cero delante: es el mismo código que lee un iPhone.
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!()
    }

    /// El código número `numero` que crea la app para esa bodega: 2, las 5 últimas cifras
    /// decimales de su identificador, `numero` con 6 cifras y el dígito de control (RF-098).
    ///
    /// `None` si `numero` no va de 1 a 999 999.
    pub fn propio(_bodega: u128, _numero: u32) -> Option<Self> {
        todo!()
    }

    /// Empieza en 2: lo creó una tienda, no una fábrica.
    pub fn es_de_tienda(&self) -> bool {
        todo!()
    }

    pub fn cifras(&self) -> &str {
        &self.0
    }
}

impl NombreProducto {
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!()
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Un precio de venta en céntimos, de S/ 0.01 a S/ 99 999.99 (RF-095).
pub fn precio_de_venta(_centimos: i64) -> Option<Dinero> {
    todo!()
}
