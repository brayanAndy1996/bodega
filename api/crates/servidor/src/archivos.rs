//! Las fotos en el disco (ADR 0010 y 0013; spec 019, `valores.md`, «En el disco»).

use std::io;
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
    #[expect(dead_code, reason = "la spec 019 todavía no guarda nada")]
    ruta: PathBuf,
}

impl Carpeta {
    /// Falla si no se puede escribir ahí.
    pub fn abrir(ruta: &Path) -> io::Result<Self> {
        // Mientras la spec 019 no guarde nada, no se prueba: así el servidor arranca como antes.
        Ok(Self {
            ruta: ruta.to_owned(),
        })
    }
}

impl Archivos for Carpeta {
    fn guardar(&self, _bodega: Uuid, _foto: Uuid, _jpeg: &[u8]) -> io::Result<()> {
        todo!("spec 019")
    }

    fn leer(&self, _bodega: Uuid, _foto: Uuid) -> io::Result<Vec<u8>> {
        todo!("spec 019")
    }

    fn dejar_solo(&self, _bodega: Uuid, _en_uso: &[Uuid]) -> io::Result<()> {
        todo!("spec 019")
    }

    fn libre(&self) -> io::Result<u64> {
        todo!("spec 019")
    }
}
