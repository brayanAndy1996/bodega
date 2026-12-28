//! Ataques al panel del administrador (spec 020, A1). Lo que ya prueban `base_panel_*` y
//! `base_administrador` no se repite aquí.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::pin::pin;
use std::task::Poll;
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::panel::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Otra conexión, distinta por número.
fn desde_otra(app: &Router, n: usize) -> Router {
    desde(app, &format!("203.0.113.{n}"))
}

/// Deja avanzar un pedido `pasos` veces y lo corta ahí, como hace una conexión que se cae. Da la respuesta
/// si alcanzó a terminar.
async fn cortado_en<T>(pasos: usize, pedido: impl Future<Output = T>) -> Option<T> {
    let mut pedido = pin!(pedido);
    let mut van = 0;
    std::future::poll_fn(|cx| {
        if van == pasos {
            return Poll::Ready(None);
        }
        van += 1;
        match pedido.as_mut().poll(cx) {
            Poll::Ready(r) => Poll::Ready(Some(r)),
            // El corte llega al siguiente aviso; si ya no toca otro, ahora mismo.
            Poll::Pending => {
                if van == pasos {
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        }
    })
    .await
}

/// Espera a que la base termine lo que dejó un pedido cortado: se guarda o se deshace.
async fn en_calma(prueba: &Prueba) {
    let ocupadas = "SELECT count(*)::text FROM pg_stat_activity
                     WHERE datname = current_database() AND usename = 'mb_plataforma'
                       AND state <> 'idle'";
    let inicio = Instant::now();
    while prueba.filas(ocupadas).await != ["0"] {
        assert!(
            inicio.elapsed() < Duration::from_secs(5),
            "la base no terminó"
        );
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}

fn pide(texto: &str) -> Value {
    json!({ "filtro": "todas", "texto": texto })
}

// --- Entrar ---

/// Lo que ningún teclado escribe: un nulo, cifras de otra escritura, letras que al pasar a minúsculas son
/// otras. Es un dato errado o una búsqueda sin resultados, nunca un «el servidor está ocupado».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn los_textos_raros_no_son_un_503(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let codigo = cuenta.codigo();
    let arabes: String = codigo
        .bytes()
        .map(|c| char::from_u32(0x0660 + u32::from(c - b'0')).unwrap())
        .collect();
    let largo = "a".repeat(9_000);
    for (n, (usuario, clave, codigo)) in [
        ("ejem\0plo", cuenta.clave.as_str(), codigo.as_str()),
        ("ejemplo\0", &cuenta.clave, &codigo),
        (EJEMPLO, "\0", &codigo),
        (EJEMPLO, &format!("{}\0", cuenta.clave), &codigo),
        (EJEMPLO, &cuenta.clave, "\0"),
        (EJEMPLO, &cuenta.clave, &format!("{codigo}0")),
        ("' OR true --", &cuenta.clave, &codigo),
        ("%", &cuenta.clave, &codigo),
        (&largo, &cuenta.clave, &codigo),
        (EJEMPLO, &largo, &codigo),
        ("", "", ""),
    ]
    .into_iter()
    .enumerate()
    {
        prueba.olvidar_intentos().await;
        let r = entrar_al_panel(&app, ingreso_del_panel(usuario, clave, codigo)).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "caso {n}");
    }
    prueba.olvidar_intentos().await;
    let r = cuenta.entra(&app, &arabes).await;
    assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "cifras árabes");
    prueba.olvidar_intentos().await;
    let token = cuenta.entra(&app, &codigo).await.token(201);

    prueba.sembrar(&inventada(1)).await;
    for texto in [
        "\0",
        "Bodega\0",
        "900\0 000",
        "\u{202e}agedoB",
        "\u{feff}",
        "٩٠٠",
        "𝟗𝟎𝟎",
        "+",
        "---",
        "+51",
        "+51 +51 +51",
        "\\%",
        "\\\\\\",
        "\u{301}\u{301}\u{301}",
    ] {
        let r = buscar(&app, &token, pide(texto)).await;
        assert!([200, 400].contains(&r.estado), "{texto:?}: {}", r.texto);
    }
}

/// La cabecera que pone un proxy no le da a quien adivina una conexión nueva en cada intento.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn inventar_de_donde_viene_no_evita_el_freno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let servidor = prueba.servidor(CLAVE);
    let app = desde_otra(&servidor, 1);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let mut vistos = Vec::new();
    for n in 0..11 {
        let cuerpo = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000").to_string();
        let pedido = Request::post(INGRESO)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", format!("198.51.100.{n}"))
            .header("x-real-ip", format!("198.51.100.{n}"))
            .header("forwarded", format!("for=198.51.100.{n}"))
            .body(Body::from(cuerpo))
            .unwrap();
        vistos.push(enviar(&app, pedido).await.estado);
    }
    assert_eq!(vistos, [[401; 10].as_slice(), &[429]].concat());
    // El administrador, desde la suya, entra.
    let suya = desde_otra(&servidor, 2);
    cuenta.entra(&suya, &cuenta.codigo()).await.token(201);
}

/// Con los tres datos bien y mala señal: el pedido se corta en cada paso. No se gasta ningún tope, así que
/// el administrador no queda afuera por su internet.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_un_ingreso_bueno_no_deja_afuera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    for pasos in 1.. {
        assert!(pasos < 200, "no terminó");
        prueba.codigos_sin_usar().await;
        prueba.olvidar_intentos().await;
        let entrado = cortado_en(pasos, cuenta.entra(&app, &cuenta.codigo())).await;
        // Uno errado desde la misma conexión hace fila detrás: cuando responde, el cortado ya terminó.
        let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
        let r = entrar_al_panel(&app, errado).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
        prueba.quedan_contados(1).await;
        if let Some(r) = entrado {
            r.token(201);
            break;
        }
    }
}

/// Espera a que haya tantos detenidos en un candado de la base, del servidor o de la orden.
async fn esperan_candado(prueba: &Prueba, cuantos: usize) {
    let detenidos = "SELECT count(*)::text FROM pg_stat_activity
                      WHERE datname = current_database() AND wait_event_type = 'Lock'";
    let inicio = Instant::now();
    while prueba.filas(detenidos).await != [cuantos.to_string()] {
        assert!(inicio.elapsed() < Duration::from_secs(2), "no se cruzaron");
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}

/// La persona renueva su cuenta porque le robaron la contraseña, y el ladrón entra con lo de antes en ese
/// mismo instante. Llegue quien llegue primero, al terminar no queda ninguna sesión abierta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn renovar_mientras_entra_el_ladron(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for (ladron_primero, responde) in [(true, 201), (false, 401)] {
        let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
        let mut fuera = desde_fuera(&prueba).await;
        sqlx::raw_sql("SELECT id FROM administradores FOR UPDATE")
            .execute(&mut *fuera)
            .await
            .unwrap();
        // El segundo sale cuando el primero ya está detenido en la fila de la cuenta.
        let ladron = async {
            if !ladron_primero {
                esperan_candado(&prueba, 1).await;
            }
            cuenta.entra(&app, &cuenta.codigo()).await.estado
        };
        let renueva = async {
            if ladron_primero {
                esperan_candado(&prueba, 1).await;
            }
            prueba.crea_al_administrador(EJEMPLO).await
        };
        let suelta = async {
            esperan_candado(&prueba, 2).await;
            fuera.rollback().await.unwrap();
        };
        let (estado, nueva, ()) = tokio::join!(ladron, renueva, suelta);
        assert_eq!(estado, responde);
        assert_eq!(prueba.sesiones_del_panel_abiertas().await, 0);
        // Y quien renovó entra.
        let token = nueva.entra(&app, &nueva.codigo()).await.token(201);
        salir_del_panel(&app, &token).await;
    }
}

/// Ningún token de un lado sirve de algo en el otro, tampoco como el de una sesión anterior.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_token_no_cruza_de_lado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let admin = cuenta.entra(&app, &cuenta.codigo()).await.token(201);
    prueba.sembrar(&inventada(1)).await;
    let dueno = ingresar(&app, &celular_de(1), PIN).await.token(201);
    // Con el del panel como pase y un PIN errado no se entra, y con el bueno la sesión es solo de la bodega.
    let r = ingresar_con_pase(&app, &celular_de(1), "135792", &admin).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let otra = ingresar_con_pase(&app, &celular_de(1), PIN, &admin)
        .await
        .token(201);
    for token in [&dueno, &otra] {
        let r = buscar(&app, token, pide("")).await;
        assert_eq!(r.par(), SIN_SESION_DEL_PANEL);
        assert_eq!(
            salir_del_panel(&app, token).await.par(),
            SIN_SESION_DEL_PANEL
        );
    }
    // Salir de un lado con el del otro no cierra nada.
    assert_eq!(salir(&app, &admin).await.estado, 401);
    buscar(&app, &admin, pide("")).await.json(200);
}

/// Una dirección que no existe, o con otro verbo, tampoco se guarda en el navegador.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_no_existe_tampoco_se_guarda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let token = prueba.con_administrador().await;
    for (metodo, ruta) in [
        ("GET", "/v1/panel/otra".to_owned()),
        ("GET", INGRESO.to_owned()),
        ("PATCH", ruta_bodega(1)),
        ("GET", "/v1/panel/bodegas/900000001".to_owned()),
        ("DELETE", ruta_bodega(1)),
    ] {
        let (r, cabeceras) = pedir_con_cabeceras(&app, metodo, &ruta, Some(&token), None).await;
        assert!(
            (400..500).contains(&r.estado),
            "{metodo} {ruta}: {}",
            r.estado
        );
        assert!(!r.texto.contains("900000001"), "{}", r.texto);
        assert_eq!(
            cabeceras["cache-control"], "no-store",
            "{metodo} {ruta}: {}",
            r.estado
        );
    }
}

// --- Activar ---

/// Activar y deshacer, cortados en cada paso: se hace entero o no se hace. Repetir deja un solo pago y un
/// solo celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_en_cada_paso_no_deja_nada_a_medias(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    let mut termino = false;
    let mut ronda = 0;
    let como_esta = async || {
        let abiertos = prueba.sin_cerrar().await.len();
        let anotadas = prueba.bitacora_del_panel().await.len();
        let filas = prueba.libro_de_pagos().await.len();
        let plan = prueba.suscripcion(1).await;
        (plan.starts_with("basico"), filas, anotadas, abiertos)
    };
    while !termino {
        ronda += 1;
        assert!(ronda < 200, "no terminó");
        prueba.sql("DELETE FROM sesiones").await;
        for n in 1..=3 {
            prueba.sesion(&celular_de(1), &aparato(n), n).await;
        }
        let (_, filas, anotadas, _) = como_esta().await;
        let vista = ver_bodega(&app, &admin, 1).await.json(200);
        let ultimo = vista["si_activas"][0].as_str().unwrap();
        let datos = datos_de_activacion("basico", 1, 3_000, ultimo);
        let pasos = usize::try_from(ronda).unwrap();
        let r = cortado_en(pasos, activar(&app, &admin, (1, ronda), datos.clone())).await;
        termino = r.is_some();
        en_calma(&prueba).await;
        let quedo = como_esta().await;
        assert!(
            [
                (false, filas, anotadas, 3),
                (true, filas + 1, anotadas + 1, 1)
            ]
            .contains(&quedo),
            "cortado en {pasos}: {quedo:?}"
        );
        activar(&app, &admin, (1, ronda), datos).await.json(200);
        let hecha = (true, filas + 1, anotadas + 1, 1);
        assert_eq!(como_esta().await, hecha);

        let _ = cortado_en(pasos, deshacer(&app, &admin, (1, ronda))).await;
        en_calma(&prueba).await;
        let quedo = como_esta().await;
        let deshecha = (false, filas + 2, anotadas + 2, 1);
        assert!([hecha, deshecha].contains(&quedo), "{pasos}: {quedo:?}");
        deshacer(&app, &admin, (1, ronda)).await.json(200);
        assert_eq!(como_esta().await, deshecha);
    }
}

/// Repetir el registro de la bodega desde otro celular, con la bodega ya en Básico: sigue habiendo uno solo
/// abierto, y el plan y la fecha son los del libro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn repetir_el_registro_no_abre_un_segundo_celular_en_basico(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    let bodega = bodega_id(1);
    let pedido = |n| {
        con(
            registro("Bodega inventada", &celular_de(1), PIN),
            "dispositivo",
            aparato(n),
        )
    };
    registrar(&app, &bodega, pedido(1)).await.token(201);
    activar_un_mes(&app, &admin, (1, 1), "basico")
        .await
        .json(200);
    let antes = prueba.suscripcion(1).await;
    for n in [1, 2] {
        let r = registrar(&app, &bodega, pedido(n)).await;
        let abiertos = prueba.sin_cerrar().await;
        assert!(
            abiertos.len() <= 1,
            "celular {n}, {}: {abiertos:?}",
            r.estado
        );
        assert_eq!(prueba.suscripcion(1).await, antes);
    }
}

/// El último día que dice el panel de una recién registrada es entero: lo que guarda el registro termina a
/// las 00:00 de Lima, y el filtro y el estado dicen lo mismo todo ese día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_prueba_de_una_recien_registrada_cubre_dias_enteros(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    let pedido = registro("Bodega inventada", &celular_de(1), PIN);
    registrar(&app, &bodega_id(1), pedido).await.token(201);
    let termina = prueba
        .filas("SELECT to_char(prueba_hasta AT TIME ZONE 'America/Lima', 'HH24:MI:SS.US') FROM bodegas")
        .await;
    assert_eq!(termina, ["00:00:00.000000"]);
    let ultimo = prueba
        .filas(
            "SELECT to_char((creada_en AT TIME ZONE 'America/Lima')::date + 15, 'YYYY-MM-DD') FROM bodegas",
        )
        .await;
    let vista = ver_bodega(&app, &admin, 1).await.json(200);
    assert_eq!(vista["bodega"]["ultimo_dia"], json!(ultimo[0]));
}

/// Con el rol del panel, y aunque se choque a propósito con un pago que ya está, el plan no se mueve sin una
/// fila nueva en el libro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_rol_del_panel_no_mueve_el_plan_sin_dejar_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    activar_un_mes(&app, &admin, (1, 1), "basico")
        .await
        .json(200);
    let (libro, antes) = (prueba.libro_de_pagos().await, prueba.suscripcion(1).await);
    let rol = sqlx::PgPool::connect(&prueba.url("mb_plataforma"))
        .await
        .unwrap();
    let choque = format!(
        "INSERT INTO pagos_suscripcion (bodega_id, id, administrador_id, meses, monto, plan, hasta)
         SELECT bodega_id, id, administrador_id, 12, 0, 'negocio', now() + interval '20 months'
           FROM pagos_suscripcion WHERE id = '{}'
         ON CONFLICT DO NOTHING",
        activacion_id(1)
    );
    let _ = sqlx::raw_sql(sqlx::AssertSqlSafe(choque))
        .execute(&rol)
        .await;
    assert_eq!(prueba.libro_de_pagos().await, libro);
    assert_eq!(prueba.suscripcion(1).await, antes, "cambió sin dejar fila");
}

/// El dueño tiene dos celulares abiertos y ahora mismo usa el 2. Al quedar en Básico queda siempre uno, y
/// es el 2 si el 1 lo usó hace más de 10 minutos. Con menos puede quedar cualquiera: el uso se anota cada 10
/// (`valores.md`, «Al pasar de Negocio a Básico»).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn en_basico_queda_uno_y_es_el_ultimo_pasados_10_minutos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    // Hace cuántos minutos se anotó cada uno. A los 9, usarlo no lo anota; a los 30, sí.
    for (ronda, [uno, dos]) in (1..).zip([[11, 9], [11, 30], [5, 9], [5, 30]]) {
        prueba.sql("DELETE FROM sesiones").await;
        let mut en_la_mano = String::new();
        for (n, hace) in [(1, uno), (2, dos)] {
            en_la_mano = prueba.sesion(&celular_de(1), &aparato(n), n).await;
            let hora = format!("now() - interval '{hace} minutes'");
            prueba
                .sql(&format!(
                    "UPDATE sesiones SET creada_en = {hora}, usada_en = {hora}
                      WHERE huella = sha256('{en_la_mano}')"
                ))
                .await;
        }
        listar(&app, &en_la_mano).await.json(200);
        activar_un_mes(&app, &admin, (1, ronda), "basico")
            .await
            .json(200);
        let abiertos = prueba.sin_cerrar().await;
        assert_eq!(abiertos.len(), 1, "{uno} y {dos}: {abiertos:?}");
        if uno > 10 {
            assert_eq!(abiertos, [2], "{uno} y {dos}");
        }
        deshacer(&app, &admin, (1, ronda)).await.json(200);
    }
}

/// Con la bodega tomada desde fuera, a la vez: activar en Básico, deshacer, entrar en otro celular, repetir
/// el registro desde otro, vender, cerrar un celular y salir. Nada se traba, y al soltar todo cuadra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todo_a_la_vez_en_la_misma_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let fuera = sqlx::PgPool::connect(&prueba.url("mb_migra"))
        .await
        .unwrap();
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let app = &servidores[0];
    let admin = prueba.con_administrador().await;
    let (bodega, dueno) = (bodega_id(1), celular_de(1));
    let alta = |n| {
        con(
            registro("Bodega inventada", &dueno, PIN),
            "dispositivo",
            aparato(n),
        )
    };
    registrar(app, &bodega, alta(9)).await.token(201);
    let mut cruces = 0;
    for ronda in 1..=20_u32 {
        prueba.olvidar_intentos().await;
        prueba.sql("DELETE FROM sesiones").await;
        for n in 1..=3 {
            prueba.sesion(&dueno, &aparato(n), n).await;
        }
        let token = |n: u32| Some(format!("{n:064x}"));
        let suya = &prueba
            .filas(&format!(
                "SELECT id::text FROM sesiones WHERE dispositivo = '{}'",
                aparato(2)
            ))
            .await[0];
        let vista = ver_bodega(app, &admin, 1).await.json(200);
        let datos =
            datos_de_activacion("basico", 1, 3_000, vista["si_activas"][0].as_str().unwrap());
        let mut mandados: Vec<Mandado> = vec![
            (
                "PUT",
                ruta_activacion(1, ronda),
                Some(admin.clone()),
                Some(datos),
            ),
            (
                "POST",
                "/v1/sesiones".to_owned(),
                None,
                Some(con(ingreso(&dueno, PIN), "dispositivo", aparato(4))),
            ),
            ("PUT", format!("/v1/bodegas/{bodega}"), None, Some(alta(5))),
            (
                "PUT",
                ruta_venta(ronda),
                token(1),
                Some(venta(&[otro_monto(300)], yape(), 300)),
            ),
            ("DELETE", ruta_celular(suya), token(1), None),
            ("DELETE", "/v1/sesiones/actual".to_owned(), token(3), None),
        ];
        if ronda > 1 {
            let anterior = ruta_activacion(1, ronda - 1);
            mandados.push(("DELETE", anterior, Some(admin.clone()), None));
        }
        let vueltas = ronda as usize % mandados.len();
        mandados.rotate_left(vueltas);
        let que: Vec<String> = mandados
            .iter()
            .map(|m| format!("{} {}", m.0, m.1))
            .collect();
        let (respuestas, cruzados) = cruzar(&prueba, &fuera, &servidores, mandados, 3).await;
        cruces += u32::from(cruzados);
        for (que, r) in que.iter().zip(&respuestas) {
            assert!(r.estado < 500, "ronda {ronda}: {que}: {}", r.texto);
        }
        if prueba.suscripcion(1).await.starts_with("basico") {
            let abiertos = prueba.sin_cerrar().await;
            assert!(abiertos.len() <= 1, "ronda {ronda}: {abiertos:?}");
        }
        // Cada fila del libro tiene la suya en la bitácora, y al revés.
        let anotadas = prueba.bitacora_del_panel().await;
        assert_eq!(anotadas.len(), prueba.libro_de_pagos().await.len());
        // Para que la ronda que sigue empiece en Negocio.
        let vista = ver_bodega(app, &admin, 1).await.json(200);
        if let Some(ultima) = vista["deshacer"]["activacion_id"].as_str() {
            let ruta = format!("{}/activaciones/{ultima}", ruta_bodega(1));
            pedir(app, "DELETE", &ruta, Some(&admin), None)
                .await
                .json(200);
        }
    }
    assert!(cruces > 0, "ninguna ronda llegó a cruzarse");
    assert_eq!(prueba.ventas().await.len(), 20, "se perdió una venta");
}

/// El administrador pega el celular como lo copia de WhatsApp o de sus contactos: con espacios que no se
/// parten y marcas que no se ven. Al registrarse, ese mismo texto se entiende.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_celular_pegado_se_encuentra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    let mut perdidos = Vec::new();
    for texto in [
        "900 000 001",
        "+51 900 000 001",
        "\u{202a}+51 900 000 001\u{202c}",
        "+51\u{a0}900\u{a0}000\u{a0}001",
        "900\u{202f}000\u{202f}001",
        "900\u{2011}000\u{2011}001",
        "51 900 000 001",
        "(+51) 900 000 001",
    ] {
        let hay = cuales_bodegas(&buscar(&app, &admin, pide(texto)).await);
        if hay != [1] {
            perdidos.push(texto);
        }
    }
    assert_eq!(perdidos, [""; 0]);
}

/// Los días difíciles del calendario, de punta a punta: lo que ofrece el panel es lo que suma PostgreSQL, y
/// activar deja justo eso.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn fin_de_mes_y_29_de_febrero_de_punta_a_punta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor_con_reloj().await;
    let admin = prueba.con_administrador().await;
    let dias = [
        "2027-02-27",
        "2027-02-28",
        "2027-03-01",
        "2027-08-31",
        "2027-12-31",
        "2028-01-29",
        "2028-01-30",
        "2028-01-31",
        "2028-02-27",
        "2028-02-28",
        "2028-02-29",
        "2028-03-01",
    ];
    for (n, dia) in (1..).zip(dias) {
        // Ese día es el primero que no cubre, así que se cuenta desde ahí.
        let vispera = prueba
            .filas(&format!("SELECT (date '{dia}' - 1)::text"))
            .await
            .remove(0);
        prueba
            .sembrar(&Sembrada {
                prueba: &vispera,
                registrada: "2026-12-22",
                ..inventada(n)
            })
            .await;
        for hora in ["00:00:00", "23:59:59"] {
            prueba.son_las(&format!("{dia} {hora}")).await;
            let vista = ver_bodega(&app, &admin, n).await.json(200);
            assert_eq!(vista["bodega"]["estado"], "gracia", "{dia} {hora}");
            let suma = prueba
                .filas(&format!(
                    "SELECT ((date '{dia}' + m * interval '1 month')::date - 1)::text
                       FROM generate_series(1, 12) m ORDER BY m"
                ))
                .await;
            assert_eq!(vista["si_activas"], json!(suma), "{dia}");
        }
        let vista = ver_bodega(&app, &admin, n).await.json(200);
        let ultimo = vista["si_activas"][11].as_str().unwrap();
        let datos = datos_de_activacion("negocio", 12, 0, ultimo);
        activar(&app, &admin, (n, n), datos).await.json(200);
        assert_eq!(prueba.suscripcion(n).await, format!("negocio|{ultimo}"));
    }
}

/// Todas las formas de meter mano en el libro con los roles del servidor: varias filas en una orden, choques,
/// `MERGE`, órdenes dentro de otra y los disparadores llamados a mano. Entre o no, la bodega es siempre la de
/// la última fila de su libro, y cada fila parte de donde dejó la anterior.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ninguna_orden_separa_a_la_bodega_de_su_libro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    for n in 1..=2 {
        prueba.sembrar(&inventada(n)).await;
        activar_un_mes(&app, &admin, (n, n), "basico")
            .await
            .json(200);
    }
    let (una, otra) = (bodega_id(1), bodega_id(2));
    let (pago, nuevo) = (activacion_id(1), activacion_id(50));
    let quien = "(SELECT id FROM administradores)";
    let columnas = "pagos_suscripcion (bodega_id, id, administrador_id, meses, monto, plan, hasta)";
    let fila = |bodega: &str, id: &str, plan: &str, meses: u32| {
        format!("('{bodega}', '{id}', {quien}, 1, 0, '{plan}', now() + interval '{meses} months')")
    };
    let [a, b] = [
        fila(&una, &nuevo, "negocio", 9),
        fila(&una, &activacion_id(51), "basico", 8),
    ];
    let repetida = fila(&una, &pago, "negocio", 9);
    let de_otra = fila(&otra, &activacion_id(52), "negocio", 7);
    // Una que deshace, y otra igual.
    let deshace = format!(
        "INSERT INTO pagos_suscripcion (bodega_id, administrador_id, deshace, plan, hasta)
         VALUES ('{una}', {quien}, '{pago}', 'negocio', NULL)"
    );
    let rol = |nombre: &str| sqlx::PgPool::connect_lazy(&prueba.url(nombre)).unwrap();
    let (plataforma, tienda) = (rol("mb_plataforma"), rol("mb_tienda"));
    for (entra, orden) in [
        (false, format!("INSERT INTO {columnas} VALUES {a}, {b}")),
        (false, format!("INSERT INTO {columnas} VALUES {a}, {b} ON CONFLICT DO NOTHING")),
        (false, format!("INSERT INTO {columnas} VALUES {repetida} ON CONFLICT DO NOTHING")),
        (false, format!("INSERT INTO {columnas} VALUES {repetida} ON CONFLICT (bodega_id, id) DO NOTHING")),
        (
            false,
            format!(
                "INSERT INTO {columnas} VALUES {repetida}
                 ON CONFLICT (bodega_id, id) DO UPDATE SET plan = excluded.plan"
            ),
        ),
        (false, format!("WITH x AS (INSERT INTO {columnas} VALUES {a}) INSERT INTO {columnas} VALUES {b}")),
        (
            false,
            format!(
                "MERGE INTO pagos_suscripcion p USING (SELECT '{pago}'::uuid AS id) x ON p.id = x.id
                 WHEN MATCHED THEN UPDATE SET plan = 'negocio'"
            ),
        ),
        (false, format!("{deshace}, ('{una}', {quien}, '{pago}', 'negocio', NULL)")),
        (false, format!("INSERT INTO {columnas} VALUES {a}; ROLLBACK")),
        (false, "SELECT mover_suscripcion()".to_owned()),
        (false, "SELECT pagos_suscripcion_antes()".to_owned()),
        (false, "ALTER TABLE pagos_suscripcion DISABLE TRIGGER USER".to_owned()),
        (false, "SET session_replication_role = replica".to_owned()),
        (false, "UPDATE bodegas SET plan = 'negocio'".to_owned()),
        (false, "UPDATE pagos_suscripcion SET plan = 'negocio'".to_owned()),
        (false, "DELETE FROM pagos_suscripcion".to_owned()),
        // Las que sí entran dejan su fila. La repetida se salta, y la nueva mueve su bodega.
        (true, format!("INSERT INTO {columnas} VALUES {repetida}, {de_otra} ON CONFLICT DO NOTHING")),
        (true, deshace.clone()),
        (false, format!("{deshace} ON CONFLICT DO NOTHING")),
        (false, format!("{deshace} ON CONFLICT (bodega_id, deshace) DO NOTHING")),
        (
            true,
            format!(
                "MERGE INTO pagos_suscripcion p USING (SELECT '{nuevo}'::uuid AS id) x ON p.id = x.id
                 WHEN NOT MATCHED THEN INSERT (bodega_id, id, administrador_id, meses, monto, plan, hasta)
                 VALUES {a}"
            ),
        ),
    ] {
        let (libro, bodegas) = (prueba.libro_de_pagos().await, [1, 2].map(|n| prueba.suscripcion(n)));
        let [una, otra] = bodegas;
        let antes = [una.await, otra.await];
        // Con el rol de las ventas no entra ninguna.
        assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(orden.clone())).execute(&tienda).await.is_err()
            || orden.starts_with("DELETE"), "{orden}");
        assert_eq!(prueba.libro_de_pagos().await, libro, "con mb_tienda: {orden}");
        let _ = sqlx::raw_sql(sqlx::AssertSqlSafe(orden.clone())).execute(&plataforma).await;
        let quedo = [prueba.suscripcion(1).await, prueba.suscripcion(2).await];
        let filas = prueba.libro_de_pagos().await.len() - libro.len();
        assert_eq!(filas, usize::from(entra), "{orden}");
        assert_eq!(quedo != antes, entra, "{orden}");
        // Lo que dice cada fila, contra la anterior de su bodega, y la última contra la bodega.
        let sueltas = prueba
            .filas(
                "SELECT p.numero::text FROM (
                     SELECT *, lead((plan_antes, hasta_antes)) OVER de AS sigue,
                            row_number() OVER (PARTITION BY bodega_id ORDER BY numero DESC) AS puesto
                       FROM pagos_suscripcion WINDOW de AS (PARTITION BY bodega_id ORDER BY numero)) p
                   JOIN bodegas b ON b.id = p.bodega_id
                  WHERE CASE puesto WHEN 1 THEN (b.plan, b.pago_hasta) ELSE sigue END
                        IS DISTINCT FROM (p.plan, p.hasta)",
            )
            .await;
        assert_eq!(sueltas, [""; 0], "{orden}");
    }
}

/// Lo que se busca con cifras: en el nombre o en el celular, y nunca de más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn buscar_con_cifras_y_signos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    for (n, nombre, celular) in [
        (1, "Bodega 24", "951900000"),
        (2, "51", "900000519"),
        (3, "Rebaja 100% (norte)", "915190000"),
        (4, "La_Esquina", "951519515"),
        (5, "Bodega 900", "933222111"),
    ] {
        prueba
            .sembrar(&Sembrada {
                nombre,
                ..inventada(n)
            })
            .await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET celular = '{celular}' WHERE celular = '{}'",
                celular_de(n)
            ))
            .await;
    }
    let nadie: &[u32] = &[];
    for (texto, esperadas) in [
        ("24", &[1][..]),
        ("bodega 24", &[1]),
        ("51", &[2]),
        ("+51", nadie),
        ("bodega 900", &[5]),
        // Tres cifras justas, y el 51 que es parte del número.
        ("900", &[1, 2, 3]),
        ("519", &[1, 2, 3, 4]),
        ("951", &[1, 4]),
        ("51900000", &[1]),
        ("951900000", &[1]),
        ("+51 951 900 000", &[1]),
        ("51 951519515", &[4]),
        ("5151951951", nadie),
        ("51951519515", &[4]),
        ("515195151", nadie),
        ("9.5.1", &[1, 4]),
        // Con otro país delante no es de nadie.
        ("+52 951 900 000", nadie),
        // Solo signos, o con pocas cifras: tal cual en el nombre.
        ("%", &[3]),
        ("_", &[4]),
        ("(", &[3]),
        ("0% (", &[3]),
        ("+", nadie),
        ("---", nadie),
        ("...", nadie),
        ("()", nadie),
        ("a%", nadie),
        ("b_d", nadie),
        ("la_", &[4]),
        ("100% (n", &[3]),
    ] {
        let mut hay = cuales_bodegas(&buscar(&app, &admin, pide(texto)).await);
        hay.sort_unstable();
        assert_eq!(hay, esperadas, "{texto:?}");
    }
}
