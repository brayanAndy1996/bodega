//! La foto de cada producto: aquí va solo su identificador (ADR 0013).

use uuid::Uuid;

use crate::{Escritura, Lectura, Producto};

/// Qué pasó al poner o quitar una foto. Solo con `Lista` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum ConFoto {
    Lista(Producto),
    /// Ya estaba así: es el mismo pedido otra vez.
    Igual(Producto),
    /// La foto ya no es la que se veía. Va el producto de ahora.
    Cambiada(Producto),
    /// La bodega no tiene ese producto.
    NoExiste,
}

impl Lectura {
    /// Si un producto de la bodega tiene ahora esa foto.
    pub async fn hay_foto(&mut self, _foto: Uuid) -> Result<bool, sqlx::Error> {
        todo!("spec 019")
    }
}

impl Escritura {
    /// El producto como está ahora, si la bodega lo tiene, y todas las fotos que usa la bodega. No
    /// cambia nada: se pide desde una escritura para que cuente la que se estaba confirmando.
    pub async fn fotos_en_uso(
        &mut self,
        _producto: Uuid,
    ) -> Result<(Option<Producto>, Vec<Uuid>), sqlx::Error> {
        todo!("spec 019")
    }

    /// Pone `foto`, si el producto ya la tiene o si todavía tiene la de `antes`. Sube `version` y no
    /// `edicion`.
    pub async fn poner_foto(
        &mut self,
        _producto: Uuid,
        _foto: Uuid,
        _antes: Option<Uuid>,
    ) -> Result<ConFoto, sqlx::Error> {
        todo!("spec 019")
    }

    /// Quita `foto`, si es la que tiene. Sube `version` y no `edicion`.
    pub async fn quitar_foto(
        &mut self,
        _producto: Uuid,
        _foto: Uuid,
    ) -> Result<ConFoto, sqlx::Error> {
        todo!("spec 019")
    }
}
