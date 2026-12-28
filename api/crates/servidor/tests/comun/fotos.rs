//! Montaje de las pruebas de fotos (spec 019): un disco en memoria que falla, se llena o se congela en
//! el paso que se le diga, imágenes hechas con código y los pedidos de las tres rutas.

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, ready};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use hyper::body::{Bytes, Frame};
use image::codecs::jpeg::JpegEncoder;
use image::{ImageFormat, Rgb, RgbImage};
use serde_json::Value;
use servidor::{Ajustes, Archivos};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tower::ServiceExt;
use uuid::Uuid;

use super::{CLAVE, Choque, Fallo, Programa, Prueba, Respuesta, ajustes, enviar, id, listar};

// --- Errores, copiados de `contrato/valores.md` ---

pub const FOTO_INVALIDA: Fallo = (
    422,
    r#"{"codigo":"foto_invalida","mensaje":"Esa foto no sirve. Toma otra o elige otra."}"#,
);
pub const FOTO_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"foto_no_existe","mensaje":"Esa foto ya no está."}"#,
);
pub const SIN_LUGAR: Fallo = (
    503,
    r#"{"codigo":"sin_lugar_para_fotos","mensaje":"Por ahora no se pueden guardar más fotos."}"#,
);
pub const FOTO_CAMBIADA: Choque = (
    "foto_cambiada",
    "La foto de este producto cambió mientras elegías la tuya. Si guardas otra vez, queda la tuya.",
);
pub const FOTO_CAMBIADA_AL_QUITAR: Choque = (
    "foto_cambiada",
    "La foto de este producto ya es otra. Mírala antes de quitarla.",
);
pub const TOPE_DE_FOTOS: Choque = (
    "tope_de_fotos",
    "Tu bodega ya tiene 3000 fotos. Quita una para poner otra.",
);

/// Lo que pesa una foto como máximo al llegar.
pub const PESO_MAXIMO: usize = 153_600;
/// Con menos bytes libres que estos no se guarda ninguna.
pub const LIBRE_MINIMO: u64 = 5_000_000_000;

// --- El disco simulado ---

/// Un paso con el disco, como lo pide el servidor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Paso {
    Guardar,
    Leer,
    DejarSolo,
    Libre,
}

/// Cuál de las veces que se llega a un paso, contando desde que se pide.
#[derive(Clone, Copy)]
pub enum Vez {
    Todas,
    La(usize),
}

#[derive(Clone)]
enum Mal {
    /// Da ese error y no hace nada.
    Falla(io::ErrorKind),
    /// Se detiene antes de tocar el disco, y al soltarlo sigue.
    Antes(Arc<AtomicBool>),
    /// Hace lo suyo y se detiene antes de volver.
    Despues(Arc<AtomicBool>),
}

struct Plan {
    paso: Paso,
    /// La vez exacta, o `None` si son todas.
    vez: Option<usize>,
    mal: Mal,
}

#[derive(Default)]
struct Adentro {
    fotos: BTreeMap<(Uuid, Uuid), Vec<u8>>,
    libre: u64,
    planes: Vec<Plan>,
    /// Cuántas veces se llegó a cada paso.
    van: BTreeMap<Paso, usize>,
    /// Cuántos hay ahora en cada paso.
    ahora: BTreeMap<Paso, usize>,
}

/// Las fotos en memoria. Cuenta los pasos, y falla o se congela donde se le pida.
pub struct Disco(Mutex<Adentro>);

/// Un paso congelado. Al soltarlo, también si la prueba falla, sigue: si no, el hilo quedaría
/// esperando y la prueba no terminaría.
pub struct Hielo(Arc<AtomicBool>);

impl Drop for Hielo {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl Disco {
    /// Vacío y con 100 GB libres.
    pub fn nuevo() -> Arc<Self> {
        Arc::new(Self(Mutex::new(Adentro {
            libre: 100_000_000_000,
            ..Adentro::default()
        })))
    }

    fn abrir(&self) -> MutexGuard<'_, Adentro> {
        self.0.lock().unwrap()
    }

    pub fn quedan_libres(&self, bytes: u64) {
        self.abrir().libre = bytes;
    }

    /// Pone un archivo, como si ya estuviera desde antes.
    pub fn sembrar(&self, bodega: &str, foto: &str, jpeg: &[u8]) {
        let nombre = (bodega.parse().unwrap(), foto.parse().unwrap());
        self.abrir().fotos.insert(nombre, jpeg.to_vec());
    }

    /// Pierde un archivo, como un disco dañado o un respaldo viejo.
    pub fn perder(&self, bodega: &str, foto: &str) {
        let nombre = (bodega.parse().unwrap(), foto.parse().unwrap());
        self.abrir().fotos.remove(&nombre).unwrap();
    }

    /// Las fotos que hay en la carpeta de esa bodega, en orden.
    pub fn hay(&self, bodega: &str) -> Vec<String> {
        let bodega: Uuid = bodega.parse().unwrap();
        let adentro = self.abrir();
        let suyas = adentro.fotos.keys().filter(|(de, _)| *de == bodega);
        suyas.map(|(_, foto)| foto.to_string()).collect()
    }

    /// Todo lo que hay, para comparar.
    pub fn todo(&self) -> BTreeMap<(Uuid, Uuid), Vec<u8>> {
        self.abrir().fotos.clone()
    }

    fn planear(&self, paso: Paso, vez: Vez, mal: Mal) {
        let mut adentro = self.abrir();
        let van = adentro.van.get(&paso).copied().unwrap_or_default();
        let vez = match vez {
            Vez::Todas => None,
            Vez::La(n) => Some(van + n),
        };
        adentro.planes.push(Plan { paso, vez, mal });
    }

    /// Ese paso da ese error.
    pub fn falla(&self, paso: Paso, vez: Vez, clase: io::ErrorKind) {
        self.planear(paso, vez, Mal::Falla(clase));
    }

    /// Olvida lo que tenía que salir mal. Lo que ya está congelado sigue así.
    pub fn se_repara(&self) {
        self.abrir().planes.clear();
    }

    /// Ese paso se detiene antes de tocar el disco, hasta soltar el [`Hielo`].
    pub fn congela(&self, paso: Paso, vez: Vez) -> Hielo {
        let suelto = Arc::new(AtomicBool::new(false));
        self.planear(paso, vez, Mal::Antes(Arc::clone(&suelto)));
        Hielo(suelto)
    }

    /// Ese paso hace lo suyo y se detiene antes de volver.
    pub fn congela_al_terminar(&self, paso: Paso, vez: Vez) -> Hielo {
        let suelto = Arc::new(AtomicBool::new(false));
        self.planear(paso, vez, Mal::Despues(Arc::clone(&suelto)));
        Hielo(suelto)
    }

    /// Cuántas veces se llegó a ese paso.
    pub fn van(&self, paso: Paso) -> usize {
        self.abrir().van.get(&paso).copied().unwrap_or_default()
    }

    /// Cuántos están ahora en alguno de esos pasos.
    pub fn dentro(&self, pasos: &[Paso]) -> usize {
        let adentro = self.abrir();
        let ahora = pasos.iter().filter_map(|paso| adentro.ahora.get(paso));
        ahora.sum()
    }

    /// Espera a que se haya llegado a ese paso esa cantidad de veces.
    pub async fn llegan(&self, paso: Paso, veces: usize) {
        self.hasta(&format!("{paso:?} por vez {veces}"), || {
            self.van(paso) >= veces
        })
        .await;
    }

    /// Espera a que no quede nadie en el disco.
    pub async fn quieto(&self) {
        let todos = [Paso::Guardar, Paso::Leer, Paso::DejarSolo, Paso::Libre];
        self.hasta("quedarse quieto", || self.dentro(&todos) == 0)
            .await;
    }

    async fn hasta(&self, que: &str, listo: impl Fn() -> bool) {
        let inicio = Instant::now();
        while !listo() {
            assert!(
                inicio.elapsed() < Duration::from_secs(10),
                "el disco no llegó a {que}"
            );
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }

    /// Corre un paso con lo que le toque. El error lleva identificadores y una ruta, como podría
    /// llevarlos uno de verdad.
    fn pasar<T>(
        &self,
        paso: Paso,
        bodega: Uuid,
        hacer: impl FnOnce(&mut Adentro) -> io::Result<T>,
    ) -> io::Result<T> {
        let mal = {
            let mut adentro = self.abrir();
            let van = adentro.van.entry(paso).or_default();
            *van += 1;
            let van = *van;
            *adentro.ahora.entry(paso).or_default() += 1;
            let plan = adentro
                .planes
                .iter()
                .find(|plan| plan.paso == paso && plan.vez.is_none_or(|vez| vez == van));
            plan.map(|plan| plan.mal.clone())
        };
        if let Some(Mal::Antes(suelto)) = &mal {
            esperar(suelto);
        }
        let mut adentro = self.abrir();
        let hecho = match &mal {
            Some(Mal::Falla(clase)) => {
                let texto = format!("/fotos/inventada/{bodega}");
                Err(io::Error::new(*clase, texto))
            }
            _ => hacer(&mut adentro),
        };
        if let Some(Mal::Despues(suelto)) = &mal {
            drop(adentro);
            esperar(suelto);
            adentro = self.abrir();
        }
        *adentro.ahora.get_mut(&paso).unwrap() -= 1;
        hecho
    }
}

/// Más que cualquier plazo del servidor. Si alguien congela el hilo que atiende pedidos, la prueba
/// falla y no se queda colgada.
fn esperar(suelto: &AtomicBool) {
    let inicio = Instant::now();
    while !suelto.load(Ordering::SeqCst) && inicio.elapsed() < Duration::from_secs(40) {
        std::thread::sleep(Duration::from_millis(2));
    }
}

impl Archivos for Disco {
    fn guardar(&self, bodega: Uuid, foto: Uuid, jpeg: &[u8]) -> io::Result<()> {
        self.pasar(Paso::Guardar, bodega, |adentro| {
            adentro.fotos.insert((bodega, foto), jpeg.to_vec());
            Ok(())
        })
    }

    fn leer(&self, bodega: Uuid, foto: Uuid) -> io::Result<Vec<u8>> {
        self.pasar(Paso::Leer, bodega, |adentro| {
            let jpeg = adentro.fotos.get(&(bodega, foto)).cloned();
            jpeg.ok_or_else(|| io::ErrorKind::NotFound.into())
        })
    }

    fn dejar_solo(&self, bodega: Uuid, en_uso: &[Uuid]) -> io::Result<()> {
        self.pasar(Paso::DejarSolo, bodega, |adentro| {
            let queda = |(de, foto): &(Uuid, Uuid)| *de != bodega || en_uso.contains(foto);
            adentro.fotos.retain(|nombre, _| queda(nombre));
            Ok(())
        })
    }

    fn libre(&self) -> io::Result<u64> {
        self.pasar(Paso::Libre, Uuid::nil(), |adentro| Ok(adentro.libre))
    }
}

impl Prueba {
    /// Un servidor que guarda las fotos en ese disco.
    pub fn con_disco(&self, disco: &Arc<Disco>) -> Router {
        self.con_archivos(Arc::clone(disco) as Arc<dyn Archivos>)
    }

    pub fn con_archivos(&self, archivos: Arc<dyn Archivos>) -> Router {
        self.servidor_con(Ajustes {
            archivos,
            ..ajustes(CLAVE)
        })
    }

    /// La foto de cada producto de esa bodega que tiene una, en orden.
    pub async fn en_uso(&self, bodega: &str) -> Vec<String> {
        self.filas(&format!(
            "SELECT foto::text FROM productos WHERE bodega_id = '{bodega}' AND foto IS NOT NULL
              ORDER BY foto"
        ))
        .await
    }

    /// Le pone la foto a un producto en la base, como la dejaría la ruta: sube la versión.
    pub async fn foto_puesta(&self, bodega: &str, producto: &str, foto: &str) {
        self.sql(&format!(
            "WITH v AS (UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}'
                        RETURNING version)
             UPDATE productos p SET foto = '{foto}', version = v.version FROM v
              WHERE p.bodega_id = '{bodega}' AND p.id = '{producto}'"
        ))
        .await;
    }

    /// Cierra la sesión de ese token, por ese motivo.
    pub async fn cerrar_token(&self, token: &str, motivo: &str) {
        self.sql(&format!(
            "UPDATE sesiones SET motivo_cierre = '{motivo}', cerrada_en = now()
              WHERE huella = sha256('{token}')"
        ))
        .await;
    }
}

// --- Imágenes ---

/// El color de la imagen `n`: dos seguidas no se confunden, ni después de perder calidad.
fn color(n: u32) -> [u8; 3] {
    let canal = |paso: u32| 40 + u8::try_from(n.wrapping_mul(paso) % 6).unwrap() * 32;
    [
        canal(1),
        canal(2),
        40 + u8::try_from(n / 6 % 6).unwrap() * 32,
    ]
}

/// Un JPEG de ese tamaño: el color de `n`, con la esquina de arriba a la izquierda casi negra.
pub fn imagen(n: u32, ancho: u32, alto: u32) -> Vec<u8> {
    let color = color(n);
    let dibujo = RgbImage::from_fn(ancho, alto, |x, y| {
        let es_esquina = x < ancho / 4 && y < alto / 4;
        Rgb(if es_esquina { [10; 3] } else { color })
    });
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 80)
        .encode_image(&dibujo)
        .unwrap();
    jpeg
}

/// La imagen `n`, como la enviaría la app.
pub fn jpeg(n: u32) -> Vec<u8> {
    imagen(n, 600, 600)
}

/// Lo mismo, en gris y normal.
pub fn en_gris() -> Vec<u8> {
    let dibujo = image::GrayImage::from_pixel(600, 600, image::Luma([90]));
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 80)
        .encode_image(&dibujo)
        .unwrap();
    jpeg
}

/// Comprueba que esos bytes sean un JPEG de 600 × 600 con la imagen `n`, derecha.
#[track_caller]
pub fn es_la(n: u32, jpeg: &[u8]) {
    let vista = image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg).unwrap();
    let vista = vista.to_rgb8();
    assert_eq!(vista.dimensions(), (600, 600));
    for (x, y, esperado) in [
        (450, 450, color(n)),
        (450, 75, color(n)),
        (75, 450, color(n)),
        (75, 75, [10; 3]),
    ] {
        let hay = vista.get_pixel(x, y).0;
        let lejos = hay.iter().zip(esperado).any(|(a, b)| a.abs_diff(b) > 12);
        assert!(!lejos, "la imagen {n} en ({x}, {y}): {hay:?}");
    }
}

/// Un trozo de JPEG con su marca y su largo.
fn segmento(marca: u8, contenido: &[u8]) -> Vec<u8> {
    let largo = u16::try_from(contenido.len() + 2).unwrap().to_be_bytes();
    [&[0xFF, marca], largo.as_slice(), contenido].concat()
}

/// Ese JPEG con un segmento más, justo después de empezar.
pub fn con_segmento(jpeg: &[u8], marca: u8, contenido: &[u8]) -> Vec<u8> {
    [&jpeg[..2], &segmento(marca, contenido), &jpeg[2..]].concat()
}

/// Ese JPEG rellenado con comentarios hasta pesar exactamente eso.
pub fn de_peso(mut jpeg: Vec<u8>, peso: usize) -> Vec<u8> {
    while jpeg.len() < peso {
        let falta = peso - jpeg.len();
        // Marca y largo son 4 bytes; que nunca queden menos por rellenar.
        let cabe = match falta - 4 {
            justo @ 0..=65_533 => justo,
            _ => 60_000,
        };
        jpeg = con_segmento(&jpeg, 0xFE, &vec![b'x'; cabe]);
    }
    assert_eq!(jpeg.len(), peso);
    jpeg
}

/// Un JPEG progresivo de 600 × 600, todo gris y armado byte a byte, con `pasadas` pasadas.
pub fn progresivo(pasadas: usize) -> Vec<u8> {
    const BLOQUES: usize = 75 * 75;
    let mut jpeg = vec![0xFF, 0xD8];
    jpeg.extend(segmento(0xDB, &[&[0], [1; 64].as_slice()].concat()));
    jpeg.extend(segmento(0xC2, &[8, 2, 88, 2, 88, 1, 1, 0x11, 0]));
    // Una sola palabra de un bit en cada tabla: «ninguna diferencia», y «4 096 bloques sin nada, más
    // los que digan los 12 bits siguientes».
    let mut una = [0; 18];
    una[1] = 1;
    jpeg.extend(segmento(0xC4, &una));
    una[0] = 0x10;
    una[17] = 0xC0;
    jpeg.extend(segmento(0xC4, &una));
    jpeg.extend(segmento(0xDA, &[1, 1, 0, 0, 0, 0]));
    // Un cero por bloque, y unos hasta completar el último byte.
    jpeg.extend(vec![0; BLOQUES / 8]);
    jpeg.push(0xFF >> (BLOQUES % 8));
    for _ in 1..pasadas {
        jpeg.extend(segmento(0xDA, &[1, 1, 0, 1, 63, 0]));
        // 4 096 y 1 529 más: los 5 625.
        jpeg.extend([0x2F, 0xCF]);
    }
    jpeg.extend([0xFF, 0xD9]);
    jpeg
}

// --- Pedidos ---

pub fn foto_id(n: u32) -> String {
    format!("f0700000-0000-4000-8000-{n:012}")
}

pub fn ruta_foto(producto: &str, foto: &str) -> String {
    format!("/v1/productos/{producto}/foto/{foto}")
}

pub fn ruta_poner(producto: u32, foto: u32, antes: Option<u32>) -> String {
    let ruta = ruta_foto(&id(producto), &foto_id(foto));
    match antes {
        Some(antes) => format!("{ruta}?antes={}", foto_id(antes)),
        None => ruta,
    }
}

/// Un pedido cuyo cuerpo no es JSON.
pub async fn mandar(
    app: &Router,
    metodo: &str,
    ruta: &str,
    token: Option<&str>,
    cuerpo: impl Into<Body>,
) -> Respuesta {
    let mut pedido = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "image/jpeg");
    if let Some(token) = token {
        pedido = pedido.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    enviar(app, pedido.body(cuerpo.into()).unwrap()).await
}

/// Le pone al producto `n` la foto `foto`, si todavía tiene la de `antes`.
pub async fn poner_foto(
    app: &Router,
    token: &str,
    producto: u32,
    foto: u32,
    antes: Option<u32>,
    jpeg: &[u8],
) -> Respuesta {
    let ruta = ruta_poner(producto, foto, antes);
    mandar(app, "PUT", &ruta, Some(token), jpeg.to_vec()).await
}

/// Lo mismo, en otra tarea.
pub fn poniendo(
    app: &Router,
    token: &str,
    (producto, foto, antes): (u32, u32, Option<u32>),
    jpeg: impl Into<Body>,
) -> tokio::task::JoinHandle<Respuesta> {
    let (app, token, jpeg) = (app.clone(), token.to_owned(), jpeg.into());
    let ruta = ruta_poner(producto, foto, antes);
    tokio::spawn(async move { mandar(&app, "PUT", &ruta, Some(&token), jpeg).await })
}

pub async fn quitar_foto(app: &Router, token: &str, producto: u32, foto: u32) -> Respuesta {
    let ruta = ruta_foto(&id(producto), &foto_id(foto));
    super::pedir(app, "DELETE", &ruta, Some(token), None).await
}

/// Lo que se baja, con sus cabeceras. Un error se compara con [`Bajada::par`].
pub struct Bajada {
    pub estado: u16,
    /// `nombre: valor`, con el nombre en minúsculas y en orden.
    pub cabeceras: Vec<String>,
    pub cuerpo: Vec<u8>,
}

impl Bajada {
    pub fn par(&self) -> (u16, &str) {
        (self.estado, std::str::from_utf8(&self.cuerpo).unwrap())
    }

    /// El JPEG, si salió bien.
    #[track_caller]
    pub fn jpeg(&self) -> &[u8] {
        let dice = String::from_utf8_lossy(&self.cuerpo);
        assert_eq!(self.estado, 200, "{dice}");
        &self.cuerpo
    }
}

pub async fn ver_foto(app: &Router, token: &str, foto: u32) -> Bajada {
    ver_en(app, token, &format!("/v1/fotos/{}", foto_id(foto))).await
}

pub async fn ver_en(app: &Router, token: &str, ruta: &str) -> Bajada {
    let pedido = Request::get(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let respuesta = app.clone().oneshot(pedido).await.unwrap();
    let estado = respuesta.status().as_u16();
    let mut cabeceras: Vec<String> = respuesta
        .headers()
        .iter()
        .map(|(nombre, valor)| format!("{nombre}: {}", valor.to_str().unwrap()))
        .collect();
    cabeceras.sort();
    let cuerpo = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    Bajada {
        estado,
        cabeceras,
        cuerpo: cuerpo.to_vec(),
    }
}

pub fn viendo(app: &Router, token: &str, foto: u32) -> tokio::task::JoinHandle<Bajada> {
    let (app, token) = (app.clone(), token.to_owned());
    tokio::spawn(async move { ver_foto(&app, &token, foto).await })
}

/// El producto `n` como sale en la lista.
pub async fn en_lista(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    let suyo = productos.iter().find(|producto| producto["id"] == id(n));
    suyo.unwrap_or_else(|| panic!("no está el producto {n}"))
        .clone()
}

// --- Envíos que no terminan de llegar ---

struct Lento {
    llega: UnboundedReceiver<Bytes>,
    leido: Arc<AtomicBool>,
}

impl hyper::body::Body for Lento {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        self.leido.store(true, Ordering::SeqCst);
        let trozo = ready!(self.llega.poll_recv(cx));
        Poll::Ready(trozo.map(|trozo| Ok(Frame::data(trozo))))
    }
}

/// Quien envía de a pocos. Al soltarlo, el envío termina ahí.
pub struct Remitente {
    sale: UnboundedSender<Bytes>,
    leido: Arc<AtomicBool>,
}

impl Remitente {
    pub fn envia(&self, trozo: &[u8]) {
        // Si ya nadie lo lee, no hay a quién avisar.
        let _ = self.sale.send(Bytes::copy_from_slice(trozo));
    }

    pub fn lo_leen(&self) -> bool {
        self.leido.load(Ordering::SeqCst)
    }

    /// Espera a que el servidor empiece a leerlo: ya tiene su fila.
    pub async fn espera_que_lo_lean(&self) {
        let inicio = Instant::now();
        while !self.lo_leen() {
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "nadie leyó el envío"
            );
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }
}

/// Un cuerpo del que solo llega esa parte. Lo demás se manda con el [`Remitente`].
pub fn a_medias(parte: &[u8]) -> (Body, Remitente) {
    let (sale, llega) = unbounded_channel();
    let leido = Arc::new(AtomicBool::new(false));
    let remitente = Remitente {
        sale,
        leido: Arc::clone(&leido),
    };
    remitente.envia(parte);
    (Body::new(Lento { llega, leido }), remitente)
}

impl Programa {
    /// Un pedido con bytes, por una conexión de verdad: sale de a `trozo` bytes, con esa pausa entre
    /// uno y otro, y recién al final se lee la respuesta, como hace un celular. Si el servidor corta
    /// antes, es un error.
    pub fn enviar_despacio(
        &self,
        metodo: &str,
        ruta: &str,
        token: Option<&str>,
        cuerpo: &[u8],
        (trozo, pausa): (usize, Duration),
    ) -> io::Result<Bajada> {
        let sesion = token
            .map(|token| format!("Authorization: Bearer {token}\r\n"))
            .unwrap_or_default();
        let cabeza = format!(
            "{metodo} {ruta} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n{sesion}\
             Content-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
            cuerpo.len()
        );
        let mut conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, self.puerto))?;
        conexion.set_read_timeout(Some(Duration::from_secs(20)))?;
        conexion.write_all(cabeza.as_bytes())?;
        for parte in cuerpo.chunks(trozo) {
            conexion.write_all(parte)?;
            std::thread::sleep(pausa);
        }
        let mut respuesta = Vec::new();
        conexion.read_to_end(&mut respuesta)?;
        let fin = respuesta
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or_else(|| io::Error::other("el servidor cortó sin responder"))?;
        let cabeza = String::from_utf8_lossy(&respuesta[..fin]).into_owned();
        let mut lineas = cabeza.split("\r\n");
        let estado = lineas.next().unwrap().split(' ').nth(1).unwrap();
        Ok(Bajada {
            estado: estado.parse().unwrap(),
            cabeceras: lineas.map(str::to_lowercase).collect(),
            cuerpo: respuesta[fin + 4..].to_vec(),
        })
    }

    /// Lo mismo, de una vez.
    pub fn enviar_bytes(&self, metodo: &str, ruta: &str, token: &str, cuerpo: &[u8]) -> Bajada {
        let de_una_vez = (PESO_MAXIMO, Duration::ZERO);
        self.enviar_despacio(metodo, ruta, Some(token), cuerpo, de_una_vez)
            .unwrap_or_else(|error| panic!("{error}: {}", self.registro()))
    }
}
