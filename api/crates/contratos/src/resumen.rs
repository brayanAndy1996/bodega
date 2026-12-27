//! Cuánto se vendió hoy, en 7 días y en el mes (RF-043 y RF-099). Las ganancias van aparte, en
//! [`ResumenDueno`]: [`Resumen`] no lleva nada que diga cuánto costó algo, ni si falta saberlo.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{Centimos, Saldo};

/// Lo vendido en tres periodos que terminan hoy. No lleva ganancias ni costos.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Resumen {
    /// El día de Lima de ahora, según el servidor.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub hoy: String,
    pub de_hoy: Periodo,
    /// Hoy y los seis días anteriores.
    pub de_7_dias: Periodo,
    /// Desde el día 1 de este mes hasta hoy.
    pub del_mes: Periodo,
    /// Los mismos siete días, del más antiguo a hoy. Uno sin ventas va en 0.
    #[schema(min_items = 7, max_items = 7)]
    pub dias: Vec<DiaVendido>,
}

/// Cuenta solo las ventas y los pagos que valen: lo anulado no suma.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Periodo {
    /// Su primer día. El último es siempre hoy.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub desde: String,
    /// Cuántas ventas.
    #[schema(minimum = 0, example = 5)]
    pub ventas: i64,
    /// Lo cobrado por ellas y lo fiado, por el día de la venta.
    pub vendido: Centimos,
    /// La parte de `vendido` que se fió, aunque ya la hayan pagado.
    pub fiado: Centimos,
    /// Las ventas en efectivo y los pagos de fiados en efectivo. Puede pasar de `vendido`.
    pub efectivo: Centimos,
    /// La parte de `efectivo` que son pagos de fiados.
    pub de_pagos: Centimos,
    /// Efectivo de ventas anteriores al periodo que se anularon dentro de él. No está restado de
    /// `efectivo`.
    pub devuelto: Centimos,
    /// Los tres productos que más soles sumaron, de mayor a menor.
    #[schema(max_items = 3)]
    pub mas_vendidos: Vec<MasVendido>,
}

/// Un producto y todo lo que se vendió de él en el periodo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct MasVendido {
    pub producto_id: Uuid,
    /// El de ahora.
    #[schema(example = "Leche de ejemplo 400 g")]
    pub nombre: String,
    /// Lo que se vendió por unidad.
    #[schema(minimum = 0, example = 5)]
    pub unidades: i64,
    /// Lo que se vendió por kilo. Los dos llevan algo solo si el producto cambió de forma en el
    /// periodo.
    #[schema(minimum = 0, example = 0)]
    pub gramos: i64,
    /// La suma de sus líneas, antes del redondeo de cada venta.
    pub importe: Centimos,
}

/// Lo que se vendió un día.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DiaVendido {
    /// Un día de Lima.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub dia: String,
    pub vendido: Centimos,
}

/// El resumen con lo que solo ve el dueño.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ResumenDueno {
    pub resumen: Resumen,
    pub de_hoy: Ganancia,
    pub de_7_dias: Ganancia,
    pub del_mes: Ganancia,
}

/// Lo que se ganó en un periodo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Ganancia {
    /// Lo cobrado menos el costo de lo que tiene costo, menos los redondeos. Bajo cero, se perdió.
    /// Vacía si hubo ventas y nada de lo vendido tenía costo.
    pub ganancia: Option<Saldo>,
    /// Lo vendido que no tenía costo anotado al venderse. No está en `ganancia`.
    pub sin_costo: Centimos,
    /// Los gastos del periodo, por su fecha. No están restados de `ganancia`.
    pub gastos: Centimos,
}
