//! El nombre de un producto de fábrica, según Open Food Facts (RF-015; ADR 0012).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use contratos::{CodigoError, ErrorApi, NombreEncontrado};
use dominio::cupo::{Cupo, tomar};
use dominio::nombre_de_fuera::{DeFuera, nombre_de_fuera};
use dominio::productos::Codigo;
use reqwest::{Client, StatusCode, header, redirect};
use serde_json::Value;
use tokio::sync::OnceCell;
use tokio::time::{Instant, timeout};

use crate::Estado;
use crate::fallo::Fallo;
use crate::sesion::Sesion;

/// Lo que se espera a la respuesta, entera.
const PLAZO: Duration = Duration::from_secs(3);
/// Lo que espera un pedido en total. Quien aguardaba una pregunta que se cortó la repite, y sin este
/// tope pasaría de 3.5 segundos.
const PLAZO_DEL_PEDIDO: Duration = Duration::from_millis(3_300);
/// Lo que se lee de ella como máximo.
const RESPUESTA_MAXIMA: usize = 64 * 1024;
/// Cuánto no se pregunta nada después de que pidan esperar.
const PAUSA: Duration = Duration::from_secs(10 * 60);
const DIA: u64 = 24 * 60 * 60;
/// Cuánto se recuerda un nombre, y cuánto que no lo hay.
const SE_RECUERDA_EL_NOMBRE: Duration = Duration::from_secs(7 * DIA);
const SE_RECUERDA_QUE_NO_ESTA: Duration = Duration::from_secs(DIA);
/// Códigos recordados como máximo.
const RECORDADOS: usize = 5_000;

/// A quién se le preguntan los nombres. El contacto no se escribe en el registro.
#[derive(Clone)]
pub struct Fuente {
    /// Dónde está, sin la ruta. Las pruebas ponen la de su simulador.
    pub direccion: String,
    /// Un correo o una página: quien contesta quiere saber a quién reclamarle.
    pub contacto: String,
}

struct Recordado {
    nombre: Option<String>,
    vence: Instant,
    /// En qué puesto se guardó: sale el más viejo.
    orden: u64,
}

struct Memoria {
    recordados: HashMap<String, Recordado>,
    guardados: u64,
    cupo: Cupo,
    /// Desde aquí se cuentan los segundos del cupo.
    arranque: Instant,
    callado_hasta: Option<Instant>,
}

impl Memoria {
    /// `None` si no se sabe; `Some(None)` si se sabe que no hay nombre.
    fn recordado(&self, codigo: &str) -> Option<Option<String>> {
        self.recordados
            .get(codigo)
            .filter(|recordado| Instant::now() < recordado.vence)
            .map(|recordado| recordado.nombre.clone())
    }

    /// Si `bodega` puede preguntar ahora. Al decir que sí, la pregunta ya cuenta.
    fn puede_preguntar(&mut self, bodega: u128) -> bool {
        let callado = self
            .callado_hasta
            .is_some_and(|hasta| Instant::now() < hasta);
        !callado && tomar(&mut self.cupo, bodega, self.arranque.elapsed().as_secs())
    }

    fn recordar(&mut self, codigo: &str, nombre: Option<String>) {
        if self.recordados.len() >= RECORDADOS && !self.recordados.contains_key(codigo) {
            let viejo = self
                .recordados
                .iter()
                .min_by_key(|(_, recordado)| recordado.orden)
                .map(|(codigo, _)| codigo.clone());
            if let Some(viejo) = viejo {
                self.recordados.remove(&viejo);
            }
        }
        let dura = if nombre.is_some() {
            SE_RECUERDA_EL_NOMBRE
        } else {
            SE_RECUERDA_QUE_NO_ESTA
        };
        self.guardados += 1;
        let recordado = Recordado {
            nombre,
            vence: Instant::now() + dura,
            orden: self.guardados,
        };
        self.recordados.insert(codigo.to_owned(), recordado);
    }
}

/// Lo que se supo al preguntar.
enum Contestado {
    /// El nombre, o que no hay uno. Se recuerda.
    Sabido(Option<String>),
    /// Pide que se deje de preguntar un rato.
    Esperar,
    /// No se supo nada. Va lo que se escribe en el registro, sin nada que venga de fuera.
    Fallo(&'static str),
}

/// Las preguntas que van en camino, una por código.
type EnCamino = HashMap<String, Arc<OnceCell<Option<String>>>>;

/// El puesto de un pedido en la pregunta de su código. Al soltarlo, la borra quien sea el último.
struct Pregunta<'a> {
    en_camino: &'a Mutex<EnCamino>,
    codigo: &'a str,
    respuesta: Arc<OnceCell<Option<String>>>,
}

impl Drop for Pregunta<'_> {
    fn drop(&mut self) {
        let mut en_camino = abrir(self.en_camino);
        let es_la_suya = en_camino
            .get(self.codigo)
            .is_some_and(|otra| Arc::ptr_eq(otra, &self.respuesta));
        // Quedan la del mapa y esta: nadie más la espera.
        if es_la_suya && (self.respuesta.initialized() || Arc::strong_count(&self.respuesta) == 2) {
            en_camino.remove(self.codigo);
        }
    }
}

fn abrir<T>(candado: &Mutex<T>) -> MutexGuard<'_, T> {
    candado.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Quien pregunta los nombres, con lo que recuerda.
pub(crate) struct Nombres {
    cliente: Client,
    direccion: String,
    memoria: Mutex<Memoria>,
    en_camino: Mutex<EnCamino>,
}

impl Nombres {
    /// `None` si no se puede preguntar: los nombres quedan apagados.
    pub(crate) fn nuevo(fuente: Fuente) -> Option<Self> {
        let cliente = Client::builder()
            .user_agent(format!(
                "MiBodega/{} ({})",
                env!("CARGO_PKG_VERSION"),
                fuente.contacto
            ))
            .redirect(redirect::Policy::none())
            .no_proxy()
            .timeout(PLAZO)
            .build();
        let Ok(cliente) = cliente else {
            eprintln!("Fallo: no se pudo preparar la consulta de nombres, quedan apagados");
            return None;
        };
        Some(Self {
            cliente,
            direccion: fuente.direccion,
            memoria: Mutex::new(Memoria {
                recordados: HashMap::new(),
                guardados: 0,
                cupo: Cupo::default(),
                arranque: Instant::now(),
                callado_hasta: None,
            }),
            en_camino: Mutex::default(),
        })
    }

    /// El nombre de ese código: de memoria o preguntando. Quienes piden el mismo código a la vez
    /// comparten una sola pregunta.
    async fn de(&self, bodega: u128, codigo: &str) -> Option<String> {
        if let Some(recordado) = abrir(&self.memoria).recordado(codigo) {
            return recordado;
        }
        let respuesta = Arc::clone(abrir(&self.en_camino).entry(codigo.to_owned()).or_default());
        let pregunta = Pregunta {
            en_camino: &self.en_camino,
            codigo,
            respuesta,
        };
        let sabido = pregunta
            .respuesta
            .get_or_try_init(|| async {
                {
                    let mut memoria = abrir(&self.memoria);
                    // Pudo llegar mientras se esperaba el puesto.
                    if let Some(recordado) = memoria.recordado(codigo) {
                        return Ok(recordado);
                    }
                    // Sin cupo no se comparte: el de otra bodega puede alcanzar.
                    if !memoria.puede_preguntar(bodega) {
                        return Err(());
                    }
                }
                Ok(self.preguntar_y_anotar(codigo).await)
            })
            .await;
        sabido.ok().cloned().flatten()
    }

    async fn preguntar_y_anotar(&self, codigo: &str) -> Option<String> {
        match self.preguntar(codigo).await {
            Contestado::Sabido(nombre) => {
                abrir(&self.memoria).recordar(codigo, nombre.clone());
                nombre
            }
            Contestado::Esperar => {
                abrir(&self.memoria).callado_hasta = Some(Instant::now() + PAUSA);
                eprintln!("Fallo: Open Food Facts pide esperar");
                None
            }
            Contestado::Fallo(que) => {
                eprintln!("Fallo: {que}");
                None
            }
        }
    }

    async fn preguntar(&self, codigo: &str) -> Contestado {
        const SIN_RESPUESTA: &str = "Open Food Facts no contestó";
        let direccion = format!(
            "{}/api/v3.6/product/{codigo}?fields=code,product_name_es,product_name,brands,quantity",
            self.direccion
        );
        let pedido = self
            .cliente
            .get(direccion)
            .header(header::ACCEPT, "application/json");
        let Ok(mut respuesta) = pedido.send().await else {
            return Contestado::Fallo(SIN_RESPUESTA);
        };
        match respuesta.status() {
            StatusCode::OK => {}
            // 302: está en otra lista, la de cosmética por ejemplo.
            StatusCode::NOT_FOUND | StatusCode::FOUND => return Contestado::Sabido(None),
            StatusCode::FORBIDDEN
            | StatusCode::TOO_MANY_REQUESTS
            | StatusCode::SERVICE_UNAVAILABLE => return Contestado::Esperar,
            _ => return Contestado::Fallo("Open Food Facts contestó con un error"),
        }
        let mut cuerpo = Vec::new();
        loop {
            match respuesta.chunk().await {
                Ok(Some(trozo)) if cuerpo.len() + trozo.len() <= RESPUESTA_MAXIMA => {
                    cuerpo.extend_from_slice(&trozo);
                }
                Ok(Some(_)) => return Contestado::Fallo("Open Food Facts contestó demasiado"),
                Ok(None) => break,
                Err(_) => return Contestado::Fallo(SIN_RESPUESTA),
            }
        }
        leer(&cuerpo, codigo).map_or(
            Contestado::Fallo("Open Food Facts contestó algo que no se entiende"),
            Contestado::Sabido,
        )
    }
}

/// El nombre que trae una respuesta. `None` si no es la de ese código.
fn leer(cuerpo: &[u8], codigo: &str) -> Option<Option<String>> {
    let respuesta: Value = serde_json::from_slice(cuerpo).ok()?;
    if respuesta.get("code")?.as_str()? != codigo {
        return None;
    }
    let campo = |nombre: &str| respuesta.get("product")?.get(nombre)?.as_str();
    let nombre = nombre_de_fuera(DeFuera {
        en_espanol: campo("product_name_es"),
        general: campo("product_name"),
        marcas: campo("brands"),
        cantidad: campo("quantity"),
    });
    Some(nombre.map(|nombre| nombre.texto().to_owned()))
}

/// El nombre de un producto de fábrica, según Open Food Facts. Nunca frena: si no se sabe, `null`.
#[utoipa::path(
    get,
    path = "/v1/nombres/{codigo}",
    operation_id = "buscar_nombre",
    tag = "productos",
    security(("sesion" = [])),
    params(
        ("codigo" = String, Path, example = "7750000000014",
            description = "De 8, 12 o 13 cifras, con su dígito de control")
    ),
    responses(
        (status = 200, description = "El nombre, o `null`: no está, no contestó, está apagado, se pasó un tope, o el código lo creó una tienda", body = NombreEncontrado),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 422, description = "codigo_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn buscar(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    codigo: Result<Path<String>, PathRejection>,
) -> Result<Json<NombreEncontrado>, Fallo> {
    let bodega = sesion?.quien.bodega;
    // Uno que ni se puede leer es un código mal escrito: esta ruta no da 400.
    let codigo = codigo
        .ok()
        .and_then(|Path(texto)| Codigo::leer(&texto))
        .ok_or(CodigoError::CodigoInvalido)?;
    // Uno que creó una tienda no está en ninguna lista de fuera.
    let nombre = match &estado.nombres {
        Some(nombres) if !codigo.es_de_tienda() => {
            let pregunta = nombres.de(bodega.as_u128(), codigo.cifras());
            timeout(PLAZO_DEL_PEDIDO, pregunta).await.ok().flatten()
        }
        _ => None,
    };
    Ok(Json(NombreEncontrado { nombre }))
}
