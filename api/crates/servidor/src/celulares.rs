//! El dueño ve los celulares que usan su bodega y cierra cualquiera (RF-085).

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use contratos::{CelularAbierto, CelularesAbiertos, CodigoError, ErrorApi};
use datos::{Abiertos, Cerrado};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::sesion::{Dueno, Sesion};

pub(crate) fn para_la_app(celular: datos::CelularAbierto) -> CelularAbierto {
    CelularAbierto {
        id: celular.id,
        modelo: celular.modelo,
        entro: celular.entro,
        usado: celular.usado,
        este: celular.este,
        persona: celular.persona,
    }
}

fn en_lista(abiertos: Abiertos) -> Json<CelularesAbiertos> {
    Json(CelularesAbiertos {
        celulares: abiertos.celulares.into_iter().map(para_la_app).collect(),
        tope: abiertos.tope,
    })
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
    State(estado): State<Estado>,
    Dueno(quien): Dueno,
    sesion: Sesion,
) -> Result<Json<CelularesAbiertos>, Fallo> {
    let abiertos = a_tiempo(estado.base.celulares(quien, &sesion.huella)).await?;
    Ok(en_lista(abiertos))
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
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    sesion: Result<Sesion, Fallo>,
    celular: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<CelularesAbiertos>, Fallo> {
    let Path(celular) = celular?;
    let Dueno(quien) = dueno?;
    let Sesion { huella, .. } = sesion?;
    let base = &estado.base;
    // En su turno, aparte del de las ventas, y con un solo plazo para las dos consultas.
    let cierre = async {
        Ok(match base.cerrar_celular(quien, &huella, celular).await? {
            Cerrado::Listo(abiertos) => Ok(en_lista(abiertos)),
            Cerrado::NoExiste => Err(CodigoError::CelularNoExiste.into()),
            Cerrado::SesionCerrada => {
                Err(Fallo::sesion_cerrada(base.por_que_se_cerro(&huella).await?))
            }
        })
    };
    estado.en_turno_de_accesos(quien.bodega, cierre).await?
}
