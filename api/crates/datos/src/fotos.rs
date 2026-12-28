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
    pub async fn hay_foto(&mut self, foto: Uuid) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM productos WHERE bodega_id = $1 AND foto = $2) AS "hay!""#,
            self.bodega,
            foto
        )
        .fetch_one(&mut *self.tx)
        .await
    }
}

impl Escritura {
    /// El producto como está ahora, si la bodega lo tiene, y todas las fotos que usa la bodega. No
    /// cambia nada: se pide desde una escritura para que cuente la que se estaba confirmando.
    pub async fn fotos_en_uso(
        &mut self,
        producto: Uuid,
    ) -> Result<(Option<Producto>, Vec<Uuid>), sqlx::Error> {
        let producto = self.0.producto(producto).await?;
        let fotos = sqlx::query_scalar!(
            r#"SELECT foto AS "foto!" FROM productos WHERE bodega_id = $1 AND foto IS NOT NULL"#,
            self.0.bodega
        )
        .fetch_all(&mut *self.0.tx)
        .await?;
        Ok((producto, fotos))
    }

    /// Pone `foto`, si el producto ya la tiene o si todavía tiene la de `antes`. Sube `version` y no
    /// `edicion`.
    pub async fn poner_foto(
        &mut self,
        producto: Uuid,
        foto: Uuid,
        antes: Option<Uuid>,
    ) -> Result<ConFoto, sqlx::Error> {
        Ok(match self.0.producto(producto).await? {
            None => ConFoto::NoExiste,
            Some(ahora) if ahora.foto == Some(foto) => ConFoto::Igual(ahora),
            Some(ahora) if ahora.foto != antes => ConFoto::Cambiada(ahora),
            Some(_) => ConFoto::Lista(self.cambiar_foto(producto, Some(foto)).await?),
        })
    }

    /// Quita `foto`, si es la que tiene. Sube `version` y no `edicion`.
    pub async fn quitar_foto(
        &mut self,
        producto: Uuid,
        foto: Uuid,
    ) -> Result<ConFoto, sqlx::Error> {
        Ok(match self.0.producto(producto).await? {
            None => ConFoto::NoExiste,
            Some(ahora) if ahora.foto.is_none() => ConFoto::Igual(ahora),
            Some(ahora) if ahora.foto != Some(foto) => ConFoto::Cambiada(ahora),
            Some(_) => ConFoto::Lista(self.cambiar_foto(producto, None).await?),
        })
    }

    async fn cambiar_foto(
        &mut self,
        producto: Uuid,
        foto: Option<Uuid>,
    ) -> Result<Producto, sqlx::Error> {
        // La versión es la de la bodega, que esta transacción ya subió y tiene tomada.
        sqlx::query!(
            "UPDATE productos p SET foto = $3, version = b.version
               FROM bodegas b
              WHERE b.id = $1 AND p.bodega_id = $1 AND p.id = $2",
            self.0.bodega,
            producto,
            foto
        )
        .execute(&mut *self.0.tx)
        .await?;
        self.0.producto_guardado(producto).await
    }
}
