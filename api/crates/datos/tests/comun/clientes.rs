//! Clientes en las pruebas: lo que escribe una persona, lo que se le fía y «Siempre cuadra».

use datos::{
    Base, Cliente, ClienteGuardado, CuentaDeCliente, DatosCliente, Escritura, Pago, Quien, Vendido,
};
use dominio::acceso::Celular;
use dominio::clientes::NombreCliente;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

use super::Prueba;
use super::ventas::{DeVenta, Linea, vender_en};

/// Lo que se escribe de un cliente, tal como llega.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Escrito {
    pub id: u128,
    pub nombre: &'static str,
    pub celular: Option<&'static str>,
}

pub const CARMEN: Escrito = Escrito {
    id: 0xC1,
    nombre: "Sra. Carmen",
    celular: Some("987654321"),
};

pub const LUCIA: Escrito = Escrito {
    id: 0xC2,
    nombre: "Lucía del 302",
    celular: None,
};

pub const JULIO: Escrito = Escrito {
    id: 0xC3,
    nombre: "Don Julio",
    celular: Some("912345678"),
};

pub const fn fiado(cliente: Escrito) -> Pago {
    Pago::Fiado {
        cliente: Uuid::from_u128(cliente.id),
    }
}

/// Cómo tiene que quedar alguien a quien nunca se le fió.
pub fn sin_deuda(escrito: Escrito, version: i64, edicion: i32) -> Cliente {
    Cliente {
        id: Uuid::from_u128(escrito.id),
        nombre: escrito.nombre.to_owned(),
        celular: escrito.celular.map(str::to_owned),
        deuda: 0,
        ultima_vez: None,
        version,
        edicion,
    }
}

/// El mismo cliente después de fiarle.
pub fn debe(cliente: &Cliente, deuda: i64, ultima_vez: i64, version: i64) -> Cliente {
    Cliente {
        deuda,
        ultima_vez: Some(ultima_vez),
        version,
        ..cliente.clone()
    }
}

/// Lo escrito, ya leído como lo lee el servidor.
fn leido(escrito: Escrito) -> (NombreCliente, Option<Celular>) {
    (
        NombreCliente::leer(escrito.nombre).unwrap(),
        escrito.celular.map(|texto| Celular::leer(texto).unwrap()),
    )
}

pub async fn crear_en(
    escritura: &mut Escritura,
    quien: Quien,
    escrito: Escrito,
) -> Result<ClienteGuardado, datos::Error> {
    let (nombre, celular) = leido(escrito);
    let datos = DatosCliente {
        id: Uuid::from_u128(escrito.id),
        nombre: &nombre,
        celular: celular.as_ref(),
    };
    escritura.crear_cliente(quien, datos).await
}

pub async fn corregir_cliente_en(
    escritura: &mut Escritura,
    quien: Quien,
    escrito: Escrito,
    edicion: i32,
) -> Result<ClienteGuardado, datos::Error> {
    let (nombre, celular) = leido(escrito);
    let datos = DatosCliente {
        id: Uuid::from_u128(escrito.id),
        nombre: &nombre,
        celular: celular.as_ref(),
    };
    escritura.corregir_cliente(quien, datos, edicion).await
}

/// Como el servidor: una escritura por pedido, que solo se confirma si cambió algo.
pub async fn intentar_crear(
    base: &Base,
    quien: Quien,
    escrito: Escrito,
) -> Result<ClienteGuardado, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let guardado = crear_en(&mut escritura, quien, escrito).await?;
    if matches!(guardado, ClienteGuardado::Creado(_)) {
        escritura.confirmar().await?;
    }
    Ok(guardado)
}

pub async fn intentar_corregir_cliente(
    base: &Base,
    quien: Quien,
    escrito: Escrito,
    edicion: i32,
) -> Result<ClienteGuardado, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let guardado = corregir_cliente_en(&mut escritura, quien, escrito, edicion).await?;
    if matches!(guardado, ClienteGuardado::Corregido(_)) {
        escritura.confirmar().await?;
    }
    Ok(guardado)
}

pub async fn crear(base: &Base, quien: Quien, escrito: Escrito) -> ClienteGuardado {
    intentar_crear(base, quien, escrito).await.unwrap()
}

pub async fn corregir_cliente(
    base: &Base,
    quien: Quien,
    escrito: Escrito,
    edicion: i32,
) -> ClienteGuardado {
    let guardado = intentar_corregir_cliente(base, quien, escrito, edicion).await;
    guardado.unwrap()
}

/// Lo que responde `clientes_desde` a la bodega `bodega`.
pub async fn bajar_clientes(base: &Base, bodega: Uuid, desde: i64) -> (Vec<Cliente>, bool) {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura.clientes_desde(desde).await.unwrap()
}

pub async fn cuenta_de(
    base: &Base,
    bodega: Uuid,
    cliente: Escrito,
    despues_de: Option<Uuid>,
) -> Option<CuentaDeCliente> {
    let mut lectura = base.leer(bodega).await.unwrap();
    let cuenta = lectura.cuenta_de(Uuid::from_u128(cliente.id), despues_de);
    cuenta.await.unwrap()
}

/// Fía como el servidor: el cliente se lee en la misma escritura, con lo que esa venta ya cambió.
pub async fn intentar_fiar<L: Linea>(
    base: &Base,
    quien: Quien,
    pedida: &DeVenta<L>,
) -> Result<(Vendido, Option<Cliente>), datos::Error> {
    let Pago::Fiado { cliente } = pedida.pago else {
        panic!("no es un fiado");
    };
    let mut escritura = base.escribir(quien.bodega).await?;
    let vendido = vender_en(&mut escritura, quien, pedida).await?;
    let queda = match vendido {
        Vendido::Nueva(_) | Vendido::Repetida { .. } => escritura.cliente(cliente).await?,
        _ => None,
    };
    if matches!(vendido, Vendido::Nueva(_)) {
        escritura.confirmar_aunque_solo_ver().await?;
    }
    Ok((vendido, queda))
}

pub async fn fiar<L: Linea>(
    base: &Base,
    quien: Quien,
    pedida: &DeVenta<L>,
) -> (Vendido, Option<Cliente>) {
    intentar_fiar(base, quien, pedida).await.unwrap()
}

/// El cliente como quedó. Falla si el fiado no es nuevo.
pub async fn fiada<L: Linea>(base: &Base, quien: Quien, pedida: &DeVenta<L>) -> Cliente {
    match fiar(base, quien, pedida).await {
        (Vendido::Nueva(_), Some(cliente)) => cliente,
        otro => panic!("no se fió la {:x}: {otro:?}", pedida.id),
    }
}

/// Lo que «Siempre cuadra» agrega en la 010 y la 011 y no impide la base, en todas las bodegas. Una
/// fila por cada cosa que no cuadra, sin decir el nombre de nadie. Lo que responde la cuenta se
/// compara aparte, en [`super::Saldos`].
pub const DESCUADRES: &str = "
    SELECT format('%s|%s: debe %s, última vez %s; su cuenta suma %s, última vez %s',
                  right(c.bodega_id::text, 1), right(c.id::text, 2), c.deuda,
                  coalesce(c.ultima_vez::text, '-'), libro.deuda,
                  coalesce(libro.ultima_vez::text, '-'))
      FROM clientes c,
           LATERAL (SELECT coalesce(sum(m.cambio), 0) AS deuda, max(m.hora) AS ultima_vez
                      FROM movimientos_cuenta m
                     WHERE m.bodega_id = c.bodega_id AND m.cliente_id = c.id) AS libro
     WHERE (c.deuda, c.ultima_vez) IS DISTINCT FROM (libro.deuda, libro.ultima_vez)
    UNION ALL
    SELECT format('%s|%s: se fió y no está en ninguna cuenta',
                  right(v.bodega_id::text, 1), right(v.id::text, 2))
      FROM ventas v
     WHERE v.medio = 'fiado'
       AND NOT EXISTS (SELECT FROM movimientos_cuenta m
                        WHERE m.bodega_id = v.bodega_id AND m.venta_id = v.id)
    UNION ALL
    SELECT format('%s|%s: su fila en la cuenta dice otra cosa: %s',
                  right(m.bodega_id::text, 1), coalesce(right(v.id::text, 2), '-'),
                  concat_ws(', ',
                            CASE WHEN m.tipo IS DISTINCT FROM v.medio THEN 'tipo' END,
                            CASE WHEN m.cliente_id IS DISTINCT FROM v.cliente_id THEN 'cliente' END,
                            CASE WHEN m.cambio IS DISTINCT FROM v.total THEN 'cambio' END,
                            CASE WHEN m.hora IS DISTINCT FROM v.hora THEN 'hora' END,
                            CASE WHEN m.version IS DISTINCT FROM v.version THEN 'versión' END,
                            CASE WHEN m.usuario_id IS DISTINCT FROM v.usuario_id
                                 THEN 'persona' END))
      FROM movimientos_cuenta m
      LEFT JOIN ventas v ON v.bodega_id = m.bodega_id AND v.id = m.venta_id
     WHERE (m.tipo = 'fiado' OR m.venta_id IS NOT NULL)
       AND (m.tipo, m.cliente_id, m.cambio, m.hora, m.version, m.usuario_id)
           IS DISTINCT FROM (v.medio, v.cliente_id, v.total, v.hora, v.version, v.usuario_id)
    UNION ALL
    SELECT format('%s|%s: se fió, se anuló en la %s por %s y su deuda volvió en la %s por %s',
                  right(v.bodega_id::text, 1), right(v.id::text, 2),
                  coalesce(a.version::text, '-'), coalesce(right(a.usuario_id::text, 2), '-'),
                  coalesce(d.version::text, '-'), coalesce(right(d.usuario_id::text, 2), '-'))
      FROM ventas v
      LEFT JOIN anulaciones a ON a.bodega_id = v.bodega_id AND a.venta_id = v.id
      LEFT JOIN movimientos_cuenta m
           ON m.bodega_id = v.bodega_id AND m.venta_id = v.id AND m.tipo = 'fiado'
      LEFT JOIN movimientos_cuenta d ON d.bodega_id = m.bodega_id AND d.anula = m.id
     WHERE v.medio = 'fiado'
       AND (a.version, a.usuario_id) IS DISTINCT FROM (d.version, d.usuario_id)
    UNION ALL
    SELECT format('%s|%s: su anulación en la %s no devuelve entero un %s: %s',
                  right(d.bodega_id::text, 1), right(d.cliente_id::text, 2), d.version, m.tipo,
                  concat_ws(', ',
                            CASE WHEN m.tipo = 'anulacion' THEN 'tipo' END,
                            CASE WHEN d.cliente_id <> m.cliente_id THEN 'cliente' END,
                            CASE WHEN d.cambio <> -m.cambio THEN 'cambio' END,
                            CASE WHEN d.hora <> m.hora THEN 'hora' END))
      FROM movimientos_cuenta d
      JOIN movimientos_cuenta m ON m.bodega_id = d.bodega_id AND m.id = d.anula
     WHERE m.tipo = 'anulacion'
        OR (d.cliente_id, d.cambio, d.hora) IS DISTINCT FROM (m.cliente_id, -m.cambio, m.hora)
    UNION ALL
    SELECT format('%s|%s: su redondeo en la %s no es de un pago suyo: %s',
                  right(r.bodega_id::text, 1), right(r.cliente_id::text, 2), r.version,
                  concat_ws(', ',
                            CASE WHEN p.tipo <> 'pago' THEN 'tipo' END,
                            CASE WHEN p.medio IS DISTINCT FROM 'efectivo' THEN 'medio' END,
                            CASE WHEN p.cliente_id <> r.cliente_id THEN 'cliente' END,
                            CASE WHEN p.version <> r.version THEN 'versión' END))
      FROM movimientos_cuenta r
      JOIN movimientos_cuenta p ON p.bodega_id = r.bodega_id AND p.id = r.de_pago
     WHERE (p.tipo, p.medio, p.cliente_id, p.version)
           IS DISTINCT FROM ('pago', 'efectivo', r.cliente_id, r.version)
    UNION ALL
    SELECT format('%s|%s: el pago de la %s está anulado y su redondeo no',
                  right(r.bodega_id::text, 1), right(r.cliente_id::text, 2), r.version)
      FROM movimientos_cuenta r
     WHERE EXISTS (SELECT FROM movimientos_cuenta d
                    WHERE d.bodega_id = r.bodega_id AND d.anula = r.de_pago)
       AND NOT EXISTS (SELECT FROM movimientos_cuenta d
                        WHERE d.bodega_id = r.bodega_id AND d.anula = r.id)
    UNION ALL
    SELECT format('%s|%s: tiene a favor %s y sus pagos que valen suman %s',
                  right(c.bodega_id::text, 1), right(c.id::text, 2), -c.deuda, pagos.suma)
      FROM clientes c,
           LATERAL (SELECT coalesce(-sum(p.cambio), 0) AS suma FROM movimientos_cuenta p
                     WHERE p.bodega_id = c.bodega_id AND p.cliente_id = c.id AND p.tipo = 'pago'
                       AND NOT EXISTS (SELECT FROM movimientos_cuenta d
                                        WHERE d.bodega_id = p.bodega_id AND d.anula = p.id)) AS pagos
     WHERE -c.deuda > pagos.suma
     ORDER BY 1";

impl Prueba {
    /// Una escritura de `mb_tienda` en `quien.bodega`, con la versión ya subida.
    pub(super) async fn escribir_a_mano(&self, quien: Quien) -> Transaction<'static, Postgres> {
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
        tx
    }

    /// Un cliente puesto por `mb_tienda`: así lo que no prueba crear no depende de
    /// `Escritura::crear_cliente`. Gasta una versión de la bodega.
    pub async fn sembrar_cliente(&self, quien: Quien, escrito: Escrito) -> Cliente {
        let mut tx = self.escribir_a_mano(quien).await;
        let version = sqlx::query(
            "INSERT INTO clientes (bodega_id, id, nombre, celular, version)
             SELECT id, $1, $2, $3, version FROM bodegas RETURNING version",
        )
        .bind(Uuid::from_u128(escrito.id))
        .bind(escrito.nombre)
        .bind(escrito.celular)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
        .get(0);
        tx.commit().await.unwrap();
        sin_deuda(escrito, version, 1)
    }

    /// Un fiado de «Otro monto» de las `hora`, con sus filas puestas por `mb_tienda`: así lo que no
    /// prueba fiar no depende de `Escritura::vender`. Gasta una versión.
    pub async fn sembrar_fiado(
        &self,
        quien: Quien,
        venta: u128,
        cliente: Escrito,
        importe: i64,
        hora: i64,
    ) {
        let mut tx = self.escribir_a_mano(quien).await;
        sqlx::query(
            "WITH venta AS (
                 INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, cliente_id,
                                     monto_exacto, redondeo, total, total_declarado, hora_celular,
                                     reloj_celular, hora, marcas, version)
                 SELECT b.id, $1, $2, $3, 'fiado', $4, $5, 0, $5, $5, h, h, h, '{}', b.version
                   FROM bodegas b,
                        LATERAL (SELECT timestamptz 'epoch'
                                        + $6::bigint * interval '1 millisecond' AS h) AS en
                 RETURNING *
             ), linea AS (
                 INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
                 SELECT bodega_id, id, 1, 'Otro monto', 'otro', total FROM venta
             )
             INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, venta_id, cambio, hora,
                                             version, usuario_id)
             SELECT bodega_id, cliente_id, 'fiado', id, total, hora, version, usuario_id FROM venta",
        )
        .bind(Uuid::from_u128(venta))
        .bind(quien.usuario)
        .bind(quien.dispositivo)
        .bind(Uuid::from_u128(cliente.id))
        .bind(importe)
        .bind(hora)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    /// `bodega|cliente|nombre|celular|deuda|versión|edición`, con `-` donde está vacío.
    pub async fn clientes(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(id::text, 2), nombre,
                              coalesce(celular, '-'), deuda, version, edicion)
               FROM clientes ORDER BY 1",
        )
        .await
    }

    /// El libro de las cuentas: `bodega|cliente|tipo|venta|cambio|versión|usuario`, por versión. Con
    /// pagos, [`Prueba::libro_de_cuentas`].
    pub async fn cuentas(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(cliente_id::text, 2), tipo,
                              right(venta_id::text, 2), cambio, version, right(usuario_id::text, 2))
               FROM movimientos_cuenta ORDER BY bodega_id, version",
        )
        .await
    }
}
