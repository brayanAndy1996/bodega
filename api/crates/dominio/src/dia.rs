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

/// Cuántos días tiene ese mes. `None` si no va de 1 a 12.
fn dias_del_mes(anio: i32, mes: i32) -> Option<i32> {
    let bisiesto = anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0);
    Some(match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bisiesto => 29,
        2 => 28,
        _ => return None,
    })
}

/// Los días que van del 0000-03-01 al 1970-01-01, y al 9999-12-31.
const PRIMERO: i32 = 719_468;
const ULTIMO: i32 = 3_652_364;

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
        let ultimo = dias_del_mes(anio, mes)?;
        (anio >= 1970 && (1..=ultimo).contains(&dia)).then_some(Self { anio, mes, dia })
    }

    /// El día que cae `dias` después, o antes si es negativo. `None` si no va de 1970 a 9999.
    pub fn mas_dias(self, dias: i32) -> Option<Self> {
        let numero = self.numero().checked_add(dias)?;
        (PRIMERO..=ULTIMO)
            .contains(&numero)
            .then(|| Self::de_numero(numero))
    }

    /// Cuántos días faltan para `otro`. `None` si ya pasó.
    pub(crate) fn faltan_para(self, otro: Self) -> Option<u32> {
        u32::try_from(otro.numero() - self.numero()).ok()
    }

    /// El mismo día, `meses` después; si ese mes no lo tiene, el último que tenga. `None` si pasa del
    /// año 9999.
    pub fn mas_meses(self, meses: u32) -> Option<Self> {
        let van = (self.anio * 12 + self.mes - 1).checked_add(i32::try_from(meses).ok()?)?;
        let (anio, mes) = (van / 12, van % 12 + 1);
        if anio > 9999 {
            return None;
        }
        let dia = self.dia.min(dias_del_mes(anio, mes)?);
        Some(Self { anio, mes, dia })
    }

    /// Los días que van desde el 0000-03-01. El año se cuenta desde marzo: así el 29 de febrero
    /// queda al final.
    fn numero(self) -> i32 {
        let anio = if self.mes > 2 {
            self.anio
        } else {
            self.anio - 1
        };
        let del_anio = (153 * ((self.mes + 9) % 12) + 2) / 5 + self.dia - 1;
        anio * 365 + anio / 4 - anio / 100 + anio / 400 + del_anio
    }

    /// Al revés que [`Dia::numero`], de a 400 años, que siempre tienen los mismos días.
    fn de_numero(numero: i32) -> Self {
        let (ciclo, resto) = (numero / 146_097, numero % 146_097);
        let anio = (resto - resto / 1460 + resto / 36_524 - resto / 146_096) / 365;
        let del_anio = resto - (365 * anio + anio / 4 - anio / 100);
        let desde_marzo = (5 * del_anio + 2) / 153;
        let dia = del_anio - (153 * desde_marzo + 2) / 5 + 1;
        let mes = (desde_marzo + 2) % 12 + 1;
        let anio = ciclo * 400 + anio + i32::from(mes <= 2);
        Self { anio, mes, dia }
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
