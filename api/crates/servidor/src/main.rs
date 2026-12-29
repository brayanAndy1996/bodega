//! `servidor` sirve la API; `servidor migrar`, `servidor administrador` y `servidor openapi` son de
//! mantenimiento.

use std::io::ErrorKind::{ConnectionAborted, ConnectionReset};
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use axum::{Extension, Router};
use datos::Base;
use dominio::acceso::Celular;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::GracefulShutdown;
use hyper_util::service::TowerToHyperService;
use secrecy::SecretString;
use servidor::{
    Ajustes, Carpeta, Extremo, Fuente, Limite, NoSeGuardo, PLAZO_DE_LLEGADA, crear_administrador,
    segundos_desde_1970,
};
use tokio::net::TcpListener;
use tokio::time::Instant;

const USO: &str = "uso: servidor [migrar | administrador USUARIO | openapi [--salida RUTA]]";

type Resultado = Result<(), Box<dyn std::error::Error>>;

/// Lo que se espera a los pedidos en curso al apagar. Docker mata el programa a los 10 s.
const PLAZO_DE_APAGADO: Duration = Duration::from_secs(8);

#[tokio::main]
async fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    let resultado = match argumentos.as_slice() {
        [] => servir().await,
        ["migrar"] => migrar().await,
        ["administrador", usuario] => match administrador(usuario).await {
            // La orden ya le dijo a la persona qué pasó.
            Ok(Err(_)) => return ExitCode::FAILURE,
            Ok(Ok(())) => Ok(()),
            Err(error) => Err(error.into()),
        },
        ["openapi"] => escribir_openapi("../cliente/openapi.json".into()),
        ["openapi", "--salida", ruta] => escribir_openapi(ruta.into()),
        _ => Err(USO.into()),
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// La dirección lleva clave fuera de desarrollo: nunca se muestra.
fn direccion(variable: &str) -> Result<SecretString, String> {
    std::env::var(variable)
        .map(SecretString::from)
        .map_err(|_| format!("falta la variable {variable}"))
}

/// Se lee de un archivo: una variable se ve en `docker inspect`.
fn clave_de_los_pin() -> Result<SecretString, String> {
    let ruta =
        std::env::var("CLAVE_PIN_ARCHIVO").map_err(|_| "falta la variable CLAVE_PIN_ARCHIVO")?;
    let clave = std::fs::read_to_string(&ruta)
        .map_err(|error| format!("no se pudo leer {ruta}: {error}"))?;
    Ok(SecretString::from(clave.trim().to_owned()))
}

/// Sin la variable no hay proxy. Mal escrita, no se arranca: todos parecerían un solo celular.
fn proxy_de_confianza() -> Result<Option<IpAddr>, String> {
    match std::env::var("PROXY_DE_CONFIANZA") {
        Ok(texto) => texto
            .parse()
            .map(Some)
            .map_err(|_| "PROXY_DE_CONFIANZA no es una dirección".to_owned()),
        Err(_) => Ok(None),
    }
}

/// Sin la variable, o vacía, no se preguntan nombres. Mal escrita, no se arranca. Su valor no se
/// muestra.
fn fuente_de_nombres() -> Result<Option<Fuente>, String> {
    let sirve = |contacto: &str| {
        (5..=100).contains(&contacto.len())
            && contacto
                .bytes()
                .all(|b| b.is_ascii_graphic() && !matches!(b, b'(' | b')'))
    };
    match std::env::var("NOMBRES_CONTACTO") {
        Err(std::env::VarError::NotPresent) => Ok(None),
        Ok(contacto) if contacto.is_empty() => Ok(None),
        Ok(contacto) if sirve(&contacto) => Ok(Some(Fuente {
            direccion: "https://world.openfoodfacts.org".to_owned(),
            contacto,
        })),
        _ => Err("NOMBRES_CONTACTO no sirve: escribe un correo o una página".to_owned()),
    }
}

/// El WhatsApp de quien alquila la app. Sin la variable, o vacía, no hay. Mal escrito, no se arranca. Su
/// valor no se muestra.
fn contacto() -> Result<Option<Celular>, String> {
    let celular = match std::env::var("CONTACTO_WHATSAPP") {
        Err(std::env::VarError::NotPresent) => return Ok(None),
        Ok(texto) if texto.trim().is_empty() => return Ok(None),
        Ok(texto) => Celular::leer(&texto),
        Err(_) => None,
    };
    celular
        .map(Some)
        .ok_or_else(|| "CONTACTO_WHATSAPP no sirve: escribe un celular de 9 números".to_owned())
}

/// Se prueba a escribir ahí antes de arrancar. Su valor no se muestra.
fn carpeta_de_fotos() -> Result<Carpeta, String> {
    let ruta = std::env::var_os("FOTOS_CARPETA").ok_or("falta la variable FOTOS_CARPETA")?;
    Carpeta::abrir(Path::new(&ruta)).map_err(|_| {
        "FOTOS_CARPETA no sirve: el servidor no puede escribir en esa carpeta".to_owned()
    })
}

async fn servir() -> Resultado {
    let puerto: u16 = match std::env::var("PUERTO") {
        Ok(texto) => texto.parse().map_err(|_| "PUERTO no es un puerto")?,
        Err(_) => 8080,
    };
    let base = Base::perezosa(
        &direccion("DATABASE_URL_TIENDA")?,
        &direccion("DATABASE_URL_PLATAFORMA")?,
    )
    .map_err(|_| "la dirección de la base está mal escrita")?;

    let ajustes = Ajustes {
        clave_pin: clave_de_los_pin()?,
        proxy: proxy_de_confianza()?,
        nombres: fuente_de_nombres()?,
        archivos: Arc::new(carpeta_de_fotos()?),
        contacto: contacto()?,
    };
    let rutas = servidor::rutas(base, ajustes)?;

    let escucha = TcpListener::bind((Ipv4Addr::UNSPECIFIED, puerto)).await?;
    let apagado = senal_de_apagado()?;
    println!("Escuchando en el puerto {puerto}");
    atender(escucha, rutas, apagado).await;
    Ok(())
}

/// Como `axum::serve`, pero con un plazo para que llegue cada pedido y un tope al apagar.
async fn atender(escucha: TcpListener, rutas: Router, apagado: impl Future<Output = ()>) {
    let mut http = http1::Builder::new();
    // Una conexión por pedido: así el plazo cuenta desde que se abre y cubre también la que
    // no envía nada, sin cortar a quien reutiliza una que estuvo quieta.
    http.keep_alive(false)
        .timer(TokioTimer::new())
        .header_read_timeout(PLAZO_DE_LLEGADA);
    let abiertas = GracefulShutdown::new();
    let mut apagado = std::pin::pin!(apagado);
    loop {
        let aceptada = tokio::select! {
            aceptada = escucha.accept() => aceptada,
            () = &mut apagado => break,
        };
        match aceptada {
            Ok((conexion, desde)) => {
                let limite = Limite(Instant::now() + PLAZO_DE_LLEGADA);
                let extremo = Extremo(desde.ip());
                let rutas = rutas.clone().layer(Extension(limite));
                let servicio = TowerToHyperService::new(rutas.layer(Extension(extremo)));
                let conexion = http.serve_connection(TokioIo::new(conexion), servicio);
                // Un error aquí es de esa conexión: el cliente cortó o no llegó a tiempo.
                tokio::spawn(abiertas.watch(conexion));
            }
            // El cliente colgó antes de que se le atendiera: no hay que esperar nada.
            Err(error) if matches!(error.kind(), ConnectionAborted | ConnectionReset) => {}
            // Casi siempre faltan descriptores: se espera a que se libere alguno.
            Err(error) => {
                eprintln!("No se pudo aceptar una conexión: {}", error.kind());
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
    drop(escucha);
    // Lo que no termine a tiempo se corta al salir.
    if tokio::time::timeout(PLAZO_DE_APAGADO, abiertas.shutdown())
        .await
        .is_err()
    {
        eprintln!("Apagado con pedidos sin terminar");
    }
}

/// Termina con SIGTERM (así detiene Docker) o con Ctrl+C.
#[cfg(unix)]
fn senal_de_apagado() -> std::io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut terminar = signal(SignalKind::terminate())?;
    let mut interrumpir = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminar.recv() => {}
            _ = interrumpir.recv() => {}
        }
    })
}

#[cfg(not(unix))]
fn senal_de_apagado() -> std::io::Result<impl Future<Output = ()>> {
    Ok(async {
        // Si no se puede escuchar Ctrl+C, se sigue sirviendo.
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    })
}

async fn migrar() -> Resultado {
    datos::migrar(&direccion("DATABASE_URL_MIGRA")?).await?;
    println!("Base de datos al día");
    Ok(())
}

/// Crea o renueva al administrador, con quien está en la terminal.
async fn administrador(usuario: &str) -> Result<Result<(), NoSeGuardo>, String> {
    let (clave, base) = (clave_de_los_pin()?, direccion("DATABASE_URL_MIGRA")?);
    let (entrada, salida) = (std::io::stdin().lock(), std::io::stdout().lock());
    Ok(crear_administrador(usuario, clave, &base, entrada, salida, segundos_desde_1970).await)
}

fn escribir_openapi(salida: PathBuf) -> Resultado {
    if let Some(carpeta) = salida.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    std::fs::write(&salida, servidor::openapi()?)?;
    println!("OpenAPI escrito en {}", salida.display());
    Ok(())
}
