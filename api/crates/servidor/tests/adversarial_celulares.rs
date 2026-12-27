//! Ataques a la spec 013: seis celulares donde caben cinco, uno cerrado que guarda algo, el dueño que
//! se queda afuera con su PIN, y lo que un 409 le cuenta a quien no debe saberlo.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::Poll;
use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tokio::task::JoinHandle;

const BODEGA_B: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const DUENO_B: &str = "900480318";
const VENDEDOR: &str = "900480319";
const ERRADO: &str = "480219";
const NUEVO: &str = "702945";

async fn poner_plan(prueba: &Prueba, plan: &str) {
    prueba
        .sql(&format!("UPDATE bodegas SET plan = '{plan}'"))
        .await;
}

async fn fuera(prueba: &Prueba) -> PgPool {
    PgPool::connect(&prueba.url("mb_migra")).await.unwrap()
}

async fn reabrir(prueba: &Prueba) {
    prueba
        .sql("UPDATE sesiones SET cerrada_en = NULL, motivo_cierre = NULL, conocido = true")
        .await;
}

fn entrando(n: u32, extra: Value) -> Mandado {
    let mut cuerpo = con(ingreso(CELULAR, PIN), "dispositivo", aparato(n));
    for (campo, valor) in extra.as_object().unwrap() {
        cuerpo[campo] = valor.clone();
    }
    ("POST", "/v1/sesiones".to_owned(), None, Some(cuerpo))
}

fn cerrando(token: &str, n: u32) -> Mandado {
    let ruta = ruta_celular(&sesion_id(n));
    ("DELETE", ruta, Some(token.to_owned()), None)
}

fn cambiando_el_pin(token: &str) -> Mandado {
    let cuerpo = json!({ "actual": PIN, "nuevo": NUEVO });
    let token = Some(token.to_owned());
    ("PUT", "/v1/pin".to_owned(), token, Some(cuerpo))
}

fn mandar(app: &Router, (metodo, ruta, token, cuerpo): Mandado) -> JoinHandle<Respuesta> {
    let app = app.clone();
    tokio::spawn(async move { pedir(&app, metodo, &ruta, token.as_deref(), cuerpo).await })
}

/// Con el candado de la bodega tomado, `primero` llega a esperarlo y después se pone detrás a los
/// demás, cada uno en su propio servidor. Al soltarlo pasan en ese orden.
async fn en_fila(prueba: &Prueba, primero: Mandado, detras: Vec<Mandado>) -> Vec<Respuesta> {
    let candado = con_candado(prueba).await;
    let mut pedidos = Vec::new();
    for (n, mandado) in std::iter::once(primero).chain(detras).enumerate() {
        pedidos.push(mandar(&prueba.servidor(CLAVE), mandado));
        assert!(
            esperan(prueba, "mb_%", n + 1, &pedidos).await,
            "el pedido {n} no llegó a esperar"
        );
    }
    candado.rollback().await.unwrap();
    let mut respuestas = Vec::new();
    for pedido in pedidos {
        respuestas.push(pedido.await.unwrap());
    }
    respuestas
}

/// A quien cambia su PIN lo cierran mientras espera: 401 con su motivo, y no «Ese no es tu PIN de
/// ahora», que le haría creer a un dueño que olvidó su PIN. El PIN sigue siendo el de antes, no se
/// anota ningún cambio y no se gasta ningún intento.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cambiar_el_pin_desde_un_celular_que_cierran_mientras_espera_da_401_con_su_motivo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    let casos = [
        (
            "negocio",
            cerrando(&tokens[0], 2),
            200,
            CERRADA_POR_EL_DUENO,
        ),
        (
            "negocio",
            entrando(3, json!({ "cerrar": sesion_id(2) })),
            201,
            CERRADA_POR_EL_DUENO,
        ),
        (
            "basico",
            entrando(3, json!({})),
            201,
            CERRADA_POR_OTRO_CELULAR,
        ),
        ("negocio", cambiando_el_pin(&tokens[0]), 204, SESION_CERRADA),
    ];
    for (plan, primero, estado, motivo) in casos {
        let caso = format!("{plan}, {} {}", primero.0, primero.1);
        poner_plan(&prueba, plan).await;
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "DELETE FROM sesiones WHERE huella NOT IN (sha256('{}'), sha256('{}'));
                             UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}'",
                tokens[0], tokens[1]
            ))
            .await;
        reabrir(&prueba).await;
        let vistas = prueba.acciones(0).await.len();
        let cambia_otro = estado == 204;

        let r = en_fila(&prueba, primero, vec![cambiando_el_pin(&tokens[1])]).await;
        assert_eq!(r[0].estado, estado, "{caso}: {}", r[0].texto);
        assert_eq!(r[1].par(), motivo, "{caso}");

        let cambios = prueba.acciones(vistas).await;
        let cambios = cambios.iter().filter(|a| a.starts_with("pin_cambiado"));
        assert_eq!(cambios.count(), usize::from(cambia_otro), "{caso}");
        prueba.quedan_contados(usize::from(estado == 201)).await;
        poner_plan(&prueba, "negocio").await;
        let sirve = entrar(&app, CELULAR, 1, json!({})).await.estado;
        assert_eq!(sirve, if cambia_otro { 401 } else { 201 }, "{caso}");
    }
}

/// Todo a la vez en cuatro servidores mientras el plan va y viene: entrar, entrar cerrando, repetir el
/// registro, un vendedor que entra, dos que se cierran, uno que sale, el que cambia el PIN y uno que
/// vende. En ningún instante hay seis, nadie se traba y ningún pedido falla. Al terminar, en Básico
/// el último que entra queda solo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todo_a_la_vez_y_el_plan_cambiando_nunca_deja_seis(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 4).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba
        .producto(BODEGA, &id(1), "96385074", "Leche", "unidad", 450)
        .await;
    let suya = Abierta {
        celular: VENDEDOR,
        ..la_del_dueno(5, ahora)
    };
    let suya = prueba.abrir(&suya).await;
    let mut servidores = vec![app.clone()];
    servidores.extend((1..4).map(|_| prueba.servidor(CLAVE)));
    let fuera = fuera(&prueba).await;

    // Mira sin parar cuántos hay, con lo que cada transacción deja confirmado.
    let mirar = fuera.clone();
    let vigia = tokio::spawn(async move {
        let (mut vistas, mut mayor) = (0_u32, 0_i64);
        loop {
            let hay: i64 = sqlx::query_scalar(
                "SELECT count(DISTINCT s.dispositivo) FROM sesiones s
                   JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
                  WHERE s.cerrada_en IS NULL AND u.activo
                    AND s.usada_en > now() - interval '90 days'",
            )
            .fetch_one(&mirar)
            .await
            .unwrap();
            mayor = mayor.max(hay);
            vistas += 1;
            assert!(hay <= 5, "hubo {hay} celulares abiertos");
            if vistas > 1_000_000 {
                return mayor;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    });

    let mut cruzadas = 0;
    for ronda in 0..40_u32 {
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}';
                 DELETE FROM sesiones WHERE right(dispositivo::text, 12)::bigint > 5;
                 UPDATE sesiones SET usada_en = now() - interval '11 minutes'"
            ))
            .await;
        reabrir(&prueba).await;
        poner_plan(&prueba, if ronda % 2 == 0 { "negocio" } else { "basico" }).await;

        let del_vendedor = con(ingreso(VENDEDOR, PIN), "dispositivo", aparato(9));
        let repetido = con(registro_ca_01(), "dispositivo", aparato(8));
        let mut mezcla = vec![
            entrando(6, json!({})),
            entrando(7, json!({ "cerrar": sesion_id(3) })),
            ("PUT", format!("/v1/bodegas/{BODEGA}"), None, Some(repetido)),
            ("POST", "/v1/sesiones".to_owned(), None, Some(del_vendedor)),
            cerrando(&tokens[0], 2),
            cerrando(&tokens[1], 1),
            (
                "DELETE",
                "/v1/sesiones/actual".to_owned(),
                Some(tokens[3].clone()),
                None,
            ),
            (
                "PUT",
                ruta_venta(ronda + 1),
                Some(suya.clone()),
                Some(venta(&[linea(1, 1, 450)], yape(), 450)),
            ),
            (
                "GET",
                "/v1/dueno/celulares".to_owned(),
                Some(tokens[2].clone()),
                None,
            ),
        ];
        if ronda % 3 == 0 {
            mezcla.push(cambiando_el_pin(&tokens[ronda as usize % 2]));
        }
        let vuelta = ronda as usize % mezcla.len();
        mezcla.rotate_left(vuelta);
        let otro_plan = {
            let fuera = fuera.clone();
            tokio::spawn(async move {
                for n in 0..6 {
                    tokio::time::sleep(Duration::from_millis(15 * n)).await;
                    sqlx::query(
                        "UPDATE bodegas SET plan =
                            CASE plan WHEN 'basico' THEN 'negocio' ELSE 'basico' END",
                    )
                    .execute(&fuera)
                    .await
                    .unwrap();
                }
            })
        };
        let (respuestas, cruzada) = cruzar(&prueba, &fuera, &servidores, mezcla, 4).await;
        otro_plan.await.unwrap();
        cruzadas += u32::from(cruzada);
        for r in &respuestas {
            assert!(
                [200, 201, 204, 401, 403, 409].contains(&r.estado),
                "ronda {ronda}: {} {}",
                r.estado,
                r.texto
            );
        }
        assert!(!vigia.is_finished(), "ronda {ronda}: hubo seis abiertos");

        // En Básico el último que entra queda solo, haya quedado lo que haya quedado.
        poner_plan(&prueba, "basico").await;
        prueba
            .sql(&format!("UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}'"))
            .await;
        prueba.olvidar_intentos().await;
        entrar(&app, CELULAR, 10, json!({})).await.token(201);
        assert_eq!(prueba.sin_cerrar().await, [10], "ronda {ronda}");
        for r in respuestas.iter().filter(|r| r.estado < 300) {
            let cuerpo = serde_json::from_str::<Value>(&r.texto).unwrap_or_default();
            if let Some(token) = cuerpo["token"].as_str() {
                assert_eq!(listar(&app, token).await.estado, 401, "ronda {ronda}");
            }
        }
    }
    vigia.abort();
    assert!(cruzadas >= 20, "solo {cruzadas} rondas se cruzaron");
    let trabas = prueba
        .filas("SELECT deadlocks::text FROM pg_stat_database WHERE datname = current_database()")
        .await;
    assert_eq!(trabas, ["0"], "hubo interbloqueos");
}

/// Con la bodega llena, el 409 dice que el PIN era el correcto. No sirve para probar más PIN: los 409
/// no borran los errores de nadie, y a la quinta equivocada el correcto ya no contesta 409.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_409_no_regala_intentos_para_adivinar_el_pin(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 5).await;
    let con_pin = |n: u32, pin: &str| {
        let mut mandado = entrando(n, json!({ "pin": pin }));
        if n.is_multiple_of(3) {
            let cuerpo = con(registro_ca_01(), "dispositivo", aparato(n));
            let ruta = format!("/v1/bodegas/{BODEGA}");
            mandado = ("PUT", ruta, None, Some(con(cuerpo, "pin", pin)));
        }
        mandado
    };
    let comparado =
        |r: &Respuesta| r.par() == CREDENCIALES_INVALIDAS || r.par() == CELULAR_REGISTRADO;

    // De uno en uno: cinco errores con veinte 409 en medio, y ya no se compara ninguno más.
    for n in 1..=5 {
        assert!(comparado(
            &mandar(&app, con_pin(10 + n, ERRADO)).await.unwrap()
        ));
        for m in (0..5).filter(|_| n < 5) {
            let r = mandar(&app, con_pin(20 + m, PIN)).await.unwrap();
            assert_eq!(r.estado, 409, "{}", r.texto);
            assert!(r.texto.contains("tope_de_celulares"), "{}", r.texto);
        }
    }
    for (n, pin) in [(20, PIN), (21, PIN), (20, ERRADO), (21, ERRADO)] {
        let r = mandar(&app, con_pin(n, pin)).await.unwrap();
        r.espera(DEMASIADOS_INTENTOS);
    }
    // Cada error queda en tres topes: los dos del número y el de la conexión. Los 409 y los 429 no
    // dejan nada. El 429 de un registro responde antes de devolver sus cupos: borrar las cuentas sin
    // esperarlo se traba con el servidor, que toma las mismas filas en otro orden.
    prueba.quedan_contados(5 * 3).await;

    // A la vez, desde tres servidores y cuarenta conexiones, por las dos rutas.
    let servidores: Vec<_> = (0..3).map(|_| prueba.servidor(CLAVE)).collect();
    for ronda in 0..5_u32 {
        prueba.olvidar_intentos().await;
        let pedidos: Vec<_> = (0..40_u32)
            .map(|n| {
                let app = &servidores[n as usize % 3];
                let app = desde(app, &format!("198.51.100.{}", n + 1));
                let pin = if n % 2 == 0 { ERRADO } else { PIN };
                mandar(&app, con_pin(100 + n / 2, pin))
            })
            .collect();
        let mut probados = 0_usize;
        for (n, pedido) in pedidos.into_iter().enumerate() {
            let r = pedido.await.unwrap();
            assert!([401, 409, 429].contains(&r.estado), "{}", r.texto);
            probados += usize::from(n % 2 == 0 && comparado(&r));
        }
        assert!(probados <= 5, "ronda {ronda}: se probaron {probados} PIN");
        prueba.quedan_contados(probados * 3).await;
    }

    // Y con el número bloqueado para los demás, el dueño entra desde el suyo cerrando uno.
    let extra = json!({ "pase": tokens[0], "cerrar": sesion_id(4) });
    entrar(&app, CELULAR, 1, extra).await.token(201);
    let r = entrar(&app, CELULAR, 6, json!({ "pase": tokens[3] })).await;
    // El 1 ya estaba abierto y aun así eligió cerrar el 4: queda un lugar.
    r.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 5, 6]);
}

/// Un mismo celular con cuenta en dos bodegas. Lo que hace una con el suyo no toca a la otra, y el
/// identificador de la otra no sirve ni siendo del mismo aparato.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_celular_con_cuenta_en_dos_bodegas_se_cierra_en_una_sola(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 5).await;
    prueba.cuenta(BODEGA_B, DUENO_B).await;
    let mut de_b = Vec::new();
    for n in 1..=5 {
        let abierta = Abierta {
            n: 50 + n,
            celular: DUENO_B,
            aparato: n,
            ..la_del_dueno(n, ahora)
        };
        de_b.push(prueba.abrir(&abierta).await);
    }
    let abiertas_en_b = format!(
        "SELECT count(*)::text FROM sesiones WHERE bodega_id = '{BODEGA_B}' AND cerrada_en IS NULL"
    );
    let antes = prueba.foto_sin_intentos().await;

    // El de B, que es este mismo aparato o el que se quiere cerrar en A.
    for n in 1..=5 {
        let suyo = cerrar_celular(&app, &tokens[0], &sesion_id(50 + n)).await;
        let nadie = cerrar_celular(&app, &tokens[0], &sesion_id(99)).await;
        assert_eq!(suyo.par(), CELULAR_NO_EXISTE);
        assert_eq!(suyo.par(), nadie.par());
        let suyo = entrar(&app, CELULAR, 6, json!({ "cerrar": sesion_id(50 + n) })).await;
        let nadie = entrar(&app, CELULAR, 6, json!({ "cerrar": sesion_id(99) })).await;
        assert_eq!(tope(&suyo), tope(&nadie));
        assert!(!suyo.texto.contains("5e510000-0000-4000-8000-00000000005"));
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    // Con mayúsculas es el mismo celular, y en B sigue abierto.
    let r = cerrar_celular(&app, &tokens[0], &sesion_id(2).to_uppercase()).await;
    assert_eq!(cuales(&r.json(200)["celulares"]).len(), 4);
    assert_eq!(prueba.filas(&abiertas_en_b).await, ["5"]);
    assert_eq!(listar(&app, &de_b[1]).await.par(), SIN_PRODUCTOS);
    entrar(&app, CELULAR, 2, json!({})).await.token(201);

    // En Básico, entrar a A no saca a nadie de B, y al revés.
    poner_plan(&prueba, "basico").await;
    entrar(&app, CELULAR, 1, json!({})).await.token(201);
    assert_eq!(prueba.filas(&abiertas_en_b).await, ["5"]);
    let nueva = entrar(&app, DUENO_B, 3, json!({})).await.token(201);
    assert_eq!(
        prueba.filas(&abiertas_en_b).await,
        ["2"],
        "la de antes y la de ahora"
    );
    assert_eq!(listar(&app, &nueva).await.par(), SIN_PRODUCTOS);
    assert_eq!(listar(&app, &tokens[0]).await.par(), SIN_PRODUCTOS);
}

/// Quien tiene en la mano un celular abierto, y no sabe el PIN, cierra el del dueño 29 veces seguidas.
/// Al dueño le basta entrar una vez más para sacarlo, cerrándolo desde la lista o cambiando su PIN, y
/// ya nadie lo vuelve a cerrar. A los 30 ingresos del día no entra: aceptado hasta la 021.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn quien_le_cierra_el_celular_al_dueno_sale_apenas_el_dueno_entra_y_lo_saca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    let robado = &tokens[0];
    for cambia_el_pin in [false, true] {
        prueba.olvidar_intentos().await;
        reabrir(&prueba).await;
        let mut pase = tokens[1].clone();
        for vez in 1..=29 {
            let r = entrar(&app, CELULAR, 2, json!({ "pase": pase })).await;
            assert_eq!(r.estado, 201, "vez {vez}: {}", r.texto);
            pase = r.token(201);
            let lista = ver_celulares(&app, robado).await.json(200);
            for id in cuales(&lista["celulares"]) {
                if id != sesion_id(1) {
                    cerrar_celular(&app, robado, &id).await.json(200);
                }
            }
            assert_eq!(listar(&app, &pase).await.par(), CERRADA_POR_EL_DUENO);
        }

        let r = entrar(&app, CELULAR, 2, json!({ "pase": pase })).await;
        let dueno = r.token(201);
        let lista = ver_celulares(&app, &dueno).await.json(200);
        let [mio, el_otro] = &cuales(&lista["celulares"])[..] else {
            panic!("no son dos: {lista}");
        };
        assert_eq!(el_otro, &sesion_id(1));
        let motivo = if cambia_el_pin {
            assert_eq!(cambiar_pin(&app, &dueno, PIN, NUEVO).await.estado, 204);
            SESION_CERRADA
        } else {
            let r = cerrar_celular(&app, &dueno, el_otro).await.json(200);
            assert_eq!(cuales(&r["celulares"]), [mio.as_str()]);
            CERRADA_POR_EL_DUENO
        };

        // Con el celular robado ya no se cierra, ni se mira, ni se cambia nada.
        for _ in 0..3 {
            for r in [
                cerrar_celular(&app, robado, mio).await,
                ver_celulares(&app, robado).await,
                listar(&app, robado).await,
                cambiar_pin(&app, robado, PIN, "480223").await,
            ] {
                assert_eq!(r.par(), motivo);
            }
        }
        assert_eq!(prueba.sin_cerrar().await, [2]);
        let lista = ver_celulares(&app, &dueno).await.json(200);
        assert_eq!(cuales(&lista["celulares"]), [mio.as_str()]);
        assert_eq!(listar(&app, &dueno).await.par(), SIN_PRODUCTOS);
    }
}

/// Un celular robado, abierto con la cuenta del dueño, repite 300 veces a la vez «cerrar celular» y
/// «cambiar PIN» con un PIN que no es, y repone cada pedido. Son la misma fila y el mismo número que usa
/// el dueño: igual cambia su PIN a la primera, porque cada uno pasa rápido y el PIN malo se frena al
/// quinto. Otra bodega vende mientras tanto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cerrar_y_errar_el_pin_sin_parar_no_demora_al_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 3).await;
    prueba.cuenta(BODEGA_B, DUENO_B).await;
    let ajena = Abierta {
        celular: DUENO_B,
        ..la_del_dueno(9, ahora)
    };
    let ajeno = prueba.abrir(&ajena).await;
    let errados = Arc::new(AtomicUsize::new(0));
    let pasaron = Arc::new(AtomicUsize::new(0));
    let sin_parar: Vec<_> = (0..300)
        .map(|n| {
            let (app, robado) = (app.clone(), tokens[1].clone());
            let (errados, pasaron) = (errados.clone(), pasaron.clone());
            tokio::spawn(async move {
                loop {
                    let r = if n % 2 == 0 {
                        cambiar_pin(&app, &robado, ERRADO, NUEVO).await
                    } else {
                        cerrar_celular(&app, &robado, &sesion_id(3)).await
                    };
                    match r.estado {
                        401 => return,
                        403 => _ = errados.fetch_add(1, Ordering::Relaxed),
                        estado => assert!([200, 429, 503].contains(&estado), "{}", r.texto),
                    }
                    pasaron.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    while pasaron.load(Ordering::Relaxed) < 600 {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let una = venta(&[otro_monto(100)], yape(), 100);
    vender(&app, &ajeno, 1, una).await.json(201);
    let r = cambiar_pin(&app, &tokens[0], PIN, NUEVO).await;
    assert_eq!(r.estado, 204, "{}", r.texto);
    for uno in sin_parar {
        let termino = tokio::time::timeout(Duration::from_secs(30), uno).await;
        termino.expect("el robado sigue adentro").unwrap();
    }
    assert_eq!(errados.load(Ordering::Relaxed), 5);
    assert_eq!(prueba.sin_cerrar().await, [1, 9]);
}

/// El mismo celular robado, con una app alterada que mira la lista y cierra todo lo que no es él, sin
/// parar. No sabe el PIN; el dueño sí.
///
/// OJO, ESTO NO ESTÁ RESUELTO. Con lo que hoy manda la app, el dueño **no** puede sacarlo: cada sesión que
/// abre se la cierran antes de que llegue a cambiar su PIN, y a los 30 ingresos queda fuera 24 horas. Lo
/// exige la 021: que la app ofrezca entrar cerrando los demás celulares (HALLAZGOS, 013).
///
/// Aquí se protege solo la salida que el servidor ya tiene, y sobre la que se hará eso: entrar con
/// `cerrar` y el identificador del robado lo saca en el mismo paso, y el PIN cambia después. La app solo
/// la ofrece con el tope lleno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_dueno_saca_a_quien_le_cierra_el_celular_sin_parar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    let vueltas = Arc::new(AtomicUsize::new(0));
    let ladron = tokio::spawn({
        let (app, robado, vueltas) = (app.clone(), tokens[0].clone(), vueltas.clone());
        async move {
            loop {
                let lista = ver_celulares(&app, &robado).await;
                if lista.estado == 401 {
                    return lista;
                }
                for id in cuales(&lista.json(200)["celulares"]) {
                    if id != sesion_id(1) {
                        cerrar_celular(&app, &robado, &id).await;
                    }
                }
                vueltas.fetch_add(1, Ordering::Relaxed);
            }
        }
    });
    // Ya le cerró al dueño el suyo, y sigue.
    while vueltas.load(Ordering::Relaxed) < 3 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(listar(&app, &tokens[1]).await.par(), CERRADA_POR_EL_DUENO);

    let con_cerrar = json!({ "pase": tokens[1], "cerrar": sesion_id(1) });
    let dueno = entrar(&app, CELULAR, 2, con_cerrar).await.token(201);
    let fuera = tokio::time::timeout(Duration::from_secs(30), ladron).await;
    let fuera = fuera.expect("el robado sigue adentro").unwrap();
    assert_eq!(fuera.par(), CERRADA_POR_EL_DUENO);
    let cambio = cambiar_pin(&app, &dueno, PIN, NUEVO).await;
    assert_eq!(cambio.estado, 204, "{}", cambio.texto);
    assert_eq!(listar(&app, &dueno).await.par(), SIN_PRODUCTOS);
    assert_eq!(prueba.sin_cerrar().await, [2]);
}

/// «Salir» en un celular mientras el dueño lo cierra desde otro: se cierra una vez, por un motivo, y
/// la bitácora dice solo lo que pasó de verdad.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn salir_mientras_lo_cierran_deja_una_sola_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    let otro = prueba.servidor(CLAVE);
    let anotadas = async || {
        let acciones = prueba.acciones(0).await;
        ["salida|", "celular_cerrado|"]
            .map(|cual| acciones.iter().filter(|a| a.starts_with(cual)).count())
    };
    let mut vistos = std::collections::BTreeSet::new();
    for ronda in 0..120_u64 {
        reabrir(&prueba).await;
        let antes = anotadas().await;
        let (sale, cierra) = tokio::join!(
            async {
                // Cerrar hace varias consultas: a veces «Salir» llega antes y a veces tarde.
                tokio::time::sleep(Duration::from_millis(ronda % 15)).await;
                salir(&app, &tokens[1]).await
            },
            async { cerrar_celular(&otro, &tokens[0], &sesion_id(2)).await }
        );
        assert_eq!(cuales(&cierra.json(200)["celulares"]), [sesion_id(1)]);
        let [salidas, cierres] = anotadas().await;
        let motivo = prueba.motivos().await.remove(1);
        let nuevas = [salidas - antes[0], cierres - antes[1]];
        if motivo == "2|salir" {
            assert_eq!(sale.estado, 204, "ronda {ronda}: {}", sale.texto);
            assert_eq!(nuevas, [1, 0], "ronda {ronda}");
        } else {
            assert_eq!(motivo, "2|cerrado_por_el_dueno", "ronda {ronda}");
            assert_eq!(nuevas, [0, 1], "ronda {ronda}");
        }
        vistos.insert(motivo);
    }
    assert_eq!(vistos.len(), 2, "siempre ganó el mismo: {vistos:?}");
}

/// Lo que un celular ya había mandado cuando lo cerraron, detrás del cierre en la fila: un cliente, un
/// fiado, un pago, la anulación de otro, un producto, una llegada y un conteo. Entra o da 401 con su
/// motivo, nunca otra cosa; lo que da 401 no guarda nada, y la venta entra siempre (spec 014). Después
/// solo entran ventas, sin que salga nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_estaba_en_la_fila_de_un_celular_cerrado_entra_entero_o_no_entra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    let cerrado = &tokens[1];
    prueba
        .producto(BODEGA, &id(1), "96385074", "Leche", "unidad", 450)
        .await;
    crear_cliente(
        &app,
        cerrado,
        1,
        datos_de_cliente("Cliente inventado", None),
    )
    .await
    .json(201);
    let fiada = |total: i64| venta(&[linea(1, total / 450, 450)], fiado(1), total);
    vender(&app, cerrado, 1, fiada(4500)).await.json(201);
    pagar(&app, cerrado, 1, 1, 450, "yape_plin").await.json(201);

    let poniendo = |ruta: String, cuerpo: Value| -> Mandado {
        ("PUT", ruta, Some(cerrado.clone()), Some(cuerpo))
    };
    let envios = |de_mas: u32| {
        vec![
            poniendo(
                ruta_cliente(2 + de_mas),
                datos_de_cliente("Otra persona", None),
            ),
            poniendo(ruta_venta(2 + de_mas), fiada(900)),
            poniendo(ruta_pago(1, 2 + de_mas), datos_de_pago(900, "yape_plin")),
            poniendo(ruta_anular_pago(1), json!({})),
            poniendo(ruta_llegada(1 + de_mas), llegada(1, 10)),
        ]
    };
    let r = en_fila(&prueba, cerrando(&tokens[0], 2), envios(0)).await;
    assert_eq!(cuales(&r[0].json(200)["celulares"]), [sesion_id(1)]);
    let entro: Vec<bool> = r[1..]
        .iter()
        .map(|r| {
            if r.estado == 401 {
                assert_eq!(r.par(), CERRADA_POR_EL_DUENO);
            } else {
                assert!([200, 201].contains(&r.estado), "{} {}", r.estado, r.texto);
            }
            r.estado != 401
        })
        .collect();
    let existe = async |tabla: &str, columna: &str, id: String| {
        let consulta = format!("SELECT count(*)::text FROM {tabla} WHERE {columna} = '{id}'");
        prueba.filas(&consulta).await == ["1"]
    };
    assert_eq!(existe("clientes", "id", cliente_id(2)).await, entro[0]);
    assert!(entro[1], "{} {}", r[2].estado, r[2].texto);
    assert!(existe("ventas", "id", venta_id(2)).await);

    // Una venta nueva entra sin que se sepa cuánto hay ni cuánto debe el cliente, y repetirla, igual.
    let nueva = fiada(900);
    for estado in [201, 200] {
        let r = vender(&app, cerrado, 12, nueva.clone()).await;
        entregada(&r, estado, 12, 900);
    }
    // Repetir lo demás, o mandar algo nuevo, ya no guarda ni enseña nada.
    let antes = prueba.foto_sin_intentos().await;
    let ventas = [ruta_venta(2), ruta_venta(12)];
    for mandado in envios(0).into_iter().chain(envios(10)) {
        let ruta = mandado.1.clone();
        if ventas.contains(&ruta) {
            // Con otra hora: es otra venta con el mismo identificador.
            let r = mandar(&app, mandado).await.unwrap();
            assert_eq!(r.par(), VENTA_YA_GUARDADA, "{ruta}");
            continue;
        }
        let r = mandar(&app, mandado).await.unwrap();
        assert_eq!(r.par(), CERRADA_POR_EL_DUENO, "{ruta}");
    }
    for r in [
        ver_cuenta(&app, cerrado, 1, None).await,
        ver_celulares(&app, cerrado).await,
        cerrar_celular(&app, cerrado, &sesion_id(1)).await,
        cambiar_pin(&app, cerrado, PIN, NUEVO).await,
        salir(&app, cerrado).await,
    ] {
        assert_eq!(r.par(), CERRADA_POR_EL_DUENO);
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
}

/// La venta esperaba el candado antes que el cierre, que llega por otro servidor: es una venta que
/// ocurrió. Entra a nombre de quien la hizo, y sin marca. La siguiente entra marcada (spec 014).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_venta_que_ya_esperaba_se_cruza_con_el_cierre_de_otro_servidor(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    prueba
        .producto(BODEGA, &id(1), "96385074", "Leche", "unidad", 450)
        .await;
    let vendiendo = |v: u32| -> Mandado {
        let una = venta(&[linea(1, 1, 450)], yape(), 450);
        ("PUT", ruta_venta(v), Some(tokens[1].clone()), Some(una))
    };
    let r = en_fila(&prueba, vendiendo(1), vec![cerrando(&tokens[0], 2)]).await;
    assert_eq!(cuales(&r[1].json(200)["celulares"]), [sesion_id(1)]);
    let guardadas = prueba
        .filas("SELECT right(dispositivo::text, 12)::bigint::text FROM ventas")
        .await;
    assert_eq!(r[0].estado, 201, "{}", r[0].texto);
    assert_eq!(guardadas, ["2"]);
    let r = mandar(&app, vendiendo(2)).await.unwrap();
    entregada(&r, 201, 2, 450);
    let marcas = "SELECT marcas::text FROM ventas ORDER BY id";
    assert_eq!(prueba.filas(marcas).await, ["{}", "{tras_un_cierre}"]);
    assert_eq!(listar(&app, &tokens[1]).await.par(), CERRADA_POR_EL_DUENO);
}

/// Una bodega cierra celulares sin parar mientras algo suyo tiene el candado. Entrar y comprobar la
/// sesión de cualquier otra usan las mismas conexiones: la otra bodega igual tiene que poder vender
/// en 1 segundo, como con lo demás que se guarda (HALLAZGOS, 006).
///
/// Con las 10 conexiones del programa. El candado tomado desde fuera hace de avalancha.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cerrar_celulares_sin_parar_no_deja_a_otra_bodega_sin_vender(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let (_, tokens, ahora) = con_abiertos(&prueba, 2).await;
    prueba.cuenta(BODEGA_B, DUENO_B).await;
    prueba
        .producto(BODEGA_B, &id(1), "96385074", "Leche", "unidad", 450)
        .await;
    let ajena = Abierta {
        celular: DUENO_B,
        ..la_del_dueno(9, ahora)
    };
    let ajeno = prueba.abrir(&ajena).await;
    let grupo = |rol| {
        PgPoolOptions::new()
            .max_connections(10)
            .connect_lazy_with(conexion.clone().username(rol))
    };
    let base = datos::Base::desde_grupos(grupo("mb_tienda"), grupo("mb_plataforma"));
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();

    let mut candado = desde_fuera(&prueba).await;
    sqlx::query("SELECT id FROM bodegas WHERE id = $1::uuid FOR UPDATE")
        .bind(BODEGA)
        .execute(&mut *candado)
        .await
        .unwrap();
    let cierres: Vec<_> = (0..20)
        .map(|_| mandar(&app, cerrando(&tokens[0], 2)))
        .collect();
    assert!(esperan(&prueba, "mb_plataforma", 1, &cierres).await);
    tokio::time::sleep(Duration::from_millis(150)).await;
    let inicio = Instant::now();
    let una = venta(&[linea(1, 1, 450)], yape(), 450);
    let respuesta = vender(&app, &ajeno, 1, una).await;
    let tardo = inicio.elapsed();
    candado.rollback().await.unwrap();
    for cierre in cierres {
        cierre.await.unwrap();
    }
    assert_eq!(respuesta.estado, 201, "tras {tardo:?}: {}", respuesta.texto);
    assert!(tardo < Duration::from_secs(1), "{tardo:?}");
}

/// Corre un pedido hasta la vez número `paso` que se queda esperando algo, y lo corta ahí, tras esa
/// `pausa`: la base sigue con lo suyo y el pedido ya no se entera. `false` si terminó antes. Se cuentan las
/// esperas y no el tiempo: así el corte cae en el mismo punto en una máquina rápida o en una cargada.
async fn cortar_en(pedido: impl Future<Output = Respuesta>, paso: usize, pausa: Duration) -> bool {
    let mut pedido = Box::pin(pedido);
    let mut esperas = 0;
    let cortado = std::future::poll_fn(|contexto| {
        if pedido.as_mut().poll(contexto).is_ready() {
            return Poll::Ready(false);
        }
        esperas += 1;
        if esperas == paso {
            Poll::Ready(true)
        } else {
            Poll::Pending
        }
    })
    .await;
    if cortado {
        tokio::time::sleep(pausa).await;
    }
    cortado
}

/// La bodega está llena y el dueño toca «Cerrar ese y entrar»; se corta la señal en cada punto en que el
/// pedido espera algo, y la app lo repite. Entra, se cerró una vez el que eligió y ninguno más, y lo
/// contado para el tope de ingresos son las sesiones que de verdad se abrieron.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_y_repetir_un_ingreso_que_cierra_no_cierra_otro_ni_gasta_de_mas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    /// Milisegundos.
    const PAUSAS: [u64; 8] = [0, 1, 2, 4, 8, 16, 32, 64];
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, _, ahora) = con_abiertos(&prueba, 5).await;
    let pase = prueba.abrir(&la_del_dueno(6, ahora)).await;
    let anotadas = async || {
        let acciones = prueba.acciones(0).await;
        ["ingreso|", "celular_cerrado|"]
            .map(|cual| acciones.iter().filter(|a| a.starts_with(cual)).count())
    };
    let pedido = || entrando(6, json!({ "pase": pase, "cerrar": sesion_id(3) }));
    let (mut cortados, mut en_este_punto) = (0, 0);
    // Lo que se cuenta y lo que se abre sigue aparte aunque se corte: en cada punto, la app lo repite
    // cuando eso va por otro lado. Se sigue hasta un punto al que el pedido ya no llega nunca.
    for ronda in 0..PAUSAS.len() * 50 {
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "DELETE FROM sesiones WHERE id::text NOT LIKE '5e510000-0000-4000-8000-%';
                 UPDATE sesiones SET cerrada_en = NULL, motivo_cierre = NULL;
                 UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'salir'
                  WHERE id = '{}'",
                sesion_id(6)
            ))
            .await;
        let antes = anotadas().await;
        let paso = ronda / PAUSAS.len() + 1;
        let pausa = Duration::from_millis(PAUSAS[ronda % PAUSAS.len()]);
        let (metodo, ruta, _, cuerpo) = pedido();
        let cortado = pedir(&app, metodo, &ruta, None, cuerpo);
        let se_corto = cortar_en(cortado, paso, pausa).await;
        let r = mandar(&app, pedido()).await.unwrap();
        r.token(201);
        assert_eq!(prueba.sin_cerrar().await, [1, 2, 4, 5, 6], "ronda {ronda}");
        let [ingresos, cierres] = anotadas().await;
        assert_eq!(cierres - antes[1], 1, "ronda {ronda}");
        prueba.quedan_contados(ingresos - antes[0]).await;
        cortados += usize::from(se_corto);
        en_este_punto += usize::from(se_corto);
        if (ronda + 1).is_multiple_of(PAUSAS.len()) {
            if en_este_punto == 0 {
                break;
            }
            en_este_punto = 0;
        }
    }
    assert!(cortados >= 10, "solo se cortaron {cortados}");
}

/// Un vendedor inactivo vuelve a estar activo con su sesión sin cerrar y quedan seis. Cuatro ingresos del
/// dueño a la vez, cada uno cerrando uno distinto: entran todos, siguen siendo seis y los elegidos ya no
/// sirven. Al vendedor no le toca lugar ni ve los celulares, y si dejan de contar con él mientras
/// espera, no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn con_un_vendedor_que_vuelve_hay_seis_y_nunca_siete(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, mut tokens, ahora) = con_abiertos(&prueba, 4).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let suya = Abierta {
        celular: VENDEDOR,
        ..la_del_dueno(5, ahora)
    };
    tokens.push(prueba.abrir(&suya).await);
    let activo = async |si: bool| {
        let orden = format!("UPDATE usuarios SET activo = {si} WHERE celular = '{VENDEDOR}'");
        prueba.sql(&orden).await;
    };
    let del_vendedor = |n: u32| -> Mandado {
        let cuerpo = con(ingreso(VENDEDOR, PIN), "dispositivo", aparato(n));
        ("POST", "/v1/sesiones".to_owned(), None, Some(cuerpo))
    };
    activo(false).await;
    assert_eq!(listar(&app, &tokens[4]).await.par(), SESION_CERRADA);
    entrar(&app, CELULAR, 6, json!({})).await.token(201);
    activo(true).await;
    assert_eq!(listar(&app, &tokens[4]).await.par(), SIN_PRODUCTOS);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5, 6]);

    // Uno nuevo sin elegir no entra, por ninguna ruta ni siendo quien sea.
    let antes = prueba.foto_sin_intentos().await;
    let del_dueno = tope(&entrar(&app, CELULAR, 7, json!({})).await);
    let ids = cuales(&del_dueno);
    assert_eq!(ids.len(), 6);
    let r = mandar(&app, del_vendedor(7)).await.unwrap();
    assert_eq!(tope(&r), json!([]));
    let repetido = con(registro_ca_01(), "dispositivo", aparato(7));
    let r = registrar(&app, BODEGA, repetido).await;
    assert_eq!(r.par(), TOPE_DE_CELULARES);
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    // Cuatro a la vez, cada uno en su servidor, y el vendedor en medio.
    let servidores: Vec<_> = (0..5).map(|_| prueba.servidor(CLAVE)).collect();
    let mut juntos: Vec<_> = (0..4)
        .map(|n| entrando(11 + n, json!({ "cerrar": ids[n as usize] })))
        .collect();
    juntos.insert(2, del_vendedor(17));
    let fuera = fuera(&prueba).await;
    let (mut respuestas, cruzada) = cruzar(&prueba, &fuera, &servidores, juntos, 4).await;
    assert!(cruzada, "no llegaron a cruzarse");
    assert_eq!(tope(&respuestas.remove(2)), json!([]));
    for r in respuestas {
        r.token(201);
    }
    let quedan = prueba.sin_cerrar().await;
    assert_eq!(quedan.len(), 6);
    assert_eq!(quedan[2..], [11, 12, 13, 14]);
    let mut cerrados = 0;
    for token in &tokens {
        let r = listar(&app, token).await;
        cerrados += u32::from(r.par() == CERRADA_POR_EL_DUENO);
        assert!([200, 401].contains(&r.estado), "{}", r.texto);
    }
    // El 6 también pudo ser uno de los elegidos.
    assert!(cerrados >= 3, "{cerrados}");

    // Su PIN ya se comparó y espera su turno cuando deja de estar activo.
    poner_plan(&prueba, "basico").await;
    let mut candado = con_candado(&prueba).await;
    let espera = mandar(&app, del_vendedor(5));
    let en_la_fila = esperan(&prueba, "mb_plataforma", 1, std::slice::from_ref(&espera)).await;
    sqlx::raw_sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .execute(&mut *candado)
        .await
        .unwrap();
    candado.commit().await.unwrap();
    assert!(en_la_fila);
    assert_eq!(espera.await.unwrap().par(), CREDENCIALES_INVALIDAS);
    assert_eq!(prueba.sin_cerrar().await, quedan);
}
