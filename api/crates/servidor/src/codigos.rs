//! Los códigos de 6 cifras de la app del administrador (TOTP, RFC 6238; ADR 0014). La clave no se
//! guarda: sale de la clave del servidor y de la sal de su cuenta.
//!
//! Y los de 12 con que un dueño crea su PIN (ADR 0015): al azar, y se guarda solo su huella.

use std::time::{SystemTime, UNIX_EPOCH};

use datos::Huella;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use totp_rs::Builder;
use uuid::Uuid;

/// Cuántos códigos de PIN hay: 12 cifras.
const CODIGOS_DE_PIN: u64 = 1_000_000_000_000;

/// La clave de los códigos: los primeros 20 bytes de `SHA-256(clave | "|totp|" | sal)`.
pub fn semilla(clave: &SecretString, sal: &[u8; 16]) -> [u8; 20] {
    let huella: [u8; 32] = Sha256::new()
        .chain_update(clave.expose_secret())
        .chain_update("|totp|")
        .chain_update(sal)
        .finalize()
        .into();
    let mut semilla = [0; 20];
    semilla.copy_from_slice(&huella[..20]);
    semilla
}

/// De qué paso de 30 segundos es `codigo`, si vale a esa hora: el de ahora, el anterior o el que
/// sigue. `ahora` son segundos desde 1970. No sabe si ya se usó: eso lo dice la base.
pub fn paso_del_codigo(semilla: &[u8; 20], codigo: &str, ahora: u64) -> Option<i64> {
    // SHA-1, 6 cifras, 30 segundos y un paso a cada lado. Compara en tiempo constante.
    let app = Builder::new().with_secret(*semilla).build().ok()?;
    i64::try_from(app.check(codigo, ahora)?).ok()
}

/// Las 12 cifras que salen de los 40 bits de arriba de `azar`. `None` si el número no cabe en 12 cifras y
/// hay que sortear otra vez: con el resto de una división, unos códigos saldrían más que otros.
pub fn codigo_de_pin(azar: u64) -> Option<SecretString> {
    let numero = azar >> 24;
    (numero < CODIGOS_DE_PIN).then(|| format!("{numero:012}").into())
}

/// 12 cifras al azar para crear un PIN.
pub(crate) fn codigo_de_pin_nuevo() -> Result<SecretString, getrandom::Error> {
    loop {
        if let Some(codigo) = codigo_de_pin(getrandom::u64()?) {
            return Ok(codigo);
        }
    }
}

/// Lo que guarda la base en lugar del código de esa persona. Lo que no son 12 cifras da una huella que no
/// es la de ninguno: no hace falta revisarlo aparte.
pub(crate) fn huella_de_codigo(clave: &SecretString, persona: Uuid, codigo: &str) -> Huella {
    Sha256::new()
        .chain_update(clave.expose_secret())
        .chain_update(format!("|codigo_de_pin|{persona}|"))
        .chain_update(codigo)
        .finalize()
        .into()
}

/// La hora de este servidor: la que se le pasa a [`paso_del_codigo`].
pub fn segundos_desde_1970() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |desde| desde.as_secs())
}
