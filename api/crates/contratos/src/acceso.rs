use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// PIN que escribe la persona. Sin `Debug` ni `Serialize`: no se muestra ni se devuelve.
#[derive(Deserialize, ToSchema)]
#[schema(value_type = String, pattern = "^[0-9]{6}$")]
pub struct Pin(String);

impl Pin {
    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Token de una sesión: 64 cifras hexadecimales. Sin `Debug`.
#[derive(Serialize, Deserialize, ToSchema)]
#[schema(value_type = String, pattern = "^[0-9a-f]{64}$")]
pub struct Token(String);

impl Token {
    pub fn nuevo(texto: String) -> Self {
        Self(texto)
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Cuerpo de `PUT /v1/bodegas/{bodega_id}`.
#[derive(Deserialize, ToSchema)]
pub struct Registro {
    /// Nombre de la bodega, de 1 a 40 caracteres.
    #[schema(example = "Bodega de ejemplo")]
    pub nombre: String,
    /// Celular del dueño, con o sin +51 y espacios.
    #[schema(example = "900 000 001")]
    pub celular: String,
    pub pin: Pin,
    /// Identificador del celular físico; lo crea la app una sola vez.
    pub dispositivo: Uuid,
    /// Marca y modelo, para que el dueño lo reconozca. Se limpia y se corta en 40 letras; si no
    /// sirve se pasa por alto.
    #[schema(example = "Samsung SM-A145M")]
    pub modelo: Option<String>,
}

/// Cuerpo de `POST /v1/sesiones`.
#[derive(Deserialize, ToSchema)]
pub struct Ingreso {
    #[schema(example = "900 000 001")]
    pub celular: String,
    pub pin: Pin,
    /// Identificador del celular físico; lo crea la app una sola vez.
    pub dispositivo: Uuid,
    /// Marca y modelo, para que el dueño lo reconozca. Se limpia y se corta en 40 letras; si no
    /// sirve se pasa por alto.
    #[schema(example = "Samsung SM-A145M")]
    pub modelo: Option<String>,
    /// Token de la última sesión de este celular, aunque ya esté cerrada. Prueba que el celular
    /// ya entró a esa cuenta. Si no sirve se pasa por alto.
    pub pase: Option<Token>,
    /// El celular que el dueño eligió cerrar para entrar en este, del 409 `tope_de_celulares`. Uno
    /// que ya estaba cerrado, o que no es suyo, se pasa por alto.
    pub cerrar: Option<Uuid>,
}

/// Cuerpo de `PUT /v1/pin`.
#[derive(Deserialize, ToSchema)]
pub struct CambioPin {
    pub actual: Pin,
    pub nuevo: Pin,
}

/// Lo que ve cada persona de su bodega.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct BodegaPropia {
    pub id: Uuid,
    #[schema(example = "Bodega de ejemplo")]
    pub nombre: String,
}

/// Respuesta del registro y del ingreso.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct SesionAbierta {
    /// Va en `Authorization: Bearer …`. Solo se entrega aquí.
    pub token: Token,
    pub bodega: BodegaPropia,
}
