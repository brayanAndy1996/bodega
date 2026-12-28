//! Spec 019, CA-2 y CA-3: qué foto se acepta y qué queda de ella (`valores.md`, «Qué se acepta» y «Lo que
//! se guarda»), sobre `rehacer`. Todas las fotos se generan aquí; las raras, byte a byte: ninguna de verdad
//! entra al repositorio.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageFormat, RgbImage};
use servidor::rehacer;

const LADO: u16 = 600;
const TOPE: usize = 153_600;
const INICIO: [u8; 2] = [0xFF, 0xD8];
const FIN: [u8; 2] = [0xFF, 0xD9];

// --- Cómo se arma un JPEG a mano ---

/// Un tramo con su largo, que cuenta sus dos bytes.
fn tramo(marca: u8, datos: &[u8]) -> Vec<u8> {
    let largo = u16::try_from(datos.len() + 2).unwrap();
    let mut todo = vec![0xFF, marca];
    todo.extend(largo.to_be_bytes());
    todo.extend(datos);
    todo
}

/// Los bits de una pasada. Un `FF` va seguido de `00`, y el último byte se llena con unos.
#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    van: u32,
    cuantos: u32,
}

impl Bits {
    fn poner(&mut self, valor: u32, cuantos: u32) {
        for lugar in (0..cuantos).rev() {
            self.van = self.van << 1 | (valor >> lugar & 1);
            self.cuantos += 1;
            if self.cuantos == 8 {
                let byte = u8::try_from(self.van).unwrap();
                self.bytes.push(byte);
                if byte == 0xFF {
                    self.bytes.push(0);
                }
                (self.van, self.cuantos) = (0, 0);
            }
        }
    }

    fn cerrar(mut self) -> Vec<u8> {
        while self.cuantos != 0 {
            self.poner(1, 1);
        }
        self.bytes
    }
}

/// Cómo se escribe el salto entre un bloque liso y el siguiente. Los tonos difieren en 0 o en ±64, que
/// con la tabla de unos son ±512: categoría 10.
fn salto(bits: &mut Bits, diferencia: i32) {
    match diferencia {
        0 => bits.poner(0, 1),
        512 => {
            bits.poner(0b10, 2);
            bits.poner(512, 10);
        }
        -512 => {
            bits.poner(0b10, 2);
            bits.poner(1023 - 512, 10);
        }
        otra => panic!("salto sin código: {otra}"),
    }
}

/// Las tablas de las fotos hechas a mano: la de cantidades, toda de unos; la de saltos, con `0` (0) y
/// `10` (10); y la del resto del bloque, con `0` (el bloque, o 4096 bloques seguidos, está vacío).
fn tablas(progresiva: bool) -> Vec<u8> {
    let mut unos = vec![0];
    unos.extend([1; 64]);
    let mut de_saltos = vec![0x00, 1, 1];
    de_saltos.extend([0; 14]);
    de_saltos.extend([0, 10]);
    let mut del_resto = vec![0x10, 1];
    del_resto.extend([0; 15]);
    del_resto.push(if progresiva { 0xC0 } else { 0x00 });
    [
        tramo(0xDB, &unos),
        tramo(0xC4, &de_saltos),
        tramo(0xC4, &del_resto),
    ]
    .concat()
}

/// El tramo que dice cuánto mide. `muestreo` es el de cada componente: `0x11`, o `0x22` si es el doble de
/// fina que las otras.
fn medidas(marca: u8, ancho: u16, alto: u16, muestreo: &[u8]) -> Vec<u8> {
    let mut datos = vec![8];
    datos.extend(alto.to_be_bytes());
    datos.extend(ancho.to_be_bytes());
    datos.push(u8::try_from(muestreo.len()).unwrap());
    for (componente, fino) in (1..).zip(muestreo) {
        datos.extend([componente, *fino, 0]);
    }
    tramo(marca, &datos)
}

/// Una pasada: sus componentes, qué parte de cada bloque trae y sus bits.
fn pasada(componentes: u8, parte: [u8; 3], bits: Bits) -> Vec<u8> {
    let mut datos = vec![componentes];
    for componente in 1..=componentes {
        datos.extend([componente, 0x00]);
    }
    datos.extend(parte);
    [tramo(0xDA, &datos), bits.cerrar()].concat()
}

/// El tono de cada bloque de 8 × 8, de 75 por lado: arriba a la izquierda 64, abajo a la derecha 192 y
/// 128 en lo demás. Más allá del borde, el del borde.
fn tono(columna: usize, fila: usize) -> i32 {
    match (columna.min(74) < 37, fila.min(74) < 37) {
        (true, true) => 64,
        (false, false) => 192,
        _ => 128,
    }
}

/// Los tres bloques lisos de siempre, en gris, y su tamaño en la cabecera.
fn gris_a_mano(ancho: u16, alto: u16) -> Vec<u8> {
    let mut bits = Bits::default();
    let mut antes = 128;
    for fila in 0..75 {
        for columna in 0..75 {
            let ahora = tono(columna, fila);
            salto(&mut bits, (ahora - antes) * 8);
            bits.poner(0, 1);
            antes = ahora;
        }
    }
    [
        INICIO.to_vec(),
        tablas(false),
        medidas(0xC0, ancho, alto, &[0x11]),
        pasada(1, [0, 63, 0], bits),
        FIN.to_vec(),
    ]
    .concat()
}

/// La misma, en color y con el color a la mitad de fino que la luz, como la escribe un celular. `progresiva`
/// trae primero el tono de cada bloque y después el resto, vacío, de cada componente.
fn color_a_mano(progresiva: bool) -> Vec<u8> {
    let mut bits = Bits::default();
    let mut antes = 128;
    for fila in 0..38 {
        for columna in 0..38 {
            for (derecha, abajo) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let ahora = tono(2 * columna + derecha, 2 * fila + abajo);
                salto(&mut bits, (ahora - antes) * 8);
                if !progresiva {
                    bits.poner(0, 1);
                }
                antes = ahora;
            }
            for _ in 0..2 {
                salto(&mut bits, 0);
                if !progresiva {
                    bits.poner(0, 1);
                }
            }
        }
    }
    let marca = if progresiva { 0xC2 } else { 0xC0 };
    let hasta = if progresiva { 0 } else { 63 };
    [
        INICIO.to_vec(),
        tablas(progresiva),
        medidas(marca, LADO, LADO, &[0x22, 0x11, 0x11]),
        pasada(3, [0, hasta, 0], bits),
        if progresiva {
            vacia(1, 63, 0x00)
        } else {
            vec![]
        },
        FIN.to_vec(),
    ]
    .concat()
}

/// Una pasada sin nada, de la primera componente: 5625 bloques vacíos de un tirón, en 12 bytes.
fn vacia(desde: u8, hasta: u8, precision: u8) -> Vec<u8> {
    let mut bits = Bits::default();
    bits.poner(0, 1);
    bits.poner(75 * 75 - 4096, 12);
    pasada(1, [desde, hasta, precision], bits)
}

/// La de gris, progresiva y con esas pasadas: la del tono, una por cada uno de los otros 63 datos del
/// bloque, y las que falten, que afinan esos mismos.
fn con_pasadas(cuantas: usize) -> Vec<u8> {
    let mut bits = Bits::default();
    let mut antes = 128;
    for fila in 0..75 {
        for columna in 0..75 {
            let ahora = tono(columna, fila);
            salto(&mut bits, (ahora - antes) * 8);
            antes = ahora;
        }
    }
    let primeras = (1..64).map(|dato| vacia(dato, dato, 0x01));
    let afinan = (1..64).cycle().map(|dato| vacia(dato, dato, 0x10));
    let mut foto = [
        INICIO.to_vec(),
        tablas(true),
        medidas(0xC2, LADO, LADO, &[0x11]),
        pasada(1, [0, 0, 0], bits),
    ]
    .concat();
    for otra in primeras.chain(afinan).take(cuantas - 1) {
        foto.extend(otra);
    }
    foto.extend(FIN);
    foto
}

/// Con esos tramos puestos apenas empieza.
fn con_tramos(foto: &[u8], tramos: &[Vec<u8>]) -> Vec<u8> {
    [&foto[..2], &tramos.concat(), &foto[2..]].concat()
}

/// Del mismo dibujo, con ese tamaño exacto: lo que falta va en comentarios.
fn de_peso(bytes: usize) -> Vec<u8> {
    let foto = gris_a_mano(LADO, LADO);
    let mut falta = bytes - foto.len();
    let mut tramos = Vec::new();
    while falta > 0 {
        // Nunca queda un resto en que no entre la marca con su largo.
        let este = if falta > 60_000 { 50_000 } else { falta };
        tramos.push(tramo(0xFE, &vec![b'x'; este - 4]));
        falta -= este;
    }
    let foto = con_tramos(&foto, &tramos);
    assert_eq!(foto.len(), bytes);
    foto
}

// --- Fotos en color con la biblioteca ---

const ROJO: [u8; 3] = [220, 30, 30];
const VERDE: [u8; 3] = [30, 180, 60];
const AZUL: [u8; 3] = [20, 60, 200];
const CREMA: [u8; 3] = [240, 230, 200];

/// Cuatro cuadros de color, distintos en cada esquina: así se nota si se gira, se voltea o si se cambian
/// los colores.
fn cuatro_colores(ancho: u32, alto: u32) -> RgbImage {
    RgbImage::from_fn(ancho, alto, |x, y| {
        image::Rgb(match (x < ancho / 2, y < alto / 2) {
            (true, true) => ROJO,
            (false, true) => VERDE,
            (true, false) => AZUL,
            (false, false) => CREMA,
        })
    })
}

fn escrita(imagen: &RgbImage, calidad: u8) -> Vec<u8> {
    let mut salida = Vec::new();
    JpegEncoder::new_with_quality(&mut salida, calidad)
        .encode(
            imagen,
            imagen.width(),
            imagen.height(),
            ExtendedColorType::Rgb8,
        )
        .unwrap();
    salida
}

fn en_color() -> Vec<u8> {
    escrita(&cuatro_colores(600, 600), 85)
}

/// Puntos al azar, siempre los mismos: lo que peor se achica.
fn ruido() -> RgbImage {
    let mut semilla = 0x2545_F491_4F6C_DD1D_u64;
    RgbImage::from_fn(600, 600, |_, _| {
        semilla ^= semilla << 13;
        semilla ^= semilla >> 7;
        semilla ^= semilla << 17;
        let [r, g, b, ..] = semilla.to_le_bytes();
        image::Rgb([r, g, b])
    })
}

// --- Cómo se mira lo que sale ---

/// Las marcas de un JPEG con sus datos, en orden, leídas aparte de la biblioteca. Lo comprimido no va.
/// Falla si después del final queda algo.
fn partes(foto: &[u8]) -> Vec<(u8, Vec<u8>)> {
    assert_eq!(foto[..2], INICIO);
    let mut partes = Vec::new();
    let mut lugar = 2;
    loop {
        assert_eq!(foto[lugar], 0xFF, "no hay una marca en {lugar}");
        let marca = foto[lugar + 1];
        lugar += 2;
        if marca == FIN[1] {
            assert_eq!(foto.len(), lugar, "hay bytes después del final");
            return partes;
        }
        let largo = usize::from(u16::from_be_bytes([foto[lugar], foto[lugar + 1]]));
        partes.push((marca, foto[lugar + 2..lugar + largo].to_vec()));
        lugar += largo;
        if marca == 0xDA {
            while foto[lugar] != 0xFF || foto[lugar + 1] == 0 {
                lugar += 1;
            }
        }
    }
}

/// Que sea un JPEG de 600 × 600 con solo lo que hace falta para verlo: su primera parte, las tablas, las
/// medidas y los puntos. Nada de datos ocultos, comentarios, miniatura ni bytes tras el final.
fn solo_la_imagen(foto: &[u8]) -> RgbImage {
    for (marca, datos) in partes(foto) {
        match marca {
            // La primera parte: nombre, versión, densidad y 0 × 0 de miniatura.
            0xE0 => {
                assert_eq!(datos.len(), 14, "la primera parte trae algo más");
                assert_eq!(&datos[..5], b"JFIF\0");
                assert_eq!(datos[12..], [0, 0], "trae una miniatura");
            }
            0xDB | 0xC4 | 0xDA => {}
            0xC0..=0xC2 => {
                let mide = [datos[1], datos[2], datos[3], datos[4]];
                assert_eq!(mide, [0x02, 0x58, 0x02, 0x58], "no mide 600 × 600");
            }
            otra => panic!("trae una parte que no hace falta: {otra:#04X}"),
        }
    }
    let imagen = image::load_from_memory_with_format(foto, ImageFormat::Jpeg)
        .unwrap()
        .to_rgb8();
    assert_eq!(imagen.dimensions(), (600, 600));
    imagen
}

#[track_caller]
fn aceptada(foto: &[u8]) -> Vec<u8> {
    rehacer(foto).expect("no la aceptó")
}

/// El color en el centro de cada cuarto: arriba, izquierda y derecha; abajo, izquierda y derecha.
#[track_caller]
fn se_ven(imagen: &RgbImage, esperados: [[u8; 3]; 4]) {
    for ((x, y), esperado) in [(150, 150), (450, 150), (150, 450), (450, 450)]
        .into_iter()
        .zip(esperados)
    {
        let hay = imagen.get_pixel(x, y).0;
        let cerca = hay.iter().zip(esperado).all(|(a, b)| a.abs_diff(b) <= 6);
        assert!(cerca, "en ({x}, {y}) hay {hay:?} y era {esperado:?}");
    }
}

#[track_caller]
fn contiene(foto: &[u8], parte: &[u8]) -> bool {
    foto.windows(parte.len()).any(|trozo| trozo == parte)
}

// --- CA-2: lo que se acepta ---

#[test]
fn ca_02_en_color_sale_la_misma_imagen_de_600() {
    let sale = aceptada(&en_color());
    se_ven(&solo_la_imagen(&sale), [ROJO, VERDE, AZUL, CREMA]);
}

/// En gris, normal y progresiva; y en color como la escribe un celular, con el color menos fino que la luz.
#[test]
fn ca_02_en_gris_y_progresiva_tambien() {
    let [oscuro, medio, claro] = [[64; 3], [128; 3], [192; 3]];
    for (cual, foto) in [
        ("gris", gris_a_mano(LADO, LADO)),
        ("gris progresiva", con_pasadas(2)),
        ("color de celular", color_a_mano(false)),
        ("color progresiva", color_a_mano(true)),
    ] {
        let sale = rehacer(&foto).unwrap_or_else(|| panic!("no aceptó: {cual}"));
        se_ven(&solo_la_imagen(&sale), [oscuro, medio, medio, claro]);
    }
}

/// «Con calidad 75»: con ella, los seis primeros números de la tabla de la luz, que son 16, 11, 12, 14, 12 y
/// 10, quedan en la mitad.
#[test]
fn ca_02_se_escribe_con_calidad_75() {
    for foto in [en_color(), escrita(&cuatro_colores(600, 600), 30)] {
        let sale = aceptada(&foto);
        let partes = partes(&sale);
        let (_, tabla) = partes.iter().find(|(marca, _)| *marca == 0xDB).unwrap();
        assert_eq!(tabla[0], 0, "la primera tabla es la de la luz, de 8 bits");
        assert_eq!(tabla[1..7], [8, 6, 6, 7, 6, 5]);
    }
}

/// El ruido, que es lo peor, entra; y lo que sale lo acepta el celular, que guarda hasta 300 000 bytes.
#[test]
fn ca_02_la_peor_foto_que_entra_no_pasa_de_lo_que_guarda_el_celular() {
    let ruido = ruido();
    let foto = (1..=50)
        .rev()
        .map(|calidad| escrita(&ruido, calidad))
        .find(|foto| foto.len() <= TOPE)
        .unwrap();
    assert!(foto.len() > 130_000, "pesa solo {}", foto.len());
    let sale = aceptada(&foto);
    solo_la_imagen(&sale);
    assert!(sale.len() <= 300_000, "sale con {}", sale.len());
}

#[test]
fn ca_02_hasta_153600_bytes() {
    assert!(rehacer(&de_peso(153_600)).is_some());
    assert_eq!(rehacer(&de_peso(153_601)), None);
    assert_eq!(rehacer(&[]), None);
}

/// Los pedacitos más chicos: ninguno sirve y ninguno tumba el servidor.
#[test]
fn ca_02_lo_que_apenas_empieza_no_sirve() {
    for foto in [
        &[0xFF][..],
        &[0xFF, 0xD8],
        &[0xFF, 0xD8, 0xFF],
        &[0xFF, 0xD8, 0xFF, 0xD9],
        &[0xFF, 0xD8, 0xFF, 0xFF, 0xD9],
        &[0xFF, 0xD8, 0xFF, 0xC0, 0xFF, 0xD9],
        &[0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0xFF, 0xD9],
        &[0xFF, 0xD8, 0xFF, 0xE1, 0xFF, 0xFF, 0xFF, 0xD9],
        &[0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x00, 0xFF, 0xD9],
    ] {
        assert_eq!(rehacer(foto), None, "{foto:02X?}");
    }
}

#[test]
fn ca_02_solo_de_600_por_600() {
    // A mano cambia solo lo que dice la cabecera.
    for (ancho, alto) in [
        (599, 600),
        (600, 599),
        (601, 600),
        (600, 601),
        (600, 0),
        (0, 600),
        (88, 600),
        (1, 1),
    ] {
        assert_eq!(rehacer(&gris_a_mano(ancho, alto)), None, "{ancho} × {alto}");
    }
    // Y estas son enteras, de verdad de esa medida.
    for (ancho, alto) in [(599, 600), (600, 599), (1200, 1200), (300, 300)] {
        let foto = escrita(&cuatro_colores(ancho, alto), 60);
        assert!(foto.len() <= TOPE);
        assert_eq!(rehacer(&foto), None, "{ancho} × {alto}");
    }
}

/// Con 0 de alto en la cabecera y el alto de verdad dicho después de la primera pasada: la cabecera no dice
/// 600 × 600.
#[test]
fn ca_02_el_alto_no_puede_venir_despues() {
    let foto = gris_a_mano(LADO, 0);
    let fin = foto.len() - 2;
    let despues = [&foto[..fin], &tramo(0xDC, &LADO.to_be_bytes()), &FIN].concat();
    assert_eq!(rehacer(&despues), None);
}

/// Una miniatura lleva sus propias medidas: valen las de la foto, no las de lo que trae adentro.
#[test]
fn ca_02_la_medida_es_la_de_la_foto_y_no_la_de_su_miniatura() {
    let de_600 = tramo(0xE1, &[b"Exif\0\0", &gris_a_mano(LADO, LADO)[..]].concat());
    let de_160 = tramo(0xE1, &[b"Exif\0\0", &gris_a_mano(160, 120)[..]].concat());
    let grande = escrita(&cuatro_colores(1200, 1200), 60);
    assert_eq!(rehacer(&con_tramos(&grande, &[de_600])), None);
    let sale = aceptada(&con_tramos(&en_color(), &[de_160]));
    se_ven(&solo_la_imagen(&sale), [ROJO, VERDE, AZUL, CREMA]);
}

/// Con dos medidas distintas, nunca sale una foto que no sea de 600 × 600.
#[test]
fn ca_02_con_dos_medidas_no_sale_otra() {
    let foto = gris_a_mano(LADO, LADO);
    let buena = medidas(0xC0, LADO, LADO, &[0x11]);
    let lugar = foto
        .windows(buena.len())
        .position(|trozo| trozo == buena)
        .unwrap();
    let otra = medidas(0xC0, 65_500, 65_500, &[0x11]);
    for corte in [lugar, lugar + buena.len()] {
        let doble = [&foto[..corte], &otra, &foto[corte..]].concat();
        if let Some(sale) = rehacer(&doble) {
            solo_la_imagen(&sale);
        }
    }
}

/// Lo menos que tarda de cinco veces: lo demás es ruido de la máquina.
fn tarda(foto: &[u8]) -> (Duration, Option<Vec<u8>>) {
    (0..5)
        .map(|_| {
            let empieza = Instant::now();
            let sale = rehacer(foto);
            (empieza.elapsed(), sale)
        })
        .min()
        .unwrap()
}

/// Dice 65 500 × 65 500: abrirla pediría 4 GB. Se rechaza sin abrirla, y por eso tarda menos que una buena.
#[test]
fn ca_02_una_bomba_de_puntos_se_rechaza_sin_abrirla() {
    let (una_buena, sale) = tarda(&en_color());
    assert!(sale.is_some());
    for marca in [0xC0, 0xC2] {
        let mut bomba = [
            INICIO.to_vec(),
            tablas(marca == 0xC2),
            medidas(marca, 65_500, 65_500, &[0x22, 0x11, 0x11]),
            pasada(
                3,
                [0, if marca == 0xC2 { 0 } else { 63 }, 0],
                Bits::default(),
            ),
        ]
        .concat();
        bomba.resize(41_000, 0);
        bomba.extend(FIN);
        let (tardo, sale) = tarda(&bomba);
        assert_eq!(sale, None);
        assert!(tardo < una_buena, "{tardo:?} contra {una_buena:?}");
    }
}

/// Cada pasada recorre toda la imagen. Con 100 se acepta; con 101, no; y con 8 309, que entran en 100 KB, se
/// deja de leer: si las leyera todas tardaría 83 veces lo que tarda la de 100.
#[test]
fn ca_02_hasta_100_pasadas() {
    let cien = con_pasadas(100);
    let (con_cien, sale) = tarda(&cien);
    let sale = sale.expect("no aceptó 100 pasadas");
    let [oscuro, medio, claro] = [[64; 3], [128; 3], [192; 3]];
    se_ven(&solo_la_imagen(&sale), [oscuro, medio, medio, claro]);
    assert_eq!(rehacer(&con_pasadas(101)), None);

    let bomba = con_pasadas(8_309);
    assert!((95_000..=TOPE).contains(&bomba.len()), "{}", bomba.len());
    let (tardo, sale) = tarda(&bomba);
    assert_eq!(sale, None);
    assert!(tardo < con_cien * 10, "{tardo:?} contra {con_cien:?}");
}

#[test]
fn ca_02_lo_que_no_es_un_jpeg() {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend([0, 0, 0, 13]);
    png.extend(b"IHDR");
    png.extend([0, 0, 0x02, 0x58, 0, 0, 0x02, 0x58, 8, 2, 0, 0, 0]);
    png.extend([0; 4]);
    let html = b"<!doctype html><script>alert(1)</script>".to_vec();
    let disfrazado = |cuerpo: &[u8]| [&[0xFF, 0xD8, 0xFF][..], cuerpo, &FIN].concat();
    for (cual, foto) in [
        ("PNG", png.clone()),
        ("HTML", html.clone()),
        ("PNG con principio y final de JPEG", disfrazado(&png)),
        ("HTML con principio y final de JPEG", disfrazado(&html)),
        ("algo delante", [b"GIF89a", &en_color()[..]].concat()),
        // Es un JPEG desde el segundo byte.
        ("un byte de más delante", [&[0], &en_color()[..]].concat()),
    ] {
        assert_eq!(rehacer(&foto), None, "{cual}");
    }
}

/// La biblioteca lo abre igual, con el resto en gris: lo frena la regla de los dos últimos bytes.
#[test]
fn ca_02_cortado_no_sirve() {
    let foto = en_color();
    for quedan in [foto.len() / 2, foto.len() - 2, foto.len() - 1] {
        assert_eq!(rehacer(&foto[..quedan]), None, "{quedan} bytes");
    }
}

/// Cortado a la mitad y con un final puesto después: cumple las cuatro reglas y entra. Lo que llegó se ve, y
/// sale entero, de 600 × 600.
#[test]
fn ca_02_cortado_y_con_un_final_puesto_si_entra() {
    let foto = en_color();
    let cerrado = [&foto[..foto.len() / 2], &FIN].concat();
    let imagen = solo_la_imagen(&aceptada(&cerrado));
    for (x, esperado) in [(150, ROJO), (450, VERDE)] {
        let hay = imagen.get_pixel(x, 100).0;
        let cerca = hay.iter().zip(esperado).all(|(a, b)| a.abs_diff(b) <= 6);
        assert!(cerca, "en ({x}, 100) hay {hay:?} y era {esperado:?}");
    }
}

/// De cuatro colores, como para una imprenta: no es «en color o en gris». La biblioteca la abre igual, con
/// su marca de Adobe o sin ella.
#[test]
fn ca_02_de_cuatro_colores_no_sirve() {
    let mut bits = Bits::default();
    for _ in 0..75 * 75 * 4 {
        salto(&mut bits, 0);
        bits.poner(0, 1);
    }
    let foto = [
        INICIO.to_vec(),
        tablas(false),
        medidas(0xC0, LADO, LADO, &[0x11; 4]),
        pasada(4, [0, 63, 0], bits),
        FIN.to_vec(),
    ]
    .concat();
    let de_adobe = |cual: u8| {
        let marca = [&b"Adobe\0\x64\0\0\0\0"[..], &[cual]].concat();
        con_tramos(&foto, &[tramo(0xEE, &marca)])
    };
    for (cual, foto) in [
        ("sin marca", foto.clone()),
        ("CMYK", de_adobe(0)),
        ("YCCK", de_adobe(2)),
    ] {
        let abre = image::load_from_memory_with_format(&foto, ImageFormat::Jpeg).unwrap();
        assert_eq!((abre.width(), abre.height()), (600, 600), "{cual}");
        assert_eq!(rehacer(&foto), None, "{cual}");
    }
}

/// Sin los puntos, o sin las tablas para leerlos, ya no es una foto.
#[test]
fn ca_02_lo_que_no_se_puede_leer_no_sirve() {
    let cabecera = medidas(0xC0, LADO, LADO, &[0x11]);
    let sin_puntos = [&INICIO[..], &tablas(false), &cabecera, &FIN].concat();
    assert_eq!(rehacer(&sin_puntos), None);
    let foto = gris_a_mano(LADO, LADO);
    let sin_tablas = [&INICIO[..], &foto[2 + tablas(false).len()..]].concat();
    assert_eq!(rehacer(&sin_tablas), None);
}

/// Un ZIP o un `<script>` pegado al final: 422. Con un final puesto después, entra, y lo pegado no se guarda.
#[test]
fn ca_02_lo_pegado_al_final_no_entra_o_no_se_guarda() {
    let foto = en_color();
    let limpia = aceptada(&foto);
    let zip = b"PK\x03\x04\x14\0\0\0\0\0oculto.txtsecreto inventadoPK\x05\x06";
    let script = b"<script>fetch('https://malo.invalid')</script>";
    for pegado in [&zip[..], script] {
        let con_pegado = [&foto[..], pegado].concat();
        assert_eq!(rehacer(&con_pegado), None);
        let cerrado = [&con_pegado[..], &FIN].concat();
        let sale = aceptada(&cerrado);
        solo_la_imagen(&sale);
        assert!(!contiene(&sale, &pegado[..4]) || contiene(&limpia, &pegado[..4]));
        assert_eq!(sale, limpia, "no es la misma que sin lo pegado");
    }
    // Otra foto entera pegada detrás, como hacen algunos celulares: queda la primera.
    let dos = [&foto[..], &gris_a_mano(LADO, LADO)].concat();
    assert_eq!(aceptada(&dos), limpia);
}

/// Con cualquier byte cambiado, o cortada donde sea, o no sirve o sale una foto limpia de 600 × 600. Nunca
/// se cae.
#[test]
fn ca_02_una_foto_danada_nunca_tumba_el_servidor() {
    let mut semilla = 7_u64;
    let mut azar = |tope: usize| {
        semilla = semilla
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(semilla >> 33).unwrap() % tope
    };
    let mut abiertas = 0;
    for foto in [en_color(), color_a_mano(true), con_pasadas(3)] {
        for _ in 0..20 {
            let mut danada = foto.clone();
            for _ in 0..3 {
                // La mitad, en las tablas y las medidas, que van al principio.
                let hasta = if azar(2) == 0 {
                    700.min(foto.len())
                } else {
                    foto.len()
                };
                let lugar = azar(hasta - 5) + 3;
                danada[lugar] = u8::try_from(azar(256)).unwrap();
            }
            let cortada = [&foto[..azar(foto.len() - 3) + 3], &FIN].concat();
            for rara in [danada, cortada] {
                if let Some(sale) = rehacer(&rara) {
                    solo_la_imagen(&sale);
                    abiertas += 1;
                }
            }
        }
    }
    assert!(abiertas > 0, "ninguna se abrió: así no se prueba nada");
}

// --- CA-3: lo que no se guarda ---

/// Un dato de la lista de un EXIF: su número, su tipo, cuántos son y dónde están.
fn dato(numero: u16, tipo: u16, cuantos: usize, valor: [u8; 4]) -> Vec<u8> {
    let mut todo = numero.to_be_bytes().to_vec();
    todo.extend(tipo.to_be_bytes());
    todo.extend(u32::try_from(cuantos).unwrap().to_be_bytes());
    todo.extend(valor);
    todo
}

const MARCA: &str = "MarcaInventada";
const MODELO: &str = "Modelo Z-900 de mentira";
const AUTOR: &str = "Persona Inventada";
const PROGRAMA: &str = "CamaraDeMentira 9.1";
const FECHA: &str = "2026:12:27 08:15:30";

/// 12° 3' 27.19" y 77° 2' 34.02": un lugar cualquiera, como lo guarda una cámara.
const LATITUD: [[u32; 2]; 3] = [[12, 1], [3, 1], [2719, 100]];
const LONGITUD: [[u32; 2]; 3] = [[77, 1], [2, 1], [3402, 100]];

fn en_bytes(lugar: [[u32; 2]; 3]) -> Vec<u8> {
    lugar
        .iter()
        .flatten()
        .flat_map(|n| n.to_be_bytes())
        .collect()
}

/// Un JPEG de 16 × 16, para que la miniatura sea de verdad.
fn miniatura() -> Vec<u8> {
    escrita(&cuatro_colores(16, 16), 50)
}

/// Un EXIF completo: marca, modelo, autor, programa, fecha, «gírala», ubicación y miniatura. Las listas van
/// primero, y después lo que no entra en cuatro bytes.
fn exif() -> Vec<u8> {
    let textos = [
        (0x010F, MARCA),
        (0x0110, MODELO),
        (0x0131, PROGRAMA),
        (0x0132, FECHA),
        (0x013B, AUTOR),
    ];
    let lista = |datos: &[Vec<u8>], sigue: u32| {
        let cuantos = u16::try_from(datos.len()).unwrap();
        [
            &cuantos.to_be_bytes()[..],
            &datos.concat(),
            &sigue.to_be_bytes(),
        ]
        .concat()
    };
    let mide = |datos: u32| 2 + 12 * datos + 4;
    // Los cinco textos, la orientación y dónde está la ubicación.
    let de_la_ubicacion = 8 + mide(7);
    let de_la_miniatura = de_la_ubicacion + mide(4);
    let mut lugar = de_la_miniatura + mide(3);
    let mut sueltos: Vec<u8> = Vec::new();
    let mut guardar = |bytes: &[u8]| {
        let aqui = lugar.to_be_bytes();
        lugar += u32::try_from(bytes.len()).unwrap();
        sueltos.extend(bytes);
        aqui
    };
    let mut principal: Vec<Vec<u8>> = textos
        .iter()
        .map(|(numero, texto)| {
            let bytes = [texto.as_bytes(), &[0]].concat();
            dato(*numero, 2, bytes.len(), guardar(&bytes))
        })
        .collect();
    // 6: girarla un cuarto de vuelta.
    principal.insert(2, dato(0x0112, 3, 1, [0, 6, 0, 0]));
    principal.push(dato(0x8825, 4, 1, de_la_ubicacion.to_be_bytes()));
    let ubicacion = [
        dato(1, 2, 2, *b"S\0\0\0"),
        dato(2, 5, 3, guardar(&en_bytes(LATITUD))),
        dato(3, 2, 2, *b"W\0\0\0"),
        dato(4, 5, 3, guardar(&en_bytes(LONGITUD))),
    ];
    let chica = miniatura();
    let peso = u32::try_from(chica.len()).unwrap().to_be_bytes();
    let de_ella = [
        dato(0x0103, 3, 1, [0, 6, 0, 0]),
        dato(0x0201, 4, 1, guardar(&chica)),
        dato(0x0202, 4, 1, peso),
    ];
    let todo = [
        b"Exif\0\0MM\0\x2A\0\0\0\x08".to_vec(),
        lista(&principal, de_la_miniatura),
        lista(&ubicacion, 0),
        lista(&de_ella, 0),
        sueltos,
    ];
    tramo(0xE1, &todo.concat())
}

/// CA-3: ubicación, marca, autor, comentario, miniatura y todo lo que una cámara o un programa suele
/// esconder. Sale lo mismo, byte a byte, que de la foto sin nada de eso, y sin girar.
#[test]
fn ca_03_no_queda_ningun_dato_oculto() {
    let foto = en_color();
    let limpia = aceptada(&foto);
    let xmp = "http://ns.adobe.com/xap/1.0/\0<x:xmpmeta><exif:GPSLatitude>12,3.45S\
               </exif:GPSLatitude><dc:creator>Persona Inventada</dc:creator></x:xmpmeta>";
    let iptc = [b"Photoshop 3.0\08BIM\x04\x04\0\0\0\0", AUTOR.as_bytes()].concat();
    // Una primera parte con una miniatura de 2 × 2 puntos adentro.
    let con_miniatura = [
        &b"JFIF\0\x01\x02\0\0\x01\0\x01\x02\x02"[..],
        b"puntos ocult",
    ]
    .concat();
    let comentario = "Comentario inventado: caja del fondo";
    let tramos = [
        ("EXIF", exif()),
        ("XMP", tramo(0xE1, xmp.as_bytes())),
        (
            "perfil de color",
            tramo(0xE2, b"ICC_PROFILE\0\x01\x01perfil inventado"),
        ),
        ("IPTC", tramo(0xED, &iptc)),
        ("de la marca", tramo(0xE5, b"nota de la marca inventada")),
        ("miniatura", tramo(0xE0, &con_miniatura)),
        ("comentario", tramo(0xFE, comentario.as_bytes())),
    ];
    // La que se arma aquí tiene de verdad lo que dice: si no, no se prueba nada.
    let leido = {
        use image::ImageDecoder;
        let foto = con_tramos(&foto, &[exif()]);
        let mut lector = image::codecs::jpeg::JpegDecoder::new(std::io::Cursor::new(foto)).unwrap();
        lector.orientation().unwrap()
    };
    assert_eq!(leido, image::metadata::Orientation::Rotate90);

    let ocultos: [&[u8]; 14] = [
        MARCA.as_bytes(),
        MODELO.as_bytes(),
        AUTOR.as_bytes(),
        PROGRAMA.as_bytes(),
        FECHA.as_bytes(),
        &en_bytes(LATITUD),
        &en_bytes(LONGITUD),
        &miniatura(),
        b"Exif",
        b"xmpmeta",
        b"ICC_PROFILE",
        b"8BIM",
        b"puntos ocult",
        comentario.as_bytes(),
    ];
    let todos: Vec<Vec<u8>> = tramos.iter().map(|(_, tramo)| tramo.clone()).collect();
    let con_todo = con_tramos(&foto, &todos);
    for oculto in ocultos {
        assert!(contiene(&con_todo, oculto), "la de prueba no lo trae");
    }

    let sueltos = tramos
        .iter()
        .map(|(cual, tramo)| (*cual, con_tramos(&foto, std::slice::from_ref(tramo))));
    for (cual, con_datos) in sueltos.chain([("todo", con_todo)]) {
        let sale = rehacer(&con_datos).unwrap_or_else(|| panic!("no la aceptó: {cual}"));
        se_ven(&solo_la_imagen(&sale), [ROJO, VERDE, AZUL, CREMA]);
        for oculto in ocultos {
            let texto = String::from_utf8_lossy(oculto);
            assert!(!contiene(&sale, oculto), "{cual}: quedó {texto}");
        }
        assert_eq!(sale, limpia, "{cual}: no es la misma que sin datos ocultos");
    }
}

/// CA-3: lo que va entre los puntos y el final también se va, y una foto que ya salió de aquí puede entrar
/// otra vez.
#[test]
fn ca_03_lo_escondido_despues_de_los_puntos_tampoco_queda() {
    let foto = en_color();
    let limpia = aceptada(&foto);
    let fin = foto.len() - 2;
    let escondido = [
        &foto[..fin],
        &tramo(0xFE, b"escondido inventado"),
        &exif(),
        &FIN,
    ]
    .concat();
    let sale = aceptada(&escondido);
    solo_la_imagen(&sale);
    assert_eq!(sale, limpia);
    let otra_vez = aceptada(&limpia);
    se_ven(&solo_la_imagen(&otra_vez), [ROJO, VERDE, AZUL, CREMA]);
}
