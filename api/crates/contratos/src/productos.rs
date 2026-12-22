use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Dinero en céntimos enteros.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(value_type = i64, minimum = 0, example = 450)]
pub struct Centimos(pub i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeVendePor {
    Unidad,
    Kilo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Producto {
    pub id: Uuid,
    pub nombre: String,
    pub se_vende_por: SeVendePor,
    /// Por unidad o por kilo, según `se_vende_por`.
    pub precio: Centimos,
}

/// Respuesta de `GET /v1/productos`, ordenada por nombre.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ListaProductos {
    pub productos: Vec<Producto>,
}
