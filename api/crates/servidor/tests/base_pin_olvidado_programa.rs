//! Spec 021, CA-14: ni el código, ni un PIN, ni un token, ni un celular, ni el contacto aparecen en registros,
//! errores o bitácoras, con el programa de verdad; y el código tampoco en la base, donde solo está su huella.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::panel::*;
use comun::pin::*;
use comun::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const DUENO: &str = "900000001";
const CONTACTO: &str = "900000009";

/// Un código como podría quedar escrito: seguido, de a cuatro, con guiones o como un número.
fn escrito_de_todas_formas(codigo: &str) -> Vec<String> {
    let (a, resto) = codigo.split_at(4);
    let (b, c) = resto.split_at(4);
    vec![
        codigo.to_owned(),
        format!("{a} {b} {c}"),
        format!("{a}-{b}-{c}"),
        codigo.trim_start_matches('0').to_owned(),
    ]
}

/// Se hace de todo, bien, mal y con la base que falla en cada paso con un error que trae la fila entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_ni_errores_ni_registros_llevan_datos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba
        .sembrar(&Sembrada {
            nombre: "Bodega Quilcahuaman",
            ..inventada(1)
        })
        .await;
    prueba.con_dueno(2).await;
    let admin = prueba.con_administrador().await;
    let abierta = prueba.abierta(DUENO, 0xabc_def).await;
    let archivo = archivo_de_clave("ca14.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "ca14",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[
            ("CLAVE_PIN_ARCHIVO", &archivo),
            ("CONTACTO_WHATSAPP", CONTACTO),
        ],
    );
    programa.esperar_que_escuche();
    let al_arrancar = programa.registro();
    let crea = |n: u32| programa.pedir("POST", &ruta_codigos(n), Some(&admin), None);
    let libera = |n: u32| programa.pedir("PUT", &ruta_liberacion(n), Some(&admin), None);
    let usa = |cuerpo: Value| programa.pedir("POST", OLVIDADO, None, Some(cuerpo));

    // El primero queda anulado; el segundo es el que vale.
    let mut codigos = vec![las_cifras(&crea(1)), las_cifras(&crea(1))];
    let bien = del_dueno(1, &codigos[1], 1);
    let mut errores: Vec<Respuesta> = Vec::new();
    // Lo que una persona escribe mal, también dentro de un JSON roto o con otro tipo.
    let doce: i64 = codigos[1].parse().unwrap();
    for cuerpo in [
        del_dueno(1, &codigos[0], 1),
        del_dueno(2, &codigos[1], 1),
        con_codigo(&codigos[1], &codigos[1], PIN_NUEVO, 1),
        con_codigo(DUENO, &codigos[1], &codigos[1], 1),
        con_codigo(DUENO, PIN_NUEVO, "123456", 1),
        con(bien.clone(), "codigo", doce),
        con(bien.clone(), "dispositivo", &*codigos[1]),
        json!({ &codigos[1]: PIN_NUEVO }),
        json!(format!("{} {PIN_NUEVO}", codigos[1])),
    ] {
        errores.push(usa(cuerpo));
    }
    errores.push(crea(9));
    errores.push(libera(9));
    for r in &errores {
        assert!((400..500).contains(&r.estado), "{}: {}", r.estado, r.texto);
    }
    // Antes de usarlo tampoco está en la base, ni el PIN que alguien probó.
    let mut nuestros: Vec<String> = codigos
        .iter()
        .flat_map(|codigo| escrito_de_todas_formas(codigo))
        .collect();
    nuestros.extend([PIN, PIN_NUEVO, CLAVE, CONTACTO, &abierta, &admin].map(str::to_owned));
    let secretos: Vec<&str> = nuestros.iter().map(String::as_str).collect();
    let nada = Vec::<String>::new();
    assert_eq!(prueba.donde_estan(&secretos).await, nada);

    // Y con la base que falla en cada paso.
    let sin_fallar = errores.len();
    for (tabla, al_cambiar) in [
        ("codigos_de_pin", false),
        ("bitacora_admin", false),
        ("usuarios", true),
        ("sesiones", true),
        ("sesiones", false),
        ("bitacora", false),
    ] {
        if al_cambiar {
            romper_cambios(&prueba, tabla).await;
        } else {
            romper(&prueba, tabla).await;
        }
        match tabla {
            "codigos_de_pin" => errores.push(crea(1)),
            "bitacora_admin" => errores.extend([crea(1), libera(1)]),
            "usuarios" => errores.extend([usa(bien.clone()), libera(1)]),
            _ => errores.push(usa(bien.clone())),
        }
        reparar(&prueba, tabla).await;
    }
    prueba
        .sql("REVOKE SELECT ON codigos_de_pin FROM mb_plataforma")
        .await;
    errores.push(usa(bien.clone()));
    prueba
        .sql("GRANT SELECT ON codigos_de_pin TO mb_plataforma")
        .await;
    for r in &errores[sin_fallar..] {
        assert_eq!(r.par(), NO_DISPONIBLE);
    }

    // Lo bueno: se usa, se entra cerrando los demás y se libera otra.
    let creado = usa(bien.clone());
    let nueva = creado.token(201);
    errores.push(usa(bien));
    let cuerpo = json!({
        "celular": DUENO, "pin": PIN_NUEVO, "dispositivo": aparato(2), "cerrar_los_demas": true,
    });
    let otra = programa.pedir("POST", "/v1/sesiones", None, Some(cuerpo));
    let otra = otra.token(201);
    codigos.push(las_cifras(&crea(2)));
    libera(2).json(200);
    for token in [&abierta, &nueva] {
        errores.push(programa.pedir("GET", "/v1/productos", Some(token), None));
    }
    let ayuda = programa.pedir("GET", AYUDA, None, None);
    assert_eq!(ayuda.par(), (200, r#"{"whatsapp":"900000009"}"#));

    let registro = programa.registro();
    assert!(registro.len() > al_arrancar.len(), "ningún fallo se anotó");
    assert!(!registro.contains("panicked"), "algo reventó: {registro}");
    nuestros.extend(escrito_de_todas_formas(&codigos[2]));
    nuestros.extend([nueva, otra]);
    let secretos: Vec<&str> = nuestros.iter().map(String::as_str).collect();
    assert_eq!(prueba.donde_estan(&secretos).await, nada);
    let en_lo_escrito = [
        DUENO,
        "900 000 001",
        "900000002",
        "900 000 009",
        "Quilcahuaman",
        "$argon2",
        "no cabe",
    ];
    let errores = errores.iter().map(|r| ("un error", r.texto.as_str()));
    for (donde, texto) in errores.chain([("el registro", registro.as_str())]) {
        for secreto in secretos.iter().chain(&en_lo_escrito) {
            assert!(!texto.contains(secreto), "{donde} lleva {secreto}: {texto}");
        }
    }
    // Las bitácoras no dicen de quién es el celular, solo quién es la persona.
    let mut bitacoras = prueba.foto(None).await;
    bitacoras.retain(|fila| fila.starts_with("bitacora"));
    assert!(bitacoras.len() >= 6, "{bitacoras:?}");
    for celular in [DUENO, "900000002"] {
        assert!(!bitacoras.join("\n").contains(celular), "{celular}");
    }
    // Un código errado no se anota: cualquiera llenaría la tabla.
    let anotado = "SELECT accion || '|' || count(*) FROM bitacora GROUP BY accion ORDER BY 1";
    assert_eq!(
        prueba.filas(anotado).await,
        ["celular_cerrado|1", "ingreso|1", "pin_restablecido|1"]
    );
}

/// La huella lleva la clave del servidor y la persona: con la base robada no se saca el código, y el de una
/// persona no sirve para otra ni con otra clave.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_se_guarda_solo_la_huella(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
    let persona = prueba
        .filas("SELECT id::text FROM usuarios")
        .await
        .remove(0);
    let huella: String = Sha256::digest(format!("{CLAVE}|codigo_de_pin|{persona}|{codigo}"))
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let guardada = "SELECT encode(huella, 'hex') FROM codigos_de_pin";
    assert_eq!(prueba.filas(guardada).await, [huella]);
    let otra_clave = prueba.servidor("otra-clave-inventada-para-pruebas");
    let r = usar(&otra_clave, del_dueno(1, &codigo, 1)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
    usar(&app, del_dueno(1, &codigo, 1)).await.token(201);
}
