use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Hoja A4, hoja carta, o una etiqueta de 50×25 mm por página.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TamanoEtiquetas {
    A4,
    Carta,
    Etiquetera,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EtiquetasDeProducto {
    pub producto_id: Uuid,
    /// Sumando todas, hasta 200.
    #[schema(minimum = 1, example = 12)]
    pub cuantas: i32,
}

/// Cuerpo de `POST /v1/etiquetas`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PedidoEtiquetas {
    pub tamano: TamanoEtiquetas,
    /// En el orden en que salen. Cada producto, una sola vez.
    pub etiquetas: Vec<EtiquetasDeProducto>,
}
