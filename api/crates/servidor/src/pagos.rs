//! Recibir y anular pagos de lo fiado. Igual que en `clientes`, ningún nombre ni celular va al
//! registro, a un error o a una dirección.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{
    AnularPago, ChoqueCliente, CodigoError, DatosPago, ErrorApi, MedioDeCobro, PagoGuardado,
};
use datos::{DeCuenta, Pagado, PagoAnulado, PagoDeCliente, Puede};
use dominio::pagos::monto_de_pago;
use dominio::ventas::Medio;
use uuid::Uuid;

use crate::Estado;
use crate::clientes::{el_cliente, el_movimiento};
use crate::fallo::Fallo;
use crate::sesion::{Dueno, Sesion};

fn el_pago(fila: DeCuenta, cliente: datos::Cliente) -> Json<PagoGuardado> {
    Json(PagoGuardado {
        pago: el_movimiento(fila),
        cliente: el_cliente(cliente),
    })
}

/// Anota lo que un cliente pagó de lo que debe. Repetir el mismo pedido no anota otro.
///
/// Si paga en efectivo todo lo que debe, los céntimos que no se pueden dar se le perdonan.
#[utoipa::path(
    put,
    path = "/v1/clientes/{cliente_id}/pagos/{pago_id}",
    operation_id = "registrar_pago",
    tag = "clientes",
    security(("sesion" = [])),
    params(
        ("cliente_id" = Uuid, Path),
        ("pago_id" = Uuid, Path, description = "Lo crea la app")
    ),
    request_body = DatosPago,
    responses(
        (status = 200, description = "Ya estaba anotado", body = PagoGuardado),
        (status = 201, description = "Anotado", body = PagoGuardado),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 404, description = "cliente_no_existe", body = ErrorApi),
        (status = 409, description = "pago_ya_guardado o pago_mayor_que_la_deuda", body = ChoqueCliente),
        (status = 422, description = "pago_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn pagar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    ids: Result<Path<(Uuid, Uuid)>, PathRejection>,
    cuerpo: Result<Json<DatosPago>, JsonRejection>,
) -> Result<(StatusCode, Json<PagoGuardado>), Fallo> {
    let Path((cliente, id)) = ids?;
    let Json(pedido) = cuerpo?;
    let quien = sesion?.quien;
    let medio = match pedido.medio {
        MedioDeCobro::Efectivo => Medio::Efectivo,
        MedioDeCobro::YapePlin => Medio::YapePlin,
        MedioDeCobro::Tarjeta => Medio::Tarjeta,
    };
    let pago = PagoDeCliente {
        id,
        cliente,
        monto: monto_de_pago(pedido.monto.0, medio).ok_or(CodigoError::PagoInvalido)?,
        medio,
    };
    let anotar = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Cualquiera).await?;
        let pagado = escritura.pagar(quien, pago).await?;
        if matches!(pagado, Pagado::Nuevo(..)) {
            escritura.confirmar().await?;
        }
        Ok(pagado)
    };
    let choque = |codigo, cliente| Err(Fallo::choque_de_cliente(codigo, el_cliente(cliente)));
    match estado.en_su_turno(quien.bodega, anotar).await? {
        Pagado::Nuevo(fila, cliente) => Ok((StatusCode::CREATED, el_pago(fila, cliente))),
        Pagado::Repetido(fila, cliente) => Ok((StatusCode::OK, el_pago(fila, cliente))),
        Pagado::YaGuardado(cliente) => choque(CodigoError::PagoYaGuardado, cliente),
        Pagado::MayorQueLaDeuda(cliente) => choque(CodigoError::PagoMayorQueLaDeuda, cliente),
        Pagado::NoExiste => Err(CodigoError::ClienteNoExiste.into()),
    }
}

/// Deja sin efecto un pago mal anotado: la deuda vuelve. No lo borra ni se puede deshacer. Solo el
/// dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/pagos/{pago_id}/anulacion",
    operation_id = "anular_pago",
    tag = "dueno",
    security(("sesion" = [])),
    params(("pago_id" = Uuid, Path)),
    request_body = AnularPago,
    responses(
        (status = 200, description = "Ya estaba anulado", body = PagoGuardado),
        (status = 201, description = "Anulado", body = PagoGuardado),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 404, description = "pago_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn anular(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    pago: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<AnularPago>, JsonRejection>,
) -> Result<(StatusCode, Json<PagoGuardado>), Fallo> {
    let Path(id) = pago?;
    let Json(AnularPago {}) = cuerpo?;
    let Dueno(quien) = dueno?;
    let anular = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Dueno).await?;
        let anulado = escritura.anular_pago(quien, id).await?;
        if matches!(anulado, PagoAnulado::Nuevo(..)) {
            escritura.confirmar().await?;
        }
        Ok(anulado)
    };
    match estado.en_su_turno(quien.bodega, anular).await? {
        PagoAnulado::Nuevo(fila, cliente) => Ok((StatusCode::CREATED, el_pago(fila, cliente))),
        PagoAnulado::Repetido(fila, cliente) => Ok((StatusCode::OK, el_pago(fila, cliente))),
        PagoAnulado::NoExiste => Err(CodigoError::PagoNoExiste.into()),
    }
}
