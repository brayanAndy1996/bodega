//! Vender. Ninguna respuesta de aquí lleva costos (RF-061).

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{DatosVenta, ErrorApi, VentaGuardada};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::Sesion;

/// Guarda una venta que ya ocurrió. Repetir el mismo pedido no la guarda otra vez.
#[utoipa::path(
    put,
    path = "/v1/ventas/{venta_id}",
    operation_id = "vender",
    tag = "ventas",
    security(("sesion" = [])),
    params(("venta_id" = uuid::Uuid, Path, description = "Lo crea la app")),
    request_body = DatosVenta,
    responses(
        (status = 200, description = "Ya estaba guardada", body = VentaGuardada),
        (status = 201, description = "Guardada", body = VentaGuardada),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "venta_ya_guardada", body = ErrorApi),
        (status = 422, description = "venta_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn vender(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    venta: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosVenta>, JsonRejection>,
) -> Result<(StatusCode, Json<VentaGuardada>), Fallo> {
    todo!()
}
