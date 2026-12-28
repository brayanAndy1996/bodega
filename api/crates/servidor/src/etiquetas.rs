//! El PDF de las etiquetas (RF-018; ADR 0010).

use std::collections::HashSet;
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use contratos::{CodigoError, ErrorApi, EtiquetasDeProducto, PedidoEtiquetas};
use dominio::productos::Codigo;
use tokio::time::timeout_at;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::filas::con_filas;
use crate::hoja::{Etiqueta, dibujar};
use crate::pines::limite_de_espera;
use crate::sesion::Sesion;

/// Sumando todas las de un pedido.
const MAXIMO: i64 = 200;

/// Cuántos PDF se dibujan a la vez en todo el servidor.
pub(crate) const DIBUJOS_A_LA_VEZ: usize = 2;

/// De 1 a [`MAXIMO`] etiquetas en total, una o más de cada producto, y cada producto una vez.
fn se_puede(etiquetas: &[EtiquetasDeProducto]) -> bool {
    let mut vistos = HashSet::new();
    let total = etiquetas.iter().try_fold(0_i64, |van, una| {
        (una.cuantas >= 1 && vistos.insert(una.producto_id))
            .then(|| van + i64::from(una.cuantas))
            .filter(|&van| van <= MAXIMO)
    });
    total.is_some_and(|total| total >= 1)
}

// Solo para el contrato: así se describe un archivo.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
#[expect(dead_code, reason = "la respuesta se arma con los bytes")]
struct Pdf(Vec<u8>);

/// Un PDF con las etiquetas pedidas, con el nombre, el precio y el código de ahora. No guarda nada.
#[utoipa::path(
    post,
    path = "/v1/etiquetas",
    operation_id = "crear_etiquetas",
    tag = "productos",
    security(("sesion" = [])),
    request_body = PedidoEtiquetas,
    responses(
        (status = 200, description = "El PDF", body = inline(Pdf), content_type = "application/pdf"),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 422, description = "etiquetas_invalidas", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn crear(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    cuerpo: Result<Json<PedidoEtiquetas>, JsonRejection>,
) -> Result<Response, Fallo> {
    let Json(pedido) = cuerpo?;
    let sesion = sesion?;
    if !se_puede(&pedido.etiquetas) {
        return Err(CodigoError::EtiquetasInvalidas.into());
    }
    let bodega = sesion.quien.bodega;
    // Un solo plazo para la fila de la bodega y para el turno de dibujo.
    let limite = limite_de_espera();
    let fila = estado.filas.de_etiquetas(bodega, limite).await?;
    let ids: Vec<Uuid> = pedido.etiquetas.iter().map(|una| una.producto_id).collect();
    // La transacción termina aquí: al dibujar no hay ninguna conexión tomada.
    let leer = async {
        a_tiempo(async {
            match sesion.ya_no_puede(&estado, false).await? {
                Some(fallo) => Ok(Err(fallo)),
                None => {
                    let mut lectura = estado.base.leer(bodega).await?;
                    lectura.productos_por_id(&ids).await.map(Ok)
                }
            }
        })
        .await
        .and_then(|leido| leido)
    };
    let productos = con_filas(std::slice::from_ref(&fila), leer)
        .await?
        .ok_or(CodigoError::ProductoNoExiste)?;
    let etiquetas = productos
        .into_iter()
        .zip(&pedido.etiquetas)
        .map(|(producto, una)| {
            Some(Etiqueta {
                codigo: Codigo::leer(&producto.codigo)?,
                nombre: producto.nombre,
                precio: producto.precio,
                por_kilo: producto.por_kilo,
                cuantas: usize::try_from(una.cuantas).ok()?,
            })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| Fallo::interno("hay un producto con un código que no se lee"))?;
    let turno = timeout_at(limite, Arc::clone(&estado.dibujos).acquire_owned())
        .await
        .map_err(|_| CodigoError::NoDisponible)?
        .map_err(|_| Fallo::interno("no hay turnos para dibujar etiquetas"))?;
    let tamano = pedido.tamano;
    let pdf = tokio::task::spawn_blocking(move || {
        // Se sueltan al terminar de dibujar, aunque el pedido se haya cortado: así una bodega
        // nunca tiene dos dibujos a la vez.
        let _puestos = (turno, fila);
        dibujar(tamano, &etiquetas)
    })
    .await
    .map_err(|_| Fallo::interno("se interrumpió el dibujo de unas etiquetas"))?
    .ok_or_else(|| Fallo::interno("no se pudo leer la letra de las etiquetas"))?;
    let cabeceras = [
        (header::CONTENT_TYPE, "application/pdf"),
        (header::CACHE_CONTROL, "no-store"),
    ];
    Ok((cabeceras, pdf).into_response())
}
