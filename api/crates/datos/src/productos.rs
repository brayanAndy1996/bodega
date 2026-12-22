//! Productos de una bodega: lo que cambió y guardar uno (ADR 0006 y 0007).

use dominio::productos::{Codigo, NombreProducto};
use dominio::{Costo, Dinero};
use uuid::Uuid;

use crate::{Accion, Detalle, Escritura, Lectura, Quien};

/// Cuántos productos lleva cada respuesta de [`Lectura::productos_desde`], salvo empates.
pub const PAGINA: i64 = 200;

/// Fila de `productos`, sin costos. `precio` va en céntimos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Producto {
    pub id: Uuid,
    pub codigo: String,
    pub nombre: String,
    pub por_kilo: bool,
    pub precio: i64,
    /// Unidades, o gramos si es por kilo.
    pub stock: i64,
    /// Si alguien ya dijo cuánto hay. Lo mueve la base, igual que `stock`.
    pub contado: bool,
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
    /// Cuánto hay al crearlo; `None` lo deja sin contar. Al editar no se mira.
    pub stock: Option<i64>,
    /// Lo que cuesta uno, o un kilo. `None` si lo guarda un vendedor o si no se escribió.
    pub costo: Option<Costo>,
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
        version: i64,
    ) -> Result<(Vec<Producto>, bool), sqlx::Error> {
        let productos = sqlx::query_as!(
            Producto,
            r#"SELECT id, codigo, nombre, se_vende_por = 'kilo' AS "por_kilo!", precio,
                      stock, contado, version, edicion
                 FROM productos WHERE bodega_id = $1 AND version > $2
                ORDER BY version FETCH FIRST $3 ROWS WITH TIES"#,
            self.bodega,
            version,
            PAGINA
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let hay_mas = i64::try_from(productos.len()).is_ok_and(|van| van >= PAGINA);
        Ok((productos, hay_mas))
    }

    pub(crate) async fn producto(&mut self, id: Uuid) -> Result<Option<Producto>, sqlx::Error> {
        sqlx::query_as!(
            Producto,
            r#"SELECT id, codigo, nombre, se_vende_por = 'kilo' AS "por_kilo!", precio,
                      stock, contado, version, edicion
                 FROM productos WHERE bodega_id = $1 AND id = $2"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await
    }

    async fn producto_con_codigo(&mut self, codigo: &str) -> Result<Option<Producto>, sqlx::Error> {
        sqlx::query_as!(
            Producto,
            r#"SELECT id, codigo, nombre, se_vende_por = 'kilo' AS "por_kilo!", precio,
                      stock, contado, version, edicion
                 FROM productos WHERE bodega_id = $1 AND codigo = $2"#,
            self.bodega,
            codigo
        )
        .fetch_optional(&mut *self.tx)
        .await
    }
}

impl Escritura {
    /// Crea o edita un producto y lo anota en la bitácora (`valores.md`, «Al guardar»).
    pub async fn guardar_producto(
        &mut self,
        quien: Quien,
        datos: DatosProducto<'_>,
    ) -> Result<Guardado, sqlx::Error> {
        if datos.stock.is_some() || datos.costo.is_some() {
            todo!("spec 005");
        }
        let antes = self.0.producto(datos.id).await?;
        let codigo = datos.codigo.map(Codigo::cifras);
        let nombre = datos.nombre.texto();
        let precio = datos.precio.en_centimos();
        // El código en 2 que ya tiene: es de esta bodega y, sin escribir otro, se conserva.
        let propio = antes
            .as_ref()
            .map(|p| p.codigo.as_str())
            .filter(|c| c.starts_with('2'));

        match &antes {
            None if datos.edicion.is_some() => return Ok(Guardado::NoExiste),
            None => {}
            Some(p) => {
                if codigo.or(propio) == Some(p.codigo.as_str())
                    && p.nombre == nombre
                    && p.por_kilo == datos.por_kilo
                    && p.precio == precio
                {
                    return Ok(Guardado::Igual(p.clone()));
                }
                if datos.edicion != Some(p.edicion) {
                    return Ok(Guardado::Cambiado(p.clone()));
                }
            }
        }
        if let Some(codigo) = datos.codigo {
            if let Some(otro) = self.0.producto_con_codigo(codigo.cifras()).await?
                && otro.id != datos.id
            {
                return Ok(Guardado::CodigoRepetido(otro));
            }
            if codigo.es_de_tienda() && propio != Some(codigo.cifras()) {
                return Ok(Guardado::CodigoDeOtraTienda);
            }
        }

        let codigo = match codigo.or(propio) {
            Some(codigo) => codigo.to_owned(),
            None => self.codigo_nuevo().await?,
        };
        // La versión es la de la bodega, que esta transacción ya subió y tiene tomada.
        let fila = sqlx::query!(
            "INSERT INTO productos
                 (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT $1, $2, $3, $4, $5, $6, version FROM bodegas WHERE id = $1
             ON CONFLICT (bodega_id, id) DO UPDATE
                 SET codigo = excluded.codigo, nombre = excluded.nombre,
                     se_vende_por = excluded.se_vende_por, precio = excluded.precio,
                     version = excluded.version, edicion = productos.edicion + 1
             RETURNING stock, contado, version, edicion",
            self.0.bodega,
            datos.id,
            codigo,
            nombre,
            if datos.por_kilo { "kilo" } else { "unidad" },
            precio
        )
        .fetch_one(&mut *self.0.tx)
        .await?;
        let despues = Producto {
            id: datos.id,
            codigo,
            nombre: nombre.to_owned(),
            por_kilo: datos.por_kilo,
            precio,
            stock: fila.stock,
            contado: fila.contado,
            version: fila.version,
            edicion: fila.edicion,
        };
        self.anotar_producto(quien, antes.as_ref(), &despues)
            .await?;
        Ok(match antes {
            None => Guardado::Creado(despues),
            Some(_) => Guardado::Editado(despues),
        })
    }

    /// Gasta el siguiente número de la bodega. Pasado el 999 999 la base lo rechaza.
    async fn codigo_nuevo(&mut self) -> Result<String, sqlx::Error> {
        let numero = sqlx::query_scalar!(
            "UPDATE bodegas SET codigos_propios = codigos_propios + 1 WHERE id = $1
             RETURNING codigos_propios",
            self.0.bodega
        )
        .fetch_one(&mut *self.0.tx)
        .await?;
        u32::try_from(numero)
            .ok()
            .and_then(|numero| Codigo::propio(self.0.bodega.as_u128(), numero))
            .map(|codigo| codigo.cifras().to_owned())
            .ok_or(sqlx::Error::RowNotFound)
    }

    /// Una fila si es nuevo; si no, una por cada dato que cambió.
    async fn anotar_producto(
        &mut self,
        quien: Quien,
        antes: Option<&Producto>,
        despues: &Producto,
    ) -> Result<(), sqlx::Error> {
        let detalle = |viejo, nuevo| Detalle {
            objeto: Some(despues.id),
            antes: viejo,
            despues: nuevo,
        };
        let Some(antes) = antes else {
            let creado = detalle(None, Some(despues.precio));
            return self.anotar(quien, Accion::ProductoCreado, creado).await;
        };
        // El código tiene solo cifras y cabe en un entero.
        let numero = |p: &Producto| p.codigo.parse::<i64>().ok();
        let forma = |p: &Producto| Some(i64::from(p.por_kilo));
        for (cambio, accion, fila) in [
            (
                antes.precio != despues.precio,
                Accion::PrecioCambiado,
                detalle(Some(antes.precio), Some(despues.precio)),
            ),
            (
                antes.codigo != despues.codigo,
                Accion::CodigoCambiado,
                detalle(numero(antes), numero(despues)),
            ),
            (
                antes.nombre != despues.nombre,
                Accion::NombreCambiado,
                detalle(None, None),
            ),
            (
                antes.por_kilo != despues.por_kilo,
                Accion::FormaDeVentaCambiada,
                detalle(forma(antes), forma(despues)),
            ),
        ] {
            if cambio {
                self.anotar(quien, accion, fila).await?;
            }
        }
        Ok(())
    }
}
