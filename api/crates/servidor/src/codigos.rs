//! Los códigos de 6 cifras de la app del administrador (TOTP, RFC 6238; ADR 0014). La clave no se
//! guarda: sale de la clave del servidor y de la sal de su cuenta.

use secrecy::SecretString;

/// La clave de los códigos: los primeros 20 bytes de `SHA-256(clave | "|totp|" | sal)`.
pub fn semilla(clave: &SecretString, sal: &[u8; 16]) -> [u8; 20] {
    let _ = (clave, sal);
    todo!("spec 020, B1")
}

/// De qué paso de 30 segundos es `codigo`, si vale a esa hora: el de ahora, el anterior o el que
/// sigue. `ahora` son segundos desde 1970. No sabe si ya se usó: eso lo dice la base.
pub fn paso_del_codigo(semilla: &[u8; 20], codigo: &str, ahora: u64) -> Option<i64> {
    let _ = (semilla, codigo, ahora);
    todo!("spec 020, B1")
}
