//! Cálculo de los PIN con Argon2id y la clave del servidor (ADR 0008).

use std::sync::Arc;
use std::time::Duration;

use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use contratos::CodigoError;
use secrecy::{ExposeSecret, SecretString};
use tokio::sync::Semaphore;
use tokio::time::{Instant, timeout_at};

use crate::ClaveCorta;
use crate::fallo::Fallo;

const CLAVE_MINIMA: usize = 32;
/// Cada cálculo usa 19 MiB: con más de 4 a la vez se acaba la memoria.
const TURNOS_RESERVADOS: usize = 1;
const TURNOS_PARA_EL_RESTO: usize = 3;
/// Lo que espera un pedido como máximo, entre su fila y sus turnos.
const ESPERA_MAXIMA: Duration = Duration::from_secs(5);
/// Se compara contra este cuando no hay cuenta, para tardar lo mismo. Lleva los parámetros de
/// [`Pines::calcular`].
const SENUELO: &str = "$argon2id$v=19$m=19456,t=2,p=1$AAAAAAAAAAAAAAAAAAAAAA\
                       $AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

/// Qué turno toca y hasta cuándo se espera.
#[derive(Clone, Copy)]
pub(crate) struct Espera {
    /// Para celulares conocidos y cambios de PIN: una avalancha de desconocidos no los demora.
    pub(crate) reservado: bool,
    pub(crate) limite: Instant,
}

/// Hasta cuándo puede esperar un pedido que empieza ahora.
pub(crate) fn limite_de_espera() -> Instant {
    Instant::now() + ESPERA_MAXIMA
}

#[derive(Clone)]
pub(crate) struct Pines {
    clave: Arc<SecretString>,
    reservados: Arc<Semaphore>,
    para_el_resto: Arc<Semaphore>,
}

impl Pines {
    pub(crate) fn nuevo(clave: Arc<SecretString>) -> Result<Self, ClaveCorta> {
        if clave.expose_secret().len() < CLAVE_MINIMA {
            return Err(ClaveCorta);
        }
        Ok(Self {
            clave,
            reservados: Arc::new(Semaphore::new(TURNOS_RESERVADOS)),
            para_el_resto: Arc::new(Semaphore::new(TURNOS_PARA_EL_RESTO)),
        })
    }

    /// El PIN listo para guardar, con una sal nueva.
    pub(crate) async fn cifrar(&self, pin: &str, espera: Espera) -> Result<String, Fallo> {
        let pin = pin.to_owned();
        self.calcular(espera, move |argon2| {
            argon2
                .hash_password(pin.as_bytes())
                .map(|hash| hash.to_string())
        })
        .await?
        .map_err(|_| Fallo::interno("no se pudo cifrar un PIN"))
    }

    /// Si `pin` es el guardado. Sin cuenta (`None`) hace el mismo trabajo y da `false`.
    pub(crate) async fn coincide(
        &self,
        pin: &str,
        guardado: Option<&str>,
        espera: Espera,
    ) -> Result<bool, Fallo> {
        let hay_cuenta = guardado.is_some();
        let pin = pin.to_owned();
        let guardado = guardado.unwrap_or(SENUELO).to_owned();
        let igual = self
            .calcular(espera, move |argon2| {
                argon2
                    .verify_password(pin.as_bytes(), guardado.as_str())
                    .is_ok()
            })
            .await?;
        Ok(hay_cuenta && igual)
    }

    /// Corre `tarea` fuera de los hilos que atienden pedidos, cuando haya un turno libre.
    async fn calcular<T: Send + 'static>(
        &self,
        espera: Espera,
        tarea: impl FnOnce(Argon2<'_>) -> T + Send + 'static,
    ) -> Result<T, Fallo> {
        let turnos = if espera.reservado {
            &self.reservados
        } else {
            &self.para_el_resto
        };
        let turno = timeout_at(espera.limite, Arc::clone(turnos).acquire_owned())
            .await
            .map_err(|_| CodigoError::NoDisponible)?
            .map_err(|_| Fallo::interno("no hay turnos para calcular PIN"))?;
        let clave = Arc::clone(&self.clave);
        tokio::task::spawn_blocking(move || {
            // El turno se suelta al terminar el cálculo, aunque el pedido se haya cortado.
            let _turno = turno;
            let argon2 = Argon2::new_with_secret(
                clave.expose_secret().as_bytes(),
                Algorithm::Argon2id,
                Version::V0x13,
                Params::new(19456, 2, 1, None)?,
            )?;
            Ok::<T, argon2::Error>(tarea(argon2))
        })
        .await
        .map_err(|_| Fallo::interno("se interrumpió el cálculo de un PIN"))?
        .map_err(|_| Fallo::interno("Argon2 no aceptó sus parámetros"))
    }
}
