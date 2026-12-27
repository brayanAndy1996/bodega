//! Los gastos de la bodega, y lo que compró, mes por mes (spec 016, RF-044). Un gasto no toca ventas,
//! stock, deudas ni ganancia (S7).

use std::fmt;

use dominio::Dinero;
use dominio::dia::{Dia, Mes};
use dominio::gasto::Concepto;
use uuid::Uuid;

use crate::{Escritura, Lectura, Quien};

/// Cuántas filas lleva cada respuesta de [`Lectura::gastos_del_mes`] y [`Lectura::compras_del_mes`].
pub const DEL_MES_POR_PAGINA: i64 = 50;

/// Lo que el dueño escribió.
#[derive(Clone, Copy)]
pub struct GastoNuevo<'a> {
    /// Lo crea el celular: repetirlo no anota otro.
    pub id: Uuid,
    pub concepto: &'a Concepto,
    pub monto: Dinero,
    pub fecha: Dia,
}

/// Un gasto como está guardado.
#[derive(Clone, PartialEq, Eq)]
pub struct Gasto {
    pub id: Uuid,
    pub concepto: String,
    pub monto: Dinero,
    /// Como «2026-12-15», igual que todos los días de aquí.
    pub fecha: String,
}

// A mano: el concepto puede nombrar a alguien, y no debe llegar a un registro ni al mensaje de una
// prueba.
impl fmt::Debug for Gasto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gasto")
            .field("id", &self.id)
            .field("monto", &self.monto)
            .field("fecha", &self.fecha)
            .finish_non_exhaustive()
    }
}

/// Qué pasó al anotar. Solo con `Nuevo` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Anotado {
    Nuevo(Gasto),
    /// El mismo pedido otra vez. Si lo quitaron en medio, sigue quitado.
    Repetido(Gasto),
    /// Ese identificador ya es de un gasto con otros datos.
    YaGuardado,
    /// No va del día 1 del mes pasado a hoy.
    FechaInvalida,
}

/// Qué pasó al quitar. Solo con `Ahora` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Quitado {
    Ahora(Gasto),
    /// Ya estaba quitado: queda quién y cuándo lo hizo primero.
    Antes(Gasto),
    /// La bodega no lo tiene.
    NoExiste,
}

/// Los gastos de un mes, sin los quitados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GastosDelMes {
    /// Como «2026-12», igual que los dos vecinos.
    pub mes: String,
    pub hoy: String,
    /// El mes con gastos más cercano hacia atrás y hacia adelante. Adelante, si no hay, es el de hoy.
    pub anterior: Option<String>,
    pub siguiente: Option<String>,
    /// Del mes entero.
    pub suma: SumaDeGastos,
    /// Por `fecha`, luego por cuándo se anotó y luego por `id`, de mayor a menor.
    pub gastos: Vec<Gasto>,
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SumaDeGastos {
    pub gastos: i64,
    pub gastado: Dinero,
}

/// Una llegada que anotó el dueño.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompraHecha {
    pub id: Uuid,
    pub producto: Uuid,
    /// El de ahora.
    pub nombre: String,
    /// Como se contaba al llegar.
    pub por_kilo: bool,
    pub cantidad: i64,
    pub pagado: Option<Dinero>,
    pub proveedor: Option<String>,
    /// El de Lima en que se anotó.
    pub dia: String,
}

/// Las compras de un mes. No trae lo que anotó un vendedor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComprasDelMes {
    pub mes: String,
    pub hoy: String,
    pub anterior: Option<String>,
    pub siguiente: Option<String>,
    /// Del mes entero.
    pub suma: SumaDeCompras,
    /// Por su hora y luego por `id`, de mayor a menor.
    pub compras: Vec<CompraHecha>,
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SumaDeCompras {
    pub compras: i64,
    /// De las que dicen cuánto.
    pub pagado: Dinero,
    pub sin_monto: i64,
}

impl Lectura {
    /// Los gastos de `mes`, cuando hoy es `hoy`. Con `despues_de`, los que siguen a ese, aunque ya lo
    /// hayan quitado.
    ///
    /// `None` si la bodega no tiene el gasto `despues_de`.
    pub async fn gastos_del_mes(
        &mut self,
        _hoy: Dia,
        _mes: Mes,
        _despues_de: Option<Uuid>,
    ) -> Result<Option<GastosDelMes>, sqlx::Error> {
        todo!("spec 016")
    }

    /// Lo mismo con las compras. `None` si la bodega no tiene la compra `despues_de`.
    pub async fn compras_del_mes(
        &mut self,
        _hoy: Dia,
        _mes: Mes,
        _despues_de: Option<Uuid>,
    ) -> Result<Option<ComprasDelMes>, sqlx::Error> {
        todo!("spec 016")
    }
}

impl Escritura {
    /// El día de ahora en Lima, según la base.
    pub async fn hoy(&mut self) -> Result<Dia, sqlx::Error> {
        todo!("spec 016")
    }

    /// Anota el gasto. Lo primero que se cumpla de `valores.md`, «Anotar»: la fecha se mira al final.
    pub async fn anotar_gasto(
        &mut self,
        _quien: Quien,
        _hoy: Dia,
        _gasto: GastoNuevo<'_>,
    ) -> Result<Anotado, sqlx::Error> {
        todo!("spec 016")
    }

    /// Deja el gasto sin efecto. La fila queda, con quién y cuándo.
    pub async fn quitar_gasto(&mut self, _quien: Quien, _id: Uuid) -> Result<Quitado, sqlx::Error> {
        todo!("spec 016")
    }
}
