//! Spec 023: el dueño da acceso a sus vendedores (`contrato/valores.md`, «Rutas» a «La lista»; CA-1 a CA-3, CA-10
//! y CA-11). Quitarlo y cambiar de plan están en `base_quitar.rs`; lo que se cruza, en `base_mientras_lo_quitan.rs`.
//!
//! María es la vendedora 1 de la bodega 1, y su celular, `900 000 002`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::Router;
use comun::fotos::foto_id;
use comun::panel::*;
use comun::pin::*;
use comun::solo_ver::SOLO_VER;
use comun::vendedores::*;
use comun::*;
use datos::Base;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// El dueño de la bodega 1 y el de la vecina, la 3.
const DUENO: &str = "900000001";
const VECINO: &str = "900000003";
const M: (&str, &str) = ("María", MARIA);
const HORA: i64 = 60 * MINUTO;

/// La bodega 1, al día y en Negocio, con su dueño entrado en el celular 1. Da el servidor y su token.
async fn bodega(prueba: &Prueba) -> (Router, String) {
    let dueno = prueba.bodega_al_dia(1).await;
    (prueba.servidor(CLAVE), dueno)
}

async fn en_basico(prueba: &Prueba, n: u32) {
    prueba
        .sql(&format!(
            "UPDATE bodegas SET plan = 'basico' WHERE id = '{}'",
            bodega_id(n)
        ))
        .await;
}

/// Un vendedor como lo dice la lista, sin código por usar.
fn se_ve(n: u32, (nombre, celular): (&str, &str), estado: &str, usado: Value) -> Value {
    json!({
        "id": vendedor_id(n), "nombre": nombre, "celular": celular, "estado": estado,
        "codigo_vence": null, "usado": usado,
    })
}

/// Lo que da al entrar: el token, la bodega y su rol.
fn sesion_de(respuesta: &Respuesta, rol: &str) -> Value {
    json!({
        "token": respuesta.token(201), "rol": rol,
        "bodega": { "id": bodega_id(1), "nombre": "Bodega inventada" },
    })
}

// --- CA-1 ---

/// Todo por las rutas: agregar a María da un código, con él crea su PIN y entra, y desde ahí entra con su PIN.
/// Su sesión dice `vendedor` las dos veces; la del dueño, `dueno`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_agregar_a_maria_y_que_entre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let r = agregar(&app, &dueno, 1, ("  María  ", "+51 900 000 002")).await;
    let (codigo, maria) = con_su_codigo(&r);
    let mut esperada = se_ve(1, M, "por_entrar", Value::Null);
    esperada.as_object_mut().unwrap().remove("codigo_vence");
    assert_eq!(maria, esperada);
    assert_eq!(prueba.acceso_de(1).await, "t|f|f|t");
    assert_eq!(
        prueba.anotado_de_vendedores().await,
        ["vendedor_creado|900000001|1"]
    );

    let creado = usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2)).await;
    let mut dice = creado.json(201);
    let restablecido = dice.as_object_mut().unwrap().remove("restablecido");
    assert!(restablecido.unwrap().is_i64());
    assert_eq!(dice, sesion_de(&creado, "vendedor"));
    // Es una sesión de verdad: ve los productos, y nada del dueño.
    let maria = creado.token(201);
    assert_eq!(listar(&app, &maria).await.par(), SIN_PRODUCTOS);
    assert_eq!(ver_vendedores(&app, &maria).await.par(), SOLO_DUENO);

    let r = entrar_con(&app, (MARIA, PIN_NUEVO), 2, json!({})).await;
    assert_eq!(r.json(201), sesion_de(&r, "vendedor"));
    let r = entrar_con(&app, (DUENO, PIN), 1, json!({})).await;
    assert_eq!(r.json(201), sesion_de(&r, "dueno"));
    let lista = ver_vendedores(&app, &dueno).await;
    assert_eq!(como_estan(&lista), ["María|con_acceso"]);
    // Los otros dos lugares que dan una sesión.
    let r = registrar(&app, &bodega_id(4), registro("Otra", NADIE, PIN)).await;
    assert_eq!(r.json(201)["rol"], "dueno");
    let r = registrar(&app, &bodega_id(4), registro("Otra", NADIE, PIN)).await;
    assert_eq!(r.json(200)["rol"], "dueno");
}

/// Con el PIN errado, con otro que no es un PIN, sin él, o con algo que no se entiende, no se guarda nada: ni la
/// persona, ni un código, ni una fila en la bitácora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_con_el_pin_errado_no_se_guarda_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let antes = prueba.foto_sin_intentos().await;
    let bueno = datos_de_vendedor("María", MARIA, PIN);
    let mut sin_pin = bueno.clone();
    sin_pin.as_object_mut().unwrap().remove("pin");
    for (caso, cuerpo, esperado) in [
        (
            "errado",
            con(bueno.clone(), "pin", OTRO_PIN),
            PIN_ACTUAL_ERRADO,
        ),
        (
            "cinco cifras",
            con(bueno.clone(), "pin", "48021"),
            PIN_INVALIDO,
        ),
        ("letras", con(bueno.clone(), "pin", "48o216"), PIN_INVALIDO),
        ("vacío", con(bueno.clone(), "pin", ""), PIN_INVALIDO),
        (
            "un número",
            con(bueno.clone(), "pin", 480_216),
            PEDIDO_INVALIDO,
        ),
        ("sin él", sin_pin, PEDIDO_INVALIDO),
        // Nadie cambia de rol, ni se pide uno.
        (
            "con un rol",
            con(bueno.clone(), "rol", "dueno"),
            PEDIDO_INVALIDO,
        ),
    ] {
        let r = pedir(&app, "PUT", &ruta_vendedor(1), Some(&dueno), Some(cuerpo)).await;
        assert_eq!(r.par(), esperado, "{caso}");
        assert_eq!(prueba.foto_sin_intentos().await, antes, "{caso}");
    }
    // Con el de siempre, sale: lo de arriba no era por otra cosa.
    agregar(&app, &dueno, 1, M).await.json(201);
}

/// «Nombre: se limpia como el de un cliente (010), de 1 a 40. Celular: el de la 002».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_nombre_y_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let antes = prueba.foto_sin_intentos().await;
    let (cuarenta, de_mas) = ("ñ".repeat(40), "ñ".repeat(41));
    for (nombre, celular, esperado) in [
        ("", MARIA, NOMBRE_DE_VENDEDOR_INVALIDO),
        ("   ", MARIA, NOMBRE_DE_VENDEDOR_INVALIDO),
        (&*de_mas, MARIA, NOMBRE_DE_VENDEDOR_INVALIDO),
        ("María", "90000000", CELULAR_INVALIDO),
        ("María", "800000002", CELULAR_INVALIDO),
        ("María", "", CELULAR_INVALIDO),
        // Primero el nombre.
        ("", "", NOMBRE_DE_VENDEDOR_INVALIDO),
    ] {
        let r = agregar(&app, &dueno, 1, (nombre, celular)).await;
        assert_eq!(r.par(), esperado, "{nombre:?}, {celular:?}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    let r = agregar(&app, &dueno, 1, ("  María   del\tCarmen ", " 900 000 002 ")).await;
    let maria = con_su_codigo(&r).1;
    assert_eq!(
        (&maria["nombre"], &maria["celular"]),
        (&json!("María del Carmen"), &json!(MARIA))
    );
    let r = agregar(&app, &dueno, 2, (&cuarenta, ROSA)).await;
    assert_eq!(con_su_codigo(&r).1["nombre"], cuarenta);
    // Dos pueden llamarse igual: en la lista se ve su número.
    let tocaya = ("María del Carmen", "900000012");
    agregar(&app, &dueno, 3, tocaya).await.json(201);
}

/// «Orden»: de cada error que un pedido podría dar, sale el que va antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_en_que_orden_salen_los_errores(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 1, M).await;
    let maria = prueba.abierta(MARIA, 2).await;
    let cerrada = prueba.abierta(DUENO, 3).await;
    prueba.cerrar_token(&cerrada, "salir").await;
    prueba.con_dueno(3).await;
    // En «Solo ver» y en Básico: lo que llegue al candado y exista da uno de los dos.
    en_basico(&prueba, 1).await;
    prueba.vencer_hace(&bodega_id(1), DIA).await;

    let malo = || json!({ "nombre": 1 });
    let nadie = || datos_de_vendedor("", "1", "x");
    let sin_nombre = || datos_de_vendedor("", VECINO, "x");
    let sin_celular = || datos_de_vendedor("Rosa", "1", "x");
    let sin_forma = || datos_de_vendedor("Rosa", VECINO, "x");
    let errado = || datos_de_vendedor("Rosa", VECINO, OTRO_PIN);
    let bien = || datos_de_vendedor("Rosa", VECINO, PIN);
    let ruta = ruta_vendedor(9);
    let codigo = |n| ruta_codigo_de(n);
    let pin = |pin: &str| json!({ "pin": pin });
    let sin_ruta = format!("{VENDEDORES}/nadie");
    for (caso, metodo, ruta, token, cuerpo, esperado) in [
        // 400
        (
            "no se entiende, sin sesión",
            "PUT",
            &ruta,
            None,
            Some(malo()),
            PEDIDO_INVALIDO,
        ),
        (
            "no se entiende, un vendedor",
            "PUT",
            &ruta,
            Some(&maria),
            Some(malo()),
            PEDIDO_INVALIDO,
        ),
        (
            "ruta sin id",
            "DELETE",
            &sin_ruta,
            None,
            None,
            PEDIDO_INVALIDO,
        ),
        (
            "código sin id",
            "POST",
            &format!("{sin_ruta}/codigos-de-pin"),
            None,
            Some(pin(PIN)),
            PEDIDO_INVALIDO,
        ),
        // 401
        (
            "sin sesión",
            "PUT",
            &ruta,
            None,
            Some(nadie()),
            SESION_CERRADA,
        ),
        (
            "sesión cerrada",
            "PUT",
            &ruta,
            Some(&cerrada),
            Some(nadie()),
            SESION_CERRADA,
        ),
        (
            "sesión cerrada, código",
            "POST",
            &codigo(9),
            Some(&cerrada),
            Some(pin("x")),
            SESION_CERRADA,
        ),
        (
            "sesión cerrada, quitar",
            "DELETE",
            &ruta,
            Some(&cerrada),
            None,
            SESION_CERRADA,
        ),
        (
            "sin sesión, la lista",
            "GET",
            &VENDEDORES.to_owned(),
            None,
            None,
            SESION_CERRADA,
        ),
        // 403 `solo_dueno`
        (
            "un vendedor",
            "PUT",
            &ruta,
            Some(&maria),
            Some(nadie()),
            SOLO_DUENO,
        ),
        (
            "un vendedor, código",
            "POST",
            &codigo(9),
            Some(&maria),
            Some(pin("x")),
            SOLO_DUENO,
        ),
        (
            "un vendedor, quitar",
            "DELETE",
            &ruta,
            Some(&maria),
            None,
            SOLO_DUENO,
        ),
        // 422, y en ese orden
        (
            "sin nombre",
            "PUT",
            &ruta,
            Some(&dueno),
            Some(sin_nombre()),
            NOMBRE_DE_VENDEDOR_INVALIDO,
        ),
        (
            "sin celular",
            "PUT",
            &ruta,
            Some(&dueno),
            Some(sin_celular()),
            CELULAR_INVALIDO,
        ),
        (
            "sin forma de PIN",
            "PUT",
            &ruta,
            Some(&dueno),
            Some(sin_forma()),
            PIN_INVALIDO,
        ),
        (
            "sin forma de PIN, código",
            "POST",
            &codigo(9),
            Some(&dueno),
            Some(pin("x")),
            PIN_INVALIDO,
        ),
        // El PIN, antes que lo que solo se sabe con el candado
        (
            "errado",
            "PUT",
            &ruta,
            Some(&dueno),
            Some(errado()),
            PIN_ACTUAL_ERRADO,
        ),
        (
            "errado, código",
            "POST",
            &codigo(9),
            Some(&dueno),
            Some(pin(OTRO_PIN)),
            PIN_ACTUAL_ERRADO,
        ),
        // 404, y del plan el 409, antes que `solo_ver`
        (
            "no existe",
            "POST",
            &codigo(9),
            Some(&dueno),
            Some(pin(PIN)),
            VENDEDOR_NO_EXISTE,
        ),
        (
            "no existe, quitar",
            "DELETE",
            &ruta,
            Some(&dueno),
            None,
            VENDEDOR_NO_EXISTE,
        ),
        (
            "en Básico y «Solo ver»",
            "PUT",
            &ruta,
            Some(&dueno),
            Some(bien()),
            PLAN_SIN_VENDEDORES,
        ),
    ] {
        let r = pedir(&app, metodo, ruta, token.map(String::as_str), cuerpo).await;
        assert_eq!(r.par(), esperado, "{caso}");
    }
    // De vuelta en Negocio, «Solo ver» va antes del número y del tope: si no, serviría para averiguar quién tiene
    // cuenta.
    prueba.sql("UPDATE bodegas SET plan = 'negocio'").await;
    for celular in [VECINO, ROSA] {
        let r = agregar(&app, &dueno, 9, ("Rosa", celular)).await;
        assert_eq!(r.par(), SOLO_VER, "{celular}");
    }
    for n in 11..=19 {
        let celular = format!("9100000{n}");
        prueba.con_vendedor(1, n, ("Luz", &celular)).await;
    }
    for celular in [VECINO, ROSA] {
        let r = agregar(&app, &dueno, 9, ("Rosa", celular)).await;
        assert_eq!(r.par(), SOLO_VER, "{celular}, con los diez llenos");
    }
    prueba.al_dia(&bodega_id(1)).await;
    let r = agregar(&app, &dueno, 9, ("Rosa", ROSA)).await;
    assert_eq!(r.par(), TOPE_DE_VENDEDORES);
    quitar(&app, &dueno, 11).await.json(200);
    let r = agregar(&app, &dueno, 9, ("Rosa", VECINO)).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);

    // El 429 de los códigos del día va después del PIN. Errarlo ahí da lo de siempre, y cuenta: al quinto hay que
    // esperar, también para cambiarlo.
    prueba.olvidar_intentos().await;
    for _ in 0..20 {
        dar_codigo(&app, &dueno, 1).await.json(201);
    }
    let r = dar_codigo(&app, &dueno, 1).await;
    r.espera(DEMASIADOS_CODIGOS);
    let r = dar_codigo_con(&app, &dueno, 1, "x").await;
    assert_eq!(r.par(), PIN_INVALIDO);
    for n in 1..=5 {
        let r = dar_codigo_con(&app, &dueno, 1, OTRO_PIN).await;
        assert_eq!(r.par(), PIN_ACTUAL_ERRADO, "{n}");
    }
    let r = dar_codigo(&app, &dueno, 1).await;
    r.espera(DEMASIADOS_INTENTOS);
    let r = cambiar_pin(&app, &dueno, PIN, PIN_NUEVO).await;
    r.espera(DEMASIADOS_INTENTOS);
}

/// El dueño cambió su PIN mientras un pedido con el de antes esperaba el candado: 403, antes que cualquier otra cosa
/// que solo se sabe ahí. No guarda nada ni gasta uno de los 20 códigos del día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_el_pin_cambio_mientras_esperaba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 1, M).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    quitar(&app, &dueno, 2).await.json(200);
    let servidores = [app, prueba.servidor(CLAVE)];
    let candados = fuera(&prueba).await;
    // Van 19: queda uno.
    for _ in 0..19 {
        dar_codigo(&servidores[0], &dueno, 1).await.json(201);
    }
    // Las personas, los códigos y lo anotado de los vendedores. El PIN del dueño sí cambia.
    let lo_suyo = async || {
        let mut filas = prueba
            .filas(
                "SELECT concat_ws('|', id, activo, por_plan, nombre, celular) FROM usuarios
                 UNION ALL SELECT c::text FROM codigos_de_pin c ORDER BY 1",
            )
            .await;
        filas.extend(prueba.anotado_de_vendedores().await);
        filas
    };
    let antes = lo_suyo().await;
    let (mut actual, mut nuevo) = (PIN, PIN_NUEVO);
    for (caso, metodo, ruta, nueva) in [
        ("a quien tiene acceso", "POST", ruta_codigo_de(1), None),
        ("devolver el acceso", "POST", ruta_codigo_de(2), None),
        ("agregar", "PUT", ruta_vendedor(9), Some("900000012")),
        ("a quien no existe", "POST", ruta_codigo_de(99), None),
    ] {
        let cuerpo = match nueva {
            Some(celular) => datos_de_vendedor("Prima", celular, actual),
            None => json!({ "pin": actual }),
        };
        let cambia = json!({ "actual": actual, "nuevo": nuevo });
        let pedidos = [
            (
                servidores[0].clone(),
                Some(dueno.clone()),
                Encargo::json("PUT", "/v1/pin".to_owned(), cambia),
            ),
            (
                servidores[1].clone(),
                Some(dueno.clone()),
                Encargo::json(metodo, ruta, cuerpo),
            ),
        ];
        let ([cambio, pedido], cruzados) = uno_tras_otro(&prueba, &candados, &[1], pedidos).await;
        assert!(cruzados, "{caso}");
        assert_eq!(cambio.par(), (204, ""), "{caso}");
        assert_eq!(pedido.par(), PIN_ACTUAL_ERRADO, "{caso}");
        assert_eq!(lo_suyo().await, antes, "{caso}");
        (actual, nuevo) = (nuevo, actual);
    }
    // El que quedaba sigue ahí, y es el último.
    dar_codigo_con(&servidores[0], &dueno, 1, actual)
        .await
        .json(201);
    dar_codigo_con(&servidores[0], &dueno, 1, actual)
        .await
        .espera(DEMASIADOS_CODIGOS);
}

// --- CA-2 ---

/// «No existe» y «el mismo `id`»: repetir el pedido deja uno solo, con otro código, y el de antes no sirve. Con
/// otros datos, o sin acceso, 409 sin cambiar nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_repetir_el_mismo_pedido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let (uno, _) = con_su_codigo(&agregar(&app, &dueno, 1, M).await);
    // Escrito de otra forma sigue siendo lo mismo.
    let otra_vez = agregar(&app, &dueno, 1, (" María ", "+51 900-000-002")).await;
    let (dos, maria) = con_su_codigo(&otra_vez);
    assert_eq!(maria["estado"], "por_entrar");
    assert_ne!(uno, dos);
    assert_eq!(
        como_estan(&ver_vendedores(&app, &dueno).await),
        ["María|por_entrar"]
    );
    let r = usar(&app, con_codigo(MARIA, &uno, PIN_NUEVO, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "el de antes");

    let antes = prueba.foto_sin_intentos().await;
    for (caso, datos) in [
        ("otro nombre", ("Rosa", MARIA)),
        ("otro celular", ("María", ROSA)),
        // Una mayúscula de más ya es otro nombre: quien lo cambió quería otra cosa.
        ("otra mayúscula", ("MARÍA", MARIA)),
    ] {
        let r = agregar(&app, &dueno, 1, datos).await;
        assert_eq!(r.par(), VENDEDOR_YA_GUARDADO, "{caso}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    // Con su PIN ya creado, repetirlo tampoco agrega a nadie, y su PIN sigue.
    let maria = usar(&app, con_codigo(MARIA, &dos, PIN_NUEVO, 2)).await;
    let maria = maria.token(201);
    let (_, vista) = con_su_codigo(&agregar(&app, &dueno, 1, M).await);
    assert_eq!(vista["estado"], "con_acceso");
    assert_eq!(listar(&app, &maria).await.par(), SIN_PRODUCTOS);
    quitar(&app, &dueno, 1).await.json(200);
    let antes = prueba.foto_sin_intentos().await;
    let r = agregar(&app, &dueno, 1, M).await;
    assert_eq!(r.par(), VENDEDOR_YA_GUARDADO, "sin acceso");
    assert_eq!(prueba.foto_sin_intentos().await, antes);
}

/// «Con acceso»: dar otro código no cambia nada hasta usarlo. Valen su PIN y sus celulares de antes; al usarlo,
/// ya no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_hasta_usarlo_todo_sigue(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 1, M).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    let rosa = prueba.abierta(ROSA, 5).await;
    let viejas = [
        prueba.abierta(MARIA, 2).await,
        prueba.abierta(MARIA, 3).await,
    ];
    let (codigo, maria) = con_su_codigo(&dar_codigo(&app, &dueno, 1).await);
    assert_eq!(maria["estado"], "con_acceso");
    assert_eq!(
        prueba.anotado_de_vendedores().await,
        ["vendedor_con_codigo|900000001|1"]
    );
    for token in &viejas {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }
    let r = entrar_con(&app, (MARIA, PIN), 2, json!({})).await;
    let tercera = r.token(201);

    let nueva = usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2)).await;
    let nueva = nueva.token(201);
    for token in viejas.iter().chain([&tercera]) {
        let r = listar(&app, token).await;
        assert_eq!(r.par(), PIN_CREADO_CON_CODIGO_DEL_DUENO);
        // Ya no son conocidas: tampoco entregan una venta.
        let r = vender(&app, token, 1, venta(&[otro_monto(100)], yape(), 100)).await;
        assert_eq!(r.par(), PIN_CREADO_CON_CODIGO_DEL_DUENO);
    }
    let r = entrar_con(&app, (MARIA, PIN), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "el PIN de antes");
    // Las demás personas, igual que antes.
    for token in [&nueva, &rosa, &dueno] {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }
    let r = usar(&app, con_codigo(MARIA, &codigo, OTRO_PIN, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "sirve una vez");
}

/// Vale 24 horas, y solo para ella. El de una persona no sirve con el celular de otra, tampoco con el del dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_vence_y_es_de_una_persona(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    let (codigo, _) = con_su_codigo(&agregar(&app, &dueno, 1, M).await);
    for ajeno in [ROSA, DUENO, NADIE] {
        let r = usar(&app, con_codigo(ajeno, &codigo, PIN_NUEVO, 2)).await;
        assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "{ajeno}");
    }
    prueba.creado_hace("24 hours").await;
    let r = usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "vencido");
    let lista = ver_vendedores(&app, &dueno).await.json(200);
    let de_maria = &lista["vendedores"][0];
    assert_eq!(
        *de_maria,
        se_ve(1, M, "por_entrar", Value::Null),
        "un código vencido no se dice"
    );
    prueba.creado_hace("23 hours 59 minutes").await;
    let lista = ver_vendedores(&app, &dueno).await.json(200);
    let falta = lista["vendedores"][0]["codigo_vence"].as_i64().unwrap() - reloj();
    assert!((30_000..=60_000).contains(&falta), "{falta}");
    usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2))
        .await
        .token(201);
}

/// «Sin acceso»: un código lo devuelve. Puede entrar con su PIN de antes, sin usarlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_un_codigo_devuelve_el_acceso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 1, M).await;
    quitar(&app, &dueno, 1).await.json(200);
    let r = entrar_con(&app, (MARIA, PIN), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let (codigo, maria) = con_su_codigo(&dar_codigo(&app, &dueno, 1).await);
    assert_eq!(maria["estado"], "con_acceso");
    assert_eq!(prueba.acceso_de(1).await, "t|f|t|t");
    entrar_con(&app, (MARIA, PIN), 2, json!({}))
        .await
        .token(201);
    usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2))
        .await
        .token(201);
    // A quien nunca creó su PIN, igual: queda como al empezar.
    let rosa = ("Rosa", ROSA);
    agregar(&app, &dueno, 2, rosa).await.json(201);
    quitar(&app, &dueno, 2).await.json(200);
    let (codigo, vista) = con_su_codigo(&dar_codigo(&app, &dueno, 2).await);
    assert_eq!(vista["estado"], "por_entrar");
    usar(&app, con_codigo(ROSA, &codigo, PIN_NUEVO, 3))
        .await
        .token(201);
}

/// «Básico» y «Solo ver». En «Solo ver» no entra nadie nuevo, y a quien ya tiene acceso sí se le da su código.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_en_basico_y_en_solo_ver(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 1, M).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    quitar(&app, &dueno, 2).await.json(200);
    let nuevo = ("Luz", "900000012");
    prueba.vencer_hace(&bodega_id(1), DIA).await;
    let antes = prueba.foto_sin_intentos().await;
    let r = agregar(&app, &dueno, 3, nuevo).await;
    assert_eq!(r.par(), SOLO_VER, "crear");
    let r = dar_codigo(&app, &dueno, 2).await;
    assert_eq!(r.par(), SOLO_VER, "devolver el acceso");
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    let (codigo, _) = con_su_codigo(&dar_codigo(&app, &dueno, 1).await);
    // Repetir el pedido con que se agregó es también darle un código.
    let (otro, _) = con_su_codigo(&agregar(&app, &dueno, 1, M).await);
    let r = usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
    let maria = usar(&app, con_codigo(MARIA, &otro, PIN_NUEVO, 2)).await;
    let maria = maria.token(201);
    assert_eq!(listar(&app, &maria).await.json(200)["solo_ver"], true);
    quitar(&app, &dueno, 1).await.json(200);

    prueba.al_dia(&bodega_id(1)).await;
    en_basico(&prueba, 1).await;
    let antes = prueba.foto_sin_intentos().await;
    let r = agregar(&app, &dueno, 3, nuevo).await;
    assert_eq!(r.par(), PLAN_SIN_VENDEDORES);
    for n in [1, 2] {
        let r = dar_codigo(&app, &dueno, n).await;
        assert_eq!(r.par(), PLAN_SIN_VENDEDORES);
    }
    // Va antes que `vendedor_ya_guardado`: el mismo `id`, con sus datos o con otros.
    for datos in [M, nuevo] {
        let r = agregar(&app, &dueno, 1, datos).await;
        assert_eq!(r.par(), PLAN_SIN_VENDEDORES);
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
}

/// «El `id` del dueño, o de otra bodega»: 404 al dar un código y al quitar. Con el de un vendedor de otra bodega
/// se puede agregar a alguien: son dos personas, y la otra no cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_id_del_dueno_o_de_otra_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_dueno(3).await;
    prueba.con_vendedor(3, 7, ("Ana", "900000013")).await;
    let ana = prueba.abierta("900000013", 7).await;
    let mio = format!(
        "SELECT id::text FROM usuarios WHERE bodega_id = '{}' AND rol = 'dueno'",
        bodega_id(1)
    );
    let mio = prueba.filas(&mio).await.remove(0);
    let del_vecino = format!(
        "SELECT id::text FROM usuarios WHERE bodega_id = '{}' AND rol = 'dueno'",
        bodega_id(3)
    );
    let del_vecino = prueba.filas(&del_vecino).await.remove(0);
    let antes = prueba.foto_sin_intentos().await;
    for id in [mio.clone(), del_vecino, vendedor_id(7), foto_id(1)] {
        let ruta = format!("{VENDEDORES}/{id}");
        let codigo = format!("{ruta}/codigos-de-pin");
        let cuerpo = Some(json!({ "pin": PIN }));
        let r = pedir(&app, "POST", &codigo, Some(&dueno), cuerpo).await;
        assert_eq!(r.par(), VENDEDOR_NO_EXISTE, "código para {id}");
        let r = pedir(&app, "DELETE", &ruta, Some(&dueno), None).await;
        assert_eq!(r.par(), VENDEDOR_NO_EXISTE, "quitar {id}");
    }
    // Agregar con el del dueño es pisar a otra persona.
    let cuerpo = datos_de_vendedor("María", MARIA, PIN);
    let ruta = format!("{VENDEDORES}/{mio}");
    let r = pedir(&app, "PUT", &ruta, Some(&dueno), Some(cuerpo)).await;
    assert_eq!(r.par(), VENDEDOR_YA_GUARDADO);
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    assert_eq!(listar(&app, &ana).await.par(), SIN_PRODUCTOS);

    let filas_del_vecino = prueba.foto(Some(&bodega_id(3))).await;
    let r = agregar(&app, &dueno, 7, M).await;
    assert_eq!(con_su_codigo(&r).1["nombre"], "María");
    quitar(&app, &dueno, 7).await.json(200);
    assert_eq!(prueba.foto(Some(&bodega_id(3))).await, filas_del_vecino);
}

/// Quien todavía no creó su PIN recibe al ingresar lo mismo que un número sin cuenta: el mismo cuerpo y el mismo
/// intento contado, y el servidor le pregunta a la base las mismas veces.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_sin_pin_es_como_un_numero_sin_cuenta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    prueba.bodega_al_dia(1).await;
    prueba.por_entrar(1, 1, M).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    prueba.por_entrar(1, 3, ("Luz", "900000012")).await;
    prueba.codigo_puesto("900000012", CODIGO).await;
    let (puerto, preguntas) = paso_que_cuenta(conexion.get_port()).await;
    let grupo = |rol| {
        PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.clone().port(puerto).username(rol))
    };
    let plataforma = grupo("mb_plataforma");
    let base = Base::desde_grupos(grupo("mb_tienda"), plataforma.clone());
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    let antes = prueba.foto_sin_intentos().await;
    let mut veces = Vec::new();
    for vuelta in 0..3 {
        veces.clear();
        for (caso, celular) in [
            ("sin cuenta", NADIE),
            ("sin PIN", MARIA),
            ("sin PIN y con código", "900000012"),
            ("con PIN", ROSA),
        ] {
            let van = preguntas.load(Ordering::SeqCst);
            // El que probaría primero quien sabe cómo se guarda: vacío no es el de nadie.
            let r = entrar_con(&app, (celular, OTRO_PIN), 9, json!({})).await;
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{caso}, vuelta {vuelta}");
            while plataforma.num_idle() < 1 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            veces.push((caso, preguntas.load(Ordering::SeqCst) - van));
        }
    }
    let (_, esperadas) = veces[0];
    assert!(esperadas >= 3, "no pasó por el paso: {veces:?}");
    assert!(
        veces.iter().all(|(_, van)| *van == esperadas),
        "el trabajo no es el mismo: {veces:?}"
    );
    // Tres por número en sus dos topes, y doce en la conexión.
    prueba.quedan_contados(4 * 3 * 2 + 12).await;
    assert_eq!(prueba.foto_sin_intentos().await, antes);
}

// --- CA-3 ---

/// «Un número con cuenta en otra bodega: 409», sea de quien sea. Libre apenas lo quitan ahí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_numero_ajeno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let vecino = prueba.bodega_al_dia(3).await;
    prueba.con_vendedor(3, 7, M).await;
    let (_, rosa) = con_su_codigo(&agregar(&app, &vecino, 8, ("Rosa", ROSA)).await);
    assert_eq!(rosa["estado"], "por_entrar");
    let antes = prueba.foto_sin_intentos().await;
    for (caso, celular) in [
        ("un dueño", VECINO),
        ("una vendedora con PIN", MARIA),
        ("una con un código que sirve", ROSA),
        ("el del propio dueño", DUENO),
    ] {
        let r = agregar(&app, &dueno, 1, ("Alguien", celular)).await;
        assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA, "{caso}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    quitar(&app, &vecino, 7).await.json(200);
    agregar(&app, &dueno, 1, M).await.json(201);
    // Ahora es la otra quien no puede devolverle el acceso.
    let antes = prueba.foto_sin_intentos().await;
    let r = dar_codigo(&app, &vecino, 7).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    // Y también queda libre para abrir una bodega.
    quitar(&app, &dueno, 1).await.json(200);
    let suya = registro("La de María", MARIA, PIN);
    let r = registrar(&app, &bodega_id(4), suya).await;
    assert_eq!(r.json(201)["rol"], "dueno");
    let r = dar_codigo(&app, &dueno, 1).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);
}

/// «Un número ocupado por error»: quien nunca creó su PIN y no tiene un código que sirva pierde el lugar cuando
/// otra persona se registra con ese número o lo agregan en otra bodega. Con un código que sirve, o con PIN, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_sin_pin_y_vencido_no_frena_a_nadie(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let vecino = prueba.bodega_al_dia(3).await;
    let (codigo, _) = con_su_codigo(&agregar(&app, &dueno, 1, M).await);
    let suya = registro("La de María", MARIA, PIN);
    let r = registrar(&app, &bodega_id(4), suya.clone()).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO, "su código todavía sirve");
    prueba.creado_hace("25 hours").await;
    registrar(&app, &bodega_id(4), suya).await.token(201);
    let lista = ver_vendedores(&app, &dueno).await;
    assert_eq!(como_estan(&lista), ["María|sin_acceso"]);
    let r = usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);

    // Lo mismo si la agregan en otra bodega; también si su código lo borró el administrador al renovarse.
    for (n, celular, borrado) in [(2, ROSA, false), (3, "900000012", true)] {
        let datos = ("Rosa", celular);
        agregar(&app, &dueno, n, datos).await.json(201);
        let r = agregar(&app, &vecino, n, datos).await;
        assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);
        if borrado {
            prueba.sql("DELETE FROM codigos_de_pin").await;
        } else {
            prueba.creado_hace("25 hours").await;
        }
        agregar(&app, &vecino, n, datos).await.json(201);
        let aqui = ver_vendedores(&app, &dueno).await.json(200);
        let suyo = aqui["vendedores"].as_array().unwrap().iter();
        let suyo: Vec<&Value> = suyo.filter(|v| v["celular"] == celular).collect();
        assert_eq!(suyo.len(), 1);
        assert_eq!(suyo[0]["estado"], "sin_acceso");
    }

    // Un PIN creado prueba que aceptó: aunque no tenga código, solo lo libera su dueño.
    prueba.con_vendedor(1, 5, ("Ana", "900000013")).await;
    let de_ana = registro("La de Ana", "900000013", OTRO_PIN);
    let r = registrar(&app, &bodega_id(5), de_ana).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO);
    let r = agregar(&app, &vecino, 5, ("Ana", "900000013")).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);
}

/// También en la misma bodega: agregar ese número con otro `id`, como quien lo escribió mal la primera vez, o
/// devolverle el acceso a quien lo tenía antes. Mientras haya un código que sirva, o un PIN, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_se_suelta_tambien_en_la_misma_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    agregar(&app, &dueno, 1, ("Mari", MARIA)).await.json(201);
    let r = agregar(&app, &dueno, 2, M).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA, "su código todavía sirve");
    prueba.creado_hace("25 hours").await;
    agregar(&app, &dueno, 2, M).await.json(201);
    let lista = ver_vendedores(&app, &dueno).await;
    assert_eq!(como_estan(&lista), ["María|por_entrar", "Mari|sin_acceso"]);
    // Devolverle el acceso a la primera: con el código vivo de la otra, no; vencido, sí.
    let r = dar_codigo(&app, &dueno, 1).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);
    prueba.creado_hace("25 hours").await;
    let (codigo, _) = con_su_codigo(&dar_codigo(&app, &dueno, 1).await);
    let lista = ver_vendedores(&app, &dueno).await;
    assert_eq!(como_estan(&lista), ["Mari|por_entrar", "María|sin_acceso"]);
    usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2))
        .await
        .token(201);
    let r = dar_codigo(&app, &dueno, 2).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA, "ya creó su PIN");
}

/// Dos bodegas agregan a la vez a la misma persona, que hasta ahora ocupaba su lugar en una tercera con un código
/// vencido: entra en una sola, y nadie se traba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_bodegas_piden_el_mismo_numero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, una) = bodega(&prueba).await;
    let otra = prueba.bodega_al_dia(3).await;
    prueba.con_dueno(4).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let candados = fuera(&prueba).await;
    for ronda in 1..=10 {
        prueba.olvidar_intentos().await;
        let celular = format!("90010{ronda:04}");
        let datos = || datos_de_vendedor("María", &celular, PIN);
        prueba.por_entrar(4, ronda, ("María", &celular)).await;
        let pide = |app: &Router, token: &String| {
            let encargo = Encargo::json("PUT", ruta_vendedor(ronda), datos());
            (app.clone(), Some(token.clone()), encargo)
        };
        let pedidos = [pide(&servidores[0], &una), pide(&servidores[1], &otra)];
        let (r, cruzados) = uno_tras_otro(&prueba, &candados, &[1, 3], pedidos).await;
        assert!(cruzados, "ronda {ronda}");
        assert_eq!(estados(&r), [201, 409], "ronda {ronda}");
        let perdio = r.iter().find(|r| r.estado == 409).unwrap();
        assert_eq!(perdio.par(), NUMERO_DE_OTRA_CUENTA);
        let activas =
            format!("SELECT count(*)::text FROM usuarios WHERE celular = '{celular}' AND activo");
        assert_eq!(prueba.filas(&activas).await, ["1"], "ronda {ronda}");
        // Para no llenar los diez de cada una.
        prueba
            .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
            .await;
    }
}

// --- La lista ---

/// Primero los que tienen acceso, por nombre; después, los 20 últimos que se crearon entre los que no. `usado` es
/// el uso más nuevo de cualquiera de sus sesiones. `tope`: 10, y 0 en Básico.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_la_lista(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let vecino = prueba.bodega_al_dia(3).await;
    let vacia = json!({ "vendedores": [], "tope": 10 });
    assert_eq!(ver_vendedores(&app, &dueno).await.json(200), vacia);

    let ya = reloj();
    for (n, nombre, celular) in [
        (1, "Rosa", ROSA),
        (2, "Ana", "900000013"),
        (3, "María", MARIA),
    ] {
        prueba.con_vendedor(1, n, (nombre, celular)).await;
    }
    // Rosa usó la app hace 2 horas en un celular que ya cerró, y hace 5 en el que tiene abierto.
    for (n, usado) in [(20, ya - 5 * HORA), (21, ya - 2 * HORA)] {
        let abierta = Abierta {
            n,
            celular: ROSA,
            aparato: n,
            modelo: None,
            entro: ya - 9 * HORA,
            usado,
        };
        prueba.abrir(&abierta).await;
    }
    prueba.cerrada(21, "salir", ya - HORA).await;
    let (_, maria) = con_su_codigo(&dar_codigo(&app, &dueno, 3).await);
    assert_eq!(maria["usado"], Value::Null);
    // 22 sin acceso, creados uno tras otro: los dos más antiguos ya no salen.
    prueba
        .sql(&format!(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash, nombre, activo, por_plan, creado_en)
             SELECT '{}', ('5e4dedae-0000-4000-8000-' || lpad((100 + n)::text, 12, '0'))::uuid,
                    '9100000' || (10 + n), 'vendedor', 'x', 'Antiguo ' || n, false, n = 22,
                    now() - (100 - n) * interval '1 day'
               FROM generate_series(1, 22) n",
            bodega_id(1)
        ))
        .await;

    let lista = ver_vendedores(&app, &dueno).await;
    let mut esperados: Vec<String> = ["Ana", "María", "Rosa"]
        .iter()
        .map(|nombre| format!("{nombre}|con_acceso"))
        .collect();
    esperados.push("Antiguo 22|sin_acceso_por_plan".to_owned());
    esperados.extend((3..22).rev().map(|n| format!("Antiguo {n}|sin_acceso")));
    assert_eq!(como_estan(&lista), esperados);
    let lista = lista.json(200);
    assert_eq!(lista["tope"], 10);
    let vence = lista["vendedores"][1]["codigo_vence"].as_i64().unwrap();
    cerca(vence, ya + UN_DIA_EN_MS, ya, "cuándo vence el de María");
    assert_eq!(
        [&lista["vendedores"][0], &lista["vendedores"][2]],
        [
            &se_ve(2, ("Ana", "900000013"), "con_acceso", Value::Null),
            &se_ve(1, ("Rosa", ROSA), "con_acceso", json!(ya - 2 * HORA)),
        ]
    );
    // Cada bodega, los suyos.
    assert_eq!(ver_vendedores(&app, &vecino).await.json(200), vacia);
    en_basico(&prueba, 3).await;
    let sin_ninguno = json!({ "vendedores": [], "tope": 0 });
    assert_eq!(ver_vendedores(&app, &vecino).await.json(200), sin_ninguno);
}

/// Los que se pusieron a mano antes de esta spec tienen PIN y no nombre: salen como «Vendedor», y se les puede dar un
/// código y quitar como a cualquiera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_uno_puesto_a_mano_no_tiene_nombre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.vendedor(&bodega_id(1), MARIA).await;
    let r = ver_vendedores(&app, &dueno).await;
    assert_eq!(como_estan(&r), ["Vendedor|con_acceso"]);
    let id = r.json(200)["vendedores"][0]["id"].clone();
    let ruta = format!("{VENDEDORES}/{}", id.as_str().unwrap());
    let codigo = format!("{ruta}/codigos-de-pin");
    let cuerpo = Some(json!({ "pin": PIN }));
    let r = pedir(&app, "POST", &codigo, Some(&dueno), cuerpo).await;
    assert_eq!(con_su_codigo(&r).1["nombre"], "Vendedor");
    let r = pedir(&app, "DELETE", &ruta, Some(&dueno), None).await;
    let r = r.json(200);
    assert_eq!(
        (&r["nombre"], &r["estado"]),
        (&json!("Vendedor"), &json!("sin_acceso"))
    );
}

// --- CA-10 ---

/// Con diez, el once recibe 409, y también quien vuelve. A quien ya tiene acceso sí se le da un código. Quitar a
/// uno deja su lugar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_vendedor_once(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 50, ("Rosa", ROSA)).await;
    quitar(&app, &dueno, 50).await.json(200);
    // Nueve en la base, y el décimo por la ruta. Quien todavía no creó su PIN también cuenta.
    for n in 1..=9 {
        let celular = format!("91000000{n}");
        let datos = (&*format!("Vendedor {n}"), &*celular);
        if n % 2 == 0 {
            prueba.con_vendedor(1, n, datos).await;
        } else {
            prueba.por_entrar(1, n, datos).await;
        }
    }
    agregar(&app, &dueno, 10, M).await.json(201);
    let antes = prueba.foto_sin_intentos().await;
    let once = ("Luz", "900000012");
    let r = agregar(&app, &dueno, 11, once).await;
    assert_eq!(r.par(), TOPE_DE_VENDEDORES);
    let r = dar_codigo(&app, &dueno, 50).await;
    assert_eq!(r.par(), TOPE_DE_VENDEDORES, "devolver el acceso");
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    dar_codigo(&app, &dueno, 1).await.json(201);
    agregar(&app, &dueno, 10, M).await.json(201);
    quitar(&app, &dueno, 1).await.json(200);
    agregar(&app, &dueno, 11, once).await.json(201);
    let r = dar_codigo(&app, &dueno, 1).await;
    assert_eq!(r.par(), TOPE_DE_VENDEDORES);
}

/// Dos a la vez por el último lugar: entra uno, en cualquier orden.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_dos_a_la_vez_por_el_ultimo_lugar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let otro_celular = prueba.abierta(DUENO, 7).await;
    for n in 1..=9 {
        let celular = format!("91000000{n}");
        let datos = (&*format!("Vendedor {n}"), &*celular);
        prueba.con_vendedor(1, n, datos).await;
    }
    prueba.con_vendedor(1, 50, ("Rosa", ROSA)).await;
    quitar(&app, &dueno, 50).await.json(200);
    let servidores = [app, prueba.servidor(CLAVE)];
    let candados = fuera(&prueba).await;
    for vuelve_antes in [false, true] {
        let entra = (
            servidores[0].clone(),
            Some(dueno.clone()),
            Encargo::json(
                "PUT",
                ruta_vendedor(10),
                datos_de_vendedor("María", MARIA, PIN),
            ),
        );
        let vuelve = (
            servidores[1].clone(),
            Some(otro_celular.clone()),
            Encargo::json("POST", ruta_codigo_de(50), json!({ "pin": PIN })),
        );
        let en_orden = if vuelve_antes {
            [vuelve, entra]
        } else {
            [entra, vuelve]
        };
        let (r, cruzados) = uno_tras_otro(&prueba, &candados, &[1], en_orden).await;
        assert!(cruzados);
        r[0].json(201);
        assert_eq!(r[1].par(), TOPE_DE_VENDEDORES, "{vuelve_antes}");
        let activos = "SELECT count(*)::text FROM usuarios WHERE activo AND rol = 'vendedor'";
        assert_eq!(prueba.filas(activos).await, ["10"]);
        prueba
            .sql("DELETE FROM usuarios WHERE celular = '900000002'")
            .await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET activo = false WHERE celular = '{ROSA}'"
            ))
            .await;
    }
}

/// «Códigos por bodega: 20 en 24 horas». Un número de otra cuenta también cuenta; lo demás que no crea un código
/// se devuelve. Aparte de los 20 del administrador, y de cada bodega los suyos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_codigo_veintiuno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let vecino = prueba.bodega_al_dia(3).await;
    let admin = prueba.con_administrador().await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    quitar(&app, &dueno, 2).await.json(200);
    agregar(&app, &dueno, 1, M).await.json(201);
    // Lo que se devuelve. Con el PIN errado, cuatro: al quinto ya hay que esperar.
    for _ in 0..4 {
        let r = dar_codigo_con(&app, &dueno, 1, OTRO_PIN).await;
        assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
    }
    for _ in 0..5 {
        let r = dar_codigo(&app, &dueno, 99).await;
        assert_eq!(r.par(), VENDEDOR_NO_EXISTE);
        let r = agregar(&app, &dueno, 1, ("Otra", MARIA)).await;
        assert_eq!(r.par(), VENDEDOR_YA_GUARDADO);
        prueba.vencer_hace(&bodega_id(1), DIA).await;
        assert_eq!(dar_codigo(&app, &dueno, 2).await.par(), SOLO_VER);
        prueba.al_dia(&bodega_id(1)).await;
        en_basico(&prueba, 1).await;
        let r = dar_codigo(&app, &dueno, 2).await;
        assert_eq!(r.par(), PLAN_SIN_VENDEDORES);
        prueba.sql("UPDATE bodegas SET plan = 'negocio'").await;
    }
    // Va uno. Diez números ajenos y nueve códigos más: los 20 del día.
    for _ in 0..10 {
        let r = agregar(&app, &dueno, 4, ("Luz", VECINO)).await;
        assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);
    }
    let mut ultimo = String::new();
    for _ in 0..9 {
        ultimo = con_su_codigo(&dar_codigo(&app, &dueno, 1).await).0;
    }
    let antes = prueba.foto_sin_intentos().await;
    let falta = dar_codigo(&app, &dueno, 1).await.espera(DEMASIADOS_CODIGOS);
    assert!((86_000..=86_400).contains(&falta), "{falta}");
    let r = agregar(&app, &dueno, 5, ("Luz", "900000012")).await;
    r.espera(DEMASIADOS_CODIGOS);
    // Ni así se averigua un número.
    let r = agregar(&app, &dueno, 5, ("Luz", VECINO)).await;
    r.espera(DEMASIADOS_CODIGOS);
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    // El último sigue sirviendo, y quitar no tiene tope.
    usar(&app, con_codigo(MARIA, &ultimo, PIN_NUEVO, 2))
        .await
        .token(201);
    quitar(&app, &dueno, 1).await.json(200);
    // La vecina y el administrador tienen los suyos.
    let r = agregar(&app, &vecino, 6, ("Luz", "900000012")).await;
    r.json(201);
    crear_codigo(&app, &admin, 1).await.json(201);
    prueba.pasan("24 hours").await;
    dar_codigo(&app, &dueno, 1).await.json(201);
}

/// Los 20 del administrador no le quitan ninguno al dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_los_del_administrador_van_aparte(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let admin = prueba.con_administrador().await;
    for _ in 0..20 {
        crear_codigo(&app, &admin, 1).await.json(201);
    }
    crear_codigo(&app, &admin, 1)
        .await
        .espera(DEMASIADOS_CODIGOS);
    agregar(&app, &dueno, 1, M).await.json(201);
}

/// Con cinco celulares abiertos, María recibe 409 sin lista y conserva su código: al cerrar uno, el mismo sirve.
/// Al dueño no lo frena nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_con_cinco_celulares_conserva_su_codigo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    for n in 3..=6 {
        prueba.abierta(ROSA, n).await;
    }
    let (codigo, _) = con_su_codigo(&agregar(&app, &dueno, 1, M).await);
    let antes = prueba.foto_sin_intentos().await;
    for _ in 0..2 {
        let r = usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2)).await;
        assert_eq!(tope(&r), json!([]));
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    // En uno que ya está abierto sí entra: no ocupa otro lugar.
    let r = usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 3)).await;
    let maria = r.token(201);
    assert_eq!(listar(&app, &maria).await.par(), SIN_PRODUCTOS);
    assert_eq!(prueba.sin_cerrar().await, [1, 3, 4, 5, 6]);

    // Y en otro, cuando se cierra uno. Uno suyo que se va a cerrar no cuenta.
    let (codigo, _) = con_su_codigo(&dar_codigo(&app, &dueno, 1).await);
    let r = usar(&app, con_codigo(MARIA, &codigo, OTRO_PIN, 2)).await;
    assert_eq!(tope(&r), json!([]));
    prueba
        .sql(&format!(
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'salir'
              WHERE dispositivo = '{}'",
            aparato(6)
        ))
        .await;
    usar(&app, con_codigo(MARIA, &codigo, OTRO_PIN, 2))
        .await
        .token(201);
    let r = entrar_con(&app, (MARIA, PIN_NUEVO), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

// --- CA-11 ---

/// Con el celular abierto del dueño y sin su PIN nadie da acceso: cinco errores, y hay que esperar 15 minutos
/// aunque después lo sepa. Quitar no lo pide. Son los mismos cinco de «Cambiar mi PIN».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_sin_su_pin_nadie_da_acceso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.con_vendedor(1, 1, M).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    quitar(&app, &dueno, 1).await.json(200);
    let antes = prueba.foto_sin_intentos().await;
    // María, despedida, con el celular del dueño: prueba el suyo y otros.
    for n in 1..=2 {
        let r = dar_codigo_con(&app, &dueno, 1, OTRO_PIN).await;
        assert_eq!(r.par(), PIN_ACTUAL_ERRADO, "{n}");
        let cuerpo = datos_de_vendedor("Prima", NADIE, OTRO_PIN);
        let r = pedir(&app, "PUT", &ruta_vendedor(9), Some(&dueno), Some(cuerpo)).await;
        assert_eq!(r.par(), PIN_ACTUAL_ERRADO, "{n}");
    }
    let r = cambiar_pin(&app, &dueno, OTRO_PIN, PIN_NUEVO).await;
    assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
    // Van cinco. Ni con el bueno, por ninguna de las tres.
    let espera = dar_codigo(&app, &dueno, 1)
        .await
        .espera(DEMASIADOS_INTENTOS);
    assert!((890..=900).contains(&espera), "{espera}");
    let r = agregar(&app, &dueno, 9, ("Prima", NADIE)).await;
    r.espera(DEMASIADOS_INTENTOS);
    let r = cambiar_pin(&app, &dueno, PIN, PIN_NUEVO).await;
    r.espera(DEMASIADOS_INTENTOS);
    // Solo quedó anotado el bloqueo.
    let mut quedo = prueba.foto_sin_intentos().await;
    quedo.retain(|fila| antes.binary_search(fila).is_err() && !antes.contains(fila));
    assert!(
        quedo.iter().all(|fila| fila.starts_with("bitacora ")) && quedo.len() <= 1,
        "{quedo:?}"
    );
    // Quitar no lo pide: es reversible y urge.
    quitar(&app, &dueno, 2).await.json(200);
    // El dueño sigue entrando desde otro celular, y a los 15 minutos ya se puede.
    prueba.pasan("15 minutes").await;
    dar_codigo(&app, &dueno, 1).await.json(201);
}

/// Un vendedor no llega a que se le compare un PIN: 403, y no gasta intentos de nadie.
///
/// Pasa hoy, porque el esqueleto ya mira quién es. Falla si B1 revisa el PIN antes que el rol.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_un_vendedor_no_se_da_acceso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _) = bodega(&prueba).await;
    prueba.con_vendedor(1, 1, M).await;
    prueba.con_vendedor(1, 2, ("Rosa", ROSA)).await;
    let maria = prueba.abierta(MARIA, 2).await;
    let antes = prueba.foto(None).await;
    for pin in [PIN, OTRO_PIN] {
        for n in [1, 2, 9] {
            let r = dar_codigo_con(&app, &maria, n, pin).await;
            assert_eq!(r.par(), SOLO_DUENO);
            let cuerpo = datos_de_vendedor("Prima", NADIE, pin);
            let r = pedir(&app, "PUT", &ruta_vendedor(n), Some(&maria), Some(cuerpo)).await;
            assert_eq!(r.par(), SOLO_DUENO);
            assert_eq!(quitar(&app, &maria, n).await.par(), SOLO_DUENO);
        }
    }
    assert_eq!(ver_vendedores(&app, &maria).await.par(), SOLO_DUENO);
    assert_eq!(prueba.foto(None).await, antes, "ni un intento contado");
}
