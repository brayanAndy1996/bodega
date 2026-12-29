//! El dueño ve qué plan tiene y hasta cuándo (spec 022, RF-004).

use axum::Json;
use axum::extract::State;
use contratos::{ErrorApi, MiSuscripcion};

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::panel::{escrito, estado_de, plan_escrito};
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
    let suya =
        a_tiempo(async { estado.base.leer(quien.bodega).await?.suscripcion().await }).await?;
    let (hoy, plazo) = (suya.hoy, suya.plazo);
    let vende_hasta = plazo.vende_hasta();
    Ok(Json(MiSuscripcion {
        plan: plan_escrito(suya.plan),
        estado: estado_de(plazo, hoy),
        ultimo_dia: escrito(plazo.ultimo_dia()),
        vende_hasta: escrito(vende_hasta),
        quedan: plazo.quedan(hoy).map(|dias| dias as i32),
        vende_hasta_hoy: hoy == vende_hasta,
        celulares: suya.plan.tope_de_celulares() as i32,
        cambio_hoy: suya.cambio_hoy,
    }))
}
