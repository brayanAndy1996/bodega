//! Productos de una bodega: lo que cambió y guardar uno (ADR 0006 y 0007).

use dominio::dia::Dia;
use dominio::productos::{Codigo, NombreProducto};
use dominio::stock::{Compra, costo_de, uno};
use dominio::{Costo, Dinero};
use uuid::Uuid;

use crate::gastos::escrito_el_dia;
use crate::stock::Movimiento;
use crate::{Accion, Detalle, Escritura, Lectura, Motivo, Quien};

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
    /// Con cuánto avisa la app: unidades, o gramos si es por kilo.
    pub minimo: Option<i64>,
    /// Cuándo vence lo que vence primero, como «2026-12-24».
    pub vence: Option<String>,
    /// La que tiene ahora. La imagen está en el disco (ADR 0013).
    pub foto: Option<Uuid>,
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
    /// Con cuánto avisar, en la forma de venta de este mismo pedido.
    pub minimo: Option<i64>,
    pub vence: Option<Dia>,
    /// Lo que cuesta uno, o un kilo. `None` si lo guarda un vendedor o si no se escribió.
    pub costo: Option<Costo>,
    /// El que se veía al escribir `costo`. Solo se mira al editar sin cambiar la forma de venta.
    pub costo_visto: Option<Compra>,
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
                      stock, contado, minimo, to_char(vence, 'YYYY-MM-DD') AS vence,
                      foto, version, edicion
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
                      stock, contado, minimo, to_char(vence, 'YYYY-MM-DD') AS vence,
                      foto, version, edicion
                 FROM productos WHERE bodega_id = $1 AND id = $2"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await
    }

    /// Los productos de esos identificadores, en ese orden. `None` si la bodega no tiene alguno.
    pub async fn productos_por_id(
        &mut self,
        ids: &[Uuid],
    ) -> Result<Option<Vec<Producto>>, sqlx::Error> {
        let hay = self.productos_de(ids).await?;
        Ok(ids
            .iter()
            .map(|id| hay.iter().find(|producto| producto.id == *id).cloned())
            .collect())
    }

    /// Los productos de esos identificadores, una vez cada uno y en el orden en que aparecen. Los
    /// que la bodega no tiene no van.
    pub(crate) async fn productos_de(
        &mut self,
        ids: &[Uuid],
    ) -> Result<Vec<Producto>, sqlx::Error> {
        sqlx::query_as!(
            Producto,
            r#"SELECT id, codigo, nombre, se_vende_por = 'kilo' AS "por_kilo!", precio,
                      stock, contado, minimo, to_char(vence, 'YYYY-MM-DD') AS vence,
                      foto, version, edicion
                 FROM productos WHERE bodega_id = $1 AND id = ANY ($2)
                ORDER BY array_position($2, id)"#,
            self.bodega,
            ids
        )
        .fetch_all(&mut *self.tx)
        .await
    }

    /// El producto como quedó, leído de la base después de escribirlo.
    pub(crate) async fn producto_guardado(&mut self, id: Uuid) -> Result<Producto, sqlx::Error> {
        self.producto(id).await?.ok_or(sqlx::Error::RowNotFound)
    }

    async fn producto_con_codigo(&mut self, codigo: &str) -> Result<Option<Producto>, sqlx::Error> {
        sqlx::query_as!(
            Producto,
            r#"SELECT id, codigo, nombre, se_vende_por = 'kilo' AS "por_kilo!", precio,
                      stock, contado, minimo, to_char(vence, 'YYYY-MM-DD') AS vence,
                      foto, version, edicion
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
        let antes = self.0.producto(datos.id).await?;
        let codigo = datos.codigo.map(Codigo::cifras);
        let nombre = datos.nombre.texto();
        let precio = datos.precio.en_centimos();
        // El código en 2 que ya tiene: es de esta bodega y, sin escribir otro, se conserva.
        let propio = antes
            .as_ref()
            .map(|p| p.codigo.as_str())
            .filter(|c| c.starts_with('2'));
        // El costo que se escribió, si no es el que ya se muestra por esa forma de venta.
        let ultimo = self.0.ultimo_costo(datos.id, datos.por_kilo).await?;
        let se_muestra = ultimo.and_then(|compra| costo_de(uno(datos.por_kilo), compra));
        let costo_nuevo = datos.costo.filter(|&costo| Some(costo) != se_muestra);

        let vence = datos.vence.map(escrito_el_dia);

        // Ya está guardado así, sin mirar el costo ni el stock.
        let mismo_producto = antes.as_ref().is_some_and(|p| {
            codigo.or(propio) == Some(p.codigo.as_str())
                && p.nombre == nombre
                && p.por_kilo == datos.por_kilo
                && p.precio == precio
                && p.minimo == datos.minimo
                && p.vence == vence
        });

        match &antes {
            None if datos.edicion.is_some() => return Ok(Guardado::NoExiste),
            None => {}
            Some(p) => {
                // Al editar, `stock` no se mira.
                let mismo_stock =
                    datos.edicion.is_some() || datos.stock == self.0.stock_al_crear(p.id).await?;
                if mismo_producto && costo_nuevo.is_none() && mismo_stock {
                    return Ok(Guardado::Igual(p.clone()));
                }
                // Alguien anotó otro costo mientras se escribía este.
                let costo_cambio = p.por_kilo == datos.por_kilo
                    && costo_nuevo.is_some()
                    && datos.costo_visto != ultimo;
                if datos.edicion != Some(p.edicion) || costo_cambio {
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
        // Lo contado en la otra forma ya no sirve. Va antes de cambiarla: el libro solo acepta la
        // forma en que se vende.
        if let Some(p) = &antes
            && p.por_kilo != datos.por_kilo
            && (p.contado || p.stock != 0)
        {
            let a_cero = Movimiento {
                id: None,
                producto: p.id,
                por_kilo: p.por_kilo,
                cambio: -p.stock,
                motivo: Some(Motivo::CambioDeForma),
                vence: None,
            };
            self.agregar_al_libro(quien, a_cero).await?;
        }
        // Si solo cambia el costo, el producto no se toca: su versión le avisaría al vendedor.
        if !mismo_producto {
            // La versión es la de la bodega, que esta transacción ya subió y tiene tomada.
            sqlx::query!(
                "INSERT INTO productos
                     (bodega_id, id, codigo, nombre, se_vende_por, precio, minimo, vence, version)
                 SELECT $1, $2, $3, $4, $5, $6, $7, $8::text::date, version
                   FROM bodegas WHERE id = $1
                 ON CONFLICT (bodega_id, id) DO UPDATE
                     SET codigo = excluded.codigo, nombre = excluded.nombre,
                         se_vende_por = excluded.se_vende_por, precio = excluded.precio,
                         minimo = excluded.minimo, vence = excluded.vence,
                         version = excluded.version, edicion = productos.edicion + 1",
                self.0.bodega,
                datos.id,
                codigo,
                nombre,
                if datos.por_kilo { "kilo" } else { "unidad" },
                precio,
                datos.minimo,
                vence
            )
            .execute(&mut *self.0.tx)
            .await?;
        }
        if antes.is_none()
            && let Some(stock) = datos.stock
        {
            let conteo = Movimiento {
                id: Some(datos.id),
                producto: datos.id,
                por_kilo: datos.por_kilo,
                cambio: stock,
                motivo: Some(Motivo::AlCrear),
                vence: None,
            };
            self.agregar_al_libro(quien, conteo).await?;
        }
        if let Some(pagado) = costo_nuevo {
            let de_uno = Compra {
                pagado,
                cantidad: uno(datos.por_kilo),
            };
            self.agregar_costo(quien, datos.id, datos.por_kilo, de_uno)
                .await?;
        }

        let despues = self.0.producto_guardado(datos.id).await?;
        self.anotar_producto(quien, antes.as_ref(), &despues)
            .await?;
        let Some(antes) = antes else {
            return Ok(Guardado::Creado(despues));
        };
        if antes.por_kilo != despues.por_kilo && antes.contado {
            self.anotar_stock(quien, Accion::StockCorregido, &antes, &despues)
                .await?;
        }
        if costo_nuevo.is_some() {
            let sin_monto = Detalle {
                objeto: Some(despues.id),
                ..Detalle::default()
            };
            self.anotar(quien, Accion::CostoCambiado, sin_monto).await?;
        }
        Ok(Guardado::Editado(despues))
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
    pub(crate) async fn anotar_producto(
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
