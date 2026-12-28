//! Un día del calendario, como lo pide la lista de ventas (spec 009), y un mes, como lo piden los
//! gastos y las compras (spec 016).

/// El número que dicen esas cifras ASCII; `None` si alguna no lo es.
fn numero(cifras: &[u8]) -> Option<i32> {
    cifras.iter().try_fold(0, |van, cifra| {
        cifra
            .is_ascii_digit()
            .then(|| van * 10 + i32::from(cifra - b'0'))
    })
}

/// Un día que existe, del año 1970 al 9999. Va antes que otro si es menor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

    /// El día que cae `dias` después, o antes si es negativo. `None` si no va de 1970 a 9999.
    pub fn mas_dias(self, dias: i32) -> Option<Self> {
        let _ = dias;
        todo!("spec 020, B1")
    }

    /// El mismo día, `meses` después; si ese mes no lo tiene, el último que tenga. `None` si pasa del
    /// año 9999.
    pub fn mas_meses(self, meses: u32) -> Option<Self> {
        let _ = meses;
        todo!("spec 020, B1")
    }
}

/// Un mes del año 1970 al 9999. Va antes que otro si es menor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mes {
    pub anio: i32,
    /// De 1 a 12.
    pub mes: i32,
}

impl Mes {
    /// Lee «2026-12»: cuatro y dos cifras. `None` si no es así o ese mes no existe.
    pub fn leer(texto: &str) -> Option<Self> {
        let &[a, b, c, d, b'-', e, f] = texto.as_bytes() else {
            return None;
        };
        let (anio, mes) = (numero(&[a, b, c, d])?, numero(&[e, f])?);
        (anio >= 1970 && (1..=12).contains(&mes)).then_some(Self { anio, mes })
    }

    /// El mes de ese día.
    pub fn de(Dia { anio, mes, .. }: Dia) -> Self {
        Self { anio, mes }
    }
}
