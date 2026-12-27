//! Lo vendido, lo recibido y lo ganado en tres periodos que terminan hoy (spec 015, RF-043). Se suma
//! cada vez: una venta que llega días después, o que se anula, cambia días ya pasados.

use dominio::Dinero;
use dominio::dia::Dia;
use uuid::Uuid;

use crate::Lectura;

/// Aquí no van ganancias ni nada que diga si falta un costo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumen {
    /// Como «2026-12-22», igual que todos los días de aquí.
    pub hoy: String,
    pub de_hoy: Periodo,
    pub de_7_dias: Periodo,
    pub del_mes: Periodo,
    /// Siete, del más antiguo a hoy.
    pub dias: Vec<DiaVendido>,
}

/// Lo que vale entre `desde` y hoy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Periodo {
    pub desde: String,
    pub ventas: i64,
    pub vendido: Dinero,
    /// La parte de `vendido` que se fió.
    pub fiado: Dinero,
    /// De ventas y de pagos de fiados.
    pub efectivo: Dinero,
    /// La parte de `efectivo` que son pagos.
    pub de_pagos: Dinero,
    /// Lo cobrado en efectivo antes de `desde` y anulado desde entonces. No se resta de `efectivo`.
    pub devuelto: Dinero,
    /// Tres como máximo, de mayor a menor importe.
    pub mas_vendidos: Vec<MasVendido>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasVendido {
    pub producto: Uuid,
    /// El de ahora.
    pub nombre: String,
    pub unidades: i64,
    pub gramos: i64,
    /// Antes del redondeo de cada venta.
    pub importe: Dinero,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiaVendido {
    pub dia: String,
    pub vendido: Dinero,
}

/// Las de los mismos periodos. Solo las ve el dueño.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ganancias {
    pub de_hoy: Ganancia,
    pub de_7_dias: Ganancia,
    pub del_mes: Ganancia,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ganancia {
    /// Bajo cero, se perdió. `None`: hubo ventas y ninguna línea tenía costo.
    pub ganancia: Option<Dinero>,
    /// Lo que suman las líneas sin costo.
    pub sin_costo: Dinero,
}

/// Lo gastado en esos mismos periodos, sin lo quitado. No se resta de la ganancia (S7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gastado {
    pub de_hoy: Dinero,
    pub de_7_dias: Dinero,
    pub del_mes: Dinero,
}

impl Lectura {
    /// El día de ahora en Lima, según la base.
    pub async fn hoy(&mut self) -> Result<Dia, sqlx::Error> {
        let hoy = sqlx::query_scalar!(
            r#"SELECT to_char(now() AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "hoy!""#
        )
        .fetch_one(&mut *self.tx)
        .await?;
        Dia::leer(&hoy).ok_or(sqlx::Error::RowNotFound)
    }

    /// Lo vendido y lo recibido en los periodos que terminan en `hoy` (`valores.md`, «Qué cuenta,
    /// dónde y en qué día»). Lo de después de `hoy` no cuenta.
    pub async fn resumen(&mut self, hoy: Dia) -> Result<Resumen, sqlx::Error> {
        let dias = self.dias_de(hoy).await?;
        let ventas = sqlx::query!(
            r#"SELECT to_char(v.dia, 'YYYY-MM-DD') AS "dia!", count(*) AS "ventas!",
                      sum(v.total)::bigint AS "vendido!",
                      coalesce(sum(v.total) FILTER (WHERE v.medio = 'fiado'), 0)::bigint AS "fiado!",
                      coalesce(sum(v.total) FILTER (WHERE v.medio = 'efectivo'), 0)::bigint
                          AS "efectivo!"
                 FROM ventas v
                WHERE v.bodega_id = $1 AND v.dia BETWEEN $2::text::date AND $3::text::date
                  AND NOT EXISTS (SELECT FROM anulaciones a
                                   WHERE a.bodega_id = $1 AND a.venta_id = v.id)
                GROUP BY v.dia"#,
            self.bodega,
            dias.primero(),
            dias.hoy
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let pagos = self.cobros(&dias).await?;
        // Lo cobrado en billetes y deshecho después, por el día de cada cosa.
        let anuladas = sqlx::query!(
            r#"SELECT to_char(v.dia, 'YYYY-MM-DD') AS "vendida!",
                      to_char(a.en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "anulada!",
                      sum(v.total)::bigint AS "total!"
                 FROM anulaciones a
                 JOIN ventas v ON v.bodega_id = a.bodega_id AND v.id = a.venta_id
                WHERE a.bodega_id = $1 AND v.bodega_id = $1 AND v.medio = 'efectivo'
                  AND a.en >= $2::text::date::timestamp AT TIME ZONE 'America/Lima'
                  AND a.en < ($3::text::date + 1)::timestamp AT TIME ZONE 'America/Lima'
                GROUP BY 1, 2"#,
            self.bodega,
            dias.primero(),
            dias.hoy
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let desdes = dias.desdes();
        // De la misma pasada por las líneas salen los tres periodos.
        let productos = sqlx::query!(
            r#"WITH por_dia AS (
                   SELECT v.dia, l.producto_id,
                          sum(l.cantidad) FILTER (WHERE l.modo = 'unidad') AS unidades,
                          sum(l.cantidad) FILTER (WHERE l.modo <> 'unidad') AS gramos,
                          sum(l.importe) AS importe
                     FROM ventas v
                     JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                    WHERE v.bodega_id = $1 AND l.bodega_id = $1
                      AND v.dia BETWEEN $2::text::date AND $3::text::date
                      AND l.producto_id IS NOT NULL
                      AND NOT EXISTS (SELECT FROM anulaciones a
                                       WHERE a.bodega_id = $1 AND a.venta_id = v.id)
                    GROUP BY v.dia, l.producto_id
               ), por_periodo AS (
                   SELECT q.periodo, d.producto_id, sum(d.unidades) AS unidades,
                          sum(d.gramos) AS gramos, sum(d.importe) AS importe
                     FROM (VALUES (0, $4::text::date), (1, $5::text::date), (2, $6::text::date))
                              AS q (periodo, desde)
                     JOIN por_dia d ON d.dia >= q.desde
                    GROUP BY q.periodo, d.producto_id
               ), en_orden AS (
                   SELECT s.*, p.nombre,
                          row_number() OVER (PARTITION BY s.periodo
                              ORDER BY s.importe DESC, p.nombre COLLATE "C", s.producto_id) AS lugar
                     FROM por_periodo s
                     JOIN productos p ON p.bodega_id = $1 AND p.id = s.producto_id
               )
               SELECT periodo AS "periodo!", producto_id AS "producto!", nombre AS "nombre!",
                      coalesce(unidades, 0)::bigint AS "unidades!",
                      coalesce(gramos, 0)::bigint AS "gramos!", importe::bigint AS "importe!"
                 FROM en_orden WHERE lugar <= 3 ORDER BY periodo, lugar"#,
            self.bodega,
            dias.primero(),
            dias.hoy,
            desdes[0],
            desdes[1],
            desdes[2]
        )
        .fetch_all(&mut *self.tx)
        .await?;

        let periodo = |numero: i32, desde: &str| {
            let (mut van, mut vendido, mut fiado, mut efectivo) = (0, 0, 0, 0);
            for dia in ventas.iter().filter(|fila| fila.dia.as_str() >= desde) {
                van += dia.ventas;
                vendido += dia.vendido;
                fiado += dia.fiado;
                efectivo += dia.efectivo;
            }
            let de_pagos: i64 = pagos
                .iter()
                .filter(|fila| fila.dia.as_str() >= desde)
                .map(|fila| fila.en_efectivo)
                .sum();
            let devuelto = anuladas
                .iter()
                .filter(|fila| fila.vendida.as_str() < desde && fila.anulada.as_str() >= desde)
                .map(|fila| fila.total)
                .sum();
            Periodo {
                desde: desde.to_owned(),
                ventas: van,
                vendido: Dinero::centimos(vendido),
                fiado: Dinero::centimos(fiado),
                efectivo: Dinero::centimos(efectivo + de_pagos),
                de_pagos: Dinero::centimos(de_pagos),
                devuelto: Dinero::centimos(devuelto),
                mas_vendidos: productos
                    .iter()
                    .filter(|fila| fila.periodo == numero)
                    .map(|fila| MasVendido {
                        producto: fila.producto,
                        nombre: fila.nombre.clone(),
                        unidades: fila.unidades,
                        gramos: fila.gramos,
                        importe: Dinero::centimos(fila.importe),
                    })
                    .collect(),
            }
        };
        Ok(Resumen {
            de_hoy: periodo(0, desdes[0]),
            de_7_dias: periodo(1, desdes[1]),
            del_mes: periodo(2, desdes[2]),
            dias: dias
                .semana
                .iter()
                .map(|dia| DiaVendido {
                    dia: dia.clone(),
                    vendido: Dinero::centimos(
                        ventas
                            .iter()
                            .find(|fila| fila.dia == *dia)
                            .map_or(0, |fila| fila.vendido),
                    ),
                })
                .collect(),
            hoy: dias.hoy,
        })
    }

    /// Lo ganado en esos mismos periodos (`valores.md`, «La ganancia»). Solo la llama la ruta del
    /// dueño.
    pub async fn ganancias(&mut self, hoy: Dia) -> Result<Ganancias, sqlx::Error> {
        let dias = self.dias_de(hoy).await?;
        // Primero por venta, para restar su redondeo una sola vez y solo si algo tenía costo.
        let ventas = sqlx::query!(
            r#"SELECT to_char(dia, 'YYYY-MM-DD') AS "dia!",
                      coalesce(sum(ganado - redondeo) FILTER (WHERE con_costo), 0)::bigint
                          AS "ganado!",
                      bool_or(con_costo) AS "se_sabe!",
                      coalesce(sum(sin_costo), 0)::bigint AS "sin_costo!"
                 FROM (SELECT v.dia, v.redondeo, count(l.costo) > 0 AS con_costo,
                              sum(l.importe - l.costo) AS ganado,
                              sum(l.importe) FILTER (WHERE l.costo IS NULL) AS sin_costo
                         FROM ventas v
                         JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                        WHERE v.bodega_id = $1 AND l.bodega_id = $1
                          AND v.dia BETWEEN $2::text::date AND $3::text::date
                          AND NOT EXISTS (SELECT FROM anulaciones a
                                           WHERE a.bodega_id = $1 AND a.venta_id = v.id)
                        GROUP BY v.bodega_id, v.id) AS por_venta
                GROUP BY dia"#,
            self.bodega,
            dias.primero(),
            dias.hoy
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let cobros = self.cobros(&dias).await?;
        let ganancia = |desde: &str| {
            let (mut ganado, mut sin_costo) = (0, 0);
            let (mut hubo_ventas, mut se_sabe) = (false, false);
            for dia in ventas.iter().filter(|fila| fila.dia.as_str() >= desde) {
                hubo_ventas = true;
                se_sabe |= dia.se_sabe;
                ganado += dia.ganado;
                sin_costo += dia.sin_costo;
            }
            for dia in cobros.iter().filter(|fila| fila.dia.as_str() >= desde) {
                ganado -= dia.redondeo;
            }
            Ganancia {
                ganancia: (se_sabe || !hubo_ventas).then_some(Dinero::centimos(ganado)),
                sin_costo: Dinero::centimos(sin_costo),
            }
        };
        let [de_hoy, de_7_dias, del_mes] = dias.desdes().map(ganancia);
        Ok(Ganancias {
            de_hoy,
            de_7_dias,
            del_mes,
        })
    }

    /// Lo gastado en esos mismos periodos, por la fecha de cada gasto (spec 016, `valores.md`, «En el
    /// resumen»). Va en su propia suma: unida a las ventas, contaría un gasto una vez por venta. Solo la
    /// llama la ruta del dueño.
    pub async fn gastado(&mut self, hoy: Dia) -> Result<Gastado, sqlx::Error> {
        let dias = self.dias_de(hoy).await?;
        let desdes = dias.desdes();
        let suma = sqlx::query!(
            r#"SELECT coalesce(sum(monto) FILTER (WHERE fecha >= $4::text::date), 0)::bigint
                          AS "de_hoy!",
                      coalesce(sum(monto) FILTER (WHERE fecha >= $5::text::date), 0)::bigint
                          AS "de_7_dias!",
                      coalesce(sum(monto) FILTER (WHERE fecha >= $6::text::date), 0)::bigint
                          AS "del_mes!"
                 FROM gastos
                WHERE bodega_id = $1 AND quitado_en IS NULL
                  AND fecha BETWEEN $2::text::date AND $3::text::date"#,
            self.bodega,
            dias.primero(),
            dias.hoy,
            desdes[0],
            desdes[1],
            desdes[2]
        )
        .fetch_one(&mut *self.tx)
        .await?;
        Ok(Gastado {
            de_hoy: Dinero::centimos(suma.de_hoy),
            de_7_dias: Dinero::centimos(suma.de_7_dias),
            del_mes: Dinero::centimos(suma.del_mes),
        })
    }

    async fn dias_de(&mut self, Dia { anio, mes, dia }: Dia) -> Result<Dias, sqlx::Error> {
        let hoy = format!("{anio:04}-{mes:02}-{dia:02}");
        let filas = sqlx::query!(
            r#"SELECT to_char($1::text::date - atras, 'YYYY-MM-DD') AS "dia!",
                      to_char(date_trunc('month', $1::text::date::timestamp), 'YYYY-MM-DD')
                          AS "mes!"
                 FROM generate_series(0, 6) AS atras
                ORDER BY atras DESC"#,
            hoy
        )
        .fetch_all(&mut *self.tx)
        .await?;
        Ok(Dias {
            mes: filas.first().ok_or(sqlx::Error::RowNotFound)?.mes.clone(),
            semana: filas.into_iter().map(|fila| fila.dia).collect(),
            hoy,
        })
    }

    /// Por día, lo que entró en efectivo por pagos y lo que se perdonó al redondearlos. Un redondeo
    /// puede quitarse sin que se anule su pago: cada fila dice si vale.
    async fn cobros(&mut self, dias: &Dias) -> Result<Vec<Cobro>, sqlx::Error> {
        sqlx::query_as!(
            Cobro,
            r#"SELECT to_char(m.hora AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "dia!",
                      coalesce(-sum(m.cambio) FILTER (WHERE m.medio = 'efectivo'), 0)::bigint
                          AS "en_efectivo!",
                      coalesce(-sum(m.cambio) FILTER (WHERE m.tipo = 'redondeo'), 0)::bigint
                          AS "redondeo!"
                 FROM movimientos_cuenta m
                WHERE m.bodega_id = $1 AND m.tipo IN ('pago', 'redondeo')
                  AND m.hora >= $2::text::date::timestamp AT TIME ZONE 'America/Lima'
                  AND m.hora < ($3::text::date + 1)::timestamp AT TIME ZONE 'America/Lima'
                  AND NOT EXISTS (SELECT FROM movimientos_cuenta a
                                   WHERE a.bodega_id = $1 AND a.anula = m.id)
                GROUP BY 1"#,
            self.bodega,
            dias.primero(),
            dias.hoy
        )
        .fetch_all(&mut *self.tx)
        .await
    }
}

/// Los días de los que se habla, escritos como «2026-12-22»: así, uno va antes que otro si su texto va
/// antes.
struct Dias {
    hoy: String,
    /// Los últimos siete, del más antiguo a hoy.
    semana: Vec<String>,
    /// El día 1 de este mes.
    mes: String,
}

impl Dias {
    /// Desde cuándo van hoy, 7 días y el mes.
    fn desdes(&self) -> [&str; 3] {
        let siete = self.semana.first().unwrap_or(&self.hoy);
        [&self.hoy, siete, &self.mes]
    }

    /// El día más antiguo que entra en algún periodo.
    fn primero(&self) -> &str {
        let [_, siete, mes] = self.desdes();
        siete.min(mes)
    }
}

struct Cobro {
    dia: String,
    en_efectivo: i64,
    redondeo: i64,
}
