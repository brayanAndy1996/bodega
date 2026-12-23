//! Ver las ventas ya hechas y anular una. Ninguna respuesta de aquí lleva costos, marcas ni quién
//! la hizo (RF-061).

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{DatosAnulacion, ErrorApi, VentaAnulada, VentaDetalle, VentasDelDia};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::Sesion;

/// Las ventas de un día, de la más nueva a la más antigua, y cuánto suman.
#[utoipa::path(
    get,
    path = "/v1/ventas",
    operation_id = "listar_ventas",
    tag = "ventas",
    security(("sesion" = [])),
    params(
        ("dia" = Option<String>, Query, description = "Un día de Lima, como 2026-12-22. Sin él, hoy"),
        ("despues_de" = Option<Uuid>, Query, description = "El `id` de la última venta ya recibida")
    ),
    responses(
        (status = 200, description = "Las ventas de ese día", body = VentasDelDia),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn listar(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<VentasDelDia>, Fallo> {
    todo!("spec 009")
}

/// Una venta con sus líneas, esté anulada o no.
#[utoipa::path(
    get,
    path = "/v1/ventas/{venta_id}",
    operation_id = "ver_venta",
    tag = "ventas",
    security(("sesion" = [])),
    params(("venta_id" = Uuid, Path)),
    responses(
        (status = 200, description = "La venta", body = VentaDetalle),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _venta: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<VentaDetalle>, Fallo> {
    todo!("spec 009")
}

/// Deja una venta sin efecto y devuelve al stock lo que movió. No la borra ni se puede deshacer.
///
/// Repetirlo desde el mismo celular no la anula otra vez.
#[utoipa::path(
    put,
    path = "/v1/ventas/{venta_id}/anulacion",
    operation_id = "anular_venta",
    tag = "ventas",
    security(("sesion" = [])),
    params(("venta_id" = Uuid, Path)),
    request_body = DatosAnulacion,
    responses(
        (status = 200, description = "Ya la había anulado la misma persona desde este celular", body = VentaAnulada),
        (status = 201, description = "Anulada", body = VentaAnulada),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 409, description = "venta_ya_anulada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn anular(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _venta: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosAnulacion>, JsonRejection>,
) -> Result<(StatusCode, Json<VentaAnulada>), Fallo> {
    todo!("spec 009")
}
