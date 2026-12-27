//! El nombre de un producto de fábrica, según Open Food Facts (RF-015; ADR 0012).

use axum::Json;
use axum::extract::Path;
use axum::extract::rejection::PathRejection;
use contratos::{CodigoError, ErrorApi, NombreEncontrado};
use dominio::productos::Codigo;

use crate::fallo::Fallo;
use crate::sesion::Sesion;

/// A quién se le preguntan los nombres. El contacto no se escribe en el registro.
#[derive(Clone)]
pub struct Fuente {
    /// Dónde está, sin la ruta. Las pruebas ponen la de su simulador.
    pub direccion: String,
    /// Un correo o una página: quien contesta quiere saber a quién reclamarle.
    pub contacto: String,
}

/// El nombre de un producto de fábrica, según Open Food Facts. Nunca frena: si no se sabe, `null`.
#[utoipa::path(
    get,
    path = "/v1/nombres/{codigo}",
    operation_id = "buscar_nombre",
    tag = "productos",
    security(("sesion" = [])),
    params(
        ("codigo" = String, Path, example = "7750000000014",
            description = "De 8, 12 o 13 cifras, con su dígito de control")
    ),
    responses(
        (status = 200, description = "El nombre, o `null`: no está, no contestó, está apagado, se pasó un tope, o el código lo creó una tienda", body = NombreEncontrado),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 422, description = "codigo_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn buscar(
    sesion: Result<Sesion, Fallo>,
    codigo: Result<Path<String>, PathRejection>,
) -> Result<Json<NombreEncontrado>, Fallo> {
    sesion?;
    // Uno que ni se puede leer es un código mal escrito: esta ruta no da 400.
    let _codigo = codigo
        .ok()
        .and_then(|Path(texto)| Codigo::leer(&texto))
        .ok_or(CodigoError::CodigoInvalido)?;
    // Mientras la spec 018 no pregunte afuera, responde como con los nombres apagados.
    Ok(Json(NombreEncontrado { nombre: None }))
}
