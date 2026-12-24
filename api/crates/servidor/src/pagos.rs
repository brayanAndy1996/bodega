//! Recibir y anular pagos de lo fiado. Igual que en `clientes`, ningún nombre ni celular va al
//! registro, a un error o a una dirección.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{AnularPago, ChoqueCliente, DatosPago, ErrorApi, PagoGuardado};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::{Dueno, Sesion};

/// Anota lo que un cliente pagó de lo que debe. Repetir el mismo pedido no anota otro.
///
/// Si paga en efectivo todo lo que debe, los céntimos que no se pueden dar se le perdonan.
#[utoipa::path(
    put,
    path = "/v1/clientes/{cliente_id}/pagos/{pago_id}",
    operation_id = "registrar_pago",
    tag = "clientes",
    security(("sesion" = [])),
    params(
        ("cliente_id" = Uuid, Path),
        ("pago_id" = Uuid, Path, description = "Lo crea la app")
    ),
    request_body = DatosPago,
    responses(
        (status = 200, description = "Ya estaba anotado", body = PagoGuardado),
        (status = 201, description = "Anotado", body = PagoGuardado),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "cliente_no_existe", body = ErrorApi),
        (status = 409, description = "pago_ya_guardado o pago_mayor_que_la_deuda", body = ChoqueCliente),
        (status = 422, description = "pago_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn pagar(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _ids: Result<Path<(Uuid, Uuid)>, PathRejection>,
    _cuerpo: Result<Json<DatosPago>, JsonRejection>,
) -> Result<(StatusCode, Json<PagoGuardado>), Fallo> {
    todo!("spec 011")
}

/// Deja sin efecto un pago mal anotado: la deuda vuelve. No lo borra ni se puede deshacer. Solo el
/// dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/pagos/{pago_id}/anulacion",
    operation_id = "anular_pago",
    tag = "dueno",
    security(("sesion" = [])),
    params(("pago_id" = Uuid, Path)),
    request_body = AnularPago,
    responses(
        (status = 200, description = "Ya estaba anulado", body = PagoGuardado),
        (status = 201, description = "Anulado", body = PagoGuardado),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "pago_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn anular(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _pago: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<AnularPago>, JsonRejection>,
) -> Result<(StatusCode, Json<PagoGuardado>), Fallo> {
    todo!("spec 011")
}
