//! Clientes a los que se les fía y su cuenta. Ni el nombre ni el celular de nadie van al registro,
//! a un error o a una dirección (docs/03b).

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{
    Centimos, ChoqueCliente, Cliente, CodigoError, CuentaCliente, DatosCliente, DatosClienteDueno,
    ErrorApi, ListaClientes, MedioDeCobro, MovimientoDeCuenta, Saldo, TipoDeMovimiento,
};
use datos::{ClienteGuardado, Puede, TipoDeCuenta};
use dominio::acceso::Celular;
use dominio::clientes::NombreCliente;
use dominio::ventas::Medio;
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::sesion::{Dueno, Sesion};

pub(crate) fn el_cliente(cliente: datos::Cliente) -> Cliente {
    Cliente {
        id: cliente.id,
        nombre: cliente.nombre,
        celular: cliente.celular,
        deuda: Saldo(cliente.deuda),
        ultima_vez: cliente.ultima_vez,
        version: cliente.version,
        edicion: cliente.edicion,
    }
}

pub(crate) fn el_movimiento(fila: datos::DeCuenta) -> MovimientoDeCuenta {
    MovimientoDeCuenta {
        id: fila.id,
        tipo: match fila.tipo {
            TipoDeCuenta::Fiado => TipoDeMovimiento::Fiado,
            TipoDeCuenta::Pago => TipoDeMovimiento::Pago,
        },
        hora: fila.hora,
        cambio: Saldo(fila.cambio),
        venta_id: fila.venta,
        medio: fila.medio.and_then(|medio| match medio {
            Medio::Efectivo => Some(MedioDeCobro::Efectivo),
            Medio::YapePlin => Some(MedioDeCobro::YapePlin),
            Medio::Tarjeta => Some(MedioDeCobro::Tarjeta),
            Medio::Fiado => None,
        }),
        redondeo: Centimos(fila.redondeo),
        anulado: fila.anulado,
    }
}

/// El 422: primero el nombre y después el celular, si vino.
fn revisar(nombre: &str, celular: Option<&str>) -> Result<(NombreCliente, Option<Celular>), Fallo> {
    let nombre = NombreCliente::leer(nombre).ok_or(CodigoError::NombreDeClienteInvalido)?;
    let celular = celular
        .map(|texto| Celular::leer(texto).ok_or(CodigoError::CelularInvalido))
        .transpose()?;
    Ok((nombre, celular))
}

/// Lo que responden las dos rutas que guardan.
fn resultado(guardado: ClienteGuardado) -> Result<(StatusCode, Cliente), Fallo> {
    let choque = |codigo, cliente| Err(Fallo::choque_de_cliente(codigo, el_cliente(cliente)));
    match guardado {
        ClienteGuardado::Creado(cliente) => Ok((StatusCode::CREATED, el_cliente(cliente))),
        ClienteGuardado::Corregido(cliente) | ClienteGuardado::Igual(cliente) => {
            Ok((StatusCode::OK, el_cliente(cliente)))
        }
        ClienteGuardado::YaGuardado(cliente) => choque(CodigoError::ClienteYaGuardado, cliente),
        ClienteGuardado::Cambiado(cliente) => choque(CodigoError::ClienteCambiado, cliente),
        ClienteGuardado::NoExiste => Err(CodigoError::ClienteNoExiste.into()),
    }
}

/// Los clientes que cambiaron en la bodega que hace el pedido, del cambio más antiguo al más
/// reciente. Que le fíen a uno también lo cambia.
#[utoipa::path(
    get,
    path = "/v1/clientes",
    operation_id = "listar_clientes",
    tag = "clientes",
    security(("sesion" = [])),
    params(
        ("desde" = Option<i64>, Query, minimum = 0,
            description = "La `version` más alta que ya se bajó. Sin ella, todos")
    ),
    responses(
        (status = 200, description = "Hasta 200, y los que empaten con el último", body = ListaClientes),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn listar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<ListaClientes>, Fallo> {
    let Query(consulta) = consulta?;
    let desde = consulta.get("desde").map_or(Ok(0), |desde| desde.parse());
    let desde: i64 = desde
        .ok()
        .filter(|desde| *desde >= 0)
        .ok_or(CodigoError::PedidoInvalido)?;
    let bodega = sesion?.quien.bodega;
    let (clientes, hay_mas) =
        a_tiempo(async { estado.base.leer(bodega).await?.clientes_desde(desde).await }).await?;
    Ok(Json(ListaClientes {
        clientes: clientes.into_iter().map(el_cliente).collect(),
        hay_mas,
    }))
}

/// Crea un cliente. Repetir el mismo pedido no crea otro.
#[utoipa::path(
    put,
    path = "/v1/clientes/{cliente_id}",
    operation_id = "crear_cliente",
    tag = "clientes",
    security(("sesion" = [])),
    params(("cliente_id" = Uuid, Path, description = "Lo crea la app")),
    request_body = DatosCliente,
    responses(
        (status = 200, description = "Ya estaba guardado así", body = Cliente),
        (status = 201, description = "Creado", body = Cliente),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 409, description = "cliente_ya_guardado", body = ChoqueCliente),
        (status = 422, description = "nombre_de_cliente_invalido o celular_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn crear(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    cliente: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosCliente>, JsonRejection>,
) -> Result<(StatusCode, Json<Cliente>), Fallo> {
    let Path(id) = cliente?;
    let Json(pedido) = cuerpo?;
    let quien = sesion?.quien;
    let (nombre, celular) = revisar(&pedido.nombre, pedido.celular.as_deref())?;
    let datos = datos::DatosCliente {
        id,
        nombre: &nombre,
        celular: celular.as_ref(),
    };
    let guardar = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Cualquiera).await?;
        let guardado = escritura.crear_cliente(quien, datos).await?;
        if matches!(guardado, ClienteGuardado::Creado(_)) {
            escritura.confirmar().await?;
        }
        Ok(guardado)
    };
    let (http, cliente) = resultado(estado.en_su_turno(quien.bodega, guardar).await?)?;
    Ok((http, Json(cliente)))
}

/// Corrige el nombre y el celular de un cliente. Solo el dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/clientes/{cliente_id}",
    operation_id = "corregir_cliente",
    tag = "dueno",
    security(("sesion" = [])),
    params(("cliente_id" = Uuid, Path)),
    request_body = DatosClienteDueno,
    responses(
        (status = 200, description = "Corregido, o ya estaba así", body = Cliente),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 404, description = "cliente_no_existe", body = ErrorApi),
        (status = 409, description = "cliente_cambiado", body = ChoqueCliente),
        (status = 422, description = "nombre_de_cliente_invalido o celular_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn corregir(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    cliente: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosClienteDueno>, JsonRejection>,
) -> Result<Json<Cliente>, Fallo> {
    let Path(id) = cliente?;
    let Json(pedido) = cuerpo?;
    let Dueno(quien) = dueno?;
    let (nombre, celular) = revisar(&pedido.nombre, pedido.celular.as_deref())?;
    let datos = datos::DatosCliente {
        id,
        nombre: &nombre,
        celular: celular.as_ref(),
    };
    let guardar = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Dueno).await?;
        let guardado = escritura
            .corregir_cliente(quien, datos, pedido.edicion)
            .await?;
        if matches!(guardado, ClienteGuardado::Corregido(_)) {
            escritura.confirmar().await?;
        }
        Ok(guardado)
    };
    let (_, cliente) = resultado(estado.en_su_turno(quien.bodega, guardar).await?)?;
    Ok(Json(cliente))
}

/// La cuenta de un cliente: cuánto debe y sus movimientos, del más nuevo al más antiguo.
#[utoipa::path(
    get,
    path = "/v1/clientes/{cliente_id}/cuenta",
    operation_id = "ver_cuenta",
    tag = "clientes",
    security(("sesion" = [])),
    params(
        ("cliente_id" = Uuid, Path),
        ("despues_de" = Option<Uuid>, Query, description = "El `id` del último movimiento ya recibido")
    ),
    responses(
        (status = 200, description = "Hasta 50 movimientos", body = CuentaCliente),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "cliente_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn cuenta(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    cliente: Result<Path<Uuid>, PathRejection>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<CuentaCliente>, Fallo> {
    let Path(id) = cliente?;
    let Query(consulta) = consulta?;
    let despues_de = consulta.get("despues_de").map(|id| id.parse().ok());
    if despues_de == Some(None) {
        return Err(CodigoError::PedidoInvalido.into());
    }
    let bodega = sesion?.quien.bodega;
    let cuenta = a_tiempo(async {
        let mut lectura = estado.base.leer(bodega).await?;
        lectura.cuenta_de(id, despues_de.flatten()).await
    })
    .await?
    .ok_or(CodigoError::ClienteNoExiste)?;
    Ok(Json(CuentaCliente {
        cliente: el_cliente(cuenta.cliente),
        movimientos: cuenta.movimientos.into_iter().map(el_movimiento).collect(),
        hay_mas: cuenta.hay_mas,
    }))
}
