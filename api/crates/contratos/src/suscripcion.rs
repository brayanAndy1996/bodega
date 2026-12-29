//! Lo que el dueño ve de su plan (spec 022, RF-004). Aquí no hay montos ni pagos.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{EstadoDeBodega, Plan};

/// Lo que el dueño ve de su plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct MiSuscripcion {
    pub plan: Plan,
    pub estado: EstadoDeBodega,
    /// El último día de Lima cubierto por la prueba o por lo pagado.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-02-06")]
    pub ultimo_dia: String,
    /// El último día de gracia: después queda en «Solo ver».
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-02-11")]
    pub vende_hasta: String,
    /// Días que faltan para `ultimo_dia`; 0 es hoy. Vacío si ya pasó.
    #[schema(minimum = 0, example = 3)]
    pub quedan: Option<i32>,
    /// Hoy es `vende_hasta`.
    pub vende_hasta_hoy: bool,
    /// Cuántos pueden estar abiertos a la vez.
    #[schema(minimum = 1, example = 5)]
    pub celulares: i32,
    /// El administrador movió el plan hoy, y hay un pago que vale.
    pub cambio_hoy: bool,
}
