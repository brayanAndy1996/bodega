//! Vender en las pruebas: lo que envía el celular, lo que queda guardado y «Siempre cuadra».

use std::time::{SystemTime, UNIX_EPOCH};

use datos::{Base, Escritura, LineaVendida, Pago, Producto, Quien, Vendido, Venta};
use dominio::Dinero;
use dominio::ventas::Cuenta;
use sqlx::Row;
use uuid::Uuid;

use super::Prueba;
use super::productos::{PAN, Pedido};

pub const GASEOSA: Pedido = Pedido {
    id: 0x44,
    nombre: "Gaseosa inventada 1 L",
    precio: 300,
    ..PAN
};

pub const ARROZ: Pedido = Pedido {
    id: 0x55,
    nombre: "Arroz inventado 1 kg",
    precio: 560,
    ..PAN
};

pub const YAPE: Pago = Pago::YapePlin;

pub const MINUTO: i64 = 60_000;
pub const DIA: i64 = 24 * 60 * MINUTO;

pub const fn efectivo(paga_con: i64) -> Pago {
    Pago::Efectivo {
        paga_con: Dinero::centimos(paga_con),
    }
}

/// Lo que envía el celular. Cada línea es `(producto, cantidad, precio)`.
#[derive(Clone, Debug)]
pub struct DeVenta {
    pub id: u128,
    pub lineas: Vec<(u128, i64, i64)>,
    pub pago: Pago,
    /// El que dijo el celular; `None` si es el que corresponde.
    pub total: Option<i64>,
    pub hora: i64,
    pub reloj: i64,
}

/// Milisegundos desde 1970, ahora.
pub fn ahora() -> i64 {
    let desde = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(desde.as_millis()).unwrap()
}

/// Una venta de hace 10 minutos, de un celular con la hora bien puesta.
pub fn venta(id: u128, lineas: &[(u128, i64, i64)], pago: Pago) -> DeVenta {
    let reloj = ahora();
    DeVenta {
        id,
        lineas: lineas.to_vec(),
        pago,
        total: None,
        hora: reloj - 10 * MINUTO,
        reloj,
    }
}

/// La cuenta se hace aquí aparte, sin las funciones de `dominio` que también están a prueba.
pub async fn vender_en(
    escritura: &mut Escritura,
    quien: Quien,
    pedida: &DeVenta,
) -> Result<Vendido, datos::Error> {
    let lineas: Vec<LineaVendida> = pedida
        .lineas
        .iter()
        .map(|&(producto, cantidad, precio)| LineaVendida {
            producto: Uuid::from_u128(producto),
            cantidad,
            precio: Dinero::centimos(precio),
            importe: Dinero::centimos(cantidad * precio),
        })
        .collect();
    let exacto: i64 = lineas.iter().map(|l| l.importe.en_centimos()).sum();
    let redondeo = match pedida.pago {
        Pago::Efectivo { .. } => exacto % 10,
        Pago::YapePlin | Pago::Tarjeta => 0,
    };
    let total = exacto - redondeo;
    let venta = Venta {
        id: Uuid::from_u128(pedida.id),
        lineas: &lineas,
        pago: pedida.pago,
        cuenta: Cuenta {
            monto_exacto: Dinero::centimos(exacto),
            redondeo: Dinero::centimos(redondeo),
            total: Dinero::centimos(total),
        },
        total_declarado: Dinero::centimos(pedida.total.unwrap_or(total)),
        hora: pedida.hora,
        reloj: pedida.reloj,
    };
    escritura.vender(quien, venta).await
}

/// Como el servidor: una escritura por pedido, que solo se confirma si guardó algo.
pub async fn intentar_vender(
    base: &Base,
    quien: Quien,
    pedida: &DeVenta,
) -> Result<Vendido, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let vendido = vender_en(&mut escritura, quien, pedida).await?;
    if matches!(vendido, Vendido::Nueva(_)) {
        escritura.confirmar().await?;
    }
    Ok(vendido)
}

pub async fn vender(base: &Base, quien: Quien, pedida: &DeVenta) -> Vendido {
    intentar_vender(base, quien, pedida).await.unwrap()
}

/// Los productos como quedaron. Falla si la venta no es nueva.
pub async fn vendida(base: &Base, quien: Quien, pedida: &DeVenta) -> Vec<Producto> {
    match vender(base, quien, pedida).await {
        Vendido::Nueva(productos) => productos,
        otro => panic!("no se guardó {pedida:?}: {otro:?}"),
    }
}

/// El mismo producto después de otro movimiento.
pub fn movido(producto: &Producto, stock: i64, version: i64) -> Producto {
    Producto {
        stock,
        version,
        ..producto.clone()
    }
}

/// Lo que dice «Siempre cuadra» de `valores.md` y no impide la base, en todas las bodegas. Una
/// fila por cada cosa que no cuadra.
pub const DESCUADRES: &str = "
    SELECT concat(right(v.bodega_id::text, 1), '|', right(v.id::text, 2), ': ', falla.dice)
      FROM ventas v,
           LATERAL (
               SELECT count(*) AS cuantas, coalesce(sum(importe), 0) AS suma,
                      array_agg(numero::int ORDER BY numero) AS numeros,
                      count(*) FILTER (WHERE movimiento_id IS NULL) AS sin_mover,
                      count(*) FILTER (WHERE precio <> precio_catalogo) AS con_otro_precio
                 FROM venta_lineas l
                WHERE l.bodega_id = v.bodega_id AND l.venta_id = v.id) AS l,
           LATERAL (
               SELECT array_remove(ARRAY[
                          CASE WHEN l.sin_mover > 0 THEN 'forma_cambiada' END,
                          CASE WHEN greatest(v.hora - v.hora_celular, v.hora_celular - v.hora)
                                    > interval '5 minutes' THEN 'hora_corregida' END,
                          CASE WHEN l.con_otro_precio > 0 THEN 'precio_distinto' END,
                          CASE WHEN v.total_declarado <> v.total THEN 'total_distinto' END],
                          NULL) AS debidas,
                      ARRAY(SELECT unnest(v.marcas) ORDER BY 1) AS puestas) AS m,
           LATERAL (VALUES
               (l.cuantas = 0, 'no tiene líneas'),
               (l.numeros <> ARRAY(SELECT generate_series(1, l.cuantas::int)),
                format('sus líneas son %s', l.numeros)),
               (l.suma <> v.monto_exacto,
                format('sus líneas suman %s y dice %s', l.suma, v.monto_exacto)),
               (m.puestas <> m.debidas,
                format('lleva las marcas %s y le tocan %s', m.puestas, m.debidas))
           ) AS falla (pasa, dice)
     WHERE falla.pasa
    UNION ALL
    SELECT format('%s|%s: la línea %s, de %s de %s, tiene el movimiento %s de %s de %s, por kilo %s',
                  right(l.bodega_id::text, 1), right(l.venta_id::text, 2), l.numero, l.cantidad,
                  right(l.producto_id::text, 2), m.tipo, m.cambio, right(m.producto_id::text, 2),
                  m.por_kilo)
      FROM venta_lineas l JOIN movimientos_stock m
           ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
     WHERE (m.tipo, m.producto_id, m.por_kilo, m.cambio)
           IS DISTINCT FROM ('venta', l.producto_id, false, -l.cantidad)
    UNION ALL
    SELECT format('%s|%s: la línea %s lleva el precio del catálogo o el movimiento, pero no los dos',
                  right(bodega_id::text, 1), right(venta_id::text, 2), numero)
      FROM venta_lineas
     WHERE (precio_catalogo IS NULL) <> (movimiento_id IS NULL)
    UNION ALL
    SELECT format('%s|-: el movimiento venta de %s de %s no es de ninguna línea',
                  right(m.bodega_id::text, 1), m.cambio, right(m.producto_id::text, 2))
      FROM movimientos_stock m
     WHERE m.tipo = 'venta'
       AND NOT EXISTS (SELECT FROM venta_lineas l
                        WHERE l.bodega_id = m.bodega_id AND l.movimiento_id = m.id)
     ORDER BY 1";

impl Prueba {
    /// Las dos bodegas, abiertas hace 30 días: una venta de antes de crearse la bodega no cuenta
    /// como de esa hora.
    pub async fn abrir(&self) {
        self.sembrar().await;
        self.sql("UPDATE bodegas SET creada_en = now() - interval '30 days'")
            .await;
    }

    /// Una venta de `cantidad` a su precio y con Yape. Gasta una versión de la bodega.
    pub async fn vender(&self, quien: Quien, pedido: Pedido, cantidad: i64) {
        let lineas = [(pedido.id, cantidad, pedido.precio)];
        self.sembrar_venta(quien, None, &lineas).await;
    }

    /// Una venta con Yape, sin costo y al precio del catálogo, con sus filas puestas una a una por `mb_tienda`: así lo que
    /// no prueba la venta no depende de `Escritura::vender`. Lo que ya es por kilo no mueve stock.
    pub async fn sembrar_venta(&self, quien: Quien, id: Option<u128>, lineas: &[(u128, i64, i64)]) {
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
        let monto: i64 = lineas
            .iter()
            .map(|(_, cantidad, precio)| cantidad * precio)
            .sum();
        let productos: Vec<Uuid> = lineas.iter().map(|l| Uuid::from_u128(l.0)).collect();
        let venta: Uuid = sqlx::query(
            "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                 redondeo, total, total_declarado, hora_celular, reloj_celular,
                                 hora, marcas, version)
             SELECT id, coalesce($1, gen_random_uuid()), $2, $3, 'yape_plin', $4, 0, $4, $4, now(),
                    now(), now(),
                    CASE WHEN EXISTS (SELECT FROM productos
                                       WHERE se_vende_por = 'kilo' AND id = ANY ($5))
                         THEN ARRAY['forma_cambiada'] ELSE '{}' END,
                    version FROM bodegas
             RETURNING id",
        )
        .bind(id.map(Uuid::from_u128))
        .bind(quien.usuario)
        .bind(quien.dispositivo)
        .bind(monto)
        .bind(&productos)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
        .get(0);
        for (numero, (producto, (_, cantidad, precio))) in
            (1_i16..).zip(productos.iter().zip(lineas))
        {
            let movimiento: Option<Uuid> = sqlx::query(
                "INSERT INTO movimientos_stock
                     (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
                 SELECT b.id, p.id, 'venta', false, $2, b.version, $3
                   FROM bodegas b, productos p WHERE p.id = $1 AND p.se_vende_por = 'unidad'
                 RETURNING id",
            )
            .bind(producto)
            .bind(-cantidad)
            .bind(quien.usuario)
            .fetch_optional(&mut *tx)
            .await
            .unwrap()
            .map(|fila| fila.get(0));
            sqlx::query(
                "INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo,
                                           cantidad, precio, precio_catalogo, importe,
                                           movimiento_id)
                 SELECT bodega_id, $1, $2, id, nombre, 'unidad', $3, $4,
                        CASE se_vende_por WHEN 'unidad' THEN $4 END, $3 * $4, $5
                   FROM productos WHERE id = $6",
            )
            .bind(venta)
            .bind(numero)
            .bind(cantidad)
            .bind(precio)
            .bind(movimiento)
            .bind(producto)
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        tx.commit().await.unwrap();
    }

    /// `bodega|venta|usuario|dispositivo|medio|exacto|redondeo|total|declarado|paga_con|marcas|
    /// versión`, por bodega y versión, con `-` donde está vacío.
    pub async fn ventas(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(id::text, 2),
                              right(usuario_id::text, 2), right(dispositivo::text, 1), medio,
                              monto_exacto, redondeo, total, total_declarado,
                              coalesce(paga_con::text, '-'),
                              coalesce((SELECT string_agg(m, ',' ORDER BY m)
                                          FROM unnest(marcas) AS m), '-'),
                              version)
               FROM ventas ORDER BY bodega_id, version",
        )
        .await
    }

    /// `bodega|venta|número|producto|nombre|modo|cantidad|precio|catálogo|importe|costo|cambio`,
    /// donde `cambio` es el de su fila del libro, por versión y número.
    pub async fn lineas(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(l.bodega_id::text, 1), right(l.venta_id::text, 2),
                              l.numero, right(l.producto_id::text, 2), l.nombre, l.modo,
                              l.cantidad, l.precio, coalesce(l.precio_catalogo::text, '-'),
                              l.importe, coalesce(l.costo::text, '-'),
                              coalesce(m.cambio::text, '-'))
               FROM venta_lineas l
               JOIN ventas v ON v.bodega_id = l.bodega_id AND v.id = l.venta_id
               LEFT JOIN movimientos_stock m
                    ON m.bodega_id = l.bodega_id AND m.id = l.movimiento_id
              ORDER BY l.bodega_id, v.version, l.numero",
        )
        .await
    }

    /// La ganancia de cada venta como la define `valores.md`, por bodega y versión: `-` si ninguna
    /// línea tiene costo.
    pub async fn ganancias(&self) -> Vec<String> {
        self.textos(
            "SELECT coalesce((sum(l.importe - l.costo) - max(v.redondeo))::text, '-')
               FROM ventas v JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
              GROUP BY v.bodega_id, v.id, v.version ORDER BY v.bodega_id, v.version",
        )
        .await
    }

    /// Una columna de las ventas de una bodega, por versión.
    pub async fn de_las_ventas(&self, bodega: Uuid, columna: &str) -> Vec<String> {
        self.textos(&format!(
            "SELECT ({columna})::text FROM ventas v JOIN bodegas b ON b.id = v.bodega_id
              WHERE b.id = '{bodega}' ORDER BY v.version"
        ))
        .await
    }
}
