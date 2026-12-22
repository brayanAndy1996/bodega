use uuid::Uuid;

use crate::{Escritura, Lectura};

/// Fila de `productos`. `precio` va en céntimos.
#[derive(Debug, PartialEq, Eq)]
pub struct Producto {
    pub id: Uuid,
    pub nombre: String,
    pub por_kilo: bool,
    pub precio: i64,
}

impl Lectura {
    /// Los productos de la bodega fijada, por nombre.
    pub async fn productos(&mut self) -> Result<Vec<Producto>, sqlx::Error> {
        todo!()
    }
}

impl Escritura {
    /// Agrega el producto de ejemplo si la bodega no tiene ninguno. Lo retira la spec 004.
    pub async fn poner_producto_de_ejemplo(&mut self) -> Result<(), sqlx::Error> {
        todo!()
    }
}
