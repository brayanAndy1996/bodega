//! Ventas: el libro, sus líneas y lo que mueven en el stock (ADR 0005, 0006 y 0007).

use std::collections::HashMap;

use dominio::horas::{Momento, Relojes, en_solo_ver};
use dominio::stock::{Compra, costo_de};
use dominio::ventas::{Cuenta, Medio};
use dominio::{Costo, Dinero};
use uuid::Uuid;

use crate::{Escritura, Lectura, Producto, Quien};

/// Cuántas marcadas `en_solo_ver` entran mientras dura «Solo ver»: cinco celulares con la cola llena. Las
/// demás esperan en el celular.
const MARCADAS_EN_SOLO_VER: i64 = 2_500;

/// Una venta que ya ocurrió.
#[derive(Clone, Copy, Debug)]
pub struct Venta<'a> {
    /// Lo crea el celular: repetirlo no guarda otra.
    pub id: Uuid,
    pub lineas: &'a [LineaVendida],
    pub pago: Pago,
    /// Lo que recalculó el servidor con esas líneas y ese medio: es lo que vale.
    pub cuenta: Cuenta,
    /// Lo que dijo el celular.
    pub total_declarado: Dinero,
    /// Milisegundos desde 1970: cuándo se confirmó y cuándo se envió, según el celular.
    pub hora: i64,
    pub reloj: i64,
    /// Cuándo se hizo, según el servidor. `None`: fuera de plazo.
    pub momento: Option<Momento>,
    /// Cuándo llegó, según el servidor. Con las dos de arriba dice si se hizo en «Solo ver».
    pub ahora: i64,
    /// La persona de la sesión que la envía. Se guarda si no es la que vendió.
    pub entrego: Uuid,
}

/// Una línea de la venta, con su importe ya calculado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineaVendida {
    /// `None` es «Otro monto»: un importe sin producto.
    pub de: Option<DeProducto>,
    pub importe: Dinero,
}

/// Fila de `venta_lineas`, con lo que se vendió.
pub(crate) struct LineaGuardada {
    pub modo: String,
    pub producto_id: Option<Uuid>,
    pub cantidad: Option<i64>,
    pub precio: Option<i64>,
    pub importe: i64,
}

impl From<LineaGuardada> for LineaVendida {
    fn from(fila: LineaGuardada) -> Self {
        Self {
            de: Modo::leer(&fila.modo).and_then(|modo| {
                Some(DeProducto {
                    id: fila.producto_id?,
                    modo,
                    cantidad: fila.cantidad?,
                    precio: Dinero::centimos(fila.precio?),
                })
            }),
            importe: Dinero::centimos(fila.importe),
        }
    }
}

/// Lo que se llevó el cliente de un producto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeProducto {
    pub id: Uuid,
    pub modo: Modo,
    /// Unidades, o gramos si es por peso o por monto.
    pub cantidad: i64,
    /// El que se cobró, por unidad o por kilo.
    pub precio: Dinero,
}

/// Cómo se vendió. 571 g y «2 soles» de papa a S/ 3.50 dan los mismos números y no son lo mismo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    Unidad,
    Peso,
    Monto,
}

impl Modo {
    /// El modo, como se guarda. «Otro monto» no tiene: no es de ningún producto.
    fn nombre(self) -> &'static str {
        match self {
            Modo::Unidad => "unidad",
            Modo::Peso => "peso",
            Modo::Monto => "monto",
        }
    }

    fn leer(nombre: &str) -> Option<Self> {
        [Modo::Unidad, Modo::Peso, Modo::Monto]
            .into_iter()
            .find(|modo| modo.nombre() == nombre)
    }

    /// Si va con un producto que se vende por kilo.
    fn por_kilo(self) -> bool {
        self != Modo::Unidad
    }
}

/// El medio, como se guarda en una venta y en un pago.
pub(crate) fn nombre_del_medio(medio: Medio) -> &'static str {
    match medio {
        Medio::Efectivo => "efectivo",
        Medio::YapePlin => "yape_plin",
        Medio::Tarjeta => "tarjeta",
        Medio::Fiado => "fiado",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pago {
    Efectivo {
        paga_con: Dinero,
    },
    YapePlin,
    Tarjeta,
    /// Se anota en la cuenta de ese cliente.
    Fiado {
        cliente: Uuid,
    },
}

impl Pago {
    pub fn medio(self) -> Medio {
        match self {
            Pago::Efectivo { .. } => Medio::Efectivo,
            Pago::YapePlin => Medio::YapePlin,
            Pago::Tarjeta => Medio::Tarjeta,
            Pago::Fiado { .. } => Medio::Fiado,
        }
    }

    /// El medio, como se guarda.
    fn nombre(self) -> &'static str {
        nombre_del_medio(self.medio())
    }

    /// El pago como se guardó. `None` si no es ninguno de estos.
    pub(crate) fn leer(medio: &str, paga_con: Option<i64>, cliente: Option<Uuid>) -> Option<Self> {
        let pago = match (paga_con, cliente) {
            (Some(paga_con), None) => Some(Pago::Efectivo {
                paga_con: Dinero::centimos(paga_con),
            }),
            (None, Some(cliente)) => Some(Pago::Fiado { cliente }),
            (None, None) => [Pago::YapePlin, Pago::Tarjeta]
                .into_iter()
                .find(|pago| pago.nombre() == medio),
            (Some(_), Some(_)) => None,
        };
        pago.filter(|pago| pago.nombre() == medio)
    }

    fn paga_con(self) -> Option<i64> {
        match self {
            Pago::Efectivo { paga_con } => Some(paga_con.en_centimos()),
            Pago::YapePlin | Pago::Tarjeta | Pago::Fiado { .. } => None,
        }
    }

    /// A quién se le fió.
    pub fn cliente(self) -> Option<Uuid> {
        match self {
            Pago::Fiado { cliente } => Some(cliente),
            Pago::Efectivo { .. } | Pago::YapePlin | Pago::Tarjeta => None,
        }
    }
}

/// Qué pasó al guardar una venta. Solo con `Nueva` hay cambios que confirmar.
///
/// Los productos van como están ahora, una vez cada uno, en el orden de las líneas.
#[derive(Debug, PartialEq, Eq)]
pub enum Vendido {
    Nueva(Vec<Producto>),
    /// El mismo pedido otra vez. `total` es el que se guardó.
    Repetida {
        total: Dinero,
        productos: Vec<Producto>,
    },
    /// Se hizo cuando ya no se podía vender, y habían pasado más de 3 días.
    FueraDePlazo,
    /// Se hizo más de 3 días después de quedar la bodega en «Solo ver».
    TardeEnSoloVer,
    /// Ya llegaron demasiadas hechas en «Solo ver»: tiene que esperar en el celular.
    EnEspera,
    /// Ese identificador ya es de otra venta.
    YaGuardada,
    /// La bodega no tiene alguno de los productos.
    NoExiste,
    /// Se fió a un cliente que la bodega no tiene.
    ClienteNoExiste,
}

/// Una venta ya guardada, con lo que se compara al repetirla.
struct Guardada {
    medio: String,
    paga_con: Option<i64>,
    cliente_id: Option<Uuid>,
    total: i64,
    total_declarado: i64,
    hora_celular: i64,
}

impl Guardada {
    /// Sin mirar `reloj`, que cambia en cada intento. Las líneas se comparan aparte.
    fn es(&self, venta: &Venta<'_>) -> bool {
        self.medio == venta.pago.nombre()
            && self.paga_con == venta.pago.paga_con()
            && self.cliente_id == venta.pago.cliente()
            && self.total_declarado == venta.total_declarado.en_centimos()
            && self.hora_celular == venta.hora
    }
}

impl Lectura {
    async fn venta_guardada(&mut self, id: Uuid) -> Result<Option<Guardada>, sqlx::Error> {
        sqlx::query_as!(
            Guardada,
            r#"SELECT medio, paga_con, cliente_id, total, total_declarado,
                      round(extract(epoch FROM hora_celular) * 1000)::bigint AS "hora_celular!"
                 FROM ventas WHERE bodega_id = $1 AND id = $2"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await
    }

    async fn lineas_guardadas(&mut self, venta: Uuid) -> Result<Vec<LineaVendida>, sqlx::Error> {
        let filas = sqlx::query_as!(
            LineaGuardada,
            "SELECT modo, producto_id, cantidad, precio, importe
               FROM venta_lineas
              WHERE bodega_id = $1 AND venta_id = $2 ORDER BY numero",
            self.bodega,
            venta
        )
        .fetch_all(&mut *self.tx)
        .await?;
        Ok(filas.into_iter().map(LineaVendida::from).collect())
    }

    /// Si la última vez que alguien contó o corrigió alguno fue más de 5 minutos después de esa hora.
    /// Todo lo que ya está en el libro llegó antes que la venta que se guarda.
    async fn se_conto_despues(
        &mut self,
        productos: &[Uuid],
        hora: i64,
    ) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM unnest($2::uuid[]) AS p (id),
                                   LATERAL (SELECT en FROM movimientos_stock
                                             WHERE bodega_id = $1 AND producto_id = p.id
                                               AND motivo NOT IN ('al_recibir', 'cambio_de_forma')
                                               AND motivo <> 'al_crear'
                                             ORDER BY version DESC LIMIT 1) AS ultimo
                               WHERE ultimo.en > timestamptz 'epoch'
                                                 + $3::bigint * interval '1 millisecond'
                                                 + interval '5 minutes') AS "despues!""#,
            self.bodega,
            productos,
            hora
        )
        .fetch_one(&mut *self.tx)
        .await
    }

    /// Cuántas marcadas `en_solo_ver` llegaron desde que empezó. Se buscan entre las marcadas, que tienen
    /// su índice, y no entre todas las ventas.
    async fn llegadas_en_solo_ver(&mut self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT count(*) AS "van!" FROM ventas
                WHERE bodega_id = $1 AND marcas <> '{}' AND 'en_solo_ver' = ANY (marcas)
                  AND recibida_en >= (SELECT solo_ver_desde FROM bodegas WHERE id = $1)"#,
            self.bodega
        )
        .fetch_one(&mut *self.tx)
        .await
    }

    /// Lo último que se pagó por cada producto, contado como se vendió: la clave es el producto y si
    /// va por kilo. Sin costo conocido, no va.
    async fn costos_de(
        &mut self,
        vendidos: &[DeProducto],
    ) -> Result<HashMap<(Uuid, bool), Compra>, sqlx::Error> {
        let productos: Vec<Uuid> = vendidos.iter().map(|de| de.id).collect();
        let formas: Vec<bool> = vendidos.iter().map(|de| de.modo.por_kilo()).collect();
        let filas = sqlx::query!(
            r#"SELECT p.id AS "producto!", p.por_kilo AS "por_kilo!", c.pagado, c.cantidad
                 FROM unnest($2::uuid[], $3::boolean[]) AS p (id, por_kilo),
                      LATERAL (SELECT pagado, cantidad FROM costos
                                WHERE bodega_id = $1 AND producto_id = p.id
                                  AND por_kilo = p.por_kilo
                                ORDER BY version DESC LIMIT 1) AS c"#,
            self.bodega,
            &productos,
            &formas
        )
        .fetch_all(&mut *self.tx)
        .await?;
        Ok(filas
            .into_iter()
            .map(|fila| {
                let compra = Compra {
                    pagado: Costo::centimos(fila.pagado),
                    cantidad: fila.cantidad,
                };
                ((fila.producto, fila.por_kilo), compra)
            })
            .collect())
    }
}

/// Por qué tiene que mirarla el dueño.
fn marcas(
    venta: &Venta<'_>,
    momento: Momento,
    productos: &[Producto],
    tras_contar: bool,
    en_solo_ver: bool,
) -> Vec<String> {
    let otro_total = venta.total_declarado != venta.cuenta.total;
    // Cada línea que tiene producto, con su producto como está ahora.
    let pares = || {
        let de_producto = venta.lineas.iter().filter_map(|linea| linea.de);
        de_producto.filter_map(|de| Some((de, productos.iter().find(|p| p.id == de.id)?)))
    };
    let otra_forma = pares().any(|(de, p)| p.por_kilo != de.modo.por_kilo());
    // El precio de un kilo no se compara con el de una unidad.
    let otro_precio = pares()
        .any(|(de, p)| p.por_kilo == de.modo.por_kilo() && p.precio != de.precio.en_centimos());
    [
        (otro_total, "total_distinto"),
        (otro_precio, "precio_distinto"),
        (otra_forma, "forma_cambiada"),
        (momento.corregida, "hora_corregida"),
        (momento.cierre.is_some(), "tras_un_cierre"),
        (tras_contar, "llego_tras_contar"),
        (en_solo_ver, "en_solo_ver"),
    ]
    .into_iter()
    .filter(|(pasa, _)| *pasa)
    .map(|(_, marca)| marca.to_owned())
    .collect()
}

/// Un dato de cada línea, vacío en «Otro monto».
fn columna<T>(lineas: &[LineaVendida], dato: fn(DeProducto) -> T) -> Vec<Option<T>> {
    lineas.iter().map(|linea| linea.de.map(dato)).collect()
}

impl Escritura {
    /// Guarda la venta, sus líneas y lo que mueven en el stock (`valores.md`, «Al llegar»).
    pub async fn vender(&mut self, quien: Quien, venta: Venta<'_>) -> Result<Vendido, sqlx::Error> {
        let vendidos: Vec<DeProducto> = venta.lineas.iter().filter_map(|linea| linea.de).collect();
        let ids: Vec<Uuid> = vendidos.iter().map(|de| de.id).collect();
        if let Some(guardada) = self.0.venta_guardada(venta.id).await? {
            let igual =
                guardada.es(&venta) && self.0.lineas_guardadas(venta.id).await? == venta.lineas;
            return Ok(if igual {
                Vendido::Repetida {
                    total: Dinero::centimos(guardada.total),
                    productos: self.0.productos_de(&ids).await?,
                }
            } else {
                Vendido::YaGuardada
            });
        }
        let Some(momento) = venta.momento else {
            return Ok(Vendido::FueraDePlazo);
        };
        let relojes = Relojes {
            al_vender: venta.hora,
            al_enviar: venta.reloj,
            ahora: venta.ahora,
        };
        let en_solo_ver = match self.1 {
            Some(desde) => en_solo_ver(relojes, desde),
            None => Some(false),
        };
        let Some(en_solo_ver) = en_solo_ver else {
            return Ok(Vendido::TardeEnSoloVer);
        };
        let productos = self.0.productos_de(&ids).await?;
        if !ids.iter().all(|id| productos.iter().any(|p| p.id == *id)) {
            return Ok(Vendido::NoExiste);
        }
        if let Some(cliente) = venta.pago.cliente()
            && self.cliente(cliente).await?.is_none()
        {
            return Ok(Vendido::ClienteNoExiste);
        }
        // Lo último: solo espera la que de verdad va a entrar. Con el candado, dos no pasan juntas.
        if en_solo_ver && self.0.llegadas_en_solo_ver().await? >= MARCADAS_EN_SOLO_VER {
            return Ok(Vendido::EnEspera);
        }

        // Solo lo que va a restar del stock.
        let restan: Vec<Uuid> = vendidos
            .iter()
            .filter(|de| {
                let mismo = |p: &Producto| p.id == de.id && p.por_kilo == de.modo.por_kilo();
                productos.iter().any(mismo)
            })
            .map(|de| de.id)
            .collect();
        let tras_contar = self.0.se_conto_despues(&restan, momento.hora).await?;
        let marcas = marcas(&venta, momento, &productos, tras_contar, en_solo_ver);
        self.agregar_venta(quien, &venta, momento, &marcas).await?;
        self.agregar_lineas(quien, &venta, &vendidos).await?;
        if venta.pago.cliente().is_some() {
            self.agregar_a_la_cuenta(venta.id).await?;
        }
        // El stock lo movió la base: se lee como quedó.
        Ok(Vendido::Nueva(self.0.productos_de(&ids).await?))
    }

    async fn agregar_venta(
        &mut self,
        quien: Quien,
        venta: &Venta<'_>,
        momento: Momento,
        marcas: &[String],
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                  total_declarado, paga_con, cliente_id, hora_celular, reloj_celular, hora, cierre,
                  marcas, entrego_id, version)
             SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11,
                    timestamptz 'epoch' + $12::bigint * interval '1 millisecond',
                    timestamptz 'epoch' + $13::bigint * interval '1 millisecond',
                    timestamptz 'epoch' + $14::bigint * interval '1 millisecond',
                    timestamptz 'epoch' + $15::bigint * interval '1 millisecond',
                    $16, $17, version
               FROM bodegas WHERE id = $1",
            self.0.bodega,
            venta.id,
            quien.usuario,
            quien.dispositivo,
            venta.pago.nombre(),
            venta.cuenta.monto_exacto.en_centimos(),
            venta.cuenta.redondeo.en_centimos(),
            venta.cuenta.total.en_centimos(),
            venta.total_declarado.en_centimos(),
            venta.pago.paga_con(),
            venta.pago.cliente(),
            venta.hora,
            venta.reloj,
            momento.hora,
            momento.cierre,
            marcas,
            (venta.entrego != quien.usuario).then_some(venta.entrego)
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }

    /// Lo fiado, en la cuenta del cliente. Se copia de la venta ya guardada y no del pedido: así el
    /// cliente, el monto y la hora no pueden ser otros. La deuda la mueve la base.
    async fn agregar_a_la_cuenta(&mut self, venta: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO movimientos_cuenta
                 (bodega_id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)
             SELECT bodega_id, cliente_id, 'fiado', id, total, hora, version, usuario_id
               FROM ventas WHERE bodega_id = $1 AND id = $2",
            self.0.bodega,
            venta
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }

    /// Las líneas y sus filas del libro, en una sola orden. Lo que ahora se vende de otra
    /// forma no mueve stock ni tiene precio con qué compararse, y «Otro monto» no tiene producto.
    async fn agregar_lineas(
        &mut self,
        quien: Quien,
        venta: &Venta<'_>,
        vendidos: &[DeProducto],
    ) -> Result<(), sqlx::Error> {
        let compras = self.0.costos_de(vendidos).await?;
        let costos: Vec<Option<i64>> = venta
            .lineas
            .iter()
            .map(|linea| {
                let de = linea.de?;
                let compra = compras.get(&(de.id, de.modo.por_kilo()))?;
                costo_de(de.cantidad, *compra).map(Costo::en_centimos)
            })
            .collect();
        let productos = columna(venta.lineas, |de| de.id);
        let modos = columna(venta.lineas, |de| de.modo.nombre());
        let cantidades = columna(venta.lineas, |de| de.cantidad);
        let precios = columna(venta.lineas, |de| de.precio.en_centimos());
        let importes: Vec<i64> = venta
            .lineas
            .iter()
            .map(|l| l.importe.en_centimos())
            .collect();
        sqlx::query!(
            "WITH lineas AS MATERIALIZED (
                 SELECT l.*, b.version, p.nombre,
                        CASE WHEN f.coincide THEN p.precio END AS precio_catalogo,
                        CASE WHEN f.coincide THEN gen_random_uuid() END AS movimiento_id
                   FROM unnest($3::uuid[], $4::text[], $5::bigint[], $6::bigint[], $7::bigint[],
                               $8::bigint[])
                            WITH ORDINALITY
                            AS l (producto_id, modo, cantidad, precio, importe, costo, numero)
                   JOIN bodegas b ON b.id = $1
                   LEFT JOIN productos p ON p.bodega_id = b.id AND p.id = l.producto_id,
                        LATERAL (SELECT (p.se_vende_por = 'unidad') = (l.modo = 'unidad')
                                     AS coincide) AS f
             ), movimientos AS (
                 INSERT INTO movimientos_stock
                     (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
                 SELECT $1, movimiento_id, producto_id, 'venta', modo <> 'unidad', -cantidad, version,
                        $9
                   FROM lineas WHERE movimiento_id IS NOT NULL
             )
             INSERT INTO venta_lineas
                 (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad, precio,
                  precio_catalogo, importe, costo, movimiento_id)
             SELECT $1, $2, numero, producto_id, coalesce(nombre, 'Otro monto'),
                    coalesce(modo, 'otro'), cantidad, precio, precio_catalogo, importe, costo,
                    movimiento_id
               FROM lineas",
            self.0.bodega,
            venta.id,
            &productos as &[Option<Uuid>],
            &modos as &[Option<&str>],
            &cantidades as &[Option<i64>],
            &precios as &[Option<i64>],
            &importes,
            &costos as &[Option<i64>],
            quien.usuario
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }
}
