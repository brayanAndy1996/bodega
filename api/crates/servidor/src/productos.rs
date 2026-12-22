use axum::http::StatusCode;
use contratos::{ChoqueProducto, DatosProducto, ErrorApi, ListaProductos, Producto};

/// Los productos que cambiaron en la bodega que hace el pedido, del cambio más antiguo al más
/// reciente.
#[utoipa::path(
    get,
    path = "/v1/productos",
    operation_id = "listar_productos",
    tag = "productos",
    security(("sesion" = [])),
    params(
        ("desde" = Option<i64>, Query, minimum = 0,
            description = "La `version` más alta que ya se bajó. Sin ella, todos")
    ),
    responses(
        (status = 200, description = "Hasta 200, y los que empaten con el último", body = ListaProductos),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn listar() -> StatusCode {
    todo!()
}

/// Crea o edita un producto. Repetir el mismo pedido no cambia nada.
#[utoipa::path(
    put,
    path = "/v1/productos/{producto_id}",
    operation_id = "guardar_producto",
    tag = "productos",
    security(("sesion" = [])),
    params(("producto_id" = uuid::Uuid, Path, description = "Lo crea la app")),
    request_body = DatosProducto,
    responses(
        (status = 200, description = "Editado, o ya estaba guardado así", body = Producto),
        (status = 201, description = "Creado", body = Producto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "codigo_repetido o producto_cambiado", body = ChoqueProducto),
        (status = 422, description = "codigo_invalido, codigo_de_otra_tienda, nombre_de_producto_invalido o precio_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn guardar() -> StatusCode {
    todo!()
}
