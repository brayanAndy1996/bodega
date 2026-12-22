//! Errores de la API, con los textos de `contrato/valores.md`.

use std::time::Duration;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use contratos::{CodigoError, ErrorApi};

/// Plazo para cada paso con la base. Se cuenta aquí: una base congelada no cumple
/// `statement_timeout`.
const PLAZO_BASE: Duration = Duration::from_millis(2500);

/// Lo que se le responde a la app cuando un pedido no sale bien.
pub(crate) struct Fallo(pub(crate) CodigoError);

impl Fallo {
    /// Algo falló por dentro. `que` va al registro y no lleva datos de nadie.
    pub(crate) fn interno(que: &str) -> Self {
        eprintln!("Fallo: {que}");
        Self(CodigoError::NoDisponible)
    }
}

impl From<datos::Error> for Fallo {
    fn from(error: datos::Error) -> Self {
        Self::interno(&datos::motivo(&error))
    }
}

/// Toda consulta de una ruta pasa por aquí. Al vencer el plazo se abandona, y la transacción
/// que estuviera abierta se deshace.
pub(crate) async fn a_tiempo<T>(
    consulta: impl Future<Output = Result<T, datos::Error>>,
) -> Result<T, Fallo> {
    match tokio::time::timeout(PLAZO_BASE, consulta).await {
        Ok(resultado) => Ok(resultado?),
        Err(_) => Err(Fallo::interno("la base no respondió a tiempo")),
    }
}

// Los rechazos de axum repiten parte de lo enviado: se descartan.
impl From<JsonRejection> for Fallo {
    fn from(_: JsonRejection) -> Self {
        Self(CodigoError::PedidoInvalido)
    }
}

impl From<PathRejection> for Fallo {
    fn from(_: PathRejection) -> Self {
        Self(CodigoError::PedidoInvalido)
    }
}

impl IntoResponse for Fallo {
    fn into_response(self) -> Response {
        use CodigoError as C;

        let (estado, mensaje) = match self.0 {
            C::PedidoInvalido => (
                StatusCode::BAD_REQUEST,
                "La app envió algo que el servidor no entiende. Actualiza la app.",
            ),
            C::CredencialesInvalidas => (
                StatusCode::UNAUTHORIZED,
                "El celular o el PIN no son correctos.",
            ),
            C::SesionCerrada => (
                StatusCode::UNAUTHORIZED,
                "Vuelve a entrar con tu celular y tu PIN.",
            ),
            C::PinActualErrado => (
                StatusCode::FORBIDDEN,
                "Ese no es tu PIN de ahora. Prueba otra vez.",
            ),
            C::CelularRegistrado => (
                StatusCode::CONFLICT,
                "Ese celular ya tiene una cuenta. Toca «Ya tengo cuenta».",
            ),
            C::NombreInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe el nombre de tu bodega, con 40 letras como máximo.",
            ),
            C::CelularInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe un celular de 9 números que empiece en 9.",
            ),
            C::PinInvalido => (StatusCode::UNPROCESSABLE_ENTITY, "El PIN tiene 6 números."),
            C::PinFacil => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Ese PIN es fácil de adivinar. Elige otro.",
            ),
            C::PinIgual => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "El PIN nuevo es igual al de ahora. Elige otro.",
            ),
            C::DemasiadosIntentos => (
                StatusCode::TOO_MANY_REQUESTS,
                "El PIN se escribió mal varias veces. Por seguridad, hay que esperar.",
            ),
            C::ConexionFrenada => (
                StatusCode::TOO_MANY_REQUESTS,
                "Hay muchos errores desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.",
            ),
            C::RegistrosFrenados => (
                StatusCode::TOO_MANY_REQUESTS,
                "Hoy se crearon muchas bodegas desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.",
            ),
            C::NoDisponible => (
                StatusCode::SERVICE_UNAVAILABLE,
                "El servidor no responde. Prueba de nuevo en un minuto.",
            ),
        };
        let cuerpo = ErrorApi {
            codigo: self.0,
            mensaje: mensaje.to_owned(),
            espera_segundos: None,
        };
        (estado, Json(cuerpo)).into_response()
    }
}
