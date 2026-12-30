//! La foto de un producto (RF-012; ADR 0010 y 0013).

use std::collections::HashMap;
use std::future::poll_fn;
use std::io::{self, Cursor, ErrorKind};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody};
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use contratos::{ChoqueProducto, CodigoError, ErrorApi, Producto};
use datos::{ConFoto, Puede};
use image::codecs::jpeg::{JpegDecoder, JpegEncoder};
use image::{DynamicImage, ImageDecoder, Limits};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout, timeout_at};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::fallo::{Fallo, a_tiempo};
use crate::filas::{Fila, con_filas};
use crate::pines::limite_de_espera;
use crate::productos::para_la_app;
use crate::sesion::Sesion;
use crate::{Archivos, Estado, Limite, PLAZO_DE_LLEGADA};

// Solo para el contrato: así se describe un archivo.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
#[expect(dead_code, reason = "la imagen viaja en bytes")]
struct Jpeg(Vec<u8>);

/// Lo que pesa una foto como máximo al llegar.
const PESO_MAXIMO: usize = 153_600;
/// Lo que pesa ya escrita de nuevo: el celular no guarda una más grande.
const PESO_MAXIMO_AL_SALIR: usize = 300_000;
/// De un envío que se rechaza, lo que se sigue recibiendo como máximo.
const SE_BOTA_HASTA: usize = 1024 * 1024;
const LADO: u16 = 600;
const CALIDAD: u8 = 75;
const FOTOS_POR_BODEGA: usize = 3_000;
/// Lo que queda para la base, que comparte el disco: si se llena, nadie vende.
const LIBRE_MINIMO: u64 = 5_000_000_000;
/// Plazo para cada paso con el disco.
const PLAZO_DISCO: Duration = Duration::from_millis(2_500);
pub(crate) const REHECHAS_A_LA_VEZ: usize = 2;
/// Lo trabado también cuenta: un disco congelado no ocupa los hilos que calculan los PIN.
pub(crate) const EN_EL_DISCO_A_LA_VEZ: usize = 8;

/// La imagen escrita de nuevo, sin ningún byte del archivo que llegó. `None` si no cumple «Qué se
/// acepta» de `valores.md`.
pub fn rehacer(jpeg: &[u8]) -> Option<Vec<u8>> {
    // Una cortada también se abre, con el resto en gris: la frena no tener su final.
    if jpeg.len() > PESO_MAXIMO
        || !jpeg.starts_with(&[0xFF, 0xD8, 0xFF])
        || !jpeg.ends_with(&[0xFF, 0xD9])
        || !es_de_la_medida(jpeg)
    {
        return None;
    }
    // Aquí solo lee la cabecera. La memoria de la imagen se pide al abrirla: antes se mira que haya
    // entendido la misma medida.
    let mut lector = JpegDecoder::new(Cursor::new(jpeg)).ok()?;
    let lado = u32::from(LADO);
    if lector.dimensions() != (lado, lado) {
        return None;
    }
    let mut limites = Limits::no_limits();
    limites.max_image_width = Some(lado);
    limites.max_image_height = Some(lado);
    lector.set_limits(limites).ok()?;
    // Lee 100 pasadas como máximo.
    let imagen = DynamicImage::from_decoder(lector).ok()?;
    let mut sale = Vec::new();
    JpegEncoder::new_with_quality(&mut sale, CALIDAD)
        .encode_image(&imagen)
        .ok()?;
    (sale.len() <= PESO_MAXIMO_AL_SALIR).then_some(sale)
}

/// Si la cabecera dice 600 × 600, en gris o en color. Se busca aquí porque la biblioteca no dice
/// cuántos colores trae, y abre también las de cuatro.
fn es_de_la_medida(jpeg: &[u8]) -> bool {
    let mut resto = jpeg.get(2..).unwrap_or_default();
    while let Some(lugar) = resto.windows(2).position(|w| w[0] == 0xFF && w[1] != 0xFF) {
        let (marca, sigue) = (resto[lugar + 1], &resto[lugar + 2..]);
        match marca {
            // Relleno.
            0x00 => resto = sigue,
            // Estas no van en una cabecera, y la biblioteca salta un tramo detrás de ellas: ahí se
            // podría esconder otra medida.
            0x01 | 0xD0..=0xD8 => return false,
            // Empiezan los puntos, o termina: ya no hay cabecera.
            0xD9 | 0xDA => return false,
            0xC0..=0xC2 => {
                let lado = LADO.to_be_bytes();
                // Van el largo, los bits por punto, el alto, el ancho y los colores.
                return sigue.get(3..8).is_some_and(|dice| {
                    dice[..2] == lado && dice[2..4] == lado && matches!(dice[4], 1 | 3)
                });
            }
            _ => {
                let Some(largo) = sigue.first_chunk() else {
                    return false;
                };
                let largo = usize::from(u16::from_be_bytes(*largo));
                resto = sigue.get(largo..).unwrap_or_default();
            }
        }
    }
    false
}

/// Un envío que va llegando. Lo lee la ruta, y no la capa de los demás cuerpos.
struct Llegada {
    /// `None` cuando ya llegó todo o se cortó.
    cuerpo: Option<Body>,
    limite: Instant,
}

impl Llegada {
    /// Lo que sigue, o `None` si ya llegó todo.
    async fn trozo(&mut self) -> Result<Option<Bytes>, CodigoError> {
        while let Some(cuerpo) = &mut self.cuerpo {
            let parte = poll_fn(|cx| Pin::new(&mut *cuerpo).poll_frame(cx));
            match timeout_at(self.limite, parte).await {
                Ok(Some(Ok(parte))) => {
                    if let Ok(trozo) = parte.into_data() {
                        return Ok(Some(trozo));
                    }
                }
                Ok(Some(Err(_))) => {
                    self.cuerpo = None;
                    return Err(CodigoError::PedidoInvalido);
                }
                Ok(None) => self.cuerpo = None,
                Err(_) => return Err(CodigoError::NoDisponible),
            }
        }
        Ok(None)
    }

    async fn entera(&mut self) -> Result<Vec<u8>, CodigoError> {
        let mut jpeg = Vec::new();
        while let Some(trozo) = self.trozo().await? {
            if jpeg.len() + trozo.len() > PESO_MAXIMO {
                return Err(CodigoError::FotoInvalida);
            }
            jpeg.extend_from_slice(&trozo);
        }
        Ok(jpeg)
    }

    /// Sigue recibiendo lo que falte, sin guardarlo. Si se respondiera antes, a quien sube despacio
    /// se le cortaría la conexión y no vería la respuesta.
    async fn botar(&mut self) {
        let mut van = 0;
        while van < SE_BOTA_HASTA
            && let Ok(Some(trozo)) = self.trozo().await
        {
            van += trozo.len();
        }
    }
}

/// El puesto de un pedido en una de las filas de fotos de su bodega.
struct Puesto<'a> {
    estado: &'a Estado,
    bodega: Uuid,
    /// La comparte cada trabajo con el disco, hasta que termina. Si se soltara al vencer el plazo,
    /// una limpieza que se destraba tarde borraría la foto que entró después.
    fila: Arc<Fila>,
    /// Hasta cuándo se espera por las demás filas y los turnos.
    limite: Instant,
}

impl Puesto<'_> {
    /// Corre `tarea`, que usa la base. Si la base falla, a los que esperan detrás se les responde
    /// ya. Un fallo del disco no pasa por aquí: la fila tiene que seguir siendo la misma.
    async fn con_la_base<T>(
        &self,
        tarea: impl Future<Output = Result<T, Fallo>>,
    ) -> Result<T, Fallo> {
        con_filas(std::slice::from_ref(&*self.fila), tarea).await
    }

    /// Mira otra vez la sesión, ya con el turno.
    async fn sigue_abierta(&self, sesion: &Sesion) -> Result<(), Fallo> {
        let mira = a_tiempo(sesion.ya_no_puede(self.estado, false));
        match self.con_la_base(mira).await? {
            Some(fallo) => Err(fallo),
            None => Ok(()),
        }
    }

    /// Corre `tarea`, que toma el candado de la bodega, en la fila de lo que guarda.
    async fn al_guardar<T>(
        &self,
        tarea: impl Future<Output = Result<T, datos::Error>>,
    ) -> Result<T, Fallo> {
        let en_su_turno = self
            .estado
            .en_su_turno_hasta(self.bodega, self.limite, tarea);
        self.con_la_base(en_su_turno).await
    }

    /// Corre `tarea` fuera de los hilos que atienden pedidos, cuando haya un turno libre. El turno y
    /// la fila se sueltan al terminar, aunque el pedido se haya cortado.
    async fn aparte<T: Send + 'static>(
        &self,
        turnos: &Arc<Semaphore>,
        tarea: impl FnOnce() -> T + Send + 'static,
    ) -> Result<JoinHandle<T>, Fallo> {
        let turno = timeout_at(self.limite, Arc::clone(turnos).acquire_owned())
            .await
            .map_err(|_| CodigoError::NoDisponible)?
            .map_err(|_| Fallo::interno("no hay turnos para las fotos"))?;
        let puestos = (turno, Arc::clone(&self.fila));
        Ok(tokio::task::spawn_blocking(move || {
            let _puestos = puestos;
            tarea()
        }))
    }

    async fn rehecha(&self, jpeg: Vec<u8>) -> Result<Vec<u8>, Fallo> {
        self.aparte(&self.estado.rehechas, move || rehacer(&jpeg))
            .await?
            .await
            .map_err(|_| Fallo::interno("se interrumpió una foto al rehacerla"))?
            .ok_or(CodigoError::FotoInvalida.into())
    }

    /// Un paso con el disco. `que` va al registro con la clase de error, y nada más: el texto del
    /// error puede llevar la ruta.
    async fn en_disco<T: Send + 'static>(
        &self,
        que: &str,
        tarea: impl FnOnce(&dyn Archivos) -> io::Result<T> + Send + 'static,
    ) -> Result<T, Fallo> {
        let archivos = Arc::clone(&self.estado.archivos);
        let paso = self
            .aparte(&self.estado.disco, move || tarea(&*archivos))
            .await?;
        match timeout(PLAZO_DISCO, paso).await {
            Ok(Ok(Ok(hecho))) => Ok(hecho),
            Ok(Ok(Err(error))) => {
                let clase = error.kind();
                let fallo = Fallo::interno(&format!("el disco, al {que} ({clase:?})"));
                Err(match clase {
                    ErrorKind::StorageFull | ErrorKind::QuotaExceeded => {
                        CodigoError::SinLugarParaFotos.into()
                    }
                    _ => fallo,
                })
            }
            Ok(Err(_)) => Err(Fallo::interno(&format!(
                "se interrumpió el disco, al {que}"
            ))),
            Err(_) => Err(Fallo::interno(&format!(
                "el disco no respondió a tiempo, al {que}"
            ))),
        }
    }

    /// `None` si el archivo no está.
    async fn leer(&self, foto: Uuid) -> Result<Option<Vec<u8>>, Fallo> {
        let bodega = self.bodega;
        self.en_disco("leer una foto", move |archivos| {
            match archivos.leer(bodega, foto) {
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
                leida => leida.map(Some),
            }
        })
        .await
    }

    async fn limpiar(&self, en_uso: Vec<Uuid>) -> Result<(), Fallo> {
        let bodega = self.bodega;
        self.en_disco("borrar las que sobran", move |archivos| {
            archivos.dejar_solo(bodega, &en_uso)
        })
        .await
    }
}

/// Pone o cambia la foto de un producto. Repetir el mismo pedido no cambia nada.
///
/// El cuerpo es el JPEG, no JSON: 600 × 600 y hasta 153 600 bytes. Se guarda solo la imagen, sin sus
/// datos ocultos.
#[utoipa::path(
    put,
    path = "/v1/productos/{producto_id}/foto/{foto_id}",
    operation_id = "poner_foto",
    tag = "productos",
    security(("sesion" = [])),
    params(
        ("producto_id" = Uuid, Path, description = "El producto"),
        ("foto_id" = Uuid, Path, description = "Lo crea la app, uno por cada foto elegida"),
        ("antes" = Option<Uuid>, Query,
            description = "La foto que se veía al elegir la nueva. Sin ella, no tenía")
    ),
    request_body(content = inline(Jpeg), content_type = "image/jpeg"),
    responses(
        (status = 200, description = "El producto con su foto, o ya la tenía", body = Producto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "foto_cambiada o tope_de_fotos", body = ChoqueProducto),
        (status = 422, description = "foto_invalida", body = ErrorApi),
        (status = 503, description = "no_disponible o sin_lugar_para_fotos", body = ErrorApi)
    )
)]
pub async fn poner(
    State(estado): State<Estado>,
    limite: Option<Extension<Limite>>,
    sesion: Result<Sesion, Fallo>,
    direccion: Result<Path<(Uuid, Uuid)>, PathRejection>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
    cuerpo: Body,
) -> Result<Json<Producto>, Fallo> {
    let limite = limite.map_or_else(
        || Instant::now() + PLAZO_DE_LLEGADA,
        |Extension(limite)| limite.0,
    );
    let mut llegada = Llegada {
        cuerpo: Some(cuerpo),
        limite,
    };
    let puesta = recibir_y_poner(&estado, sesion, direccion, consulta, &mut llegada).await;
    if puesta.is_err() {
        llegada.botar().await;
    }
    puesta
}

async fn recibir_y_poner(
    estado: &Estado,
    sesion: Result<Sesion, Fallo>,
    direccion: Result<Path<(Uuid, Uuid)>, PathRejection>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
    llegada: &mut Llegada,
) -> Result<Json<Producto>, Fallo> {
    let Path((producto, foto)) = direccion?;
    let Query(consulta) = consulta?;
    let antes: Option<Uuid> = consulta
        .get("antes")
        .map(|antes| antes.parse())
        .transpose()
        .map_err(|_| CodigoError::PedidoInvalido)?;
    let sesion = sesion?;
    let bodega = sesion.quien.bodega;
    let limite = limite_de_espera();
    let mut puesto = Puesto {
        estado,
        bodega,
        fila: Arc::new(estado.filas.de_fotos(bodega, limite).await?),
        limite,
    };
    puesto.sigue_abierta(&sesion).await?;
    let empieza = Instant::now();
    let jpeg = llegada.entera().await?;
    // Lo que tardó en subir no es espera de ninguna fila.
    puesto.limite += empieza.elapsed();
    let jpeg = puesto.rehecha(jpeg).await?;

    // Se suelta sin confirmar: solo se mira, con el candado.
    let mirar = async {
        let mut escritura = estado
            .base
            .escribir_como(sesion.quien, Puede::Cualquiera)
            .await?;
        let solo_ver = escritura.esta_en_solo_ver();
        Ok((escritura.fotos_en_uso(producto).await?, solo_ver))
    };
    let ((ahora, mut en_uso), solo_ver) = puesto.al_guardar(mirar).await?;
    let ahora = ahora.ok_or(CodigoError::ProductoNoExiste)?;
    if ahora.foto == Some(foto) {
        // Si falta su archivo, se escribe otra vez.
        if puesto.leer(foto).await?.is_some() {
            return Ok(Json(para_la_app(ahora)));
        }
    } else if ahora.foto != antes {
        return Err(Fallo::choque(CodigoError::FotoCambiada, para_la_app(ahora)));
    } else if en_uso.contains(&foto) {
        // Es la de otro producto: al escribirla se perdería la suya.
        return Err(CodigoError::PedidoInvalido.into());
    } else if ahora.foto.is_none() && en_uso.len() >= FOTOS_POR_BODEGA {
        return Err(Fallo::choque(CodigoError::TopeDeFotos, para_la_app(ahora)));
    } else if solo_ver {
        // Antes de tocar el disco: `confirmar` lo diría recién con el archivo ya escrito.
        return Err(CodigoError::SoloVer.into());
    }

    puesto.limpiar(en_uso.clone()).await?;
    let libre = puesto
        .en_disco("ver cuánto queda libre", |archivos| archivos.libre())
        .await?;
    if libre < LIBRE_MINIMO {
        return Err(CodigoError::SinLugarParaFotos.into());
    }
    puesto
        .en_disco("guardar una foto", move |archivos| {
            archivos.guardar(bodega, foto, &jpeg)
        })
        .await?;

    let anotar = async {
        let mut escritura = estado
            .base
            .escribir_como(sesion.quien, Puede::Cualquiera)
            .await?;
        let puesta = match escritura.poner_foto(producto, foto, antes).await {
            // Otro producto la tomó mientras se escribía el archivo.
            Err(datos::Error::Database(error)) if error.constraint() == Some("productos_foto") => {
                return Ok(None);
            }
            puesta => puesta?,
        };
        if matches!(puesta, ConFoto::Lista(_)) {
            escritura.confirmar().await?;
        }
        Ok(Some(puesta))
    };
    let puesta = puesto.al_guardar(anotar).await?;
    match puesta.ok_or(CodigoError::PedidoInvalido)? {
        ConFoto::Lista(ahora) => {
            if antes.is_some() {
                en_uso.retain(|otra| Some(*otra) != antes);
                en_uso.push(foto);
                // La nueva ya quedó: si no se puede borrar la de antes, la borra el siguiente.
                let _ = puesto.limpiar(en_uso).await;
            }
            Ok(Json(para_la_app(ahora)))
        }
        ConFoto::Igual(ahora) => Ok(Json(para_la_app(ahora))),
        ConFoto::Cambiada(ahora) => {
            Err(Fallo::choque(CodigoError::FotoCambiada, para_la_app(ahora)))
        }
        ConFoto::NoExiste => Err(CodigoError::ProductoNoExiste.into()),
    }
}

/// Quita esa foto del producto. Repetirlo no cambia nada.
#[utoipa::path(
    delete,
    path = "/v1/productos/{producto_id}/foto/{foto_id}",
    operation_id = "quitar_foto",
    tag = "productos",
    security(("sesion" = [])),
    params(
        ("producto_id" = Uuid, Path, description = "El producto"),
        ("foto_id" = Uuid, Path, description = "La foto que se ve al quitarla")
    ),
    responses(
        (status = 200, description = "El producto sin foto, o ya no tenía", body = Producto),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_ver", body = ErrorApi),
        (status = 404, description = "producto_no_existe", body = ErrorApi),
        (status = 409, description = "foto_cambiada", body = ChoqueProducto),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn quitar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    direccion: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<Json<Producto>, Fallo> {
    let Path((producto, foto)) = direccion?;
    let sesion = sesion?;
    let bodega = sesion.quien.bodega;
    let limite = limite_de_espera();
    let puesto = Puesto {
        estado: &estado,
        bodega,
        fila: Arc::new(estado.filas.de_fotos(bodega, limite).await?),
        limite,
    };
    puesto.sigue_abierta(&sesion).await?;
    let quitar = async {
        let mut escritura = estado
            .base
            .escribir_como(sesion.quien, Puede::Cualquiera)
            .await?;
        let quitada = escritura.quitar_foto(producto, foto).await?;
        let (_, en_uso) = escritura.fotos_en_uso(producto).await?;
        if matches!(quitada, ConFoto::Lista(_)) {
            escritura.confirmar().await?;
        }
        Ok((quitada, en_uso))
    };
    let (quitada, en_uso) = puesto.al_guardar(quitar).await?;
    match quitada {
        ConFoto::Lista(ahora) => {
            // Ya no se ve: si no se puede borrar, la borra el siguiente «poner».
            let _ = puesto.limpiar(en_uso).await;
            Ok(Json(para_la_app(ahora)))
        }
        ConFoto::Igual(ahora) => Ok(Json(para_la_app(ahora))),
        ConFoto::Cambiada(ahora) => Err(Fallo::foto_cambiada_al_quitar(para_la_app(ahora))),
        ConFoto::NoExiste => Err(CodigoError::ProductoNoExiste.into()),
    }
}

/// La foto, si la tiene ahora un producto de esta bodega.
#[utoipa::path(
    get,
    path = "/v1/fotos/{foto_id}",
    operation_id = "ver_foto",
    tag = "productos",
    security(("sesion" = [])),
    params(("foto_id" = Uuid, Path, description = "La `foto` del producto")),
    responses(
        (status = 200, description = "JPEG de 600 × 600", body = inline(Jpeg), content_type = "image/jpeg"),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "foto_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    foto: Result<Path<Uuid>, PathRejection>,
) -> Result<Response, Fallo> {
    let Path(foto) = foto?;
    let sesion = sesion?;
    let bodega = sesion.quien.bodega;
    let limite = limite_de_espera();
    let puesto = Puesto {
        estado: &estado,
        bodega,
        fila: Arc::new(estado.filas.de_ver_fotos(bodega, limite).await?),
        limite,
    };
    puesto.sigue_abierta(&sesion).await?;
    let mirar = a_tiempo(async { estado.base.leer(bodega).await?.hay_foto(foto).await });
    if !puesto.con_la_base(mirar).await? {
        return Err(CodigoError::FotoNoExiste.into());
    }
    let jpeg = puesto.leer(foto).await?.ok_or(CodigoError::FotoNoExiste)?;
    let cabeceras = [
        (header::CONTENT_TYPE, "image/jpeg"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        // El celular no deja una copia que «Salir» no borraría.
        (header::CACHE_CONTROL, "no-store"),
    ];
    Ok((cabeceras, jpeg).into_response())
}
