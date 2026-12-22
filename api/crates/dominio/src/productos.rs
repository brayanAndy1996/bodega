//! Código, nombre y precio de un producto: qué se acepta (RF-012, RF-014, RF-095 y RF-098).

use crate::Dinero;
use crate::acceso::{es_guion, es_marca_invisible, limpiar_nombre};

/// Código de barras de 13 u 8 cifras, con su dígito de control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Codigo(String);

/// Nombre de un producto: de 1 a 60 caracteres, sin marcas invisibles ni espacios de sobra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NombreProducto(String);

impl Codigo {
    /// EAN-13, EAN-8 o UPC-A, con espacios o guiones. El UPC-A, de 12 cifras, pasa a 13 con un
    /// cero delante: es el mismo código que lee un iPhone.
    pub fn leer(texto: &str) -> Option<Self> {
        let mut cifras: String = texto
            .chars()
            .filter(|&c| !(c.is_whitespace() || es_guion(c) || es_marca_invisible(c)))
            .collect();
        // Primero que sean cifras ASCII: así el largo en bytes es el número de cifras.
        if !cifras.bytes().all(|b| b.is_ascii_digit()) || !matches!(cifras.len(), 8 | 12 | 13) {
            return None;
        }
        if cifras.len() == 12 {
            cifras.insert(0, '0');
        }
        let (resto, control) = cifras.split_at(cifras.len() - 1);
        (digito_de_control(resto) == control).then_some(Self(cifras))
    }

    /// El código número `numero` que crea la app para esa bodega: 2, las 5 últimas cifras
    /// decimales de su identificador, `numero` con 6 cifras y el dígito de control (RF-098).
    ///
    /// `None` si `numero` no va de 1 a 999 999.
    pub fn propio(bodega: u128, numero: u32) -> Option<Self> {
        if !(1..=999_999).contains(&numero) {
            return None;
        }
        let resto = format!("2{:05}{numero:06}", bodega % 100_000);
        let control = digito_de_control(&resto);
        Some(Self(resto + &control))
    }

    /// Empieza en 2: lo creó una tienda, no una fábrica.
    pub fn es_de_tienda(&self) -> bool {
        self.0.starts_with('2')
    }

    pub fn cifras(&self) -> &str {
        &self.0
    }
}

impl NombreProducto {
    pub fn leer(texto: &str) -> Option<Self> {
        limpiar_nombre(texto, 60).map(Self)
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Un precio de venta en céntimos, de S/ 0.01 a S/ 99 999.99 (RF-095).
pub fn precio_de_venta(centimos: i64) -> Option<Dinero> {
    (1..=9_999_999)
        .contains(&centimos)
        .then(|| Dinero::centimos(centimos))
}

/// Dígito de control EAN de `cifras`, que son ASCII: desde la derecha pesan 3, 1, 3, 1…
fn digito_de_control(cifras: &str) -> String {
    let suma: u32 = cifras
        .bytes()
        .rev()
        .zip([3, 1].into_iter().cycle())
        .map(|(cifra, peso)| u32::from(cifra - b'0') * peso)
        .sum();
    ((10 - suma % 10) % 10).to_string()
}
