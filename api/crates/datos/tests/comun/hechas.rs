//! Ventas ya hechas en las pruebas: ponerlas en un día, verlas, anularlas y «Siempre cuadra».

use datos::{Anulada, Base, DelDia, Escritura, Hecha, Producto, Quien};
use dominio::dia::Dia;
use uuid::Uuid;

use super::Prueba;

/// Lo que marca el celular al anular. No es la hora de nadie: no decide nada.
pub const HORA: i64 = 1_700_000_000_123;

/// «2026-12-22», armado aparte de `Dia::leer`, que también está a prueba.
pub fn dia(texto: &str) -> Dia {
    let numeros: Vec<i32> = texto.split('-').map(|n| n.parse().unwrap()).collect();
    let [anio, mes, dia] = numeros[..] else {
        panic!("no es un día: {texto}");
    };
    Dia { anio, mes, dia }
}

/// Las ventas de `dia`, o de hoy. `None` si la bodega no tiene la venta `despues_de`.
pub async fn pagina(
    base: &Base,
    bodega: Uuid,
    de_dia: Option<&str>,
    despues_de: Option<Uuid>,
) -> Option<DelDia> {
    let mut lectura = base.leer(bodega).await.unwrap();
    let pagina = lectura.ventas_del_dia(de_dia.map(dia), despues_de).await;
    pagina.unwrap()
}

/// La primera página de `dia`.
pub async fn del_dia(base: &Base, bodega: Uuid, dia: &str) -> DelDia {
    pagina(base, bodega, Some(dia), None).await.unwrap()
}

pub async fn ver(base: &Base, bodega: Uuid, venta: u128) -> Option<Hecha> {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura.venta(Uuid::from_u128(venta)).await.unwrap()
}

pub async fn anular_en(
    escritura: &mut Escritura,
    quien: Quien,
    venta: u128,
    hora: i64,
) -> Result<Anulada, datos::Error> {
    escritura.anular(quien, Uuid::from_u128(venta), hora).await
}

/// Como el servidor: una escritura por pedido, que solo se confirma si la anuló.
pub async fn intentar_anular(
    base: &Base,
    quien: Quien,
    venta: u128,
    hora: i64,
) -> Result<Anulada, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let respuesta = anular_en(&mut escritura, quien, venta, hora).await?;
    if matches!(respuesta, Anulada::Nueva(..)) {
        escritura.confirmar().await?;
    }
    Ok(respuesta)
}

pub async fn anular(base: &Base, quien: Quien, venta: u128) -> Anulada {
    intentar_anular(base, quien, venta, HORA).await.unwrap()
}

/// La venta y sus productos como quedaron. Falla si no se anuló ahora.
pub async fn anulada(base: &Base, quien: Quien, venta: u128) -> (Hecha, Vec<Producto>) {
    match anular(base, quien, venta).await {
        Anulada::Nueva(hecha, productos) => (hecha, productos),
        otro => panic!("no se anuló {venta:x}: {otro:?}"),
    }
}

/// Lo que «Siempre cuadra» agrega en la 009 y no impide la base, en todas las bodegas. Una fila por
/// cada cosa que no cuadra. Lo que devuelve una llegada se mira en [`super::compras::descuadres`].
pub const DESCUADRES: &str = "
    SELECT format('%s|%s: la anulación de %s de %s, por kilo %s, en la %s y de %s, devuelve %s %s de %s, por kilo %s, de una venta anulada en la %s por %s',
                  right(m.bodega_id::text, 1), coalesce(right(l.venta_id::text, 2), '-'),
                  m.cambio, right(m.producto_id::text, 2), m.por_kilo, m.version,
                  right(m.usuario_id::text, 2),
                  o.tipo, o.cambio, right(o.producto_id::text, 2), o.por_kilo,
                  coalesce(a.version::text, '-'), coalesce(right(a.usuario_id::text, 2), '-'))
      FROM movimientos_stock m
      LEFT JOIN movimientos_stock o ON o.bodega_id = m.bodega_id AND o.id = m.anula
      LEFT JOIN venta_lineas l ON l.bodega_id = m.bodega_id AND l.movimiento_id = m.anula
      LEFT JOIN anulaciones a ON a.bodega_id = m.bodega_id AND a.venta_id = l.venta_id
     WHERE m.tipo = 'anulacion' AND o.tipo IS DISTINCT FROM 'llegada'
       AND (o.tipo, m.producto_id, m.por_kilo, m.cambio, m.version, m.usuario_id)
           IS DISTINCT FROM ('venta', o.producto_id, o.por_kilo, -o.cambio, a.version, a.usuario_id)
    UNION ALL
    SELECT format('%s|%s: la línea %s, de %s, no volvió y su producto no cambió de forma',
                  right(l.bodega_id::text, 1), right(l.venta_id::text, 2), l.numero,
                  right(l.producto_id::text, 2))
      FROM anulaciones a
      JOIN ventas v ON v.bodega_id = a.bodega_id AND v.id = a.venta_id
      JOIN venta_lineas l ON l.bodega_id = a.bodega_id AND l.venta_id = a.venta_id
      JOIN movimientos_stock o ON o.bodega_id = l.bodega_id AND o.id = l.movimiento_id
      JOIN productos p ON p.bodega_id = l.bodega_id AND p.id = l.producto_id
     WHERE (p.se_vende_por = 'kilo') = o.por_kilo
       AND NOT EXISTS (SELECT FROM movimientos_stock m
                        WHERE m.bodega_id = l.bodega_id AND m.anula = o.id)
       AND NOT EXISTS (SELECT FROM movimientos_stock m
                        WHERE m.bodega_id = l.bodega_id AND m.producto_id = l.producto_id
                          AND m.motivo = 'cambio_de_forma'
                          AND m.version BETWEEN v.version AND a.version)
     ORDER BY 1";

/// Lo que se vendió y lo que se anuló en cada día de cada bodega, sumado desde las líneas.
pub const POR_DIA: &str = "
    SELECT v.bodega_id, v.dia::text,
           count(*) FILTER (WHERE a.venta_id IS NULL),
           coalesce(sum(l.cobrado) FILTER (WHERE a.venta_id IS NULL), 0)::bigint,
           count(*) FILTER (WHERE a.venta_id IS NOT NULL),
           coalesce(sum(l.cobrado) FILTER (WHERE a.venta_id IS NOT NULL), 0)::bigint
      FROM ventas v
      LEFT JOIN anulaciones a ON a.bodega_id = v.bodega_id AND a.venta_id = v.id,
           LATERAL (SELECT sum(importe) - v.redondeo AS cobrado FROM venta_lineas
                     WHERE bodega_id = v.bodega_id AND venta_id = v.id) AS l
     GROUP BY v.bodega_id, v.dia ORDER BY 1, 2";

impl Prueba {
    /// Pone la venta en una hora de Lima ya pasada, como «2026-03-22 23:59:00», con el celular en
    /// hora: así no depende de cuándo corre la prueba.
    pub async fn fechar(&self, venta: u128, en_lima: &str) {
        let venta = Uuid::from_u128(venta);
        self.sql(&format!(
            "UPDATE ventas SET hora = h, hora_celular = h, reloj_celular = h
               FROM (SELECT timestamp '{en_lima}' AT TIME ZONE 'America/Lima' AS h) AS en
              WHERE id = '{venta}'"
        ))
        .await;
    }

    /// El día de ahora en Lima.
    pub async fn hoy(&self) -> String {
        self.texto("SELECT (now() AT TIME ZONE 'America/Lima')::date::text")
            .await
    }

    /// Anula la venta con sus filas puestas por `mb_tienda`: así lo que no prueba la anulación no
    /// depende de `Escritura::anular`. Vuelve lo que hoy se cuenta como se vendió. Gasta una versión.
    pub async fn sembrar_anulacion(&self, quien: Quien, venta: u128) {
        let id = Uuid::from_u128(venta);
        let mut tx = self.tienda.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(quien.bodega.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query("UPDATE bodegas SET version = version + 1")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                      version)
             SELECT id, $1, $2, $3, now(), version FROM bodegas",
        )
        .bind(id)
        .bind(quien.usuario)
        .bind(quien.dispositivo)
        .execute(&mut *tx)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, por_kilo, cambio, version,
                                            usuario_id, anula)
             SELECT b.id, m.producto_id, 'anulacion', m.por_kilo, -m.cambio, b.version, $2, m.id
               FROM bodegas b, venta_lineas l
               JOIN movimientos_stock m ON m.id = l.movimiento_id
               JOIN productos p ON p.id = m.producto_id
              WHERE l.venta_id = $1 AND (p.se_vende_por = 'kilo') = m.por_kilo",
        )
        .bind(id)
        .bind(quien.usuario)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    /// `bodega|venta|usuario|dispositivo|hora del celular|versión`, por bodega y versión.
    pub async fn anulaciones(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(venta_id::text, 2),
                              right(usuario_id::text, 2), right(dispositivo::text, 1),
                              round(extract(epoch FROM hora_celular) * 1000)::bigint, version)
               FROM anulaciones ORDER BY bodega_id, version",
        )
        .await
    }

    /// Cada fila `anulacion` del libro con la línea que devuelve:
    /// `bodega|venta|número|producto|forma|cambio|versión|usuario`, por versión y número.
    pub async fn devueltas(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(m.bodega_id::text, 1), right(l.venta_id::text, 2),
                              l.numero, right(m.producto_id::text, 2),
                              CASE WHEN m.por_kilo THEN 'kilo' ELSE 'unidad' END, m.cambio,
                              m.version, right(m.usuario_id::text, 2))
               FROM movimientos_stock m
               LEFT JOIN venta_lineas l
                    ON l.bodega_id = m.bodega_id AND l.movimiento_id = m.anula
              WHERE m.tipo = 'anulacion' ORDER BY m.bodega_id, m.version, l.numero",
        )
        .await
    }

    /// `día|ganancia` de A: la de cada venta que vale, como la define la 006, sumada por día. Un día
    /// sin ninguna no sale.
    pub async fn ganancia_por_dia(&self) -> Vec<String> {
        self.textos(
            "SELECT dia || '|' || sum(ganancia) FROM (
                 SELECT v.dia, sum(l.importe - l.costo) - v.redondeo AS ganancia
                   FROM ventas v JOIN venta_lineas l
                        ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                  WHERE right(v.bodega_id::text, 1) = 'a'
                    AND NOT EXISTS (SELECT FROM anulaciones a
                                     WHERE a.bodega_id = v.bodega_id AND a.venta_id = v.id)
                  GROUP BY v.dia, v.id, v.redondeo) AS por_venta
              GROUP BY dia ORDER BY dia",
        )
        .await
    }
}
