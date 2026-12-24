//! Las ventas ya hechas: la lista de un día, una con sus líneas, y anular (spec 009, ADR 0007).

use dominio::Dinero;
use dominio::dia::Dia;
use dominio::ventas::{Cuenta, Medio};
use uuid::Uuid;

use crate::ventas::LineaGuardada;
use crate::{Escritura, Lectura, LineaVendida, Pago, Producto, Quien};

/// Cuántas ventas lleva cada respuesta de [`Lectura::ventas_del_dia`].
pub const VENTAS_POR_PAGINA: i64 = 50;

/// Las ventas de un día de Lima, de la más nueva a la más antigua.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelDia {
    /// Como «2026-12-22», igual que los otros tres.
    pub dia: String,
    pub hoy: String,
    /// El día con ventas más cercano hacia atrás y hacia adelante. Adelante, si no hay, es hoy.
    pub anterior: Option<String>,
    pub siguiente: Option<String>,
    /// Del día entero.
    pub suma: Suma,
    pub ventas: Vec<EnLista>,
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suma {
    /// Las que valen.
    pub ventas: i64,
    pub vendido: Dinero,
    pub anuladas: i64,
    pub anulado: Dinero,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnLista {
    pub id: Uuid,
    /// Milisegundos desde 1970.
    pub hora: i64,
    /// El nombre de la primera línea.
    pub primero: String,
    pub lineas: i64,
    pub medio: Medio,
    pub total: Dinero,
    pub anulada: bool,
}

/// Una venta con sus líneas. Aquí no van costos, marcas ni quién la hizo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hecha {
    pub id: Uuid,
    /// Milisegundos desde 1970.
    pub hora: i64,
    pub lineas: Vec<LineaHecha>,
    pub pago: Pago,
    pub cuenta: Cuenta,
    /// Cuándo se anuló.
    pub anulada: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineaHecha {
    pub nombre: String,
    pub vendida: LineaVendida,
    pub al_anular: AlAnular,
}

/// Qué pasa con el stock de la línea si se anula, o qué pasó (`valores.md`, «Qué vuelve»).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlAnular {
    Vuelve,
    /// Vuelve, y alguien contó el producto entre la venta y la anulación.
    VuelveYSeConto,
    NoVuelve,
}

/// Qué pasó al anular. Solo con `Nueva` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Anulada {
    /// La venta y sus productos, como quedaron.
    Nueva(Hecha, Vec<Producto>),
    /// La misma persona la anuló antes desde el mismo celular.
    Repetida(Hecha, Vec<Producto>),
    /// La anuló otra persona u otro celular.
    PorOtro,
    NoExiste,
}

impl Lectura {
    /// Las ventas de `dia`, o las de hoy. Con `despues_de`, las que siguen a esa venta.
    ///
    /// `None` si la bodega no tiene la venta `despues_de`.
    pub async fn ventas_del_dia(
        &mut self,
        dia: Option<Dia>,
        despues_de: Option<Uuid>,
    ) -> Result<Option<DelDia>, sqlx::Error> {
        // «Hoy» va aparte: calculado dentro de las consultas de abajo, la base no usa el índice y
        // lee la bodega entera.
        let ahora = sqlx::query!(
            r#"SELECT to_char(now() AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "hoy!",
                      $2::uuid IS NULL
                      OR EXISTS (SELECT FROM ventas WHERE bodega_id = $1 AND id = $2) AS "sigue!""#,
            self.bodega,
            despues_de
        )
        .fetch_one(&mut *self.tx)
        .await?;
        if !ahora.sigue {
            return Ok(None);
        }
        let hoy = ahora.hoy;
        let dia = dia.map_or_else(
            || hoy.clone(),
            |Dia { anio, mes, dia }| format!("{anio:04}-{mes:02}-{dia:02}"),
        );
        let vecinos = sqlx::query!(
            "SELECT (SELECT to_char(max(dia), 'YYYY-MM-DD') FROM ventas
                      WHERE bodega_id = $1 AND dia < $2::text::date) AS anterior,
                    (SELECT to_char(min(dia), 'YYYY-MM-DD') FROM ventas
                      WHERE bodega_id = $1 AND dia > $2::text::date) AS siguiente",
            self.bodega,
            dia
        )
        .fetch_one(&mut *self.tx)
        .await?;
        let suma = sqlx::query!(
            r#"SELECT count(*) FILTER (WHERE a.venta_id IS NULL) AS "ventas!",
                      coalesce(sum(v.total) FILTER (WHERE a.venta_id IS NULL), 0)::bigint
                          AS "vendido!",
                      count(a.venta_id) AS "anuladas!",
                      coalesce(sum(v.total) FILTER (WHERE a.venta_id IS NOT NULL), 0)::bigint
                          AS "anulado!"
                 FROM ventas v
                 LEFT JOIN anulaciones a ON a.bodega_id = v.bodega_id AND a.venta_id = v.id
                WHERE v.bodega_id = $1 AND v.dia = $2::text::date"#,
            self.bodega,
            dia
        )
        .fetch_one(&mut *self.tx)
        .await?;
        // Una de más, para saber si falta otra página.
        let mut filas = sqlx::query!(
            r#"SELECT v.id, floor(extract(epoch FROM v.hora) * 1000)::bigint AS "hora!",
                      v.medio, v.paga_con, v.cliente_id, v.total, a.venta_id IS NOT NULL AS "anulada!",
                      l.nombre AS primero,
                      (SELECT count(*) FROM venta_lineas
                        WHERE bodega_id = $1 AND venta_id = v.id) AS "lineas!"
                 FROM (SELECT id, hora, medio, paga_con, cliente_id, total FROM ventas
                        WHERE bodega_id = $1 AND dia = $2::text::date
                          AND ($3::uuid IS NULL
                               OR (hora, id) < (SELECT hora, id FROM ventas
                                                 WHERE bodega_id = $1 AND id = $3))
                        ORDER BY hora DESC, id DESC LIMIT $4) AS v
                 JOIN venta_lineas l ON l.bodega_id = $1 AND l.venta_id = v.id AND l.numero = 1
                 LEFT JOIN anulaciones a ON a.bodega_id = $1 AND a.venta_id = v.id
                ORDER BY v.hora DESC, v.id DESC"#,
            self.bodega,
            dia,
            despues_de,
            VENTAS_POR_PAGINA + 1
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let hay_mas = i64::try_from(filas.len()).is_ok_and(|van| van > VENTAS_POR_PAGINA);
        if hay_mas {
            filas.pop();
        }
        let ventas = filas
            .into_iter()
            .map(|fila| {
                Some(EnLista {
                    id: fila.id,
                    hora: fila.hora,
                    primero: fila.primero,
                    lineas: fila.lineas,
                    medio: Pago::leer(&fila.medio, fila.paga_con, fila.cliente_id)?.medio(),
                    total: Dinero::centimos(fila.total),
                    anulada: fila.anulada,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(sqlx::Error::RowNotFound)?;
        Ok(Some(DelDia {
            anterior: vecinos.anterior,
            // Escritos así, un día va antes que otro si su texto va antes.
            siguiente: vecinos
                .siguiente
                .or_else(|| (dia < hoy).then(|| hoy.clone())),
            suma: Suma {
                ventas: suma.ventas,
                vendido: Dinero::centimos(suma.vendido),
                anuladas: suma.anuladas,
                anulado: Dinero::centimos(suma.anulado),
            },
            ventas,
            hay_mas,
            dia,
            hoy,
        }))
    }

    /// Una venta con sus líneas, o `None` si la bodega no la tiene.
    pub async fn venta(&mut self, id: Uuid) -> Result<Option<Hecha>, sqlx::Error> {
        let Some(venta) = sqlx::query!(
            r#"SELECT floor(extract(epoch FROM v.hora) * 1000)::bigint AS "hora!",
                      v.medio, v.paga_con, v.cliente_id, v.monto_exacto, v.redondeo, v.total,
                      floor(extract(epoch FROM a.en) * 1000)::bigint AS anulada
                 FROM ventas v
                 LEFT JOIN anulaciones a ON a.bodega_id = v.bodega_id AND a.venta_id = v.id
                WHERE v.bodega_id = $1 AND v.id = $2"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await?
        else {
            return Ok(None);
        };
        Ok(Some(Hecha {
            id,
            hora: venta.hora,
            lineas: self.lineas_hechas(id).await?,
            pago: Pago::leer(&venta.medio, venta.paga_con, venta.cliente_id)
                .ok_or(sqlx::Error::RowNotFound)?,
            cuenta: Cuenta {
                monto_exacto: Dinero::centimos(venta.monto_exacto),
                redondeo: Dinero::centimos(venta.redondeo),
                total: Dinero::centimos(venta.total),
            },
            anulada: venta.anulada,
        }))
    }

    /// Si la venta ya está anulada, `vuelve` es lo que pasó, y solo cuentan los conteos de antes de
    /// anular. Se compara la versión y no la hora: una venta atrasada que entró después de un conteo
    /// ya se restó de lo contado.
    async fn lineas_hechas(&mut self, venta: Uuid) -> Result<Vec<LineaHecha>, sqlx::Error> {
        let filas = sqlx::query!(
            r#"SELECT l.nombre, l.modo, l.producto_id, l.cantidad, l.precio, l.importe,
                      CASE WHEN a.venta_id IS NULL
                           THEN l.movimiento_id IS NOT NULL
                                AND (p.se_vende_por = 'unidad') = (l.modo = 'unidad')
                           ELSE d.id IS NOT NULL END AS "vuelve!",
                      EXISTS (SELECT FROM movimientos_stock m
                               WHERE m.bodega_id = l.bodega_id AND m.producto_id = l.producto_id
                                 AND m.version > v.version
                                 AND (a.version IS NULL OR m.version < a.version)
                                 AND m.motivo NOT IN ('al_recibir', 'cambio_de_forma'))
                          AS "se_conto!"
                 FROM ventas v
                 JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                 LEFT JOIN anulaciones a ON a.bodega_id = v.bodega_id AND a.venta_id = v.id
                 LEFT JOIN productos p ON p.bodega_id = l.bodega_id AND p.id = l.producto_id
                 LEFT JOIN movimientos_stock d
                      ON d.bodega_id = l.bodega_id AND d.anula = l.movimiento_id
                WHERE v.bodega_id = $1 AND v.id = $2 ORDER BY l.numero"#,
            self.bodega,
            venta
        )
        .fetch_all(&mut *self.tx)
        .await?;
        Ok(filas
            .into_iter()
            .map(|fila| LineaHecha {
                nombre: fila.nombre,
                vendida: LineaVendida::from(LineaGuardada {
                    modo: fila.modo,
                    producto_id: fila.producto_id,
                    cantidad: fila.cantidad,
                    precio: fila.precio,
                    importe: fila.importe,
                }),
                al_anular: match (fila.vuelve, fila.se_conto) {
                    (false, _) => AlAnular::NoVuelve,
                    (true, false) => AlAnular::Vuelve,
                    (true, true) => AlAnular::VuelveYSeConto,
                },
            })
            .collect())
    }

    /// La venta y sus productos como están ahora, una vez cada uno.
    async fn venta_y_productos(&mut self, id: Uuid) -> Result<(Hecha, Vec<Producto>), sqlx::Error> {
        let hecha = self.venta(id).await?.ok_or(sqlx::Error::RowNotFound)?;
        let vendidos = hecha.lineas.iter().filter_map(|linea| linea.vendida.de);
        let ids: Vec<Uuid> = vendidos.map(|de| de.id).collect();
        let productos = self.productos_de(&ids).await?;
        Ok((hecha, productos))
    }
}

impl Escritura {
    /// Deja la venta sin efecto y devuelve al stock lo que movió (`valores.md`, «Al anular»). Si se
    /// fió, la resta de la deuda.
    /// `hora` es la del celular, en milisegundos desde 1970.
    pub async fn anular(
        &mut self,
        quien: Quien,
        venta: Uuid,
        hora: i64,
    ) -> Result<Anulada, sqlx::Error> {
        let Some(antes) = sqlx::query!(
            r#"SELECT m.id AS "fiado?", a.usuario_id = $3 AND a.dispositivo = $4 AS por_el_mismo
                 FROM ventas v
                 LEFT JOIN movimientos_cuenta m ON m.bodega_id = v.bodega_id AND m.venta_id = v.id
                 LEFT JOIN anulaciones a ON a.bodega_id = v.bodega_id AND a.venta_id = v.id
                WHERE v.bodega_id = $1 AND v.id = $2"#,
            self.0.bodega,
            venta,
            quien.usuario,
            quien.dispositivo
        )
        .fetch_optional(&mut *self.0.tx)
        .await?
        else {
            return Ok(Anulada::NoExiste);
        };
        match antes.por_el_mismo {
            Some(true) => {
                let (hecha, productos) = self.0.venta_y_productos(venta).await?;
                return Ok(Anulada::Repetida(hecha, productos));
            }
            Some(false) => return Ok(Anulada::PorOtro),
            None => {}
        }
        // La anulación y sus filas del libro, en una sola orden. Vuelve lo que movió cada línea, si
        // su producto se cuenta hoy de la misma forma.
        sqlx::query!(
            "WITH anulada AS (
                 INSERT INTO anulaciones
                     (bodega_id, venta_id, usuario_id, dispositivo, hora_celular, version)
                 SELECT $1, $2, $3, $4,
                        timestamptz 'epoch' + $5::bigint * interval '1 millisecond', version
                   FROM bodegas WHERE id = $1
                 RETURNING version
             )
             INSERT INTO movimientos_stock
                 (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id, anula)
             SELECT $1, m.producto_id, 'anulacion', m.por_kilo, -m.cambio, a.version, $3, m.id
               FROM anulada a, venta_lineas l
               JOIN movimientos_stock m
                    ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
               JOIN productos p ON p.bodega_id = m.bodega_id AND p.id = m.producto_id
              WHERE l.bodega_id = $1 AND l.venta_id = $2
                AND (p.se_vende_por = 'kilo') = m.por_kilo",
            self.0.bodega,
            venta,
            quien.usuario,
            quien.dispositivo,
            hora
        )
        .execute(&mut *self.0.tx)
        .await?;
        if let Some(fiado) = antes.fiado {
            self.devolver(quien, fiado).await?;
        }
        // El stock lo movió la base: se lee como quedó.
        let (hecha, productos) = self.0.venta_y_productos(venta).await?;
        Ok(Anulada::Nueva(hecha, productos))
    }
}
