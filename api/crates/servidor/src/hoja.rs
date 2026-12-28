//! El dibujo de las etiquetas en el PDF (spec 018, `valores.md`, «Medidas» y «Nombre en la
//! etiqueta»). Las medidas van en milímetros, desde arriba y desde la izquierda.

use std::sync::OnceLock;

use contratos::TamanoEtiquetas;
use dominio::barras::barras;
use dominio::productos::Codigo;
use printpdf::{
    Color, FontId, Greyscale, Line, LinePoint, Mm, Op, PaintMode, ParsedFont, PdfDocument,
    PdfFontHandle, PdfPage, PdfSaveOptions, Point, Pt, Rect, TextItem,
};

const ANCHO: f32 = 50.0;
const ALTO: f32 = 25.0;

/// Lo que mide la página y cuántas etiquetas van juntas.
struct Papel {
    ancho: f32,
    alto: f32,
    columnas: usize,
    filas: usize,
    margen_izquierdo: f32,
    margen_de_arriba: f32,
    /// La línea gris por donde recortar.
    con_lineas: bool,
}

const A4: Papel = Papel {
    ancho: 210.0,
    alto: 297.0,
    columnas: 4,
    filas: 11,
    margen_izquierdo: 5.0,
    margen_de_arriba: 11.0,
    con_lineas: true,
};
const CARTA: Papel = Papel {
    ancho: 215.9,
    alto: 279.4,
    columnas: 4,
    filas: 10,
    margen_izquierdo: 8.0,
    margen_de_arriba: 14.7,
    con_lineas: true,
};
const ETIQUETERA: Papel = Papel {
    ancho: ANCHO,
    alto: ALTO,
    columnas: 1,
    filas: 1,
    margen_izquierdo: 0.0,
    margen_de_arriba: 0.0,
    con_lineas: false,
};

/// El gris de la línea: 0 es negro y 1, blanco.
const GRIS: f32 = 0.6;
const GROSOR_DE_LINEA: Pt = Pt(0.3);

const ANCHO_DE_RENGLON: f32 = 46.0;
const PUNTOS_DEL_NOMBRE: f32 = 7.5;
const BASE_DE_UN_RENGLON: f32 = 5.1;
const BASES_DE_DOS_RENGLONES: [f32; 2] = [3.6, 6.7];
const PUNTOS_DEL_PRECIO: f32 = 10.5;
const BASE_DEL_PRECIO: f32 = 10.8;
const MODULO: f32 = 0.375;
const ARRIBA_DE_LAS_BARRAS: f32 = 12.4;
const ABAJO_DE_LAS_BARRAS: f32 = 21.0;
/// Dónde empiezan las barras de 13 cifras y las de 8.
const INICIO_DE_13: f32 = 8.0;
const INICIO_DE_8: f32 = 12.5;
const PUNTOS_DE_LAS_CIFRAS: f32 = 7.0;
const BASE_DE_LAS_CIFRAS: f32 = 23.6;

const PUNTOS_POR_PULGADA: f32 = 72.0;
const MM_POR_PULGADA: f32 = 25.4;

/// Lo que se imprime de un producto y cuántas veces.
pub(crate) struct Etiqueta {
    pub(crate) nombre: String,
    /// En céntimos.
    pub(crate) precio: i64,
    pub(crate) por_kilo: bool,
    pub(crate) codigo: Codigo,
    pub(crate) cuantas: usize,
}

struct Letras {
    /// Poppins SemiBold: el nombre y las cifras.
    media: ParsedFont,
    /// Poppins Bold: el precio.
    negrita: ParsedFont,
}

fn letras() -> Option<&'static Letras> {
    static LETRAS: OnceLock<Option<Letras>> = OnceLock::new();
    LETRAS
        .get_or_init(|| {
            let leer = |nombre: &str, bytes| {
                let mut letra = ParsedFont::from_bytes(bytes, 0, &mut Vec::new())?;
                // Sin nombre, en el PDF saldría uno al azar.
                letra.font_name = Some(nombre.to_owned());
                Some(letra)
            };
            Some(Letras {
                media: leer(
                    "Poppins-SemiBold",
                    include_bytes!("../fuentes/Poppins_600SemiBold.ttf"),
                )?,
                negrita: leer(
                    "Poppins-Bold",
                    include_bytes!("../fuentes/Poppins_700Bold.ttf"),
                )?,
            })
        })
        .as_ref()
}

/// El dibujo de la letra para ese carácter, si lo tiene.
fn glifo(letra: &ParsedFont, c: char) -> Option<u16> {
    letra
        .lookup_glyph_index(u32::from(c))
        .filter(|&glifo| glifo != 0)
}

/// Lo que mide `texto` escrito con esa letra, en milímetros.
fn ancho(letra: &ParsedFont, puntos: f32, texto: &str) -> f32 {
    let unidades: u32 = texto
        .chars()
        .filter_map(|c| glifo(letra, c))
        .filter_map(|glifo| letra.get_glyph_width(glifo))
        .map(u32::from)
        .sum();
    unidades as f32 / f32::from(letra.units_per_em) * puntos * MM_POR_PULGADA / PUNTOS_POR_PULGADA
}

/// El nombre en uno o dos renglones, sin lo que la letra no tiene.
fn renglones(nombre: &str, letra: &ParsedFont) -> Vec<String> {
    let cabe = |texto: &str| ancho(letra, PUNTOS_DEL_NOMBRE, texto) <= ANCHO_DE_RENGLON;
    let dibujable: String = nombre
        .chars()
        .filter(|&c| c.is_whitespace() || glifo(letra, c).is_some())
        .collect();
    let mut hechos = Vec::new();
    let mut actual = String::new();
    for palabra in dibujable.split_whitespace() {
        let junto = if actual.is_empty() {
            palabra.to_owned()
        } else {
            format!("{actual} {palabra}")
        };
        if cabe(&junto) {
            actual = junto;
            continue;
        }
        if !actual.is_empty() {
            hechos.push(std::mem::take(&mut actual));
        }
        // Entra en su renglón, o se parte donde no quepa.
        for c in palabra.chars() {
            actual.push(c);
            if !cabe(&actual) && actual.chars().count() > 1 {
                actual.pop();
                hechos.push(std::mem::replace(&mut actual, c.to_string()));
            }
        }
        // Con tres renglones ya se sabe cómo termina.
        if hechos.len() > 2 {
            break;
        }
    }
    if !actual.is_empty() {
        hechos.push(actual);
    }
    if hechos.len() > 2 {
        hechos.truncate(2);
        if let Some(segundo) = hechos.last_mut() {
            let mut queda = std::mem::take(segundo);
            loop {
                *segundo = format!("{}…", queda.trim_end());
                if cabe(segundo) || queda.pop().is_none() {
                    break;
                }
            }
        }
    }
    hechos
}

fn en_soles(centimos: i64, por_kilo: bool) -> String {
    let unidad = if por_kilo { " el kilo" } else { "" };
    format!("S/ {}.{:02}{unidad}", centimos / 100, centimos % 100)
}

fn gris(cuanto: f32) -> Color {
    Color::Greyscale(Greyscale::new(cuanto, None))
}

/// Un punto de la página, medido desde arriba a la izquierda.
fn punto(papel: &Papel, x: f32, y: f32) -> Point {
    Point {
        x: Mm(x).into(),
        y: Mm(papel.alto - y).into(),
    }
}

/// Las líneas de las primeras `filas` de la hoja.
fn lineas(papel: &Papel, filas: usize, ops: &mut Vec<Op>) {
    let izquierda = papel.margen_izquierdo;
    let derecha = izquierda + papel.columnas as f32 * ANCHO;
    let arriba = papel.margen_de_arriba;
    let abajo = arriba + filas as f32 * ALTO;
    let linea = |desde, hasta| Op::DrawLine {
        line: Line {
            points: [desde, hasta]
                .map(|p| LinePoint { p, bezier: false })
                .to_vec(),
            is_closed: false,
        },
    };
    ops.push(Op::SetOutlineColor { col: gris(GRIS) });
    ops.push(Op::SetOutlineThickness {
        pt: GROSOR_DE_LINEA,
    });
    for fila in 0..=filas {
        let y = arriba + fila as f32 * ALTO;
        ops.push(linea(punto(papel, izquierda, y), punto(papel, derecha, y)));
    }
    for columna in 0..=papel.columnas {
        let x = izquierda + columna as f32 * ANCHO;
        ops.push(linea(punto(papel, x, arriba), punto(papel, x, abajo)));
    }
}

/// Una etiqueta ya medida: lo que se repite en cada copia.
struct Molde<'a> {
    nombre: Vec<(f32, String)>,
    precio: String,
    modulos: String,
    codigo: &'a str,
}

struct Lapiz<'a> {
    papel: &'a Papel,
    letras: &'a Letras,
    media: FontId,
    negrita: FontId,
}

impl Lapiz<'_> {
    /// Un renglón al centro de la etiqueta que empieza en `x`, `y`.
    fn escribir(
        &self,
        ops: &mut Vec<Op>,
        (x, y): (f32, f32),
        negrita: bool,
        puntos: f32,
        base: f32,
        texto: &str,
    ) {
        let (letra, id) = if negrita {
            (&self.letras.negrita, &self.negrita)
        } else {
            (&self.letras.media, &self.media)
        };
        let desde = x + (ANCHO - ancho(letra, puntos, texto)) / 2.0;
        ops.extend([
            Op::StartTextSection,
            Op::SetFont {
                font: PdfFontHandle::External(id.clone()),
                size: Pt(puntos),
            },
            Op::SetTextCursor {
                pos: punto(self.papel, desde, y + base),
            },
            Op::ShowText {
                items: vec![TextItem::Text(texto.to_owned())],
            },
            Op::EndTextSection,
        ]);
    }

    fn etiqueta(&self, ops: &mut Vec<Op>, donde: (f32, f32), molde: &Molde<'_>) {
        let (x, y) = donde;
        ops.push(Op::SetFillColor { col: gris(0.0) });
        for (base, renglon) in &molde.nombre {
            self.escribir(ops, donde, false, PUNTOS_DEL_NOMBRE, *base, renglon);
        }
        self.escribir(
            ops,
            donde,
            true,
            PUNTOS_DEL_PRECIO,
            BASE_DEL_PRECIO,
            &molde.precio,
        );
        let inicio = x + if molde.codigo.len() == 13 {
            INICIO_DE_13
        } else {
            INICIO_DE_8
        };
        // Los módulos negros seguidos van en un solo rectángulo.
        let mut modulo = 0;
        for tramo in molde.modulos.as_bytes().chunk_by(|a, b| a == b) {
            if tramo.first() == Some(&b'1') {
                let esquina = punto(
                    self.papel,
                    inicio + modulo as f32 * MODULO,
                    y + ABAJO_DE_LAS_BARRAS,
                );
                ops.push(Op::DrawRectangle {
                    rectangle: Rect {
                        x: esquina.x,
                        y: esquina.y,
                        width: Mm(tramo.len() as f32 * MODULO).into(),
                        height: Mm(ABAJO_DE_LAS_BARRAS - ARRIBA_DE_LAS_BARRAS).into(),
                        mode: Some(PaintMode::Fill),
                        winding_order: None,
                    },
                });
            }
            modulo += tramo.len();
        }
        self.escribir(
            ops,
            donde,
            false,
            PUNTOS_DE_LAS_CIFRAS,
            BASE_DE_LAS_CIFRAS,
            molde.codigo,
        );
    }
}

/// El PDF con las etiquetas en el orden dado. `None` si la letra que trae el programa no se lee.
pub(crate) fn dibujar(tamano: TamanoEtiquetas, etiquetas: &[Etiqueta]) -> Option<Vec<u8>> {
    let letras = letras()?;
    let papel = match tamano {
        TamanoEtiquetas::A4 => &A4,
        TamanoEtiquetas::Carta => &CARTA,
        TamanoEtiquetas::Etiquetera => &ETIQUETERA,
    };
    let mut documento = PdfDocument::new("Etiquetas");
    let lapiz = Lapiz {
        papel,
        letras,
        media: documento.add_font(&letras.media),
        negrita: documento.add_font(&letras.negrita),
    };
    let moldes: Vec<(Molde<'_>, usize)> = etiquetas
        .iter()
        .map(|etiqueta| {
            let nombre = renglones(&etiqueta.nombre, &letras.media);
            let bases: &[f32] = if nombre.len() == 1 {
                &[BASE_DE_UN_RENGLON]
            } else {
                &BASES_DE_DOS_RENGLONES
            };
            let molde = Molde {
                nombre: bases.iter().copied().zip(nombre).collect(),
                precio: en_soles(etiqueta.precio, etiqueta.por_kilo),
                modulos: barras(&etiqueta.codigo),
                codigo: etiqueta.codigo.cifras(),
            };
            (molde, etiqueta.cuantas)
        })
        .collect();
    let todas: Vec<&Molde<'_>> = moldes
        .iter()
        .flat_map(|(molde, cuantas)| std::iter::repeat_n(molde, *cuantas))
        .collect();
    let paginas = todas
        .chunks(papel.columnas * papel.filas)
        .map(|hoja| {
            let mut ops = Vec::new();
            if papel.con_lineas {
                lineas(papel, hoja.len().div_ceil(papel.columnas), &mut ops);
            }
            for (lugar, molde) in hoja.iter().enumerate() {
                let x = papel.margen_izquierdo + (lugar % papel.columnas) as f32 * ANCHO;
                let y = papel.margen_de_arriba + (lugar / papel.columnas) as f32 * ALTO;
                lapiz.etiqueta(&mut ops, (x, y), molde);
            }
            PdfPage::new(Mm(papel.ancho), Mm(papel.alto), ops)
        })
        .collect();
    Some(
        documento
            .with_pages(paginas)
            .save(&PdfSaveOptions::default(), &mut Vec::new()),
    )
}
