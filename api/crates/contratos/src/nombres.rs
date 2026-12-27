use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Respuesta de `GET /v1/nombres/{codigo}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct NombreEncontrado {
    /// De 1 a 60 caracteres, listo para la casilla. Viene de Open Food Facts: hay que decirlo donde
    /// se muestre.
    #[schema(required = true, example = "Leche evaporada Vaquita 400 g")]
    pub nombre: Option<String>,
}
