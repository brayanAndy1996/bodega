//! El resumen de hoy, 7 días y el mes. El de todos no lleva ganancias ni dice si falta un costo
//! (RF-061 y RF-099): eso solo sale por la ruta del dueño.

use axum::Json;
use axum::extract::State;
use contratos::{
    DiaVendido, ErrorApi, Ganancia, MasVendido, Periodo, Resumen, ResumenDueno, Saldo,
};
use dominio::Dinero;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::filas::con_filas;
use crate::hechas::centimos;
use crate::pines::limite_de_espera;
use crate::sesion::{Dueno, Sesion};

fn un_periodo(periodo: datos::Periodo) -> Periodo {
    Periodo {
        desde: periodo.desde,
        ventas: periodo.ventas,
        vendido: centimos(periodo.vendido),
        fiado: centimos(periodo.fiado),
        efectivo: centimos(periodo.efectivo),
        de_pagos: centimos(periodo.de_pagos),
        devuelto: centimos(periodo.devuelto),
        mas_vendidos: periodo
            .mas_vendidos
            .into_iter()
            .map(|mas| MasVendido {
                producto_id: mas.producto,
                nombre: mas.nombre,
                unidades: mas.unidades,
                gramos: mas.gramos,
                importe: centimos(mas.importe),
            })
            .collect(),
    }
}

fn el_resumen(resumen: datos::Resumen) -> Resumen {
    Resumen {
        hoy: resumen.hoy,
        de_hoy: un_periodo(resumen.de_hoy),
        de_7_dias: un_periodo(resumen.de_7_dias),
        del_mes: un_periodo(resumen.del_mes),
        dias: resumen
            .dias
            .into_iter()
            .map(|dia| DiaVendido {
                dia: dia.dia,
                vendido: centimos(dia.vendido),
            })
            .collect(),
    }
}

/// Los gastos van al lado de la ganancia, sin restarlos (S7).
fn una_ganancia(ganancia: datos::Ganancia, gastos: Dinero) -> Ganancia {
    Ganancia {
        ganancia: ganancia.ganancia.map(|g| Saldo(g.en_centimos())),
        sin_costo: centimos(ganancia.sin_costo),
        gastos: centimos(gastos),
    }
}

impl Estado {
    /// Corre `tarea`, un resumen o una lista de un mes de esa bodega, cuando le toque: pasan de uno en uno, y así no ocupan
    /// las conexiones que otra bodega necesita. Ya con el turno, y antes de leer, se vuelve a mirar
    /// quién pide, en el mismo plazo que la lectura.
    pub(crate) async fn en_fila_de_resumen<T>(
        &self,
        sesion: &Sesion,
        del_dueno: bool,
        tarea: impl Future<Output = Result<T, datos::Error>>,
    ) -> Result<T, Fallo> {
        let bodega = sesion.quien.bodega;
        let fila = self.filas.de_resumen(bodega, limite_de_espera()).await?;
        let en_su_turno = async {
            a_tiempo(async {
                match sesion.ya_no_puede(self, del_dueno).await? {
                    Some(fallo) => Ok(Err(fallo)),
                    None => tarea.await.map(Ok),
                }
            })
            .await
            .and_then(|leido| leido)
        };
        con_filas(std::slice::from_ref(&fila), en_su_turno).await
    }
}

/// Lo vendido hoy, en 7 días y en el mes. No lleva ganancias ni costos.
#[utoipa::path(
    get,
    path = "/v1/resumen",
    operation_id = "ver_resumen",
    tag = "resumen",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "El resumen", body = Resumen),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(State(estado): State<Estado>, sesion: Sesion) -> Result<Json<Resumen>, Fallo> {
    let bodega = sesion.quien.bodega;
    let resumen = estado
        .en_fila_de_resumen(&sesion, false, async {
            let mut lectura = estado.base.leer(bodega).await?;
            let hoy = lectura.hoy().await?;
            lectura.resumen(hoy).await
        })
        .await?;
    Ok(Json(el_resumen(resumen)))
}

/// El resumen con la ganancia. Solo el dueño.
#[utoipa::path(
    get,
    path = "/v1/dueno/resumen",
    operation_id = "ver_resumen_dueno",
    tag = "dueno",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "El resumen y las ganancias, del mismo instante", body = ResumenDueno),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver_como_dueno(
    State(estado): State<Estado>,
    sesion: Sesion,
    _dueno: Dueno,
) -> Result<Json<ResumenDueno>, Fallo> {
    let bodega = sesion.quien.bodega;
    let (resumen, ganancias, gastado) = estado
        .en_fila_de_resumen(&sesion, true, async {
            let mut lectura = estado.base.leer(bodega).await?;
            let hoy = lectura.hoy().await?;
            Ok((
                lectura.resumen(hoy).await?,
                lectura.ganancias(hoy).await?,
                lectura.gastado(hoy).await?,
            ))
        })
        .await?;
    Ok(Json(ResumenDueno {
        resumen: el_resumen(resumen),
        de_hoy: una_ganancia(ganancias.de_hoy, gastado.de_hoy),
        de_7_dias: una_ganancia(ganancias.de_7_dias, gastado.de_7_dias),
        del_mes: una_ganancia(ganancias.del_mes, gastado.del_mes),
    }))
}
