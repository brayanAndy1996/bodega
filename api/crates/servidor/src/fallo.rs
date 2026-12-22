//! Errores de la API, con los textos de `contrato/valores.md`.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use contratos::{CodigoError, ErrorApi};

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
            C::NoDisponible => (
                StatusCode::SERVICE_UNAVAILABLE,
                "El servidor no responde. Prueba de nuevo en un minuto.",
            ),
        };
        let cuerpo = ErrorApi {
            codigo: self.0,
            mensaje: mensaje.to_owned(),
        };
        (estado, Json(cuerpo)).into_response()
    }
}
