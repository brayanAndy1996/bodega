//! Clientes de una bodega y la cuenta de cada uno (spec 010, ADR 0006 y 0007).

use std::fmt;

use dominio::acceso::Celular;
use dominio::clientes::NombreCliente;
use dominio::ventas::Medio;
use uuid::Uuid;

use crate::productos::PAGINA;
use crate::ventas::nombre_del_medio;
use crate::{Accion, Detalle, Escritura, Lectura, Quien};

/// Cuántos movimientos lleva cada respuesta de [`Lectura::cuenta_de`].
pub const MOVIMIENTOS_POR_PAGINA: i64 = 50;

/// Fila de `clientes`.
#[derive(Clone, PartialEq, Eq)]
pub struct Cliente {
    pub id: Uuid,
    pub nombre: String,
    /// 9 cifras.
    pub celular: Option<String>,
    /// En céntimos. La mueve la base, igual que `ultima_vez`.
    pub deuda: i64,
    /// Milisegundos desde 1970.
    pub ultima_vez: Option<i64>,
    pub version: i64,
    pub edicion: i32,
}

// A mano: el nombre y el celular no deben llegar a un registro ni al mensaje de una prueba.
impl fmt::Debug for Cliente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cliente")
            .field("id", &self.id)
            .field("deuda", &self.deuda)
            .field("version", &self.version)
            .field("edicion", &self.edicion)
            .finish_non_exhaustive()
    }
}

/// Lo que una persona escribió de un cliente.
#[derive(Clone, Copy)]
pub struct DatosCliente<'a> {
    pub id: Uuid,
    pub nombre: &'a NombreCliente,
    pub celular: Option<&'a Celular>,
}

/// Qué pasó al crear o corregir. Solo con `Creado` y `Corregido` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum ClienteGuardado {
    Creado(Cliente),
    Corregido(Cliente),
    /// Ya estaba guardado así: es el mismo pedido otra vez.
    Igual(Cliente),
    /// Se quiso crear con un identificador que ya tiene otros datos. Va el de ahora.
    YaGuardado(Cliente),
    /// Se quiso corregir y la edición no es la actual. Va el de ahora.
    Cambiado(Cliente),
    /// Se quiso corregir uno que esta bodega no tiene.
    NoExiste,
}

/// Un cliente con una página de sus movimientos, del más nuevo al más antiguo.
#[derive(Debug, PartialEq, Eq)]
pub struct CuentaDeCliente {
    pub cliente: Cliente,
    pub movimientos: Vec<DeCuenta>,
    pub hay_mas: bool,
}

/// Un fiado o un pago de `movimientos_cuenta`. Los redondeos y las anulaciones no salen sueltos:
/// van en la fila que tocan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeCuenta {
    pub id: Uuid,
    pub tipo: TipoDeCuenta,
    /// Milisegundos desde 1970.
    pub hora: i64,
    /// En céntimos. En un pago, lo que entregó, bajo cero.
    pub cambio: i64,
    pub venta: Option<Uuid>,
    /// Con qué pagó. Nunca `Fiado`; vacío en un fiado.
    pub medio: Option<Medio>,
    /// En céntimos: lo que se le perdonó en ese pago y sigue valiendo.
    pub redondeo: i64,
    /// Cuándo se anuló: milisegundos desde 1970.
    pub anulado: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoDeCuenta {
    Fiado,
    Pago,
}

impl TipoDeCuenta {
    /// El tipo, como se guarda. `None` si no es ninguno de estos.
    fn leer(nombre: &str) -> Option<Self> {
        if nombre == "fiado" {
            Some(TipoDeCuenta::Fiado)
        } else if nombre == "pago" {
            Some(TipoDeCuenta::Pago)
        } else {
            None
        }
    }
}

/// Un movimiento como sale de la base.
struct FilaDeCuenta {
    cliente_id: Uuid,
    id: Uuid,
    tipo: String,
    hora: i64,
    cambio: i64,
    venta_id: Option<Uuid>,
    medio: Option<String>,
    redondeo: i64,
    anulado: Option<i64>,
}

impl FilaDeCuenta {
    /// `None` si no es un fiado ni un pago, o si su medio no se conoce.
    fn leer(self) -> Option<DeCuenta> {
        let medio = match self.medio {
            Some(nombre) => Some(
                [Medio::Efectivo, Medio::YapePlin, Medio::Tarjeta]
                    .into_iter()
                    .find(|medio| nombre_del_medio(*medio) == nombre)?,
            ),
            None => None,
        };
        Some(DeCuenta {
            id: self.id,
            tipo: TipoDeCuenta::leer(&self.tipo)?,
            hora: self.hora,
            cambio: self.cambio,
            venta: self.venta_id,
            medio,
            redondeo: self.redondeo,
            anulado: self.anulado,
        })
    }
}

impl DatosCliente<'_> {
    /// Si ese cliente ya está guardado así.
    fn es(&self, cliente: &Cliente) -> bool {
        self.nombre.texto() == cliente.nombre
            && self.celular.map(Celular::cifras) == cliente.celular.as_deref()
    }
}

impl Lectura {
    /// Los clientes que cambiaron después de `version`, en ese orden, y si falta pedir más. Igual
    /// que [`Lectura::productos_desde`], también en el tamaño de la página.
    pub async fn clientes_desde(
        &mut self,
        version: i64,
    ) -> Result<(Vec<Cliente>, bool), sqlx::Error> {
        let clientes = sqlx::query_as!(
            Cliente,
            "SELECT id, nombre, celular, deuda,
                    floor(extract(epoch FROM ultima_vez) * 1000)::bigint AS ultima_vez,
                    version, edicion
               FROM clientes WHERE bodega_id = $1 AND version > $2
              ORDER BY version FETCH FIRST $3 ROWS WITH TIES",
            self.bodega,
            version,
            PAGINA
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let hay_mas = i64::try_from(clientes.len()).is_ok_and(|van| van >= PAGINA);
        Ok((clientes, hay_mas))
    }

    pub(crate) async fn cliente(&mut self, id: Uuid) -> Result<Option<Cliente>, sqlx::Error> {
        sqlx::query_as!(
            Cliente,
            "SELECT id, nombre, celular, deuda,
                    floor(extract(epoch FROM ultima_vez) * 1000)::bigint AS ultima_vez,
                    version, edicion
               FROM clientes WHERE bodega_id = $1 AND id = $2",
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await
    }

    /// La cuenta de un cliente. Con `despues_de`, los movimientos que siguen a ese.
    ///
    /// `None` si la bodega no tiene ese cliente o `despues_de` no es de su cuenta.
    pub async fn cuenta_de(
        &mut self,
        cliente: Uuid,
        despues_de: Option<Uuid>,
    ) -> Result<Option<CuentaDeCliente>, sqlx::Error> {
        let sigue = sqlx::query_scalar!(
            r#"SELECT $3::uuid IS NULL
                      OR EXISTS (SELECT FROM movimientos_cuenta
                                  WHERE bodega_id = $1 AND cliente_id = $2 AND id = $3
                                    AND tipo IN ('fiado', 'pago')) AS "sigue!""#,
            self.bodega,
            cliente,
            despues_de
        )
        .fetch_one(&mut *self.tx)
        .await?;
        let Some(cliente) = self.cliente(cliente).await?.filter(|_| sigue) else {
            return Ok(None);
        };
        // Se sigue por la hora entera: la que se responde va sin sus microsegundos. Se pide una de
        // más, para saber si falta otra página.
        let mut filas = sqlx::query_as!(
            FilaDeCuenta,
            r#"SELECT m.cliente_id, m.id, m.tipo,
                      floor(extract(epoch FROM m.hora) * 1000)::bigint AS "hora!",
                      m.cambio, m.venta_id, m.medio,
                      CASE WHEN dr.id IS NULL THEN coalesce(-r.cambio, 0) ELSE 0 END AS "redondeo!",
                      floor(extract(epoch FROM d.en) * 1000)::bigint AS anulado
                 FROM movimientos_cuenta m
                 LEFT JOIN movimientos_cuenta d ON d.bodega_id = m.bodega_id AND d.anula = m.id
                 LEFT JOIN movimientos_cuenta r ON r.bodega_id = m.bodega_id AND r.de_pago = m.id
                 LEFT JOIN movimientos_cuenta dr ON dr.bodega_id = r.bodega_id AND dr.anula = r.id
                WHERE m.bodega_id = $1 AND m.cliente_id = $2 AND m.tipo IN ('fiado', 'pago')
                  AND ($3::uuid IS NULL
                       OR (m.hora, m.id) < (SELECT hora, id FROM movimientos_cuenta
                                             WHERE bodega_id = $1 AND id = $3))
                ORDER BY m.hora DESC, m.id DESC LIMIT $4"#,
            self.bodega,
            cliente.id,
            despues_de,
            MOVIMIENTOS_POR_PAGINA + 1
        )
        .fetch_all(&mut *self.tx)
        .await?;
        let hay_mas = i64::try_from(filas.len()).is_ok_and(|van| van > MOVIMIENTOS_POR_PAGINA);
        if hay_mas {
            filas.pop();
        }
        let movimientos = filas
            .into_iter()
            .map(FilaDeCuenta::leer)
            .collect::<Option<Vec<_>>>()
            .ok_or(sqlx::Error::RowNotFound)?;
        Ok(Some(CuentaDeCliente {
            cliente,
            movimientos,
            hay_mas,
        }))
    }

    /// De quién es un movimiento de la bodega y cómo está. La fila va vacía si es un redondeo o una
    /// anulación: esos no se ven sueltos. `None` si ese identificador no se ha usado.
    pub(crate) async fn movimiento(
        &mut self,
        id: Uuid,
    ) -> Result<Option<(Uuid, Option<DeCuenta>)>, sqlx::Error> {
        let fila = sqlx::query_as!(
            FilaDeCuenta,
            r#"SELECT m.cliente_id, m.id, m.tipo,
                      floor(extract(epoch FROM m.hora) * 1000)::bigint AS "hora!",
                      m.cambio, m.venta_id, m.medio,
                      CASE WHEN dr.id IS NULL THEN coalesce(-r.cambio, 0) ELSE 0 END AS "redondeo!",
                      floor(extract(epoch FROM d.en) * 1000)::bigint AS anulado
                 FROM movimientos_cuenta m
                 LEFT JOIN movimientos_cuenta d ON d.bodega_id = m.bodega_id AND d.anula = m.id
                 LEFT JOIN movimientos_cuenta r ON r.bodega_id = m.bodega_id AND r.de_pago = m.id
                 LEFT JOIN movimientos_cuenta dr ON dr.bodega_id = r.bodega_id AND dr.anula = r.id
                WHERE m.bodega_id = $1 AND m.id = $2"#,
            self.bodega,
            id
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        Ok(fila.map(|fila| (fila.cliente_id, fila.leer())))
    }
}

impl Escritura {
    /// Un cliente nuevo. Lo anota en la bitácora sin su nombre.
    pub async fn crear_cliente(
        &mut self,
        quien: Quien,
        datos: DatosCliente<'_>,
    ) -> Result<ClienteGuardado, sqlx::Error> {
        if let Some(ahora) = self.cliente(datos.id).await? {
            return Ok(if datos.es(&ahora) {
                ClienteGuardado::Igual(ahora)
            } else {
                ClienteGuardado::YaGuardado(ahora)
            });
        }
        // La versión es la de la bodega, que esta transacción ya subió y tiene tomada.
        sqlx::query!(
            "INSERT INTO clientes (bodega_id, id, nombre, celular, version)
             SELECT $1, $2, $3, $4, version FROM bodegas WHERE id = $1",
            self.0.bodega,
            datos.id,
            datos.nombre.texto(),
            datos.celular.map(Celular::cifras)
        )
        .execute(&mut *self.0.tx)
        .await?;
        let creado = self
            .cliente_anotado(quien, Accion::ClienteCreado, datos.id)
            .await?;
        Ok(ClienteGuardado::Creado(creado))
    }

    /// Corrige su nombre y su celular. La bitácora dice que cambió, no qué decía (RF-108).
    pub async fn corregir_cliente(
        &mut self,
        quien: Quien,
        datos: DatosCliente<'_>,
        edicion: i32,
    ) -> Result<ClienteGuardado, sqlx::Error> {
        let Some(ahora) = self.cliente(datos.id).await? else {
            return Ok(ClienteGuardado::NoExiste);
        };
        if datos.es(&ahora) {
            return Ok(ClienteGuardado::Igual(ahora));
        }
        if edicion != ahora.edicion {
            return Ok(ClienteGuardado::Cambiado(ahora));
        }
        sqlx::query!(
            "UPDATE clientes c
                SET nombre = $3, celular = $4, version = b.version, edicion = c.edicion + 1
               FROM bodegas b
              WHERE b.id = $1 AND c.bodega_id = $1 AND c.id = $2",
            self.0.bodega,
            datos.id,
            datos.nombre.texto(),
            datos.celular.map(Celular::cifras)
        )
        .execute(&mut *self.0.tx)
        .await?;
        let corregido = self
            .cliente_anotado(quien, Accion::ClienteCorregido, datos.id)
            .await?;
        Ok(ClienteGuardado::Corregido(corregido))
    }

    /// El cliente como está ahora, con lo que esta transacción ya cambió. `None` si no es de aquí.
    pub async fn cliente(&mut self, id: Uuid) -> Result<Option<Cliente>, sqlx::Error> {
        self.0.cliente(id).await
    }

    /// Anota lo que se le hizo a un cliente y lo lee como quedó.
    async fn cliente_anotado(
        &mut self,
        quien: Quien,
        accion: Accion,
        id: Uuid,
    ) -> Result<Cliente, sqlx::Error> {
        let detalle = Detalle {
            objeto: Some(id),
            ..Detalle::default()
        };
        self.anotar(quien, accion, detalle).await?;
        self.cliente(id).await?.ok_or(sqlx::Error::RowNotFound)
    }
}
