//! Celular, nombre de la bodega y PIN: qué se acepta (RF-001, RF-002 y RF-083).

/// Celular peruano: 9 cifras que empiezan en 9. Sin `Debug`: no debe llegar a un registro.
#[derive(Clone, PartialEq, Eq)]
pub struct Celular(String);

/// Nombre de una bodega: de 1 a 40 caracteres, sin espacios de sobra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NombreBodega(String);

/// Por qué no se acepta un PIN nuevo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinRechazado {
    /// No son 6 cifras.
    Invalido,
    /// Está en la lista de PIN fáciles.
    Facil,
}

/// Líneas y diagonales del teclado numérico que no cubren las otras reglas.
const PATRONES_DE_TECLADO: [&str; 8] = [
    "147258", "258369", "147369", "159357", "159753", "789456", "456123", "123321",
];

impl Celular {
    /// Acepta espacios, guiones, puntos, paréntesis y el prefijo 51 o +51.
    pub fn leer(texto: &str) -> Option<Self> {
        let limpio: String = texto
            .chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '.' | '(' | ')'))
            .collect();
        let cifras = match limpio.strip_prefix("+51") {
            Some(resto) => resto,
            None if limpio.chars().count() == 11 => limpio.strip_prefix("51").unwrap_or(&limpio),
            None => &limpio,
        };
        let sirve = cifras.len() == 9
            && cifras.starts_with('9')
            && cifras.bytes().all(|b| b.is_ascii_digit());
        sirve.then(|| Self(cifras.to_owned()))
    }

    /// Las 9 cifras.
    pub fn cifras(&self) -> &str {
        &self.0
    }
}

impl NombreBodega {
    pub fn leer(texto: &str) -> Option<Self> {
        let nombre = texto.split_whitespace().collect::<Vec<_>>().join(" ");
        let sirve = nombre.chars().count() <= 40
            && nombre.chars().any(char::is_alphanumeric)
            && !nombre.chars().any(char::is_control);
        sirve.then_some(Self(nombre))
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// `true` si son 6 cifras.
pub fn tiene_forma_de_pin(pin: &str) -> bool {
    pin.len() == 6 && pin.bytes().all(|b| b.is_ascii_digit())
}

/// Decide si `pin` sirve como PIN nuevo de la persona con ese `celular`.
pub fn revisar_pin_nuevo(pin: &str, celular: &Celular) -> Result<(), PinRechazado> {
    let &[a, b, c, d, e, f] = pin.as_bytes() else {
        return Err(PinRechazado::Invalido);
    };
    if !tiene_forma_de_pin(pin) {
        return Err(PinRechazado::Invalido);
    }
    let cifras = [a, b, c, d, e, f].map(|cifra| cifra - b'0');
    // Sumar 9 es restar 1: después del 9 viene el 0 en los dos sentidos.
    let en_escalera = |paso: u8| cifras.windows(2).all(|p| p[1] == (p[0] + paso) % 10);
    let facil = en_escalera(0)
        || en_escalera(1)
        || en_escalera(9)
        || (a, b, c, d) == (c, d, e, f)
        || (a, b, c) == (d, e, f)
        || (a == b && c == d && e == f)
        || (a == b && b == c && d == e && e == f)
        || PATRONES_DE_TECLADO.contains(&pin)
        || celular.cifras().ends_with(pin);
    if facil {
        Err(PinRechazado::Facil)
    } else {
        Ok(())
    }
}
