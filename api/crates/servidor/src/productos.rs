use axum::Json;
use axum::extract::State;
use contratos::{Centimos, ErrorApi, ListaProductos, Producto, SeVendePor};

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::sesion::Sesion;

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
pub async fn listar(
    State(estado): State<Estado>,
    sesion: Sesion,
) -> Result<Json<ListaProductos>, Fallo> {
    let productos = a_tiempo(async {
        let mut lectura = estado.base.leer(sesion.quien.bodega).await?;
        lectura.productos().await
    })
    .await?;
    let productos = productos
        .into_iter()
        .map(|producto| Producto {
            id: producto.id,
            nombre: producto.nombre,
            se_vende_por: if producto.por_kilo {
                SeVendePor::Kilo
            } else {
                SeVendePor::Unidad
            },
            precio: Centimos(producto.precio),
        })
        .collect();
    Ok(Json(ListaProductos { productos }))
}
