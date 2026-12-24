//! El dueño ve los celulares que usan su bodega y cierra cualquiera (RF-085).

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use contratos::{CelularAbierto, CelularesAbiertos, ErrorApi};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::{Dueno, Sesion};

pub(crate) fn para_la_app(celular: datos::CelularAbierto) -> CelularAbierto {
    CelularAbierto {
        id: celular.id,
        modelo: celular.modelo,
        entro: celular.entro,
        usado: celular.usado,
        este: celular.este,
    }
}

/// Los celulares con la sesión abierta en esta bodega. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/celulares",
    operation_id = "ver_celulares",
    tag = "dueno",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "Los abiertos y cuántos permite el plan", body = CelularesAbiertos),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(_estado): State<Estado>,
    _dueno: Dueno,
    _sesion: Sesion,
) -> Result<Json<CelularesAbiertos>, Fallo> {
    todo!("spec 013")
}

/// Cierra la sesión de un celular: desde ese momento no recibe nada. Solo el dueño.
///
/// Cerrarlo otra vez no cambia nada. Para volver a entrar en él hacen falta el celular y el PIN.
#[utoipa::path(
    delete,
    path = "/v1/dueno/celulares/{celular_id}",
    operation_id = "cerrar_celular",
    tag = "dueno",
    security(("sesion" = [])),
    params(("celular_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Cerrado: los que quedan", body = CelularesAbiertos),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "celular_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn cerrar(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _sesion: Result<Sesion, Fallo>,
    _celular: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<CelularesAbiertos>, Fallo> {
    todo!("spec 013")
}
