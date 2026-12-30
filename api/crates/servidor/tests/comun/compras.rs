//! Compras por la ruta (spec 023): completar lo pagado, anular, la lista, y lo que «Siempre cuadra» agrega.
//!
//! Lo que ve la tienda se lee con `mb_tienda`: `mb_migra`, con que mira [`Prueba::costos`], ve también los
//! costos de las compras anuladas.

use axum::Router;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection, Row};

use super::{Fallo, Prueba, Respuesta, llegada_id, pedir, poner};

pub const COMPRAS: &str = "/v1/dueno/compras";

// --- Errores, copiados de `contrato/valores.md` ---

pub const COMPRA_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"compra_no_existe","mensaje":"Esa compra no está en tus cuentas."}"#,
);
pub const COMPRA_ANULADA: Fallo = (
    409,
    r#"{"codigo":"compra_anulada","mensaje":"Esa compra ya está anulada."}"#,
);
pub const COMPRA_YA_COMPLETADA: Fallo = (
    409,
    r#"{"codigo":"compra_ya_completada","mensaje":"Esa compra ya dice cuánto pagaste. Si está mal, anúlala y anótala otra vez."}"#,
);

// --- Pedidos ---

pub fn ruta_pagado(l: u32) -> String {
    format!("{COMPRAS}/{}/pagado", llegada_id(l))
}

pub fn ruta_anular_compra(l: u32) -> String {
    format!("{COMPRAS}/{}/anulacion", llegada_id(l))
}

/// Sin proveedor, el pedido no lo nombra.
pub fn lo_pagado(pagado: i64, proveedor: Option<&str>) -> Value {
    match proveedor {
        Some(proveedor) => json!({ "pagado": pagado, "proveedor": proveedor }),
        None => json!({ "pagado": pagado }),
    }
}

/// Escribe lo pagado de la llegada número `l`.
pub async fn completar(
    app: &Router,
    token: &str,
    l: u32,
    pagado: i64,
    proveedor: Option<&str>,
) -> Respuesta {
    poner(app, token, &ruta_pagado(l), lo_pagado(pagado, proveedor)).await
}

pub async fn anular_compra(app: &Router, token: &str, l: u32) -> Respuesta {
    poner(app, token, &ruta_anular_compra(l), json!({})).await
}

/// Las compras de este mes. `consulta` va tal cual, como «?mes=2026-12».
pub async fn ver_compras(app: &Router, token: &str, consulta: &str) -> Respuesta {
    let ruta = format!("{COMPRAS}{consulta}");
    pedir(app, "GET", &ruta, Some(token), None).await
}

// --- La base ---

impl Prueba {
    /// Las compras anuladas, por versión: `llegada|versión|quién`.
    pub async fn compras_anuladas(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(a.id::text, 2), a.version, u.celular)
               FROM compras_anuladas a
               JOIN usuarios u ON u.bodega_id = a.bodega_id AND u.id = a.usuario_id
              ORDER BY a.version, a.id",
        )
        .await
    }

    /// Lo anotado en la bitácora de completar y anular: `acción|quién|llegada`.
    pub async fn anotado_de_compras(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', b.accion, u.celular, right(b.objeto::text, 2))
               FROM bitacora b JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
              WHERE b.accion LIKE 'compra%' ORDER BY b.ctid",
        )
        .await
    }
}

// --- Siempre cuadra ---

/// Cada fila `anulacion` del libro que devuelve una llegada es de una compra anulada: la resta entera, en esa
/// versión y de quien la anuló. La hay solo si nadie contó ese producto entre las dos, y falta solo si alguien
/// contó o si cambió de forma.
const COMPRAS_QUE_NO_CUADRAN: &str = "
    WITH restan AS (
        SELECT d.bodega_id, d.id, d.cambio, d.version, d.usuario_id, d.producto_id, d.por_kilo,
               m.id AS llegada, m.cambio AS llegaron, m.producto_id AS de_producto, m.por_kilo AS de_kilo,
               n.version AS anulada, n.usuario_id AS anulo
          FROM movimientos_stock d
          JOIN movimientos_stock m ON m.bodega_id = d.bodega_id AND m.id = d.anula AND m.tipo = 'llegada'
          LEFT JOIN compras_anuladas n ON n.bodega_id = m.bodega_id AND n.id = m.id
         WHERE d.tipo = 'anulacion'
    ), anuladas AS (
        SELECT n.id, m.tipo, r.id AS resta, (p.se_vende_por = 'kilo') = m.por_kilo AS como_llego,
               (SELECT coalesce(bool_or(c.motivo NOT IN ('al_recibir', 'cambio_de_forma')), false)
                  FROM movimientos_stock c
                 WHERE c.bodega_id = m.bodega_id AND c.producto_id = m.producto_id
                   AND c.tipo = 'correccion' AND c.version > m.version AND c.version < n.version) AS contaron,
               EXISTS (SELECT FROM movimientos_stock c
                        WHERE c.bodega_id = m.bodega_id AND c.producto_id = m.producto_id
                          AND c.motivo = 'cambio_de_forma' AND c.version > m.version) AS cambio_de_forma
          FROM compras_anuladas n
          JOIN movimientos_stock m ON m.bodega_id = n.bodega_id AND m.id = n.id
          JOIN productos p ON p.bodega_id = m.bodega_id AND p.id = m.producto_id
          LEFT JOIN restan r ON r.bodega_id = n.bodega_id AND r.llegada = n.id
    )
    SELECT concat_ws(' ', 'el libro resta', cambio, 'de', right(producto_id::text, 2),
                     'de una llegada, sin ninguna compra anulada')
      FROM restan WHERE anulada IS NULL
    UNION ALL
    SELECT concat_ws(' ', 'compra ' || right(llegada::text, 2) || ': llegaron', llegaron, 'de',
                     right(de_producto::text, 2), 'y se restó', cambio, 'de', right(producto_id::text, 2))
      FROM restan
     WHERE anulada IS NOT NULL
       AND (cambio, producto_id, por_kilo) IS DISTINCT FROM (-llegaron, de_producto, de_kilo)
    UNION ALL
    SELECT 'compra ' || right(llegada::text, 2) || ': se restó en la versión ' || version
           || ' y se anuló en la ' || anulada
      FROM restan WHERE version <> anulada
    UNION ALL
    SELECT 'compra ' || right(llegada::text, 2) || ': la restó otra persona' FROM restan WHERE usuario_id <> anulo
    UNION ALL
    SELECT 'compra ' || right(id::text, 2) || ': es una ' || tipo FROM anuladas WHERE tipo <> 'llegada'
    UNION ALL
    SELECT 'compra ' || right(id::text, 2) || ': se restó, y alguien contó después'
      FROM anuladas WHERE resta IS NOT NULL AND contaron
    UNION ALL
    SELECT 'compra ' || right(id::text, 2) || ': no se restó, y nadie contó después'
      FROM anuladas WHERE resta IS NULL AND NOT contaron AND como_llego AND NOT cambio_de_forma
     ORDER BY 1";

/// Una base que no llegó a la 0021 no tiene compras anuladas.
const SIN_COMPRAS_ANULADAS: &str = "
    SELECT concat_ws(' ', 'el libro resta', d.cambio, 'de', right(d.producto_id::text, 2),
                     'de una llegada, sin ninguna compra anulada')
      FROM movimientos_stock d
      JOIN movimientos_stock m ON m.bodega_id = d.bodega_id AND m.id = d.anula AND m.tipo = 'llegada'
     ORDER BY 1";

/// Los costos que `mb_tienda` ve de una compra anulada, y los que valen y no ve, en cada bodega con algo
/// anulado.
async fn costos_mal_vistos(base: &mut PgConnection) -> Result<Vec<String>, sqlx::Error> {
    let bodegas = "SELECT DISTINCT bodega_id::text FROM compras_anuladas ORDER BY 1";
    let bodegas = sqlx::query(bodegas).fetch_all(&mut *base).await?;
    let mut mal = Vec::new();
    for bodega in bodegas {
        let bodega: String = bodega.get(0);
        // Quien prueba es superusuario: puede mirar como la tienda y volver.
        let como_tienda = format!(
            "BEGIN; SET LOCAL ROLE mb_tienda; SELECT set_config('app.bodega_id', '{bodega}', true)"
        );
        sqlx::raw_sql(AssertSqlSafe(como_tienda))
            .execute(&mut *base)
            .await?;
        let vistos = "SELECT coalesce(string_agg(id::text, ','), '') FROM costos";
        let vistos: String = sqlx::query(vistos).fetch_one(&mut *base).await?.get(0);
        sqlx::raw_sql("ROLLBACK").execute(&mut *base).await?;
        let distintos = format!(
            "SELECT 'el costo de ' || k.pagado || CASE WHEN n.id IS NULL THEN ' vale y la tienda no lo ve'
                                                      ELSE ' es de una compra anulada y la tienda lo ve' END
               FROM costos k
               LEFT JOIN compras_anuladas n ON n.bodega_id = k.bodega_id AND n.id = k.llegada_id
              WHERE k.bodega_id = '{bodega}'
                AND (n.id IS NULL) <> (k.id::text = ANY (string_to_array('{vistos}', ','))) ORDER BY 1"
        );
        let filas = sqlx::query(AssertSqlSafe(distintos))
            .fetch_all(&mut *base)
            .await?;
        mal.extend(filas.iter().map(|fila| fila.get::<String, _>(0)));
    }
    Ok(mal)
}

/// Lo que no cuadra de las compras anuladas: sus filas del libro, y qué costos ve la tienda.
pub async fn descuadradas(base: &mut PgConnection) -> Result<Vec<String>, sqlx::Error> {
    let hay = "SELECT to_regclass('compras_anuladas') IS NOT NULL";
    let hay: bool = sqlx::query(hay).fetch_one(&mut *base).await?.get(0);
    let consulta = if hay {
        COMPRAS_QUE_NO_CUADRAN
    } else {
        SIN_COMPRAS_ANULADAS
    };
    let filas = sqlx::query(consulta).fetch_all(&mut *base).await?;
    let mut mal: Vec<String> = filas.iter().map(|fila| fila.get(0)).collect();
    if hay {
        mal.extend(costos_mal_vistos(base).await?);
    }
    Ok(mal)
}
