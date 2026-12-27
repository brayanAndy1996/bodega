//! La fecha de vencimiento de un producto: una sola, la más próxima (RF-012; spec 017, `valores.md`,
//! «Topes» y «Al recibir»).

use crate::dia::Dia;

/// Si esa fecha se puede anotar: del año 2020 al 2099. Una que ya pasó también.
pub fn vencimiento_vale(_vence: Dia) -> bool {
    todo!("spec 017")
}

/// La fecha con que se queda el producto al recibir más. `habia` es su stock antes de sumar, y
/// `contado`, si alguien ya lo había contado.
pub fn queda(
    _vencia: Option<Dia>,
    _nueva: Option<Dia>,
    _habia: i64,
    _contado: bool,
) -> Option<Dia> {
    todo!("spec 017")
}
