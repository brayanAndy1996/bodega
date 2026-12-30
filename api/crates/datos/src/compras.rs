//! Completar lo pagado de una llegada y anular una compra (spec 023, RF-016 y RF-044; ADR 0007). La lista
//! está en `gastos.rs`.

use dominio::Costo;
use dominio::stock::Proveedor;
use uuid::Uuid;

use crate::{Accion, CompraHecha, Detalle, Escritura, Producto, Quien};

/// Lo que el dueño escribe de una llegada que no decía cuánto costó.
#[derive(Clone, Copy, Debug)]
pub struct LoPagado<'a> {
    /// La llegada.
    pub id: Uuid,
    pub pagado: Costo,
    /// Sin él, queda el que había.
    pub proveedor: Option<&'a Proveedor>,
}

/// Qué pasó al completar. Solo con `Ahora` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Completada {
    Ahora(CompraHecha),
    /// Ya decía eso.
    Antes(CompraHecha),
    /// Ya decía otra cosa: no se cambia.
    ConOtrosDatos,
    Anulada,
    /// La bodega no tiene esa llegada.
    NoExiste,
}

/// Qué pasó al anular. Solo con `Ahora` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum CompraAnulada {
    /// El producto como quedó, y si se restó del stock.
    Ahora { producto: Producto, resto: bool },
    /// Ya estaba anulada. El producto va como está hoy; `resto` dice qué pasó al anularla.
    Antes { producto: Producto, resto: bool },
    /// La bodega no tiene esa llegada.
    NoExiste,
}

impl Escritura {
    /// Escribe lo pagado y agrega el costo con la `version` de esa llegada: no pisa el de una compra
    /// posterior (`valores.md`, «Completar»).
    pub async fn completar_compra(
        &mut self,
        quien: Quien,
        lo_pagado: LoPagado<'_>,
    ) -> Result<Completada, sqlx::Error> {
        let Some((compra, anulada)) = self.0.compra(lo_pagado.id).await? else {
            return Ok(Completada::NoExiste);
        };
        if anulada {
            return Ok(Completada::Anulada);
        }
        let proveedor = lo_pagado.proveedor.map(Proveedor::texto);
        if let Some(pagado) = compra.pagado {
            let igual = pagado.en_centimos() == lo_pagado.pagado.en_centimos()
                && (proveedor.is_none() || proveedor == compra.proveedor.as_deref());
            return Ok(if igual {
                Completada::Antes(compra)
            } else {
                Completada::ConOtrosDatos
            });
        }
        // La que anotó un vendedor no tenía fila. Si ya dijera cuánto, la base la rechaza.
        sqlx::query!(
            "INSERT INTO compras (bodega_id, id, proveedor, pagado) VALUES ($1, $2, $3, $4)
             ON CONFLICT (bodega_id, id) DO UPDATE
                 SET pagado = excluded.pagado,
                     proveedor = coalesce(excluded.proveedor, compras.proveedor)",
            self.0.bodega,
            lo_pagado.id,
            proveedor,
            lo_pagado.pagado.en_centimos()
        )
        .execute(&mut *self.0.tx)
        .await?;
        self.agregar_costo_de_llegada(quien, lo_pagado.id, lo_pagado.pagado)
            .await?;
        self.anotar_compra(quien, Accion::CompraCompletada, lo_pagado.id)
            .await?;
        let (compra, _) = self
            .0
            .compra(lo_pagado.id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?;
        Ok(Completada::Ahora(compra))
    }

    /// Deja una compra sin efecto y la resta del stock, salvo que alguien lo haya contado después
    /// (`valores.md`, «Anular»). Su costo lo esconde la base.
    pub async fn anular_compra(
        &mut self,
        quien: Quien,
        id: Uuid,
    ) -> Result<CompraAnulada, sqlx::Error> {
        let Some(llegada) = sqlx::query!(
            r#"SELECT m.producto_id, a.id IS NOT NULL AS "anulada!", d.id IS NOT NULL AS "restada!"
                 FROM movimientos_stock m
                 LEFT JOIN compras_anuladas a ON a.bodega_id = m.bodega_id AND a.id = m.id
                 LEFT JOIN movimientos_stock d ON d.bodega_id = m.bodega_id AND d.anula = m.id
                WHERE m.bodega_id = $1 AND m.id = $2 AND m.tipo = 'llegada'"#,
            self.0.bodega,
            id
        )
        .fetch_optional(&mut *self.0.tx)
        .await?
        else {
            return Ok(CompraAnulada::NoExiste);
        };
        if llegada.anulada {
            return Ok(CompraAnulada::Antes {
                producto: self.0.producto_guardado(llegada.producto_id).await?,
                resto: llegada.restada,
            });
        }
        // La anulación y su fila del libro, en una sola orden. No se resta si después contaron, corrigieron
        // o cambió la forma de venta, aunque haya vuelto: ahí el stock ya empezó de nuevo.
        let restadas = sqlx::query!(
            "WITH anulada AS (
                 INSERT INTO compras_anuladas (bodega_id, id, usuario_id, version)
                 SELECT $1, $2, $3, version FROM bodegas WHERE id = $1
                 RETURNING version
             )
             INSERT INTO movimientos_stock
                 (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id, anula)
             SELECT $1, m.producto_id, 'anulacion', m.por_kilo, -m.cambio, a.version, $3, m.id
               FROM anulada a, movimientos_stock m
               JOIN productos p ON p.bodega_id = m.bodega_id AND p.id = m.producto_id
              WHERE m.bodega_id = $1 AND m.id = $2
                AND (p.se_vende_por = 'kilo') = m.por_kilo
                AND NOT EXISTS (SELECT FROM movimientos_stock c
                                 WHERE c.bodega_id = $1 AND c.producto_id = m.producto_id
                                   AND c.version > m.version AND c.motivo <> 'al_recibir')",
            self.0.bodega,
            id,
            quien.usuario
        )
        .execute(&mut *self.0.tx)
        .await?
        .rows_affected();
        self.anotar_compra(quien, Accion::CompraAnulada, id).await?;
        // El stock lo movió la base: se lee como quedó.
        Ok(CompraAnulada::Ahora {
            producto: self.0.producto_guardado(llegada.producto_id).await?,
            resto: restadas > 0,
        })
    }

    /// Solo quién y qué llegada: ni el monto, ni el proveedor, ni quién la había anotado.
    async fn anotar_compra(
        &mut self,
        quien: Quien,
        accion: Accion,
        llegada: Uuid,
    ) -> Result<(), sqlx::Error> {
        let detalle = Detalle {
            objeto: Some(llegada),
            ..Detalle::default()
        };
        self.anotar(quien, accion, detalle).await
    }
}
