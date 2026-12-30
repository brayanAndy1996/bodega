//! Stock y costo. Las rutas `/v1/dueno/` son las únicas que devuelven un `Costo`.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{
    Centimos, ChoqueProducto, CodigoError, Costo, DatosCorreccion, DatosLlegada, DatosLlegadaDueno,
    DatosProductoDueno, ErrorApi, MotivoCorreccion, Producto, ProductoDueno, SeVendePor,
};
use datos::{Correccion, DeCompra, Llegada, Motivo, Movido, Puede, Quien};
use dominio::productos::precio_de_venta;
use dominio::stock::{Compra, Proveedor, cantidad_contada, cantidad_que_llega, lo_pagado};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::productos::{
    dia_escrito, fecha_de_vencimiento, guardar_producto, para_la_app, sin_stock_al_editar,
};
use crate::sesion::{Dueno, Sesion};

/// Solo para lo que responden las rutas `/v1/dueno/`.
pub(crate) fn para_el_dueno(producto: datos::Producto, compra: Option<Compra>) -> ProductoDueno {
    ProductoDueno {
        producto: para_la_app(producto),
        costo: compra.map(|compra| Costo {
            pagado: Centimos(compra.pagado.en_centimos()),
            cantidad: compra.cantidad,
        }),
    }
}

/// Qué responder después de querer mover el stock. Los 409 llevan el producto, sin costo.
fn resultado(movido: Movido) -> Result<(StatusCode, datos::Producto), Fallo> {
    let choque = |codigo, producto| Err(Fallo::choque(codigo, para_la_app(producto)));
    match movido {
        Movido::Nuevo(producto) => Ok((StatusCode::CREATED, producto)),
        Movido::Repetido(producto) => Ok((StatusCode::OK, producto)),
        Movido::NoExiste => Err(CodigoError::ProductoNoExiste.into()),
        Movido::YaGuardado(producto) => choque(CodigoError::YaGuardado, producto),
        Movido::FormaCambiada(producto) => choque(CodigoError::FormaCambiada, producto),
        Movido::StockCambiado(producto) => choque(CodigoError::StockCambiado, producto),
    }
}

/// Lo que comparten las dos rutas de recibir. `del_dueno` es lo pagado y el proveedor, sin
/// revisar; `None` en la ruta de todos.
async fn anotar_llegada(
    estado: &Estado,
    quien: Quien,
    id: Uuid,
    pedido: DatosLlegada,
    del_dueno: Option<(Option<Centimos>, Option<String>)>,
) -> Result<(StatusCode, ProductoDueno), Fallo> {
    let puede = match del_dueno {
        Some(_) => Puede::Dueno,
        None => Puede::Cualquiera,
    };
    let por_kilo = pedido.se_vende_por == SeVendePor::Kilo;
    let cantidad =
        cantidad_que_llega(pedido.cantidad, por_kilo).ok_or(CodigoError::CantidadInvalida)?;
    let precio = pedido
        .precio
        .map(|precio| precio_de_venta(precio.0).ok_or(CodigoError::PrecioInvalido))
        .transpose()?;
    let vence = fecha_de_vencimiento(pedido.vence.as_deref())?;
    let es_del_dueno = del_dueno.is_some();
    let (pagado, proveedor) = del_dueno.unwrap_or_default();
    let pagado = pagado
        .map(|pagado| lo_pagado(pagado.0).ok_or(CodigoError::CostoInvalido))
        .transpose()?;
    let proveedor = proveedor
        .map(|texto| Proveedor::leer(&texto).ok_or(CodigoError::ProveedorInvalido))
        .transpose()?;
    let llegada = Llegada {
        id,
        producto: pedido.producto_id,
        por_kilo,
        cantidad,
        precio,
        vence,
        compra: es_del_dueno.then_some(DeCompra {
            pagado,
            proveedor: proveedor.as_ref(),
        }),
    };
    let guardar = async {
        let mut escritura = estado.base.escribir_como(quien, puede).await?;
        let movido = escritura.recibir(quien, llegada).await?;
        let visto = escritura.producto_con_costo(llegada.producto).await?;
        if matches!(movido, Movido::Nuevo(_)) {
            escritura.confirmar().await?;
        }
        Ok((movido, visto.and_then(|(_, compra)| compra)))
    };
    let (movido, compra) = estado.en_su_turno(quien.bodega, guardar).await?;
    let (http, producto) = resultado(movido)?;
    Ok((http, para_el_dueno(producto, compra)))
}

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
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    producto: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<ProductoDueno>, Fallo> {
    let Path(id) = producto?;
    let Dueno(quien) = dueno?;
    let visto = a_tiempo(async {
        let mut lectura = estado.base.leer(quien.bodega).await?;
        lectura.producto_con_costo(id).await
    })
    .await?;
    let (producto, compra) = visto.ok_or(CodigoError::ProductoNoExiste)?;
    Ok(Json(para_el_dueno(producto, compra)))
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
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "codigo_repetido o producto_cambiado", body = ChoqueProducto),
        (status = 422, description = "Los de guardar_producto, o costo_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn guardar_como_dueno(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    producto: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosProductoDueno>, JsonRejection>,
) -> Result<(StatusCode, Json<ProductoDueno>), Fallo> {
    let Path(id) = producto?;
    let Json(pedido) = cuerpo?;
    let datos = sin_stock_al_editar(pedido.datos)?;
    let Dueno(quien) = dueno?;
    let costo = Some((pedido.costo, pedido.costo_visto));
    let (http, guardado) = guardar_producto(&estado, quien, id, datos, costo).await?;
    Ok((http, Json(guardado)))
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
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "forma_cambiada o ya_guardado", body = ChoqueProducto),
        (status = 422, description = "cantidad_invalida, precio_invalido o vencimiento_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn recibir(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    llegada: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosLlegada>, JsonRejection>,
) -> Result<(StatusCode, Json<Producto>), Fallo> {
    let Path(id) = llegada?;
    let Json(pedido) = cuerpo?;
    dia_escrito(pedido.vence.as_deref())?;
    let quien = sesion?.quien;
    let (http, anotada) = anotar_llegada(&estado, quien, id, pedido, None).await?;
    Ok((http, Json(anotada.producto)))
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
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "forma_cambiada o ya_guardado", body = ChoqueProducto),
        (status = 422, description = "cantidad_invalida, precio_invalido, vencimiento_invalido, costo_invalido o proveedor_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn recibir_como_dueno(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    llegada: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosLlegadaDueno>, JsonRejection>,
) -> Result<(StatusCode, Json<ProductoDueno>), Fallo> {
    let Path(id) = llegada?;
    let Json(pedido) = cuerpo?;
    dia_escrito(pedido.llegada.vence.as_deref())?;
    let Dueno(quien) = dueno?;
    let del_dueno = Some((pedido.pagado, pedido.proveedor));
    let (http, anotada) = anotar_llegada(&estado, quien, id, pedido.llegada, del_dueno).await?;
    Ok((http, Json(anotada)))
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
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "stock_cambiado, forma_cambiada o ya_guardado", body = ChoqueProducto),
        (status = 422, description = "cantidad_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn corregir(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    correccion: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosCorreccion>, JsonRejection>,
) -> Result<(StatusCode, Json<Producto>), Fallo> {
    let Path(id) = correccion?;
    let Json(pedido) = cuerpo?;
    let quien = sesion?.quien;
    let por_kilo = pedido.se_vende_por == SeVendePor::Kilo;
    let hay = cantidad_contada(pedido.hay, por_kilo).ok_or(CodigoError::CantidadInvalida)?;
    let motivo = match pedido.motivo {
        None => Motivo::PrimerConteo,
        Some(MotivoCorreccion::Conteo) => Motivo::Conteo,
        Some(MotivoCorreccion::SeMalogro) => Motivo::SeMalogro,
        Some(MotivoCorreccion::SePerdio) => Motivo::SePerdio,
        Some(MotivoCorreccion::UsoPropio) => Motivo::UsoPropio,
        Some(MotivoCorreccion::MalAnotado) => Motivo::MalAnotado,
    };
    let datos = Correccion {
        id,
        producto: pedido.producto_id,
        por_kilo,
        habia: pedido.habia,
        hay,
        motivo,
    };
    let guardar = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Cualquiera).await?;
        let movido = escritura.corregir_stock(quien, datos).await?;
        if matches!(movido, Movido::Nuevo(_)) {
            escritura.confirmar().await?;
        }
        Ok(movido)
    };
    let movido = estado.en_su_turno(quien.bodega, guardar).await?;
    let (http, producto) = resultado(movido)?;
    Ok((http, Json(para_la_app(producto))))
}
