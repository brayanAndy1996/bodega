//! Spec 018, etiquetas en el servidor: CA-1, CA-2 y CA-4 a CA-7. Las medidas, los renglones y los
//! errores se copian de `contrato/valores.md`, «Medidas» y «Nombre en la etiqueta». El PDF se abre
//! con `hayro` y las barras se leen con ZXing: nada de esto usa el código que dibuja.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use comun::*;
use hayro::hayro_interpret::font::GlyphRun;
use hayro::hayro_interpret::util::TransformExt;
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, Paint, SoftMask, interpret_page,
};
use hayro::hayro_syntax::Pdf;
use hayro::kurbo::{BezPath, Point, Rect, Shape};
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tower::ServiceExt;

const ETIQUETAS_INVALIDAS: Fallo = (
    422,
    r#"{"codigo":"etiquetas_invalidas","mensaje":"Puedes hacer de 1 a 200 etiquetas por vez."}"#,
);

/// Los 200 códigos de CA-2, de 13 y 8 cifras. Los tres primeros son los de la tabla de «Medidas»;
/// los demás salieron de un guion aparte.
const CODIGOS: &str = include_str!("comun/codigos_de_etiquetas.txt");

/// La tabla de «Medidas».
struct Papel {
    tamano: &'static str,
    ancho: f64,
    alto: f64,
    columnas: usize,
    filas: usize,
    izquierdo: f64,
    arriba: f64,
    paginas_de_200: usize,
}

const A4: Papel = Papel {
    tamano: "a4",
    ancho: 210.0,
    alto: 297.0,
    columnas: 4,
    filas: 11,
    izquierdo: 5.0,
    arriba: 11.0,
    paginas_de_200: 5,
};
const CARTA: Papel = Papel {
    tamano: "carta",
    ancho: 215.9,
    alto: 279.4,
    columnas: 4,
    filas: 10,
    izquierdo: 8.0,
    arriba: 14.7,
    paginas_de_200: 5,
};
const ETIQUETERA: Papel = Papel {
    tamano: "etiquetera",
    ancho: 50.0,
    alto: 25.0,
    columnas: 1,
    filas: 1,
    izquierdo: 0.0,
    arriba: 0.0,
    paginas_de_200: 200,
};

impl Papel {
    fn por_hoja(&self) -> usize {
        self.columnas * self.filas
    }

    /// La esquina de arriba a la izquierda de ese lugar de la hoja.
    fn esquina(&self, lugar: usize) -> (f64, f64) {
        (
            self.izquierdo + (lugar % self.columnas) as f64 * 50.0,
            self.arriba + (lugar / self.columnas) as f64 * 25.0,
        )
    }
}

// --- Montaje ---

async fn crear(prueba: &Prueba, bodega: &str, n: u32, codigo: &str, nombre: &str, precio: i64) {
    let nombre = nombre.replace('\'', "''");
    prueba
        .producto(bodega, &id(n), codigo, &nombre, "unidad", precio)
        .await;
}

/// 200 productos, cada uno con su código de [`CODIGOS`].
async fn doscientos(prueba: &Prueba, bodega: &str) -> Vec<(u32, i64)> {
    for (n, codigo) in (1..).zip(CODIGOS.lines()) {
        crear(
            prueba,
            bodega,
            n,
            codigo,
            &format!("Producto inventado de nombre largo número {n}"),
            i64::from(n) * 10,
        )
        .await;
    }
    (1..=200).map(|n| (n, 1)).collect()
}

fn cuerpo(tamano: &str, lista: &[(u32, i64)]) -> Value {
    let etiquetas: Vec<Value> = lista
        .iter()
        .map(|&(n, cuantas)| json!({ "producto_id": id(n), "cuantas": cuantas }))
        .collect();
    json!({ "tamano": tamano, "etiquetas": etiquetas })
}

/// Estado, tipo, caché y los bytes, que `pedir` no conserva.
async fn pedir_pdf(app: &Router, token: &str, cuerpo: Value) -> (u16, String, String, Vec<u8>) {
    let pedido = Request::builder()
        .method("POST")
        .uri("/v1/etiquetas")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let respuesta = app.clone().oneshot(pedido).await.unwrap();
    let estado = respuesta.status().as_u16();
    let cabeceras = respuesta.headers().clone();
    let cabecera = |nombre| {
        cabeceras
            .get(nombre)
            .map(|v| v.to_str().unwrap().to_owned())
            .unwrap_or_default()
    };
    let tipo = cabecera(header::CONTENT_TYPE);
    let cache = cabecera(header::CACHE_CONTROL);
    let bytes = to_bytes(respuesta.into_body(), 64 * 1024 * 1024)
        .await
        .unwrap();
    (estado, tipo, cache, bytes.to_vec())
}

async fn etiquetas(app: &Router, token: &str, tamano: &str, lista: &[(u32, i64)]) -> Vec<u8> {
    let (estado, tipo, cache, bytes) = pedir_pdf(app, token, cuerpo(tamano, lista)).await;
    assert_eq!(estado, 200, "{}", String::from_utf8_lossy(&bytes));
    assert_eq!(tipo, "application/pdf");
    assert_eq!(cache, "no-store");
    bytes
}

// --- Leer el PDF ---

struct Linea {
    desde: (f64, f64),
    hasta: (f64, f64),
    grosor: f64,
    gris: f32,
}

struct Letra {
    x: f64,
    base: f64,
    puntos: f64,
    texto: String,
}

/// Una página, en milímetros desde arriba y desde la izquierda.
#[derive(Default)]
struct Hoja {
    ancho: f64,
    alto: f64,
    lineas: Vec<Linea>,
    negros: Vec<Rect>,
    letras: Vec<Letra>,
}

/// De puntos a milímetros.
fn mm(puntos: f64) -> f64 {
    puntos * 25.4 / 72.0
}

fn gris_de(paint: &Paint<'_>) -> f32 {
    let Paint::Color(color) = paint else {
        panic!("un relleno que no es un color");
    };
    let [r, g, b, a] = color.to_rgba().components();
    assert!((r - g).abs() < 0.01 && (g - b).abs() < 0.01 && a > 0.99);
    r
}

impl<'a> Device<'a> for Hoja {
    fn draw_path(&mut self, path: &BezPath, props: DrawProps<'a>, modo: &DrawMode) {
        let caja = (props.transform * path.clone()).bounding_box();
        match modo {
            DrawMode::Stroke(trazo) => self.lineas.push(Linea {
                desde: (mm(caja.x0), mm(caja.y0)),
                hasta: (mm(caja.x1), mm(caja.y1)),
                grosor: f64::from(trazo.line_width),
                gris: gris_de(&props.paint),
            }),
            DrawMode::Fill(_) => {
                assert!(gris_de(&props.paint) < 0.01, "una barra que no es negra");
                self.negros.push(Rect::new(
                    mm(caja.x0),
                    mm(caja.y0),
                    mm(caja.x1),
                    mm(caja.y1),
                ));
            }
            _ => panic!("un dibujo que no es línea ni relleno"),
        }
    }

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        for glifo in run.glyphs() {
            let lugar = props.transform * glifo.transform();
            let punto = lugar * Point::ZERO;
            self.letras.push(Letra {
                x: mm(punto.x),
                base: mm(punto.y),
                // La letra mide 1 000 unidades por cuadratín.
                puntos: glifo.transform().as_coeffs()[0] * 1000.0,
                texto: match glifo.as_unicode().expect("una letra sin su texto") {
                    hayro::hayro_interpret::hayro_cmap::BfString::Char(c) => c.to_string(),
                    hayro::hayro_interpret::hayro_cmap::BfString::String(s) => s,
                },
            });
        }
    }

    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {
        panic!("las etiquetas no llevan imágenes");
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

fn abrir(bytes: &[u8]) -> Pdf {
    Pdf::new(bytes.to_vec()).expect("no es un PDF")
}

fn leer(bytes: &[u8]) -> Vec<Hoja> {
    let pdf = abrir(bytes);
    pdf.pages()
        .iter()
        .map(|pagina| {
            let (ancho, alto) = pagina.render_dimensions();
            let mut hoja = Hoja {
                ancho: mm(f64::from(ancho)),
                alto: mm(f64::from(alto)),
                ..Hoja::default()
            };
            let cache = InterpreterCache::new();
            // Sin ninguna letra de reserva: solo se dibuja la que trae el PDF.
            let ajustes = InterpreterSettings {
                font_resolver: std::sync::Arc::new(|_| None),
                ..InterpreterSettings::default()
            };
            let mut contexto = Context::new(
                pagina.initial_transform(true).to_kurbo(),
                Rect::new(0.0, 0.0, f64::from(ancho), f64::from(alto)),
                &cache,
                pagina.xref(),
                ajustes,
            );
            interpret_page(pagina, &mut contexto, &mut hoja);
            hoja
        })
        .collect()
}

/// Un renglón de una etiqueta.
#[derive(Debug)]
struct Renglon {
    /// Desde el borde de arriba de la etiqueta.
    base: f64,
    puntos: f64,
    /// Dónde empieza la primera letra y la última, desde el borde izquierdo.
    primera: f64,
    ultima: f64,
    texto: String,
}

#[derive(Debug)]
struct Vista {
    renglones: Vec<Renglon>,
    /// Un carácter por módulo de 0.375: `1` es negro.
    modulos: String,
}

impl Vista {
    fn textos(&self) -> Vec<&str> {
        self.renglones.iter().map(|r| r.texto.as_str()).collect()
    }

    /// El código: el renglón de abajo.
    fn codigo(&self) -> &str {
        &self.renglones.last().unwrap().texto
    }

    fn nombre(&self) -> Vec<&str> {
        let textos = self.textos();
        textos[..textos.len() - 2].to_vec()
    }

    fn precio(&self) -> &str {
        &self.renglones[self.renglones.len() - 2].texto
    }
}

#[track_caller]
fn casi(hay: f64, debe: f64, que: &str) {
    assert!(
        (hay - debe).abs() < 0.01,
        "{que}: {hay}, y debía ser {debe}"
    );
}

/// La etiqueta de ese lugar, comprobando las medidas de sus barras.
fn etiqueta(hoja: &Hoja, papel: &Papel, lugar: usize) -> Option<Vista> {
    let (x, y) = papel.esquina(lugar);
    let dentro = |px: f64, py: f64| {
        px > x - 0.01 && px < x + 50.0 - 0.01 && py > y - 0.01 && py < y + 25.0 - 0.01
    };
    let mut negros: Vec<&Rect> = hoja.negros.iter().filter(|r| dentro(r.x0, r.y0)).collect();
    let mut por_base = BTreeMap::<i64, Vec<&Letra>>::new();
    for letra in hoja.letras.iter().filter(|l| dentro(l.x, l.base)) {
        por_base
            .entry(((letra.base - y) * 100.0).round() as i64)
            .or_default()
            .push(letra);
    }
    if negros.is_empty() && por_base.is_empty() {
        return None;
    }
    let renglones: Vec<Renglon> = por_base
        .into_values()
        .map(|mut letras| {
            letras.sort_by(|a, b| a.x.total_cmp(&b.x));
            Renglon {
                base: letras[0].base - y,
                puntos: letras[0].puntos,
                primera: letras[0].x - x,
                ultima: letras[letras.len() - 1].x - x,
                texto: letras.iter().map(|l| l.texto.as_str()).collect(),
            }
        })
        .collect();
    let largo = renglones.last().unwrap().texto.len();
    let (inicio, cuantos) = match largo {
        13 => (8.0, 95),
        8 => (12.5, 67),
        _ => panic!("un código de {largo} cifras"),
    };
    negros.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    let mut modulos = vec![b'0'; cuantos];
    for barra in &negros {
        casi(barra.y0 - y, 12.4, "arriba de las barras");
        casi(barra.y1 - y, 21.0, "abajo de las barras");
        let desde = (barra.x0 - x - inicio) / 0.375;
        let ancho = barra.width() / 0.375;
        assert!(
            (desde - desde.round()).abs() < 0.01 && (ancho - ancho.round()).abs() < 0.01,
            "una barra fuera de los módulos: {barra:?}"
        );
        let desde = desde.round() as usize;
        modulos[desde..desde + ancho.round() as usize].fill(b'1');
    }
    casi(negros[0].x0 - x, inicio, "donde empiezan las barras");
    casi(
        negros[negros.len() - 1].x1 - x,
        inicio + cuantos as f64 * 0.375,
        "donde terminan",
    );
    Some(Vista {
        renglones,
        modulos: String::from_utf8(modulos).unwrap(),
    })
}

/// Las etiquetas de una hoja, en orden. Todo lo escrito y todo lo negro cae en alguna.
fn de_la_hoja(hoja: &Hoja, papel: &Papel) -> Vec<Vista> {
    casi(hoja.ancho, papel.ancho, "ancho de la página");
    casi(hoja.alto, papel.alto, "alto de la página");
    let lugares: Vec<Option<Vista>> = (0..papel.por_hoja())
        .map(|lugar| etiqueta(hoja, papel, lugar))
        .collect();
    let cuantas = lugares.iter().take_while(|una| una.is_some()).count();
    assert!(
        lugares[cuantas..].iter().all(Option::is_none),
        "quedó un hueco entre las etiquetas"
    );
    let vistas: Vec<Vista> = lugares.into_iter().flatten().collect();
    let letras: usize = vistas
        .iter()
        .flat_map(|v| &v.renglones)
        .map(|r| r.texto.chars().count())
        .sum();
    assert_eq!(
        letras,
        hoja.letras.len(),
        "hay letras fuera de las etiquetas"
    );
    comprobar_lineas(hoja, papel, vistas.len());
    vistas
}

/// Grises, de 0.3 puntos, y solo en las filas con etiquetas. En la etiquetera no hay.
fn comprobar_lineas(hoja: &Hoja, papel: &Papel, cuantas: usize) {
    if papel.tamano == "etiquetera" {
        assert!(hoja.lineas.is_empty(), "la etiquetera lleva líneas");
        return;
    }
    let filas = cuantas.div_ceil(papel.columnas);
    let decimas = |v: f64| (v * 100.0).round() as i64;
    let mut hay: Vec<[i64; 4]> = hoja
        .lineas
        .iter()
        .map(|l| {
            casi(l.grosor, 0.3, "grosor de la línea");
            assert!(l.gris > 0.2 && l.gris < 0.9, "no es gris: {}", l.gris);
            [l.desde.0, l.desde.1, l.hasta.0, l.hasta.1].map(decimas)
        })
        .collect();
    let derecha = papel.izquierdo + papel.columnas as f64 * 50.0;
    let abajo = papel.arriba + filas as f64 * 25.0;
    let mut debe: Vec<[i64; 4]> = (0..=filas)
        .map(|fila| {
            let y = papel.arriba + fila as f64 * 25.0;
            [papel.izquierdo, y, derecha, y].map(decimas)
        })
        .chain((0..=papel.columnas).map(|columna| {
            let x = papel.izquierdo + columna as f64 * 50.0;
            [x, papel.arriba, x, abajo].map(decimas)
        }))
        .collect();
    hay.sort_unstable();
    debe.sort_unstable();
    assert_eq!(hay, debe, "{}: las líneas de {cuantas}", papel.tamano);
}

/// Las letras de cada renglón, donde dice «Dentro de la etiqueta».
fn comprobar_renglones(vista: &Vista) {
    let n = vista.renglones.len();
    let nombre: &[f64] = match n - 2 {
        0 => &[],
        1 => &[5.1],
        2 => &[3.6, 6.7],
        _ => panic!("más de dos renglones de nombre: {:?}", vista.textos()),
    };
    let debe = nombre
        .iter()
        .map(|&base| (base, 7.5))
        .chain([(10.8, 10.5), (23.6, 7.0)]);
    for (renglon, (base, puntos)) in vista.renglones.iter().zip(debe) {
        casi(renglon.base, base, &renglon.texto);
        casi(renglon.puntos, puntos, &renglon.texto);
        // Al centro: la mitad entre la primera letra y la última cae cerca de la mitad.
        let medio = (renglon.primera + renglon.ultima) / 2.0;
        assert!((medio - 25.0).abs() < 1.6, "no está al centro: {renglon:?}");
        // Y entra en sus 46 de ancho.
        assert!(
            renglon.primera >= 1.99 && renglon.ultima < 48.0,
            "se sale: {renglon:?}"
        );
    }
}

/// Todas las etiquetas de un PDF, en orden.
fn vistas(bytes: &[u8], papel: &Papel) -> Vec<Vista> {
    leer(bytes)
        .iter()
        .flat_map(|hoja| de_la_hoja(hoja, papel))
        .collect()
}

// --- CA-1: medidas y cuántas hojas ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_doscientas_en_los_tres_tamanos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    crear(&prueba, BODEGA, 1, "2123450000012", "Pan francés", 30).await;
    crear(
        &prueba,
        BODEGA,
        2,
        "7751271021975",
        "Leche Gloria 400 g",
        450,
    )
    .await;
    crear(&prueba, BODEGA, 3, "96385074", "Galletas", 100).await;
    let tabla = [
        (
            "2123450000012",
            "10100110010010011010000100111010110001010011101010111001011100101110010111001011001101101100101",
        ),
        (
            "7751271021975",
            "10101110110111001001100100110110111011011001101010111001011011001100110111010010001001001110101",
        ),
        (
            "96385074",
            "1010001011010111101111010110111010101001110111001010001001011100101",
        ),
    ];

    for papel in [A4, CARTA, ETIQUETERA] {
        let pdf = etiquetas(&app, &token, papel.tamano, &[(1, 70), (2, 70), (3, 60)]).await;
        let hojas = leer(&pdf);
        assert_eq!(hojas.len(), papel.paginas_de_200, "{}", papel.tamano);
        let todas: Vec<Vista> = hojas.iter().flat_map(|h| de_la_hoja(h, &papel)).collect();
        assert_eq!(todas.len(), 200, "{}", papel.tamano);
        for (i, vista) in todas.iter().enumerate() {
            let (codigo, modulos) = tabla[usize::from(i >= 70) + usize::from(i >= 140)];
            assert_eq!(vista.codigo(), codigo, "{} {i}", papel.tamano);
            assert_eq!(vista.modulos, modulos, "{} {i}", papel.tamano);
            comprobar_renglones(vista);
        }
    }
}

/// Las esquinas de cada tamaño: una sola, una hoja justa, una más, y el último lugar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_hoja_justa_y_una_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    crear(
        &prueba,
        BODEGA,
        1,
        "7751271021975",
        "Leche Gloria 400 g",
        450,
    )
    .await;
    crear(&prueba, BODEGA, 2, "96385074", "Galletas", 100).await;

    for (papel, justa) in [(A4, 44), (CARTA, 40), (ETIQUETERA, 1)] {
        assert_eq!(papel.por_hoja(), justa);
        let justa = i64::try_from(justa).unwrap();
        // Una fila empezada lleva sus líneas enteras.
        for cuantas in [1, 4, 5] {
            let pdf = etiquetas(&app, &token, papel.tamano, &[(1, cuantas)]).await;
            assert_eq!(
                vistas(&pdf, &papel).len(),
                usize::try_from(cuantas).unwrap()
            );
        }
        // La última de la hoja es del segundo producto.
        let llena = if justa == 1 {
            vec![(2, 1)]
        } else {
            vec![(1, justa - 1), (2, 1)]
        };
        let hojas = leer(&etiquetas(&app, &token, papel.tamano, &llena).await);
        assert_eq!(hojas.len(), 1, "{}", papel.tamano);
        let todas = de_la_hoja(&hojas[0], &papel);
        assert_eq!(todas.len(), usize::try_from(justa).unwrap());
        assert_eq!(todas.last().unwrap().codigo(), "96385074");

        let una_mas = [(1, justa), (2, 1)];
        let hojas = leer(&etiquetas(&app, &token, papel.tamano, &una_mas).await);
        assert_eq!(hojas.len(), 2, "{}", papel.tamano);
        assert_eq!(
            de_la_hoja(&hojas[0], &papel).len(),
            usize::try_from(justa).unwrap()
        );
        let resto = de_la_hoja(&hojas[1], &papel);
        assert_eq!(resto.len(), 1, "{}", papel.tamano);
        assert_eq!(resto[0].codigo(), "96385074");
    }
}

/// Van en el orden del pedido, juntas las de un mismo producto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_en_el_orden_del_pedido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    crear(&prueba, BODEGA, 1, "7751271021975", "Leche", 450).await;
    crear(&prueba, BODEGA, 2, "96385074", "Galletas", 100).await;
    crear(&prueba, BODEGA, 3, "2123450000012", "Pan", 30).await;

    let pdf = etiquetas(&app, &token, "a4", &[(2, 2), (3, 3), (1, 1)]).await;
    let codigos: Vec<String> = vistas(&pdf, &A4)
        .iter()
        .map(|v| v.codigo().to_owned())
        .collect();
    assert_eq!(
        codigos,
        [
            "96385074",
            "96385074",
            "2123450000012",
            "2123450000012",
            "2123450000012",
            "7751271021975",
        ]
    );
}

// --- CA-2: un lector de verdad ---

/// La página en blanco y negro, a tantos puntos por pulgada.
fn en_blanco_y_negro(pdf: &Pdf, pagina: usize, ppp: f32) -> (Vec<u8>, usize, usize) {
    let escala = ppp / 72.0;
    let cache = RenderCache::new();
    let mapa = render(
        &pdf.pages()[pagina],
        &cache,
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: escala,
            y_scale: escala,
            bg_color: WHITE,
        },
    );
    let puntos = mapa
        .data()
        .iter()
        .map(|p| {
            let luz = (u32::from(p.r) + u32::from(p.g) + u32::from(p.b)) / 3;
            if luz < 128 { 0 } else { 255 }
        })
        .collect();
    (
        puntos,
        usize::from(mapa.width()),
        usize::from(mapa.height()),
    )
}

/// Lo que lee ZXing en el recorte de una etiqueta.
fn lecturas(
    puntos: &[u8],
    ancho: usize,
    alto: usize,
    papel: &Papel,
    lugar: usize,
    ppp: f32,
) -> Vec<String> {
    let en_puntos = |v: f64| (v / 25.4 * f64::from(ppp)).round() as usize;
    let (x, y) = papel.esquina(lugar);
    let (izquierda, arriba) = (en_puntos(x), en_puntos(y));
    let derecha = en_puntos(x + 50.0).min(ancho);
    let abajo = en_puntos(y + 25.0).min(alto);
    let recorte: Vec<u8> = (arriba..abajo)
        .flat_map(|fila| {
            puntos[fila * ancho + izquierda..fila * ancho + derecha]
                .iter()
                .copied()
        })
        .collect();
    let imagen = zxingcpp::ImageView::from_slice(
        &recorte,
        i32::try_from(derecha - izquierda).unwrap(),
        i32::try_from(abajo - arriba).unwrap(),
        zxingcpp::ImageFormat::Lum,
    )
    .unwrap();
    zxingcpp::read()
        .from(&imagen)
        .unwrap()
        .iter()
        .map(zxingcpp::Barcode::text)
        .collect()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_02_un_lector_lee_cada_etiqueta_y_nada_mas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let codigos: Vec<&str> = CODIGOS.lines().collect();
    assert_eq!(codigos.len(), 200);
    assert_eq!(
        codigos
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        200
    );
    let lista = doscientos(&prueba, BODEGA).await;
    let inicio = Instant::now();

    let mut leidas = 0;
    let mut fallos = Vec::new();
    for papel in [A4, CARTA, ETIQUETERA] {
        let pdf = abrir(&etiquetas(&app, &token, papel.tamano, &lista).await);
        assert_eq!(pdf.pages().len(), papel.paginas_de_200);
        // A 150, 203 y 300 puntos por pulgada, y a 203 achicada a 94 %.
        for ppp in [150.0, 203.0, 300.0, 203.0 * 0.94] {
            for (pagina, suyos) in codigos.chunks(papel.por_hoja()).enumerate() {
                // Cada hoja se dibuja una vez: se leen todos sus lugares.
                let (puntos, ancho, alto) = en_blanco_y_negro(&pdf, pagina, ppp);
                for (lugar, codigo) in suyos.iter().enumerate() {
                    let hay = lecturas(&puntos, ancho, alto, &papel, lugar, ppp);
                    leidas += 1;
                    if hay != [*codigo] {
                        fallos.push(format!("{} a {ppp}: {codigo} dio {hay:?}", papel.tamano));
                    }
                }
            }
        }
    }
    println!("CA-2: {leidas} lecturas en {:?}", inicio.elapsed());
    assert_eq!(leidas, 2_400);
    assert!(
        fallos.is_empty(),
        "{} fallos: {:?}",
        fallos.len(),
        &fallos[..fallos.len().min(20)]
    );
}

// --- CA-4: la letra, los renglones y el precio ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_pdf_trae_su_letra_y_su_titulo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    crear(&prueba, BODEGA, 1, "7751271021975", "Ñandú con azúcar", 450).await;
    let pdf = etiquetas(&app, &token, "a4", &[(1, 1)]).await;

    let texto = String::from_utf8_lossy(&pdf);
    for dentro in ["Poppins-SemiBold", "Poppins-Bold", "FontFile2"] {
        assert!(texto.contains(dentro), "falta {dentro}");
    }
    let titulo = abrir(&pdf).metadata().title.clone().expect("sin título");
    let titulo = match titulo.strip_prefix(&[0xfe, 0xff]) {
        Some(utf16) => String::from_utf16(
            &utf16
                .chunks(2)
                .map(|par| u16::from_be_bytes([par[0], par[1]]))
                .collect::<Vec<_>>(),
        )
        .unwrap(),
        None => String::from_utf8(titulo.to_vec()).unwrap(),
    };
    assert_eq!(titulo, "Etiquetas");
    assert!(!texto.contains("Bodega inventada"));
    // La letra sale de lo que trae el PDF: al leerlo no hay ninguna de reserva.
    let vistas = vistas(&pdf, &A4);
    assert_eq!(
        vistas[0].textos(),
        ["Ñandú con azúcar", "S/ 4.50", "7751271021975"]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_nombre_en_la_etiqueta_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let tabla: [(&str, &[&str]); 7] = [
        ("Pan francés", &["Pan francés"]),
        (
            "Ñoquis de papa con salsa picante, güisqui y maíz — ÁÉÍÓÚ Ü",
            &[
                "Ñoquis de papa con salsa",
                "picante, güisqui y maíz — ÁÉÍÓÚ Ü",
            ],
        ),
        (
            "Supercalifragilisticoespialidosoextraordinariamentelargo1234",
            &[
                "Supercalifragilisticoespialidosoex",
                "traordinariamentelargo1234",
            ],
        ),
        (
            "MMMMMMMMMM WWWWWWWWWW MMMMMMMMMM WWWWWWWWWW",
            &["MMMMMMMMMM", "WWWWWWWWWW…"],
        ),
        ("Galletas 🍪", &["Galletas"]),
        // Si no queda ningún carácter, va sin nombre.
        ("🍪🍪", &[]),
        ("🍪 Pan 🍪 francés", &["Pan francés"]),
    ];
    let codigos: Vec<&str> = CODIGOS.lines().collect();
    for (n, (nombre, _)) in (1..).zip(&tabla) {
        crear(&prueba, BODEGA, n, codigos[n as usize + 2], nombre, 30).await;
    }
    let lista: Vec<(u32, i64)> = (1..=7).map(|n| (n, 1)).collect();

    for papel in [A4, CARTA, ETIQUETERA] {
        let pdf = etiquetas(&app, &token, papel.tamano, &lista).await;
        let vistas = vistas(&pdf, &papel);
        assert_eq!(vistas.len(), 7);
        for (vista, (nombre, renglones)) in vistas.iter().zip(&tabla) {
            assert_eq!(vista.nombre(), *renglones, "{} {nombre}", papel.tamano);
            comprobar_renglones(vista);
        }
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_precio_y_los_datos_de_ahora(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    crear(&prueba, BODEGA, 1, "2123450000012", "Pan francés", 30).await;
    prueba
        .producto(BODEGA, &id(2), "7751271021975", "Papa", "kilo", 350)
        .await;
    prueba
        .producto(BODEGA, &id(3), "96385074", "Azafrán", "kilo", 9_999_999)
        .await;
    crear(&prueba, BODEGA, 4, "7750000000014", "Televisor", 9_999_999).await;
    crear(&prueba, BODEGA, 5, "7750000000021", "Caramelo", 5).await;
    let lista: Vec<(u32, i64)> = (1..=5).map(|n| (n, 1)).collect();

    let precios = |pdf: &[u8]| -> Vec<String> {
        vistas(pdf, &A4)
            .iter()
            .map(|v| v.precio().to_owned())
            .collect()
    };
    let pdf = etiquetas(&app, &token, "a4", &lista).await;
    assert_eq!(
        precios(&pdf),
        [
            "S/ 0.30",
            "S/ 3.50 el kilo",
            "S/ 99999.99 el kilo",
            "S/ 99999.99",
            "S/ 0.05",
        ]
    );
    // El más largo entra y va al centro. En Poppins Bold mide 33.51 (sumado a mano de los anchos de
    // la letra; `valores.md` dice 33.8, que es lo que mediría en SemiBold): empieza en 8.24.
    let largo = &vistas(&pdf, &A4)[2].renglones;
    let primera = largo[largo.len() - 2].primera;
    assert!((primera - 8.244).abs() < 0.02, "empieza en {primera}");

    // El precio y el nombre son los del servidor al pedirlo.
    prueba
        .sql("UPDATE productos SET precio = 40, nombre = 'Pan de yema' WHERE codigo = '2123450000012'")
        .await;
    let pdf = etiquetas(&app, &token, "a4", &[(1, 1)]).await;
    assert_eq!(
        vistas(&pdf, &A4)[0].textos(),
        ["Pan de yema", "S/ 0.40", "2123450000012"]
    );
}

// --- CA-5: los errores ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cuantas_y_que_productos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otra = "0b0de6a0-0000-4000-8000-00000000000b";
    prueba.cuenta(otra, "900480318").await;
    crear(&prueba, BODEGA, 1, "7751271021975", "Leche", 450).await;
    crear(&prueba, BODEGA, 2, "96385074", "Galletas", 100).await;
    crear(&prueba, otra, 3, "2123450000012", "Ajeno", 30).await;

    let pedir_etiquetas = async |cuerpo: Value| {
        pedir(&app, "POST", "/v1/etiquetas", Some(&token), Some(cuerpo)).await
    };
    let maximo = i64::from(i32::MAX);
    for lista in [
        &[][..],
        &[(1, 201)],
        &[(1, 100), (2, 101)],
        &[(1, 200), (2, 1)],
        &[(1, 0)],
        &[(1, 5), (2, 0)],
        &[(1, -1)],
        &[(1, 5), (2, -1)],
        &[(1, maximo), (2, maximo)],
        &[(1, 1), (1, 1)],
        &[(1, 1), (2, 1), (1, 1)],
        // Antes que mirar si el producto está.
        &[(9, 0)],
        &[(9, 201)],
    ] {
        let respuesta = pedir_etiquetas(cuerpo("a4", lista)).await;
        assert_eq!(respuesta.par(), ETIQUETAS_INVALIDAS, "{lista:?}");
    }
    for lista in [
        &[(9, 1)][..],
        &[(3, 1)],
        &[(1, 1), (9, 1)],
        &[(1, 1), (3, 1)],
    ] {
        let respuesta = pedir_etiquetas(cuerpo("a4", lista)).await;
        assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{lista:?}");
    }
    for lista in [&[(1, 200)][..], &[(1, 100), (2, 100)], &[(1, 1)]] {
        etiquetas(&app, &token, "a4", lista).await;
    }

    let uno = json!({ "producto_id": id(1), "cuantas": 1 });
    for mal in [
        json!({ "tamano": "a5", "etiquetas": [uno] }),
        json!({ "tamano": "a4" }),
        json!({ "etiquetas": [uno] }),
        json!({ "tamano": "a4", "etiquetas": [uno], "nombre": "x" }),
        json!({ "tamano": "a4", "etiquetas": [con(uno.clone(), "precio", 1)] }),
        json!({ "tamano": "a4", "etiquetas": [{ "producto_id": "uno", "cuantas": 1 }] }),
        json!(["a4", [uno]]),
    ] {
        let respuesta = pedir_etiquetas(mal.clone()).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{mal}");
        // El 400 va antes que el 401.
        let sin_sesion = pedir(&app, "POST", "/v1/etiquetas", None, Some(mal.clone())).await;
        assert_eq!(sin_sesion.par(), PEDIDO_INVALIDO, "{mal}");
    }
    for lista in [&[(1, 1)][..], &[(1, 0)], &[(9, 1)]] {
        let sin = pedir(
            &app,
            "POST",
            "/v1/etiquetas",
            None,
            Some(cuerpo("a4", lista)),
        )
        .await;
        assert_eq!(sin.par(), SESION_CERRADA, "{lista:?}");
    }
}

/// El pedido más grande, 200 productos de a uno, entra en los 16 KB de siempre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_el_pedido_mas_grande_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let lista = doscientos(&prueba, BODEGA).await;
    let pedido = cuerpo("etiquetera", &lista);
    assert!(pedido.to_string().len() <= 13_437);
    let (estado, ..) = pedir_pdf(&app, &token, pedido).await;
    assert_eq!(estado, 200);
}

// --- CA-6: el vendedor ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_el_vendedor_recibe_el_mismo_pdf(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = tienda(&prueba).await;
    prueba.vendedor(BODEGA, "900480399").await;
    let vendedor = prueba.sesion("900480399", &aparato(2), 2).await;
    crear(
        &prueba,
        BODEGA,
        1,
        "7751271021975",
        "Leche Gloria 400 g",
        450,
    )
    .await;

    // Lo dibujado, página por página. El nombre interno de cada letra sale al azar en cada PDF: se
    // cambia por uno fijo.
    let dibujo = |bytes: Vec<u8>| -> Vec<String> {
        abrir(&bytes)
            .pages()
            .iter()
            .map(|pagina| {
                String::from_utf8(pagina.page_stream().unwrap().to_vec())
                    .unwrap()
                    .split_inclusive([' ', '\n'])
                    .map(|parte| {
                        if parte.len() == 34 && parte.starts_with('/') {
                            "/letra "
                        } else {
                            parte
                        }
                    })
                    .collect()
            })
            .collect()
    };
    for tamano in ["a4", "carta", "etiquetera"] {
        let suyo = dibujo(etiquetas(&app, &dueno, tamano, &[(1, 3)]).await);
        let del_otro = dibujo(etiquetas(&app, &vendedor, tamano, &[(1, 3)]).await);
        assert_eq!(suyo, del_otro, "{tamano}");
    }
}

// --- CA-7: no frenan ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_veinte_pedidos_de_200_no_frenan_a_otra_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otra = "0b0de6a0-0000-4000-8000-00000000000b";
    prueba.cuenta(otra, "900480318").await;
    let suyo = prueba.sesion("900480318", &aparato(2), 2).await;
    let lista = doscientos(&prueba, BODEGA).await;

    let pedidos: Vec<_> = (0..20)
        .map(|_| {
            let (app, token) = (app.clone(), token.clone());
            let cuerpo = cuerpo("a4", &lista);
            tokio::spawn(async move { pedir_pdf(&app, &token, cuerpo).await })
        })
        .collect();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        pedidos.iter().any(|p| !p.is_finished()),
        "ya habían terminado"
    );

    for (quien, n) in [(&suyo, 501), (&token, 502)] {
        let inicio = Instant::now();
        let guardado = guardar(&app, quien, &id(n), leche_sin_codigo()).await;
        let tardo = inicio.elapsed();
        assert_eq!(guardado.estado, 201, "{}", guardado.texto);
        assert!(tardo < Duration::from_secs(1), "tardó {tardo:?}");
    }

    let mut buenos = 0;
    for pedido in pedidos {
        let (estado, _, _, bytes) = pedido.await.unwrap();
        if estado == 200 {
            buenos += 1;
        } else {
            // Esperan su turno 5 segundos.
            assert_eq!(
                (estado, String::from_utf8_lossy(&bytes).as_ref()),
                NO_DISPONIBLE
            );
        }
    }
    assert!(buenos >= 1);
    etiquetas(&app, &token, "a4", &[(1, 1)]).await;
}

fn leche_sin_codigo() -> Value {
    datos(None, "Pan de la casa", 30)
}

// --- La fila de la bodega ---

/// Pide etiquetas en una tarea aparte y da el estado y el texto.
fn aparte(app: &Router, token: &str, lista: &[(u32, i64)]) -> tokio::task::JoinHandle<Respuesta> {
    let (app, token, cuerpo) = (app.clone(), token.to_owned(), cuerpo("a4", lista));
    tokio::spawn(
        async move { pedir(&app, "POST", "/v1/etiquetas", Some(&token), Some(cuerpo)).await },
    )
}

/// Quien esperaba su turno mientras le cerraban la sesión no recibe nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_sesion_cerrada_mientras_espera_la_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = tienda(&prueba).await;
    prueba.vendedor(BODEGA, "900480399").await;
    let vendedor = prueba.sesion("900480399", &aparato(2), 2).await;
    crear(&prueba, BODEGA, 1, "7751271021975", "Leche", 450).await;

    let mut candado = desde_fuera(&prueba).await;
    sqlx::raw_sql("LOCK TABLE productos IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let mut pedidos = vec![aparte(&app, &dueno, &[(1, 1)])];
    assert!(detenidos(&prueba, 1, &pedidos).await, "no llegó a leer");
    pedidos.push(aparte(&app, &vendedor, &[(1, 1)]));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!pedidos[1].is_finished());
    assert_eq!(salir(&app, &vendedor).await.estado, 204);
    candado.commit().await.unwrap();

    let segundo = pedidos.pop().unwrap().await.unwrap();
    let primero = pedidos.pop().unwrap().await.unwrap();
    assert_eq!(primero.estado, 200, "{}", primero.texto);
    assert_eq!(segundo.par(), SESION_CERRADA);
}

/// Un pedido que se corta mientras espera deja su puesto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_pedido_cortado_en_la_fila_no_la_traba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    crear(&prueba, BODEGA, 1, "7751271021975", "Leche", 450).await;

    let mut candado = desde_fuera(&prueba).await;
    sqlx::raw_sql("LOCK TABLE productos IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let pedidos = vec![aparte(&app, &token, &[(1, 1)])];
    assert!(detenidos(&prueba, 1, &pedidos).await, "no llegó a leer");
    let cortado = aparte(&app, &token, &[(1, 1)]);
    tokio::time::sleep(Duration::from_millis(100)).await;
    cortado.abort();
    assert!(matches!(cortado.await, Err(e) if e.is_cancelled()));
    candado.commit().await.unwrap();
    for pedido in pedidos {
        assert_eq!(pedido.await.unwrap().estado, 200);
    }
    etiquetas(&app, &token, "a4", &[(1, 1)]).await;
}

/// Si se corta mientras dibuja, la fila se suelta al terminar el dibujo, y no antes: la bodega no
/// tiene nunca dos dibujos a la vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_pedido_cortado_al_dibujar_no_frena_de_mas_ni_de_menos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let (_, token) = tienda(&prueba).await;
    let lista = doscientos(&prueba, BODEGA).await;
    // En un hilo aparte, con un runtime que dibuja en un solo hilo: así se sabe, sin medir tiempos,
    // cuándo terminó un dibujo.
    std::thread::scope(|hilos| {
        hilos.spawn(|| {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .max_blocking_threads(1)
                .build()
                .unwrap()
                .block_on(cortar_al_dibujar(conexion, &token, &lista));
        });
    });
}

/// Ocupa el único hilo de dibujo hasta que se suelte lo que devuelve. La marca guarda cuándo le
/// tocó: todo lo encolado antes ya había terminado.
fn ocupar_el_hilo() -> (std::sync::mpsc::Sender<()>, Arc<OnceLock<Instant>>) {
    let (soltar, espera) = std::sync::mpsc::channel();
    let le_toco = Arc::new(OnceLock::new());
    let marca = Arc::clone(&le_toco);
    tokio::task::spawn_blocking(move || {
        marca.get_or_init(Instant::now);
        // Vuelve al soltarlo, también si la prueba falla.
        let _ = espera.recv();
    });
    (soltar, le_toco)
}

async fn trabar_productos(prueba: &Prueba) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut candado = desde_fuera(prueba).await;
    sqlx::raw_sql("LOCK TABLE productos IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *candado)
        .await
        .unwrap();
    candado
}

async fn cortar_al_dibujar(conexion: PgConnectOptions, token: &str, lista: &[(u32, i64)]) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    // Uno antes, para leer la letra y abrir las conexiones.
    etiquetas(&app, token, "a4", &[(1, 1)]).await;

    // El pedido grande lee y deja su dibujo en la cola, detrás de lo que ocupa el hilo.
    let (soltar_hilo, _) = ocupar_el_hilo();
    let candado = trabar_productos(&prueba).await;
    let (suya, su_token, pedido) = (app.clone(), token.to_owned(), cuerpo("etiquetera", lista));
    let cortado = tokio::spawn(async move { pedir_pdf(&suya, &su_token, pedido).await });
    let pedidos = [cortado];
    assert!(detenidos(&prueba, 1, &pedidos).await, "no llegó a leer");
    candado.commit().await.unwrap();
    let [cortado] = pedidos;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!cortado.is_finished(), "dibujó sin el hilo de dibujo");

    // Ya leyó: desde aquí, quien llegue a leer se queda en el candado. Detrás de su dibujo va la
    // marca de que terminó.
    let candado = trabar_productos(&prueba).await;
    let (soltar_marca, dibujado) = ocupar_el_hilo();
    let siguiente = aparte(&app, token, &[(1, 1)]);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!siguiente.is_finished(), "no esperó su turno");

    // Empieza el dibujo y se corta el pedido.
    let empieza = Instant::now();
    drop(soltar_hilo);
    tokio::time::sleep(Duration::from_millis(5)).await;
    cortado.abort();
    assert!(matches!(cortado.await, Err(e) if e.is_cancelled()));
    assert!(
        dibujado.get().is_none(),
        "se cortó con el dibujo ya terminado"
    );

    // El siguiente de la bodega llega a leer solo cuando ese dibujo terminó.
    let leyendo = "SELECT count(*)::text FROM pg_stat_activity
                    WHERE datname = current_database() AND usename = 'mb_tienda'
                      AND wait_event_type = 'Lock'";
    while prueba.filas(leyendo).await[0] == "0" {
        assert!(!siguiente.is_finished(), "respondió sin leer");
        assert!(
            empieza.elapsed() < Duration::from_secs(20),
            "la fila quedó tomada"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let leyo = empieza.elapsed();
    while dibujado.get().is_none() {
        assert!(
            empieza.elapsed() < Duration::from_secs(20),
            "el dibujo no terminó"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    // Se compara con lo que duró ese mismo dibujo, así no importa lo rápida que sea la máquina. Con
    // la fila tomada llega a leer al final; la marca puede encenderse unos milisegundos después de
    // soltarse la fila, y por eso se pide la mitad y no el orden exacto. Si la fila se soltara al
    // empezar, leería al principio: unos pocos milisegundos de los cientos que dura.
    let duro = dibujado.get().unwrap().duration_since(empieza);
    assert!(
        leyo > duro / 2,
        "la fila se soltó antes de terminar el dibujo cortado: el siguiente leyó a los {leyo:?} \
         y el dibujo duró {duro:?}"
    );
    println!("el siguiente leyó a los {leyo:?}; el dibujo cortado duró {duro:?}");
    candado.commit().await.unwrap();
    drop(soltar_marca);
    let respuesta = siguiente.await.unwrap();
    assert_eq!(respuesta.estado, 200, "{}", respuesta.texto);
}
