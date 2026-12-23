//! Un día del calendario, como lo pide la lista de ventas (spec 009).

/// Un día que existe, del año 1970 al 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dia {
    pub anio: i32,
    /// De 1 a 12.
    pub mes: i32,
    pub dia: i32,
}

impl Dia {
    /// Lee «2026-12-22»: cuatro, dos y dos cifras. `None` si no es así o ese día no existe.
    pub fn leer(_texto: &str) -> Option<Self> {
        todo!("spec 009")
    }
}
