//! Mover el stock en las pruebas: lo que escribe quien recibe o cuenta, y lo que queda guardado.

use datos::{Base, Correccion, DeCompra, Escritura, Llegada, Motivo, Movido, Producto, Quien};
use dominio::Costo;
use dominio::productos::precio_de_venta;
use dominio::stock::{Compra, Proveedor};
use uuid::Uuid;

use super::Prueba;
use super::productos::{Pedido, creado};

/// Mercadería que llega. `compra` es lo pagado y el proveedor: `None` si la anota un vendedor.
#[derive(Clone, Copy, Debug)]
pub struct Llego {
    pub id: u128,
    pub producto: u128,
    pub por_kilo: bool,
    pub cantidad: i64,
    pub precio: Option<i64>,
    pub compra: Option<(Option<i64>, Option<&'static str>)>,
}

/// Alguien contó.
#[derive(Clone, Copy, Debug)]
pub struct Cuenta {
    pub id: u128,
    pub producto: u128,
    pub por_kilo: bool,
    pub habia: i64,
    pub hay: i64,
    pub motivo: Motivo,
}

pub async fn recibir_en(
    escritura: &mut Escritura,
    quien: Quien,
    llego: Llego,
) -> Result<Movido, datos::Error> {
    let proveedor = llego
        .compra
        .and_then(|(_, proveedor)| proveedor)
        .map(|texto| Proveedor::leer(texto).unwrap());
    let llegada = Llegada {
        id: Uuid::from_u128(llego.id),
        producto: Uuid::from_u128(llego.producto),
        por_kilo: llego.por_kilo,
        cantidad: llego.cantidad,
        precio: llego.precio.map(|p| precio_de_venta(p).unwrap()),
        vence: None,
        compra: llego.compra.map(|(pagado, _)| DeCompra {
            pagado: pagado.map(Costo::centimos),
            proveedor: proveedor.as_ref(),
        }),
    };
    escritura.recibir(quien, llegada).await
}

pub async fn corregir_en(
    escritura: &mut Escritura,
    quien: Quien,
    cuenta: Cuenta,
) -> Result<Movido, datos::Error> {
    let correccion = Correccion {
        id: Uuid::from_u128(cuenta.id),
        producto: Uuid::from_u128(cuenta.producto),
        por_kilo: cuenta.por_kilo,
        habia: cuenta.habia,
        hay: cuenta.hay,
        motivo: cuenta.motivo,
    };
    escritura.corregir_stock(quien, correccion).await
}

/// Como el servidor: una escritura por pedido, que solo se confirma si movió algo.
pub async fn intentar_recibir(
    base: &Base,
    quien: Quien,
    llego: Llego,
) -> Result<Movido, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let movido = recibir_en(&mut escritura, quien, llego).await?;
    if matches!(movido, Movido::Nuevo(_)) {
        escritura.confirmar().await?;
    }
    Ok(movido)
}

pub async fn intentar_corregir(
    base: &Base,
    quien: Quien,
    cuenta: Cuenta,
) -> Result<Movido, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let movido = corregir_en(&mut escritura, quien, cuenta).await?;
    if matches!(movido, Movido::Nuevo(_)) {
        escritura.confirmar().await?;
    }
    Ok(movido)
}

pub async fn recibir(base: &Base, quien: Quien, llego: Llego) -> Movido {
    intentar_recibir(base, quien, llego).await.unwrap()
}

pub async fn corregir(base: &Base, quien: Quien, cuenta: Cuenta) -> Movido {
    intentar_corregir(base, quien, cuenta).await.unwrap()
}

/// `(pagado, cantidad)` del costo que vale ahora. Falla si el producto no es de esa bodega.
pub async fn costo_de_ahora(base: &Base, bodega: Uuid, producto: u128) -> Option<(i64, i64)> {
    let mut lectura = base.leer(bodega).await.unwrap();
    let visto = lectura.producto_con_costo(Uuid::from_u128(producto)).await;
    let (_, compra) = visto.unwrap().expect("no es de esa bodega");
    compra.map(en_numeros)
}

pub fn en_numeros(compra: Compra) -> (i64, i64) {
    (compra.pagado.en_centimos(), compra.cantidad)
}

/// El mismo producto, ya contado y con `stock`.
pub fn contado(producto: Producto, stock: i64) -> Producto {
    Producto {
        stock,
        contado: true,
        ..producto
    }
}

impl Prueba {
    /// Una fila del libro, puesta por `mb_tienda`: sube la versión de la bodega y agrega. Una venta
    /// necesita además su línea, y una anulación, su venta: para eso están [`Prueba::vender`] y
    /// [`Prueba::sembrar_anulacion`].
    pub async fn mover(
        &self,
        quien: Quien,
        producto: u128,
        (tipo, motivo): (&str, Option<&str>),
        por_kilo: bool,
        cambio: i64,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.tienda.begin().await?;
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(quien.bodega.to_string())
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE bodegas SET version = version + 1")
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO movimientos_stock
                 (bodega_id, producto_id, tipo, motivo, por_kilo, cambio, version, usuario_id)
             SELECT id, $1, $2, $3, $4, $5, version, $6 FROM bodegas",
        )
        .bind(Uuid::from_u128(producto))
        .bind(tipo)
        .bind(motivo)
        .bind(por_kilo)
        .bind(cambio)
        .bind(quien.usuario)
        .execute(&mut *tx)
        .await?;
        tx.commit().await
    }

    /// Crea `pedido` y lo cuenta. Gasta dos versiones de la bodega.
    pub async fn con_stock(&self, quien: Quien, pedido: Pedido, stock: i64) -> Producto {
        let producto = creado(&self.base, quien, pedido).await;
        let conteo = ("correccion", Some("primer_conteo"));
        self.mover(quien, pedido.id, conteo, pedido.por_kilo, stock)
            .await
            .unwrap();
        Producto {
            version: producto.version + 1,
            ..contado(producto, stock)
        }
    }

    /// Pone a esa hora, en milisegundos desde 1970, todo lo que se movió hasta ahora: sembrar un
    /// conteo lo deja recién hecho.
    pub async fn movido_en(&self, en: i64) {
        self.sql(&format!(
            "UPDATE movimientos_stock
                SET en = timestamptz 'epoch' + {en}::bigint * interval '1 millisecond'"
        ))
        .await;
    }

    /// Un costo puesto por `mb_migra`, con la versión que se diga.
    pub async fn sembrar_costo(
        &self,
        quien: Quien,
        producto: u128,
        (pagado, cantidad): (i64, i64),
        por_kilo: bool,
        version: i64,
    ) {
        sqlx::query(
            "INSERT INTO costos
                 (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(quien.bodega)
        .bind(Uuid::from_u128(producto))
        .bind(pagado)
        .bind(cantidad)
        .bind(por_kilo)
        .bind(version)
        .bind(quien.usuario)
        .execute(&self.admin)
        .await
        .unwrap();
    }

    /// El libro: `bodega|producto|tipo|motivo|forma|cambio|versión|usuario`, por versión.
    pub async fn libro(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(producto_id::text, 2), tipo,
                              coalesce(motivo, '-'),
                              CASE WHEN por_kilo THEN 'kilo' ELSE 'unidad' END,
                              cambio, version, right(usuario_id::text, 2))
               FROM movimientos_stock ORDER BY bodega_id, version, cambio",
        )
        .await
    }

    /// `bodega|producto|pagado|cantidad|forma|versión|usuario`, por versión.
    pub async fn costos(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(producto_id::text, 2), pagado,
                              cantidad, CASE WHEN por_kilo THEN 'kilo' ELSE 'unidad' END,
                              version, right(usuario_id::text, 2))
               FROM costos ORDER BY bodega_id, version",
        )
        .await
    }

    /// `bodega|llegada|proveedor|pagado`, con `-` donde está vacío.
    pub async fn compras(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(id::text, 2),
                              coalesce(proveedor, '-'), coalesce(pagado::text, '-'))
               FROM compras ORDER BY 1",
        )
        .await
    }

    /// Las filas de la bitácora que no son de crear productos.
    pub async fn anotado(&self) -> Vec<String> {
        let mut filas = self.bitacora().await;
        filas.retain(|fila| !fila.contains("|producto_creado|"));
        filas
    }
}
