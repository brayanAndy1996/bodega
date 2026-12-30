//! Completar lo pagado de una llegada y anular una compra (spec 023, RF-016 y RF-044; ADR 0007). La lista
//! está en `gastos.rs`.

use dominio::Costo;
use dominio::stock::Proveedor;
use uuid::Uuid;

use crate::{CompraHecha, Escritura, Producto, Quien};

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
        let _ = (quien, lo_pagado);
        todo!("spec 023, B2c")
    }

    /// Deja una compra sin efecto y la resta del stock, salvo que alguien lo haya contado después
    /// (`valores.md`, «Anular»). Su costo lo esconde la base.
    pub async fn anular_compra(
        &mut self,
        quien: Quien,
        id: Uuid,
    ) -> Result<CompraAnulada, sqlx::Error> {
        let _ = (quien, id);
        todo!("spec 023, B2c")
    }
}
