use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{
    Centimos, ChoqueProducto, CodigoError, Costo, DatosProducto, ErrorApi, ListaProductos,
    Producto, ProductoDueno, SeVendePor,
};
use datos::{Guardado, Puede, Quien};
use dominio::dia::Dia;
use dominio::productos::{Codigo, NombreProducto, precio_de_venta};
use dominio::stock::{Compra, cantidad_contada, cantidad_de_aviso, lo_pagado};
use dominio::vencimiento::vencimiento_vale;
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::sesion::Sesion;
use crate::stock::para_el_dueno;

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
        minimo: producto.minimo,
        vence: producto.vence,
        foto: producto.foto,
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
    let ((productos, hay_mas), solo_ver) = a_tiempo(async {
        let mut lectura = estado.base.leer(bodega).await?;
        let lista = lectura.productos_desde(desde).await?;
        Ok((lista, lectura.esta_en_solo_ver().await?))
    })
    .await?;
    Ok(Json(ListaProductos {
        productos: productos.into_iter().map(para_la_app).collect(),
        hay_mas,
        solo_ver,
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
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "codigo_repetido o producto_cambiado", body = ChoqueProducto),
        (status = 422, description = "codigo_invalido, codigo_de_otra_tienda, nombre_de_producto_invalido, precio_invalido, cantidad_invalida, minimo_invalido o vencimiento_invalido", body = ErrorApi),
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
    let pedido = sin_stock_al_editar(pedido)?;
    let quien = sesion?.quien;
    let (http, guardado) = guardar_producto(&estado, quien, id, pedido, None).await?;
    Ok((http, Json(guardado.producto)))
}

/// Los 400 que el tipo no ve: el stock se dice al crear, y después se corrige aparte; y la fecha
/// tiene que ser un día que exista.
pub(crate) fn sin_stock_al_editar(pedido: DatosProducto) -> Result<DatosProducto, Fallo> {
    if pedido.edicion.is_some() && pedido.stock.is_some() {
        return Err(CodigoError::PedidoInvalido.into());
    }
    dia_escrito(pedido.vence.as_deref())?;
    Ok(pedido)
}

/// La fecha de vencimiento tal como llegó. Si no es un día que exista, 400.
pub(crate) fn dia_escrito(vence: Option<&str>) -> Result<Option<Dia>, Fallo> {
    vence
        .map(|texto| Dia::leer(texto).ok_or(CodigoError::PedidoInvalido.into()))
        .transpose()
}

/// El 422 de la fecha: un día que existe pero de un año que no se anota.
pub(crate) fn fecha_de_vencimiento(vence: Option<&str>) -> Result<Option<Dia>, Fallo> {
    let vence = dia_escrito(vence)?;
    if vence.is_some_and(|vence| !vencimiento_vale(vence)) {
        return Err(CodigoError::VencimientoInvalido.into());
    }
    Ok(vence)
}

/// Lo que comparten las dos rutas de guardar: revisa lo escrito y lo guarda. `del_dueno` es el
/// costo y el que se veía; `None` en la ruta de todos. El que devuelve solo puede salir por `/v1/dueno/`.
pub(crate) async fn guardar_producto(
    estado: &Estado,
    quien: Quien,
    id: Uuid,
    pedido: DatosProducto,
    del_dueno: Option<(Option<Centimos>, Option<Costo>)>,
) -> Result<(StatusCode, ProductoDueno), Fallo> {
    let puede = match del_dueno {
        Some(_) => Puede::Dueno,
        None => Puede::Cualquiera,
    };
    let (costo, costo_visto) = del_dueno.unwrap_or_default();
    let codigo = match &pedido.codigo {
        Some(texto) => Some(Codigo::leer(texto).ok_or(CodigoError::CodigoInvalido)?),
        None => None,
    };
    let nombre =
        NombreProducto::leer(&pedido.nombre).ok_or(CodigoError::NombreDeProductoInvalido)?;
    let por_kilo = pedido.se_vende_por == SeVendePor::Kilo;
    let precio = precio_de_venta(pedido.precio.0).ok_or(CodigoError::PrecioInvalido)?;
    let stock = pedido
        .stock
        .map(|hay| cantidad_contada(hay, por_kilo).ok_or(CodigoError::CantidadInvalida))
        .transpose()?;
    let minimo = pedido
        .minimo
        .map(|minimo| cantidad_de_aviso(minimo, por_kilo).ok_or(CodigoError::MinimoInvalido))
        .transpose()?;
    let vence = fecha_de_vencimiento(pedido.vence.as_deref())?;
    let costo = costo
        .map(|costo| lo_pagado(costo.0).ok_or(CodigoError::CostoInvalido))
        .transpose()?;
    let datos = datos::DatosProducto {
        id,
        codigo: codigo.as_ref(),
        nombre: &nombre,
        por_kilo,
        precio,
        edicion: pedido.edicion,
        stock,
        minimo,
        vence,
        costo,
        // Solo se compara con el de ahora: no hace falta revisarlo.
        costo_visto: costo_visto.map(|visto| Compra {
            pagado: dominio::Costo::centimos(visto.pagado.0),
            cantidad: visto.cantidad,
        }),
    };
    // Un solo plazo para toda la transacción: al vencer, o sin confirmar, se deshace.
    let guardar = async {
        let mut escritura = estado.base.escribir_como(quien, puede).await?;
        let guardado = escritura.guardar_producto(quien, datos).await?;
        let visto = escritura.producto_con_costo(id).await?;
        if matches!(guardado, Guardado::Creado(_) | Guardado::Editado(_)) {
            escritura.confirmar().await?;
        }
        Ok((guardado, visto.and_then(|(_, compra)| compra)))
    };
    let (guardado, compra) = estado.en_su_turno(quien.bodega, guardar).await?;
    let choque = |codigo, producto| Err(Fallo::choque(codigo, para_la_app(producto)));
    let (http, producto) = match guardado {
        Guardado::Creado(producto) => (StatusCode::CREATED, producto),
        Guardado::Editado(producto) | Guardado::Igual(producto) => (StatusCode::OK, producto),
        Guardado::NoExiste => return Err(CodigoError::ProductoNoExiste.into()),
        Guardado::Cambiado(producto) => return choque(CodigoError::ProductoCambiado, producto),
        Guardado::CodigoRepetido(producto) => {
            return choque(CodigoError::CodigoRepetido, producto);
        }
        Guardado::CodigoDeOtraTienda => return Err(CodigoError::CodigoDeOtraTienda.into()),
    };
    Ok((http, para_el_dueno(producto, compra)))
}
