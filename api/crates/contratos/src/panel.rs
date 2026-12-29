//! El panel del administrador (RF-070, RF-071 y RF-104). Lo que ve de una bodega es una lista
//! cerrada: ningún tipo de aquí lleva ventas, clientes, productos ni costos.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{Centimos, Token};

// Sin `Debug` en lo que lleva un secreto, el nombre o el celular de una bodega, o lo buscado: no debe
// llegar a un registro.

/// Contraseña o código que escribe el administrador, o el código con que el dueño crea su PIN. Sin
/// `Debug` ni `Serialize`: no se muestra ni se devuelve.
#[derive(Deserialize)]
pub struct Secreto(String);

impl Secreto {
    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Cuerpo de `POST /v1/panel/sesiones`.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IngresoDelPanel {
    #[schema(example = "ejemplo")]
    pub usuario: String,
    /// La contraseña. Los guiones, los espacios y las mayúsculas no cuentan.
    #[schema(value_type = String)]
    pub clave: Secreto,
    /// 6 cifras. Los espacios no cuentan.
    #[schema(value_type = String)]
    pub codigo: Secreto,
}

/// Respuesta del ingreso al panel.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct SesionDelPanel {
    /// Va en `Authorization: Bearer …`. Solo se entrega aquí y solo sirve en `/v1/panel/`.
    pub token: Token,
    #[schema(example = "ejemplo")]
    pub usuario: String,
    /// Cuándo empezó la sesión anterior de este administrador: milisegundos desde 1970. Vacío si es
    /// la primera.
    #[schema(example = 1797957720000_i64)]
    pub anterior: Option<i64>,
}

/// Qué bodegas se piden.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Filtro {
    /// Las que vencen de hoy a 7 días más, y las que están en gracia.
    PorVencer,
    SoloVer,
    Todas,
}

/// Cuerpo de `POST /v1/panel/bodegas/buscar`.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BuscarBodegas {
    pub filtro: Filtro,
    /// Parte del nombre o del celular.
    #[schema(max_length = 40)]
    pub texto: Option<String>,
    /// El de la página anterior, tal como llegó.
    #[schema(pattern = "^[0-9]{1,16}\\.[0-9a-f-]{36}$")]
    pub siguiente: Option<String>,
}

/// Lo que alquila una bodega.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Basico,
    Negocio,
}

/// Cómo está hoy la suscripción de una bodega.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstadoDeBodega {
    Prueba,
    Activa,
    Gracia,
    SoloVer,
}

/// Todo lo que el administrador ve de una bodega. Un campo más es un cambio de la spec.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BodegaDelPanel {
    pub id: Uuid,
    #[schema(example = "Bodega inventada")]
    pub nombre: String,
    /// El del dueño. Vacío si nadie entra con esa bodega.
    #[schema(example = "900000001")]
    pub celular: Option<String>,
    pub plan: Plan,
    pub estado: EstadoDeBodega,
    /// El último día de Lima cubierto por la prueba o por lo pagado.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-02-06")]
    pub ultimo_dia: String,
    /// El día de Lima en que se registró.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub registrada: String,
}

/// Respuesta de `POST /v1/panel/bodegas/buscar`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ListaDeBodegas {
    /// El día de ahora según el servidor.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-02-01")]
    pub hoy: String,
    #[schema(max_items = 50)]
    pub bodegas: Vec<BodegaDelPanel>,
    /// Para pedir la página que sigue. Vacío si no hay más.
    pub siguiente: Option<String>,
}

/// Una bodega, sus pagos y qué pasa si se activa o se deshace el último.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BodegaConPagos {
    pub bodega: BodegaDelPanel,
    /// El último día si se activa por 1 mes, por 2… Se corta donde pasaría del tope. Como
    /// `ultimo_dia`.
    #[schema(max_items = 12, example = json!(["2027-03-06", "2027-04-06"]))]
    pub si_activas: Vec<String>,
    /// Vacío si no hay nada que deshacer.
    pub deshacer: Option<AlDeshacer>,
    /// De la más nueva a la más vieja.
    #[schema(max_items = 24)]
    pub activaciones: Vec<Activacion>,
}

/// Cómo quedaría si se deshace la última activación.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AlDeshacer {
    pub activacion_id: Uuid,
    pub plan: Plan,
    pub estado: EstadoDeBodega,
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-01-06")]
    pub ultimo_dia: String,
}

/// Un pago que anotó el administrador.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Activacion {
    pub id: Uuid,
    /// El día de Lima en que se anotó.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-02-01")]
    pub dia: String,
    /// Su usuario.
    #[schema(example = "ejemplo")]
    pub administrador: String,
    pub plan: Plan,
    #[schema(minimum = 1, maximum = 12, example = 1)]
    pub meses: i32,
    pub monto: Centimos,
    /// Hasta qué día la dejó cubierta.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-03-06")]
    pub ultimo_dia: String,
    pub deshecha: bool,
}

/// Cuerpo de `PUT /v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosActivacion {
    pub plan: Plan,
    #[schema(minimum = 1, maximum = 12, example = 1)]
    pub meses: i32,
    /// Lo recibido: de 0 a 9 999 999. 0 es sin cobro.
    pub monto: Centimos,
    /// El que se vio en `si_activas`. Si ya no es ese, 409 `bodega_cambiada`.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2027-03-06")]
    pub ultimo_dia: String,
}

/// Respuesta de `POST /v1/panel/bodegas/{bodega_id}/codigos-de-pin`. No se guarda ni se repite.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct CodigoDePin {
    #[schema(pattern = "^[0-9]{12}$", example = "123456789012")]
    pub codigo: String,
    /// Cuándo deja de servir: milisegundos desde 1970.
    #[schema(example = 1798558800000_i64)]
    pub vence: i64,
}
