//! El dueño da y quita acceso a sus vendedores (spec 023, RF-060 y RF-099 a RF-102; ADR 0017).

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{
    ConfirmaConPin, DatosVendedor, ErrorApi, ListaVendedores, Vendedor, VendedorConCodigo,
};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::Dueno;

/// Los vendedores de la bodega, con y sin acceso.
#[utoipa::path(
    get,
    path = "/v1/dueno/vendedores",
    operation_id = "ver_vendedores",
    tag = "dueno",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "Primero los que tienen acceso", body = ListaVendedores),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(_estado): State<Estado>,
    Dueno(_quien): Dueno,
) -> Result<Json<ListaVendedores>, Fallo> {
    todo!("spec 023, B1")
}

/// Agrega un vendedor y crea el código con el que hará su PIN.
///
/// Repetir el mismo pedido no agrega otro: da otro código, y el de antes deja de servir.
#[utoipa::path(
    put,
    path = "/v1/dueno/vendedores/{vendedor_id}",
    operation_id = "agregar_vendedor",
    tag = "dueno",
    security(("sesion" = [])),
    params(("vendedor_id" = Uuid, Path, description = "Lo crea la app")),
    request_body = DatosVendedor,
    responses(
        (status = 201, description = "Agregado, o ya estaba igual. El código, esta única vez", body = VendedorConCodigo),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno, pin_actual_errado o solo_ver", body = ErrorApi),
        (status = 409, description = "vendedor_ya_guardado, plan_sin_vendedores, tope_de_vendedores o numero_de_otra_cuenta", body = ErrorApi),
        (status = 422, description = "nombre_de_vendedor_invalido, celular_invalido o pin_invalido", body = ErrorApi),
        (status = 429, description = "demasiados_codigos o demasiados_intentos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn agregar(
    State(_estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    vendedor: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosVendedor>, JsonRejection>,
) -> Result<(StatusCode, Json<VendedorConCodigo>), Fallo> {
    let Path(_id) = vendedor?;
    let Json(_pedido) = cuerpo?;
    let Dueno(_quien) = dueno?;
    todo!("spec 023, B1")
}

/// Crea un código para que un vendedor haga su PIN. Si no tenía acceso, se lo devuelve.
///
/// Hasta que lo use, su PIN y sus celulares siguen igual.
#[utoipa::path(
    post,
    path = "/v1/dueno/vendedores/{vendedor_id}/codigos-de-pin",
    operation_id = "dar_codigo_a_vendedor",
    tag = "dueno",
    security(("sesion" = [])),
    params(("vendedor_id" = Uuid, Path)),
    request_body = ConfirmaConPin,
    responses(
        (status = 201, description = "El código, esta única vez. El de antes deja de servir", body = VendedorConCodigo),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno, pin_actual_errado o solo_ver", body = ErrorApi),
        (status = 404, description = "vendedor_no_existe", body = ErrorApi),
        (status = 409, description = "plan_sin_vendedores, tope_de_vendedores o numero_de_otra_cuenta", body = ErrorApi),
        (status = 422, description = "pin_invalido", body = ErrorApi),
        (status = 429, description = "demasiados_codigos o demasiados_intentos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn dar_codigo(
    State(_estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    vendedor: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<ConfirmaConPin>, JsonRejection>,
) -> Result<(StatusCode, Json<VendedorConCodigo>), Fallo> {
    let Path(_id) = vendedor?;
    let Json(_pedido) = cuerpo?;
    let Dueno(_quien) = dueno?;
    todo!("spec 023, B1")
}

/// Le quita el acceso a un vendedor y cierra sus celulares.
///
/// Lo que hizo queda a su nombre. Su número queda libre.
#[utoipa::path(
    delete,
    path = "/v1/dueno/vendedores/{vendedor_id}",
    operation_id = "quitar_vendedor",
    tag = "dueno",
    security(("sesion" = [])),
    params(("vendedor_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Sin acceso, desde ahora o desde antes", body = Vendedor),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "vendedor_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn quitar(
    State(_estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    vendedor: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Vendedor>, Fallo> {
    let Path(_id) = vendedor?;
    let Dueno(_quien) = dueno?;
    todo!("spec 023, B1")
}
