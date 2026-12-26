//! El dueño ve las ventas marcadas, con su motivo, y dice que ya las miró (RF-091).

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Query, State};
use contratos::{DatosRevision, ErrorApi, Revisadas, VentasMarcadas};

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::Dueno;

/// Las ventas que hay que mirar, con su motivo: primero la última que llegó. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/ventas-marcadas",
    operation_id = "ver_ventas_marcadas",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("despues_de" = Option<uuid::Uuid>, Query, description = "El `id` de la última venta ya recibida")
    ),
    responses(
        (status = 200, description = "Las marcadas y cuántas faltan revisar", body = VentasMarcadas),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn listar(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<VentasMarcadas>, Fallo> {
    todo!("spec 014")
}

/// El dueño ya miró las marcadas que tenía delante. Las que llegaron después siguen nuevas.
///
/// Repetirlo, o enviar un `hasta` más viejo, no cambia nada. Solo el dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/ventas-marcadas/revision",
    operation_id = "revisar_ventas_marcadas",
    tag = "dueno",
    security(("sesion" = [])),
    request_body = DatosRevision,
    responses(
        (status = 200, description = "Cuántas faltan revisar todavía", body = Revisadas),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn revisar(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _cuerpo: Result<Json<DatosRevision>, JsonRejection>,
) -> Result<Json<Revisadas>, Fallo> {
    todo!("spec 014")
}
