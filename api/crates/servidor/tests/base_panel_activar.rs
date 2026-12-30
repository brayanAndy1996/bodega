//! Spec 020: activar y deshacer por las rutas (`contrato/valores.md`, «Fechas al activar» y «Activar y
//! deshacer»; CA-11 a CA-14). Al soltar cada prueba se comprueba además que el plan y la fecha de cada
//! bodega son los de su libro.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::panel::*;
use comun::vendedores::SIN_VENDEDORES_POR_EL_PLAN;
use comun::*;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tokio::task::JoinSet;

/// El administrador con su sesión, y un servidor cuya base cree que es esa hora de Lima.
async fn a_las(prueba: &Prueba, hora: &str) -> (Router, String) {
    let token = prueba.con_administrador().await;
    let app = prueba.servidor_con_reloj().await;
    prueba.son_las(hora).await;
    (app, token)
}

/// Plan, estado y último día que dice una respuesta.
#[track_caller]
fn quedo(respuesta: &Respuesta) -> [String; 3] {
    let vista = respuesta.json(200);
    ["plan", "estado", "ultimo_dia"].map(|c| vista["bodega"][c].as_str().unwrap().to_owned())
}

// --- CA-11 ---

/// «Fechas al activar», F1 a F12, copiadas de `valores.md`: el estado de antes, lo que se ofrece y cómo
/// queda. Al otro día del último que la tabla dice, la bodega ya no está activa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_las_doce_fechas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2026-12-28 12:00:00").await;
    for (n, hoy, prueba_hasta, pagado, estado, meses, queda) in [
        (
            1,
            "2026-12-28",
            "2027-01-06",
            None,
            "prueba",
            1,
            Some("2027-02-06"),
        ),
        (
            2,
            "2027-01-11",
            "2027-01-06",
            None,
            "gracia",
            1,
            Some("2027-02-06"),
        ),
        (
            3,
            "2027-01-12",
            "2027-01-06",
            None,
            "solo_ver",
            1,
            Some("2027-02-11"),
        ),
        (
            4,
            "2027-02-01",
            "2027-01-06",
            Some("2027-02-06"),
            "activa",
            1,
            Some("2027-03-06"),
        ),
        (
            5,
            "2027-02-11",
            "2027-01-06",
            Some("2027-02-06"),
            "gracia",
            1,
            Some("2027-03-06"),
        ),
        (
            6,
            "2027-02-12",
            "2027-01-06",
            Some("2027-02-06"),
            "solo_ver",
            1,
            Some("2027-03-11"),
        ),
        (
            7,
            "2027-02-01",
            "2027-01-06",
            Some("2027-02-06"),
            "activa",
            12,
            Some("2028-02-06"),
        ),
        (
            8,
            "2027-01-31",
            "2026-12-01",
            None,
            "solo_ver",
            1,
            Some("2027-02-27"),
        ),
        (
            9,
            "2028-01-31",
            "2026-12-01",
            None,
            "solo_ver",
            1,
            Some("2028-02-28"),
        ),
        (
            10,
            "2026-12-31",
            "2026-12-01",
            None,
            "solo_ver",
            2,
            Some("2027-02-27"),
        ),
        (
            11,
            "2027-02-01",
            "2027-01-06",
            Some("2028-01-31"),
            "activa",
            12,
            Some("2029-01-31"),
        ),
        (
            12,
            "2027-02-01",
            "2027-01-06",
            Some("2028-02-01"),
            "activa",
            12,
            None,
        ),
    ] {
        let caso = format!("F{n}");
        prueba.son_las(&format!("{hoy} 12:00:00")).await;
        let bodega = Sembrada {
            prueba: prueba_hasta,
            pagado,
            ..inventada(n)
        };
        prueba.sembrar(&bodega).await;
        let vista = ver_bodega(&app, &token, n).await.json(200);
        assert_eq!(vista["bodega"]["estado"], estado, "{caso}");
        let ofrece = vista["si_activas"].as_array().unwrap();
        let Some(queda) = queda else {
            // Se corta donde pasaría del tope, y pedirlo igual no cambia nada.
            assert_eq!(ofrece.len(), 11, "{caso}");
            assert_eq!(ofrece[10], "2029-01-01", "{caso}");
            let de_mas = datos_de_activacion("negocio", 12, 3_000, "2029-02-01");
            let r = activar(&app, &token, (n, n), de_mas).await;
            assert_eq!(r.par(), MESES_INVALIDOS, "{caso}");
            assert_eq!(prueba.suscripcion(n).await, "negocio|2028-02-01", "{caso}");
            continue;
        };
        assert_eq!(ofrece.len(), 12, "{caso}");
        let meses_antes = usize::try_from(meses).unwrap() - 1;
        assert_eq!(ofrece[meses_antes], queda, "{caso}");
        let datos = datos_de_activacion("basico", meses, 3_000, queda);
        let r = activar(&app, &token, (n, n), datos).await;
        assert_eq!(quedo(&r), ["basico", "activa", queda], "{caso}");
        assert_eq!(
            prueba.suscripcion(n).await,
            format!("basico|{queda}"),
            "{caso}"
        );
        prueba.son_las(&format!("{queda} 23:59:59")).await;
        let ultimo = ver_bodega(&app, &token, n).await;
        assert_eq!(quedo(&ultimo), ["basico", "activa", queda], "{caso}");
    }
    assert_eq!(prueba.libro_de_pagos().await.len(), 11);
}

/// Los topes de lo que se envía. Con 422 no cambia nada, y va antes que buscar la bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_los_meses_y_el_monto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2026-12-28 12:00:00").await;
    prueba.sembrar(&inventada(1)).await;
    let antes = prueba.suscripcion(1).await;
    for (meses, monto, dice) in [
        (0, 3_000, MESES_INVALIDOS),
        (13, 3_000, MESES_INVALIDOS),
        (-1, 3_000, MESES_INVALIDOS),
        (i64::from(i32::MAX), 3_000, MESES_INVALIDOS),
        (i64::from(i32::MIN), 3_000, MESES_INVALIDOS),
        (1, -1, MONTO_INVALIDO),
        (1, 10_000_000, MONTO_INVALIDO),
        (1, i64::MAX, MONTO_INVALIDO),
        (1, i64::MIN, MONTO_INVALIDO),
    ] {
        for n in [1, 404] {
            let datos = datos_de_activacion("negocio", meses, monto, "2027-02-06");
            let r = activar(&app, &token, (n, 1), datos).await;
            assert_eq!(r.par(), dice, "{meses} meses, {monto}, bodega {n}");
        }
    }
    assert_eq!(prueba.suscripcion(1).await, antes);
    assert_eq!(prueba.libro_de_pagos().await, [""; 0]);
    // Las que están justo en el borde entran.
    for (a, meses, monto, ultimo) in [(1, 1, 0, "2027-02-06"), (2, 12, 9_999_999, "2028-02-06")] {
        let datos = datos_de_activacion("negocio", meses, monto, ultimo);
        activar(&app, &token, (1, a), datos).await.json(200);
    }
    assert_eq!(
        prueba.libro_de_pagos().await,
        ["1|1|1|0|negocio|-", "1|2|12|9999999|negocio|-"]
    );
}

// --- CA-12 ---

/// «Activar y deshacer», fila por fila, con las fechas de F1 y F4.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_activar_y_deshacer_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2026-12-28 12:00:00").await;
    prueba.sembrar(&inventada(1)).await;
    prueba.sembrar(&inventada(2)).await;
    let nueva = ver_bodega(&app, &token, 1).await.json(200);
    let f1 = datos_de_activacion("basico", 1, 3_000, "2027-02-06");
    let f4 = datos_de_activacion("negocio", 1, 5_000, "2027-03-06");

    // El mismo pedido dos veces: igual las dos, y un solo pago.
    let primera = activar(&app, &token, (1, 1), f1.clone()).await;
    assert_eq!(quedo(&primera), ["basico", "activa", "2027-02-06"]);
    let otra_vez = activar(&app, &token, (1, 1), f1.clone()).await;
    assert_eq!(otra_vez.json(200), primera.json(200));
    assert_eq!(prueba.libro_de_pagos().await, ["1|1|1|3000|basico|-"]);

    // El mismo identificador con otros datos: vale el primero.
    for (campo, valor) in [
        ("plan", json!("negocio")),
        ("meses", json!(2)),
        ("monto", json!(3_001)),
        ("ultimo_dia", json!("2027-02-07")),
    ] {
        let otros = con(f1.clone(), campo, valor);
        let r = activar(&app, &token, (1, 1), otros).await;
        assert_eq!(r.par(), ACTIVACION_YA_GUARDADA, "{campo}");
    }

    // F4 es un mes después de F1. El día en que se vio otra cosa, no.
    prueba.son_las("2027-02-01 12:00:00").await;
    let vio_otra = datos_de_activacion("negocio", 1, 5_000, "2027-02-06");
    let r = activar(&app, &token, (1, 2), vio_otra).await;
    assert_eq!(r.par(), BODEGA_CAMBIADA);
    let r = activar(&app, &token, (1, 2), f4.clone()).await;
    assert_eq!(quedo(&r), ["negocio", "activa", "2027-03-06"]);

    // Repetir la primera ahora, con la bodega ya en otra fecha: 200, y es la de ahora.
    let tarde = activar(&app, &token, (1, 1), f1.clone()).await;
    assert_eq!(tarde.json(200), r.json(200));

    // Deshacer una que no es la última, o la de otra bodega.
    assert_eq!(deshacer(&app, &token, (1, 1)).await.par(), BODEGA_CAMBIADA);
    assert_eq!(
        deshacer(&app, &token, (2, 2)).await.par(),
        ACTIVACION_NO_EXISTE
    );
    assert_eq!(
        deshacer(&app, &token, (1, 404)).await.par(),
        ACTIVACION_NO_EXISTE
    );
    assert_eq!(
        deshacer(&app, &token, (404, 2)).await.par(),
        BODEGA_NO_EXISTE
    );
    assert_eq!(
        prueba.libro_de_pagos().await,
        ["1|1|1|3000|basico|-", "1|2|1|5000|negocio|-"]
    );

    // Deshacer la última, y otra vez: vuelve lo de antes, y nada más.
    for _ in 0..2 {
        let r = deshacer(&app, &token, (1, 2)).await;
        assert_eq!(quedo(&r), ["basico", "activa", "2027-02-06"]);
    }
    // Activarla otra vez con lo mismo no la revive.
    let r = activar(&app, &token, (1, 2), f4.clone()).await;
    assert_eq!(quedo(&r), ["basico", "activa", "2027-02-06"]);
    assert_eq!(r.json(200)["activaciones"][0]["deshecha"], true);
    // Y con otros datos, tampoco.
    let r = activar(&app, &token, (1, 2), con(f4, "monto", 1)).await;
    assert_eq!(r.par(), ACTIVACION_YA_GUARDADA);

    // Deshacer F4 y luego F1: como recién registrada, en Negocio y sin pago.
    prueba.son_las("2026-12-28 12:00:00").await;
    let r = deshacer(&app, &token, (1, 1)).await.json(200);
    assert_eq!(r["bodega"], nueva["bodega"]);
    assert_eq!(r["si_activas"], nueva["si_activas"]);
    assert_eq!(r["deshacer"], Value::Null);
    assert_eq!(prueba.suscripcion(1).await, "negocio|-");
    // La que ya no está deshecha se repite igual.
    deshacer(&app, &token, (1, 2)).await.json(200);
    assert_eq!(
        prueba.libro_de_pagos().await,
        [
            "1|1|1|3000|basico|-",
            "1|2|1|5000|negocio|-",
            "1|-|-|-|basico|2",
            "1|-|-|-|negocio|1",
        ]
    );
    // Corregir es activar de nuevo, bien.
    let bien = datos_de_activacion("negocio", 1, 5_000, "2027-02-06");
    let r = activar(&app, &token, (1, 3), bien).await;
    assert_eq!(quedo(&r), ["negocio", "activa", "2027-02-06"]);
    assert_eq!(prueba.suscripcion(2).await, "negocio|-");
}

/// Con el formulario abierto pasó la medianoche. Si la fecha ya es otra, 409 y no cambia nada; si es la
/// misma, entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_confirmar_pasada_la_medianoche(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-01-12 23:59:59").await;
    // En «Solo ver» se cuenta desde hoy; en gracia, no.
    prueba.sembrar(&inventada(1)).await;
    let en_gracia = Sembrada {
        prueba: "2027-01-08",
        ..inventada(2)
    };
    prueba.sembrar(&en_gracia).await;
    let vio = async |n| {
        let vista = ver_bodega(&app, &token, n).await.json(200);
        vista["si_activas"][0].as_str().unwrap().to_owned()
    };
    let vistos = [vio(1).await, vio(2).await];
    assert_eq!(vistos, ["2027-02-11", "2027-02-08"]);
    prueba.son_las("2027-01-13 00:00:00").await;
    let [uno, dos] = vistos.map(|dia| datos_de_activacion("negocio", 1, 3_000, &dia));
    let r = activar(&app, &token, (1, 1), uno.clone()).await;
    assert_eq!(r.par(), BODEGA_CAMBIADA);
    assert_eq!(prueba.suscripcion(1).await, "negocio|-");
    let r = activar(&app, &token, (2, 2), dos).await;
    assert_eq!(quedo(&r), ["negocio", "activa", "2027-02-08"]);
    // El mismo identificador sirve con la fecha de ahora: no había quedado.
    let r = activar(&app, &token, (1, 1), con(uno, "ultimo_dia", "2027-02-12")).await;
    assert_eq!(quedo(&r), ["negocio", "activa", "2027-02-12"]);
}

/// El mismo pedido veinte veces a la vez, en dos servidores: 200 todas y un solo pago. Dos pestañas que
/// activan viendo lo mismo: entra una, y la otra se entera. Lo mismo al deshacer.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let fuera = PgPool::connect(&prueba.url("mb_migra")).await.unwrap();
    let token = prueba.con_administrador().await;
    prueba.administrador(OTRO).await;
    let de_otro = prueba.sesion_del_panel(OTRO, 2).await;
    prueba.sembrar(&inventada(1)).await;
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let vista = ver_bodega(&servidores[0], &token, 1).await.json(200);
    let ultimo = vista["si_activas"][0].as_str().unwrap();
    let datos = datos_de_activacion("basico", 1, 3_000, ultimo);

    let activa = |token: &str, a: u32| -> Mandado {
        let ruta = ruta_activacion(1, a);
        ("PUT", ruta, Some(token.to_owned()), Some(datos.clone()))
    };
    let deshace = |token: &str, a: u32| -> Mandado {
        (
            "DELETE",
            ruta_activacion(1, a),
            Some(token.to_owned()),
            None,
        )
    };

    let veinte = (0..20).map(|_| activa(&token, 1)).collect();
    let (respuestas, cruzadas) = cruzar(&prueba, &fuera, &servidores, veinte, 2).await;
    assert!(cruzadas, "no llegaron a cruzarse");
    assert_eq!(estados(&respuestas), [200; 20]);
    assert_eq!(prueba.libro_de_pagos().await, ["1|1|1|3000|basico|-"]);

    let veinte = (0..20).map(|_| deshace(&token, 1)).collect();
    let (respuestas, cruzadas) = cruzar(&prueba, &fuera, &servidores, veinte, 2).await;
    assert!(cruzadas, "no llegaron a cruzarse");
    assert_eq!(estados(&respuestas), [200; 20]);
    assert_eq!(prueba.libro_de_pagos().await.len(), 2);
    assert_eq!(prueba.suscripcion(1).await, "negocio|-");

    // Dos pestañas, y dos administradores.
    for (a, otra) in [(10, &token), (20, &de_otro)] {
        let dos = vec![activa(&token, a), activa(otra, a + 1)];
        let (respuestas, cruzadas) = cruzar(&prueba, &fuera, &servidores, dos, 2).await;
        assert!(cruzadas, "no llegaron a cruzarse");
        assert_eq!(estados(&respuestas), [200, 409]);
        let (gana, pierde) = if respuestas[0].estado == 200 {
            (0, 1)
        } else {
            (1, 0)
        };
        assert_eq!(respuestas[pierde].par(), BODEGA_CAMBIADA);
        deshacer(&servidores[0], &token, (1, a + gana))
            .await
            .json(200);
        assert_eq!(prueba.suscripcion(1).await, "negocio|-");
    }
}

/// Cien rondas a la vez, de dos administradores en tres servidores: cada una mira, activa y a veces
/// deshace. Responden solo lo previsto, y al soltar la prueba el plan y la fecha son los del libro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_cien_rondas_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let _turno = sin_vecinos();
    let token = prueba.con_administrador().await;
    prueba.administrador(OTRO).await;
    let de_otro = prueba.sesion_del_panel(OTRO, 2).await;
    prueba.sembrar(&inventada(1)).await;
    let servidores: Vec<Router> = (0..3).map(|_| prueba.servidor(CLAVE)).collect();
    // De a diez, para que ninguna agote sus 5 segundos en una máquina lenta.
    let mut activadas = 0;
    for tanda in 0..10 {
        let mut rondas = JoinSet::new();
        for n in 1..=10 {
            let a = tanda * 10 + n;
            let app = servidores[usize::try_from(a).unwrap() % 3].clone();
            let token = if a % 2 == 0 {
                token.clone()
            } else {
                de_otro.clone()
            };
            rondas.spawn(async move {
                let plan = if a % 4 < 2 { "basico" } else { "negocio" };
                let puesta = activar_un_mes(&app, &token, (1, a), plan).await;
                // Todas menos una de cada diez se deshacen: si no, llegaría al tope de 24 meses.
                let quitada = if a % 10 == 0 {
                    None
                } else {
                    Some(deshacer(&app, &token, (1, a)).await)
                };
                (puesta, quitada)
            });
        }
        while let Some(ronda) = rondas.join_next().await {
            let (puesta, quitada) = ronda.unwrap();
            if puesta.estado == 200 {
                activadas += 1;
            } else {
                assert_eq!(puesta.par(), BODEGA_CAMBIADA);
            }
            if let Some(quitada) = quitada
                && quitada.estado != 200
            {
                // Entró otra después, o la suya nunca entró.
                let previsto = if puesta.estado == 200 {
                    BODEGA_CAMBIADA
                } else {
                    ACTIVACION_NO_EXISTE
                };
                assert_eq!(quitada.par(), previsto);
            }
        }
        // Las que quedaron debajo de otra: se deshacen, de la más nueva a la más vieja.
        loop {
            let vista = ver_bodega(&servidores[0], &token, 1).await.json(200);
            let Some(ultima) = vista["deshacer"]["activacion_id"].as_str() else {
                break;
            };
            let ultima: u32 = ultima[24..].parse().unwrap();
            if tanda == 9 && ultima.is_multiple_of(10) {
                break;
            }
            deshacer(&servidores[0], &token, (1, ultima))
                .await
                .json(200);
        }
    }
    assert!(activadas >= 10, "solo {activadas}");
    let filas = prueba.libro_de_pagos().await;
    let puestas = filas.iter().filter(|fila| fila.ends_with("|-")).count();
    assert_eq!(puestas, activadas, "un 200 que no quedó, o un 409 que sí");
}

/// Activar y deshacer hacen la fila de accesos de su bodega: aunque diez administradores insistan en una
/// que está trabada, en la base espera uno solo. Si no, ocuparían las ocho conexiones con que el servidor
/// mira las sesiones, y las demás bodegas no podrían ni ver su lista.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_una_bodega_trabada_no_ocupa_las_conexiones(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for n in [1, 2] {
        prueba.sembrar(&inventada(n)).await;
    }
    let vecina = prueba.sesion(&celular_de(2), DISPOSITIVO, 1).await;
    let mut admins = Vec::new();
    for n in 1..=10 {
        let usuario = format!("ejemplo{n}");
        prueba.administrador(&usuario).await;
        admins.push(prueba.sesion_del_panel(&usuario, n).await);
    }
    let puesta = activar_un_mes(&app, &admins[0], (1, 100), "negocio").await;
    let siguiente = puesta.json(200)["si_activas"][0].clone();
    let datos = datos_de_activacion("negocio", 1, 3_000, siguiente.as_str().unwrap());
    for metodo in ["PUT", "DELETE"] {
        for token in &admins {
            prueba.sin_mirar(token).await;
        }
        let mut candado = desde_fuera(&prueba).await;
        let sola = format!(
            "SELECT id FROM bodegas WHERE id = '{}' FOR UPDATE",
            bodega_id(1)
        );
        sqlx::raw_sql(AssertSqlSafe(sola))
            .execute(&mut *candado)
            .await
            .unwrap();
        let mut insisten = JoinSet::new();
        for (a, token) in (1..).zip(&admins) {
            let (app, token, datos) = (app.clone(), token.clone(), datos.clone());
            insisten.spawn(async move {
                if metodo == "PUT" {
                    activar(&app, &token, (1, a), datos).await
                } else {
                    deshacer(&app, &token, (1, 404)).await
                }
            });
        }
        // Cada uno ya pasó su sesión: lo que falta es su turno.
        for token in &admins {
            prueba.la_miraron(token).await;
        }
        let detenidos = "SELECT count(*)::text FROM pg_stat_activity
                          WHERE datname = current_database() AND usename = 'mb_plataforma'
                            AND wait_event_type = 'Lock'";
        let detenidos = prueba.filas(detenidos).await;
        let lista = listar(&app, &vecina).await;
        candado.rollback().await.unwrap();
        assert_eq!(detenidos, ["1"], "{metodo}: esperan en la base");
        assert_eq!(lista.par(), SIN_PRODUCTOS, "{metodo}: la vecina");
        // Al soltarse pasan todos, uno detrás del otro.
        let respuestas = insisten.join_all().await;
        let previstos = if metodo == "PUT" {
            [&[200][..], &[409; 9]].concat()
        } else {
            vec![404; 10]
        };
        assert_eq!(estados(&respuestas), previstos, "{metodo}");
    }
}

// --- CA-13 ---

const VENDEDOR: &str = "900000901";

/// La sesión `n`, de esa persona en ese celular, usada hace esos minutos.
async fn abierta(prueba: &Prueba, n: u32, celular: &str, donde: u32, hace: i64) -> String {
    let ahora = reloj();
    let sesion = Abierta {
        n,
        celular,
        aparato: donde,
        modelo: None,
        entro: ahora - DIA,
        usado: ahora - hace * MINUTO,
    };
    prueba.abrir(&sesion).await
}

/// Al quedar en Básico con 3 celulares queda el último que usó el dueño, con todas las suyas, aunque el vendedor
/// haya usado otro después. Las de los vendedores se cierran, también en ese celular (spec 023). Lo vendido en los
/// demás entra sin marca, y la app dice por qué se cerró. Volver a Negocio no los reabre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_en_basico_queda_el_ultimo_que_uso_el_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    let bodega = bodega_id(1);
    let dueno = celular_de(1);
    prueba.vendedor(&bodega, VENDEDOR).await;
    prueba
        .producto(
            &bodega,
            &id(1),
            "96385074",
            "Gaseosa inventada",
            "unidad",
            300,
        )
        .await;
    let viejo = abierta(&prueba, 1, &dueno, 1, 60).await;
    let ultimo = abierta(&prueba, 2, &dueno, 2, 5).await;
    let del_vendedor = abierta(&prueba, 3, VENDEDOR, 3, 1).await;
    // El vendedor también entró en el del dueño: es el mismo celular.
    let prestado = abierta(&prueba, 4, VENDEDOR, 2, 90).await;
    let vendida = venta(&[linea(1, 1, 300)], yape(), 300);

    let r = activar_un_mes(&app, &admin, (1, 1), "basico").await;
    assert_eq!(quedo(&r)[0], "basico");
    assert_eq!(
        prueba.motivos().await,
        [
            "1|cambio_de_plan",
            "2|-",
            "2|cambio_de_plan",
            "3|cambio_de_plan"
        ]
    );
    assert_eq!(listar(&app, &ultimo).await.estado, 200);
    for (v, token, mensaje) in [
        (1, &viejo, CERRADA_POR_EL_PLAN),
        (2, &del_vendedor, SIN_VENDEDORES_POR_EL_PLAN),
        (3, &prestado, SIN_VENDEDORES_POR_EL_PLAN),
    ] {
        assert_eq!(listar(&app, token).await.par(), mensaje);
        let r = vender(&app, token, v, vendida.clone()).await;
        entregada(&r, 201, v, 300);
        assert_eq!(prueba.quedo(v).await.unwrap().marcas, [""; 0]);
    }

    // El vendedor ya no entra, y no le cierra nada al dueño.
    let r = entrar(&app, VENDEDOR, 3, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    // Repetir el pago no cierra nada más: el dueño entró en otro, y sigue.
    let otro = entrar(&app, &dueno, 3, json!({})).await.token(201);
    let motivos = prueba.motivos().await;
    let datos = r#"{"plan":"basico","meses":1,"monto":3000,"ultimo_dia":""}"#;
    let mut datos: Value = serde_json::from_str(datos).unwrap();
    let pagos = ver_bodega(&app, &admin, 1).await.json(200);
    datos["ultimo_dia"] = pagos["activaciones"][0]["ultimo_dia"].clone();
    activar(&app, &admin, (1, 1), datos).await.json(200);
    assert_eq!(prueba.motivos().await, motivos);
    assert_eq!(listar(&app, &otro).await.estado, 200);

    // Volver a Negocio no abre ninguno.
    deshacer(&app, &admin, (1, 1)).await.json(200);
    assert_eq!(prueba.motivos().await, motivos);
    assert_eq!(listar(&app, &viejo).await.par(), CERRADA_POR_EL_PLAN);
}

/// Deshacer también puede dejarla en Básico, y cierra igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_deshacer_hacia_basico_tambien_cierra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    // Otra bodega con lo mismo: no la toca.
    prueba.sembrar(&inventada(2)).await;
    let ajena = abierta(&prueba, 9, &celular_de(2), 9, 500).await;
    let dueno = celular_de(1);
    activar_un_mes(&app, &admin, (1, 1), "basico")
        .await
        .json(200);
    activar_un_mes(&app, &admin, (1, 2), "negocio")
        .await
        .json(200);
    for (n, hace) in [(1, 3), (2, 2), (3, 1)] {
        abierta(&prueba, n, &dueno, n, hace).await;
    }
    // Uno que el dueño usó después, y del que ya salió: no es el que queda.
    abierta(&prueba, 4, &dueno, 4, 0).await;
    prueba.cerrada(4, "salir", reloj()).await;
    let r = deshacer(&app, &admin, (1, 2)).await;
    assert_eq!(quedo(&r)[0], "basico");
    assert_eq!(
        prueba.motivos().await,
        [
            "1|cambio_de_plan",
            "2|cambio_de_plan",
            "3|-",
            "4|salir",
            "9|-"
        ]
    );
    assert_eq!(listar(&app, &ajena).await.par(), SIN_PRODUCTOS);
}

/// Mientras queda en Básico, el dueño entra en un cuarto celular: gane quien gane, queda uno solo. Seis
/// rondas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_si_otro_entra_a_la_vez_queda_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let _turno = sin_vecinos();
    let fuera = PgPool::connect(&prueba.url("mb_migra")).await.unwrap();
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    let dueno = celular_de(1);
    let mut cruces = 0;
    for ronda in 1..=6 {
        prueba.sql("DELETE FROM sesiones").await;
        for n in 1..=3 {
            abierta(&prueba, n, &dueno, n, i64::from(n)).await;
        }
        let vista = ver_bodega(&servidores[0], &admin, 1).await.json(200);
        let ultimo = vista["si_activas"][0].as_str().unwrap();
        let datos = datos_de_activacion("basico", 1, 3_000, ultimo);
        let ingreso = con(ingreso(&dueno, PIN), "dispositivo", aparato(4));
        let activa: Mandado = (
            "PUT",
            ruta_activacion(1, ronda),
            Some(admin.clone()),
            Some(datos),
        );
        let entra: Mandado = ("POST", "/v1/sesiones".to_owned(), None, Some(ingreso));
        let mandados = if ronda % 2 == 0 {
            vec![activa, entra]
        } else {
            vec![entra, activa]
        };
        let (respuestas, cruzados) = cruzar(&prueba, &fuera, &servidores, mandados, 2).await;
        cruces += u32::from(cruzados);
        assert_eq!(estados(&respuestas), [200, 201], "ronda {ronda}");
        // El que entró es el último que usó el dueño, en cualquier orden.
        assert_eq!(prueba.sin_cerrar().await, [4], "ronda {ronda}");
        deshacer(&servidores[0], &admin, (1, ronda)).await.json(200);
    }
    assert!(cruces > 0, "ninguna ronda llegó a cruzarse");
}

/// Renovar en Básico no cierra ningún celular, aunque haya dos abiertos. Deshacer esa renovación tampoco. Aquí el
/// único abierto era el de un vendedor: desde la 023, en Básico no hay ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_renovar_basico_no_cierra_ninguno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    activar_un_mes(&app, &admin, (1, 1), "basico")
        .await
        .json(200);
    // El dueño entró en el 2 después que en el 1, que en Básico quedó cerrado.
    abierta(&prueba, 1, &celular_de(1), 1, 5).await;
    prueba.cerrada(1, "otro_celular", reloj() - MINUTO).await;
    let del_2 = abierta(&prueba, 2, &celular_de(1), 2, 1).await;
    let como_estaban = ["1|otro_celular", "2|-"];

    let r = activar_un_mes(&app, &admin, (1, 2), "basico").await;
    assert_eq!(quedo(&r)[0], "basico");
    assert_eq!(prueba.motivos().await, como_estaban, "al renovar");
    let r = deshacer(&app, &admin, (1, 2)).await;
    assert_eq!(quedo(&r)[0], "basico");
    assert_eq!(prueba.motivos().await, como_estaban, "al deshacer");

    // Aunque tenga otro abierto: renovar no cierra, ni siquiera entonces.
    abierta(&prueba, 3, &celular_de(1), 3, 10).await;
    activar_un_mes(&app, &admin, (1, 3), "basico")
        .await
        .json(200);
    assert_eq!(
        prueba.motivos().await,
        ["1|otro_celular", "2|-", "3|-"],
        "con dos abiertos"
    );
    assert_eq!(listar(&app, &del_2).await.par(), SIN_PRODUCTOS);
}

/// Activar en Negocio no cierra ningún celular, tampoco si ya estaba en Negocio.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_en_negocio_no_se_cierra_ninguno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    for n in 1..=5 {
        abierta(&prueba, n, &celular_de(1), n, i64::from(n)).await;
    }
    activar_un_mes(&app, &admin, (1, 1), "negocio")
        .await
        .json(200);
    deshacer(&app, &admin, (1, 1)).await.json(200);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
}

// --- CA-14 ---

/// Cada acción deja una fila, con la bodega, el pago y los céntimos; repetirla, mirar, buscar o que no
/// salga bien, ninguna. No lleva ningún nombre ni celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_cada_accion_deja_una_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2026-12-28 12:00:00").await;
    prueba.sembrar(&inventada(1)).await;
    let f1 = datos_de_activacion("basico", 1, 3_050, "2027-02-06");
    for _ in 0..2 {
        activar(&app, &token, (1, 1), f1.clone()).await.json(200);
    }
    let gratis = datos_de_activacion("basico", 1, 0, "2027-03-06");
    activar(&app, &token, (1, 2), gratis).await.json(200);
    for _ in 0..2 {
        deshacer(&app, &token, (1, 2)).await.json(200);
    }
    // Lo que no cambia nada.
    let otros = con(f1.clone(), "monto", 1);
    assert_eq!(activar(&app, &token, (1, 1), otros).await.estado, 409);
    assert_eq!(activar(&app, &token, (1, 3), f1.clone()).await.estado, 409);
    let r = activar(&app, &token, (1, 3), con(f1.clone(), "meses", 13)).await;
    assert_eq!(r.estado, 422);
    assert_eq!(activar(&app, &token, (404, 3), f1).await.estado, 404);
    assert_eq!(deshacer(&app, &token, (1, 404)).await.estado, 404);
    ver_bodega(&app, &token, 1).await.json(200);
    let todas = json!({ "filtro": "todas", "texto": "inventada" });
    buscar(&app, &token, todas).await.json(200);

    assert_eq!(
        prueba.bitacora_del_panel().await,
        [
            "ejemplo|bodega_activada|0001|0001|-|3050",
            "ejemplo|bodega_activada|0001|0002|-|0",
            "ejemplo|activacion_deshecha|0001|0002|-|-",
        ]
    );
    // La de la bodega no dice nada: no lo hizo nadie de ahí.
    assert_eq!(prueba.anotado(0).await, [""; 0]);
}

/// Si la bitácora no se puede escribir, lo demás tampoco queda: ni el pago, ni el plan, ni los celulares
/// cerrados.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_sin_su_fila_no_hay_accion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    activar_un_mes(&app, &admin, (1, 1), "basico")
        .await
        .json(200);
    activar_un_mes(&app, &admin, (1, 2), "negocio")
        .await
        .json(200);
    for n in 1..=3 {
        abierta(&prueba, n, &celular_de(1), n, i64::from(n)).await;
    }
    let como_esta = async || {
        [
            prueba.libro_de_pagos().await,
            prueba.motivos().await,
            vec![prueba.suscripcion(1).await],
            prueba.bitacora_del_panel().await,
        ]
    };
    let antes = como_esta().await;
    for tabla in ["bitacora_admin", "pagos_suscripcion"] {
        romper(&prueba, tabla).await;
        let r = activar_un_mes(&app, &admin, (1, 3), "basico").await;
        assert_eq!(r.par(), NO_DISPONIBLE, "{tabla}");
        let r = deshacer(&app, &admin, (1, 2)).await;
        assert_eq!(r.par(), NO_DISPONIBLE, "{tabla}");
        reparar(&prueba, tabla).await;
        assert_eq!(como_esta().await, antes, "{tabla}");
    }
    deshacer(&app, &admin, (1, 2)).await.json(200);
}
