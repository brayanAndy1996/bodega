//! Vender en las pruebas: lo que envía el celular, lo que queda guardado y «Siempre cuadra».

use std::fmt::Debug;
use std::time::{SystemTime, UNIX_EPOCH};

use datos::{
    Base, DeProducto, Escritura, LineaVendida, Modo, Pago, Producto, Quien, Vendido, Venta,
};
use dominio::Dinero;
use dominio::horas::Momento;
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

pub const PAPA: Pedido = Pedido {
    id: 0x66,
    nombre: "Papa amarilla",
    por_kilo: true,
    precio: 350,
    ..PAN
};

pub const QUESO: Pedido = Pedido {
    id: 0x77,
    nombre: "Queso inventado",
    por_kilo: true,
    precio: 2200,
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

/// Una línea como la escriben las pruebas: `(producto, cantidad, precio)` si es por unidad, o la
/// que arman [`peso`], [`monto`] y [`otro`].
pub trait Linea: Copy {
    fn vendida(self) -> LineaVendida;
}

impl Linea for LineaVendida {
    fn vendida(self) -> LineaVendida {
        self
    }
}

impl Linea for (u128, i64, i64) {
    fn vendida(self) -> LineaVendida {
        let (producto, cantidad, precio) = self;
        de_producto(producto, Modo::Unidad, cantidad, precio, cantidad * precio)
    }
}

fn de_producto(
    producto: u128,
    modo: Modo,
    cantidad: i64,
    precio: i64,
    importe: i64,
) -> LineaVendida {
    LineaVendida {
        de: Some(DeProducto {
            id: Uuid::from_u128(producto),
            modo,
            cantidad,
            precio: Dinero::centimos(precio),
        }),
        importe: Dinero::centimos(importe),
    }
}

/// `gramos` a `precio` el kilo. El importe se escribe a mano: no lo calcula ninguna función.
pub fn peso(producto: u128, gramos: i64, precio: i64, importe: i64) -> LineaVendida {
    de_producto(producto, Modo::Peso, gramos, precio, importe)
}

/// `importe` céntimos a `precio` el kilo, con los gramos que le tocan, escritos a mano.
pub fn monto(producto: u128, importe: i64, precio: i64, gramos: i64) -> LineaVendida {
    de_producto(producto, Modo::Monto, gramos, precio, importe)
}

/// «Otro monto».
pub fn otro(importe: i64) -> LineaVendida {
    LineaVendida {
        de: None,
        importe: Dinero::centimos(importe),
    }
}

/// Cuándo se hizo una venta, según el servidor: con eso ya resuelto llega a `Escritura::vender`.
#[derive(Clone, Copy, Debug)]
pub enum Cuando {
    /// Lo que dicen los dos relojes, con una sesión abierta desde mucho antes.
    SegunLosRelojes,
    /// Este, escrito a mano.
    Este(Momento),
    /// Más de 3 días después de un cierre.
    FueraDePlazo,
}

/// Lo que envía el celular. Las líneas son por unidad, o [`LineaVendida`] si hay de otros modos.
#[derive(Clone, Debug)]
pub struct DeVenta<L = (u128, i64, i64)> {
    pub id: u128,
    pub lineas: Vec<L>,
    pub pago: Pago,
    /// El que dijo el celular; `None` si es el que corresponde.
    pub total: Option<i64>,
    pub hora: i64,
    pub reloj: i64,
    /// El reloj del servidor cuando llegó, antes de esperar su turno.
    pub llega: i64,
    pub cuando: Cuando,
}

impl<L> DeVenta<L> {
    /// Se cuenta aquí aparte, sin las funciones de `dominio` que también están a prueba.
    fn momento(&self) -> Option<Momento> {
        match self.cuando {
            Cuando::Este(momento) => Some(momento),
            Cuando::FueraDePlazo => None,
            Cuando::SegunLosRelojes => {
                let calculada = (self.llega - self.reloj + self.hora).min(self.llega);
                let corregida = (self.hora - calculada).abs() > 5 * MINUTO;
                Some(Momento {
                    hora: if corregida {
                        calculada
                    } else {
                        self.hora.min(self.llega)
                    },
                    corregida,
                    cierre: None,
                })
            }
        }
    }
}

/// Milisegundos desde 1970, ahora.
pub fn ahora() -> i64 {
    let desde = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(desde.as_millis()).unwrap()
}

/// Una venta de hace 4 minutos, de un celular con la hora bien puesta. Con más de 5, lo que se contó
/// al sembrar la marcaría `llego_tras_contar`.
pub fn venta<L: Linea>(id: u128, lineas: &[L], pago: Pago) -> DeVenta<L> {
    let reloj = ahora();
    DeVenta {
        id,
        lineas: lineas.to_vec(),
        pago,
        total: None,
        hora: reloj - 4 * MINUTO,
        reloj,
        llega: reloj,
        cuando: Cuando::SegunLosRelojes,
    }
}

/// La cuenta se hace aquí aparte, sin las funciones de `dominio` que también están a prueba.
pub async fn vender_en<L: Linea>(
    escritura: &mut Escritura,
    quien: Quien,
    pedida: &DeVenta<L>,
) -> Result<Vendido, datos::Error> {
    entregar_en(escritura, quien, quien.usuario, pedida).await
}

/// La vendió `quien` y la envía `entrego`, que entró después en ese celular.
pub async fn entregar_en<L: Linea>(
    escritura: &mut Escritura,
    quien: Quien,
    entrego: Uuid,
    pedida: &DeVenta<L>,
) -> Result<Vendido, datos::Error> {
    let lineas: Vec<LineaVendida> = pedida.lineas.iter().map(|l| l.vendida()).collect();
    let exacto: i64 = lineas.iter().map(|l| l.importe.en_centimos()).sum();
    let redondeo = match pedida.pago {
        Pago::Efectivo { .. } => exacto % 10,
        Pago::YapePlin | Pago::Tarjeta | Pago::Fiado { .. } => 0,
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
        momento: pedida.momento(),
        ahora: pedida.llega,
        entrego,
    };
    escritura.vender(quien, venta).await
}

/// Como el servidor: una escritura por pedido, que solo se confirma si guardó algo.
pub async fn intentar_vender<L: Linea>(
    base: &Base,
    quien: Quien,
    pedida: &DeVenta<L>,
) -> Result<Vendido, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let vendido = vender_en(&mut escritura, quien, pedida).await?;
    if matches!(vendido, Vendido::Nueva(_)) {
        escritura.confirmar_aunque_solo_ver().await?;
    }
    Ok(vendido)
}

pub async fn vender<L: Linea>(base: &Base, quien: Quien, pedida: &DeVenta<L>) -> Vendido {
    intentar_vender(base, quien, pedida).await.unwrap()
}

/// Los productos como quedaron. Falla si la venta no es nueva.
pub async fn vendida<L: Linea + Debug>(
    base: &Base,
    quien: Quien,
    pedida: &DeVenta<L>,
) -> Vec<Producto> {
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
/// fila por cada cosa que no cuadra. Las que llegaron tras contar se buscan desde los conteos, que
/// son pocos: partiendo de cada venta, con muchas tarda demasiado. Cada conteo vale para las que
/// llegaron entre él y el siguiente de ese producto: así cuenta solo el último que había.
///
/// `en_solo_ver` (`valores.md` de la 022, «Ventas que llegan») solo se puede volver a contar si el plan
/// no se movió desde que llegó la venta: si se movió, vale lo que diga. Entre que llega y que se guarda
/// pasa un rato, que no quedó anotado: por eso los 2 minutos en que vale cualquiera de las dos. Una base
/// que no llegó a la 0019 no tiene desde cuándo, y ahí nunca toca.
pub const DESCUADRES: &str = "
    WITH conteos AS MATERIALIZED (
        SELECT bodega_id, producto_id, en, version,
               lead(version) OVER (PARTITION BY bodega_id, producto_id ORDER BY version) AS siguiente
          FROM movimientos_stock
         WHERE tipo = 'correccion'
           AND motivo NOT IN ('al_recibir', 'cambio_de_forma', 'al_crear')
    ), tras_contar AS MATERIALIZED (
        SELECT DISTINCT v.bodega_id, v.id
          FROM conteos c
          JOIN ventas v ON v.bodega_id = c.bodega_id AND v.version > c.version
                       AND (c.siguiente IS NULL OR v.version < c.siguiente)
                       AND c.en > v.hora + interval '5 minutes'
          JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                             AND l.producto_id = c.producto_id AND l.movimiento_id IS NOT NULL
    ), planes AS MATERIALIZED (
        SELECT id AS bodega_id, (fila ->> 'suscripcion_en')::timestamptz AS movido,
               (fila ->> 'solo_ver_desde')::timestamptz AS desde
          FROM bodegas b, LATERAL (SELECT to_jsonb(b) AS fila) AS f)
    SELECT concat(right(v.bodega_id::text, 1), '|', right(v.id::text, 2), ': ', falla.dice)
      FROM ventas v
      LEFT JOIN tras_contar t ON t.bodega_id = v.bodega_id AND t.id = v.id
      JOIN planes p ON p.bodega_id = v.bodega_id,
           LATERAL (
               SELECT v.recibida_en - greatest(v.reloj_celular - v.hora_celular, interval '0')
                      - p.desde - interval '5 minutes' AS pasada,
                      'en_solo_ver' = ANY (v.marcas) AS puesta) AS s,
           LATERAL (
               SELECT count(*) AS cuantas, coalesce(sum(importe), 0) AS suma,
                      array_agg(numero::int ORDER BY numero) AS numeros,
                      count(*) FILTER (WHERE movimiento_id IS NULL AND modo <> 'otro')
                          AS sin_mover,
                      count(*) FILTER (WHERE precio <> precio_catalogo) AS con_otro_precio
                 FROM venta_lineas l
                WHERE l.bodega_id = v.bodega_id AND l.venta_id = v.id) AS l,
           LATERAL (
               SELECT array_remove(ARRAY[
                          CASE WHEN CASE WHEN p.desde IS NULL THEN false
                                         WHEN p.movido > v.recibida_en THEN s.puesta
                                         WHEN p.desde > v.recibida_en THEN false
                                         WHEN s.pasada <= interval '0' THEN false
                                         WHEN s.pasada <= interval '2 minutes' THEN s.puesta
                                         ELSE true END THEN 'en_solo_ver' END,
                          CASE WHEN l.sin_mover > 0 THEN 'forma_cambiada' END,
                          CASE WHEN greatest(v.hora - v.hora_celular, v.hora_celular - v.hora)
                                    > interval '5 minutes' THEN 'hora_corregida' END,
                          CASE WHEN t.id IS NOT NULL THEN 'llego_tras_contar' END,
                          CASE WHEN l.con_otro_precio > 0 THEN 'precio_distinto' END,
                          CASE WHEN v.total_declarado <> v.total THEN 'total_distinto' END,
                          CASE WHEN v.cierre IS NOT NULL THEN 'tras_un_cierre' END],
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
           IS DISTINCT FROM ('venta', l.producto_id, l.modo IN ('peso', 'monto'), -l.cantidad)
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

    /// Una venta con Yape, sin costo y al precio del catálogo, con sus filas puestas una a una por
    /// `mb_tienda`: así lo que no prueba la venta no depende de `Escritura::vender`. Lo que ya se
    /// vende de la otra forma no mueve stock.
    pub async fn sembrar_venta<L: Linea>(&self, quien: Quien, id: Option<u128>, lineas: &[L]) {
        let lineas: Vec<LineaVendida> = lineas.iter().map(|l| l.vendida()).collect();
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
        let monto: i64 = lineas.iter().map(|l| l.importe.en_centimos()).sum();
        let de: Vec<DeProducto> = lineas.iter().filter_map(|l| l.de).collect();
        let productos: Vec<Uuid> = de.iter().map(|de| de.id).collect();
        let por_kilo: Vec<bool> = de.iter().map(|de| de.modo != Modo::Unidad).collect();
        let venta: Uuid = sqlx::query(
            "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                 redondeo, total, total_declarado, hora_celular, reloj_celular,
                                 hora, marcas, version)
             SELECT id, coalesce($1, gen_random_uuid()), $2, $3, 'yape_plin', $4, 0, $4, $4, now(),
                    now(), now(),
                    CASE WHEN EXISTS (SELECT FROM productos p
                                        JOIN unnest($5, $6) AS l (id, por_kilo) ON l.id = p.id
                                       WHERE (p.se_vende_por = 'kilo') <> l.por_kilo)
                         THEN ARRAY['forma_cambiada'] ELSE '{}' END,
                    version FROM bodegas
             RETURNING id",
        )
        .bind(id.map(Uuid::from_u128))
        .bind(quien.usuario)
        .bind(quien.dispositivo)
        .bind(monto)
        .bind(&productos)
        .bind(&por_kilo)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
        .get(0);
        for (numero, linea) in (1_i16..).zip(&lineas) {
            let importe = linea.importe.en_centimos();
            let Some(de) = linea.de else {
                sqlx::query(
                    "INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
                     SELECT id, $1, $2, 'Otro monto', 'otro', $3 FROM bodegas",
                )
                .bind(venta)
                .bind(numero)
                .bind(importe)
                .execute(&mut *tx)
                .await
                .unwrap();
                continue;
            };
            let movimiento: Option<Uuid> = sqlx::query(
                "INSERT INTO movimientos_stock
                     (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
                 SELECT b.id, p.id, 'venta', $4, $2, b.version, $3
                   FROM bodegas b, productos p WHERE p.id = $1 AND (p.se_vende_por = 'kilo') = $4
                 RETURNING id",
            )
            .bind(de.id)
            .bind(-de.cantidad)
            .bind(quien.usuario)
            .bind(de.modo != Modo::Unidad)
            .fetch_optional(&mut *tx)
            .await
            .unwrap()
            .map(|fila| fila.get(0));
            sqlx::query(
                "INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo,
                                           cantidad, precio, precio_catalogo, importe,
                                           movimiento_id)
                 SELECT bodega_id, $1, $2, id, nombre, $7, $3, $4,
                        CASE WHEN $5 IS NOT NULL THEN $4 END, $8, $5
                   FROM productos WHERE id = $6",
            )
            .bind(venta)
            .bind(numero)
            .bind(de.cantidad)
            .bind(de.precio.en_centimos())
            .bind(movimiento)
            .bind(de.id)
            .bind(match de.modo {
                Modo::Unidad => "unidad",
                Modo::Peso => "peso",
                Modo::Monto => "monto",
            })
            .bind(importe)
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
    /// donde `cambio` es el de su fila del libro, por versión y número. `-` donde está vacío.
    pub async fn lineas(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(l.bodega_id::text, 1), right(l.venta_id::text, 2),
                              l.numero, coalesce(right(l.producto_id::text, 2), '-'), l.nombre,
                              l.modo, coalesce(l.cantidad::text, '-'),
                              coalesce(l.precio::text, '-'), coalesce(l.precio_catalogo::text, '-'),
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
