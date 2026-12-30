//! Los gastos y las compras del dueño, mes por mes. El concepto de un gasto no va al registro, a un
//! error ni a una dirección: puede nombrar a alguien.

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{
    CodigoError, Compra, ComprasDelMes, DatosGasto, ErrorApi, Gasto, GastosDelMes, QuitarGasto,
    SeVendePor, SumaDeCompras, SumaDeGastos,
};
use datos::{Anotado, GastoNuevo, Puede, Quitado};
use dominio::dia::{Dia, Mes};
use dominio::gasto::{Concepto, monto_de_gasto};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::Fallo;
use crate::hechas::centimos;
use crate::sesion::{Dueno, Sesion};

/// El mes y la última fila recibida que pide una lista. Lo que venga tiene que servir; lo que no
/// venga no hace falta.
fn lo_pedido(
    consulta: &HashMap<String, String>,
) -> Result<(Option<Mes>, Option<Uuid>), CodigoError> {
    let mes = consulta.get("mes").map(|mes| Mes::leer(mes));
    let despues_de = consulta.get("despues_de").map(|id| id.parse().ok());
    if mes == Some(None) || despues_de == Some(None) {
        return Err(CodigoError::PedidoInvalido);
    }
    Ok((mes.flatten(), despues_de.flatten()))
}

fn el_gasto(gasto: datos::Gasto) -> Gasto {
    Gasto {
        id: gasto.id,
        concepto: gasto.concepto,
        monto: centimos(gasto.monto),
        fecha: gasto.fecha,
    }
}

fn los_gastos(del_mes: datos::GastosDelMes) -> GastosDelMes {
    GastosDelMes {
        mes: del_mes.mes,
        hoy: del_mes.hoy,
        anterior: del_mes.anterior,
        siguiente: del_mes.siguiente,
        suma: SumaDeGastos {
            gastos: del_mes.suma.gastos,
            gastado: centimos(del_mes.suma.gastado),
        },
        gastos: del_mes.gastos.into_iter().map(el_gasto).collect(),
        hay_mas: del_mes.hay_mas,
    }
}

fn las_compras(del_mes: datos::ComprasDelMes) -> ComprasDelMes {
    ComprasDelMes {
        mes: del_mes.mes,
        hoy: del_mes.hoy,
        anterior: del_mes.anterior,
        siguiente: del_mes.siguiente,
        suma: SumaDeCompras {
            compras: del_mes.suma.compras,
            pagado: centimos(del_mes.suma.pagado),
            sin_monto: del_mes.suma.sin_monto,
        },
        compras: del_mes
            .compras
            .into_iter()
            .map(|compra| Compra {
                id: compra.id,
                producto_id: compra.producto,
                nombre: compra.nombre,
                se_vende_por: if compra.por_kilo {
                    SeVendePor::Kilo
                } else {
                    SeVendePor::Unidad
                },
                cantidad: compra.cantidad,
                pagado: compra.pagado.map(centimos),
                proveedor: compra.proveedor,
                dia: compra.dia,
                anoto: compra.anoto,
            })
            .collect(),
        hay_mas: del_mes.hay_mas,
    }
}

/// Los gastos de un mes, del más nuevo al más antiguo, y cuánto suman. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/gastos",
    operation_id = "ver_gastos",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("mes" = Option<String>, Query, description = "Un mes de Lima, como 2026-12. Sin él, este"),
        ("despues_de" = Option<Uuid>, Query, description = "El `id` del último gasto ya recibido")
    ),
    responses(
        (status = 200, description = "Los gastos de ese mes", body = GastosDelMes),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "gasto_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    dueno: Result<Dueno, Fallo>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<GastosDelMes>, Fallo> {
    let Query(consulta) = consulta?;
    let (mes, despues_de) = lo_pedido(&consulta)?;
    let sesion = sesion?;
    dueno?;
    let bodega = sesion.quien.bodega;
    let del_mes = estado
        .en_fila_de_resumen(&sesion, true, async {
            let mut lectura = estado.base.leer(bodega).await?;
            let hoy = lectura.hoy().await?;
            let mes = mes.unwrap_or_else(|| Mes::de(hoy));
            lectura.gastos_del_mes(hoy, mes, despues_de).await
        })
        .await?;
    Ok(Json(los_gastos(del_mes.ok_or(CodigoError::GastoNoExiste)?)))
}

/// Anota un gasto. Solo el dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/gastos/{gasto_id}",
    operation_id = "anotar_gasto",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("gasto_id" = Uuid, Path, description = "Lo crea la app: repetir el pedido no anota otro")
    ),
    request_body = DatosGasto,
    responses(
        (status = 200, description = "Ya estaba anotado", body = Gasto),
        (status = 201, description = "Anotado", body = Gasto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 409, description = "gasto_ya_guardado", body = ErrorApi),
        (status = 422, description = "concepto_invalido, gasto_invalido o fecha_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn anotar(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    gasto: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosGasto>, JsonRejection>,
) -> Result<(StatusCode, Json<Gasto>), Fallo> {
    let Path(id) = gasto?;
    let Json(pedido) = cuerpo?;
    // Un día que no existe es un pedido que no se entiende: va antes que quién pide.
    let fecha = Dia::leer(&pedido.fecha).ok_or(CodigoError::PedidoInvalido)?;
    let Dueno(quien) = dueno?;
    let concepto = Concepto::leer(&pedido.concepto).ok_or(CodigoError::ConceptoInvalido)?;
    let monto = monto_de_gasto(pedido.monto.0).ok_or(CodigoError::GastoInvalido)?;
    let nuevo = GastoNuevo {
        id,
        concepto: &concepto,
        monto,
        fecha,
    };
    let anotar = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Dueno).await?;
        let hoy = escritura.hoy().await?;
        let anotado = escritura.anotar_gasto(quien, hoy, nuevo).await?;
        if matches!(anotado, Anotado::Nuevo(_)) {
            escritura.confirmar().await?;
        }
        Ok(anotado)
    };
    match estado.en_su_turno(quien.bodega, anotar).await? {
        Anotado::Nuevo(gasto) => Ok((StatusCode::CREATED, Json(el_gasto(gasto)))),
        Anotado::Repetido(gasto) => Ok((StatusCode::OK, Json(el_gasto(gasto)))),
        Anotado::YaGuardado => Err(CodigoError::GastoYaGuardado.into()),
        Anotado::FechaInvalida => Err(CodigoError::FechaInvalida.into()),
    }
}

/// Quita un gasto. Solo el dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/gastos/{gasto_id}/anulacion",
    operation_id = "quitar_gasto",
    tag = "dueno",
    security(("sesion" = [])),
    params(("gasto_id" = Uuid, Path, description = "El gasto")),
    request_body = QuitarGasto,
    responses(
        (status = 200, description = "Quedó quitado, ahora o antes", body = Gasto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno o solo_ver", body = ErrorApi),
        (status = 404, description = "gasto_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn quitar(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    gasto: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<QuitarGasto>, JsonRejection>,
) -> Result<Json<Gasto>, Fallo> {
    let Path(id) = gasto?;
    let Json(QuitarGasto {}) = cuerpo?;
    let Dueno(quien) = dueno?;
    let quitar = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Dueno).await?;
        let quitado = escritura.quitar_gasto(quien, id).await?;
        if matches!(quitado, Quitado::Ahora(_)) {
            escritura.confirmar().await?;
        }
        Ok(quitado)
    };
    match estado.en_su_turno(quien.bodega, quitar).await? {
        Quitado::Ahora(gasto) | Quitado::Antes(gasto) => Ok(Json(el_gasto(gasto))),
        Quitado::NoExiste => Err(CodigoError::GastoNoExiste.into()),
    }
}

/// Lo que llegó en un mes, sin lo anulado, y cuánto suma. Solo el dueño.
///
/// De la más nueva a la más antigua. Trae también lo que anotó un vendedor.
#[utoipa::path(
    get,
    path = "/v1/dueno/compras",
    operation_id = "ver_compras",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("mes" = Option<String>, Query, description = "Un mes de Lima, como 2026-12. Sin él, este"),
        ("despues_de" = Option<Uuid>, Query, description = "El `id` de la última compra ya recibida")
    ),
    responses(
        (status = 200, description = "Las compras de ese mes", body = ComprasDelMes),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "compra_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver_compras(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    dueno: Result<Dueno, Fallo>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<ComprasDelMes>, Fallo> {
    let Query(consulta) = consulta?;
    let (mes, despues_de) = lo_pedido(&consulta)?;
    let sesion = sesion?;
    dueno?;
    let bodega = sesion.quien.bodega;
    let del_mes = estado
        .en_fila_de_resumen(&sesion, true, async {
            let mut lectura = estado.base.leer(bodega).await?;
            let hoy = lectura.hoy().await?;
            let mes = mes.unwrap_or_else(|| Mes::de(hoy));
            lectura.compras_del_mes(hoy, mes, despues_de).await
        })
        .await?;
    Ok(Json(las_compras(
        del_mes.ok_or(CodigoError::CompraNoExiste)?,
    )))
}
