//! Registro de acciones: quién hizo qué y cuándo (RF-062, RNF-11). Solo se agrega.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{Escritura, Quien};

/// Lo que se anota. Cada spec agrega aquí sus acciones; no hace falta otra migración.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    BodegaRegistrada,
    Ingreso,
    /// Alguien llegó al tope de PIN errados. Se anota a la persona de esa cuenta, no a quien lo
    /// intentó.
    IngresoBloqueado,
    PinCambiado,
    Salida,
    /// `despues`: el precio.
    ProductoCreado,
    /// `antes` y `despues`: céntimos.
    PrecioCambiado,
    /// `antes` y `despues`: las cifras del código, como número.
    CodigoCambiado,
    /// El nombre no cabe: solo se sabe quién y cuándo.
    NombreCambiado,
    /// `antes` y `despues`: 0 por unidad, 1 por kilo.
    FormaDeVentaCambiada,
    /// `objeto`: el producto. `antes` y `despues`: el stock, o nada si está sin contar.
    MercaderiaRecibida,
    /// Igual. El motivo está en `movimientos_stock`.
    StockCorregido,
    /// El monto no se escribe aquí: está en `costos`, que solo lee el dueño.
    CostoCambiado,
    /// `objeto`: el cliente. Ni su nombre ni su celular caben aquí.
    ClienteCreado,
    /// Igual: solo se sabe quién y cuándo (RF-108).
    ClienteCorregido,
    /// El dueño cerró un celular. `objeto`: el identificador con el que lo pidió.
    CelularCerrado,
    /// Alguien creó un PIN nuevo con un código, y entró.
    PinRestablecido,
    /// `objeto`, en las tres: el vendedor. Ni su nombre ni su celular caben aquí.
    VendedorCreado,
    /// El dueño le creó otro código, también para devolverle el acceso.
    VendedorConCodigo,
    VendedorQuitado,
    /// `objeto`, en las dos: la llegada. El monto está en `compras`, que solo lee el dueño.
    CompraCompletada,
    CompraAnulada,
}

impl Accion {
    /// Como se guarda: minúsculas y guiones bajos.
    pub fn nombre(self) -> &'static str {
        match self {
            Accion::BodegaRegistrada => "bodega_registrada",
            Accion::Ingreso => "ingreso",
            Accion::IngresoBloqueado => "ingreso_bloqueado",
            Accion::PinCambiado => "pin_cambiado",
            Accion::Salida => "salida",
            Accion::ProductoCreado => "producto_creado",
            Accion::PrecioCambiado => "precio_cambiado",
            Accion::CodigoCambiado => "codigo_cambiado",
            Accion::NombreCambiado => "nombre_cambiado",
            Accion::FormaDeVentaCambiada => "forma_de_venta_cambiada",
            Accion::MercaderiaRecibida => "mercaderia_recibida",
            Accion::StockCorregido => "stock_corregido",
            Accion::CostoCambiado => "costo_cambiado",
            Accion::ClienteCreado => "cliente_creado",
            Accion::ClienteCorregido => "cliente_corregido",
            Accion::CelularCerrado => "celular_cerrado",
            Accion::PinRestablecido => "pin_restablecido",
            Accion::VendedorCreado => "vendedor_creado",
            Accion::VendedorConCodigo => "vendedor_con_codigo",
            Accion::VendedorQuitado => "vendedor_quitado",
            Accion::CompraCompletada => "compra_completada",
            Accion::CompraAnulada => "compra_anulada",
        }
    }
}

/// Qué cambió. Solo identificadores y números: aquí no cabe un nombre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Detalle {
    /// El producto, la venta, la persona…
    pub objeto: Option<Uuid>,
    /// Céntimos, gramos o unidades.
    pub antes: Option<i64>,
    pub despues: Option<i64>,
}

impl Escritura {
    /// Anota una acción en la misma transacción que la hace: se guardan las dos o ninguna.
    pub async fn anotar(
        &mut self,
        quien: Quien,
        accion: Accion,
        detalle: Detalle,
    ) -> Result<(), sqlx::Error> {
        // La seguridad por fila rechaza una bodega que no sea la fijada.
        insertar(&mut *self.0.tx, quien, accion, detalle).await
    }
}

/// La fila de una acción, dentro de la transacción que la hace.
pub(crate) async fn insertar(
    ejecutor: impl PgExecutor<'_>,
    quien: Quien,
    accion: Accion,
    detalle: Detalle,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion, objeto, antes, despues)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        quien.bodega,
        quien.usuario,
        quien.dispositivo,
        accion.nombre(),
        detalle.objeto,
        detalle.antes,
        detalle.despues
    )
    .execute(ejecutor)
    .await?;
    Ok(())
}
