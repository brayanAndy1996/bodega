//! Vender. Ninguna respuesta de aquí lleva costos (RF-061).

use std::ops::RangeInclusive;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{Centimos, CodigoError, DatosVenta, ErrorApi, LineaDeVenta, Pago, VentaGuardada};
use datos::{LineaVendida, Vendido, Venta};
use dominio::Dinero;
use dominio::productos::precio_de_venta;
use dominio::ventas::{Cuenta, cuenta, por_unidad};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::filas::con_filas;
use crate::pines::limite_de_espera;
use crate::productos::para_la_app;
use crate::sesion::Sesion;

/// Las horas que admite el contrato: milisegundos desde 1970 hasta el fin del año 9999.
const HORAS: RangeInclusive<i64> = 0..=253_402_300_799_999;

/// Con cuánto se puede pagar en efectivo, en céntimos.
const PAGA_CON: RangeInclusive<i64> = 1..=99_999_999;

/// El 422: cada línea y el pago dentro de sus topes, y la cuenta que vale, hecha aquí.
fn revisar(pedido: &DatosVenta) -> Option<(Vec<LineaVendida>, datos::Pago, Cuenta)> {
    let lineas = pedido
        .lineas
        .iter()
        .map(|linea| {
            let &LineaDeVenta::Unidad {
                producto_id,
                cantidad,
                precio,
            } = linea;
            let precio = precio_de_venta(precio.0)?;
            Some(LineaVendida {
                producto: producto_id,
                cantidad,
                precio,
                importe: por_unidad(cantidad, precio)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let pago = match pedido.pago {
        Pago::Efectivo {
            paga_con: Centimos(paga_con),
        } => datos::Pago::Efectivo {
            paga_con: PAGA_CON
                .contains(&paga_con)
                .then(|| Dinero::centimos(paga_con))?,
        },
        Pago::YapePlin {} => datos::Pago::YapePlin,
        Pago::Tarjeta {} => datos::Pago::Tarjeta,
    };
    let importes: Vec<Dinero> = lineas.iter().map(|linea| linea.importe).collect();
    let cuenta = cuenta(&importes, pago.medio())?;
    Some((lineas, pago, cuenta))
}

/// Guarda una venta que ya ocurrió. Repetir el mismo pedido no la guarda otra vez.
#[utoipa::path(
    put,
    path = "/v1/ventas/{venta_id}",
    operation_id = "vender",
    tag = "ventas",
    security(("sesion" = [])),
    params(("venta_id" = uuid::Uuid, Path, description = "Lo crea la app")),
    request_body = DatosVenta,
    responses(
        (status = 200, description = "Ya estaba guardada", body = VentaGuardada),
        (status = 201, description = "Guardada", body = VentaGuardada),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "venta_ya_guardada", body = ErrorApi),
        (status = 422, description = "venta_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn vender(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    venta: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosVenta>, JsonRejection>,
) -> Result<(StatusCode, Json<VentaGuardada>), Fallo> {
    let Path(id) = venta?;
    let Json(pedido) = cuerpo?;
    if !HORAS.contains(&pedido.hora) || !HORAS.contains(&pedido.reloj) {
        return Err(CodigoError::PedidoInvalido.into());
    }
    let quien = sesion?.quien;
    let (lineas, pago, cuenta) = revisar(&pedido).ok_or(CodigoError::VentaInvalida)?;
    let venta = Venta {
        id,
        lineas: &lineas,
        pago,
        cuenta,
        total_declarado: Dinero::centimos(pedido.total.0),
        hora: pedido.hora,
        reloj: pedido.reloj,
    };
    // Las de una bodega pasan de una en una antes de pedir una conexión.
    let fila = estado
        .filas
        .de_bodega(quien.bodega, limite_de_espera())
        .await?;
    let guardar = a_tiempo(async {
        let mut escritura = estado.base.escribir(quien.bodega).await?;
        let vendido = escritura.vender(quien, venta).await?;
        if matches!(vendido, Vendido::Nueva(_)) {
            escritura.confirmar().await?;
        }
        Ok(vendido)
    });
    let (http, total, productos) = match con_filas(std::slice::from_ref(&fila), guardar).await? {
        Vendido::Nueva(productos) => {
            if venta.total_declarado != cuenta.total {
                eprintln!(
                    "Total distinto en céntimos: declarado {}, recalculado {}",
                    venta.total_declarado.en_centimos(),
                    cuenta.total.en_centimos()
                );
            }
            (StatusCode::CREATED, cuenta.total, productos)
        }
        Vendido::Repetida { total, productos } => (StatusCode::OK, total, productos),
        Vendido::YaGuardada => return Err(CodigoError::VentaYaGuardada.into()),
        Vendido::NoExiste => return Err(CodigoError::ProductoNoExiste.into()),
    };
    Ok((
        http,
        Json(VentaGuardada {
            id,
            total: Centimos(total.en_centimos()),
            productos: productos.into_iter().map(para_la_app).collect(),
        }),
    ))
}
