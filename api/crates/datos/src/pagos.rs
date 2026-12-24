//! Pagos de lo fiado y su anulación (spec 011, ADR 0007).

use dominio::Dinero;
use dominio::ventas::Medio;
use uuid::Uuid;

use crate::ventas::nombre_del_medio;
use crate::{Cliente, DeCuenta, Escritura, Quien, TipoDeCuenta};

/// Un pago que ya se recibió.
#[derive(Clone, Copy, Debug)]
pub struct PagoDeCliente {
    /// Lo crea el celular: repetirlo no anota otro.
    pub id: Uuid,
    pub cliente: Uuid,
    pub monto: Dinero,
    /// Nunca `Fiado`.
    pub medio: Medio,
}

/// Qué pasó al anotar un pago. Solo con `Nuevo` hay cambios que confirmar. El cliente va como está
/// ahora.
#[derive(Debug, PartialEq, Eq)]
pub enum Pagado {
    Nuevo(DeCuenta, Cliente),
    /// El mismo pedido otra vez. Si alguien lo anuló en medio, sigue anulado.
    Repetido(DeCuenta, Cliente),
    /// Ese identificador ya es de otro movimiento.
    YaGuardado(Cliente),
    MayorQueLaDeuda(Cliente),
    /// La bodega no tiene ese cliente.
    NoExiste,
}

/// Qué pasó al anular un pago. Solo con `Nuevo` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum PagoAnulado {
    Nuevo(DeCuenta, Cliente),
    /// Ya estaba anulado.
    Repetido(DeCuenta, Cliente),
    /// La bodega no tiene ese pago.
    NoExiste,
}

impl Escritura {
    /// Anota el pago y, si con él deja la cuenta en cero, su redondeo (`valores.md`, «Pagar»).
    pub async fn pagar(
        &mut self,
        quien: Quien,
        pago: PagoDeCliente,
    ) -> Result<Pagado, sqlx::Error> {
        let Some(cliente) = self.cliente(pago.cliente).await? else {
            return Ok(Pagado::NoExiste);
        };
        match self.0.movimiento(pago.id).await? {
            Some((de, Some(fila)))
                if de == pago.cliente
                    && fila.tipo == TipoDeCuenta::Pago
                    && fila.cambio == -pago.monto.en_centimos()
                    && fila.medio == Some(pago.medio) =>
            {
                return Ok(Pagado::Repetido(fila, cliente));
            }
            Some(_) => return Ok(Pagado::YaGuardado(cliente)),
            None => {}
        }
        let deuda = Dinero::centimos(cliente.deuda);
        let Some(pagada) = dominio::pagos::pagar(deuda, pago.monto, pago.medio) else {
            return Ok(Pagado::MayorQueLaDeuda(cliente));
        };
        sqlx::query!(
            "INSERT INTO movimientos_cuenta
                 (bodega_id, id, cliente_id, tipo, medio, cambio, hora, version, usuario_id,
                  dispositivo)
             SELECT $1, $2, $3, 'pago', $4, $5, now(), version, $6, $7 FROM bodegas WHERE id = $1",
            self.0.bodega,
            pago.id,
            pago.cliente,
            nombre_del_medio(pago.medio),
            -pago.monto.en_centimos(),
            quien.usuario,
            quien.dispositivo
        )
        .execute(&mut *self.0.tx)
        .await?;
        let redondeo = pagada.redondeo.en_centimos();
        if redondeo > 0 {
            sqlx::query!(
                "INSERT INTO movimientos_cuenta
                     (bodega_id, cliente_id, tipo, de_pago, cambio, hora, version, usuario_id,
                      dispositivo)
                 SELECT bodega_id, cliente_id, 'redondeo', id, $3, hora, version, usuario_id,
                        dispositivo
                   FROM movimientos_cuenta WHERE bodega_id = $1 AND id = $2",
                self.0.bodega,
                pago.id,
                -redondeo
            )
            .execute(&mut *self.0.tx)
            .await?;
        }
        let (fila, cliente) = self.pago_y_cliente(pago.id).await?;
        Ok(Pagado::Nuevo(fila, cliente))
    }

    /// La deuda vuelve. El pago no se borra (`valores.md`, «Anular un pago»).
    pub async fn anular_pago(
        &mut self,
        quien: Quien,
        pago: Uuid,
    ) -> Result<PagoAnulado, sqlx::Error> {
        let anulado = match self.0.movimiento(pago).await? {
            Some((_, Some(fila))) if fila.tipo == TipoDeCuenta::Pago => fila.anulado,
            _ => return Ok(PagoAnulado::NoExiste),
        };
        if anulado.is_none() {
            self.devolver(quien, pago).await?;
        }
        let (fila, cliente) = self.pago_y_cliente(pago).await?;
        Ok(if anulado.is_none() {
            PagoAnulado::Nuevo(fila, cliente)
        } else {
            PagoAnulado::Repetido(fila, cliente)
        })
    }

    /// Devuelve un fiado o un pago que vale, y los redondeos que con eso dejan de valer
    /// (`valores.md`, «Qué redondeo se quita»). La deuda la mueve la base.
    pub(crate) async fn devolver(
        &mut self,
        quien: Quien,
        movimiento: Uuid,
    ) -> Result<(), sqlx::Error> {
        // `vigentes`: lo que vale, con lo que se debía después de cada escritura. `cierre`: la
        // primera, desde la de lo anulado, que dejó la cuenta en cero. `se_va`: lo anulado, su
        // redondeo y el de ese cierre. `perdonado`: lo que suman los redondeos que quedan, del más
        // antiguo al más nuevo; se van también los que pasan de lo que queda fiado.
        // Sin `MATERIALIZED`, PostgreSQL busca el cierre otra vez por cada fila de la cuenta.
        sqlx::query!(
            "WITH anulado AS (
                 SELECT id, cliente_id, version FROM movimientos_cuenta
                  WHERE bodega_id = $1 AND id = $2
             ), vigentes AS (
                 SELECT m.id, m.cliente_id, m.tipo, m.de_pago, m.cambio, m.hora, m.version,
                        sum(m.cambio) OVER (ORDER BY m.version) AS queda
                   FROM anulado a
                   JOIN movimientos_cuenta m ON m.bodega_id = $1 AND m.cliente_id = a.cliente_id
                   LEFT JOIN movimientos_cuenta d ON d.bodega_id = $1 AND d.anula = m.id
                  WHERE m.tipo <> 'anulacion' AND d.id IS NULL
             ), cierre AS MATERIALIZED (
                 SELECT min(v.version) AS version FROM vigentes v, anulado a
                  WHERE v.version >= a.version AND v.queda <= 0
             ), marcados AS (
                 SELECT v.*, (v.id = a.id OR v.de_pago = a.id
                              OR (v.tipo = 'redondeo' AND v.version = c.version)) IS TRUE AS se_va
                   FROM vigentes v, anulado a, cierre c
             ), quedan AS (
                 SELECT id, sum(-cambio) OVER (ORDER BY version) AS perdonado
                   FROM marcados WHERE tipo = 'redondeo' AND NOT se_va
             )
             INSERT INTO movimientos_cuenta
                 (bodega_id, cliente_id, tipo, anula, cambio, hora, version, usuario_id, dispositivo)
             SELECT $1, m.cliente_id, 'anulacion', m.id, -m.cambio, m.hora, b.version, $3, $4
               FROM bodegas b, marcados m
              WHERE b.id = $1
                AND (m.se_va
                     OR m.id IN (SELECT id FROM quedan
                                  WHERE perdonado > (SELECT coalesce(sum(cambio), 0) FROM marcados
                                                      WHERE tipo = 'fiado' AND NOT se_va)))",
            self.0.bodega,
            movimiento,
            quien.usuario,
            quien.dispositivo
        )
        .execute(&mut *self.0.tx)
        .await?;
        Ok(())
    }

    /// Un pago de la bodega y su cliente, como quedaron.
    async fn pago_y_cliente(&mut self, pago: Uuid) -> Result<(DeCuenta, Cliente), sqlx::Error> {
        let Some((de, Some(fila))) = self.0.movimiento(pago).await? else {
            return Err(sqlx::Error::RowNotFound);
        };
        let cliente = self.cliente(de).await?.ok_or(sqlx::Error::RowNotFound)?;
        Ok((fila, cliente))
    }
}
