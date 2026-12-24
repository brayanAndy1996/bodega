//! Lo que un cliente paga de lo que debe (RF-032, RF-096 y S5).

use crate::Dinero;
use crate::ventas::Medio;

/// Cómo queda la cuenta después de un pago.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pagada {
    /// Lo que se le perdona, de 0 a 9 céntimos: solo en efectivo y solo si paga todo lo que debe.
    pub redondeo: Dinero,
    pub queda: Dinero,
}

/// Lo que entregó: más de S/ 0.00 y, en efectivo, terminado en cero.
///
/// `None` si no sirve, o si el medio es `Fiado`: nadie paga fiando.
pub fn monto_de_pago(_centimos: i64, _medio: Medio) -> Option<Dinero> {
    todo!("spec 011")
}

/// Paga todo quien entrega la deuda entera o, en efectivo, la deuda bajada a la decena.
///
/// `None` si el monto no sirve como [`monto_de_pago`] o es mayor que la deuda.
pub fn pagar(_deuda: Dinero, _monto: Dinero, _medio: Medio) -> Option<Pagada> {
    todo!("spec 011")
}
