//! Los celulares que usan una bodega a la vez.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::CodigoError;

/// Un celular con la sesión abierta.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CelularAbierto {
    /// Para cerrarlo. Cambia cada vez que ese celular vuelve a entrar.
    pub id: Uuid,
    /// Marca y modelo, según el celular. Vacío: no lo dijo.
    #[schema(example = "Samsung SM-A145M")]
    pub modelo: Option<String>,
    /// Cuándo entró: milisegundos desde 1970, en UTC.
    #[schema(example = 1797954120000_i64)]
    pub entro: i64,
    /// Cuándo se usó por última vez, con 10 minutos de margen.
    #[schema(example = 1797957720000_i64)]
    pub usado: i64,
    /// Es el celular que lo pregunta.
    pub este: bool,
    /// El vendedor que entró último en él. Vacío: el dueño.
    #[schema(example = "María")]
    pub persona: Option<String>,
}

/// Respuesta de `/v1/dueno/celulares`.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CelularesAbiertos {
    /// Primero el que lo pregunta; después, del último usado al más antiguo.
    pub celulares: Vec<CelularAbierto>,
    /// Cuántos permite el plan a la vez.
    #[schema(example = 5)]
    pub tope: u32,
}

/// Cuerpo del 409 al ingresar: un error con los celulares que ocupan los lugares.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TopeDeCelulares {
    /// `tope_de_celulares`.
    pub codigo: CodigoError,
    /// Texto listo para mostrar.
    pub mensaje: String,
    /// Los que puede cerrar para entrar. Vacío si quien entra no es el dueño.
    pub celulares: Vec<CelularAbierto>,
}
