//! Cuántos nombres se preguntan afuera (spec 018, `valores.md`, «Cuánto se pregunta y se recuerda»).

/// Las preguntas ya hechas: las de todo el servidor y las de cada bodega.
#[derive(Debug, Default)]
pub struct Cupo {}

/// Si `bodega` puede preguntar en `segundo`, que solo avanza. Al dar `true` ya la cuenta; al dar
/// `false` no cuenta nada.
pub fn tomar(_cupo: &mut Cupo, _bodega: u128, _segundo: u64) -> bool {
    todo!("spec 018")
}
