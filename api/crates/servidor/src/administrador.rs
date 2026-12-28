//! La orden que crea o renueva al administrador (`valores.md` de la 020, «La cuenta del
//! administrador»). Hasta que la persona escribe un código correcto, la base no cambia.

use std::io::{BufRead, Write};
use std::sync::Arc;

use datos::{NuevoAdministrador, guardar_administrador, hay_administrador};
use secrecy::{ExposeSecret, SecretString};
use totp_rs::Secret;

use crate::codigos::{paso_del_codigo, semilla};
use crate::fallo::{Fallo, a_tiempo};
use crate::pines::{Espera, Pines, limite_de_espera};

/// 32 signos que no se confunden: cada uno lleva 5 bits.
const SIGNOS: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
const VECES: usize = 3;
const PIDE_EL_CODIGO: &str = "Agrega la clave en tu app y escribe el código de 6 números que ves:";
const NADA_GUARDADO: &str = "No se guardó nada. Corre la orden otra vez.";

/// Por qué no se guardó nada. Lo que hay que decirle a la persona ya se escribió en `salida`.
#[derive(Debug, PartialEq, Eq)]
pub enum NoSeGuardo {
    UsuarioInvalido,
    /// Tres códigos malos, o nadie que escriba.
    SinCodigo,
    /// La base, la clave del servidor o la terminal fallaron.
    Fallo,
}

impl From<std::io::Error> for NoSeGuardo {
    fn from(_: std::io::Error) -> Self {
        Self::Fallo
    }
}

/// De 3 a 20 letras minúsculas sin tilde, o números.
pub(crate) fn sirve_de_usuario(texto: &str) -> bool {
    (3..=20).contains(&texto.len())
        && texto
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// La contraseña como se cifra: sin espacios ni guiones, y en minúsculas.
pub(crate) fn limpiar_contrasena(texto: &str) -> SecretString {
    let limpia: String = texto
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    limpia.to_lowercase().into()
}

/// El código sin espacios.
pub(crate) fn limpiar_codigo(texto: &str) -> SecretString {
    let limpio: String = texto.chars().filter(|c| !c.is_whitespace()).collect();
    limpio.into()
}

/// Una contraseña al azar, en grupos de 5 signos.
fn contrasena_nueva() -> Result<SecretString, getrandom::Error> {
    let mut azar = [0; 20];
    getrandom::fill(&mut azar)?;
    let signos = azar.map(|byte| char::from(SIGNOS[usize::from(byte % 32)]));
    let grupos: Vec<String> = signos
        .chunks(5)
        .map(|grupo| grupo.iter().collect())
        .collect();
    Ok(grupos.join("-").into())
}

/// La clave para la app de códigos, en grupos de 4.
fn llave(semilla: [u8; 20]) -> SecretString {
    let letras: Vec<char> = Secret::from(semilla).to_base32().chars().collect();
    let grupos: Vec<String> = letras
        .chunks(4)
        .map(|grupo| grupo.iter().collect())
        .collect();
    grupos.join(" ").into()
}

/// Lee códigos hasta que uno es correcto, y da su paso. `None` tras tres malos, o si nadie escribe.
fn probar_codigos(
    semilla: &[u8; 20],
    mut entrada: impl BufRead,
    salida: &mut impl Write,
    ahora: impl Fn() -> u64,
) -> std::io::Result<Option<i64>> {
    for _ in 0..VECES {
        writeln!(salida, "{PIDE_EL_CODIGO}")?;
        salida.flush()?;
        let mut linea = String::new();
        // Una terminal que falla es una donde nadie escribe.
        if entrada.read_line(&mut linea).unwrap_or(0) == 0 {
            return Ok(None);
        }
        let codigo = limpiar_codigo(&linea);
        let paso = paso_del_codigo(semilla, codigo.expose_secret(), ahora());
        if paso.is_some() {
            return Ok(paso);
        }
    }
    Ok(None)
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
    mut salida: impl Write,
    ahora: impl Fn() -> u64,
) -> Result<(), NoSeGuardo> {
    if !sirve_de_usuario(usuario) {
        writeln!(
            salida,
            "El usuario lleva de 3 a 20 letras minúsculas o números, sin espacios ni tildes."
        )?;
        return Err(NoSeGuardo::UsuarioInvalido);
    }
    match preguntar_y_guardar(usuario, clave, base, entrada, &mut salida, ahora).await {
        Ok(()) => {
            writeln!(salida, "Listo. Ya puedes entrar al panel.")?;
            Ok(salida.flush()?)
        }
        Err(por_que) => {
            // Si la terminal ya no está, no hay a quién decírselo.
            let _ = writeln!(salida, "{NADA_GUARDADO}");
            Err(por_que)
        }
    }
}

async fn preguntar_y_guardar(
    usuario: &str,
    clave: SecretString,
    base: &SecretString,
    entrada: impl BufRead,
    salida: &mut impl Write,
    ahora: impl Fn() -> u64,
) -> Result<(), NoSeGuardo> {
    // Lo que falló va al registro, sin datos de nadie.
    let fallo = |_: Fallo| NoSeGuardo::Fallo;
    let clave = Arc::new(clave);
    let pines = Pines::nuevo(Arc::clone(&clave))
        .map_err(|corta| fallo(Fallo::interno(&corta.to_string())))?;
    if a_tiempo(hay_administrador(base, usuario))
        .await
        .map_err(fallo)?
    {
        writeln!(
            salida,
            "Ese usuario ya existe. Al terminar, su contraseña y su app de códigos de antes dejan de \
             servir, y se cierran sus sesiones."
        )?;
    }
    let sin_azar = |_| fallo(Fallo::interno("el sistema no dio bytes al azar"));
    let contrasena = contrasena_nueva().map_err(sin_azar)?;
    let mut sal = [0; 16];
    getrandom::fill(&mut sal).map_err(sin_azar)?;
    let semilla = semilla(&clave, &sal);
    writeln!(salida, "Usuario:     {usuario}")?;
    writeln!(salida, "Contraseña:  {}", contrasena.expose_secret())?;
    writeln!(
        salida,
        "Clave para tu app de códigos (tipo: basada en la hora):"
    )?;
    writeln!(salida, "             {}", llave(semilla).expose_secret())?;
    writeln!(
        salida,
        "Guarda la contraseña donde solo tú la veas. No se vuelve a mostrar."
    )?;
    let paso = probar_codigos(&semilla, entrada, salida, ahora)?.ok_or(NoSeGuardo::SinCodigo)?;

    let espera = Espera {
        reservado: false,
        limite: limite_de_espera(),
    };
    let limpia = limpiar_contrasena(contrasena.expose_secret());
    let clave_hash = pines.cifrar(limpia.expose_secret(), espera).await;
    let nuevo = NuevoAdministrador {
        usuario,
        clave_hash: &clave_hash.map_err(fallo)?,
        sal,
        paso,
    };
    a_tiempo(guardar_administrador(base, nuevo))
        .await
        .map_err(fallo)?;
    Ok(())
}
