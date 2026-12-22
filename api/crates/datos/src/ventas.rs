//! Ventas: el libro, sus líneas y lo que mueven en el stock (ADR 0005, 0006 y 0007).

use dominio::Dinero;
use dominio::ventas::{Cuenta, Medio};
use uuid::Uuid;

use crate::{Escritura, Producto, Quien};

/// Una venta que ya ocurrió.
#[derive(Clone, Copy, Debug)]
pub struct Venta<'a> {
    /// Lo crea el celular: repetirlo no guarda otra.
    pub id: Uuid,
    pub lineas: &'a [LineaVendida],
    pub pago: Pago,
    /// Lo que recalculó el servidor con esas líneas y ese medio: es lo que vale.
    pub cuenta: Cuenta,
    /// Lo que dijo el celular.
    pub total_declarado: Dinero,
    /// Milisegundos desde 1970: cuándo se confirmó y cuándo se envió, según el celular.
    pub hora: i64,
    pub reloj: i64,
}

/// Lo que se llevó el cliente de un producto, por unidad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineaVendida {
    pub producto: Uuid,
    pub cantidad: i64,
    /// El que se cobró.
    pub precio: Dinero,
    pub importe: Dinero,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pago {
    Efectivo { paga_con: Dinero },
    YapePlin,
    Tarjeta,
}

impl Pago {
    pub fn medio(self) -> Medio {
        match self {
            Pago::Efectivo { .. } => Medio::Efectivo,
            Pago::YapePlin => Medio::YapePlin,
            Pago::Tarjeta => Medio::Tarjeta,
        }
    }
}

/// Qué pasó al guardar una venta. Solo con `Nueva` hay cambios que confirmar.
///
/// Los productos van como están ahora, una vez cada uno, en el orden de las líneas.
#[derive(Debug, PartialEq, Eq)]
pub enum Vendido {
    Nueva(Vec<Producto>),
    /// El mismo pedido otra vez. `total` es el que se guardó.
    Repetida {
        total: Dinero,
        productos: Vec<Producto>,
    },
    /// Ese identificador ya es de otra venta.
    YaGuardada,
    /// La bodega no tiene alguno de los productos.
    NoExiste,
}

impl Escritura {
    /// Guarda la venta, sus líneas y lo que mueven en el stock (`valores.md`, «Al llegar»).
    pub async fn vender(&mut self, quien: Quien, venta: Venta<'_>) -> Result<Vendido, sqlx::Error> {
        todo!()
    }
}
