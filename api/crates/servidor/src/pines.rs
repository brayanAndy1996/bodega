//! Cálculo de los PIN con Argon2id y la clave del servidor (ADR 0008).

use std::sync::Arc;

use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use secrecy::{ExposeSecret, SecretString};
use tokio::sync::Semaphore;

use crate::ClaveCorta;
use crate::fallo::Fallo;

const CLAVE_MINIMA: usize = 32;
/// Cada cálculo usa 19 MiB: con más a la vez se acaba la memoria.
const TURNOS: usize = 4;
/// Se compara contra este cuando no hay cuenta, para tardar lo mismo. Lleva los parámetros de
/// [`Pines::calcular`].
const SENUELO: &str = "$argon2id$v=19$m=19456,t=2,p=1$AAAAAAAAAAAAAAAAAAAAAA\
                       $AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

#[derive(Clone)]
pub(crate) struct Pines {
    clave: Arc<SecretString>,
    turnos: Arc<Semaphore>,
}

impl Pines {
    pub(crate) fn nuevo(clave: SecretString) -> Result<Self, ClaveCorta> {
        if clave.expose_secret().len() < CLAVE_MINIMA {
            return Err(ClaveCorta);
        }
        Ok(Self {
            clave: Arc::new(clave),
            turnos: Arc::new(Semaphore::new(TURNOS)),
        })
    }

    /// El PIN listo para guardar, con una sal nueva.
    pub(crate) async fn cifrar(&self, pin: &str) -> Result<String, Fallo> {
        let pin = pin.to_owned();
        self.calcular(move |argon2| {
            argon2
                .hash_password(pin.as_bytes())
                .map(|hash| hash.to_string())
        })
        .await?
        .map_err(|_| Fallo::interno("no se pudo cifrar un PIN"))
    }

    /// Si `pin` es el guardado. Sin cuenta (`None`) hace el mismo trabajo y da `false`.
    pub(crate) async fn coincide(&self, pin: &str, guardado: Option<&str>) -> Result<bool, Fallo> {
        let hay_cuenta = guardado.is_some();
        let pin = pin.to_owned();
        let guardado = guardado.unwrap_or(SENUELO).to_owned();
        let igual = self
            .calcular(move |argon2| {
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
        tarea: impl FnOnce(Argon2<'_>) -> T + Send + 'static,
    ) -> Result<T, Fallo> {
        let turno = Arc::clone(&self.turnos)
            .acquire_owned()
            .await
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
