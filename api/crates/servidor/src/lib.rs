//! Rutas de la API de Mi Bodega.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use contratos::{EstadoBase, Salud};
use datos::Base;
use utoipa::OpenApi;

/// Dice si el servidor está vivo y si la base de datos responde.
#[utoipa::path(
    get,
    path = "/v1/salud",
    operation_id = "salud",
    tag = "sistema",
    responses(
        (status = 200, description = "El servidor y la base responden", body = Salud),
        (status = 503, description = "El servidor vive, pero la base no responde", body = Salud)
    )
)]
async fn salud(State(base): State<Base>) -> (StatusCode, Json<Salud>) {
    let (codigo, base) = if base.responde().await {
        (StatusCode::OK, EstadoBase::Responde)
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, EstadoBase::NoResponde)
    };
    let version = env!("CARGO_PKG_VERSION").to_owned();
    (codigo, Json(Salud { base, version }))
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Mi Bodega",
        description = "API de Mi Bodega",
        version = "0.1.0"
    ),
    paths(salud)
)]
struct Api;

/// Todas las rutas del servidor.
pub fn rutas(base: Base) -> Router {
    Router::new()
        .route("/v1/salud", get(salud))
        .with_state(base)
}

/// El contenido de `openapi.json`.
pub fn openapi() -> Result<String, impl std::error::Error> {
    Api::openapi().to_pretty_json().map(|json| json + "\n")
}
