//! Crear un PIN nuevo con el código que dio el administrador (spec 021, RF-106; ADR 0015).

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use contratos::{ErrorApi, PinConCodigo, PinCreado};

use crate::Estado;
use crate::conexion::Conexion;
use crate::fallo::Fallo;

/// Crea un PIN nuevo con el código que dio el administrador, y abre una sesión.
///
/// Cierra las demás sesiones de esa persona. El código sirve una vez.
#[utoipa::path(
    post,
    path = "/v1/pin/olvidado",
    operation_id = "crear_pin_con_codigo",
    tag = "acceso",
    request_body = PinConCodigo,
    responses(
        (status = 201, description = "PIN cambiado y sesión abierta", body = PinCreado),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "codigo_de_pin_errado: no dice si hay cuenta, si hay código ni si venció", body = ErrorApi),
        (status = 422, description = "celular_invalido, pin_invalido o pin_facil", body = ErrorApi),
        (status = 429, description = "conexion_frenada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn crear(
    State(estado): State<Estado>,
    conexion: Conexion,
    cuerpo: Result<Json<PinConCodigo>, JsonRejection>,
) -> Result<(StatusCode, Json<PinCreado>), Fallo> {
    let Json(pedido) = cuerpo?;
    let _ = (estado, conexion, pedido);
    todo!("spec 021, B1")
}
