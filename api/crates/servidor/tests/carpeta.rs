//! Spec 019: las fotos en el disco (`valores.md`, «En el disco»; CA-6, CA-8 y CA-11), con `Carpeta` en una
//! carpeta temporal. Lo que hay se mira con la biblioteca de Rust, no con `leer`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use servidor::{Archivos, Carpeta};
use uuid::Uuid;

const A: Uuid = Uuid::from_u128(0x0b0d_e6a0_0000_4000_8000_0000_0000_000a);
const B: Uuid = Uuid::from_u128(0x0b0d_e6a0_0000_4000_8000_0000_0000_000b);
const X: Uuid = Uuid::from_u128(0xf0_7000_0000_4000_8000_0000_0000_0001);
const Y: Uuid = Uuid::from_u128(0xf0_7000_0000_4000_8000_0000_0000_0002);
const Z: Uuid = Uuid::from_u128(0xf0_7000_0000_4000_8000_0000_0000_0003);

/// Como quedan en el disco, escritos a mano.
const DE_A: &str = "0b0de6a0-0000-4000-8000-00000000000a";
const DE_B: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const FOTO_X: &str = "00f07000-0000-4000-8000-000000000001.jpg";
const FOTO_Y: &str = "00f07000-0000-4000-8000-000000000002.jpg";
const FOTO_Z: &str = "00f07000-0000-4000-8000-000000000003.jpg";

/// Una carpeta vacía para una prueba, que se borra al terminar.
struct Temporal(PathBuf);

impl Temporal {
    fn nueva() -> Self {
        static VAN: AtomicU32 = AtomicU32::new(0);
        let nombre = format!(
            "fotos-{}-{}",
            std::process::id(),
            VAN.fetch_add(1, Ordering::Relaxed)
        );
        let ruta = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nombre);
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    fn abrir(&self) -> Carpeta {
        Carpeta::abrir(&self.0).unwrap()
    }

    fn dentro(&self, partes: &[&str]) -> PathBuf {
        partes.iter().fold(self.0.clone(), |ruta, p| ruta.join(p))
    }

    /// Los nombres que hay ahí, en orden. Nada si la carpeta no está.
    fn hay(&self, partes: &[&str]) -> Vec<String> {
        let Ok(lista) = fs::read_dir(self.dentro(partes)) else {
            return vec![];
        };
        let mut nombres: Vec<String> = lista
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        nombres.sort_unstable();
        nombres
    }

    fn permisos(&self, partes: &[&str]) -> String {
        let modo = fs::metadata(self.dentro(partes)).unwrap().permissions();
        format!("{:o}", modo.mode() & 0o7777)
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// CA-11: prueba a escribir y no deja nada.
#[test]
fn ca_11_abrir_no_deja_nada() {
    let temporal = Temporal::nueva();
    temporal.abrir();
    assert_eq!(temporal.hay(&[]), [""; 0]);
}

/// CA-11: donde no se puede escribir no se abre. `/proc/self` existe, y ahí no escribe ni `root`.
#[test]
fn ca_11_donde_no_se_puede_escribir_no_abre() {
    let temporal = Temporal::nueva();
    let archivo = temporal.dentro(&["no-es-carpeta"]);
    fs::write(&archivo, "nada").unwrap();
    for ruta in [
        archivo.as_path(),
        &archivo.join("adentro"),
        Path::new("/proc/self"),
        // Sin la variable, así llega.
        Path::new(""),
    ] {
        assert!(Carpeta::abrir(ruta).is_err(), "{}", ruta.display());
    }
    assert_eq!(fs::read(&archivo).unwrap(), b"nada");
}

/// CA-11: si la carpeta no existe no se crea: un volumen mal montado pasaría callado.
#[test]
fn ca_11_una_carpeta_que_no_existe_no_se_crea() {
    let temporal = Temporal::nueva();
    for falta in [
        temporal.dentro(&["falta"]),
        temporal.dentro(&["falta", "tambien"]),
    ] {
        assert!(Carpeta::abrir(&falta).is_err(), "{}", falta.display());
    }
    assert_eq!(temporal.hay(&[]), [""; 0]);
}

/// «En el disco»: `{bodega}/{foto}.jpg`, tal cual, con sus permisos y sin nada a medio escribir.
#[test]
fn ca_11_guarda_en_la_carpeta_de_la_bodega_con_sus_permisos() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    // Ceros, saltos de renglón y 247 KB, lo peor que sale de una foto.
    let foto: Vec<u8> = (0..=u8::MAX).cycle().take(247_000).collect();
    carpeta.guardar(A, X, &foto).unwrap();
    carpeta.guardar(A, Y, b"otra").unwrap();
    carpeta.guardar(B, X, b"la de b").unwrap();

    assert_eq!(temporal.hay(&[]), [DE_A, DE_B]);
    assert_eq!(temporal.hay(&[DE_A]), [FOTO_X, FOTO_Y]);
    assert_eq!(temporal.hay(&[DE_B]), [FOTO_X]);
    assert!(fs::read(temporal.dentro(&[DE_A, FOTO_X])).unwrap() == foto);
    let de_b = fs::read(temporal.dentro(&[DE_B, FOTO_X])).unwrap();
    assert_eq!(de_b, b"la de b");
    for bodega in [DE_A, DE_B] {
        assert_eq!(temporal.permisos(&[bodega]), "700");
        assert_eq!(temporal.permisos(&[bodega, FOTO_X]), "600");
    }
}

/// CA-6: una que no está, la de otra bodega y la de una bodega sin carpeta dan lo mismo.
#[test]
fn ca_06_leer_da_la_suya_y_ninguna_otra() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    let falta = |bodega, foto| carpeta.leer(bodega, foto).unwrap_err().kind();
    assert_eq!(falta(A, X), ErrorKind::NotFound);
    carpeta.guardar(A, X, b"la de a").unwrap();
    assert_eq!(carpeta.leer(A, X).unwrap(), b"la de a");
    assert_eq!(falta(A, Y), ErrorKind::NotFound);
    assert_eq!(falta(B, X), ErrorKind::NotFound);
    // Borrada o dañada por fuera, ya no está.
    fs::remove_file(temporal.dentro(&[DE_A, FOTO_X])).unwrap();
    assert_eq!(falta(A, X), ErrorKind::NotFound);
}

/// CA-11: con el servidor arrancado otra vez sobre la misma carpeta, las fotos siguen.
#[test]
fn ca_11_al_abrir_otra_vez_las_fotos_siguen() {
    let temporal = Temporal::nueva();
    temporal.abrir().guardar(A, X, b"la de a").unwrap();
    let otra_vez = temporal.abrir();
    assert_eq!(otra_vez.leer(A, X).unwrap(), b"la de a");
    otra_vez.guardar(A, Y, b"otra").unwrap();
    assert_eq!(temporal.hay(&[]), [DE_A]);
    assert_eq!(temporal.hay(&[DE_A]), [FOTO_X, FOTO_Y]);
}

/// CA-8: la nueva entra de una vez, con el cambio de nombre. Quien ya estaba leyendo la de antes termina de
/// leer la de antes: si se escribiera encima, vería la mitad de otra.
#[test]
fn ca_08_repetir_una_foto_no_escribe_encima() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    carpeta.guardar(A, X, b"la primera, mas larga").unwrap();
    let mut abierta = fs::File::open(temporal.dentro(&[DE_A, FOTO_X])).unwrap();
    carpeta.guardar(A, X, b"la segunda").unwrap();
    assert_eq!(carpeta.leer(A, X).unwrap(), b"la segunda");
    assert_eq!(temporal.hay(&[DE_A]), [FOTO_X]);
    assert_eq!(temporal.permisos(&[DE_A, FOTO_X]), "600");
    let mut leido = Vec::new();
    abierta.read_to_end(&mut leido).unwrap();
    assert_eq!(leido, b"la primera, mas larga");
}

/// CA-8: queda solo lo que está en uso. Se va lo de antes, lo que un corte dejó a medio escribir y todo lo
/// que no se llame como una foto; lo de las otras bodegas no se toca.
#[test]
fn ca_08_dejar_solo_borra_todo_lo_demas_de_esa_bodega() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    for foto in [X, Y, Z] {
        carpeta.guardar(A, foto, b"de a").unwrap();
        carpeta.guardar(B, foto, b"de b").unwrap();
    }
    let sin_final = FOTO_X.trim_end_matches(".jpg");
    for basura in [
        ".tmp".to_owned(),
        "algo.tmp".to_owned(),
        format!("{FOTO_X}.tmp"),
        format!("{sin_final}.tmp"),
        format!(".{FOTO_X}"),
        sin_final.to_owned(),
        format!("{sin_final}.JPG"),
        FOTO_X.to_uppercase(),
        format!("{}.jpg", sin_final.replace('-', "")),
        "una con espacios.jpg".to_owned(),
    ] {
        fs::write(temporal.dentro(&[DE_A, &basura]), "a medias").unwrap();
    }

    carpeta.dejar_solo(A, &[Z, X]).unwrap();

    assert_eq!(temporal.hay(&[DE_A]), [FOTO_X, FOTO_Z]);
    assert_eq!(carpeta.leer(A, X).unwrap(), b"de a");
    assert_eq!(carpeta.leer(A, Z).unwrap(), b"de a");
    assert_eq!(temporal.hay(&[DE_B]), [FOTO_X, FOTO_Y, FOTO_Z]);

    // Sin ninguna en uso no queda ninguna, y se puede volver a empezar.
    carpeta.dejar_solo(A, &[]).unwrap();
    assert_eq!(temporal.hay(&[DE_A]), [""; 0]);
    assert_eq!(temporal.hay(&[DE_B]), [FOTO_X, FOTO_Y, FOTO_Z]);
    carpeta.guardar(A, Y, b"nueva").unwrap();
    assert_eq!(temporal.hay(&[DE_A]), [FOTO_Y]);
}

/// Una bodega que nunca puso una foto no tiene carpeta, y así empieza su primer «poner». Una en uso cuyo
/// archivo falta, por un disco dañado, tampoco lo detiene.
#[test]
fn ca_08_dejar_solo_sirve_cuando_falta_la_carpeta_o_el_archivo() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    carpeta.dejar_solo(A, &[]).unwrap();
    carpeta.dejar_solo(A, &[X]).unwrap();
    assert_eq!(temporal.hay(&[DE_A]), [""; 0]);
    carpeta.guardar(A, Y, b"de a").unwrap();
    carpeta.dejar_solo(A, &[X, Y]).unwrap();
    assert_eq!(temporal.hay(&[DE_A]), [FOTO_Y]);
}

/// CA-8: que no se pueda mirar la carpeta no es lo mismo que no tenerla: lo dice. Si pasara por vacía,
/// las que sobran se quedarían para siempre sin que nadie lo note.
#[test]
fn ca_08_dejar_solo_dice_si_no_pudo_mirar_la_carpeta() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    // Donde iría la carpeta de la bodega hay un archivo.
    fs::write(temporal.dentro(&[DE_A]), "estorbo").unwrap();
    for en_uso in [&[][..], &[X]] {
        let error = carpeta.dejar_solo(A, en_uso).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::NotADirectory);
    }
    assert_eq!(fs::read(temporal.dentro(&[DE_A])).unwrap(), b"estorbo");
    // Las demás bodegas siguen.
    carpeta.guardar(B, X, b"de b").unwrap();
    carpeta.dejar_solo(B, &[]).unwrap();
    assert_eq!(temporal.hay(&[DE_B]), [""; 0]);
}

/// CA-7: si el disco no deja escribir, `guardar` lo dice y la foto no aparece.
#[test]
fn ca_07_si_no_se_puede_escribir_lo_dice() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    // Donde iría la carpeta de la bodega hay un archivo.
    fs::write(temporal.dentro(&[DE_A]), "estorbo").unwrap();
    assert!(carpeta.guardar(A, X, b"de a").is_err());
    assert!(carpeta.leer(A, X).is_err());
    carpeta.guardar(B, X, b"de b").unwrap();
}

/// Lo que dice `df` que le queda a un programa cualquiera en ese disco.
fn segun_df(ruta: &Path) -> u64 {
    let salida = Command::new("df")
        .args(["--output=avail", "-B1"])
        .arg(ruta)
        .output()
        .unwrap();
    let texto = String::from_utf8(salida.stdout).unwrap();
    texto.lines().nth(1).unwrap().trim().parse().unwrap()
}

/// CA-7: los bytes libres son los que puede usar el servidor, sin los que el disco reserva a `root`: con
/// esos, la base ya no podría escribir. Otros programas usan el disco a la vez: se da 1 GB de juego.
#[test]
fn ca_07_libre_es_lo_que_queda_en_ese_disco() {
    let temporal = Temporal::nueva();
    let carpeta = temporal.abrir();
    let antes = segun_df(&temporal.0);
    let libre = carpeta.libre().unwrap();
    let despues = segun_df(&temporal.0);
    let juego = 1_000_000_000;
    let desde = antes.min(despues).saturating_sub(juego);
    let hasta = antes.max(despues) + juego;
    assert!(
        (desde..=hasta).contains(&libre),
        "dice {libre}, y df, {antes} y {despues}"
    );
}
