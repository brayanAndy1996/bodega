//! El resumen de hoy, 7 días y el mes. El de todos no lleva ganancias ni dice si falta un costo
//! (RF-061 y RF-099): eso solo sale por la ruta del dueño.

use axum::Json;
use axum::extract::State;
use contratos::{ErrorApi, Resumen, ResumenDueno};

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::{Dueno, Sesion};

/// Lo vendido hoy, en 7 días y en el mes. No lleva ganancias ni costos.
#[utoipa::path(
    get,
    path = "/v1/resumen",
    operation_id = "ver_resumen",
    tag = "resumen",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "El resumen", body = Resumen),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(State(_estado): State<Estado>, _sesion: Sesion) -> Result<Json<Resumen>, Fallo> {
    todo!("spec 015")
}

/// El resumen con la ganancia. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/resumen",
    operation_id = "ver_resumen_dueno",
    tag = "dueno",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "El resumen y las ganancias, del mismo instante", body = ResumenDueno),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver_como_dueno(
    State(_estado): State<Estado>,
    _dueno: Dueno,
) -> Result<Json<ResumenDueno>, Fallo> {
    todo!("spec 015")
}
