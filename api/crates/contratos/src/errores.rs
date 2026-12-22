use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Qué salió mal. La app decide con esto; el texto es para la persona.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CodigoError {
    /// 400: el cuerpo o la dirección no cumplen el contrato.
    PedidoInvalido,
    /// 401: el celular no tiene cuenta o el PIN está errado; no se dice cuál.
    CredencialesInvalidas,
    /// 401: falta el token, no existe, venció o la sesión se cerró.
    SesionCerrada,
    /// 409: el celular o la bodega ya están registrados.
    CelularRegistrado,
    /// 422.
    NombreInvalido,
    /// 422.
    CelularInvalido,
    /// 422: no son 6 cifras.
    PinInvalido,
    /// 422: está en la lista de RF-083.
    PinFacil,
    /// 503: la base no responde o algo falló por dentro.
    NoDisponible,
}

/// Cuerpo de toda respuesta de error.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ErrorApi {
    pub codigo: CodigoError,
    /// Texto listo para mostrar.
    pub mensaje: String,
}
