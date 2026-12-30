//! El dueño completa lo pagado de una llegada y anula una compra (spec 023, RF-016 y RF-044). La lista está
//! en `gastos.rs`.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{AnularCompra, Compra, CompraAnulada, DatosDeCompra, ErrorApi};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::Dueno;

/// Escribe lo que costó una llegada que no lo decía.
///
/// No cambia lo que ya se vendió, ni el costo de una compra posterior.
#[utoipa::path(
    put,
    path = "/v1/dueno/compras/{compra_id}/pagado",
    operation_id = "completar_compra",
    tag = "dueno",
    security(("sesion" = [])),
    params(("compra_id" = Uuid, Path, description = "El de su llegada")),
    request_body = DatosDeCompra,
    responses(
        (status = 200, description = "Ya decía eso", body = Compra),
        (status = 201, description = "Completada", body = Compra),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 404, description = "compra_no_existe", body = ErrorApi),
        (status = 409, description = "compra_anulada o compra_ya_completada", body = ErrorApi),
        (status = 422, description = "costo_invalido o proveedor_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn completar(
    State(_estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    compra: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosDeCompra>, JsonRejection>,
) -> Result<(StatusCode, Json<Compra>), Fallo> {
    let Path(_id) = compra?;
    let Json(_pedido) = cuerpo?;
    let Dueno(_quien) = dueno?;
    todo!("spec 023, B2c")
}

/// Deja sin efecto una compra mal anotada. No se puede deshacer.
///
/// Se resta del stock, salvo que alguien lo haya contado después.
#[utoipa::path(
    put,
    path = "/v1/dueno/compras/{compra_id}/anulacion",
    operation_id = "anular_compra",
    tag = "dueno",
    security(("sesion" = [])),
    params(("compra_id" = Uuid, Path, description = "El de su llegada")),
    request_body = AnularCompra,
    responses(
        (status = 200, description = "Ya estaba anulada", body = CompraAnulada),
        (status = 201, description = "Anulada", body = CompraAnulada),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 404, description = "compra_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn anular(
    State(_estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    compra: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<AnularCompra>, JsonRejection>,
) -> Result<(StatusCode, Json<CompraAnulada>), Fallo> {
    let Path(_id) = compra?;
    let Json(AnularCompra {}) = cuerpo?;
    let Dueno(_quien) = dueno?;
    todo!("spec 023, B2c")
}
