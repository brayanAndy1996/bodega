//! Stock y costo. Las rutas `/v1/dueno/` son las únicas que devuelven un `Costo`.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{
    ChoqueProducto, DatosCorreccion, DatosLlegada, DatosLlegadaDueno, DatosProductoDueno, ErrorApi,
    Producto, ProductoDueno,
};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::{Dueno, Sesion};

/// Un producto con lo que cuesta. Solo para el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/productos/{producto_id}",
    operation_id = "ver_producto_dueno",
    tag = "dueno",
    security(("sesion" = [])),
    params(("producto_id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ProductoDueno),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver_como_dueno(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _producto: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<ProductoDueno>, Fallo> {
    todo!("spec 005")
}

/// Crea o edita un producto, con lo que cuesta. Repetir el mismo pedido no cambia nada.
#[utoipa::path(
    put,
    path = "/v1/dueno/productos/{producto_id}",
    operation_id = "guardar_producto_dueno",
    tag = "dueno",
    security(("sesion" = [])),
    params(("producto_id" = uuid::Uuid, Path, description = "Lo crea la app")),
    request_body = DatosProductoDueno,
    responses(
        (status = 200, description = "Editado, o ya estaba guardado así", body = ProductoDueno),
        (status = 201, description = "Creado", body = ProductoDueno),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "codigo_repetido o producto_cambiado", body = ChoqueProducto),
        (status = 422, description = "Los de guardar_producto, o costo_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn guardar_como_dueno(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _producto: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosProductoDueno>, JsonRejection>,
) -> Result<(StatusCode, Json<ProductoDueno>), Fallo> {
    todo!("spec 005")
}

/// Suma mercadería que llegó. Repetir el mismo pedido no suma otra vez.
#[utoipa::path(
    put,
    path = "/v1/llegadas/{llegada_id}",
    operation_id = "recibir_mercaderia",
    tag = "stock",
    security(("sesion" = [])),
    params(("llegada_id" = uuid::Uuid, Path, description = "Lo crea la app")),
    request_body = DatosLlegada,
    responses(
        (status = 200, description = "Ya estaba guardado así", body = Producto),
        (status = 201, description = "Sumado", body = Producto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "forma_cambiada o ya_guardado", body = ChoqueProducto),
        (status = 422, description = "cantidad_invalida o precio_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn recibir(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _llegada: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosLlegada>, JsonRejection>,
) -> Result<(StatusCode, Json<Producto>), Fallo> {
    todo!("spec 005")
}

/// Suma mercadería que llegó, con lo pagado y el proveedor. Repetir el mismo pedido no suma otra
/// vez.
#[utoipa::path(
    put,
    path = "/v1/dueno/llegadas/{llegada_id}",
    operation_id = "recibir_mercaderia_dueno",
    tag = "dueno",
    security(("sesion" = [])),
    params(("llegada_id" = uuid::Uuid, Path, description = "Lo crea la app")),
    request_body = DatosLlegadaDueno,
    responses(
        (status = 200, description = "Ya estaba guardado así", body = ProductoDueno),
        (status = 201, description = "Sumado", body = ProductoDueno),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "forma_cambiada o ya_guardado", body = ChoqueProducto),
        (status = 422, description = "cantidad_invalida, precio_invalido, costo_invalido o proveedor_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn recibir_como_dueno(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _llegada: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosLlegadaDueno>, JsonRejection>,
) -> Result<(StatusCode, Json<ProductoDueno>), Fallo> {
    todo!("spec 005")
}

/// Deja el stock en lo que se contó. Repetir el mismo pedido no corrige otra vez.
#[utoipa::path(
    put,
    path = "/v1/correcciones/{correccion_id}",
    operation_id = "corregir_stock",
    tag = "stock",
    security(("sesion" = [])),
    params(("correccion_id" = uuid::Uuid, Path, description = "Lo crea la app")),
    request_body = DatosCorreccion,
    responses(
        (status = 200, description = "Ya estaba guardado así", body = Producto),
        (status = 201, description = "Corregido", body = Producto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "stock_cambiado, forma_cambiada o ya_guardado", body = ChoqueProducto),
        (status = 422, description = "cantidad_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn corregir(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _correccion: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosCorreccion>, JsonRejection>,
) -> Result<(StatusCode, Json<Producto>), Fallo> {
    todo!("spec 005")
}
