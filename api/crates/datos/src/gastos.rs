//! Los gastos de la bodega, y lo que compró, mes por mes (spec 016, RF-044). Un gasto no toca ventas,
//! stock, deudas ni ganancia (S7).

use std::fmt;

use dominio::Dinero;
use dominio::dia::{Dia, Mes};
use dominio::gasto::{Concepto, fecha_de_gasto_vale};
use uuid::Uuid;

use crate::{Escritura, Lectura, Quien};

/// Cuántas filas lleva cada respuesta de [`Lectura::gastos_del_mes`] y [`Lectura::compras_del_mes`].
pub const DEL_MES_POR_PAGINA: i64 = 50;

/// Lo que el dueño escribió.
#[derive(Clone, Copy)]
pub struct GastoNuevo<'a> {
    /// Lo crea el celular: repetirlo no anota otro.
    pub id: Uuid,
    pub concepto: &'a Concepto,
    pub monto: Dinero,
    pub fecha: Dia,
}

/// Un gasto como está guardado.
#[derive(Clone, PartialEq, Eq)]
pub struct Gasto {
    pub id: Uuid,
    pub concepto: String,
    pub monto: Dinero,
    /// Como «2026-12-15», igual que todos los días de aquí.
    pub fecha: String,
}

// A mano: el concepto puede nombrar a alguien, y no debe llegar a un registro ni al mensaje de una
// prueba.
impl fmt::Debug for Gasto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gasto")
            .field("id", &self.id)
            .field("monto", &self.monto)
            .field("fecha", &self.fecha)
            .finish_non_exhaustive()
    }
}

/// Qué pasó al anotar. Solo con `Nuevo` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Anotado {
    Nuevo(Gasto),
    /// El mismo pedido otra vez. Si lo quitaron en medio, sigue quitado.
    Repetido(Gasto),
    /// Ese identificador ya es de un gasto con otros datos.
    YaGuardado,
    /// No va del día 1 del mes pasado a hoy.
    FechaInvalida,
}

/// Qué pasó al quitar. Solo con `Ahora` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Quitado {
    Ahora(Gasto),
    /// Ya estaba quitado: queda quién y cuándo lo hizo primero.
    Antes(Gasto),
    /// La bodega no lo tiene.
    NoExiste,
}

/// Los gastos de un mes, sin los quitados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GastosDelMes {
    /// Como «2026-12», igual que los dos vecinos.
    pub mes: String,
    pub hoy: String,
    /// El mes con gastos más cercano hacia atrás y hacia adelante. Adelante, si no hay, es el de hoy.
    pub anterior: Option<String>,
    pub siguiente: Option<String>,
    /// Del mes entero.
    pub suma: SumaDeGastos,
    /// Por `fecha`, luego por cuándo se anotó y luego por `id`, de mayor a menor.
    pub gastos: Vec<Gasto>,
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SumaDeGastos {
    pub gastos: i64,
    pub gastado: Dinero,
}

/// Una llegada, con lo que se pagó si se sabe.
#[derive(Clone, PartialEq, Eq)]
pub struct CompraHecha {
    pub id: Uuid,
    pub producto: Uuid,
    /// El de ahora.
    pub nombre: String,
    /// Como se contaba al llegar.
    pub por_kilo: bool,
    pub cantidad: i64,
    pub pagado: Option<Dinero>,
    pub proveedor: Option<String>,
    /// El de Lima en que se anotó.
    pub dia: String,
    /// El nombre del vendedor que la anotó. Vacío si fue el dueño.
    pub anoto: Option<String>,
}

// A mano, como en `Gasto`: `anoto` es el nombre de una persona, y el proveedor puede serlo.
impl fmt::Debug for CompraHecha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CompraHecha")
            .field("id", &self.id)
            .field("producto", &self.producto)
            .field("nombre", &self.nombre)
            .field("por_kilo", &self.por_kilo)
            .field("cantidad", &self.cantidad)
            .field("pagado", &self.pagado)
            .field("dia", &self.dia)
            .finish_non_exhaustive()
    }
}

/// Las llegadas de un mes, también las que anotó un vendedor, sin las anuladas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComprasDelMes {
    pub mes: String,
    pub hoy: String,
    pub anterior: Option<String>,
    pub siguiente: Option<String>,
    /// Del mes entero.
    pub suma: SumaDeCompras,
    /// Por su hora y luego por `id`, de mayor a menor.
    pub compras: Vec<CompraHecha>,
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SumaDeCompras {
    pub compras: i64,
    /// De las que dicen cuánto.
    pub pagado: Dinero,
    pub sin_monto: i64,
}

/// Como «2026-12».
fn escrito(Mes { anio, mes }: Mes) -> String {
    format!("{anio:04}-{mes:02}")
}

/// Como «2026-12-22».
pub(crate) fn escrito_el_dia(Dia { anio, mes, dia }: Dia) -> String {
    format!("{anio:04}-{mes:02}-{dia:02}")
}

/// Quita de `filas` la que se pidió de más, y dice si estaba: entonces falta otra página.
fn sobra_una<T>(filas: &mut Vec<T>) -> bool {
    let hay_mas = i64::try_from(filas.len()).is_ok_and(|van| van > DEL_MES_POR_PAGINA);
    if hay_mas {
        filas.pop();
    }
    hay_mas
}

/// El mes con algo más cercano hacia adelante; si no hay y `mes` es de antes del de `hoy`, ese.
fn el_siguiente(con_algo: Option<String>, mes: Mes, hoy: Dia) -> Option<String> {
    con_algo.or_else(|| (mes < Mes::de(hoy)).then(|| escrito(Mes::de(hoy))))
}

impl Lectura {
    /// Los gastos de `mes`, cuando hoy es `hoy`. Con `despues_de`, los que siguen a ese, aunque ya lo
    /// hayan quitado.
    ///
    /// `None` si la bodega no tiene el gasto `despues_de`.
    pub async fn gastos_del_mes(
        &mut self,
        hoy: Dia,
        mes: Mes,
        despues_de: Option<Uuid>,
    ) -> Result<Option<GastosDelMes>, sqlx::Error> {
        let sigue = sqlx::query_scalar!(
            r#"SELECT $2::uuid IS NULL
                      OR EXISTS (SELECT FROM gastos WHERE bodega_id = $1 AND id = $2) AS "sigue!""#,
            self.bodega,
            despues_de
        )
        .fetch_one(&mut *self.tx)
        .await?;
        if !sigue {
            return Ok(None);
        }
        let desde = format!("{}-01", escrito(mes));
        let vecinos = sqlx::query!(
            "SELECT (SELECT to_char(max(fecha), 'YYYY-MM') FROM gastos
                      WHERE bodega_id = $1 AND quitado_en IS NULL
                        AND fecha < $2::text::date) AS anterior,
                    (SELECT to_char(min(fecha), 'YYYY-MM') FROM gastos
                      WHERE bodega_id = $1 AND quitado_en IS NULL
                        AND fecha >= ($2::text::date + interval '1 month')::date) AS siguiente",
            self.bodega,
            desde
        )
        .fetch_one(&mut *self.tx)
        .await?;
        let suma = sqlx::query!(
            r#"SELECT count(*) AS "gastos!", coalesce(sum(monto), 0)::bigint AS "gastado!"
                 FROM gastos
                WHERE bodega_id = $1 AND quitado_en IS NULL AND fecha >= $2::text::date
                  AND fecha < ($2::text::date + interval '1 month')::date"#,
            self.bodega,
            desde
        )
        .fetch_one(&mut *self.tx)
        .await?;
        // Una de más, para saber si falta otra página.
        let mut filas = sqlx::query!(
            r#"SELECT id, concepto, monto, to_char(fecha, 'YYYY-MM-DD') AS "fecha!"
                 FROM gastos g
                WHERE g.bodega_id = $1 AND g.quitado_en IS NULL AND g.fecha >= $2::text::date
                  AND g.fecha < ($2::text::date + interval '1 month')::date
                  AND ($3::uuid IS NULL
                       OR (g.fecha, g.en, g.id) < (SELECT fecha, en, id FROM gastos
                                                    WHERE bodega_id = $1 AND id = $3))
                ORDER BY g.fecha DESC, g.en DESC, g.id DESC LIMIT $4"#,
            self.bodega,
            desde,
            despues_de,
            DEL_MES_POR_PAGINA + 1
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let hay_mas = sobra_una(&mut filas);
        Ok(Some(GastosDelMes {
            mes: escrito(mes),
            hoy: escrito_el_dia(hoy),
            anterior: vecinos.anterior,
            siguiente: el_siguiente(vecinos.siguiente, mes, hoy),
            suma: SumaDeGastos {
                gastos: suma.gastos,
                gastado: Dinero::centimos(suma.gastado),
            },
            gastos: filas
                .into_iter()
                .map(|fila| Gasto {
                    id: fila.id,
                    concepto: fila.concepto,
                    monto: Dinero::centimos(fila.monto),
                    fecha: fila.fecha,
                })
                .collect(),
            hay_mas,
        }))
    }

    /// Lo mismo con las compras. `None` si la bodega no tiene la llegada `despues_de`.
    pub async fn compras_del_mes(
        &mut self,
        hoy: Dia,
        mes: Mes,
        despues_de: Option<Uuid>,
    ) -> Result<Option<ComprasDelMes>, sqlx::Error> {
        let sigue = sqlx::query_scalar!(
            r#"SELECT $2::uuid IS NULL
                      OR EXISTS (SELECT FROM movimientos_stock
                                  WHERE bodega_id = $1 AND id = $2 AND tipo = 'llegada') AS "sigue!""#,
            self.bodega,
            despues_de
        )
        .fetch_one(&mut *self.tx)
        .await?;
        if !sigue {
            return Ok(None);
        }
        let desde = format!("{}-01", escrito(mes));
        // El mes es el de Lima: sus dos medianoches se comparan con la hora guardada.
        let vecinos = sqlx::query!(
            "SELECT (SELECT to_char(m.en AT TIME ZONE 'America/Lima', 'YYYY-MM')
                       FROM movimientos_stock m
                      WHERE m.bodega_id = $1 AND m.tipo = 'llegada'
                        AND m.en < $2::text::date::timestamp AT TIME ZONE 'America/Lima'
                        AND NOT EXISTS (SELECT FROM compras_anuladas a
                                         WHERE a.bodega_id = $1 AND a.id = m.id)
                      ORDER BY m.en DESC LIMIT 1) AS anterior,
                    (SELECT to_char(m.en AT TIME ZONE 'America/Lima', 'YYYY-MM')
                       FROM movimientos_stock m
                      WHERE m.bodega_id = $1 AND m.tipo = 'llegada'
                        AND m.en >= ($2::text::date + interval '1 month')
                                    AT TIME ZONE 'America/Lima'
                        AND NOT EXISTS (SELECT FROM compras_anuladas a
                                         WHERE a.bodega_id = $1 AND a.id = m.id)
                      ORDER BY m.en LIMIT 1) AS siguiente",
            self.bodega,
            desde
        )
        .fetch_one(&mut *self.tx)
        .await?;
        let suma = sqlx::query!(
            r#"SELECT count(*) AS "compras!", coalesce(sum(c.pagado), 0)::bigint AS "pagado!",
                      count(*) FILTER (WHERE c.pagado IS NULL) AS "sin_monto!"
                 FROM movimientos_stock m
                 LEFT JOIN compras c ON c.bodega_id = $1 AND c.id = m.id
                WHERE m.bodega_id = $1 AND m.tipo = 'llegada'
                  AND NOT EXISTS (SELECT FROM compras_anuladas a
                                   WHERE a.bodega_id = $1 AND a.id = m.id)
                  AND m.en >= $2::text::date::timestamp AT TIME ZONE 'America/Lima'
                  AND m.en < ($2::text::date + interval '1 month') AT TIME ZONE 'America/Lima'"#,
            self.bodega,
            desde
        )
        .fetch_one(&mut *self.tx)
        .await?;
        // Una de más, para saber si falta otra página. Los nombres se buscan después, solo para las de
        // la página: con filas viejas sin limpiar, buscarlos para todo el mes pasa del medio segundo.
        let mut filas = sqlx::query!(
            r#"SELECT v.id, v.producto_id, p.nombre, v.por_kilo, v.cambio,
                      v.pagado AS "pagado?", v.proveedor AS "proveedor?",
                      to_char(v.en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "dia!",
                      CASE WHEN u.rol = 'vendedor' THEN coalesce(u.nombre, 'Vendedor') END AS anoto
                 FROM (SELECT m.id, m.producto_id, m.por_kilo, m.cambio, m.en, m.usuario_id,
                              c.pagado, c.proveedor
                         FROM movimientos_stock m
                         LEFT JOIN compras c ON c.bodega_id = $1 AND c.id = m.id
                        WHERE m.bodega_id = $1 AND m.tipo = 'llegada'
                          AND NOT EXISTS (SELECT FROM compras_anuladas a
                                           WHERE a.bodega_id = $1 AND a.id = m.id)
                          AND m.en >= $2::text::date::timestamp AT TIME ZONE 'America/Lima'
                          AND m.en < ($2::text::date + interval '1 month') AT TIME ZONE 'America/Lima'
                          AND ($3::uuid IS NULL
                               OR (m.en, m.id) < (SELECT en, id FROM movimientos_stock
                                                   WHERE bodega_id = $1 AND id = $3))
                        ORDER BY m.en DESC, m.id DESC LIMIT $4) AS v
                 JOIN productos p ON p.bodega_id = $1 AND p.id = v.producto_id
                 JOIN usuarios u ON u.bodega_id = $1 AND u.id = v.usuario_id
                ORDER BY v.en DESC, v.id DESC"#,
            self.bodega,
            desde,
            despues_de,
            DEL_MES_POR_PAGINA + 1
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let hay_mas = sobra_una(&mut filas);
        Ok(Some(ComprasDelMes {
            mes: escrito(mes),
            hoy: escrito_el_dia(hoy),
            anterior: vecinos.anterior,
            siguiente: el_siguiente(vecinos.siguiente, mes, hoy),
            suma: SumaDeCompras {
                compras: suma.compras,
                pagado: Dinero::centimos(suma.pagado),
                sin_monto: suma.sin_monto,
            },
            compras: filas
                .into_iter()
                .map(|fila| CompraHecha {
                    id: fila.id,
                    producto: fila.producto_id,
                    nombre: fila.nombre,
                    por_kilo: fila.por_kilo,
                    cantidad: fila.cambio,
                    pagado: fila.pagado.map(Dinero::centimos),
                    proveedor: fila.proveedor,
                    dia: fila.dia,
                    anoto: fila.anoto,
                })
                .collect(),
            hay_mas,
        }))
    }

    /// La llegada `id` como sale en la lista, y si la anularon.
    pub(crate) async fn compra(
        &mut self,
        id: Uuid,
    ) -> Result<Option<(CompraHecha, bool)>, sqlx::Error> {
        let fila = sqlx::query!(
            r#"SELECT m.producto_id, p.nombre, m.por_kilo, m.cambio,
                      c.pagado AS "pagado?", c.proveedor AS "proveedor?",
                      to_char(m.en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "dia!",
                      CASE WHEN u.rol = 'vendedor' THEN coalesce(u.nombre, 'Vendedor') END AS anoto,
                      a.id IS NOT NULL AS "anulada!"
                 FROM movimientos_stock m
                 JOIN productos p ON p.bodega_id = m.bodega_id AND p.id = m.producto_id
                 JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id
                 LEFT JOIN compras c ON c.bodega_id = m.bodega_id AND c.id = m.id
                 LEFT JOIN compras_anuladas a ON a.bodega_id = m.bodega_id AND a.id = m.id
                WHERE m.bodega_id = $1 AND m.id = $2 AND m.tipo = 'llegada'"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        Ok(fila.map(|fila| {
            let compra = CompraHecha {
                id,
                producto: fila.producto_id,
                nombre: fila.nombre,
                por_kilo: fila.por_kilo,
                cantidad: fila.cambio,
                pagado: fila.pagado.map(Dinero::centimos),
                proveedor: fila.proveedor,
                dia: fila.dia,
                anoto: fila.anoto,
            };
            (compra, fila.anulada)
        }))
    }

    /// El gasto `id` como está guardado, y si lo quitaron.
    async fn gasto(&mut self, id: Uuid) -> Result<Option<(Gasto, bool)>, sqlx::Error> {
        let fila = sqlx::query!(
            r#"SELECT concepto, monto, to_char(fecha, 'YYYY-MM-DD') AS "fecha!",
                      quitado_en IS NOT NULL AS "quitado!"
                 FROM gastos WHERE bodega_id = $1 AND id = $2"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        Ok(fila.map(|fila| {
            let gasto = Gasto {
                id,
                concepto: fila.concepto,
                monto: Dinero::centimos(fila.monto),
                fecha: fila.fecha,
            };
            (gasto, fila.quitado)
        }))
    }
}

impl Escritura {
    /// El día de ahora en Lima, según la base.
    pub async fn hoy(&mut self) -> Result<Dia, sqlx::Error> {
        self.0.hoy().await
    }

    /// Anota el gasto. Lo primero que se cumpla de `valores.md`, «Anotar»: la fecha se mira al final.
    pub async fn anotar_gasto(
        &mut self,
        quien: Quien,
        hoy: Dia,
        gasto: GastoNuevo<'_>,
    ) -> Result<Anotado, sqlx::Error> {
        let pedido = Gasto {
            id: gasto.id,
            concepto: gasto.concepto.texto().to_owned(),
            monto: gasto.monto,
            fecha: escrito_el_dia(gasto.fecha),
        };
        if let Some((guardado, _)) = self.0.gasto(gasto.id).await? {
            return Ok(if guardado == pedido {
                Anotado::Repetido(guardado)
            } else {
                Anotado::YaGuardado
            });
        }
        if !fecha_de_gasto_vale(gasto.fecha, hoy) {
            return Ok(Anotado::FechaInvalida);
        }
        sqlx::query!(
            "INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id)
             VALUES ($1, $2, $3, $4, $5::text::date, $6)",
            self.0.bodega,
            pedido.id,
            pedido.concepto,
            pedido.monto.en_centimos(),
            pedido.fecha,
            quien.usuario
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(Anotado::Nuevo(pedido))
    }

    /// Deja el gasto sin efecto. La fila queda, con quién y cuándo.
    pub async fn quitar_gasto(&mut self, quien: Quien, id: Uuid) -> Result<Quitado, sqlx::Error> {
        let Some((gasto, quitado)) = self.0.gasto(id).await? else {
            return Ok(Quitado::NoExiste);
        };
        if quitado {
            return Ok(Quitado::Antes(gasto));
        }
        sqlx::query!(
            "UPDATE gastos SET quitado_en = now(), quitado_por = $3
              WHERE bodega_id = $1 AND id = $2",
            self.0.bodega,
            id,
            quien.usuario
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(Quitado::Ahora(gasto))
    }
}
