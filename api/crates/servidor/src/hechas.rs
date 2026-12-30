//! Ver las ventas ya hechas y anular una. Ninguna respuesta de aquí lleva costos, marcas ni quién
//! la hizo (RF-061).

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{
    AlAnular, Centimos, CodigoError, DatosAnulacion, ErrorApi, LineaGuardada, MedioDePago, Pago,
    SumaDelDia, VentaAnulada, VentaDeLista, VentaDetalle, VentasDelDia,
};
use datos::{Anulada, DelDia, EnLista, Hecha, LineaHecha, Modo, Puede};
use dominio::Dinero;
use dominio::dia::Dia;
use dominio::ventas::Medio;
use uuid::Uuid;

use crate::Estado;
use crate::clientes::el_cliente;
use crate::fallo::{Fallo, a_tiempo};
use crate::productos::para_la_app;
use crate::sesion::Sesion;
use crate::ventas::HORAS;

pub(crate) fn centimos(dinero: Dinero) -> Centimos {
    Centimos(dinero.en_centimos())
}

/// Una venta como sale en una lista.
pub(crate) fn en_lista(venta: EnLista) -> VentaDeLista {
    VentaDeLista {
        id: venta.id,
        hora: venta.hora,
        primero: venta.primero,
        lineas: venta.lineas,
        medio: match venta.medio {
            Medio::Efectivo => MedioDePago::Efectivo,
            Medio::YapePlin => MedioDePago::YapePlin,
            Medio::Tarjeta => MedioDePago::Tarjeta,
            Medio::Fiado => MedioDePago::Fiado,
        },
        total: centimos(venta.total),
        anulada: venta.anulada,
    }
}

fn la_lista(del_dia: DelDia) -> VentasDelDia {
    VentasDelDia {
        ventas: del_dia.ventas.into_iter().map(en_lista).collect(),
        dia: del_dia.dia,
        hoy: del_dia.hoy,
        anterior: del_dia.anterior,
        siguiente: del_dia.siguiente,
        suma: SumaDelDia {
            ventas: del_dia.suma.ventas,
            vendido: centimos(del_dia.suma.vendido),
            anuladas: del_dia.suma.anuladas,
            anulado: centimos(del_dia.suma.anulado),
        },
        hay_mas: del_dia.hay_mas,
    }
}

fn una_linea(linea: LineaHecha) -> LineaGuardada {
    let importe = centimos(linea.vendida.importe);
    let Some(de) = linea.vendida.de else {
        return LineaGuardada::Otro { importe };
    };
    let (nombre, precio) = (linea.nombre, centimos(de.precio));
    let al_anular = match linea.al_anular {
        datos::AlAnular::Vuelve => AlAnular::Vuelve,
        datos::AlAnular::VuelveYSeConto => AlAnular::VuelveYSeConto,
        datos::AlAnular::NoVuelve => AlAnular::NoVuelve,
    };
    match de.modo {
        Modo::Unidad => LineaGuardada::Unidad {
            nombre,
            cantidad: de.cantidad,
            precio,
            importe,
            al_anular,
        },
        Modo::Peso => LineaGuardada::Peso {
            nombre,
            gramos: de.cantidad,
            precio,
            importe,
            al_anular,
        },
        Modo::Monto => LineaGuardada::Monto {
            nombre,
            gramos: de.cantidad,
            precio,
            importe,
            al_anular,
        },
    }
}

fn el_detalle(hecha: Hecha) -> VentaDetalle {
    VentaDetalle {
        id: hecha.id,
        hora: hecha.hora,
        lineas: hecha.lineas.into_iter().map(una_linea).collect(),
        pago: match hecha.pago {
            datos::Pago::Efectivo { paga_con } => Pago::Efectivo {
                paga_con: centimos(paga_con),
            },
            datos::Pago::YapePlin => Pago::YapePlin {},
            datos::Pago::Tarjeta => Pago::Tarjeta {},
            datos::Pago::Fiado { cliente } => Pago::Fiado {
                cliente_id: cliente,
            },
        },
        monto_exacto: centimos(hecha.cuenta.monto_exacto),
        redondeo: centimos(hecha.cuenta.redondeo),
        total: centimos(hecha.cuenta.total),
        anulada: hecha.anulada,
    }
}

/// Las ventas de un día, de la más nueva a la más antigua, y cuánto suman.
#[utoipa::path(
    get,
    path = "/v1/ventas",
    operation_id = "listar_ventas",
    tag = "ventas",
    security(("sesion" = [])),
    params(
        ("dia" = Option<String>, Query, description = "Un día de Lima, como 2026-12-22. Sin él, hoy"),
        ("despues_de" = Option<Uuid>, Query, description = "El `id` de la última venta ya recibida")
    ),
    responses(
        (status = 200, description = "Las ventas de ese día", body = VentasDelDia),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn listar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<VentasDelDia>, Fallo> {
    let Query(consulta) = consulta?;
    // Lo que venga tiene que servir; lo que no venga no hace falta.
    let dia = consulta.get("dia").map(|dia| Dia::leer(dia));
    let despues_de = consulta.get("despues_de").map(|id| id.parse().ok());
    if dia == Some(None) || despues_de == Some(None) {
        return Err(CodigoError::PedidoInvalido.into());
    }
    let bodega = sesion?.quien.bodega;
    let del_dia = a_tiempo(async {
        let mut lectura = estado.base.leer(bodega).await?;
        lectura
            .ventas_del_dia(dia.flatten(), despues_de.flatten())
            .await
    })
    .await?;
    Ok(Json(la_lista(del_dia.ok_or(CodigoError::VentaNoExiste)?)))
}

/// Una venta con sus líneas, esté anulada o no.
#[utoipa::path(
    get,
    path = "/v1/ventas/{venta_id}",
    operation_id = "ver_venta",
    tag = "ventas",
    security(("sesion" = [])),
    params(("venta_id" = Uuid, Path)),
    responses(
        (status = 200, description = "La venta", body = VentaDetalle),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    venta: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<VentaDetalle>, Fallo> {
    let Path(id) = venta?;
    let bodega = sesion?.quien.bodega;
    let hecha = a_tiempo(async { estado.base.leer(bodega).await?.venta(id).await }).await?;
    Ok(Json(el_detalle(hecha.ok_or(CodigoError::VentaNoExiste)?)))
}

/// Deja una venta sin efecto y devuelve al stock lo que movió. Si se fió, también la resta de la
/// deuda. No la borra ni se puede deshacer.
///
/// Repetirlo desde el mismo celular no la anula otra vez.
#[utoipa::path(
    put,
    path = "/v1/ventas/{venta_id}/anulacion",
    operation_id = "anular_venta",
    tag = "ventas",
    security(("sesion" = [])),
    params(("venta_id" = Uuid, Path)),
    request_body = DatosAnulacion,
    responses(
        (status = 200, description = "Ya la había anulado la misma persona desde este celular", body = VentaAnulada),
        (status = 201, description = "Anulada", body = VentaAnulada),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 409, description = "venta_ya_anulada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn anular(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    venta: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosAnulacion>, JsonRejection>,
) -> Result<(StatusCode, Json<VentaAnulada>), Fallo> {
    let Path(id) = venta?;
    let Json(DatosAnulacion { hora }) = cuerpo?;
    if !HORAS.contains(&hora) {
        return Err(CodigoError::PedidoInvalido.into());
    }
    let quien = sesion?.quien;
    let anular = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Cualquiera).await?;
        let anulada = escritura.anular(quien, id, hora).await?;
        // A quién se le fió, como quedó: se lee antes de soltar el candado.
        let de_quien = match &anulada {
            Anulada::Nueva(hecha, _) | Anulada::Repetida(hecha, _) => hecha.pago.cliente(),
            Anulada::PorOtro | Anulada::NoExiste => None,
        };
        let cliente = match de_quien {
            Some(id) => escritura.cliente(id).await?,
            None => None,
        };
        if matches!(anulada, Anulada::Nueva(..)) {
            escritura.confirmar().await?;
        }
        Ok((anulada, cliente))
    };
    let (anulada, cliente) = estado.en_su_turno(quien.bodega, anular).await?;
    let (http, hecha, productos) = match anulada {
        Anulada::Nueva(hecha, productos) => (StatusCode::CREATED, hecha, productos),
        Anulada::Repetida(hecha, productos) => (StatusCode::OK, hecha, productos),
        Anulada::PorOtro => return Err(CodigoError::VentaYaAnulada.into()),
        Anulada::NoExiste => return Err(CodigoError::VentaNoExiste.into()),
    };
    Ok((
        http,
        Json(VentaAnulada {
            venta: el_detalle(hecha),
            productos: productos.into_iter().map(para_la_app).collect(),
            cliente: cliente.map(el_cliente),
        }),
    ))
}
