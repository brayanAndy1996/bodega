//! Los códigos de 6 cifras de la app del administrador (TOTP, RFC 6238; ADR 0014). La clave no se
//! guarda: sale de la clave del servidor y de la sal de su cuenta.

use std::time::{SystemTime, UNIX_EPOCH};

use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use totp_rs::Builder;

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

/// La hora de este servidor: la que se le pasa a [`paso_del_codigo`].
pub fn segundos_desde_1970() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |desde| desde.as_secs())
}
