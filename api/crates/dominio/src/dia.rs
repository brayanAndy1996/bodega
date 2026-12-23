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
    pub fn leer(texto: &str) -> Option<Self> {
        let &[a, b, c, d, b'-', e, f, b'-', g, h] = texto.as_bytes() else {
            return None;
        };
        let numero = |cifras: &[u8]| {
            cifras.iter().try_fold(0, |van, cifra| {
                cifra
                    .is_ascii_digit()
                    .then(|| van * 10 + i32::from(cifra - b'0'))
            })
        };
        let (anio, mes, dia) = (numero(&[a, b, c, d])?, numero(&[e, f])?, numero(&[g, h])?);
        let bisiesto = anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0);
        let ultimo = match mes {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if bisiesto => 29,
            2 => 28,
            _ => return None,
        };
        (anio >= 1970 && (1..=ultimo).contains(&dia)).then_some(Self { anio, mes, dia })
    }
}
