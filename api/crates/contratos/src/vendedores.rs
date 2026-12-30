//! Los vendedores de una bodega (spec 023, RF-060 y RF-099 a RF-102). Solo salen por las rutas
//! `/v1/dueno/`.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::Pin;

// Sin `Debug` en lo que lleva un nombre, un celular o un código: no deben llegar a un registro.

/// `por_entrar`: tiene acceso y todavía no creó su PIN.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstadoDeVendedor {
    PorEntrar,
    ConAcceso,
    SinAcceso,
    SinAccesoPorPlan,
}

/// Un vendedor, como lo ve el dueño.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Vendedor {
    pub id: Uuid,
    #[schema(example = "María")]
    pub nombre: String,
    #[schema(pattern = "^9[0-9]{8}$", example = "900000002")]
    pub celular: String,
    pub estado: EstadoDeVendedor,
    /// Hasta cuándo sirve su código: milisegundos desde 1970. Vacío: no tiene uno que sirva.
    #[schema(example = 1798558800000_i64)]
    pub codigo_vence: Option<i64>,
    /// Cuándo usó la app por última vez, con 10 minutos de margen.
    #[schema(example = 1798472400000_i64)]
    pub usado: Option<i64>,
}

/// Respuesta de `GET /v1/dueno/vendedores`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ListaVendedores {
    /// Con acceso, por nombre; después, los 20 últimos sin acceso.
    pub vendedores: Vec<Vendedor>,
    /// Cuántos con acceso permite el plan. 0: Básico.
    #[schema(example = 10)]
    pub tope: u32,
}

/// Cuerpo de `PUT /v1/dueno/vendedores/{vendedor_id}`. Sin `Debug`.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosVendedor {
    /// De 1 a 40 caracteres, ya limpio.
    #[schema(example = "María")]
    pub nombre: String,
    #[schema(example = "900 000 002")]
    pub celular: String,
    /// El del dueño, no el del vendedor.
    pub pin: Pin,
}

/// Cuerpo de `POST …/codigos-de-pin`. Sin `Debug`.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmaConPin {
    /// El del dueño.
    pub pin: Pin,
}

/// Un vendedor y su código. No se guarda ni se repite.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct VendedorConCodigo {
    pub vendedor: Vendedor,
    #[schema(pattern = "^[0-9]{12}$", example = "123456789012")]
    pub codigo: String,
    /// Cuándo deja de servir: milisegundos desde 1970.
    #[schema(example = 1798558800000_i64)]
    pub vence: i64,
}
