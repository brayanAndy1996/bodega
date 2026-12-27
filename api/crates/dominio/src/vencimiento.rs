//! La fecha de vencimiento de un producto: una sola, la más próxima (RF-012; spec 017, `valores.md`,
//! «Topes» y «Al recibir»).

use crate::dia::Dia;

/// Si esa fecha se puede anotar: del año 2020 al 2099. Una que ya pasó también.
pub fn vencimiento_vale(vence: Dia) -> bool {
    (2020..=2099).contains(&vence.anio)
}

/// La fecha con que se queda el producto al recibir más. `habia` es su stock antes de sumar, y
/// `contado`, si alguien ya lo había contado.
pub fn queda(vencia: Option<Dia>, nueva: Option<Dia>, habia: i64, contado: bool) -> Option<Dia> {
    // Lo de antes se acabó: su fecha ya no dice nada.
    if contado && habia <= 0 {
        return nueva;
    }
    vencia.into_iter().chain(nueva).min()
}
