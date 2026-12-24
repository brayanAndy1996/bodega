//! Pagos de lo fiado en las pruebas: anotarlos, anularlos, lo que responde la cuenta y el libro.

use std::collections::BTreeSet;

use datos::{
    Base, Cliente, DeCuenta, Escritura, Lectura, Pagado, PagoAnulado, PagoDeCliente, Quien,
    TipoDeCuenta,
};
use dominio::Dinero;
use dominio::ventas::Medio;
use uuid::Uuid;

use super::Prueba;
use super::clientes::Escrito;

/// Un pago como lo envía el celular.
#[derive(Clone, Copy, Debug)]
pub struct DePago {
    pub id: u128,
    pub cliente: Escrito,
    pub monto: i64,
    pub medio: Medio,
}

pub const fn pago(id: u128, cliente: Escrito, monto: i64, medio: Medio) -> DePago {
    DePago {
        id,
        cliente,
        monto,
        medio,
    }
}

pub async fn pagar_en(
    escritura: &mut Escritura,
    quien: Quien,
    pedido: DePago,
) -> Result<Pagado, datos::Error> {
    let pago = PagoDeCliente {
        id: Uuid::from_u128(pedido.id),
        cliente: Uuid::from_u128(pedido.cliente.id),
        monto: Dinero::centimos(pedido.monto),
        medio: pedido.medio,
    };
    escritura.pagar(quien, pago).await
}

/// Como el servidor: una escritura por pedido, que solo se confirma si anotó algo.
pub async fn intentar_pagar(
    base: &Base,
    quien: Quien,
    pedido: DePago,
) -> Result<Pagado, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let respuesta = pagar_en(&mut escritura, quien, pedido).await?;
    if matches!(respuesta, Pagado::Nuevo(..)) {
        escritura.confirmar().await?;
    }
    Ok(respuesta)
}

pub async fn pagar(base: &Base, quien: Quien, pedido: DePago) -> Pagado {
    intentar_pagar(base, quien, pedido).await.unwrap()
}

/// El pago y el cliente como quedaron. Falla si no se anotó ahora.
pub async fn pagado(base: &Base, quien: Quien, pedido: DePago) -> (DeCuenta, Cliente) {
    match pagar(base, quien, pedido).await {
        Pagado::Nuevo(fila, cliente) => (fila, cliente),
        otro => panic!("no se anotó {pedido:?}: {otro:?}"),
    }
}

pub async fn intentar_anular_pago(
    base: &Base,
    quien: Quien,
    pago: u128,
) -> Result<PagoAnulado, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let respuesta = escritura.anular_pago(quien, Uuid::from_u128(pago)).await?;
    if matches!(respuesta, PagoAnulado::Nuevo(..)) {
        escritura.confirmar().await?;
    }
    Ok(respuesta)
}

pub async fn anular_pago(base: &Base, quien: Quien, pago: u128) -> PagoAnulado {
    intentar_anular_pago(base, quien, pago).await.unwrap()
}

/// El pago y el cliente como quedaron. Falla si no se anuló ahora.
pub async fn pago_anulado(base: &Base, quien: Quien, pago: u128) -> (DeCuenta, Cliente) {
    match anular_pago(base, quien, pago).await {
        PagoAnulado::Nuevo(fila, cliente) => (fila, cliente),
        otro => panic!("no se anuló {pago:x}: {otro:?}"),
    }
}

/// Cómo se ve un pago que vale, con la hora que le puso el servidor.
pub fn fila_de(pedido: DePago, redondeo: i64, hora: i64) -> DeCuenta {
    DeCuenta {
        id: Uuid::from_u128(pedido.id),
        tipo: TipoDeCuenta::Pago,
        hora,
        cambio: -pedido.monto,
        venta: None,
        medio: Some(pedido.medio),
        redondeo,
        anulado: None,
    }
}

/// La cuenta entera, página por página. Falla si alguna fila sale dos veces.
pub async fn cuenta_entera(
    lectura: &mut Lectura,
    cliente: Uuid,
) -> Result<Vec<DeCuenta>, datos::Error> {
    let (mut van, mut vistos): (Vec<DeCuenta>, _) = (Vec::new(), BTreeSet::new());
    loop {
        let ultimo = van.last().map(|fila| fila.id);
        let cuenta = lectura.cuenta_de(cliente, ultimo).await?;
        let cuenta = cuenta.expect("la bodega no tiene ese cliente o no se puede seguir");
        for fila in &cuenta.movimientos {
            assert!(vistos.insert(fila.id), "{} sale dos veces", fila.id);
        }
        assert!(
            !(cuenta.hay_mas && cuenta.movimientos.is_empty()),
            "no termina"
        );
        van.extend(cuenta.movimientos);
        if !cuenta.hay_mas {
            return Ok(van);
        }
    }
}

/// Lo que suma quien lee la cuenta: los `cambio` menos los `redondeo`, sin los anulados.
pub async fn lo_que_suma(lectura: &mut Lectura, cliente: Uuid) -> Result<i64, datos::Error> {
    let filas = cuenta_entera(lectura, cliente).await?;
    let valen = filas.iter().filter(|fila| fila.anulado.is_none());
    Ok(valen.map(|fila| fila.cambio - fila.redondeo).sum())
}

/// Los clientes de cada bodega, con su deuda en el mismo orden.
pub const POR_BODEGA: &str = "
    SELECT bodega_id, array_agg(id ORDER BY id), array_agg(deuda ORDER BY id)
      FROM clientes GROUP BY bodega_id ORDER BY bodega_id";

fn nombre_de(medio: Medio) -> &'static str {
    match medio {
        Medio::Efectivo => "efectivo",
        Medio::YapePlin => "yape_plin",
        Medio::Tarjeta => "tarjeta",
        Medio::Fiado => "fiado",
    }
}

impl Prueba {
    /// Un pago con el `redondeo` que se diga, puesto por `mb_tienda`: así lo que no prueba pagar no
    /// depende de `Escritura::pagar`. Gasta una versión.
    pub async fn sembrar_pago(&self, quien: Quien, pedido: DePago, redondeo: i64, hora: i64) {
        let mut tx = self.escribir_a_mano(quien).await;
        for (id, tipo, cambio) in [
            (Some(pedido.id), "pago", -pedido.monto),
            (None, "redondeo", -redondeo),
        ] {
            if cambio == 0 {
                continue;
            }
            sqlx::query(
                "INSERT INTO movimientos_cuenta (bodega_id, id, cliente_id, tipo, medio, de_pago,
                                                 cambio, hora, version, usuario_id, dispositivo)
                 SELECT id, coalesce($1, gen_random_uuid()), $2, $3, $4, $5, $6,
                        timestamptz 'epoch' + $7::bigint * interval '1 millisecond', version, $8, $9
                   FROM bodegas",
            )
            .bind(id.map(Uuid::from_u128))
            .bind(Uuid::from_u128(pedido.cliente.id))
            .bind(tipo)
            .bind(id.map(|_| nombre_de(pedido.medio)))
            .bind(id.is_none().then_some(Uuid::from_u128(pedido.id)))
            .bind(cambio)
            .bind(hora)
            .bind(quien.usuario)
            .bind(quien.dispositivo)
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        tx.commit().await.unwrap();
    }

    /// Lo que devuelve una anulación, puesto por `mb_tienda` tal como se pide: la venta fiada, los
    /// pagos y los redondeos de los pagos que se digan. Gasta una versión.
    pub async fn sembrar_vuelta(
        &self,
        quien: Quien,
        venta: Option<u128>,
        pagos: &[u128],
        redondeos_de: &[u128],
    ) {
        let venta = venta.map(Uuid::from_u128);
        let [pagos, redondeos_de] = [pagos, redondeos_de]
            .map(|ids| ids.iter().copied().map(Uuid::from_u128).collect::<Vec<_>>());
        let mut tx = self.escribir_a_mano(quien).await;
        sqlx::query(
            "WITH anulada AS (
                 INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                          version)
                 SELECT id, $1, $4, $5, now(), version FROM bodegas WHERE $1 IS NOT NULL
             )
             INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, anula, cambio, hora,
                                             version, usuario_id, dispositivo)
             SELECT m.bodega_id, m.cliente_id, 'anulacion', m.id, -m.cambio, m.hora, b.version, $4, $5
               FROM bodegas b JOIN movimientos_cuenta m ON m.bodega_id = b.id
              WHERE m.venta_id = $1 OR m.id = ANY ($2) OR m.de_pago = ANY ($3)",
        )
        .bind(venta)
        .bind(pagos)
        .bind(redondeos_de)
        .bind(quien.usuario)
        .bind(quien.dispositivo)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    /// El libro entero: `bodega|cliente|tipo|de qué|medio|cambio|versión|usuario|dispositivo`, por
    /// versión y del monto más grande al más chico, con `-` donde está vacío. «De qué» es la venta
    /// de un fiado, el pago mismo, el pago de un redondeo o lo que devuelve una anulación: con una
    /// `r` si es el redondeo de ese pago.
    pub async fn libro_de_cuentas(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(m.bodega_id::text, 1), right(m.cliente_id::text, 2), m.tipo,
                              CASE m.tipo
                                   WHEN 'fiado' THEN right(m.venta_id::text, 2)
                                   WHEN 'pago' THEN right(m.id::text, 2)
                                   WHEN 'redondeo' THEN right(m.de_pago::text, 2)
                                   ELSE CASE o.tipo WHEN 'fiado' THEN right(o.venta_id::text, 2)
                                                    WHEN 'redondeo'
                                                    THEN 'r' || right(o.de_pago::text, 2)
                                                    ELSE right(o.id::text, 2) END END,
                              coalesce(m.medio, '-'), m.cambio, m.version,
                              right(m.usuario_id::text, 2),
                              coalesce(right(m.dispositivo::text, 1), '-'))
               FROM movimientos_cuenta m
               LEFT JOIN movimientos_cuenta o ON o.bodega_id = m.bodega_id AND o.id = m.anula
              ORDER BY m.bodega_id, m.version, abs(m.cambio) DESC, m.cliente_id",
        )
        .await
    }
}
