//! Registro de acciones: quién hizo qué y cuándo (RF-062, RNF-11). Solo se agrega.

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
}

impl Accion {
    /// Como se guarda: minúsculas y guiones bajos.
    pub fn nombre(self) -> &'static str {
        todo!()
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
        todo!()
    }
}
