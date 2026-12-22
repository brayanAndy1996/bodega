//! Productos de una bodega: lo que cambió y guardar uno (ADR 0006 y 0007).

use dominio::Dinero;
use dominio::productos::{Codigo, NombreProducto};
use uuid::Uuid;

use crate::{Escritura, Lectura, Quien};

/// Cuántos productos lleva cada respuesta de [`Lectura::productos_desde`], salvo empates.
pub const PAGINA: i64 = 200;

/// Fila de `productos`. `precio` va en céntimos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Producto {
    pub id: Uuid,
    pub codigo: String,
    pub nombre: String,
    pub por_kilo: bool,
    pub precio: i64,
    pub version: i64,
    pub edicion: i32,
}

/// Lo que una persona escribió para crear o editar un producto.
#[derive(Clone, Copy, Debug)]
pub struct DatosProducto<'a> {
    pub id: Uuid,
    /// `None` pide uno propio; si el producto ya tiene uno propio, lo conserva.
    pub codigo: Option<&'a Codigo>,
    pub nombre: &'a NombreProducto,
    pub por_kilo: bool,
    pub precio: Dinero,
    /// La edición que se estaba viendo; `None` si es nuevo.
    pub edicion: Option<i32>,
}

/// Qué pasó al guardar. Solo con `Creado` y `Editado` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Guardado {
    Creado(Producto),
    Editado(Producto),
    /// Ya estaba guardado así: es el mismo pedido otra vez.
    Igual(Producto),
    /// Se quiso editar uno que esta bodega no tiene.
    NoExiste,
    /// La edición no es la actual y los datos son distintos. Va el de ahora.
    Cambiado(Producto),
    /// Otro producto de la bodega tiene ese código.
    CodigoRepetido(Producto),
    /// Empieza en 2 y no es de esta bodega.
    CodigoDeOtraTienda,
}

impl Lectura {
    /// Los productos que cambiaron después de `version`, en ese orden, y si falta pedir más.
    ///
    /// Los que comparten la última versión van juntos aunque pasen de [`PAGINA`]: así ninguno se
    /// pierde entre dos pedidos.
    pub async fn productos_desde(
        &mut self,
        _version: i64,
    ) -> Result<(Vec<Producto>, bool), sqlx::Error> {
        todo!()
    }
}

impl Escritura {
    /// Crea o edita un producto y lo anota en la bitácora (`valores.md`, «Al guardar»).
    pub async fn guardar_producto(
        &mut self,
        _quien: Quien,
        _datos: DatosProducto<'_>,
    ) -> Result<Guardado, sqlx::Error> {
        todo!()
    }

    /// Agrega el producto de ejemplo si la bodega no tiene ninguno. Lo retira la tarea B1.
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
