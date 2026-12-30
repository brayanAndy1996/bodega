//! Compras en las pruebas (spec 023): completar lo pagado, anular, lo que quedó y «Siempre cuadra».

use datos::{Base, Completada, CompraAnulada, Escritura, LoPagado, Producto, Quien};
use dominio::Costo;
use dominio::stock::Proveedor;
use sqlx::{AssertSqlSafe, PgConnection, Row};
use uuid::Uuid;

use super::Prueba;

pub async fn completar_en(
    escritura: &mut Escritura,
    quien: Quien,
    id: u128,
    pagado: i64,
    proveedor: Option<&str>,
) -> Result<Completada, datos::Error> {
    let proveedor = proveedor.map(|texto| Proveedor::leer(texto).unwrap());
    let lo_pagado = LoPagado {
        id: Uuid::from_u128(id),
        pagado: Costo::centimos(pagado),
        proveedor: proveedor.as_ref(),
    };
    escritura.completar_compra(quien, lo_pagado).await
}

/// Como el servidor: una escritura por pedido, que solo se confirma si completó algo.
pub async fn intentar_completar(
    base: &Base,
    quien: Quien,
    id: u128,
    pagado: i64,
    proveedor: Option<&str>,
) -> Result<Completada, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let sale = completar_en(&mut escritura, quien, id, pagado, proveedor).await?;
    if matches!(sale, Completada::Ahora(_)) {
        escritura.confirmar().await?;
    }
    Ok(sale)
}

pub async fn completar(
    base: &Base,
    quien: Quien,
    id: u128,
    pagado: i64,
    proveedor: Option<&str>,
) -> Completada {
    let sale = intentar_completar(base, quien, id, pagado, proveedor).await;
    sale.unwrap()
}

pub async fn intentar_anular_compra(
    base: &Base,
    quien: Quien,
    id: u128,
) -> Result<CompraAnulada, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let sale = escritura.anular_compra(quien, Uuid::from_u128(id)).await?;
    if matches!(sale, CompraAnulada::Ahora { .. }) {
        escritura.confirmar().await?;
    }
    Ok(sale)
}

pub async fn anular_compra(base: &Base, quien: Quien, id: u128) -> CompraAnulada {
    intentar_anular_compra(base, quien, id).await.unwrap()
}

/// El producto como quedó y si se restó. Falla si no se anuló ahora.
pub async fn compra_anulada(base: &Base, quien: Quien, id: u128) -> (Producto, bool) {
    match anular_compra(base, quien, id).await {
        CompraAnulada::Ahora { producto, resto } => (producto, resto),
        otro => panic!("no se anuló {id:x}: {otro:?}"),
    }
}

/// Si esa base ya tiene la 0021.
async fn hay_compras_anuladas(directa: &mut PgConnection) -> Result<bool, sqlx::Error> {
    let hay = "SELECT to_regclass('compras_anuladas') IS NOT NULL";
    Ok(sqlx::query(hay).fetch_one(directa).await?.get(0))
}

/// Lo que «Siempre cuadra» agrega con las compras anuladas, en todas las bodegas. La fila `anulacion` de una
/// llegada es de una compra anulada: entera, de esa versión y de quien la anuló. La hay si, y solo si, nadie
/// contó ese producto entre las dos y se vende como llegó. No se dice nada de la que no la tiene y cambió de
/// forma en medio. Lo anulado es una llegada, y un costo de una llegada es el suyo.
const DESCUADRES: &str = "
    WITH anuladas AS MATERIALIZED (
        SELECT a.bodega_id, a.id, a.version, a.usuario_id, m.tipo, m.producto_id, m.por_kilo, m.cambio,
               (p.se_vende_por = 'kilo') = m.por_kilo AS como_llego,
               (SELECT count(*) FROM movimientos_stock c
                 WHERE c.bodega_id = m.bodega_id AND c.producto_id = m.producto_id
                   AND c.version > m.version AND c.version < a.version AND c.tipo = 'correccion'
                   AND c.motivo NOT IN ('al_recibir', 'cambio_de_forma')) AS conteos,
               EXISTS (SELECT FROM movimientos_stock c
                        WHERE c.bodega_id = m.bodega_id AND c.producto_id = m.producto_id
                          AND c.version > m.version AND c.motivo = 'cambio_de_forma') AS cambio_de_forma,
               d.id AS resta
          FROM compras_anuladas a
          JOIN movimientos_stock m ON m.bodega_id = a.bodega_id AND m.id = a.id
          JOIN productos p ON p.bodega_id = m.bodega_id AND p.id = m.producto_id
          LEFT JOIN movimientos_stock d ON d.bodega_id = a.bodega_id AND d.anula = a.id
    )
    SELECT format('%s|%s: la anulación de %s de %s, por kilo %s, en la %s y de %s, resta una llegada de %s de %s, por kilo %s, de una compra anulada en la %s por %s',
                  right(d.bodega_id::text, 1), right(m.id::text, 2), d.cambio,
                  right(d.producto_id::text, 2), d.por_kilo, d.version, right(d.usuario_id::text, 2),
                  m.cambio, right(m.producto_id::text, 2), m.por_kilo,
                  coalesce(a.version::text, '-'), coalesce(right(a.usuario_id::text, 2), '-'))
      FROM movimientos_stock d
      JOIN movimientos_stock m ON m.bodega_id = d.bodega_id AND m.id = d.anula AND m.tipo = 'llegada'
      LEFT JOIN anuladas a ON a.bodega_id = m.bodega_id AND a.id = m.id
     WHERE (d.tipo, d.producto_id, d.por_kilo, d.cambio, d.version, d.usuario_id)
           IS DISTINCT FROM ('anulacion', m.producto_id, m.por_kilo, -m.cambio, a.version, a.usuario_id)
    UNION ALL
    SELECT format('%s|%s: %s', right(a.bodega_id::text, 1), right(a.id::text, 2), falla.dice)
      FROM anuladas a, LATERAL (VALUES
           (a.tipo <> 'llegada', format('se anuló como compra y es una %s', a.tipo)),
           (a.resta IS NOT NULL AND a.conteos > 0, 'se restó, y alguien contó después de la llegada'),
           (a.resta IS NULL AND a.conteos = 0 AND a.como_llego AND NOT a.cambio_de_forma,
            'no se restó, nadie contó después y se vende como llegó')
      ) AS falla (pasa, dice)
     WHERE falla.pasa
    UNION ALL
    SELECT format('%s|%s: su costo es %s de %s, por kilo %s, en la %s, y llegaron %s de %s, por kilo %s, en la %s',
                  right(k.bodega_id::text, 1), right(m.id::text, 2), k.cantidad,
                  right(k.producto_id::text, 2), k.por_kilo, k.version, m.cambio,
                  right(m.producto_id::text, 2), m.por_kilo, m.version)
      FROM costos k JOIN movimientos_stock m ON m.bodega_id = k.bodega_id AND m.id = k.llegada_id
     WHERE (m.tipo, k.producto_id, k.por_kilo, k.cantidad, k.version)
           IS DISTINCT FROM ('llegada', m.producto_id, m.por_kilo, m.cambio, m.version)
     ORDER BY 1";

/// Sin la 0021 no hay compras anuladas: ninguna fila del libro puede devolver una llegada.
const SIN_COMPRAS_ANULADAS: &str = "
    SELECT format('%s|%s: el libro devuelve una llegada', right(m.bodega_id::text, 1), right(m.id::text, 2))
      FROM movimientos_stock d
      JOIN movimientos_stock m ON m.bodega_id = d.bodega_id AND m.id = d.anula
     WHERE m.tipo = 'llegada' ORDER BY 1";

/// Lo que ninguna consulta de `mb_tienda` puede ver: en cada bodega con algo anulado, los costos que lee son
/// todos los que valen, y ninguno de una compra anulada.
async fn costos_que_se_ven(directa: &mut PgConnection) -> Result<Vec<String>, sqlx::Error> {
    let que_valen = "SELECT a.bodega_id,
                            ARRAY(SELECT k.id FROM costos k
                                   WHERE k.bodega_id = a.bodega_id
                                     AND NOT EXISTS (SELECT FROM compras_anuladas x
                                                      WHERE x.bodega_id = k.bodega_id
                                                        AND x.id = k.llegada_id)
                                   ORDER BY k.id)
                       FROM (SELECT DISTINCT bodega_id FROM compras_anuladas) a ORDER BY 1";
    let bodegas = sqlx::query(que_valen).fetch_all(&mut *directa).await?;
    let mut dicen = Vec::new();
    for fila in bodegas {
        let (bodega, valen): (Uuid, Vec<Uuid>) = (fila.get(0), fila.get(1));
        let como_tienda = format!(
            "BEGIN; SET LOCAL ROLE mb_tienda; SELECT set_config('app.bodega_id', '{bodega}', true)"
        );
        sqlx::raw_sql(AssertSqlSafe(como_tienda))
            .execute(&mut *directa)
            .await?;
        let vistos = sqlx::query("SELECT id FROM costos ORDER BY id")
            .fetch_all(&mut *directa)
            .await?;
        sqlx::raw_sql("ROLLBACK").execute(&mut *directa).await?;
        let vistos: Vec<Uuid> = vistos.iter().map(|fila| fila.get(0)).collect();
        let corta = &bodega.to_string()[35..];
        let de_mas = vistos.iter().filter(|id| !valen.contains(id)).count();
        let de_menos = valen.iter().filter(|id| !vistos.contains(id)).count();
        if de_mas > 0 {
            dicen.push(format!(
                "{corta}: la tienda ve {de_mas} de una compra anulada"
            ));
        }
        if de_menos > 0 {
            dicen.push(format!("{corta}: la tienda no ve {de_menos} que valen"));
        }
    }
    Ok(dicen)
}

/// Lo que no cuadra de las compras anuladas y de sus costos.
pub async fn descuadres(directa: &mut PgConnection) -> Result<Vec<String>, sqlx::Error> {
    let hay = hay_compras_anuladas(directa).await?;
    let consulta = if hay {
        DESCUADRES
    } else {
        SIN_COMPRAS_ANULADAS
    };
    let filas = sqlx::query(consulta).fetch_all(&mut *directa).await?;
    let mut dicen: Vec<String> = filas
        .iter()
        .map(|f| format!("las compras no cuadran: {}", f.get::<&str, _>(0)))
        .collect();
    if hay {
        let vistos = costos_que_se_ven(directa).await?;
        dicen.extend(vistos.iter().map(|d| format!("los costos no cuadran: {d}")));
    }
    Ok(dicen)
}

/// Pone los identificadores de una lista de compras como los dan las pruebas.
pub fn ids(compras: &[datos::CompraHecha]) -> Vec<u128> {
    compras.iter().map(|c| c.id.as_u128()).collect()
}

impl Prueba {
    /// Anula una compra con sus filas puestas por `mb_tienda`: así lo que no prueba anular no depende de
    /// `Escritura::anular_compra`. `resta` dice si vuelve el stock. Gasta una versión.
    pub async fn sembrar_compra_anulada(&self, quien: Quien, llegada: u128, resta: bool) {
        let id = Uuid::from_u128(llegada);
        let mut tx = self.tienda.begin().await.unwrap();
        let fijar = format!(
            "SELECT set_config('app.bodega_id', '{}', true);
             UPDATE bodegas SET version = version + 1;
             INSERT INTO compras_anuladas (bodega_id, id, usuario_id, version)
             SELECT id, '{id}', '{}', version FROM bodegas",
            quien.bodega, quien.usuario
        );
        sqlx::raw_sql(AssertSqlSafe(fijar))
            .execute(&mut *tx)
            .await
            .unwrap();
        if resta {
            let restar = format!(
                "INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, por_kilo, cambio, version,
                                                usuario_id, anula)
                 SELECT b.id, m.producto_id, 'anulacion', m.por_kilo, -m.cambio, b.version, '{}', m.id
                   FROM bodegas b, movimientos_stock m WHERE m.id = '{id}'",
                quien.usuario
            );
            sqlx::raw_sql(AssertSqlSafe(restar))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        tx.commit().await.unwrap();
    }

    /// `bodega|llegada|usuario|versión`, por bodega y versión.
    pub async fn compras_anuladas(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(id::text, 2),
                              right(usuario_id::text, 2), version)
               FROM compras_anuladas ORDER BY bodega_id, version",
        )
        .await
    }

    /// Los costos que ve `mb_tienda` en esa bodega: `producto|pagado|cantidad|forma|versión|llegada`, por
    /// producto y versión. `mb_migra` ve también los anulados: por eso no sirve para esto.
    pub async fn costos_que_valen(&self, bodega: Uuid) -> Vec<String> {
        let mut tx = self.tienda.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(bodega.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let filas = sqlx::query(
            "SELECT concat_ws('|', right(producto_id::text, 2), pagado, cantidad,
                              CASE WHEN por_kilo THEN 'kilo' ELSE 'unidad' END, version,
                              coalesce(right(llegada_id::text, 2), '-'))
               FROM costos ORDER BY producto_id, version",
        )
        .fetch_all(&mut *tx)
        .await
        .unwrap();
        filas.iter().map(|fila| fila.get(0)).collect()
    }
}
