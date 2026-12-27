//! El nombre de un producto según una lista de fuera (RF-015; spec 018, `valores.md`, «Nombre que
//! llega»).

use crate::productos::NombreProducto;

/// Lo que dice esa lista. Lo escribe cualquiera: aquí llega sin limpiar.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeFuera<'a> {
    pub en_espanol: Option<&'a str>,
    /// En el idioma principal del producto.
    pub general: Option<&'a str>,
    /// Separadas por comas: vale la primera.
    pub marcas: Option<&'a str>,
    /// Lo que trae el envase, como «400 g».
    pub cantidad: Option<&'a str>,
}

/// El nombre listo para la casilla, con su marca y su cantidad. `None` si ninguno sirve.
pub fn nombre_de_fuera(_datos: DeFuera<'_>) -> Option<NombreProducto> {
    todo!("spec 018")
}
