//! Ataque a la spec 021: entrar en una cuenta ajena, dejar fuera al dueño, y perder o duplicar ventas con
//! los códigos de PIN, «Liberar número» y «Entrar cerrando los demás».
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::future::poll_fn;
use std::pin::Pin;
use std::task::Poll;
use std::time::{Duration, Instant};

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const DUENO: &str = "900000001";
const VENDEDOR: &str = "900000005";
const LECHE: u32 = 1;

/// La bodega 1, con su dueño, y el administrador adentro. Da el servidor y el token del panel.
async fn montar(prueba: &Prueba) -> (Router, String) {
    prueba.con_dueno(1).await;
    (prueba.servidor(CLAVE), prueba.con_administrador().await)
}

async fn con_leche(prueba: &Prueba, n: u32) {
    let bodega = bodega_id(n);
    let codigo = "96385074";
    prueba
        .producto(&bodega, &id(LECHE), codigo, "Leche", "unidad", 450)
        .await;
    prueba
        .mover(&bodega, &id(LECHE), "correccion", "conteo", 500)
        .await;
    prueba.anotado_a_las(reloj() - 2 * DIA).await;
}

fn una_leche() -> Value {
    venta(&[linea(LECHE, 1, 450)], yape(), 450)
}

/// Lo que mandó la app al registrarse la bodega `n`, letra por letra.
async fn repite_su_registro(app: &Router, n: u32, celular: &str, pin: &str, a: u32) -> Respuesta {
    let cuerpo = con(
        registro("Bodega inventada", celular, pin),
        "dispositivo",
        aparato(a),
    );
    registrar(app, &bodega_id(n), cuerpo).await
}

async fn abiertas(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas(
            "SELECT u.celular || '|' || right(s.dispositivo::text, 12)::bigint
               FROM sesiones s JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
              WHERE s.cerrada_en IS NULL ORDER BY 1",
        )
        .await
}

/// El registro repetido abre una sesión sin pasar por «Ingreso». Ni con el PIN de antes de usar un código,
/// ni después de liberar el número, vuelve a abrir. Tampoco se cuelga otro número de la bodega liberada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn repetir_el_registro_no_es_una_puerta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, panel) = montar(&prueba).await;
    // Así se ve cuando sí sirve: la prueba ataca de verdad.
    let r = repite_su_registro(&app, 1, DUENO, PIN, 7).await;
    assert!([200, 201].contains(&r.estado), "{}", r.texto);

    let codigo = las_cifras(&crear_codigo(&app, &panel, 1).await);
    usar(&app, del_dueno(1, &codigo, 1)).await.token(201);
    let r = repite_su_registro(&app, 1, DUENO, PIN, 7).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO, "con el PIN de antes");
    assert_eq!(abiertas(&prueba).await, [format!("{DUENO}|1")]);

    assert_eq!(liberar(&app, &panel, 1).await.estado, 200);
    for (celular, pin) in [(DUENO, PIN_NUEVO), (DUENO, PIN), ("900000077", PIN)] {
        let r = repite_su_registro(&app, 1, celular, pin, 7).await;
        assert!(r.estado >= 400 && r.estado < 500, "{celular}: {}", r.texto);
        assert_eq!(abiertas(&prueba).await, Vec::<String>::new());
        assert_eq!(prueba.personas(1).await, [format!("{DUENO}|dueno|f")]);
    }
    let libre = registrar(&app, &bodega_id(2), registro("De Rosa", DUENO, OTRO_PIN)).await;
    libre.token(201);
}

/// El intruso conserva el token de cuando el número era suyo. Contra la cuenta nueva de la dueña ese celular
/// es un desconocido: sus PIN errados cuentan en el número y en la conexión, no en un tope aparte.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_pase_del_intruso_no_vale_en_la_cuenta_de_la_duena(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, panel) = montar(&prueba).await;
    let intruso = prueba.abierta(DUENO, 2).await;
    let codigo = las_cifras(&crear_codigo(&app, &panel, 1).await);
    assert_eq!(liberar(&app, &panel, 1).await.estado, 200);
    let duena = desde(&app, "198.51.100.1");
    registrar(&duena, &bodega_id(2), registro("De Rosa", DUENO, OTRO_PIN))
        .await
        .token(201);

    // Ni su código pendiente, ni sus dos PIN.
    let r = usar(&app, del_dueno(1, &codigo, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
    let ladron = desde(&app, "198.51.100.2");
    for _ in 0..5 {
        let r = ingresar_con_pase(&ladron, DUENO, PIN, &intruso).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    // Contó en el número: otro desconocido, desde otra conexión, ya no puede probar.
    let otro = desde(&app, "198.51.100.3");
    let r = entrar_con(&otro, (DUENO, PIN), 9, json!({})).await;
    r.espera(DEMASIADOS_INTENTOS);
    // En la lista y en la búsqueda, el número es de ella.
    let hallada = buscar(&app, &panel, json!({ "texto": DUENO })).await;
    if hallada.estado == 200 {
        assert_eq!(cuales_bodegas(&hallada), [2]);
    }
}

/// Lo que ya estaba en camino cuando se usó un código o se liberó el número, en los dos órdenes: el PIN de
/// antes no cambia el nuevo, no cierra a nadie y no deja a nadie adentro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_venia_en_camino_no_le_gana(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.administrador(EJEMPLO).await;
    let panel = prueba.sesion_del_panel(EJEMPLO, 1).await;
    let candados = fuera(&prueba).await;
    let (uno, dos) = (prueba.servidor(CLAVE), prueba.servidor(CLAVE));
    for caso in 0..12_u32 {
        let n = 10 + caso;
        prueba.con_dueno(n).await;
        let celular = celular_de(n);
        let robado = prueba.abierta(&celular, 100 + caso).await;
        prueba.codigo_puesto(&celular, CODIGO).await;
        let con_un_codigo = caso % 2 == 0;
        let remedio: Mandado = if con_un_codigo {
            let cuerpo = del_dueno(n, CODIGO, 500 + caso);
            ("POST", OLVIDADO.to_owned(), None, Some(cuerpo))
        } else {
            ("PUT", ruta_liberacion(n), Some(panel.clone()), None)
        };
        let ladron: Mandado = match caso / 2 % 3 {
            0 => {
                let cuerpo = json!({ "actual": PIN, "nuevo": OTRO_PIN });
                ("PUT", "/v1/pin".to_owned(), Some(robado), Some(cuerpo))
            }
            1 => {
                let cuerpo = json!({ "celular": celular, "pin": PIN, "cerrar_los_demas": true,
                                     "dispositivo": aparato(900 + caso) });
                ("POST", "/v1/sesiones".to_owned(), None, Some(cuerpo))
            }
            _ => {
                let cuerpo = con(
                    registro("Bodega inventada", &celular, PIN),
                    "dispositivo",
                    aparato(900 + caso),
                );
                let ruta = format!("/v1/bodegas/{}", bodega_id(n));
                ("PUT", ruta, None, Some(cuerpo))
            }
        };
        let remedio_primero = caso < 6;
        let pedidos = if remedio_primero {
            [(uno.clone(), remedio), (dos.clone(), ladron)]
        } else {
            [(uno.clone(), ladron), (dos.clone(), remedio)]
        };
        let (respuestas, _) = en_ese_orden(&prueba, &candados, n, pedidos).await;
        let [primera, segunda] = respuestas;
        let (del_remedio, del_ladron) = if remedio_primero {
            (primera, segunda)
        } else {
            (segunda, primera)
        };
        let caso = format!(
            "caso {caso}: remedio {} {}, ladrón {} {}",
            del_remedio.estado, del_remedio.texto, del_ladron.estado, del_ladron.texto
        );
        let esperado = if con_un_codigo { 201 } else { 200 };
        assert_eq!(del_remedio.estado, esperado, "{caso}");
        assert!(del_ladron.estado < 500, "{caso}");
        let quedan = prueba
            .filas(&format!(
                "SELECT right(dispositivo::text, 12)::int::text FROM sesiones
                  WHERE cerrada_en IS NULL AND bodega_id = '{}'",
                bodega_id(n)
            ))
            .await;
        let entra = |pin: &'static str| {
            let (app, celular) = (uno.clone(), celular.clone());
            async move {
                entrar_con(&app, (&celular, pin), 950, json!({}))
                    .await
                    .estado
            }
        };
        if con_un_codigo {
            assert_eq!(quedan, [del_remedio_en(n)], "{caso}");
            assert_eq!(entra(PIN_NUEVO).await, 201, "{caso}");
        } else {
            assert_eq!(quedan, Vec::<String>::new(), "{caso}");
            assert_eq!(entra(PIN_NUEVO).await, 401, "{caso}");
        }
        assert_eq!(entra(PIN).await, 401, "{caso}");
        assert_eq!(entra(OTRO_PIN).await, 401, "{caso}");
        prueba.olvidar_intentos().await;
    }
}

/// El celular en que se usó el código de la bodega `n` en la prueba de arriba.
fn del_remedio_en(n: u32) -> String {
    (490 + n).to_string()
}

/// Cortar la conexión en cualquier momento, 40 veces cada pedido: todo o nada. Si el PIN cambió, el código se
/// gastó y los demás salieron; si no, el código sigue sirviendo. Liberar, igual. Crear no deja más de uno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_en_cualquier_momento_es_todo_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.administrador(EJEMPLO).await;
    let panel = prueba.sesion_del_panel(EJEMPLO, 1).await;
    let app = prueba.servidor(CLAVE);
    let candados = fuera(&prueba).await;
    let (mut a_medias, mut terminaron) = (Vec::new(), 0);
    for ronda in 0..80_u32 {
        let n = 1 + ronda;
        prueba.con_dueno(n).await;
        let celular = celular_de(n);
        prueba.abierta(&celular, n).await;
        prueba.codigo_puesto(&celular, CODIGO).await;
        let usa = ronda % 2 == 0;
        let (metodo, ruta, token, cuerpo): Mandado = if usa {
            let cuerpo = del_dueno(n, CODIGO, 500);
            ("POST", OLVIDADO.to_owned(), None, Some(cuerpo))
        } else {
            ("PUT", ruta_liberacion(n), Some(panel.clone()), None)
        };
        let otra = desde_otra(&app, n as usize);
        let mut pedido =
            Box::pin(async move { pedir(&otra, metodo, &ruta, token.as_deref(), cuerpo).await });
        terminaron += u32::from(avanzar(&mut pedido, ronda / 2).await);
        drop(pedido);
        // Con el candado en la mano se sabe que lo cortado ya terminó o se deshizo.
        let mut candado = candados.begin().await.unwrap();
        sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
            .execute(&mut *candado)
            .await
            .unwrap();
        candado.rollback().await.unwrap();
        // Son 40 liberadas, y el tope de un administrador es de 20 al día.
        prueba.olvidar_intentos().await;
        let quedo = prueba
            .filas(&format!(
                "SELECT concat_ws('|',
                     (SELECT count(*) FROM codigos_de_pin c WHERE c.bodega_id = b.id),
                     (SELECT (pin_hash <> '{HASH_DE_PIN}')::text FROM usuarios u WHERE u.bodega_id = b.id),
                     (SELECT activo::text FROM usuarios u WHERE u.bodega_id = b.id),
                     (SELECT string_agg(coalesce(motivo_cierre, '-'), ',' ORDER BY creada_en) FROM sesiones s
                       WHERE s.bodega_id = b.id))
                   FROM bodegas b WHERE id = '{}'",
                bodega_id(n)
            ))
            .await
            .remove(0);
        let bien = if usa {
            ["1|false|true|-", "0|true|true|pin_restablecido,-"].contains(&quedo.as_str())
        } else {
            ["1|false|true|-", "0|false|false|numero_liberado"].contains(&quedo.as_str())
        };
        if !bien {
            a_medias.push(format!("ronda {ronda}: {quedo}"));
        }
    }
    assert_eq!(a_medias, Vec::<String>::new());
    // Si no, se cortaron todos antes o ninguno, y no se probó nada.
    assert!((1..80).contains(&terminaron), "terminaron {terminaron}");
}

/// Deja avanzar el pedido tantos pasos: cada uno es una espera, casi siempre a la base. Dice si terminó.
async fn avanzar<F: Future + Unpin>(pedido: &mut F, pasos: u32) -> bool {
    let mut van = 0;
    poll_fn(|cx| {
        if van == pasos {
            return Poll::Ready(false);
        }
        van += 1;
        Pin::new(&mut *pedido).poll(cx).map(|_| true)
    })
    .await
}

/// Quien tomó el panel crea sus 20 códigos. El administrador lo nota y renueva su cuenta, que es el remedio
/// (ADR 0014): esos códigos ya no abren ninguna bodega, y él puede darle uno a un dueño que lo necesita.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn renovar_al_administrador_corta_los_codigos_del_ladron(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let ladron = cuenta.entra(&app, &cuenta.codigo()).await.token(201);
    let mut robados = Vec::new();
    for n in 1..=20 {
        prueba.con_dueno(n).await;
        robados.push(las_cifras(&crear_codigo(&app, &ladron, n).await));
    }

    let corrida = prueba.orden(EJEMPLO, &[Tecla::Codigo(0)], ahora()).await;
    assert_eq!(corrida.resultado, Ok(()));
    assert_eq!(
        crear_codigo(&app, &ladron, 1).await.par(),
        SIN_SESION_DEL_PANEL
    );
    prueba.codigos_sin_usar().await;
    let nueva = Cuenta {
        usuario: EJEMPLO.to_owned(),
        clave: corrida.pantalla.clave(),
        semilla: corrida.pantalla.semilla(),
    };
    let panel = nueva.entra(&app, &nueva.codigo()).await.token(201);

    let roba = usar(&app, del_dueno(1, &robados[0], 9)).await;
    // Tampoco los puede anular creando otro.
    let anula = crear_codigo(&app, &panel, 2).await;
    assert_eq!((roba.estado, anula.estado), (401, 201), "{}", anula.texto);
}

/// Cortar la conexión mientras se crea un código, en cualquier momento: lo contado en los 20 es lo creado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_al_crear_no_gasta_de_los_veinte(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, panel) = montar(&prueba).await;
    for corte in 0..19 {
        let mut pedido = Box::pin(crear_codigo(&app, &panel, 1));
        avanzar(&mut pedido, corte).await;
    }
    // Hace la misma fila que los cortados: al salir, ya terminaron.
    let r = crear_codigo(&app, &panel, 1).await;
    let ultimo = las_cifras(&r);
    let creados = prueba.bitacora_del_panel().await.len();
    prueba.quedan_contados(creados).await;
    usar(&app, del_dueno(1, &ultimo, 1)).await.token(201);
}

/// El ladrón, con el celular del dueño abierto y una app alterada, manda cientos de cierres, cambios de PIN y
/// ventas a la vez. El dueño entra cerrando los demás, y en otra bodega usa su código, a la primera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_ladron_que_llena_la_fila_no_deja_fuera_al_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for con_un_codigo in [false, true] {
        let n = 1 + u32::from(con_un_codigo);
        prueba.con_dueno(n).await;
        let celular = celular_de(n);
        let robado = prueba.abierta(&celular, 20 + n).await;
        prueba.sin_usar(&robado).await;
        prueba.codigo_puesto(&celular, CODIGO).await;
        let mut suyos = JoinSet::new();
        for k in 0..300_u32 {
            let (app, robado) = (desde_otra(&app, 7), robado.clone());
            suyos.spawn(async move {
                match k % 3 {
                    0 => cerrar_celular(&app, &robado, &sesion_id(9_000 + k)).await,
                    1 => cambiar_pin(&app, &robado, "135790", OTRO_PIN).await,
                    _ => vender(&app, &robado, k, una_leche()).await,
                }
                .estado
            });
        }
        // Ya está pidiendo.
        prueba.ya_la_uso(&robado).await;
        let inicio = Instant::now();
        let r = if con_un_codigo {
            usar(&app, del_dueno(n, CODIGO, 1)).await
        } else {
            entrar_cerrando(&app, &celular, 1).await
        };
        let tardo = inicio.elapsed();
        let token = r.token(201);
        assert!(tardo < Duration::from_secs(5), "tardó {tardo:?}");
        assert_eq!(listar(&app, &robado).await.estado, 401);
        let de_ahora = if con_un_codigo { PIN_NUEVO } else { PIN };
        let r = cambiar_pin(&app, &token, de_ahora, OTRO_PIN).await;
        assert!(r.estado < 300, "{}", r.texto);
        suyos.join_all().await;
        assert_eq!(listar(&app, &token).await.estado, 200);
    }
}

/// Un vendedor tiene ventas por enviar. Lo sacan una vez el dueño y otra el administrador, o el código en
/// Básico: entran una vez cada una, en su bodega, y quien quedó con el número no las ve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn las_ventas_de_un_celular_cerrado_dos_veces(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let panel = prueba.con_administrador().await;
    prueba.con_dueno_en_basico(1).await;
    con_leche(&prueba, 1).await;
    let leche = una_leche();
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    let suyo = prueba.abierta(VENDEDOR, 5).await;
    let del_dueno_antes = prueba.abierta(DUENO, 6).await;

    prueba.codigo_puesto(DUENO, CODIGO).await;
    let dueno = usar(&app, del_dueno(1, CODIGO, 1)).await.token(201);
    // Cada vez que lo sacan, entrega una y la repite.
    vender(&app, &suyo, 1, leche.clone()).await.json(201);
    let extra = json!({ "cerrar_los_demas": true });
    entrar_con(&app, (DUENO, PIN_NUEVO), 2, extra)
        .await
        .token(201);
    vender(&app, &suyo, 2, leche.clone()).await.json(201);
    vender(&app, &dueno, 3, leche.clone()).await.json(201);
    assert_eq!(liberar(&app, &panel, 1).await.estado, 200);
    registrar(&app, &bodega_id(2), registro("De Rosa", DUENO, OTRO_PIN))
        .await
        .token(201);
    for (token, v) in [(&suyo, 4), (&dueno, 5)] {
        vender(&app, token, v, leche.clone()).await.json(201);
    }
    for (token, v) in [(&suyo, 1), (&suyo, 2), (&dueno, 3), (&suyo, 4), (&dueno, 5)] {
        vender(&app, token, v, leche.clone()).await.json(200);
    }
    let r = vender(&app, &del_dueno_antes, 6, leche.clone()).await;
    // Su dueño ya no está: no se le explica por qué, como en la 013.
    assert_eq!(r.par(), SESION_CERRADA);
    let donde =
        "SELECT right(bodega_id::text, 4) || '|' || count(*) FROM ventas GROUP BY bodega_id";
    assert_eq!(prueba.filas(donde).await, ["0001|5"]);
    assert_eq!(
        prueba.filas("SELECT stock::text FROM productos").await,
        ["495"]
    );
}

/// Todo a la vez, sobre una bodega por ronda: crear, usar, liberar, activar, cambiar el PIN, entrar cerrando,
/// registrar el mismo número y vender. Sin 5xx; ni liberada y pagada, ni pagada y sin dueño; el número es de
/// una sola persona; y cada venta que dijo «guardada» está una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_todo_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let candados = fuera(&prueba).await;
    let servidores: Vec<Router> = (0..3).map(|_| prueba.servidor(CLAVE)).collect();
    prueba.administrador(EJEMPLO).await;
    let panel = prueba.sesion_del_panel(EJEMPLO, 1).await;
    for ronda in 0..18_u32 {
        let n = 1 + ronda;
        let basico = ronda % 2 == 0;
        if basico {
            prueba.con_dueno_en_basico(n).await;
        } else {
            prueba.con_dueno(n).await;
        }
        let celular = celular_de(n);
        let bodega = bodega_id(n);
        let abierto = prueba.abierta(&celular, 1_000 + n).await;
        prueba.codigo_puesto(&celular, CODIGO).await;
        let vista = ver_bodega(&servidores[0], &panel, n).await.json(200);
        let ultimo = vista["si_activas"][0].as_str().unwrap().to_owned();
        let sin_producto = |v: u32| {
            let cuerpo = venta(&[otro_monto(450)], yape(), 450);
            ("PUT", ruta_venta(v), Some(abierto.clone()), Some(cuerpo))
        };
        let mut mandados: Vec<Mandado> = vec![
            ("POST", ruta_codigos(n), Some(panel.clone()), None),
            (
                "POST",
                OLVIDADO.to_owned(),
                None,
                Some(del_dueno(n, CODIGO, 2)),
            ),
            (
                "PUT",
                ruta_activacion(n, n),
                Some(panel.clone()),
                Some(datos_de_activacion(
                    if basico { "basico" } else { "negocio" },
                    1,
                    3_000,
                    &ultimo,
                )),
            ),
            (
                "PUT",
                "/v1/pin".to_owned(),
                Some(abierto.clone()),
                Some(json!({ "actual": PIN, "nuevo": OTRO_PIN })),
            ),
            (
                "POST",
                "/v1/sesiones".to_owned(),
                None,
                Some(
                    json!({ "celular": celular, "pin": PIN, "cerrar_los_demas": true,
                             "dispositivo": aparato(3) }),
                ),
            ),
            (
                "PUT",
                format!("/v1/bodegas/{}", bodega_id(1_000 + n)),
                None,
                Some(registro("De Rosa", &celular, OTRO_PIN)),
            ),
            sin_producto(10 * n),
            sin_producto(10 * n + 1),
        ];
        if ronda % 3 != 2 {
            mandados.push(("PUT", ruta_liberacion(n), Some(panel.clone()), None));
        }
        let corre = ronda as usize % mandados.len();
        mandados.rotate_left(corre);
        let que: Vec<String> = mandados
            .iter()
            .map(|(metodo, ruta, ..)| format!("{metodo} {ruta}"))
            .collect();
        let (respuestas, _) = cruzar(&prueba, &candados, &servidores, mandados, 4).await;
        let todo: Vec<String> = que
            .iter()
            .zip(&respuestas)
            .map(|(que, r)| format!("{que}: {}", r.estado))
            .collect();
        let todo = format!("ronda {ronda}: {todo:?}");
        assert!(respuestas.iter().all(|r| r.estado < 500), "{todo}");

        let ventas = que
            .iter()
            .zip(&respuestas)
            .filter(|(que, r)| que.contains("/v1/ventas/") && r.estado == 201);
        let hay = format!("SELECT count(*)::text FROM ventas WHERE bodega_id = '{bodega}'");
        assert_eq!(
            prueba.filas(&hay).await,
            [ventas.count().to_string()],
            "{todo}"
        );
        let activos =
            format!("SELECT count(*)::text FROM usuarios WHERE celular = '{celular}' AND activo");
        assert_ne!(prueba.filas(&activos).await, ["2"], "{todo}");
        let quedo = prueba
            .filas(&format!(
                "SELECT concat_ws('|', (SELECT bool_or(activo) FROM usuarios WHERE bodega_id = b.id),
                        pago_hasta IS NOT NULL,
                        (SELECT count(DISTINCT dispositivo) FROM sesiones
                          WHERE bodega_id = b.id AND cerrada_en IS NULL),
                        (SELECT count(*) FROM codigos_de_pin WHERE bodega_id = b.id))
                   FROM bodegas b WHERE id = '{bodega}'"
            ))
            .await
            .remove(0);
        let partes: Vec<&str> = quedo.split('|').collect();
        let (con_dueno, pagada) = (partes[0] == "t", partes[1] == "t");
        assert!(con_dueno || !pagada, "{todo} {quedo}");
        assert!(con_dueno || quedo == "f|f|0|0", "{todo} {quedo}");
        assert!(!basico || ["0", "1"].contains(&partes[2]), "{todo} {quedo}");
        prueba.olvidar_intentos().await;
    }
}

/// Los cuatro cambios que un administrador hace en una bodega. La 1 ya tiene un pago, el 1; las demás, no.
fn los_cuatro(panel: &str) -> [(u32, Mandado); 4] {
    let con_panel = |metodo, ruta, cuerpo| (metodo, ruta, Some(panel.to_owned()), cuerpo);
    let pago = datos_de_activacion("negocio", 1, 3_000, "2027-02-06");
    [
        (1, con_panel("DELETE", ruta_activacion(1, 1), None)),
        (2, con_panel("PUT", ruta_activacion(2, 2), Some(pago))),
        (3, con_panel("POST", ruta_codigos(3), None)),
        (4, con_panel("PUT", ruta_liberacion(4), None)),
    ]
}

/// La foto sin las sesiones del panel, lo anotado de ellas, ni los topes.
async fn sin_el_panel(prueba: &Prueba) -> Vec<String> {
    let mut foto = prueba.foto_sin_intentos().await;
    foto.retain(|fila| {
        !["administradores ", "sesiones_admin ", "bitacora_admin "]
            .iter()
            .any(|tabla| fila.starts_with(tabla))
    });
    foto
}

/// Los cuatro van en camino, detenidos en el candado de su bodega, y entonces la sesión se cierra: con
/// «Salir», o al renovar la cuenta. Ninguno se guarda, todos dan 401, y el código no gasta de los veinte.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_iba_en_camino_al_cerrar_el_panel_no_se_guarda(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let candados = fuera(&prueba).await;
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let primera = cuenta.entra(&app, &cuenta.codigo()).await.token(201);
    for n in 1..=4 {
        prueba.con_dueno(n).await;
    }
    let r = activar_un_mes(&app, &primera, (1, 1), "negocio").await;
    r.json(200);
    let antes = sin_el_panel(&prueba).await;

    for (vez, renueva) in (2..).zip([false, true]) {
        let panel = prueba.sesion_del_panel(EJEMPLO, vez).await;
        // Los cuatro a la vez: cada uno en un servidor, para que no hagan fila antes de la base. Ya miraron su
        // sesión, y con el reloj detenido ninguno agota su espera: un 503 sería un error.
        let mut reloj = RelojDetenido::nuevo();
        let mut candado = candados.begin().await.unwrap();
        sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
            .execute(&mut *candado)
            .await
            .unwrap();
        let mut en_camino = Vec::new();
        for (_, (metodo, ruta, token, cuerpo)) in los_cuatro(&panel) {
            let app = prueba.servidor(CLAVE);
            en_camino.push(tokio::spawn(async move {
                pedir(&app, metodo, &ruta, token.as_deref(), cuerpo).await
            }));
        }
        let cruzados = reloj.se_detienen(&prueba, 4, &en_camino).await;
        assert!(cruzados, "alguno terminó sin llegar al candado");
        if renueva {
            let corrida = prueba.orden(EJEMPLO, &[Tecla::Codigo(0)], ahora()).await;
            assert_eq!(corrida.resultado, Ok(()));
        } else {
            let r = pedir(&app, "DELETE", SALIDA, Some(&panel), None).await;
            assert_eq!(r.estado, 204, "{}", r.texto);
        }
        candado.rollback().await.unwrap();
        let respuestas = reloj.hasta_el_ultimo(&prueba, en_camino).await;
        for (r, (n, _)) in respuestas.into_iter().zip(los_cuatro(&panel)) {
            assert_eq!(r.par(), SIN_SESION_DEL_PANEL, "bodega {n}, {renueva}");
        }
        assert_eq!(sin_el_panel(&prueba).await, antes, "renueva: {renueva}");
        prueba.quedan_contados(0).await;
    }
}

/// Al revés: el código ya se guardó y le falta confirmar cuando empieza la renovación. Termina, y la
/// renovación lo borra: no se traban, y a quien lo robó no le queda ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn renovar_borra_tambien_el_que_se_estaba_guardando(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let afuera = fuera(&prueba).await;
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let ladron = cuenta.entra(&app, &cuenta.codigo()).await.token(201);
    prueba.con_dueno(1).await;

    // Lo último que hace al crearlo es anotarlo: ahí se detiene.
    let mut traba = afuera.begin().await.unwrap();
    sqlx::raw_sql("LOCK TABLE bitacora_admin IN SHARE MODE")
        .execute(&mut *traba)
        .await
        .unwrap();
    let crea = {
        let (app, ladron) = (app.clone(), ladron.clone());
        vec![tokio::spawn(
            async move { crear_codigo(&app, &ladron, 1).await },
        )]
    };
    assert!(esperan(&prueba, "mb_plataforma", 1, &crea).await);
    let renueva = prueba.orden(EJEMPLO, &[Tecla::Codigo(0)], ahora());
    let suelta = async {
        // La renovación llega a la base y espera a que el código termine.
        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_secs(2) && !crea[0].is_finished() {
            let hay = "SELECT count(*)::text FROM pg_stat_activity
                        WHERE datname = current_database() AND wait_event_type = 'Lock'";
            if prueba.filas(hay).await != ["1"] {
                break;
            }
            tokio::time::sleep(Duration::from_millis(3)).await;
        }
        traba.rollback().await.unwrap();
    };
    let (corrida, ()) = tokio::join!(renueva, suelta);
    assert_eq!(corrida.resultado, Ok(()));
    for pedido in crea {
        let r = pedido.await.unwrap();
        assert!([201, 401, 503].contains(&r.estado), "{}", r.texto);
        if r.estado == 201 {
            let r = usar(&app, del_dueno(1, &las_cifras(&r), 9)).await;
            assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
        }
    }
    assert_eq!(prueba.codigos().await, Vec::<String>::new());
}

/// Uso normal con dos pestañas de la misma sesión: mirar, buscar y cambiar varias bodegas a la vez, en tres
/// servidores, mientras sus dueños entran. Nadie recibe 5xx, y nada se traba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn usar_el_panel_en_dos_pestanas_no_se_traba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let servidores: Vec<Router> = (0..3).map(|_| prueba.servidor(CLAVE)).collect();
    let panel = prueba.con_administrador().await;
    for ronda in 0..10_u32 {
        let (una, otra) = (2 * ronda + 1, 2 * ronda + 2);
        for n in [una, otra] {
            prueba.con_dueno(n).await;
        }
        // Que cada pedido quiera anotar que la usó, sobre la fila que miran los que guardan.
        prueba.sin_mirar(&panel).await;
        let con_panel = |metodo, ruta, cuerpo| (metodo, ruta, Some(panel.clone()), cuerpo);
        let pago = datos_de_activacion("negocio", 1, 3_000, "2027-02-06");
        let mut mandados: Vec<Mandado> = vec![
            con_panel("PUT", ruta_activacion(una, una), Some(pago)),
            con_panel("POST", ruta_codigos(una), None),
            con_panel("PUT", ruta_liberacion(otra), None),
            con_panel("DELETE", ruta_activacion(una, una), None),
        ];
        for n in [una, otra] {
            mandados.push(con_panel("GET", ruta_bodega(n), None));
            mandados.push(con_panel(
                "POST",
                BUSCAR.to_owned(),
                Some(json!({ "filtro": "todas" })),
            ));
            let entra = json!({ "celular": celular_de(n), "pin": PIN, "dispositivo": aparato(n) });
            mandados.push(("POST", "/v1/sesiones".to_owned(), None, Some(entra)));
        }
        let mut juntos = JoinSet::new();
        for ((metodo, ruta, token, cuerpo), app) in
            mandados.into_iter().zip(servidores.iter().cycle())
        {
            let app = app.clone();
            juntos.spawn(async move {
                let r = pedir(&app, metodo, &ruta, token.as_deref(), cuerpo).await;
                (format!("{metodo} {ruta}"), r.estado, r.texto)
            });
        }
        for (que, estado, texto) in juntos.join_all().await {
            assert!(estado < 500, "{que}: {estado} {texto}");
            assert!(!que.contains("/panel/") || estado != 401, "{que}: {texto}");
        }
    }
}
