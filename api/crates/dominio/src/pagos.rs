//! Lo que un cliente paga de lo que debe (RF-032, RF-096 y S5).

use crate::ventas::Medio;
use crate::{Dinero, redondeo_efectivo};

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
pub fn monto_de_pago(centimos: i64, medio: Medio) -> Option<Dinero> {
    let sirve = match medio {
        Medio::Efectivo => centimos % 10 == 0,
        Medio::YapePlin | Medio::Tarjeta => true,
        Medio::Fiado => false,
    };
    (sirve && centimos > 0).then_some(Dinero(centimos))
}

/// Paga todo quien entrega la deuda entera o, en efectivo, la deuda bajada a la decena.
///
/// `None` si el monto no sirve como [`monto_de_pago`] o es mayor que la deuda.
pub fn pagar(deuda: Dinero, monto: Dinero, medio: Medio) -> Option<Pagada> {
    let monto = monto_de_pago(monto.0, medio).filter(|monto| *monto <= deuda)?;
    let falta = Dinero(deuda.0 - monto.0);
    // En efectivo, lo que falta no llega a una moneda.
    if medio == Medio::Efectivo && monto == redondeo_efectivo(deuda) {
        return Some(Pagada {
            redondeo: falta,
            queda: Dinero(0),
        });
    }
    Some(Pagada {
        redondeo: Dinero(0),
        queda: falta,
    })
}
