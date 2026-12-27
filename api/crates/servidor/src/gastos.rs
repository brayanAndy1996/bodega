//! Los gastos y las compras del dueño, mes por mes. El concepto de un gasto no va al registro, a un
//! error ni a una dirección: puede nombrar a alguien.

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{ComprasDelMes, DatosGasto, ErrorApi, Gasto, GastosDelMes, QuitarGasto};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::{Dueno, Sesion};

/// Los gastos de un mes, del más nuevo al más antiguo, y cuánto suman. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/gastos",
    operation_id = "ver_gastos",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("mes" = Option<String>, Query, description = "Un mes de Lima, como 2026-12. Sin él, este"),
        ("despues_de" = Option<Uuid>, Query, description = "El `id` del último gasto ya recibido")
    ),
    responses(
        (status = 200, description = "Los gastos de ese mes", body = GastosDelMes),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "gasto_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _dueno: Result<Dueno, Fallo>,
    _consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<GastosDelMes>, Fallo> {
    todo!("spec 016")
}

/// Anota un gasto. Solo el dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/gastos/{gasto_id}",
    operation_id = "anotar_gasto",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("gasto_id" = Uuid, Path, description = "Lo crea la app: repetir el pedido no anota otro")
    ),
    request_body = DatosGasto,
    responses(
        (status = 200, description = "Ya estaba anotado", body = Gasto),
        (status = 201, description = "Anotado", body = Gasto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 409, description = "gasto_ya_guardado", body = ErrorApi),
        (status = 422, description = "concepto_invalido, gasto_invalido o fecha_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn anotar(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _gasto: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosGasto>, JsonRejection>,
) -> Result<(StatusCode, Json<Gasto>), Fallo> {
    todo!("spec 016")
}

/// Quita un gasto. Solo el dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/gastos/{gasto_id}/anulacion",
    operation_id = "quitar_gasto",
    tag = "dueno",
    security(("sesion" = [])),
    params(("gasto_id" = Uuid, Path, description = "El gasto")),
    request_body = QuitarGasto,
    responses(
        (status = 200, description = "Quedó quitado, ahora o antes", body = Gasto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "gasto_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn quitar(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _gasto: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<QuitarGasto>, JsonRejection>,
) -> Result<Json<Gasto>, Fallo> {
    todo!("spec 016")
}

/// Las compras de un mes, de la más nueva a la más antigua, y cuánto suman. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/compras",
    operation_id = "ver_compras",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("mes" = Option<String>, Query, description = "Un mes de Lima, como 2026-12. Sin él, este"),
        ("despues_de" = Option<Uuid>, Query, description = "El `id` de la última compra ya recibida")
    ),
    responses(
        (status = 200, description = "Las compras de ese mes", body = ComprasDelMes),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "compra_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver_compras(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _dueno: Result<Dueno, Fallo>,
    _consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<ComprasDelMes>, Fallo> {
    todo!("spec 016")
}
