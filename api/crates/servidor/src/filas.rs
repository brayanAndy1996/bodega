//! Filas de espera en memoria, donde los pedidos pasan de uno en uno.
//!
//! Primero se toma la de la conexión, para que quien manda cientos a la vez solo se demore a sí
//! mismo; después la del número, para que ocho aciertos a la vez no llenen su tope antes de que
//! se devuelva ninguno. Siempre en ese orden: al revés, dos pedidos se esperarían uno al otro.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use contratos::CodigoError;
use dominio::acceso::Celular;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::{Instant, timeout_at};
use uuid::Uuid;

use crate::conexion::Conexion;
use crate::fallo::Fallo;

/// De quién es la fila. Los celulares conocidos hacen una aparte de los demás.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Nombre {
    Conexion {
        direccion: String,
        conocido: bool,
    },
    Numero {
        cifras: String,
        conocido: bool,
    },
    /// Lo que guarda, que si no ocuparía todas las conexiones esperando el mismo candado.
    Bodega(Uuid),
    /// Sus resúmenes, aparte de lo que guarda: no frenan una venta.
    Resumen(Uuid),
    /// Cambiar un PIN y cerrar un celular, aparte de lo que guarda: así el dueño corta un celular
    /// robado que vende sin parar.
    Accesos(Uuid),
    /// Sus etiquetas, aparte de lo que guarda: no frenan una venta.
    Etiquetas(Uuid),
    /// Poner y quitar fotos, aparte de lo que guarda: esperan al disco y no frenan una venta.
    Fotos(Uuid),
    /// Ver fotos, aparte de ponerlas.
    VerFotos(Uuid),
    /// Lo que pide un administrador, para que el panel no ocupe las conexiones de las ventas.
    Panel(Uuid),
}

/// Solo están las filas con algún pedido en curso.
#[derive(Clone, Default)]
pub(crate) struct Filas(Arc<Mutex<HashMap<Nombre, Arc<Semaphore>>>>);

/// Un puesto en una fila. Al soltarlo pasa el siguiente, y el último borra la fila.
pub(crate) struct Fila {
    filas: Filas,
    nombre: Nombre,
    puerta: Arc<Semaphore>,
    paso: Option<OwnedSemaphorePermit>,
}

impl Filas {
    pub(crate) async fn de_conexion(
        &self,
        conexion: &Conexion,
        conocido: bool,
        limite: Instant,
    ) -> Result<Fila, Fallo> {
        let direccion = conexion.texto().to_owned();
        let nombre = Nombre::Conexion {
            direccion,
            conocido,
        };
        self.tomar(nombre, limite).await
    }

    pub(crate) async fn de_numero(
        &self,
        celular: &Celular,
        conocido: bool,
        limite: Instant,
    ) -> Result<Fila, Fallo> {
        let cifras = celular.cifras().to_owned();
        self.tomar(Nombre::Numero { cifras, conocido }, limite)
            .await
    }

    pub(crate) async fn de_bodega(&self, bodega: Uuid, limite: Instant) -> Result<Fila, Fallo> {
        self.tomar(Nombre::Bodega(bodega), limite).await
    }

    pub(crate) async fn de_resumen(&self, bodega: Uuid, limite: Instant) -> Result<Fila, Fallo> {
        self.tomar(Nombre::Resumen(bodega), limite).await
    }

    pub(crate) async fn de_accesos(&self, bodega: Uuid, limite: Instant) -> Result<Fila, Fallo> {
        self.tomar(Nombre::Accesos(bodega), limite).await
    }

    pub(crate) async fn de_etiquetas(&self, bodega: Uuid, limite: Instant) -> Result<Fila, Fallo> {
        self.tomar(Nombre::Etiquetas(bodega), limite).await
    }

    pub(crate) async fn de_fotos(&self, bodega: Uuid, limite: Instant) -> Result<Fila, Fallo> {
        self.tomar(Nombre::Fotos(bodega), limite).await
    }

    pub(crate) async fn de_ver_fotos(&self, bodega: Uuid, limite: Instant) -> Result<Fila, Fallo> {
        self.tomar(Nombre::VerFotos(bodega), limite).await
    }

    pub(crate) async fn de_panel(
        &self,
        administrador: Uuid,
        limite: Instant,
    ) -> Result<Fila, Fallo> {
        self.tomar(Nombre::Panel(administrador), limite).await
    }

    pub(crate) async fn tomar_las_dos(
        &self,
        conexion: &Conexion,
        celular: &Celular,
        conocido: bool,
        limite: Instant,
    ) -> Result<Vec<Fila>, Fallo> {
        let primera = self.de_conexion(conexion, conocido, limite).await?;
        let segunda = self.de_numero(celular, conocido, limite);
        let segunda = con_filas(std::slice::from_ref(&primera), segunda).await?;
        Ok(vec![primera, segunda])
    }

    /// Espera su lugar en la fila hasta `limite`.
    async fn tomar(&self, nombre: Nombre, limite: Instant) -> Result<Fila, Fallo> {
        let puerta = Arc::clone(
            self.abrir()
                .entry(nombre.clone())
                .or_insert_with(|| Arc::new(Semaphore::new(1))),
        );
        // Existe desde antes de esperar: si el pedido se corta, también deja su puesto.
        let mut fila = Fila {
            filas: self.clone(),
            nombre,
            puerta,
            paso: None,
        };
        let paso = timeout_at(limite, Arc::clone(&fila.puerta).acquire_owned())
            .await
            .map_err(|_| CodigoError::NoDisponible)?
            // Quien iba delante cerró la fila.
            .map_err(|_| Fallo::ya_anotado())?;
        fila.paso = Some(paso);
        Ok(fila)
    }

    fn abrir(&self) -> MutexGuard<'_, HashMap<Nombre, Arc<Semaphore>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Corre `tarea` con esas filas tomadas. Si la base falla, a los que esperan detrás les pasaría lo
/// mismo, uno tras otro: se les responde ya. Los que lleguen después hacen una fila nueva.
pub(crate) async fn con_filas<T>(
    filas: &[Fila],
    tarea: impl Future<Output = Result<T, Fallo>>,
) -> Result<T, Fallo> {
    let resultado = tarea.await;
    if resultado.as_ref().is_err_and(|fallo| fallo.interno) {
        filas.iter().for_each(Fila::cerrar);
    }
    resultado
}

impl Fila {
    fn cerrar(&self) {
        self.borrar(&mut self.filas.abrir());
        self.puerta.close();
    }

    /// Si ya se borró, con ese nombre puede haber otra.
    fn borrar(&self, filas: &mut HashMap<Nombre, Arc<Semaphore>>) {
        if filas
            .get(&self.nombre)
            .is_some_and(|puerta| Arc::ptr_eq(puerta, &self.puerta))
        {
            filas.remove(&self.nombre);
        }
    }
}

impl Drop for Fila {
    fn drop(&mut self) {
        self.paso = None;
        let mut filas = self.filas.abrir();
        // Quedan la del mapa y esta: no hay nadie más. Nadie llega mientras el mapa está tomado.
        if Arc::strong_count(&self.puerta) == 2 {
            self.borrar(&mut filas);
        }
        // Se suelta con el mapa todavía tomado: si dos lo hacen a la vez, la última se ve sola.
        self.puerta = Arc::new(Semaphore::const_new(0));
    }
}
