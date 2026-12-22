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
    /// 403: al cambiar el PIN, el actual no es ese. La sesión sigue abierta.
    PinActualErrado,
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
    /// 422: el PIN nuevo es el mismo de ahora.
    PinIgual,
    /// 429: demasiados PIN errados en esta cuenta desde este celular, o en este número desde
    /// celulares que nunca entraron.
    DemasiadosIntentos,
    /// 429: demasiadas sesiones abiertas con el PIN correcto en un día.
    DemasiadosIngresos,
    /// 429: demasiados errores desde una misma conexión.
    ConexionFrenada,
    /// 429: demasiadas bodegas creadas desde una misma conexión.
    RegistrosFrenados,
    /// 503: la base no responde o algo falló por dentro.
    NoDisponible,
}

/// Cuerpo de toda respuesta de error.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ErrorApi {
    pub codigo: CodigoError,
    /// Texto listo para mostrar.
    pub mensaje: String,
    /// Cuánto falta para poder probar otra vez. Solo en los 429.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false, minimum = 1)]
    pub espera_segundos: Option<u32>,
}
