//! Lo vendido, lo recibido y lo ganado en tres periodos que terminan hoy (spec 015, RF-043). Se suma
//! cada vez: una venta que llega días después, o que se anula, cambia días ya pasados.

use dominio::Dinero;
use dominio::dia::Dia;
use uuid::Uuid;

use crate::Lectura;

/// Aquí no van ganancias ni nada que diga si falta un costo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumen {
    /// Como «2026-12-22», igual que todos los días de aquí.
    pub hoy: String,
    pub de_hoy: Periodo,
    pub de_7_dias: Periodo,
    pub del_mes: Periodo,
    /// Siete, del más antiguo a hoy.
    pub dias: Vec<DiaVendido>,
}

/// Lo que vale entre `desde` y hoy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Periodo {
    pub desde: String,
    pub ventas: i64,
    pub vendido: Dinero,
    /// La parte de `vendido` que se fió.
    pub fiado: Dinero,
    /// De ventas y de pagos de fiados.
    pub efectivo: Dinero,
    /// La parte de `efectivo` que son pagos.
    pub de_pagos: Dinero,
    /// Lo cobrado en efectivo antes de `desde` y anulado desde entonces. No se resta de `efectivo`.
    pub devuelto: Dinero,
    /// Tres como máximo, de mayor a menor importe.
    pub mas_vendidos: Vec<MasVendido>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasVendido {
    pub producto: Uuid,
    /// El de ahora.
    pub nombre: String,
    pub unidades: i64,
    pub gramos: i64,
    /// Antes del redondeo de cada venta.
    pub importe: Dinero,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiaVendido {
    pub dia: String,
    pub vendido: Dinero,
}

/// Las de los mismos periodos. Solo las ve el dueño.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ganancias {
    pub de_hoy: Ganancia,
    pub de_7_dias: Ganancia,
    pub del_mes: Ganancia,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ganancia {
    /// Bajo cero, se perdió. `None`: hubo ventas y ninguna línea tenía costo.
    pub ganancia: Option<Dinero>,
    /// Lo que suman las líneas sin costo.
    pub sin_costo: Dinero,
}

impl Lectura {
    /// El día de ahora en Lima, según la base.
    pub async fn hoy(&mut self) -> Result<Dia, sqlx::Error> {
        todo!("spec 015")
    }

    /// Lo vendido y lo recibido en los periodos que terminan en `hoy` (`valores.md`, «Qué cuenta,
    /// dónde y en qué día»). Lo de después de `hoy` no cuenta.
    pub async fn resumen(&mut self, _hoy: Dia) -> Result<Resumen, sqlx::Error> {
        todo!("spec 015")
    }

    /// Lo ganado en esos mismos periodos (`valores.md`, «La ganancia»). Solo la llama la ruta del
    /// dueño.
    pub async fn ganancias(&mut self, _hoy: Dia) -> Result<Ganancias, sqlx::Error> {
        todo!("spec 015")
    }
}
