//! Llegadas, correcciones y costo (ADR 0007). `productos.stock` y `contado` los mueve la base al
//! agregar una fila a `movimientos_stock`: aquí nunca se escriben.

use dominio::dia::Dia;
use dominio::stock::{Compra, Proveedor};
use dominio::vencimiento::queda;
use dominio::{Costo, Dinero};
use uuid::Uuid;

use crate::gastos::escrito_el_dia;
use crate::{Accion, Detalle, Escritura, Lectura, Producto, Quien};

/// Mercadería que llega de un producto.
#[derive(Clone, Copy, Debug)]
pub struct Llegada<'a> {
    /// Lo crea el celular: repetirlo no suma otra vez.
    pub id: Uuid,
    pub producto: Uuid,
    /// Cómo se vende, según quien escribió la cantidad.
    pub por_kilo: bool,
    pub cantidad: i64,
    pub precio: Option<Dinero>,
    /// Cuándo vence lo que llegó.
    pub vence: Option<Dia>,
    /// `None` si la anota un vendedor.
    pub compra: Option<DeCompra<'a>>,
}

/// Lo que solo el dueño escribe de una llegada; los dos datos son opcionales.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeCompra<'a> {
    pub pagado: Option<Costo>,
    pub proveedor: Option<&'a Proveedor>,
}

/// Alguien contó y dice cuánto hay.
#[derive(Clone, Copy, Debug)]
pub struct Correccion {
    /// Lo crea el celular: repetirlo no corrige otra vez.
    pub id: Uuid,
    pub producto: Uuid,
    pub por_kilo: bool,
    /// El stock que veía.
    pub habia: i64,
    pub hay: i64,
    pub motivo: Motivo,
}

/// Por qué se corrige. Los cuatro últimos los pone el servidor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motivo {
    Conteo,
    SeMalogro,
    SePerdio,
    UsoPropio,
    MalAnotado,
    /// Nadie lo había contado: quien corrige no dice por qué.
    PrimerConteo,
    /// El conteo con el que se creó el producto.
    AlCrear,
    /// Pasó de unidad a kilo, o al revés, y lo contado antes ya no sirve.
    CambioDeForma,
    /// Llegó mercadería de uno que nadie contó y estaba bajo cero: primero queda en 0.
    AlRecibir,
}

impl Motivo {
    /// Como se guarda.
    pub fn nombre(self) -> &'static str {
        match self {
            Motivo::Conteo => "conteo",
            Motivo::SeMalogro => "se_malogro",
            Motivo::SePerdio => "se_perdio",
            Motivo::UsoPropio => "uso_propio",
            Motivo::MalAnotado => "mal_anotado",
            Motivo::PrimerConteo => "primer_conteo",
            Motivo::AlCrear => "al_crear",
            Motivo::CambioDeForma => "cambio_de_forma",
            Motivo::AlRecibir => "al_recibir",
        }
    }
}

/// Qué pasó al mover el stock. Solo con `Nuevo` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Movido {
    Nuevo(Producto),
    /// El mismo pedido otra vez. Va el producto de ahora.
    Repetido(Producto),
    /// Ese identificador ya se guardó, con otros datos.
    YaGuardado(Producto),
    NoExiste,
    /// Ahora se vende de la otra forma.
    FormaCambiada(Producto),
    /// Ya no hay lo que veía quien contó, o alguien lo contó antes que él.
    StockCambiado(Producto),
}

/// Una fila por agregar al libro. La base mueve el stock con ella.
pub(crate) struct Movimiento {
    /// `None` si no viene de un pedido que se pueda repetir: lo pone la base.
    pub id: Option<Uuid>,
    pub producto: Uuid,
    pub por_kilo: bool,
    pub cambio: i64,
    /// Con motivo es una corrección; sin él, una llegada.
    pub motivo: Option<Motivo>,
    /// La fecha que se escribió al recibir; solo una llegada la lleva.
    pub vence: Option<Dia>,
}

/// Una fila del libro, con lo que se sabe de su compra.
struct Anotado {
    producto_id: Uuid,
    tipo: String,
    motivo: Option<String>,
    por_kilo: bool,
    cambio: i64,
    vence: Option<String>,
    pagado: Option<i64>,
    proveedor: Option<String>,
}

impl Anotado {
    fn es_llegada(&self, llegada: &Llegada<'_>) -> bool {
        self.tipo == "llegada"
            && self.producto_id == llegada.producto
            && self.por_kilo == llegada.por_kilo
            && self.cambio == llegada.cantidad
            && self.vence == llegada.vence.map(escrito_el_dia)
            && llegada.compra.is_none_or(|compra| self.dice_eso(compra))
    }

    /// Solo se compara lo que el pedido dice. Si no trae el monto y ya se completó, tampoco el proveedor:
    /// pudo corregirse entonces.
    fn dice_eso(&self, compra: DeCompra<'_>) -> bool {
        let mismo_proveedor = compra
            .proveedor
            .is_none_or(|p| self.proveedor.as_deref() == Some(p.texto()));
        match compra.pagado {
            Some(pagado) => self.pagado == Some(pagado.en_centimos()) && mismo_proveedor,
            None => self.pagado.is_some() || mismo_proveedor,
        }
    }

    /// `diferencia` es lo que hay menos lo que había. Solo una corrección lleva motivo.
    fn es_correccion(&self, correccion: &Correccion, diferencia: Option<i64>) -> bool {
        self.motivo.as_deref() == Some(correccion.motivo.nombre())
            && self.producto_id == correccion.producto
            && self.por_kilo == correccion.por_kilo
            && Some(self.cambio) == diferencia
    }
}

impl Lectura {
    /// Un producto con el costo que vale ahora. Solo para el dueño.
    pub async fn producto_con_costo(
        &mut self,
        producto: Uuid,
    ) -> Result<Option<(Producto, Option<Compra>)>, sqlx::Error> {
        let Some(producto) = self.producto(producto).await? else {
            return Ok(None);
        };
        let costo = self.ultimo_costo(producto.id, producto.por_kilo).await?;
        Ok(Some((producto, costo)))
    }

    /// Lo último que se pagó por el producto, contado en esa forma de venta.
    pub(crate) async fn ultimo_costo(
        &mut self,
        producto: Uuid,
        por_kilo: bool,
    ) -> Result<Option<Compra>, sqlx::Error> {
        let fila = sqlx::query!(
            "SELECT pagado, cantidad FROM costos
              WHERE bodega_id = $1 AND producto_id = $2 AND por_kilo = $3
              ORDER BY version DESC LIMIT 1",
            self.bodega,
            producto,
            por_kilo
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        Ok(fila.map(|fila| Compra {
            pagado: Costo::centimos(fila.pagado),
            cantidad: fila.cantidad,
        }))
    }

    /// Con cuánto se creó el producto; `None` si se creó sin contar.
    pub(crate) async fn stock_al_crear(
        &mut self,
        producto: Uuid,
    ) -> Result<Option<i64>, sqlx::Error> {
        sqlx::query_scalar!(
            "SELECT cambio FROM movimientos_stock
              WHERE bodega_id = $1 AND id = $2 AND motivo = $3",
            self.bodega,
            producto,
            Motivo::AlCrear.nombre()
        )
        .fetch_optional(&mut *self.tx)
        .await
    }

    async fn anotado(&mut self, id: Uuid) -> Result<Option<Anotado>, sqlx::Error> {
        sqlx::query_as!(
            Anotado,
            r#"SELECT m.producto_id, m.tipo, m.motivo, m.por_kilo, m.cambio,
                      to_char(m.vence, 'YYYY-MM-DD') AS vence,
                      c.pagado AS "pagado?", c.proveedor AS "proveedor?"
                 FROM movimientos_stock m
                 LEFT JOIN compras c ON c.bodega_id = m.bodega_id AND c.id = m.id
                WHERE m.bodega_id = $1 AND m.id = $2"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await
    }
}

impl Escritura {
    /// Como [`Lectura::producto_con_costo`], con lo que esta transacción ya cambió.
    pub async fn producto_con_costo(
        &mut self,
        producto: Uuid,
    ) -> Result<Option<(Producto, Option<Compra>)>, sqlx::Error> {
        self.0.producto_con_costo(producto).await
    }

    /// Suma lo que llegó y lo anota (`valores.md`, «Al recibir»).
    pub async fn recibir(
        &mut self,
        quien: Quien,
        llegada: Llegada<'_>,
    ) -> Result<Movido, sqlx::Error> {
        // Sin el producto no hay nada más que mirar: también un pedido repetido da «no existe».
        let Some(antes) = self.0.producto(llegada.producto).await? else {
            return Ok(Movido::NoExiste);
        };
        let precio = llegada.precio.map_or(antes.precio, Dinero::en_centimos);
        if let Some(anotado) = self.0.anotado(llegada.id).await? {
            let igual = anotado.es_llegada(&llegada) && precio == antes.precio;
            return Ok(if igual {
                Movido::Repetido(antes)
            } else {
                Movido::YaGuardado(antes)
            });
        }
        if antes.por_kilo != llegada.por_kilo {
            return Ok(Movido::FormaCambiada(antes));
        }

        // Se mira lo que había antes de sumar: después ya no se sabe si se había acabado.
        let vence = queda(
            antes.vence.as_deref().and_then(Dia::leer),
            llegada.vence,
            antes.stock,
            antes.contado,
        )
        .map(escrito_el_dia);

        // Nadie lo contó y ya se vendió: lo que llega es todo lo que hay.
        if !antes.contado && antes.stock < 0 {
            let a_cero = Movimiento {
                id: None,
                producto: antes.id,
                por_kilo: antes.por_kilo,
                cambio: -antes.stock,
                motivo: Some(Motivo::AlRecibir),
                vence: None,
            };
            self.agregar_al_libro(quien, a_cero).await?;
        }
        let movimiento = Movimiento {
            id: Some(llegada.id),
            producto: antes.id,
            por_kilo: llegada.por_kilo,
            cambio: llegada.cantidad,
            motivo: None,
            vence: llegada.vence,
        };
        self.agregar_al_libro(quien, movimiento).await?;
        if let Some(compra) = llegada.compra {
            self.agregar_compra(llegada.id, compra).await?;
            if let Some(pagado) = compra.pagado {
                self.agregar_costo_de_llegada(quien, llegada.id, pagado)
                    .await?;
            }
        }
        // Un solo cambio para los dos: la edición sube una vez.
        if precio != antes.precio || vence != antes.vence {
            // La versión ya la subió el libro.
            sqlx::query!(
                "UPDATE productos SET precio = $3, vence = $4::text::date, edicion = edicion + 1
                  WHERE bodega_id = $1 AND id = $2",
                self.0.bodega,
                antes.id,
                precio,
                vence
            )
            .execute(&mut *self.0.tx)
            .await?;
        }

        let despues = self.0.producto_guardado(antes.id).await?;
        self.anotar_stock(quien, Accion::MercaderiaRecibida, &antes, &despues)
            .await?;
        // De lo que se anota aquí solo pudo cambiar el precio: la fecha no va a la bitácora.
        self.anotar_producto(quien, Some(&antes), &despues).await?;
        Ok(Movido::Nuevo(despues))
    }

    /// Deja el stock en lo que se contó y lo anota (`valores.md`, «Al corregir»).
    pub async fn corregir_stock(
        &mut self,
        quien: Quien,
        correccion: Correccion,
    ) -> Result<Movido, sqlx::Error> {
        let Some(antes) = self.0.producto(correccion.producto).await? else {
            return Ok(Movido::NoExiste);
        };
        // `habia` puede ser cualquier entero. Si la resta no cabe, no es el stock de nadie.
        let diferencia = correccion.hay.checked_sub(correccion.habia);
        if let Some(anotado) = self.0.anotado(correccion.id).await? {
            return Ok(if anotado.es_correccion(&correccion, diferencia) {
                Movido::Repetido(antes)
            } else {
                Movido::YaGuardado(antes)
            });
        }
        if antes.por_kilo != correccion.por_kilo {
            return Ok(Movido::FormaCambiada(antes));
        }
        let ya_contado = correccion.motivo == Motivo::PrimerConteo && antes.contado;
        let cambio = match diferencia {
            Some(cambio) if correccion.habia == antes.stock && !ya_contado => cambio,
            _ => return Ok(Movido::StockCambiado(antes)),
        };

        let movimiento = Movimiento {
            id: Some(correccion.id),
            producto: antes.id,
            por_kilo: correccion.por_kilo,
            cambio,
            motivo: Some(correccion.motivo),
            vence: None,
        };
        self.agregar_al_libro(quien, movimiento).await?;
        let despues = self.0.producto_guardado(antes.id).await?;
        self.anotar_stock(quien, Accion::StockCorregido, &antes, &despues)
            .await?;
        Ok(Movido::Nuevo(despues))
    }

    /// Agrega una fila al libro, y con ella la base mueve `stock`, `contado` y `version`.
    pub(crate) async fn agregar_al_libro(
        &mut self,
        quien: Quien,
        movimiento: Movimiento,
    ) -> Result<(), sqlx::Error> {
        let tipo = match movimiento.motivo {
            Some(_) => "correccion",
            None => "llegada",
        };
        sqlx::query!(
            "INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, motivo, por_kilo, cambio, version, usuario_id,
                  vence)
             SELECT $1, coalesce($2, gen_random_uuid()), $3, $4, $5, $6, $7, version, $8,
                    $9::text::date
               FROM bodegas WHERE id = $1",
            self.0.bodega,
            movimiento.id,
            movimiento.producto,
            tipo,
            movimiento.motivo.map(Motivo::nombre),
            movimiento.por_kilo,
            movimiento.cambio,
            quien.usuario,
            movimiento.vence.map(escrito_el_dia)
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }

    /// Desde aquí vale este costo, que se escribió en el producto, contado en esa forma de venta.
    pub(crate) async fn agregar_costo(
        &mut self,
        quien: Quien,
        producto: Uuid,
        por_kilo: bool,
        compra: Compra,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO costos
                 (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id)
             SELECT $1, $2, $3, $4, $5, version, $6 FROM bodegas WHERE id = $1",
            self.0.bodega,
            producto,
            compra.pagado.en_centimos(),
            compra.cantidad,
            por_kilo,
            quien.usuario
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }

    /// El costo de esa llegada, copiado de su fila en el libro. Lleva su `version`: si se completa después,
    /// no pisa uno posterior.
    pub(crate) async fn agregar_costo_de_llegada(
        &mut self,
        quien: Quien,
        llegada: Uuid,
        pagado: Costo,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO costos
                 (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id, llegada_id)
             SELECT bodega_id, producto_id, $3, cambio, por_kilo, version, $4, id
               FROM movimientos_stock WHERE bodega_id = $1 AND id = $2 AND tipo = 'llegada'",
            self.0.bodega,
            llegada,
            pagado.en_centimos(),
            quien.usuario
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }

    /// Lo que el dueño dijo de la llegada `id`, aunque no haya dicho nada.
    async fn agregar_compra(&mut self, id: Uuid, compra: DeCompra<'_>) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO compras (bodega_id, id, proveedor, pagado) VALUES ($1, $2, $3, $4)",
            self.0.bodega,
            id,
            compra.proveedor.map(Proveedor::texto),
            compra.pagado.map(Costo::en_centimos)
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }

    /// Anota un cambio de stock. Sin contar, el stock va vacío.
    pub(crate) async fn anotar_stock(
        &mut self,
        quien: Quien,
        accion: Accion,
        antes: &Producto,
        despues: &Producto,
    ) -> Result<(), sqlx::Error> {
        let stock = |p: &Producto| p.contado.then_some(p.stock);
        let detalle = Detalle {
            objeto: Some(despues.id),
            antes: stock(antes),
            despues: stock(despues),
        };
        self.anotar(quien, accion, detalle).await
    }
}
