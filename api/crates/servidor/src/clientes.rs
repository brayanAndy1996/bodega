//! Clientes a los que se les fía y su cuenta. Ni el nombre ni el celular de nadie van al registro,
//! a un error o a una dirección (docs/03b).

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{
    ChoqueCliente, Cliente, CuentaCliente, DatosCliente, DatosClienteDueno, ErrorApi, ListaClientes,
};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::{Dueno, Sesion};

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
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<ListaClientes>, Fallo> {
    todo!("spec 010")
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
        (status = 409, description = "cliente_ya_guardado", body = ChoqueCliente),
        (status = 422, description = "nombre_de_cliente_invalido o celular_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn crear(
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _cliente: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosCliente>, JsonRejection>,
) -> Result<(StatusCode, Json<Cliente>), Fallo> {
    todo!("spec 010")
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
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "cliente_no_existe", body = ErrorApi),
        (status = 409, description = "cliente_cambiado", body = ChoqueCliente),
        (status = 422, description = "nombre_de_cliente_invalido o celular_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn corregir(
    State(_estado): State<Estado>,
    _dueno: Result<Dueno, Fallo>,
    _cliente: Result<Path<Uuid>, PathRejection>,
    _cuerpo: Result<Json<DatosClienteDueno>, JsonRejection>,
) -> Result<Json<Cliente>, Fallo> {
    todo!("spec 010")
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
    State(_estado): State<Estado>,
    _sesion: Result<Sesion, Fallo>,
    _cliente: Result<Path<Uuid>, PathRejection>,
    _consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<CuentaCliente>, Fallo> {
    todo!("spec 010")
}
