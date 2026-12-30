//! Vender. Ninguna respuesta de aquí lleva costos (RF-061).

use std::ops::RangeInclusive;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{Centimos, CodigoError, DatosVenta, ErrorApi, LineaDeVenta, Pago, VentaGuardada};
use datos::{DeProducto, LineaVendida, Modo, Vendido, Venta};
use dominio::horas::{Relojes, situar};
use dominio::productos::precio_de_venta;
use dominio::ventas::{Cuenta, cuenta, linea_por_monto, linea_por_peso, monto_pedido, por_unidad};
use dominio::{Dinero, Gramos};
use uuid::Uuid;

use crate::Estado;
use crate::clientes::el_cliente;
use crate::fallo::{Fallo, a_tiempo};
use crate::productos::para_la_app;
use crate::sesion::Envia;

/// Las horas que admite el contrato: milisegundos desde 1970 hasta el fin del año 9999.
pub(crate) const HORAS: RangeInclusive<i64> = 0..=253_402_300_799_999;

/// Con cuánto se puede pagar en efectivo, en céntimos.
const PAGA_CON: RangeInclusive<i64> = 1..=99_999_999;

/// Una línea con su importe y sus gramos calculados aquí. `None` si algo no cabe en sus topes.
fn calcular(linea: &LineaDeVenta) -> Option<LineaVendida> {
    let (id, modo, cantidad, precio, importe) = match *linea {
        LineaDeVenta::Unidad {
            producto_id,
            cantidad,
            precio,
        } => {
            let precio = precio_de_venta(precio.0)?;
            let importe = por_unidad(cantidad, precio)?;
            (producto_id, Modo::Unidad, cantidad, precio, importe)
        }
        LineaDeVenta::Peso {
            producto_id,
            gramos,
            precio,
        } => {
            let precio = precio_de_venta(precio.0)?;
            let importe = linea_por_peso(Gramos::nuevo(gramos), precio)?;
            (producto_id, Modo::Peso, gramos, precio, importe)
        }
        LineaDeVenta::Monto {
            producto_id,
            monto,
            precio,
        } => {
            let precio = precio_de_venta(precio.0)?;
            let monto = Dinero::centimos(monto.0);
            let gramos = linea_por_monto(monto, precio)?.valor();
            (producto_id, Modo::Monto, gramos, precio, monto)
        }
        LineaDeVenta::Otro { monto } => {
            return Some(LineaVendida {
                de: None,
                importe: monto_pedido(monto.0)?,
            });
        }
    };
    Some(LineaVendida {
        de: Some(DeProducto {
            id,
            modo,
            cantidad,
            precio,
        }),
        importe,
    })
}

/// El 422: cada línea y el pago dentro de sus topes, y la cuenta que vale, hecha aquí.
fn revisar(pedido: &DatosVenta) -> Option<(Vec<LineaVendida>, datos::Pago, Cuenta)> {
    let lineas = pedido
        .lineas
        .iter()
        .map(calcular)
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
        Pago::Fiado { cliente_id } => datos::Pago::Fiado {
            cliente: cliente_id,
        },
    };
    let importes: Vec<Dinero> = lineas.iter().map(|linea| linea.importe).collect();
    let cuenta = cuenta(&importes, pago.medio())?;
    Some((lineas, pago, cuenta))
}

/// Guarda una venta que ya ocurrió. Repetir el mismo pedido no la guarda otra vez.
///
/// Es la única ruta que acepta el token de una sesión cerrada: el celular entrega lo que vendió, y
/// la respuesta va sin `productos` y sin `cliente`. Lo hecho más de 3 días después del cierre se
/// rechaza.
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
        (status = 404, description = "producto_no_existe o cliente_no_existe", body = ErrorApi),
        (status = 409, description = "venta_ya_guardada", body = ErrorApi),
        (status = 422, description = "venta_invalida: también si se hizo más de 3 días después de quedar la bodega en «Solo ver»", body = ErrorApi),
        (status = 429, description = "ventas_en_espera: la app la deja en la cola", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn vender(
    State(estado): State<Estado>,
    envia: Result<Envia, Fallo>,
    venta: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosVenta>, JsonRejection>,
) -> Result<(StatusCode, Json<VentaGuardada>), Fallo> {
    let Path(id) = venta?;
    let Json(pedido) = cuerpo?;
    if !HORAS.contains(&pedido.hora) || !HORAS.contains(&pedido.reloj) {
        return Err(CodigoError::PedidoInvalido.into());
    }
    let Envia(entrega) = envia?;
    let (lineas, pago, cuenta) = revisar(&pedido).ok_or(CodigoError::VentaInvalida)?;
    let relojes = Relojes {
        al_vender: pedido.hora,
        al_enviar: pedido.reloj,
        ahora: entrega.ahora,
    };
    // Antes de hacer fila: si cierran la sesión mientras espera, la venta se hizo antes del cierre.
    let vendio = estado.base.quien_vendio(&entrega, relojes.calculada());
    let (quien, sesion) = a_tiempo(vendio).await?;
    let venta = Venta {
        id,
        lineas: &lineas,
        pago,
        cuenta,
        total_declarado: Dinero::centimos(pedido.total.0),
        hora: pedido.hora,
        reloj: pedido.reloj,
        momento: situar(relojes, sesion, entrega.apartado),
        ahora: relojes.ahora,
        entrego: entrega.quien.usuario,
    };
    let guardar = async {
        let mut escritura = estado.base.escribir(quien.bodega).await?;
        let vendido = escritura.vender(quien, venta).await?;
        let cliente = match pago.cliente().filter(|_| entrega.abierta()) {
            Some(cliente) => escritura.cliente(cliente).await?,
            None => None,
        };
        if matches!(vendido, Vendido::Nueva(_)) {
            escritura.confirmar_aunque_solo_ver().await?;
        }
        Ok((vendido, cliente))
    };
    let (vendido, cliente) = estado.en_su_turno(quien.bodega, guardar).await?;
    let (http, total, productos) = match vendido {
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
        Vendido::FueraDePlazo => return Err(Fallo::fuera_de_plazo()),
        Vendido::TardeEnSoloVer => return Err(Fallo::tarde_en_solo_ver()),
        Vendido::EnEspera => return Err(CodigoError::VentasEnEspera.into()),
        Vendido::YaGuardada => return Err(CodigoError::VentaYaGuardada.into()),
        Vendido::NoExiste => return Err(CodigoError::ProductoNoExiste.into()),
        Vendido::ClienteNoExiste => return Err(CodigoError::ClienteNoExiste.into()),
    };
    // Una sesión cerrada entrega y no recibe nada: tampoco se leyó el cliente.
    let productos = if entrega.abierta() {
        productos.into_iter().map(para_la_app).collect()
    } else {
        vec![]
    };
    Ok((
        http,
        Json(VentaGuardada {
            id,
            total: Centimos(total.en_centimos()),
            productos,
            cliente: cliente.map(el_cliente),
        }),
    ))
}
