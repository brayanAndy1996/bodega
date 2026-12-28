//! Las fotos en el disco (ADR 0010 y 0013; spec 019, `valores.md`, «En el disco»).

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use uuid::Uuid;

/// Dónde se guardan las fotos. Cada bodega tiene lo suyo aparte.
pub trait Archivos: Send + Sync {
    /// Al volver, la foto ya está entera y a salvo de un corte de luz.
    fn guardar(&self, bodega: Uuid, foto: Uuid, jpeg: &[u8]) -> io::Result<()>;

    /// Da `NotFound` si no está.
    fn leer(&self, bodega: Uuid, foto: Uuid) -> io::Result<Vec<u8>>;

    /// Borra de esa bodega todo lo que no sea una foto de `en_uso`.
    fn dejar_solo(&self, bodega: Uuid, en_uso: &[Uuid]) -> io::Result<()>;

    /// Los bytes que quedan libres.
    fn libre(&self) -> io::Result<u64>;
}

/// Una carpeta del disco: `{carpeta}/{bodega}/{foto}.jpg`.
pub struct Carpeta {
    ruta: PathBuf,
}

impl Carpeta {
    /// Falla si no se puede escribir ahí. No crea la carpeta: así un volumen mal montado se nota.
    pub fn abrir(ruta: &Path) -> io::Result<Self> {
        // Una ruta vacía no existe, pero al agregarle un nombre sería la carpeta de trabajo.
        fs::metadata(ruta)?;
        let prueba = ruta.join(".prueba");
        // Vacío: con el disco lleno hay que arrancar igual, para vender.
        File::create(&prueba)?;
        fs::remove_file(prueba)?;
        Ok(Self {
            ruta: ruta.to_owned(),
        })
    }

    fn de_bodega(&self, bodega: Uuid) -> PathBuf {
        self.ruta.join(bodega.to_string())
    }
}

fn nombre(foto: Uuid) -> String {
    format!("{foto}.jpg")
}

/// Lo que cambió en la lista de esa carpeta queda a salvo de un corte de luz.
fn a_salvo(carpeta: &Path) -> io::Result<()> {
    // En Windows una carpeta no se abre como archivo.
    #[cfg(unix)]
    File::open(carpeta)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = carpeta;
    Ok(())
}

impl Archivos for Carpeta {
    fn guardar(&self, bodega: Uuid, foto: Uuid, jpeg: &[u8]) -> io::Result<()> {
        let carpeta = self.de_bodega(bodega);
        let mut nueva = DirBuilder::new();
        #[cfg(unix)]
        nueva.mode(0o700);
        match nueva.create(&carpeta) {
            Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(error),
            _ => a_salvo(&self.ruta)?,
        }
        let a_medias = carpeta.join(format!("{foto}.tmp"));
        let mut opciones = OpenOptions::new();
        opciones.write(true).create(true).truncate(true);
        #[cfg(unix)]
        opciones.mode(0o600);
        let mut archivo = opciones.open(&a_medias)?;
        archivo.write_all(jpeg)?;
        archivo.sync_all()?;
        fs::rename(a_medias, carpeta.join(nombre(foto)))?;
        a_salvo(&carpeta)
    }

    fn leer(&self, bodega: Uuid, foto: Uuid) -> io::Result<Vec<u8>> {
        fs::read(self.de_bodega(bodega).join(nombre(foto)))
    }

    fn dejar_solo(&self, bodega: Uuid, en_uso: &[Uuid]) -> io::Result<()> {
        let en_uso: HashSet<OsString> = en_uso.iter().map(|foto| nombre(*foto).into()).collect();
        let hay = match fs::read_dir(self.de_bodega(bodega)) {
            // Todavía no puso ninguna.
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            hay => hay?,
        };
        for archivo in hay {
            let archivo = archivo?;
            if !en_uso.contains(&archivo.file_name()) {
                fs::remove_file(archivo.path())?;
            }
        }
        Ok(())
    }

    fn libre(&self) -> io::Result<u64> {
        // Sin lo que el disco reserva para `root`.
        fs4::available_space(&self.ruta)
    }
}
