use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::Secreto;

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

/// Qué es una persona en su bodega. No cambia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Rol {
    Dueno,
    Vendedor,
}

// El dato `todas` de `DELETE /v1/sesiones/actual`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Todas {
    Si,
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
    /// Con el PIN correcto, y si entra el dueño, cierra antes todos los demás celulares de la bodega.
    /// Manda sobre `cerrar`. Con el PIN de un vendedor se pasa por alto.
    pub cerrar_los_demas: Option<bool>,
}

/// Cuerpo de `PUT /v1/pin`.
#[derive(Deserialize, ToSchema)]
pub struct CambioPin {
    pub actual: Pin,
    pub nuevo: Pin,
}

/// Respuesta de `GET /v1/ayuda`.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct Ayuda {
    /// El celular de quien alquila la app. Vacío si no se configuró.
    #[schema(pattern = "^9[0-9]{8}$", example = "900000009")]
    pub whatsapp: Option<String>,
}

/// Cuerpo de `POST /v1/pin/olvidado`.
#[derive(Deserialize, ToSchema)]
pub struct PinConCodigo {
    #[schema(example = "900 000 001")]
    pub celular: String,
    /// Las 12 cifras, sin espacios. Con otra forma es un código errado.
    #[schema(value_type = String, pattern = "^[0-9]{12}$", example = "123456789012")]
    pub codigo: Secreto,
    pub nuevo: Pin,
    /// Identificador del celular físico; lo crea la app una sola vez.
    pub dispositivo: Uuid,
    /// Marca y modelo, para que el dueño lo reconozca. Se limpia y se corta en 40 letras; si no
    /// sirve se pasa por alto.
    #[schema(example = "Samsung SM-A145M")]
    pub modelo: Option<String>,
}

/// Respuesta de `POST /v1/pin/olvidado`.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct PinCreado {
    /// Va en `Authorization: Bearer …`. Solo se entrega aquí.
    pub token: Token,
    pub bodega: BodegaPropia,
    /// Cuándo se creó el código: milisegundos desde 1970. Al dueño se lo da el administrador; a un
    /// vendedor, su dueño.
    #[schema(example = 1798472400000_i64)]
    pub restablecido: i64,
    pub rol: Rol,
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
    pub rol: Rol,
    /// Cuántos estaban abiertos y se cerraron al entrar. Solo si el pedido traía `cerrar_los_demas`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub celulares_cerrados: Option<u32>,
}
