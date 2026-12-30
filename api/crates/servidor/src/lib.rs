//! Rutas de la API de Mi Bodega.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use contratos::{CodigoError, EstadoBase, Salud};
use datos::Base;
use dominio::acceso::Celular;
use secrecy::SecretString;
use tokio::sync::Semaphore;
use tokio::time::Instant;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};
use uuid::Uuid;

use crate::fallo::{Fallo, a_tiempo};
use crate::filas::{Filas, con_filas};
use crate::intentos::Intentos;
use crate::nombres::Nombres;
use crate::panel::{Administra, sin_sesion};
use crate::pines::{Pines, limite_de_espera};

mod acceso;
mod administrador;
mod archivos;
mod ayuda;
mod celulares;
mod clientes;
mod codigos;
mod compras;
mod conexion;
mod etiquetas;
mod fallo;
mod filas;
mod fotos;
mod gastos;
mod hechas;
mod hoja;
mod intentos;
mod marcadas;
mod nombres;
mod pagos;
mod panel;
mod pin_olvidado;
mod pines;
mod productos;
mod resumen;
mod sesion;
mod stock;
mod suscripcion;
mod vendedores;
mod ventas;

pub use administrador::{NoSeGuardo, crear_administrador};
pub use archivos::{Archivos, Carpeta};
pub use codigos::{codigo_de_pin, paso_del_codigo, segundos_desde_1970, semilla};
pub use fotos::rehacer;
pub use nombres::Fuente;

/// Ningún pedido de esta API se acerca a este tamaño.
const CUERPO_MAXIMO: usize = 16 * 1024;

/// Salvo el de vender: una venta de 200 líneas pasa de 20 KB.
const CUERPO_MAXIMO_DE_VENTA: usize = 32 * 1024;

/// Lo que se espera a que un pedido termine de llegar, con cabecera y cuerpo.
pub const PLAZO_DE_LLEGADA: Duration = Duration::from_secs(10);

/// Hasta cuándo puede seguir llegando un pedido. Lo pone `main`, que sabe cuándo se abrió la
/// conexión.
#[derive(Clone, Copy)]
pub struct Limite(pub Instant);

/// Con quién habla el servidor: el celular o, si lo hay, el proxy de delante. Lo pone `main`,
/// que acepta la conexión. Los pedidos sin este dato comparten una sola cuenta de intentos.
#[derive(Clone, Copy)]
pub struct Extremo(pub IpAddr);

/// Lo que cambia entre desarrollo, pruebas y producción.
pub struct Ajustes {
    /// Clave que se mezcla con cada PIN. No está en la base: si se pierde, ningún PIN sirve.
    pub clave_pin: SecretString,
    /// Dirección del único proxy al que se le cree `X-Forwarded-For`. Sin proxy, esa cabecera
    /// no se mira.
    pub proxy: Option<IpAddr>,
    /// A quién se le preguntan los nombres. `None` los apaga: no se pregunta nada.
    pub nombres: Option<Fuente>,
    /// Dónde se guardan las fotos.
    pub archivos: Arc<dyn Archivos>,
    /// El WhatsApp de quien alquila la app, que ve cualquiera. `None` si no se configuró.
    pub contacto: Option<Celular>,
}

/// La clave de los PIN tiene menos de 32 bytes.
#[derive(Debug)]
pub struct ClaveCorta;

impl std::fmt::Display for ClaveCorta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("la clave de los PIN debe tener 32 caracteres o más")
    }
}

impl std::error::Error for ClaveCorta {}

#[derive(Clone)]
struct Estado {
    base: Base,
    filas: Filas,
    intentos: Intentos,
    pines: Pines,
    proxy: Option<IpAddr>,
    /// Los turnos para dibujar etiquetas, de todo el servidor.
    dibujos: Arc<Semaphore>,
    /// `None` si no se preguntan nombres.
    nombres: Option<Arc<Nombres>>,
    archivos: Arc<dyn Archivos>,
    /// Los turnos para rehacer fotos y para usar el disco, de todo el servidor.
    rehechas: Arc<Semaphore>,
    disco: Arc<Semaphore>,
    contacto: Option<Celular>,
}

impl Estado {
    /// Corre `tarea`, que guarda algo de esa bodega, cuando le toque su turno. La base igual las
    /// pasaría de una en una: así esperan sin ocupar una conexión que otra bodega necesita.
    async fn en_su_turno<T>(
        &self,
        bodega: Uuid,
        tarea: impl Future<Output = Result<T, datos::Error>>,
    ) -> Result<T, Fallo> {
        self.en_su_turno_hasta(bodega, limite_de_espera(), tarea)
            .await
    }

    /// Lo mismo, para quien ya venía esperando en otra fila.
    async fn en_su_turno_hasta<T>(
        &self,
        bodega: Uuid,
        limite: Instant,
        tarea: impl Future<Output = Result<T, datos::Error>>,
    ) -> Result<T, Fallo> {
        let fila = self.filas.de_bodega(bodega, limite).await?;
        con_filas(std::slice::from_ref(&fila), a_tiempo(tarea)).await
    }

    /// Como [`Estado::en_su_turno`], para cambiar un PIN o cerrar un celular: no esperan detrás de
    /// las ventas. La base los ordena con su candado, y ahí solo esperan a la que está entrando.
    async fn en_turno_de_accesos<T>(
        &self,
        bodega: Uuid,
        tarea: impl Future<Output = Result<T, datos::Error>>,
    ) -> Result<T, Fallo> {
        let fila = self.filas.de_accesos(bodega, limite_de_espera()).await?;
        con_filas(std::slice::from_ref(&fila), a_tiempo(tarea)).await
    }
}

impl Estado {
    /// Corre `tarea`, que pide un administrador, cuando le toque: lo suyo va de uno en uno, y lo que
    /// cambia una bodega hace además la fila de accesos de esa. La espera es una sola para las dos.
    ///
    /// Al tomar el turno se mira otra vez su sesión: mientras tanto pudo cerrarse. Lo que cambia una
    /// bodega la mira además al guardar ([`datos::DesdeElPanel`]).
    async fn en_turno_del_panel<T>(
        &self,
        administra: Administra,
        bodega: Option<Uuid>,
        tarea: impl Future<Output = Result<T, datos::Error>>,
    ) -> Result<T, Fallo> {
        let limite = limite_de_espera();
        let de_panel = self.filas.de_panel(administra.quien.administrador, limite);
        let mut filas = vec![de_panel.await?];
        if let Some(bodega) = bodega {
            let de_accesos = self.filas.de_accesos(bodega, limite);
            filas.push(con_filas(&filas, de_accesos).await?);
        }
        // Un solo plazo para las dos.
        let si_sigue_abierta = async {
            let abierta = self.base.sesion_del_panel(&administra.huella).await?;
            if abierta.is_none() {
                return Ok(None);
            }
            match tarea.await {
                Err(error) if datos::se_cerro_el_panel(&error) => Ok(None),
                hecho => hecho.map(Some),
            }
        };
        let hecho = con_filas(&filas, a_tiempo(si_sigue_abierta)).await?;
        hecho.ok_or_else(sin_sesion)
    }
}

/// Dice si el servidor está vivo y si la base de datos responde.
#[utoipa::path(
    get,
    path = "/v1/salud",
    operation_id = "salud",
    tag = "sistema",
    responses(
        (status = 200, description = "El servidor y la base responden", body = Salud),
        (status = 503, description = "El servidor vive, pero la base no responde", body = Salud)
    )
)]
async fn salud(State(estado): State<Estado>) -> (StatusCode, Json<Salud>) {
    let (codigo, base) = if estado.base.responde().await {
        (StatusCode::OK, EstadoBase::Responde)
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, EstadoBase::NoResponde)
    };
    let version = env!("CARGO_PKG_VERSION").to_owned();
    (codigo, Json(Salud { base, version }))
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Mi Bodega",
        description = "API de Mi Bodega",
        version = "0.1.0"
    ),
    paths(
        salud,
        acceso::registrar,
        acceso::ingresar,
        acceso::salir,
        acceso::cambiar_pin,
        ayuda::ver,
        pin_olvidado::crear,
        celulares::ver,
        celulares::cerrar,
        suscripcion::ver,
        vendedores::ver,
        vendedores::agregar,
        vendedores::dar_codigo,
        vendedores::quitar,
        productos::listar,
        productos::guardar,
        fotos::poner,
        fotos::quitar,
        fotos::ver,
        etiquetas::crear,
        nombres::buscar,
        stock::ver_como_dueno,
        stock::guardar_como_dueno,
        stock::recibir,
        stock::recibir_como_dueno,
        stock::corregir,
        ventas::vender,
        marcadas::listar,
        marcadas::revisar,
        hechas::listar,
        hechas::ver,
        hechas::anular,
        resumen::ver,
        resumen::ver_como_dueno,
        gastos::ver,
        gastos::anotar,
        gastos::quitar,
        gastos::ver_compras,
        compras::completar,
        compras::anular,
        clientes::listar,
        clientes::crear,
        clientes::corregir,
        clientes::cuenta,
        pagos::pagar,
        pagos::anular,
        panel::ingresar,
        panel::salir,
        panel::buscar,
        panel::ver,
        panel::activar,
        panel::deshacer,
        panel::crear_codigo_de_pin,
        panel::liberar_numero
    ),
    modifiers(&Seguridad)
)]
struct Api;

struct Seguridad;

impl Modify for Seguridad {
    fn modify(&self, api: &mut utoipa::openapi::OpenApi) {
        let esquema = HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build();
        let del_panel = HttpBuilder::new()
            .scheme(HttpAuthScheme::Bearer)
            .description(Some(
                "El token de `POST /v1/panel/sesiones`. El de una bodega no sirve aquí, ni este allá.",
            ))
            .build();
        let componentes = api.components.get_or_insert_default();
        componentes.add_security_scheme("sesion", SecurityScheme::Http(esquema));
        componentes.add_security_scheme("panel", SecurityScheme::Http(del_panel));
    }
}

/// Crear un código de PIN y liberar un número: la ruta lo dice todo.
fn no_lleva_cuerpo(ruta: &str) -> bool {
    ruta.starts_with("/v1/panel/bodegas/")
        && (ruta.ends_with("/codigos-de-pin") || ruta.ends_with("/liberacion"))
}

fn es_un_objeto(cuerpo: &[u8]) -> bool {
    cuerpo.trim_ascii_start().starts_with(b"{")
}

/// Nada, o `{}`.
fn es_vacio(cuerpo: &[u8]) -> bool {
    let cuerpo = cuerpo.trim_ascii();
    let adentro = cuerpo
        .strip_prefix(b"{")
        .and_then(|resto| resto.strip_suffix(b"}"));
    adentro.unwrap_or(cuerpo).trim_ascii().is_empty()
}

/// Lee el cuerpo entero antes de atender el pedido, con tope de tamaño y de tiempo. Lo que se
/// tarde después, por ejemplo esperando turno para un PIN, no cuenta.
///
/// En las rutas con cuerpo tiene que ser un objeto: serde también llenaría un tipo con una lista sin
/// nombres. En las dos del panel que no llevan, nada o un objeto vacío. Las demás no lo miran.
async fn recibir_cuerpo(pedido: Request, siguiente: Next) -> Response {
    let (cabecera, cuerpo) = pedido.into_parts();
    let lleva_cuerpo = matches!(cabecera.method, Method::POST | Method::PUT);
    let ruta = cabecera.uri.path();
    let sirve = if no_lleva_cuerpo(ruta) {
        es_vacio
    } else {
        es_un_objeto
    };
    let es_de_venta = ruta
        .strip_prefix("/v1/ventas/")
        .is_some_and(|id| !id.contains('/'));
    let tope = if es_de_venta {
        CUERPO_MAXIMO_DE_VENTA
    } else {
        CUERPO_MAXIMO
    };
    let limite = cabecera
        .extensions
        .get::<Limite>()
        .map_or_else(|| Instant::now() + PLAZO_DE_LLEGADA, |limite| limite.0);
    match tokio::time::timeout_at(limite, to_bytes(cuerpo, tope)).await {
        Ok(Ok(cuerpo)) if lleva_cuerpo && !sirve(&cuerpo) => {
            Fallo::from(CodigoError::PedidoInvalido).into_response()
        }
        Ok(Ok(cuerpo)) => {
            let pedido = Request::from_parts(cabecera, Body::from(cuerpo));
            siguiente.run(pedido).await
        }
        Ok(Err(_)) => Fallo::from(CodigoError::PedidoInvalido).into_response(),
        Err(_) => Fallo::from(CodigoError::NoDisponible).into_response(),
    }
}

/// Lo que responde el panel, bueno o malo, no se guarda en el navegador.
async fn sin_guardar(pedido: Request, siguiente: Next) -> Response {
    let es_del_panel = pedido.uri().path().starts_with("/v1/panel/");
    let mut respuesta = siguiente.run(pedido).await;
    if es_del_panel {
        let no = HeaderValue::from_static("no-store");
        respuesta.headers_mut().insert(header::CACHE_CONTROL, no);
    }
    respuesta
}

/// Todas las rutas del servidor.
pub fn rutas(base: Base, ajustes: Ajustes) -> Result<Router, ClaveCorta> {
    let clave = Arc::new(ajustes.clave_pin);
    let estado = Estado {
        intentos: Intentos::nuevo(base.clone(), Arc::clone(&clave)),
        base,
        filas: Filas::default(),
        pines: Pines::nuevo(clave)?,
        proxy: ajustes.proxy,
        dibujos: Arc::new(Semaphore::new(etiquetas::DIBUJOS_A_LA_VEZ)),
        nombres: ajustes.nombres.and_then(Nombres::nuevo).map(Arc::new),
        archivos: ajustes.archivos,
        rehechas: Arc::new(Semaphore::new(fotos::REHECHAS_A_LA_VEZ)),
        disco: Arc::new(Semaphore::new(fotos::EN_EL_DISCO_A_LA_VEZ)),
        contacto: ajustes.contacto,
    };
    Ok(Router::new()
        .route("/v1/salud", get(salud))
        .route("/v1/bodegas/{bodega_id}", put(acceso::registrar))
        .route("/v1/sesiones", post(acceso::ingresar))
        .route("/v1/sesiones/actual", delete(acceso::salir))
        .route("/v1/pin", put(acceso::cambiar_pin))
        .route("/v1/pin/olvidado", post(pin_olvidado::crear))
        .route("/v1/ayuda", get(ayuda::ver))
        .route("/v1/dueno/celulares", get(celulares::ver))
        .route(
            "/v1/dueno/celulares/{celular_id}",
            delete(celulares::cerrar),
        )
        .route("/v1/dueno/suscripcion", get(suscripcion::ver))
        .route("/v1/dueno/vendedores", get(vendedores::ver))
        .route(
            "/v1/dueno/vendedores/{vendedor_id}",
            put(vendedores::agregar).delete(vendedores::quitar),
        )
        .route(
            "/v1/dueno/vendedores/{vendedor_id}/codigos-de-pin",
            post(vendedores::dar_codigo),
        )
        .route("/v1/productos", get(productos::listar))
        .route("/v1/productos/{producto_id}", put(productos::guardar))
        .route(
            "/v1/productos/{producto_id}/foto/{foto_id}",
            delete(fotos::quitar),
        )
        .route("/v1/fotos/{foto_id}", get(fotos::ver))
        .route("/v1/etiquetas", post(etiquetas::crear))
        .route("/v1/nombres/{codigo}", get(nombres::buscar))
        .route(
            "/v1/dueno/productos/{producto_id}",
            get(stock::ver_como_dueno).put(stock::guardar_como_dueno),
        )
        .route("/v1/llegadas/{llegada_id}", put(stock::recibir))
        .route(
            "/v1/dueno/llegadas/{llegada_id}",
            put(stock::recibir_como_dueno),
        )
        .route("/v1/correcciones/{correccion_id}", put(stock::corregir))
        .route("/v1/dueno/ventas-marcadas", get(marcadas::listar))
        .route("/v1/dueno/ventas-marcadas/revision", put(marcadas::revisar))
        .route("/v1/ventas", get(hechas::listar))
        .route(
            "/v1/ventas/{venta_id}",
            get(hechas::ver).put(ventas::vender),
        )
        .route("/v1/ventas/{venta_id}/anulacion", put(hechas::anular))
        .route("/v1/resumen", get(resumen::ver))
        .route("/v1/dueno/resumen", get(resumen::ver_como_dueno))
        .route("/v1/dueno/gastos", get(gastos::ver))
        .route("/v1/dueno/gastos/{gasto_id}", put(gastos::anotar))
        .route("/v1/dueno/gastos/{gasto_id}/anulacion", put(gastos::quitar))
        .route("/v1/dueno/compras", get(gastos::ver_compras))
        .route(
            "/v1/dueno/compras/{compra_id}/pagado",
            put(compras::completar),
        )
        .route(
            "/v1/dueno/compras/{compra_id}/anulacion",
            put(compras::anular),
        )
        .route("/v1/clientes", get(clientes::listar))
        .route("/v1/clientes/{cliente_id}", put(clientes::crear))
        .route("/v1/clientes/{cliente_id}/cuenta", get(clientes::cuenta))
        .route("/v1/dueno/clientes/{cliente_id}", put(clientes::corregir))
        .route(
            "/v1/clientes/{cliente_id}/pagos/{pago_id}",
            put(pagos::pagar),
        )
        .route("/v1/dueno/pagos/{pago_id}/anulacion", put(pagos::anular))
        .route("/v1/panel/sesiones", post(panel::ingresar))
        .route("/v1/panel/sesiones/actual", delete(panel::salir))
        .route("/v1/panel/bodegas/buscar", post(panel::buscar))
        .route("/v1/panel/bodegas/{bodega_id}", get(panel::ver))
        .route(
            "/v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}",
            put(panel::activar).delete(panel::deshacer),
        )
        .route(
            "/v1/panel/bodegas/{bodega_id}/codigos-de-pin",
            post(panel::crear_codigo_de_pin),
        )
        .route(
            "/v1/panel/bodegas/{bodega_id}/liberacion",
            put(panel::liberar_numero),
        )
        .layer(middleware::from_fn(recibir_cuerpo))
        .layer(middleware::from_fn(sin_guardar))
        // Después de las capas: su cuerpo no es JSON, y lo recibe la ruta cuando le toca su turno.
        .route(
            "/v1/productos/{producto_id}/foto/{foto_id}",
            put(fotos::poner),
        )
        .with_state(estado))
}

/// El contenido de `openapi.json`.
pub fn openapi() -> Result<String, impl std::error::Error> {
    Api::openapi().to_pretty_json().map(|json| json + "\n")
}
