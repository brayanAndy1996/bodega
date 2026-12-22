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
        sqlx::query_as!(
            Producto,
            r#"SELECT id, nombre, se_vende_por = 'kilo' AS "por_kilo!", precio
                 FROM productos WHERE bodega_id = $1 ORDER BY nombre, id"#,
            self.bodega
        )
        .fetch_all(&mut *self.tx)
        .await
    }
}

impl Escritura {
    /// Agrega el producto de ejemplo si la bodega no tiene ninguno. Lo retira la spec 004.
    pub async fn poner_producto_de_ejemplo(&mut self) -> Result<(), sqlx::Error> {
        let lectura = &mut self.0;
        sqlx::query!(
            "INSERT INTO productos (bodega_id, nombre, se_vende_por, precio)
             SELECT $1::uuid, 'Leche de ejemplo', 'unidad', 450
              WHERE NOT EXISTS (SELECT 1 FROM productos WHERE bodega_id = $1)",
            lectura.bodega
        )
        .execute(&mut *lectura.tx)
        .await?;
        Ok(())
    }
}
