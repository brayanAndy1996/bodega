use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{
    Centimos, ChoqueProducto, CodigoError, DatosProducto, ErrorApi, ListaProductos, Producto,
    SeVendePor,
};
use datos::Guardado;
use dominio::productos::{Codigo, NombreProducto, precio_de_venta};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::sesion::Sesion;

pub(crate) fn para_la_app(producto: datos::Producto) -> Producto {
    Producto {
        id: producto.id,
        codigo: producto.codigo,
        nombre: producto.nombre,
        se_vende_por: if producto.por_kilo {
            SeVendePor::Kilo
        } else {
            SeVendePor::Unidad
        },
        precio: Centimos(producto.precio),
        stock: producto.stock,
        contado: producto.contado,
        version: producto.version,
        edicion: producto.edicion,
    }
}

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
pub async fn listar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<ListaProductos>, Fallo> {
    let Query(consulta) = consulta?;
    let desde = consulta.get("desde").map_or(Ok(0), |desde| desde.parse());
    let desde: i64 = desde
        .ok()
        .filter(|desde| *desde >= 0)
        .ok_or(CodigoError::PedidoInvalido)?;
    let bodega = sesion?.quien.bodega;
    let (productos, hay_mas) =
        a_tiempo(async { estado.base.leer(bodega).await?.productos_desde(desde).await }).await?;
    Ok(Json(ListaProductos {
        productos: productos.into_iter().map(para_la_app).collect(),
        hay_mas,
    }))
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
        (status = 422, description = "codigo_invalido, codigo_de_otra_tienda, nombre_de_producto_invalido, precio_invalido o cantidad_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn guardar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    producto: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosProducto>, JsonRejection>,
) -> Result<(StatusCode, Json<Producto>), Fallo> {
    let Path(id) = producto?;
    let Json(pedido) = cuerpo?;
    let quien = sesion?.quien;
    let codigo = match &pedido.codigo {
        Some(texto) => Some(Codigo::leer(texto).ok_or(CodigoError::CodigoInvalido)?),
        None => None,
    };
    let nombre =
        NombreProducto::leer(&pedido.nombre).ok_or(CodigoError::NombreDeProductoInvalido)?;
    let datos = datos::DatosProducto {
        id,
        codigo: codigo.as_ref(),
        nombre: &nombre,
        por_kilo: pedido.se_vende_por == SeVendePor::Kilo,
        precio: precio_de_venta(pedido.precio.0).ok_or(CodigoError::PrecioInvalido)?,
        edicion: pedido.edicion,
        stock: pedido.stock,
        costo: None,
    };
    // Un solo plazo para toda la transacción: al vencer, o sin confirmar, se deshace.
    let guardado = a_tiempo(async {
        let mut escritura = estado.base.escribir(quien.bodega).await?;
        let guardado = escritura.guardar_producto(quien, datos).await?;
        if matches!(guardado, Guardado::Creado(_) | Guardado::Editado(_)) {
            escritura.confirmar().await?;
        }
        Ok(guardado)
    })
    .await?;
    let choque = |codigo, producto| Err(Fallo::choque(codigo, para_la_app(producto)));
    match guardado {
        Guardado::Creado(producto) => Ok((StatusCode::CREATED, Json(para_la_app(producto)))),
        Guardado::Editado(producto) | Guardado::Igual(producto) => {
            Ok((StatusCode::OK, Json(para_la_app(producto))))
        }
        Guardado::NoExiste => Err(CodigoError::ProductoNoExiste.into()),
        Guardado::Cambiado(producto) => choque(CodigoError::ProductoCambiado, producto),
        Guardado::CodigoRepetido(producto) => choque(CodigoError::CodigoRepetido, producto),
        Guardado::CodigoDeOtraTienda => Err(CodigoError::CodigoDeOtraTienda.into()),
    }
}
