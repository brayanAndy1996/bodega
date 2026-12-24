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

/// Categoría Cf de Unicode: marcas que no se ven, se cuelan al pegar o dan vuelta al texto.
/// Escrita a mano porque `dominio` no tiene dependencias.
pub(crate) fn es_marca_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{890}'..='\u{891}'
            | '\u{8e2}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{110bd}'
            | '\u{110cd}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0001}'
            | '\u{e0020}'..='\u{e007f}'
    )
}

pub(crate) fn es_guion(c: char) -> bool {
    matches!(c, '-' | '\u{2010}'..='\u{2015}' | '\u{2212}')
}

/// Nombre de bodega, producto o cliente, limpio: sin marcas invisibles ni espacios de sobra, de 1 a
/// `maximo` caracteres y con una letra o cifra al menos. Los rellenos coreanos, que Unicode
/// cuenta como letras, pasan a espacio. No admite más controles que el tabulador y el salto
/// de línea.
pub(crate) fn limpiar_nombre(texto: &str, maximo: usize) -> Option<String> {
    if texto
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
    {
        return None;
    }
    let sin_marcas: String = texto
        .chars()
        .filter(|&c| !es_marca_invisible(c))
        .map(|c| match c {
            '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}' => ' ',
            otro => otro,
        })
        .collect();
    let nombre = sin_marcas.split_whitespace().collect::<Vec<_>>().join(" ");
    let sirve = nombre.chars().count() <= maximo && nombre.chars().any(char::is_alphanumeric);
    sirve.then_some(nombre)
}

/// Lo que se ignora al leer un celular.
fn separa_cifras(c: char) -> bool {
    c.is_whitespace() || es_marca_invisible(c) || es_guion(c) || matches!(c, '.' | '(' | ')')
}

impl Celular {
    /// Acepta espacios, guiones, puntos, paréntesis, marcas invisibles y el prefijo 51 o +51.
    pub fn leer(texto: &str) -> Option<Self> {
        let limpio: String = texto.chars().filter(|&c| !separa_cifras(c)).collect();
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
        limpiar_nombre(texto, 40).map(Self)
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
