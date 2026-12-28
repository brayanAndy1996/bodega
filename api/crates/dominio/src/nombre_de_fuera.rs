//! El nombre de un producto según una lista de fuera (RF-015; spec 018, `valores.md`, «Nombre que
//! llega»).

use crate::acceso::es_marca_invisible;
use crate::productos::NombreProducto;

/// De cada texto solo se miran los primeros caracteres.
const SE_MIRAN: usize = 1_000;
/// Lo que mide un nombre como máximo.
const LARGO: usize = 60;
/// Letras que necesita un nombre o una marca.
const LETRAS_MINIMAS: usize = 2;
/// Lo que mide una cantidad como máximo.
const LARGO_DE_CANTIDAD: usize = 12;
/// Además de letras y cifras, lo que queda al limpiar.
const SIGNOS: &str = ".,%/+-'()°&!:";

/// Las tildes que llegan sueltas: la marca, las letras que la reciben y cómo quedan.
const TILDES: [(char, &str, &str); 9] = [
    (
        '\u{300}',
        "AEIOUNaeioun",
        "\u{c0}\u{c8}\u{cc}\u{d2}\u{d9}\u{1f8}\u{e0}\u{e8}\u{ec}\u{f2}\u{f9}\u{1f9}",
    ),
    (
        '\u{301}',
        "AEIOUYCNSZLRaeiouycnszlr",
        "ÁÉÍÓÚÝĆŃŚŹĹŔáéíóúýćńśźĺŕ",
    ),
    (
        '\u{302}',
        "AEIOUCGHJSWYaeioucghjswy",
        "ÂÊÎÔÛĈĜĤĴŜŴŶâêîôûĉĝĥĵŝŵŷ",
    ),
    ('\u{303}', "ANOIUanoiu", "ÃÑÕĨŨãñõĩũ"),
    ('\u{304}', "AEIOUaeiou", "ĀĒĪŌŪāēīōū"),
    ('\u{308}', "AEIOUYaeiouy", "ÄËÏÖÜŸäëïöüÿ"),
    ('\u{30a}', "AUau", "ÅŮåů"),
    ('\u{30c}', "CSZERNcszern", "ČŠŽĚŘŇčšžěřň"),
    ('\u{327}', "CSTcst", "ÇŞŢçşţ"),
];

/// Lo que dice esa lista. Lo escribe cualquiera: aquí llega sin limpiar.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeFuera<'a> {
    pub en_espanol: Option<&'a str>,
    /// En el idioma principal del producto.
    pub general: Option<&'a str>,
    /// Separadas por comas: vale la primera.
    pub marcas: Option<&'a str>,
    /// Lo que trae el envase, como «400 g».
    pub cantidad: Option<&'a str>,
}

fn es_letra_latina(c: char) -> bool {
    matches!(
        c,
        'A'..='Z'
            | 'a'..='z'
            | 'ª'
            | 'º'
            | '\u{c0}'..='\u{d6}'
            | '\u{d8}'..='\u{f6}'
            | '\u{f8}'..='\u{24f}'
            | '\u{1e00}'..='\u{1eff}'
    )
}

/// Trae `<`, `>` o algo como `&quot;` o `&#39;`: es un pedazo de página, no un nombre.
fn trae_marcado(texto: &str) -> bool {
    texto.contains(['<', '>'])
        || texto.split('&').skip(1).any(|resto| {
            let resto = resto.strip_prefix('#').unwrap_or(resto);
            let largo = resto
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(resto.len());
            largo > 0 && resto[largo..].starts_with(';')
        })
}

/// La letra con su tilde, si esa pareja se conoce.
fn juntar(letra: char, marca: char) -> Option<char> {
    let (_, sin, con) = TILDES.iter().find(|(tilde, _, _)| *tilde == marca)?;
    let lugar = sin.chars().position(|c| c == letra)?;
    con.chars().nth(lugar)
}

/// El texto limpio. `None` si no sirve: trae marcado o letras que no son latinas.
fn limpiar(texto: &str) -> Option<String> {
    let inicio: String = texto.chars().take(SE_MIRAN).collect();
    if trae_marcado(&inicio) {
        return None;
    }
    let mut juntas = String::with_capacity(inicio.len());
    for c in inicio.chars().filter(|&c| !es_marca_invisible(c)) {
        let junta = juntas
            .chars()
            .next_back()
            .and_then(|letra| juntar(letra, c));
        match junta {
            Some(junta) => {
                juntas.pop();
                juntas.push(junta);
            }
            None => juntas.push(c),
        }
    }
    if juntas
        .chars()
        .any(|c| c.is_alphabetic() && !es_letra_latina(c))
    {
        return None;
    }
    let quedan: String = juntas
        .chars()
        .map(|c| {
            if es_letra_latina(c) || c.is_ascii_digit() || SIGNOS.contains(c) {
                c
            } else {
                ' '
            }
        })
        .collect();
    Some(quedan.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Un nombre o una marca: limpio y con dos letras al menos.
fn con_letras(texto: Option<&str>) -> Option<String> {
    let limpio = limpiar(texto?)?;
    let letras = limpio.chars().filter(|&c| es_letra_latina(c)).count();
    (letras >= LETRAS_MINIMAS).then_some(limpio)
}

fn una_cantidad(texto: Option<&str>) -> Option<String> {
    let limpio = limpiar(texto?)?;
    let sirve = limpio.starts_with(|c: char| c.is_ascii_digit())
        && limpio.chars().any(es_letra_latina)
        && limpio.chars().count() <= LARGO_DE_CANTIDAD;
    sirve.then_some(limpio)
}

/// Las palabras que entran en [`LARGO`]. Si ni la primera entra, se corta.
fn cortar(nombre: &str) -> String {
    let Some((hasta, siguiente)) = nombre.char_indices().nth(LARGO) else {
        return nombre.to_owned();
    };
    let entra = &nombre[..hasta];
    if siguiente == ' ' {
        return entra.to_owned();
    }
    entra
        .rsplit_once(' ')
        .map_or(entra, |(antes, _)| antes)
        .to_owned()
}

/// Sin espacios ni mayúsculas, para ver si algo ya está.
fn apretado(texto: &str) -> String {
    texto
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Suma `parte` al nombre si no está ya y si entra.
fn sumar(nombre: &mut String, parte: &str) {
    let ya_esta = apretado(nombre).contains(&apretado(parte));
    if !ya_esta && nombre.chars().count() + 1 + parte.chars().count() <= LARGO {
        nombre.push(' ');
        nombre.push_str(parte);
    }
}

/// El nombre listo para la casilla, con su marca y su cantidad. `None` si ninguno sirve.
pub fn nombre_de_fuera(datos: DeFuera<'_>) -> Option<NombreProducto> {
    let mut nombre = cortar(&con_letras(datos.en_espanol).or_else(|| con_letras(datos.general))?);
    let marca = datos.marcas.and_then(|marcas| marcas.split(',').next());
    if let Some(marca) = con_letras(marca) {
        sumar(&mut nombre, &marca);
    }
    if let Some(cantidad) = una_cantidad(datos.cantidad) {
        sumar(&mut nombre, &cantidad);
    }
    NombreProducto::leer(&nombre)
}
