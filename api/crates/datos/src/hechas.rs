//! Las ventas ya hechas: la lista de un día, una con sus líneas, y anular (spec 009, ADR 0007).

use dominio::Dinero;
use dominio::dia::Dia;
use dominio::ventas::{Cuenta, Medio};
use uuid::Uuid;

use crate::{Escritura, Lectura, LineaVendida, Pago, Producto, Quien};

/// Cuántas ventas lleva cada respuesta de [`Lectura::ventas_del_dia`].
pub const VENTAS_POR_PAGINA: i64 = 50;

/// Las ventas de un día de Lima, de la más nueva a la más antigua.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelDia {
    /// Como «2026-12-22», igual que los otros tres.
    pub dia: String,
    pub hoy: String,
    /// El día con ventas más cercano hacia atrás y hacia adelante. Adelante, si no hay, es hoy.
    pub anterior: Option<String>,
    pub siguiente: Option<String>,
    /// Del día entero.
    pub suma: Suma,
    pub ventas: Vec<EnLista>,
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suma {
    /// Las que valen.
    pub ventas: i64,
    pub vendido: Dinero,
    pub anuladas: i64,
    pub anulado: Dinero,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnLista {
    pub id: Uuid,
    /// Milisegundos desde 1970.
    pub hora: i64,
    /// El nombre de la primera línea.
    pub primero: String,
    pub lineas: i64,
    pub medio: Medio,
    pub total: Dinero,
    pub anulada: bool,
}

/// Una venta con sus líneas. Aquí no van costos, marcas ni quién la hizo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hecha {
    pub id: Uuid,
    /// Milisegundos desde 1970.
    pub hora: i64,
    pub lineas: Vec<LineaHecha>,
    pub pago: Pago,
    pub cuenta: Cuenta,
    /// Cuándo se anuló.
    pub anulada: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineaHecha {
    pub nombre: String,
    pub vendida: LineaVendida,
    pub al_anular: AlAnular,
}

/// Qué pasa con el stock de la línea si se anula, o qué pasó (`valores.md`, «Qué vuelve»).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlAnular {
    Vuelve,
    /// Vuelve, y alguien contó el producto entre la venta y la anulación.
    VuelveYSeConto,
    NoVuelve,
}

/// Qué pasó al anular. Solo con `Nueva` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Anulada {
    /// La venta y sus productos, como quedaron.
    Nueva(Hecha, Vec<Producto>),
    /// La misma persona la anuló antes desde el mismo celular.
    Repetida(Hecha, Vec<Producto>),
    /// La anuló otra persona u otro celular.
    PorOtro,
    NoExiste,
}

impl Lectura {
    /// Las ventas de `dia`, o las de hoy. Con `despues_de`, las que siguen a esa venta.
    ///
    /// `None` si la bodega no tiene la venta `despues_de`.
    pub async fn ventas_del_dia(
        &mut self,
        _dia: Option<Dia>,
        _despues_de: Option<Uuid>,
    ) -> Result<Option<DelDia>, sqlx::Error> {
        todo!("spec 009")
    }

    /// Una venta con sus líneas, o `None` si la bodega no la tiene.
    pub async fn venta(&mut self, _id: Uuid) -> Result<Option<Hecha>, sqlx::Error> {
        todo!("spec 009")
    }
}

impl Escritura {
    /// Deja la venta sin efecto y devuelve al stock lo que movió (`valores.md`, «Al anular»).
    /// `hora` es la del celular, en milisegundos desde 1970.
    pub async fn anular(
        &mut self,
        _quien: Quien,
        _venta: Uuid,
        _hora: i64,
    ) -> Result<Anulada, sqlx::Error> {
        todo!("spec 009")
    }
}
