//! El dueño ve qué plan tiene y hasta cuándo (spec 022, RF-004).

use axum::Json;
use axum::extract::State;
use contratos::{ErrorApi, MiSuscripcion};

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::Dueno;

/// El plan de la bodega y hasta cuándo vale. Solo el dueño.
///
/// No lleva montos ni pagos.
#[utoipa::path(
    get,
    path = "/v1/dueno/suscripcion",
    operation_id = "ver_suscripcion",
    tag = "dueno",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "Cómo está hoy, según el servidor", body = MiSuscripcion),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(estado): State<Estado>,
    Dueno(quien): Dueno,
) -> Result<Json<MiSuscripcion>, Fallo> {
    let _ = (estado, quien);
    todo!("spec 022, B1")
}
