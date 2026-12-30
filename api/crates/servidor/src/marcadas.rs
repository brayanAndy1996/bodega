//! El dueño ve las ventas marcadas, con su motivo, y dice que ya las miró (RF-091).

use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Query, State};
use contratos::{
    CodigoError, ConOtroPrecio, Contado, DatosRevision, DeOtraForma, ErrorApi, Motivo, Revisadas,
    SeVendePor, VentaMarcada, VentasMarcadas,
};
use datos::{Marcada, PorQue, Puede};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::hechas::{centimos, en_lista};
use crate::sesion::Dueno;

fn forma(por_kilo: bool) -> SeVendePor {
    if por_kilo {
        SeVendePor::Kilo
    } else {
        SeVendePor::Unidad
    }
}

fn motivo(por_que: PorQue) -> Motivo {
    match por_que {
        PorQue::TrasUnCierre { cierre, despues } => Motivo::TrasUnCierre { cierre, despues },
        PorQue::HoraCorregida { hora_celular } => Motivo::HoraCorregida { hora_celular },
        PorQue::TotalDistinto { declarado } => Motivo::TotalDistinto {
            declarado: centimos(declarado),
        },
        PorQue::PrecioDistinto(varios) => {
            let productos = varios.productos.into_iter().map(|p| ConOtroPrecio {
                nombre: p.nombre,
                se_vende_por: forma(p.por_kilo),
                cobrado: centimos(p.cobrado),
                catalogo: centimos(p.catalogo),
            });
            Motivo::PrecioDistinto {
                productos: productos.collect(),
                mas: varios.mas,
            }
        }
        PorQue::FormaCambiada(varios) => {
            let productos = varios.productos.into_iter().map(|p| DeOtraForma {
                nombre: p.nombre,
                se_vendio_por: forma(p.por_kilo),
            });
            Motivo::FormaCambiada {
                productos: productos.collect(),
                mas: varios.mas,
            }
        }
        PorQue::LlegoTrasContar(varios) => {
            let productos = varios.productos.into_iter().map(|p| Contado {
                nombre: p.nombre,
                se_vende_por: forma(p.por_kilo),
                cantidad: p.cantidad,
            });
            Motivo::LlegoTrasContar {
                productos: productos.collect(),
                mas: varios.mas,
            }
        }
        PorQue::EnSoloVer => Motivo::EnSoloVer,
    }
}

fn una_marcada(marcada: Marcada) -> VentaMarcada {
    VentaMarcada {
        venta: en_lista(marcada.venta),
        nueva: marcada.nueva,
        motivos: marcada.motivos.into_iter().map(motivo).collect(),
    }
}

/// Las ventas que hay que mirar, con su motivo: primero la última que llegó. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/ventas-marcadas",
    operation_id = "ver_ventas_marcadas",
    tag = "dueno",
    security(("sesion" = [])),
    params(
        ("despues_de" = Option<uuid::Uuid>, Query, description = "El `id` de la última venta ya recibida")
    ),
    responses(
        (status = 200, description = "Las marcadas y cuántas faltan revisar", body = VentasMarcadas),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "venta_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn listar(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<Json<VentasMarcadas>, Fallo> {
    let Query(consulta) = consulta?;
    let despues_de = consulta
        .get("despues_de")
        .map(|id| id.parse::<Uuid>())
        .transpose()
        .map_err(|_| CodigoError::PedidoInvalido)?;
    let Dueno(quien) = dueno?;
    let marcadas = a_tiempo(async {
        let mut lectura = estado.base.leer(quien.bodega).await?;
        lectura.ventas_marcadas(despues_de).await
    })
    .await?
    .ok_or(CodigoError::VentaNoExiste)?;
    Ok(Json(VentasMarcadas {
        ventas: marcadas.ventas.into_iter().map(una_marcada).collect(),
        nuevas: marcadas.nuevas,
        hasta: marcadas.hasta,
        hay_mas: marcadas.hay_mas,
    }))
}

/// El dueño ya miró las marcadas que tenía delante. Las que llegaron después siguen nuevas.
///
/// Repetirlo, o enviar un `hasta` más viejo, no cambia nada. Solo el dueño.
#[utoipa::path(
    put,
    path = "/v1/dueno/ventas-marcadas/revision",
    operation_id = "revisar_ventas_marcadas",
    tag = "dueno",
    security(("sesion" = [])),
    request_body = DatosRevision,
    responses(
        (status = 200, description = "Cuántas faltan revisar todavía", body = Revisadas),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn revisar(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    cuerpo: Result<Json<DatosRevision>, JsonRejection>,
) -> Result<Json<Revisadas>, Fallo> {
    let Json(DatosRevision { hasta }) = cuerpo?;
    if hasta < 0 {
        return Err(CodigoError::PedidoInvalido.into());
    }
    let Dueno(quien) = dueno?;
    let revisar = async {
        let mut escritura = estado.base.escribir_como(quien, Puede::Dueno).await?;
        let nuevas = escritura.revisar_marcadas(hasta).await?;
        escritura.confirmar_aunque_solo_ver().await?;
        Ok(nuevas)
    };
    let nuevas = estado.en_su_turno(quien.bodega, revisar).await?;
    Ok(Json(Revisadas { nuevas }))
}
