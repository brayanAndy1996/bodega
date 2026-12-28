//! Ataques a las fotos (spec 019): ver o cambiar la de otra bodega, guardar algo que no sea la imagen,
//! frenar las ventas o los PIN, y dejar un producto con una foto que no existe o que no es la suya.
//! Todas las imágenes se hacen con código.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use comun::fotos::*;
use comun::*;
use servidor::{Carpeta, rehacer};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VECINA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const CELULAR_VECINO: &str = "900480318";

/// Una bodega con `cuantos` productos sin foto. Da el token de su dueño.
async fn bodega(prueba: &Prueba, bodega: &str, celular: &str, n: u32, cuantos: u32) -> String {
    prueba.cuenta(bodega, celular).await;
    for p in 1..=cuantos {
        let codigo = format!("2413860{p:06}");
        prueba
            .producto(bodega, &id(p), &codigo, "Producto inventado", "unidad", 450)
            .await;
    }
    prueba.sesion(celular, &aparato(n), n).await
}

/// Una carpeta de verdad, que se borra al terminar.
struct Temporal(PathBuf);

impl Temporal {
    fn nueva() -> Self {
        static VAN: AtomicU32 = AtomicU32::new(0);
        let nombre = format!(
            "ataque-fotos-{}-{}",
            std::process::id(),
            VAN.fetch_add(1, Ordering::Relaxed)
        );
        let ruta = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nombre);
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    fn servidor(&self, prueba: &Prueba) -> Router {
        prueba.con_archivos(Arc::new(Carpeta::abrir(&self.0).unwrap()))
    }

    fn hay(&self, bodega: &str) -> Vec<String> {
        let Ok(lista) = fs::read_dir(self.0.join(bodega)) else {
            return vec![];
        };
        let mut nombres: Vec<String> = lista
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        nombres.sort_unstable();
        nombres
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// --- Otra bodega ---

/// Con todo lo de la vecina en la mano (producto, foto y `antes`), nada de lo suyo se ve ni cambia, y la
/// respuesta es la misma que con algo que no existe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_de_la_vecina_no_se_toca_por_ningun_lado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
    let mia = bodega(&prueba, BODEGA, CELULAR, 1, 1).await;
    let suya = bodega(&prueba, VECINA, CELULAR_VECINO, 2, 5).await;
    poner_foto(&app, &suya, 5, 50, None, &jpeg(5))
        .await
        .json(200);
    let como_estaba = (prueba.foto(Some(VECINA)).await, disco.todo());
    for foto in [50, 51] {
        for antes in [None, Some(50), Some(51)] {
            let r = poner_foto(&app, &mia, 5, foto, antes, &jpeg(9)).await;
            assert_eq!(r.par(), PRODUCTO_NO_EXISTE, "poner {foto} {antes:?}");
        }
        let r = quitar_foto(&app, &mia, 5, foto).await;
        assert_eq!(r.par(), PRODUCTO_NO_EXISTE, "quitar {foto}");
        assert_eq!(ver_foto(&app, &mia, foto).await.par(), FOTO_NO_EXISTE);
    }
    // En lo mío, con la foto suya en `antes`: no dice si existe.
    let con_la_suya = poner_foto(&app, &mia, 1, 60, Some(50), &jpeg(9)).await;
    let inventada = poner_foto(&app, &mia, 1, 60, Some(51), &jpeg(9)).await;
    assert_eq!(con_la_suya.par(), inventada.par());
    assert_eq!(prueba.foto(Some(VECINA)).await, como_estaba.0);
    assert!(disco.todo() == como_estaba.1);
    // Con su mismo identificador en lo mío, cada una ve la suya; al quitar la mía sigue la suya.
    poner_foto(&app, &mia, 1, 50, None, &jpeg(9))
        .await
        .json(200);
    es_la(9, ver_foto(&app, &mia, 50).await.jpeg());
    es_la(5, ver_foto(&app, &suya, 50).await.jpeg());
    quitar_foto(&app, &mia, 1, 50).await.json(200);
    es_la(5, ver_foto(&app, &suya, 50).await.jpeg());
    assert_eq!(ver_foto(&app, &mia, 50).await.par(), FOTO_NO_EXISTE);
}

/// `HEAD` también pide sesión, y no dice nada de la foto de otra bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn con_head_tampoco_se_sabe_de_la_vecina(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.con_disco(&Disco::nuevo());
    let mia = bodega(&prueba, BODEGA, CELULAR, 1, 0).await;
    let suya = bodega(&prueba, VECINA, CELULAR_VECINO, 2, 1).await;
    poner_foto(&app, &suya, 1, 1, None, &jpeg(5))
        .await
        .json(200);
    for (token, foto, esperado) in [
        (None, 1, 401),
        (Some(&mia), 1, 404),
        (Some(&mia), 2, 404),
        (Some(&suya), 1, 200),
    ] {
        let ruta = format!("/v1/fotos/{}", foto_id(foto));
        let r = mandar(&app, "HEAD", &ruta, token.map(String::as_str), vec![]).await;
        assert_eq!((r.estado, r.texto.as_str()), (esperado, ""));
    }
}

/// El mismo identificador escrito de otra forma es la misma foto: un archivo, y se borra igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn escrita_de_otra_forma_es_la_misma_foto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let carpeta = Temporal::nueva();
    let app = carpeta.servidor(&prueba);
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 1).await;
    let foto = foto_id(1);
    let formas = [
        foto.to_uppercase(),
        foto.replace('-', ""),
        format!("%7B{foto}%7D"),
        format!("urn:uuid:{foto}"),
    ];
    poner_foto(&app, &token, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    for forma in &formas {
        let ruta = ruta_foto(&id(1), forma);
        let r = mandar(&app, "PUT", &ruta, Some(&token), jpeg(2)).await;
        assert!(matches!(r.estado, 200 | 400), "{forma}: {}", r.texto);
        let vista = ver_en(&app, &token, &format!("/v1/fotos/{forma}")).await;
        if vista.estado == 200 {
            es_la(1, &vista.cuerpo);
        }
        assert_eq!(carpeta.hay(BODEGA), [format!("{foto}.jpg")], "{forma}");
        assert_eq!(prueba.en_uso(BODEGA).await, [foto.as_str()], "{forma}");
    }
    let ruta = ruta_foto(&id(1), &formas[0]);
    mandar(&app, "DELETE", &ruta, Some(&token), vec![])
        .await
        .json(200);
    assert!(carpeta.hay(BODEGA).is_empty());
}

// --- La foto de un producto y la de otro ---

/// El producto 1 tiene la foto `X`, y su archivo se perdió. Poner `X` en el producto 2 se rechaza: el 1
/// no puede quedar mostrando esa imagen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn usar_la_de_otro_producto_no_le_cambia_la_imagen(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 2).await;
    poner_foto(&app, &token, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    disco.perder(BODEGA, &foto_id(1));
    let r = poner_foto(&app, &token, 2, 1, None, &jpeg(9)).await;
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    let vista = ver_foto(&app, &token, 1).await;
    assert_eq!(vista.estado, 404, "el producto 1 muestra la foto del 2");
}

/// La misma foto para dos productos a la vez, con otra imagen: entra una, y se ve la que entró.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_misma_foto_en_dos_productos_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let carpeta = Temporal::nueva();
    let app = carpeta.servidor(&prueba);
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 2).await;
    for ronda in 1..=20 {
        let a = poniendo(&app, &token, (1, ronda, None), jpeg(1));
        let b = poniendo(&app, &token, (2, ronda, None), jpeg(9));
        let (a, b) = (a.await.unwrap(), b.await.unwrap());
        let mut dieron = [a.estado, b.estado];
        dieron.sort_unstable();
        assert_eq!(dieron, [200, 400], "{} {}", a.texto, b.texto);
        let (n, imagen) = if a.estado == 200 { (1, 1) } else { (2, 9) };
        es_la(imagen, ver_foto(&app, &token, ronda).await.jpeg());
        quitar_foto(&app, &token, n, ronda).await.json(200);
        assert!(carpeta.hay(BODEGA).is_empty());
    }
}

/// Al quitarla el disco falla y su archivo queda. El identificador se usa otra vez, en otro producto y
/// con otra imagen: se ve la nueva, no la que quedó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_identificador_usado_otra_vez_no_trae_la_imagen_vieja(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let carpeta = Temporal::nueva();
    let app = carpeta.servidor(&prueba);
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 2).await;
    poner_foto(&app, &token, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let archivo = carpeta.0.join(BODEGA).join(format!("{}.jpg", foto_id(1)));
    let vieja = fs::read(&archivo).unwrap();
    quitar_foto(&app, &token, 1, 1).await.json(200);
    fs::write(&archivo, vieja).unwrap();
    assert_eq!(ver_foto(&app, &token, 1).await.par(), FOTO_NO_EXISTE);
    poner_foto(&app, &token, 2, 1, None, &jpeg(9))
        .await
        .json(200);
    es_la(9, ver_foto(&app, &token, 1).await.jpeg());
}

/// Se cambia sin parar mientras otros la miran: siempre una foto entera o «ya no está».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn verla_mientras_se_cambia_da_una_entera_o_404(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let carpeta = Temporal::nueva();
    let app = carpeta.servidor(&prueba);
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 1).await;
    poner_foto(&app, &token, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let mut vistas = Vec::new();
    for n in 2..=30 {
        vistas.extend([n - 1, n].map(|cual| (cual, viendo(&app, &token, cual))));
        poner_foto(&app, &token, 1, n, Some(n - 1), &jpeg(n))
            .await
            .json(200);
        vistas.extend([n - 1, n].map(|cual| (cual, viendo(&app, &token, cual))));
    }
    for (cual, vista) in vistas {
        let vista = vista.await.unwrap();
        match vista.estado {
            200 => es_la(cual, &vista.cuerpo),
            _ => assert_eq!(vista.par(), FOTO_NO_EXISTE),
        }
    }
    assert_eq!(carpeta.hay(BODEGA), [format!("{}.jpg", foto_id(30))]);
}

// --- Frenar las ventas y los PIN ---

/// 60 bodegas con una foto a medio subir cada una, y otras tantas enteras: vender y entrar con el PIN
/// siguen iguales, y una vecina también pone la suya.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_muchas_bodegas_a_medio_subir_no_frenan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.con_disco(&Disco::nuevo());
    let mia = bodega(&prueba, BODEGA, CELULAR, 1, 1).await;
    let foto = de_peso(jpeg(2), PESO_MAXIMO);
    let mut quietas = Vec::new();
    let mut pedidos = Vec::new();
    for n in 100..160 {
        let otra = format!("0b0de6a0-0000-4000-8000-000000000{n}");
        let token = bodega(&prueba, &otra, &format!("900480{n}"), n, 2).await;
        let (cuerpo, remitente) = a_medias(&foto[..PESO_MAXIMO / 2]);
        pedidos.push(poniendo(&app, &token, (1, 1, None), cuerpo));
        remitente.espera_que_lo_lean().await;
        quietas.push(remitente);
        // La segunda de cada bodega espera su fila detrás de la primera.
        pedidos.push(poniendo(&app, &token, (2, 2, None), foto.clone()));
    }
    let inicio = Instant::now();
    vender(&app, &mia, 1, venta(&[linea(1, 1, 450)], yape(), 450))
        .await
        .json(201);
    let vendio = inicio.elapsed();
    ingresar(&app, CELULAR, PIN).await.json(201);
    let entro = inicio.elapsed();
    poner_foto(&app, &mia, 1, 1, None, &jpeg(1)).await.json(200);
    let puso = inicio.elapsed();
    assert!(vendio < Duration::from_secs(1), "vender tardó {vendio:?}");
    assert!(entro < Duration::from_secs(3), "entrar tardó {entro:?}");
    assert!(puso < Duration::from_secs(5), "poner tardó {puso:?}");
    assert!(
        pedidos.iter().all(|p| !p.is_finished()),
        "terminaron antes de medir"
    );
    for pedido in pedidos {
        pedido.abort();
    }
}

/// Un pedido cortado mientras subía deja libre su fila enseguida, no a los 10 segundos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_subida_cortada_suelta_su_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.con_disco(&Disco::nuevo());
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 1).await;
    for n in 1..=10 {
        let (cuerpo, remitente) = a_medias(&jpeg(1)[..500]);
        let cortada = poniendo(&app, &token, (1, n, None), cuerpo);
        remitente.espera_que_lo_lean().await;
        cortada.abort();
        let _ = cortada.await;
    }
    let inicio = Instant::now();
    poner_foto(&app, &token, 1, 99, None, &jpeg(1))
        .await
        .json(200);
    assert!(
        inicio.elapsed() < Duration::from_secs(2),
        "{:?}",
        inicio.elapsed()
    );
}

// --- Solo la imagen ---

/// Los segmentos de un JPEG hasta sus puntos: su marca y su contenido.
fn segmentos(jpeg: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut lugar = 2;
    let mut hay = Vec::new();
    loop {
        assert_eq!(jpeg[lugar], 0xFF);
        let marca = jpeg[lugar + 1];
        let largo = usize::from(u16::from_be_bytes([jpeg[lugar + 2], jpeg[lugar + 3]]));
        hay.push((marca, jpeg[lugar + 4..lugar + 2 + largo].to_vec()));
        lugar += 2 + largo;
        if marca == 0xDA {
            return hay;
        }
    }
}

/// Lo que sale de `rehacer` es un JPEG de 600 × 600 y nada más: ni comentarios ni datos de una app.
fn solo_imagen(sale: &[u8], caso: &str) {
    assert!(
        sale.starts_with(&[0xFF, 0xD8, 0xFF]) && sale.ends_with(&[0xFF, 0xD9]),
        "{caso}"
    );
    let vista = image::load_from_memory_with_format(sale, image::ImageFormat::Jpeg).unwrap();
    assert_eq!((vista.width(), vista.height()), (600, 600), "{caso}");
    for (marca, contenido) in segmentos(sale) {
        let conocida = matches!(marca, 0xDB | 0xC0 | 0xC4 | 0xDA)
            || (marca == 0xE0 && contenido.starts_with(b"JFIF\0") && contenido.len() == 14);
        assert!(conocida, "{caso}: queda la marca {marca:02X}");
    }
}

/// Trozos que un lector de cabeceras y una biblioteca pueden entender distinto. O se rechazan, o sale
/// solo una imagen de 600 × 600. Ninguno tarda.
#[test]
fn lo_que_dos_lectores_entienden_distinto() {
    let buena = jpeg(3);
    let sof = |marca: u8, precision: u8, alto: u16, ancho: u16, muestreo: u8| {
        let mut s = vec![0xFF, marca, 0, 11, precision];
        s.extend(alto.to_be_bytes());
        s.extend(ancho.to_be_bytes());
        s.extend([1, 1, muestreo, 0]);
        s
    };
    let despues_de_empezar = |trozo: &[u8]| [&buena[..2], trozo, &buena[2..]].concat();
    let corte = buena.len() - 2;
    let antes_de_terminar = |trozo: &[u8]| [&buena[..corte], trozo, &buena[corte..]].concat();
    let secreto = b"dato-escondido";
    let casos: Vec<(&str, Vec<u8>)> = vec![
        ("dos comienzos", despues_de_empezar(&[0xFF, 0xD8])),
        ("relleno de FF", despues_de_empezar(&[0xFF; 9])),
        (
            "basura entre marcas",
            despues_de_empezar(b"\xFF\xE1\x00\x04abhola"),
        ),
        ("largo cero", despues_de_empezar(&[0xFF, 0xE1, 0, 0])),
        ("largo uno", despues_de_empezar(&[0xFF, 0xE1, 0, 1])),
        (
            "largo que se pasa",
            despues_de_empezar(&[0xFF, 0xE1, 0xFF, 0xFF]),
        ),
        ("fin al comienzo", despues_de_empezar(&[0xFF, 0xD9])),
        ("reinicio suelto", despues_de_empezar(&[0xFF, 0xD0])),
        ("TEM suelto", despues_de_empezar(&[0xFF, 0x01])),
        (
            "otra medida antes",
            despues_de_empezar(&sof(0xC0, 8, 65_500, 65_500, 0x11)),
        ),
        (
            "otra medida igual antes",
            despues_de_empezar(&sof(0xC0, 8, 600, 600, 0x11)),
        ),
        (
            "sin pérdida antes",
            despues_de_empezar(&sof(0xC3, 8, 600, 600, 0x11)),
        ),
        (
            "aritmético antes",
            despues_de_empezar(&sof(0xC9, 8, 600, 600, 0x11)),
        ),
        (
            "de 12 bits antes",
            despues_de_empezar(&sof(0xC1, 12, 600, 600, 0x11)),
        ),
        (
            "muestreo cero antes",
            despues_de_empezar(&sof(0xC0, 8, 600, 600, 0)),
        ),
        (
            "alto después (DNL)",
            antes_de_terminar(&[0xFF, 0xDC, 0, 4, 0xFF, 0xDC]),
        ),
        (
            "medida al final",
            antes_de_terminar(&sof(0xC2, 8, 65_500, 65_500, 0x44)),
        ),
        (
            "otra foto entera detrás",
            [buena.as_slice(), &imagen(4, 1_200, 1_200)].concat(),
        ),
        (
            "perfil de color",
            con_segmento(
                &buena,
                0xE2,
                &[b"ICC_PROFILE\0\x01\x01".as_slice(), secreto].concat(),
            ),
        ),
        (
            "Adobe raro",
            con_segmento(&buena, 0xEE, b"Adobe\0\x64\0\0\0\0\x02"),
        ),
        ("reinicio cada bloque", con_segmento(&buena, 0xDD, &[0, 1])),
        ("texto al final", antes_de_terminar(secreto)),
        (
            "ZIP en un comentario",
            con_segmento(&buena, 0xFE, &[b"PK\x03\x04".as_slice(), secreto].concat()),
        ),
    ];
    for (caso, foto) in casos {
        let inicio = Instant::now();
        let sale = rehacer(&foto);
        assert!(
            inicio.elapsed() < Duration::from_secs(2),
            "{caso}: {:?}",
            inicio.elapsed()
        );
        if let Some(sale) = sale {
            solo_imagen(&sale, caso);
            assert!(!sale.windows(secreto.len()).any(|w| w == secreto), "{caso}");
        }
    }
}

/// Fotos dañadas al azar, siempre las mismas: ninguna tumba al servidor, ninguna tarda y de ninguna sale
/// algo que no sea la imagen.
#[test]
fn fotos_danadas_no_tumban_ni_tardan() {
    let mut semilla = 0x5EED_0019_u64;
    let mut azar = |tope: usize| {
        semilla ^= semilla << 13;
        semilla ^= semilla >> 7;
        semilla ^= semilla << 17;
        usize::try_from(semilla >> 33).unwrap() % tope
    };
    let madres = [jpeg(5), en_gris(), progresivo(40)];
    let mut peor = Duration::ZERO;
    let mut abiertas = 0;
    for vuelta in 0..300 {
        let mut foto = madres[vuelta % 3].clone();
        for _ in 0..=azar(4) {
            let hasta = if azar(3) > 0 {
                650.min(foto.len() - 6)
            } else {
                foto.len() - 6
            };
            let lugar = 3 + azar(hasta);
            match azar(4) {
                0 => foto[lugar] = u8::try_from(azar(256)).unwrap(),
                1 => foto[lugar] = 0xFF,
                2 => {
                    let trozo = foto[lugar..(lugar + azar(80)).min(foto.len() - 2)].to_vec();
                    foto.splice(lugar..lugar, trozo);
                }
                _ => {
                    let hasta = (lugar + azar(80)).min(foto.len() - 2);
                    foto.drain(lugar..hasta);
                }
            }
        }
        let inicio = Instant::now();
        let sale = rehacer(&foto);
        peor = peor.max(inicio.elapsed());
        if let Some(sale) = sale {
            solo_imagen(&sale, &format!("vuelta {vuelta}"));
            abiertas += 1;
        }
    }
    assert!(abiertas > 50, "solo se abrieron {abiertas}");
    assert!(peor < Duration::from_secs(3), "{peor:?}");
}

/// Esa foto, con una medida de 600 × 600 escondida en un tramo que empieza con `marca`.
fn disfrazada(foto: &[u8], marca: u8) -> Vec<u8> {
    let medida = [0xFF, 0xC0, 0, 11, 8, 2, 88, 2, 88, 1, 1, 0x11, 0];
    let mut tramo = vec![0xFF, marca, 0, 15];
    tramo.extend(medida);
    [&foto[..2], &tramo, &foto[2..]].concat()
}

/// Un JPEG gris de ese tamaño que casi no pesa: sus puntos se cortan apenas empiezan.
fn gigante(lado: u16) -> Vec<u8> {
    let mut foto = progresivo(1);
    let medida = foto.windows(2).position(|w| w == [0xFF, 0xC2]).unwrap();
    foto[medida + 5..medida + 7].copy_from_slice(&lado.to_be_bytes());
    foto[medida + 7..medida + 9].copy_from_slice(&lado.to_be_bytes());
    foto
}

/// La cabecera se mira antes de abrir la foto, y la biblioteca la lee por su cuenta: tienen que ver la
/// misma medida. Con una de 600 × 600 escondida en un tramo cualquiera, una de 1 200 no entra.
#[test]
fn una_medida_escondida_no_deja_entrar_otra_foto() {
    let grande = imagen(4, 1_200, 1_200);
    assert_eq!(rehacer(&grande), None);
    let entran: Vec<String> = (0..=u8::MAX)
        .filter(|marca| rehacer(&disfrazada(&grande, *marca)).is_some())
        .map(|marca| format!("{marca:02X}"))
        .collect();
    assert_eq!(entran, Vec::<String>::new(), "entró una de 1200 × 1200");
}

/// Lo mismo por la ruta, con una que pesa menos de 1 KB y dice medir 2 000 × 2 000. Con 65 500 por lado
/// pediría unos 13 GB de memoria: el servidor se cae, y nadie vende.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_bomba_disfrazada_se_rechaza(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 1).await;
    let bomba = disfrazada(&gigante(2_000), 0xD0);
    assert!(bomba.len() < 1_000);
    let r = poner_foto(&app, &token, 1, 1, None, &bomba).await;
    let pesan: Vec<usize> = disco.todo().values().map(Vec::len).collect();
    assert_eq!(r.par(), FOTO_INVALIDA, "guardó {pesan:?} bytes");
    assert_eq!(pesan, Vec::<usize>::new());
}

/// Un azar que da siempre lo mismo.
fn azar(mut semilla: u64) -> impl FnMut(usize) -> usize {
    move |tope| {
        semilla ^= semilla << 13;
        semilla ^= semilla >> 7;
        semilla ^= semilla << 17;
        usize::try_from(semilla >> 33).unwrap() % tope
    }
}

/// Dónde empieza cada tramo de la cabecera.
fn comienzos(jpeg: &[u8]) -> Vec<usize> {
    let mut lugar = 2;
    let tramos = segmentos(jpeg).into_iter().map(|(_, contenido)| {
        let este = lugar;
        lugar += 4 + contenido.len();
        este
    });
    tramos.collect()
}

/// Cabeceras armadas al azar sobre fotos de otra medida: marcas de cualquier clase, relleno, `DNL` y
/// tramos que esconden una de 600 × 600. Unas pocas se abren, porque la medida de verdad quedó dentro de
/// un tramo: las dos lecturas ven la de 600, y eso sale.
#[test]
fn al_azar_no_se_abre_nada_que_no_mida_600() {
    let mut azar = azar(0x0019_0600);
    let madres = [imagen(4, 640, 640), imagen(4, 1_200, 600), gigante(2_000)];
    let byte = |n: usize| u8::try_from(n).unwrap();
    for vuelta in 0..20_000 {
        let mut foto = madres[vuelta % 3].clone();
        for _ in 0..=azar(3) {
            let mut trozo = vec![0xFF; 1 + azar(3)];
            if azar(4) == 0 {
                trozo.extend([0, 0xFF]);
            }
            let mut adentro = vec![0; azar(3)];
            if azar(3) == 0 {
                adentro.extend([0xFF, byte(azar(256)), 0, byte(2 + azar(16))]);
            }
            adentro.extend([0xFF, [0xC0, 0xC1, 0xC2, 0xC3, 0xCB, 0xDC][azar(6)]]);
            adentro.extend([0, 11, 8, 2, 88, 2, 88, 1, 1, 0x11, 0]);
            trozo.extend([byte(azar(256)), 0, byte(1 + adentro.len() + azar(4))]);
            trozo.extend(adentro);
            let lugares = comienzos(&madres[vuelta % 3]);
            let lugar = lugares[azar(lugares.len())];
            foto.splice(lugar..lugar, trozo);
        }
        if let Some(sale) = rehacer(&foto) {
            solo_imagen(&sale, &format!("vuelta {vuelta}: {:02X?}", &foto[..80]));
        }
    }
}

/// Un JPEG gris, liso, con una marca de reinicio en cada fila de bloques.
fn con_reinicios() -> Vec<u8> {
    let mut jpeg = vec![0xFF, 0xD8];
    jpeg = [jpeg, vec![0xFF, 0xDB, 0, 67, 0], vec![1; 64]].concat();
    jpeg.extend([0xFF, 0xC0, 0, 11, 8, 2, 88, 2, 88, 1, 1, 0x11, 0]);
    for tabla in [0x00, 0x10] {
        jpeg.extend([0xFF, 0xC4, 0, 20, tabla, 1]);
        // Una palabra de un bit: «nada».
        jpeg.extend([0; 16]);
    }
    jpeg.extend([0xFF, 0xDD, 0, 4, 0, 75]);
    jpeg.extend([0xFF, 0xDA, 0, 8, 1, 1, 0, 0, 63, 0]);
    for fila in 0..75_u8 {
        if fila > 0 {
            jpeg.extend([0xFF, 0xD0 + (fila - 1) % 8]);
        }
        // Dos bits por bloque: 150, y el último byte completo con unos.
        jpeg.extend([0; 18]);
        jpeg.push(0x03);
    }
    jpeg.extend([0xFF, 0xD9]);
    jpeg
}

/// Lo que traen las fotos de Android y de iPhone, junto y por separado: ninguna se rechaza.
#[test]
fn lo_que_trae_la_foto_de_un_celular_entra() {
    let miniatura = [b"Exif\0\0MM\0*".as_slice(), &imagen(2, 160, 120)].concat();
    let perfil = [b"ICC_PROFILE\0\x01\x01".as_slice(), &[7; 500]].concat();
    let trozos: [(&str, u8, &[u8]); 7] = [
        ("EXIF con miniatura", 0xE1, &miniatura),
        ("XMP", 0xE1, b"http://ns.adobe.com/xap/1.0/\0<x/>"),
        ("perfil de color", 0xE2, &perfil),
        ("MPF", 0xE2, b"MPF\0MM\0*\0\0\0\x08"),
        ("IPTC", 0xED, b"Photoshop 3.0\08BIM"),
        ("APP14", 0xEE, b"Adobe\0\x64\0\0\0\0\x01"),
        ("comentario", 0xFE, b"inventado"),
    ];
    let segunda = imagen(2, 900, 1_200);
    for (cual, foto) in [
        ("en color", jpeg(3)),
        ("en gris", en_gris()),
        ("progresiva", progresivo(10)),
        ("con reinicios", con_reinicios()),
    ] {
        let mut con_todo = foto.clone();
        for (trozo, marca, contenido) in trozos {
            let una = con_segmento(&foto, marca, contenido);
            let sale = rehacer(&una).unwrap_or_else(|| panic!("no entró {cual} con {trozo}"));
            solo_imagen(&sale, cual);
            con_todo = con_segmento(&con_todo, marca, contenido);
        }
        // El iPhone pega detrás la segunda imagen que anuncia el MPF.
        let con_todo = [con_todo, segunda.clone()].concat();
        let sale = rehacer(&con_todo).unwrap_or_else(|| panic!("no entró {cual} con todo"));
        solo_imagen(&sale, cual);
        if cual == "en color" {
            es_la(3, &sale);
        }
    }
}

/// Lo que se guarda lo tiene que poder guardar el celular, que acepta hasta 300 000 bytes: si no, el
/// servidor dice que sí y ningún celular la muestra. Puntos blancos y negros al azar, muy comprimidos.
#[test]
fn lo_que_entra_cabe_en_el_celular() {
    let mut azar = azar(0x0019_0300);
    let puntos = image::RgbImage::from_fn(600, 600, |_, _| {
        image::Rgb([0; 3].map(|_: u8| if azar(2) == 0 { 0 } else { 255 }))
    });
    let foto = (1..=50).rev().find_map(|calidad| {
        let mut foto = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut foto, calidad)
            .encode_image(&puntos)
            .unwrap();
        (foto.len() <= PESO_MAXIMO).then_some(foto)
    });
    let foto = foto.unwrap();
    // Rechazarla también vale.
    let pesa = rehacer(&foto).map_or(0, |sale| sale.len());
    assert!(
        pesa <= 300_000,
        "llega con {} y queda con {pesa}",
        foto.len()
    );
}

// --- Cortes ---

/// Un celular con mala señal pone, cambia y quita, y cada pedido se corta en cualquier momento. Nunca
/// queda un producto sin el archivo de su foto, y el siguiente «poner» deja la carpeta limpia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortes_en_cualquier_momento_no_dejan_nada_suelto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let carpeta = Temporal::nueva();
    let app = carpeta.servidor(&prueba);
    let token = bodega(&prueba, BODEGA, CELULAR, 1, 3).await;
    let numero = |foto: &str| foto[24..].parse::<u32>().unwrap();
    for ronda in 1..=60_u32 {
        let n = ronda % 2 + 1;
        let ahora = en_lista(&app, &token, n).await["foto"].as_str().map(numero);
        let pedido = match ahora {
            Some(foto) if ronda % 5 == 0 => {
                let (app, token) = (app.clone(), token.clone());
                tokio::spawn(async move { quitar_foto(&app, &token, n, foto).await })
            }
            _ => poniendo(&app, &token, (n, ronda, ahora), jpeg(ronda)),
        };
        // De nada a más de lo que tarda uno entero: el momento cambia, y lo que se exige no.
        tokio::time::sleep(Duration::from_millis(u64::from(ronda * 7 % 60) * 4)).await;
        pedido.abort();
        let _ = pedido.await;
        if ronda % 6 == 0 {
            poner_foto(
                &app,
                &token,
                3,
                1_000 + ronda,
                (ronda > 6).then(|| 994 + ronda),
                &jpeg(1),
            )
            .await
            .json(200);
            let en_uso = prueba.en_uso(BODEGA).await;
            let archivos: Vec<String> = en_uso.iter().map(|foto| format!("{foto}.jpg")).collect();
            assert_eq!(carpeta.hay(BODEGA), archivos, "ronda {ronda}");
            for foto in en_uso {
                ver_foto(&app, &token, numero(&foto)).await.jpeg();
            }
        }
    }
}
