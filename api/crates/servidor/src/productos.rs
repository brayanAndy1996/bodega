use axum::http::StatusCode;
use contratos::{ErrorApi, ListaProductos};

/// Los productos de la bodega que hace el pedido, por nombre.
#[utoipa::path(
    get,
    path = "/v1/productos",
    operation_id = "listar_productos",
    tag = "productos",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "Lista, vacía si no hay", body = ListaProductos),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn listar() -> StatusCode {
    todo!()
}
