//! Lo que un cliente paga de lo que debe.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{Centimos, Cliente, MovimientoDeCuenta};

/// Con qué pagó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MedioDeCobro {
    Efectivo,
    YapePlin,
    Tarjeta,
}

/// Cuerpo de `PUT /v1/clientes/{cliente_id}/pagos/{pago_id}`: un pago que ya se recibió.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosPago {
    /// Lo que entregó, sin el vuelto. En efectivo termina en cero: no hay monedas más chicas.
    pub monto: Centimos,
    pub medio: MedioDeCobro,
}

/// Cuerpo de `PUT /v1/dueno/pagos/{pago_id}/anulacion`: va vacío, `{}`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AnularPago {}

/// El pago como está ahora, y a quién y cuánto le queda.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct PagoGuardado {
    pub pago: MovimientoDeCuenta,
    pub cliente: Cliente,
}
