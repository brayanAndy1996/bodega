//! El PDF de las etiquetas (RF-018; ADR 0010).

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::Response;
use contratos::{ErrorApi, PedidoEtiquetas};
use utoipa::ToSchema;

use crate::Estado;
use crate::fallo::Fallo;
use crate::pines::limite_de_espera;
use crate::sesion::Sesion;

// Solo para el contrato: así se describe un archivo.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
#[expect(dead_code, reason = "la respuesta se arma con los bytes")]
struct Pdf(Vec<u8>);

/// Un PDF con las etiquetas pedidas, con el nombre, el precio y el código de ahora. No guarda nada.
#[utoipa::path(
    post,
    path = "/v1/etiquetas",
    operation_id = "crear_etiquetas",
    tag = "productos",
    security(("sesion" = [])),
    request_body = PedidoEtiquetas,
    responses(
        (status = 200, description = "El PDF", body = inline(Pdf), content_type = "application/pdf"),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 422, description = "etiquetas_invalidas", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn crear(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    cuerpo: Result<Json<PedidoEtiquetas>, JsonRejection>,
) -> Result<Response, Fallo> {
    let Json(_pedido) = cuerpo?;
    let bodega = sesion?.quien.bodega;
    let _fila = estado
        .filas
        .de_etiquetas(bodega, limite_de_espera())
        .await?;
    todo!("spec 018")
}
