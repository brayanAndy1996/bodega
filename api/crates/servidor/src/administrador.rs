//! La orden que crea o renueva al administrador (`valores.md` de la 020, «La cuenta del
//! administrador»). Hasta que la persona escribe un código correcto, la base no cambia.

use std::io::{BufRead, Write};

use secrecy::SecretString;

/// Por qué no se guardó nada. Lo que hay que decirle a la persona ya se escribió en `salida`.
#[derive(Debug, PartialEq, Eq)]
pub enum NoSeGuardo {
    UsuarioInvalido,
    /// Tres códigos malos, o nadie que escriba.
    SinCodigo,
    /// La base, la clave del servidor o la terminal fallaron.
    Fallo,
}

/// Crea al administrador `usuario`, o le cambia la contraseña y la app de códigos si ya existe.
///
/// `base` es la dirección con el rol `mb_migra`. `ahora` da los segundos desde 1970 cada vez que se
/// mira un código.
pub async fn crear_administrador(
    usuario: &str,
    clave: SecretString,
    base: &SecretString,
    entrada: impl BufRead,
    salida: impl Write,
    ahora: impl Fn() -> u64,
) -> Result<(), NoSeGuardo> {
    let _ = (usuario, clave, base, entrada, salida, ahora());
    todo!("spec 020, B1")
}
