//! Filas de espera en memoria: los pedidos de una misma cuenta pasan de uno en uno. Sin ellas,
//! ocho aciertos a la vez llenarían el tope antes de que se devolviera ninguno.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use contratos::CodigoError;
use dominio::acceso::Celular;
use tokio::sync::{Mutex as Puerta, OwnedMutexGuard};
use tokio::time::{Instant, timeout_at};

use crate::fallo::Fallo;

/// El número, y si es la fila de sus celulares conocidos o la de los demás.
type Nombre = (String, bool);

/// Solo están las filas con algún pedido en curso.
#[derive(Clone, Default)]
pub(crate) struct Filas(Arc<Mutex<HashMap<Nombre, Arc<Puerta<()>>>>>);

/// Un puesto en una fila. Al soltarlo pasa el siguiente, y el último borra la fila.
pub(crate) struct Fila {
    filas: Filas,
    nombre: Nombre,
    puerta: Arc<Puerta<()>>,
    paso: Option<OwnedMutexGuard<()>>,
}

impl Filas {
    /// Espera su lugar en la fila hasta `limite`.
    pub(crate) async fn tomar(
        &self,
        celular: &Celular,
        conocido: bool,
        limite: Instant,
    ) -> Result<Fila, Fallo> {
        let nombre = (celular.cifras().to_owned(), conocido);
        let puerta = Arc::clone(self.abrir().entry(nombre.clone()).or_default());
        // Existe desde antes de esperar: si el pedido se corta, también deja su puesto.
        let mut fila = Fila {
            filas: self.clone(),
            nombre,
            puerta,
            paso: None,
        };
        let paso = timeout_at(limite, Arc::clone(&fila.puerta).lock_owned())
            .await
            .map_err(|_| CodigoError::NoDisponible)?;
        fila.paso = Some(paso);
        Ok(fila)
    }

    fn abrir(&self) -> MutexGuard<'_, HashMap<Nombre, Arc<Puerta<()>>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Fila {
    fn drop(&mut self) {
        self.paso = None;
        let mut filas = self.filas.abrir();
        // Quedan la del mapa y esta: no hay nadie más. Nadie llega mientras el mapa está tomado.
        if Arc::strong_count(&self.puerta) == 2 {
            filas.remove(&self.nombre);
        }
    }
}
