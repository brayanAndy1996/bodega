//! Spec 019, con el programa de verdad, su carpeta y conexiones de verdad: CA-11 y CA-14, y los envíos
//! lentos de CA-7.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use comun::fotos::*;
use comun::*;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const NO_SIRVE: &str =
    "Error: FOTOS_CARPETA no sirve: el servidor no puede escribir en esa carpeta\n";
const NADIE: &str = "postgres://mb_tienda@127.0.0.1:1/mi_bodega";

/// Una carpeta nueva y vacía para esa prueba.
fn carpeta(nombre: &str) -> PathBuf {
    let ruta = archivo(nombre);
    let _ = std::fs::remove_dir_all(&ruta);
    std::fs::create_dir_all(&ruta).unwrap();
    ruta
}

async fn programa(prueba: &Prueba, nombre: &str, fotos: &Path) -> Programa {
    let clave = archivo_de_clave(&format!("{nombre}.clave"), CLAVE);
    let mut programa = Programa::arrancar(
        nombre,
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[
            ("CLAVE_PIN_ARCHIVO", clave.as_str()),
            ("FOTOS_CARPETA", fotos.to_str().unwrap()),
        ],
    );
    programa.esperar_que_escuche();
    programa
}

/// Una bodega con dos productos. Da su token.
async fn sembrar(prueba: &Prueba) -> String {
    prueba.cuenta(BODEGA, CELULAR).await;
    for (n, codigo) in [(1, "7750000000014"), (2, "96385074")] {
        prueba
            .producto(BODEGA, &id(n), codigo, "Producto inventado", "unidad", 450)
            .await;
    }
    prueba.sesion(CELULAR, DISPOSITIVO, 0xabc_def).await
}

fn ver(programa: &Programa, token: &str, foto: u32) -> Bajada {
    let ruta = format!("/v1/fotos/{}", foto_id(foto));
    programa.enviar_bytes("GET", &ruta, token, b"")
}

// --- CA-11 ---

#[test]
fn ca_11_sin_la_variable_no_arranca_y_lo_dice() {
    let clave = archivo_de_clave("fotos-sin.clave", CLAVE);
    let clave = [("CLAVE_PIN_ARCHIVO", clave.as_str())];
    let mut programa = Programa::arrancar_sin_fotos("fotos-sin", NADIE, NADIE, &clave);
    let termino = programa.esperar_que_termine();
    let registro = programa.registro();
    assert!(termino.is_some_and(|e| !e.success()), "{registro}");
    assert_eq!(registro, "Error: falta la variable FOTOS_CARPETA\n");
}

/// Ni con una vacía, ni con un archivo, ni con una que no existe, que no se crea. No dice cuál era. Las
/// pruebas pueden correr como `root`, a quien no lo frena un permiso: por eso no se prueba con uno.
#[test]
fn ca_11_si_no_puede_escribir_ahi_no_arranca_y_lo_dice() {
    let clave = archivo_de_clave("fotos-mal.clave", CLAVE);
    let es_archivo = archivo("fotos-mal.txt");
    std::fs::write(&es_archivo, "no es una carpeta").unwrap();
    let dentro = es_archivo.join("fotos");
    let falta = archivo("fotos-que-no-existe");
    let rutas = [Path::new(""), &es_archivo, &dentro, &falta];
    for (n, ruta) in rutas
        .map(|ruta| ruta.to_str().unwrap())
        .into_iter()
        .enumerate()
    {
        let mut programa = Programa::arrancar(
            &format!("fotos-mal-{n}"),
            NADIE,
            NADIE,
            &[("CLAVE_PIN_ARCHIVO", &clave), ("FOTOS_CARPETA", ruta)],
        );
        let termino = programa.esperar_que_termine();
        assert!(termino.is_some_and(|e| !e.success()), "{ruta}");
        assert_eq!(programa.registro(), NO_SIRVE, "{ruta}");
    }
    assert!(!falta.exists(), "la creó");
}

/// Detenido y vuelto a arrancar sobre la misma carpeta, las fotos siguen. En ella solo hay lo que dice
/// «En el disco», con sus permisos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_al_arrancar_otra_vez_las_fotos_siguen(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let token = sembrar(&prueba).await;
    let fotos = carpeta("fotos-siguen");
    let primero = programa(&prueba, "fotos-siguen-1", &fotos).await;
    for (foto, antes) in [(1, None), (2, Some(1))] {
        let ruta = ruta_poner(1, foto, antes);
        let puesta = primero.enviar_bytes("PUT", &ruta, &token, &jpeg(foto));
        assert_eq!(puesta.estado, 200, "{}", primero.registro());
    }
    drop(primero);

    let segundo = programa(&prueba, "fotos-siguen-2", &fotos).await;
    let vista = ver(&segundo, &token, 2);
    es_la(2, vista.jpeg());
    assert_eq!(ver(&segundo, &token, 1).par(), FOTO_NO_EXISTE);

    let nombres = |ruta: &Path| -> Vec<String> {
        let hay = std::fs::read_dir(ruta).unwrap();
        hay.map(|uno| uno.unwrap().file_name().into_string().unwrap())
            .collect()
    };
    // Lo que se usó para probar que se puede escribir no se queda.
    assert_eq!(nombres(&fotos), [BODEGA]);
    let suya = fotos.join(BODEGA);
    let archivo = format!("{}.jpg", foto_id(2));
    assert_eq!(nombres(&suya), [archivo.as_str()]);
    let permisos = |ruta: &Path| ruta.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(permisos(&suya), 0o700);
    assert_eq!(permisos(&suya.join(&archivo)), 0o600);
    // Lo guardado es lo mismo que se entrega.
    assert_eq!(std::fs::read(suya.join(archivo)).unwrap(), vista.cuerpo);
}

// --- CA-7: un envío lento ---

/// Lo que se rechaza sin leer se sigue recibiendo hasta el final: quien sube despacio recibe su
/// respuesta, no un corte que la app leería como «sin conexión».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_quien_sube_despacio_recibe_su_rechazo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let token = sembrar(&prueba).await;
    let cerrado = prueba.sesion(CELULAR, &aparato(2), 2).await;
    prueba.cerrar_token(&cerrado, "salir").await;
    let programa = programa(&prueba, "fotos-lento", &carpeta("fotos-lento-carpeta")).await;
    let buena = de_peso(jpeg(1), PESO_MAXIMO);
    let pesada = de_peso(jpeg(1), 400_000);
    let bien = ruta_poner(1, 1, None);
    let mal = format!("/v1/productos/{}/foto/no-es-uuid", id(1));
    // 40 trozos de a 20 milisegundos: casi un segundo.
    let ritmo = |foto: &[u8]| (foto.len() / 40 + 1, Duration::from_millis(20));
    for vez in 0..3 {
        for (cual, ruta, token, foto, dice) in [
            ("sin sesión", &bien, None, &buena, SESION_CERRADA),
            ("cerrada", &bien, Some(&cerrado), &buena, SESION_CERRADA),
            ("de más peso", &bien, Some(&token), &pesada, FOTO_INVALIDA),
            ("mal pedida", &mal, Some(&token), &buena, PEDIDO_INVALIDO),
        ] {
            let token = token.map(String::as_str);
            let respuesta = programa
                .enviar_despacio("PUT", ruta, token, foto, ritmo(foto))
                .unwrap_or_else(|error| panic!("{cual}, vez {vez}: {error}"));
            assert_eq!(respuesta.par(), dice, "{cual}, vez {vez}");
        }
    }
    // Y la buena, igual de despacio, entra.
    let puesta = programa
        .enviar_despacio("PUT", &bien, Some(&token), &buena, ritmo(&buena))
        .unwrap();
    assert_eq!(puesta.estado, 200, "{}", programa.registro());
    es_la(1, ver(&programa, &token, 1).jpeg());
}

// --- CA-14 ---

/// Lo que falla queda en el registro, sin decir de quién ni dónde.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_registro_no_lleva_identificadores_ni_rutas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let token = sembrar(&prueba).await;
    let fotos = carpeta("zqfotos-registro");
    let programa = programa(&prueba, "fotos-registro", &fotos).await;
    let poner = |foto: u32, antes, jpeg: &[u8]| {
        programa.enviar_bytes("PUT", &ruta_poner(1, foto, antes), &token, jpeg)
    };
    let fallos = || programa.registro().matches("Fallo: ").count();
    assert_eq!(poner(1, None, &jpeg(1)).estado, 200);
    // Lo que solo se rechaza.
    assert_eq!(poner(2, None, &jpeg(2)).estado, 409);
    assert_eq!(poner(2, Some(1), b"mala").par(), FOTO_INVALIDA);
    assert_eq!(ver(&programa, &token, 9).par(), FOTO_NO_EXISTE);
    assert_eq!(fallos(), 0, "{}", programa.registro());

    // La foto no se puede leer: en su lugar hay una carpeta.
    let suya = fotos.join(BODEGA);
    let archivo = suya.join(format!("{}.jpg", foto_id(1)));
    std::fs::remove_file(&archivo).unwrap();
    std::fs::create_dir(&archivo).unwrap();
    assert_eq!(ver(&programa, &token, 1).par(), NO_DISPONIBLE);
    assert_eq!(fallos(), 1, "{}", programa.registro());

    // La carpeta de la bodega no se puede usar: en su lugar hay un archivo.
    std::fs::remove_dir_all(&suya).unwrap();
    std::fs::write(&suya, "no es una carpeta").unwrap();
    assert_eq!(poner(2, Some(1), &jpeg(2)).par(), NO_DISPONIBLE);
    assert_eq!(fallos(), 2, "{}", programa.registro());
    std::fs::remove_file(&suya).unwrap();

    // La base rechaza el cambio, con un error que trae la fila entera.
    romper_cambios(&prueba, "productos").await;
    assert_eq!(poner(2, Some(1), &jpeg(2)).par(), NO_DISPONIBLE);
    let quitada = programa.enviar_bytes("DELETE", &ruta_poner(1, 1, None), &token, b"");
    assert_eq!(quitada.par(), NO_DISPONIBLE);
    assert_eq!(fallos(), 4, "{}", programa.registro());
    reparar(&prueba, "productos").await;

    let registro = programa.registro();
    for dato in [
        BODEGA,
        &id(1),
        &foto_id(1),
        &foto_id(2),
        &foto_id(9),
        &token,
        "zqfotos",
        ".jpg",
        "/v1/",
        "Producto inventado",
    ] {
        assert!(!registro.contains(dato), "lleva «{dato}»: {registro}");
    }
}
