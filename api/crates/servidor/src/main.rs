//! `servidor` sirve la API; `servidor migrar` y `servidor openapi` son de mantenimiento.

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::process::ExitCode;

use datos::Base;
use secrecy::SecretString;
use servidor::Ajustes;
use tokio::net::TcpListener;

const USO: &str = "uso: servidor [migrar | openapi [--salida RUTA]]";

type Resultado = Result<(), Box<dyn std::error::Error>>;

#[tokio::main]
async fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    let resultado = match argumentos.as_slice() {
        [] => servir().await,
        ["migrar"] => migrar().await,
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
        datos_de_ejemplo: std::env::var("DATOS_DE_EJEMPLO").is_ok_and(|v| v == "si"),
    };
    let rutas = servidor::rutas(base, ajustes)?;

    let escucha = TcpListener::bind((Ipv4Addr::UNSPECIFIED, puerto)).await?;
    let apagado = senal_de_apagado()?;
    println!("Escuchando en el puerto {puerto}");
    axum::serve(escucha, rutas)
        .with_graceful_shutdown(apagado)
        .await?;
    Ok(())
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

fn escribir_openapi(salida: PathBuf) -> Resultado {
    if let Some(carpeta) = salida.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    std::fs::write(&salida, servidor::openapi()?)?;
    println!("OpenAPI escrito en {}", salida.display());
    Ok(())
}
