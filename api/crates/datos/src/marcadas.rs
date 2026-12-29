//! Las ventas que el dueño tiene que mirar, y hasta dónde las miró (spec 014, RF-091).

use dominio::Dinero;
use dominio::horas::TOLERANCIA;
use uuid::Uuid;

use crate::{EnLista, Escritura, Lectura, Pago};

/// Cuántas ventas lleva cada respuesta de [`Lectura::ventas_marcadas`].
pub const MARCADAS_POR_PAGINA: i64 = 20;

/// Las marcadas de la bodega, primero la última que llegó.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marcadas {
    pub ventas: Vec<Marcada>,
    /// Cuántas faltan revisar, entre todas.
    pub nuevas: i64,
    /// La `version` de la última que llegó, o 0.
    pub hasta: i64,
    pub hay_mas: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marcada {
    pub venta: EnLista,
    pub nueva: bool,
    /// En el orden en que está escrito [`PorQue`].
    pub motivos: Vec<PorQue>,
}

/// Por qué está marcada, con lo que hace falta para decirlo. Las horas van en milisegundos desde
/// 1970.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PorQue {
    TrasUnCierre { cierre: i64, despues: bool },
    HoraCorregida { hora_celular: i64 },
    TotalDistinto { declarado: Dinero },
    PrecioDistinto(Varios<ConOtroPrecio>),
    FormaCambiada(Varios<DeOtraForma>),
    LlegoTrasContar(Varios<Contado>),
    EnSoloVer,
}

/// Los primeros tres productos, sin repetir, y cuántos más hay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Varios<T> {
    pub productos: Vec<T>,
    pub mas: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConOtroPrecio {
    pub nombre: String,
    pub por_kilo: bool,
    pub cobrado: Dinero,
    pub catalogo: Dinero,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeOtraForma {
    pub nombre: String,
    /// Como se vendió esa vez.
    pub por_kilo: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contado {
    pub nombre: String,
    pub por_kilo: bool,
    /// Unidades o gramos que restó la venta.
    pub cantidad: i64,
}

fn lleva(marcas: &[String], cual: &str) -> bool {
    marcas.iter().any(|marca| marca == cual)
}

/// Una línea de una venta marcada.
struct Linea {
    venta_id: Uuid,
    /// Vacío en «Otro monto», igual que los dos precios.
    producto_id: Option<Uuid>,
    nombre: String,
    por_kilo: bool,
    cantidad: Option<i64>,
    precio: Option<i64>,
    precio_catalogo: Option<i64>,
    movio_stock: bool,
    /// El último conteo del producto antes de que la venta llegara fue después de la hora de ella.
    contado: bool,
}

/// Junta las filas de un mismo producto en el lugar de la primera, y deja las tres primeras.
fn varios<T>(filas: impl Iterator<Item = (Uuid, T)>, juntar: fn(&mut T, T)) -> Varios<T> {
    let mut productos: Vec<(Uuid, T)> = Vec::new();
    for (id, fila) in filas {
        match productos.iter_mut().find(|(otro, _)| *otro == id) {
            Some((_, primera)) => juntar(primera, fila),
            None => productos.push((id, fila)),
        }
    }
    let total = productos.len();
    let productos: Vec<T> = productos.into_iter().take(3).map(|(_, p)| p).collect();
    Varios {
        mas: (total - productos.len()) as i64,
        productos,
    }
}

fn con_otro_precio(lineas: &[&Linea]) -> Varios<ConOtroPrecio> {
    let filas = lineas.iter().filter_map(|l| {
        let (cobrado, catalogo) = (l.precio?, l.precio_catalogo?);
        let precio = ConOtroPrecio {
            nombre: l.nombre.clone(),
            por_kilo: l.por_kilo,
            cobrado: Dinero::centimos(cobrado),
            catalogo: Dinero::centimos(catalogo),
        };
        (cobrado != catalogo).then_some((l.producto_id?, precio))
    });
    varios(filas, |_, _| {})
}

fn de_otra_forma(lineas: &[&Linea]) -> Varios<DeOtraForma> {
    let filas = lineas.iter().filter(|l| !l.movio_stock).filter_map(|l| {
        let forma = DeOtraForma {
            nombre: l.nombre.clone(),
            por_kilo: l.por_kilo,
        };
        Some((l.producto_id?, forma))
    });
    varios(filas, |_, _| {})
}

fn contados(lineas: &[&Linea]) -> Varios<Contado> {
    let filas = lineas.iter().filter(|l| l.contado).filter_map(|l| {
        let contado = Contado {
            nombre: l.nombre.clone(),
            por_kilo: l.por_kilo,
            cantidad: l.cantidad?,
        };
        Some((l.producto_id?, contado))
    });
    varios(filas, |primera, otra| primera.cantidad += otra.cantidad)
}

impl Lectura {
    /// Las marcadas, o las que siguen a `despues_de`. `None` si la bodega no tiene esa venta.
    pub async fn ventas_marcadas(
        &mut self,
        despues_de: Option<Uuid>,
    ) -> Result<Option<Marcadas>, sqlx::Error> {
        // Va aparte: con el límite ya sabido, la página sale del índice sin recorrer las de antes.
        let ahora = sqlx::query!(
            r#"SELECT b.revisadas_hasta,
                      (SELECT version FROM ventas WHERE bodega_id = $1 AND id = $2) AS antes_de,
                      coalesce((SELECT max(version) FROM ventas
                                 WHERE bodega_id = $1 AND marcas <> '{}'), 0) AS "hasta!"
                 FROM bodegas b WHERE b.id = $1"#,
            self.bodega,
            despues_de
        )
        .fetch_one(&mut *self.tx)
        .await?;
        if despues_de.is_some() && ahora.antes_de.is_none() {
            return Ok(None);
        }
        // Una de más, para saber si falta otra página.
        let mut filas = sqlx::query!(
            r#"SELECT v.id, floor(extract(epoch FROM v.hora) * 1000)::bigint AS "hora!",
                      v.medio, v.paga_con, v.cliente_id, v.total, v.total_declarado, v.marcas,
                      v.version, a.venta_id IS NOT NULL AS "anulada!", l.nombre AS primero,
                      round(extract(epoch FROM v.hora_celular) * 1000)::bigint AS "hora_celular!",
                      floor(extract(epoch FROM v.cierre) * 1000)::bigint AS cierre,
                      (SELECT count(*) FROM venta_lineas
                        WHERE bodega_id = $1 AND venta_id = v.id) AS "lineas!"
                 FROM (SELECT * FROM ventas
                        WHERE bodega_id = $1 AND marcas <> '{}' AND version < $2
                        ORDER BY version DESC LIMIT $3) AS v
                 JOIN venta_lineas l ON l.bodega_id = $1 AND l.venta_id = v.id AND l.numero = 1
                 LEFT JOIN anulaciones a ON a.bodega_id = $1 AND a.venta_id = v.id
                ORDER BY v.version DESC"#,
            self.bodega,
            ahora.antes_de.unwrap_or(i64::MAX),
            MARCADAS_POR_PAGINA + 1
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let hay_mas = i64::try_from(filas.len()).is_ok_and(|van| van > MARCADAS_POR_PAGINA);
        if hay_mas {
            filas.pop();
        }
        let ids: Vec<Uuid> = filas.iter().map(|fila| fila.id).collect();
        let lineas = self.lineas_marcadas(&ids).await?;
        let ventas = filas
            .into_iter()
            .map(|fila| {
                let suyas: Vec<&Linea> = lineas.iter().filter(|l| l.venta_id == fila.id).collect();
                // En el orden en que está escrito `PorQue`.
                let motivos = [
                    fila.cierre.map(|cierre| PorQue::TrasUnCierre {
                        cierre,
                        despues: fila.hora - cierre > TOLERANCIA,
                    }),
                    lleva(&fila.marcas, "hora_corregida").then_some(PorQue::HoraCorregida {
                        hora_celular: fila.hora_celular,
                    }),
                    lleva(&fila.marcas, "total_distinto").then_some(PorQue::TotalDistinto {
                        declarado: Dinero::centimos(fila.total_declarado),
                    }),
                    lleva(&fila.marcas, "precio_distinto")
                        .then(|| PorQue::PrecioDistinto(con_otro_precio(&suyas))),
                    lleva(&fila.marcas, "forma_cambiada")
                        .then(|| PorQue::FormaCambiada(de_otra_forma(&suyas))),
                    lleva(&fila.marcas, "llego_tras_contar")
                        .then(|| PorQue::LlegoTrasContar(contados(&suyas))),
                    lleva(&fila.marcas, "en_solo_ver").then_some(PorQue::EnSoloVer),
                ];
                Some(Marcada {
                    venta: EnLista {
                        id: fila.id,
                        hora: fila.hora,
                        primero: fila.primero,
                        lineas: fila.lineas,
                        medio: Pago::leer(&fila.medio, fila.paga_con, fila.cliente_id)?.medio(),
                        total: Dinero::centimos(fila.total),
                        anulada: fila.anulada,
                    },
                    nueva: fila.version > ahora.revisadas_hasta,
                    motivos: motivos.into_iter().flatten().collect(),
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(sqlx::Error::RowNotFound)?;
        Ok(Some(Marcadas {
            ventas,
            nuevas: self.por_revisar().await?,
            hasta: ahora.hasta,
            hay_mas,
        }))
    }

    /// Las líneas de esas ventas, en su orden. Un conteo solo se busca si la venta lleva la marca.
    async fn lineas_marcadas(&mut self, ventas: &[Uuid]) -> Result<Vec<Linea>, sqlx::Error> {
        sqlx::query_as!(
            Linea,
            r#"SELECT l.venta_id, l.producto_id, l.nombre, l.modo <> 'unidad' AS "por_kilo!",
                      l.cantidad, l.precio, l.precio_catalogo,
                      l.movimiento_id IS NOT NULL AS "movio_stock!",
                      'llego_tras_contar' = ANY (v.marcas) AND l.movimiento_id IS NOT NULL
                      AND coalesce((SELECT m.en FROM movimientos_stock m
                                     WHERE m.bodega_id = l.bodega_id
                                       AND m.producto_id = l.producto_id AND m.version < v.version
                                       AND m.motivo NOT IN ('al_recibir', 'cambio_de_forma')
                                       AND m.motivo <> 'al_crear'
                                     ORDER BY m.version DESC LIMIT 1)
                                   > v.hora + interval '5 minutes', false) AS "contado!"
                 FROM ventas v
                 JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                WHERE v.bodega_id = $1 AND v.id = ANY ($2)
                ORDER BY l.venta_id, l.numero"#,
            self.bodega,
            ventas
        )
        .fetch_all(&mut *self.tx)
        .await
    }

    async fn por_revisar(&mut self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT count(*) AS "nuevas!" FROM ventas
                WHERE bodega_id = $1 AND marcas <> '{}'
                  AND version > (SELECT revisadas_hasta FROM bodegas WHERE id = $1)"#,
            self.bodega
        )
        .fetch_one(&mut *self.tx)
        .await
    }
}

impl Escritura {
    /// El dueño ya miró las que llegaron hasta esa `version`. Nunca vuelve atrás ni pasa de ahora.
    /// Da cuántas faltan revisar.
    pub async fn revisar_marcadas(&mut self, hasta: i64) -> Result<i64, sqlx::Error> {
        sqlx::query!(
            "UPDATE bodegas SET revisadas_hasta = greatest(revisadas_hasta, least($2, version))
              WHERE id = $1",
            self.0.bodega,
            hasta
        )
        .execute(&mut *self.0.tx)
        .await?;
        self.0.por_revisar().await
    }
}
