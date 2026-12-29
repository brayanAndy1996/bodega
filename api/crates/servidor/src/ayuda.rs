//! A quién escribirle si no se puede entrar (spec 021).

use axum::Json;
use axum::extract::State;
use contratos::Ayuda;

use crate::Estado;

/// A quién escribirle si no se puede entrar.
///
/// Sin sesión, y no toca la base.
#[utoipa::path(
    get,
    path = "/v1/ayuda",
    operation_id = "ayuda",
    tag = "acceso",
    responses(
        (status = 200, description = "El contacto, si hay", body = Ayuda)
    )
)]
pub async fn ver(State(estado): State<Estado>) -> Json<Ayuda> {
    let whatsapp = estado.contacto.map(|contacto| contacto.cifras().to_owned());
    Json(Ayuda { whatsapp })
}
