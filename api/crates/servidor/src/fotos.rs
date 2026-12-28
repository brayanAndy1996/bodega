//! La foto de un producto (RF-012; ADR 0010 y 0013).

use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::body::Body;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::response::Response;
use contratos::{ChoqueProducto, CodigoError, ErrorApi, Producto};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::pines::limite_de_espera;
use crate::sesion::Sesion;

// Solo para el contrato: así se describe un archivo.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
#[expect(dead_code, reason = "la imagen viaja en bytes")]
struct Jpeg(Vec<u8>);

/// La imagen escrita de nuevo, sin ningún byte del archivo que llegó. `None` si no cumple «Qué se
/// acepta» de `valores.md`.
pub fn rehacer(_jpeg: &[u8]) -> Option<Vec<u8>> {
    todo!("spec 019")
}

/// Pone o cambia la foto de un producto. Repetir el mismo pedido no cambia nada.
///
/// El cuerpo es el JPEG, no JSON: 600 × 600 y hasta 153 600 bytes. Se guarda solo la imagen, sin sus
/// datos ocultos.
#[utoipa::path(
    put,
    path = "/v1/productos/{producto_id}/foto/{foto_id}",
    operation_id = "poner_foto",
    tag = "productos",
    security(("sesion" = [])),
    params(
        ("producto_id" = Uuid, Path, description = "El producto"),
        ("foto_id" = Uuid, Path, description = "Lo crea la app, uno por cada foto elegida"),
        ("antes" = Option<Uuid>, Query,
            description = "La foto que se veía al elegir la nueva. Sin ella, no tenía")
    ),
    request_body(content = inline(Jpeg), content_type = "image/jpeg"),
    responses(
        (status = 200, description = "El producto con su foto, o ya la tenía", body = Producto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "foto_cambiada o tope_de_fotos", body = ChoqueProducto),
        (status = 422, description = "foto_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible o sin_lugar_para_fotos", body = ErrorApi)
    )
)]
pub async fn poner(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    direccion: Result<Path<(Uuid, Uuid)>, PathRejection>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
    _cuerpo: Body,
) -> Result<Json<Producto>, Fallo> {
    let Path((_producto, _foto)) = direccion?;
    let Query(consulta) = consulta?;
    let _antes: Option<Uuid> = consulta
        .get("antes")
        .map(|antes| antes.parse())
        .transpose()
        .map_err(|_| CodigoError::PedidoInvalido)?;
    let bodega = sesion?.quien.bodega;
    let _fila = estado.filas.de_fotos(bodega, limite_de_espera()).await?;
    let _archivos = Arc::clone(&estado.archivos);
    todo!("spec 019")
}

/// Quita esa foto del producto. Repetirlo no cambia nada.
#[utoipa::path(
    delete,
    path = "/v1/productos/{producto_id}/foto/{foto_id}",
    operation_id = "quitar_foto",
    tag = "productos",
    security(("sesion" = [])),
    params(
        ("producto_id" = Uuid, Path, description = "El producto"),
        ("foto_id" = Uuid, Path, description = "La foto que se ve al quitarla")
    ),
    responses(
        (status = 200, description = "El producto sin foto, o ya no tenía", body = Producto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "foto_cambiada", body = ChoqueProducto),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn quitar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    direccion: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<Json<Producto>, Fallo> {
    let Path((_producto, _foto)) = direccion?;
    let bodega = sesion?.quien.bodega;
    let _fila = estado.filas.de_fotos(bodega, limite_de_espera()).await?;
    todo!("spec 019")
}

/// La foto, si la tiene ahora un producto de esta bodega.
#[utoipa::path(
    get,
    path = "/v1/fotos/{foto_id}",
    operation_id = "ver_foto",
    tag = "productos",
    security(("sesion" = [])),
    params(("foto_id" = Uuid, Path, description = "La `foto` del producto")),
    responses(
        (status = 200, description = "JPEG de 600 × 600", body = inline(Jpeg), content_type = "image/jpeg"),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "foto_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    foto: Result<Path<Uuid>, PathRejection>,
) -> Result<Response, Fallo> {
    let Path(_foto) = foto?;
    let bodega = sesion?.quien.bodega;
    let _fila = estado
        .filas
        .de_ver_fotos(bodega, limite_de_espera())
        .await?;
    todo!("spec 019")
}
