//! Las ventas que el dueño tiene que mirar, y hasta dónde las miró (spec 014, RF-091).

use dominio::Dinero;
use uuid::Uuid;

use crate::{EnLista, Escritura, Lectura};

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

impl Lectura {
    /// Las marcadas, o las que siguen a `despues_de`. `None` si la bodega no tiene esa venta.
    pub async fn ventas_marcadas(
        &mut self,
        _despues_de: Option<Uuid>,
    ) -> Result<Option<Marcadas>, sqlx::Error> {
        todo!("spec 014")
    }
}

impl Escritura {
    /// El dueño ya miró las que llegaron hasta esa `version`. Nunca vuelve atrás ni pasa de ahora.
    /// Da cuántas faltan revisar.
    pub async fn revisar_marcadas(&mut self, _hasta: i64) -> Result<i64, sqlx::Error> {
        todo!("spec 014")
    }
}
