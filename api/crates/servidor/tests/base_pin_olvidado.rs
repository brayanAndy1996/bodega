//! Spec 021: crear un PIN nuevo con el código (`contrato/valores.md`, «Usar el código» y «Qué pasa con cada
//! cosa»; CA-2 y CA-5 a CA-7). Lo que se pierde, lo que sigue, y que nadie le impida al dueño usar el suyo.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::panel::*;
use comun::pin::*;
use comun::*;
use datos::Base;
use serde_json::{Value, json};
use servidor::Ajustes;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;

const DUENO: &str = "900000001";
const VENDEDOR: &str = "900000005";
const DEMASIADOS_INGRESOS: Freno = ("demasiados_ingresos", "Entraste muchas veces hoy.");
const PROXY: &str = "192.0.2.1";
const LECHE: u32 = 1;

/// La bodega 1, con su dueño, y un código recién puesto. Da el servidor.
async fn con_su_codigo(prueba: &Prueba) -> Router {
    prueba.con_dueno(1).await;
    prueba.codigo_puesto(DUENO, CODIGO).await;
    prueba.servidor(CLAVE)
}

/// 24 leches a S/ 4.50, contadas antes de todo.
async fn con_leche(prueba: &Prueba) {
    let bodega = bodega_id(1);
    prueba
        .producto(&bodega, &id(LECHE), "96385074", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(&bodega, &id(LECHE), "correccion", "conteo", 24)
        .await;
    prueba.anotado_a_las(reloj() - 2 * DIA).await;
}

fn una_leche(hora: i64) -> Value {
    hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 450), hora)
}

// --- CA-2 ---

/// Todo por las rutas: 201 con la sesión, la bodega y cuándo se creó el código. Entra el PIN nuevo y no el
/// de antes. Queda anotado una vez, sin otro ingreso, y el código se borra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_entra_el_pin_nuevo_y_no_el_de_antes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    let creado = crear_codigo(&app, &admin, 1).await;
    let codigo = las_cifras(&creado);
    let vence = creado.json(201)["vence"].as_i64().unwrap();
    let ya = reloj();

    let cuerpo = con(del_dueno(1, &codigo, 2), "modelo", " Samsung   SM-A145M ");
    let r = usar(&app, cuerpo).await;
    let token = r.token(201);
    assert_eq!(
        r.json(201),
        json!({
            "token": token,
            "bodega": { "id": bodega_id(1), "nombre": "Bodega inventada" },
            "restablecido": vence - UN_DIA_EN_MS,
        })
    );
    assert_eq!(listar(&app, &token).await.par(), SIN_PRODUCTOS);
    let abiertos = ver_celulares(&app, &token).await.json(200);
    let suyo = &abiertos["celulares"][0];
    assert_eq!(
        (&suyo["modelo"], &suyo["este"]),
        (&json!("Samsung SM-A145M"), &json!(true))
    );
    cerca(suyo["entro"].as_i64().unwrap(), ya, ya, "cuándo entró");

    let r = entrar_con(&app, (DUENO, PIN), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(prueba.anotaron("pin_restablecido").await, ["900000001|2"]);
    assert_eq!(prueba.anotaron("ingreso").await, [""; 0]);
    assert_eq!(prueba.codigos().await, [""; 0]);
    entrar_con(&app, (DUENO, PIN_NUEVO), 3, json!({}))
        .await
        .token(201);
    // Se guarda como el primero.
    let hash = prueba
        .filas("SELECT pin_hash FROM usuarios")
        .await
        .remove(0);
    assert!(
        hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "{hash}"
    );
    // Y con esa sesión se cambia otra vez, como cualquiera.
    let r = cambiar_pin(&app, &token, PIN_NUEVO, OTRO_PIN).await;
    assert_eq!(r.par(), (204, ""));
}

/// Las demás sesiones de la persona dan 401 con su mensaje, y las que ya estaban cerradas siguen diciendo
/// por qué. Ninguna entrega ya sus ventas ni prueba que el celular ya entró. Las de otras personas siguen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_las_demas_sesiones_se_cierran(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    con_leche(&prueba).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    prueba.con_dueno(2).await;
    let del_vendedor = prueba.abierta(VENDEDOR, 5).await;
    let vecina = prueba.abierta(&celular_de(2), 6).await;
    // Una del mismo celular con que se crea el PIN, otra abierta, y tres que ya estaban cerradas.
    let mut suyas = Vec::new();
    for (n, motivo, mensaje) in [
        (1, None, CERRADA_POR_PIN_RESTABLECIDO),
        (2, None, CERRADA_POR_PIN_RESTABLECIDO),
        (3, Some("cerrado_por_el_dueno"), CERRADA_POR_EL_DUENO),
        (4, Some("otro_celular"), CERRADA_POR_OTRO_CELULAR),
        (7, Some("salir"), SESION_CERRADA),
    ] {
        let token = prueba.abierta(DUENO, n).await;
        if let Some(motivo) = motivo {
            prueba.cerrar_token(&token, motivo).await;
        }
        suyas.push((token, mensaje));
    }
    // Hasta ahora todas entregan.
    let hora = reloj() - 60 * MINUTO;
    for (v, (token, _)) in (1..).zip(&suyas) {
        let r = vender(&app, token, v, una_leche(hora)).await;
        assert_eq!(r.estado, 201, "{v}: {}", r.texto);
    }

    let nueva = usar(&app, del_dueno(1, CODIGO, 1)).await.token(201);
    let antes = prueba.foto_sin_intentos().await;
    for (v, (token, mensaje)) in (1..).zip(&suyas) {
        assert_eq!(listar(&app, token).await.par(), *mensaje, "{v}");
        // Ni una nueva ni repetir la que ya entró.
        for v in [v, 10 + v] {
            let r = vender(&app, token, v, una_leche(hora)).await;
            assert_eq!(r.par(), *mensaje, "venta {v}");
        }
        let r = cambiar_pin(&app, token, PIN_NUEVO, OTRO_PIN).await;
        assert_eq!(r.par(), *mensaje, "{v}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    for token in [&nueva, &del_vendedor, &vecina] {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    // El vendedor sigue vendiendo.
    vender(&app, &del_vendedor, 30, una_leche(hora))
        .await
        .json(201);
    let conocidas = "SELECT u.celular || '|' || count(*) FILTER (WHERE s.conocido)
                       FROM sesiones s JOIN usuarios u ON u.id = s.usuario_id
                      GROUP BY u.celular ORDER BY 1";
    assert_eq!(
        prueba.filas(conocidas).await,
        ["900000001|1", "900000002|1", "900000005|1"]
    );

    // Con el número bloqueado, un celular de antes ya no pasa por conocido; el nuevo, sí.
    prueba.olvidar_intentos().await;
    let ajeno = desde_otra(&app, 7);
    for _ in 0..5 {
        let r = ingresar(&ajeno, DUENO, OTRO_PIN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    for (token, _) in &suyas {
        ingresar_con_pase(&app, DUENO, PIN_NUEVO, token)
            .await
            .espera(DEMASIADOS_INTENTOS);
    }
    ingresar_con_pase(&app, DUENO, PIN_NUEVO, &nueva)
        .await
        .token(201);
}

/// Un ingreso con el PIN de antes que ya lo había comparado no deja una sesión: si llega después al candado
/// no entra, y si llegó antes, el código se la cierra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_un_ingreso_con_el_pin_de_antes_no_sobrevive(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let candados = fuera(&prueba).await;
    // Cuántas veces se cruzaron en cada orden: tres de cada uno, y en una máquina lenta, más rondas.
    let mut cruces = [0; 2];
    for ronda in 0..40 {
        if cruces.iter().all(|van| *van >= 3) {
            break;
        }
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "DELETE FROM sesiones; UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}'"
            ))
            .await;
        prueba.codigo_puesto(DUENO, CODIGO).await;
        let ingresa = con(ingreso(DUENO, PIN), "dispositivo", aparato(2));
        let pedidos = [
            ("POST", "/v1/sesiones".to_owned(), None, Some(ingresa)),
            (
                "POST",
                OLVIDADO.to_owned(),
                None,
                Some(del_dueno(1, CODIGO, 1)),
            ),
        ];
        let entra_antes = cruces[1] <= cruces[0];
        let mut pedidos = servidores.clone().into_iter().zip(pedidos);
        let mut en_orden = [pedidos.next().unwrap(), pedidos.next().unwrap()];
        if !entra_antes {
            en_orden.reverse();
        }
        let (mut respuestas, cruzados) = en_ese_orden(&prueba, &candados, 1, en_orden).await;
        if !entra_antes {
            respuestas.reverse();
        }
        cruces[usize::from(entra_antes)] += usize::from(cruzados);
        let [ingreso, creado] = respuestas;
        let nueva = creado.token(201);
        if ingreso.estado == 201 {
            assert!(entra_antes || !cruzados, "ronda {ronda}");
            let r = listar(&servidores[0], &ingreso.token(201)).await;
            assert_eq!(r.par(), CERRADA_POR_PIN_RESTABLECIDO, "ronda {ronda}");
        } else {
            assert!(!entra_antes || !cruzados, "ronda {ronda}");
            assert_eq!(ingreso.par(), CREDENCIALES_INVALIDAS, "ronda {ronda}");
        }
        assert_eq!(listar(&servidores[0], &nueva).await.estado, 200);
        assert_eq!(prueba.sin_cerrar().await, [1], "ronda {ronda}");
    }
    assert!(cruces.iter().all(|van| *van >= 1), "{cruces:?}");
}

// --- CA-4 ---

/// Un paso entre el servidor y la base que cuenta las veces que se le pregunta algo.
async fn paso_que_cuenta(destino: u16) -> (u16, Arc<AtomicUsize>) {
    let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let puerto = escucha.local_addr().unwrap().port();
    let preguntas = Arc::new(AtomicUsize::new(0));
    let cuenta = Arc::clone(&preguntas);
    tokio::spawn(async move {
        loop {
            let (de_aqui, _) = escucha.accept().await.unwrap();
            let de_alla = TcpStream::connect((Ipv4Addr::LOCALHOST, destino))
                .await
                .unwrap();
            let (mut lee, mut escribe) = de_aqui.into_split();
            let (mut responde, mut pregunta) = de_alla.into_split();
            let cuenta = Arc::clone(&cuenta);
            tokio::spawn(async move { tokio::io::copy(&mut responde, &mut escribe).await });
            tokio::spawn(async move {
                let mut trozo = [0; 8192];
                while let Ok(n @ 1..) = lee.read(&mut trozo).await {
                    cuenta.fetch_add(1, Ordering::SeqCst);
                    if pregunta.write_all(&trozo[..n]).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    (puerto, preguntas)
}

/// Un celular sin cuenta, uno sin código, uno vencido y uno errado hacen el mismo trabajo: el servidor le
/// pregunta a la base las mismas veces. Medir el tiempo de algo tan corto fallaría sin que haya un error.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_sin_cuenta_hace_el_mismo_trabajo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    prueba.con_dueno(1).await;
    prueba.codigo_puesto(DUENO, CODIGO).await;
    prueba.con_dueno(2).await;
    prueba.con_dueno(3).await;
    prueba.codigo_puesto(&celular_de(3), CODIGO).await;
    prueba
        .sql(
            "UPDATE codigos_de_pin SET creado_en = now() - interval '2 days'
              WHERE usuario_id = (SELECT id FROM usuarios WHERE celular = '900000003')",
        )
        .await;
    let (puerto, preguntas) = paso_que_cuenta(conexion.get_port()).await;
    // Una sola conexión: así la que ya se usó recuerda las consultas.
    let grupo = |rol| {
        PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.clone().port(puerto).username(rol))
    };
    let plataforma = grupo("mb_plataforma");
    let base = Base::desde_grupos(grupo("mb_tienda"), plataforma.clone());
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    let casos = [
        ("errado", DUENO, "999999999999"),
        ("sin cuenta", "900000099", CODIGO),
        ("sin código", "900000002", CODIGO),
        ("vencido", "900000003", CODIGO),
    ];
    let mut veces = Vec::new();
    for vuelta in 0..3 {
        veces.clear();
        for (caso, celular, codigo) in casos {
            let antes = preguntas.load(Ordering::SeqCst);
            let r = usar(&app, con_codigo(celular, codigo, PIN_NUEVO, 1)).await;
            assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "{caso}, vuelta {vuelta}");
            // Al soltar la conexión se le pregunta una vez más, y puede ser después de responder.
            while plataforma.num_idle() < 1 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            veces.push((caso, preguntas.load(Ordering::SeqCst) - antes));
        }
    }
    let (_, esperadas) = veces[0];
    assert!(esperadas >= 3, "no pasó por el paso: {veces:?}");
    assert!(
        veces.iter().all(|(_, van)| *van == esperadas),
        "el trabajo no es el mismo: {veces:?}"
    );
}

// --- CA-5 ---

fn detras_del_proxy(prueba: &Prueba) -> Router {
    let detras = prueba.servidor_con(Ajustes {
        proxy: Some(PROXY.parse().unwrap()),
        ..ajustes(CLAVE)
    });
    desde(&detras, PROXY)
}

/// Un pedido que el proxy reenvía de esa dirección.
async fn reenviado(app: &Router, direccion: &str, ruta: &str, cuerpo: &Value) -> Respuesta {
    let pedido = Request::builder()
        .method("POST")
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json")
        .header("X-Forwarded-For", direccion)
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    enviar(app, pedido).await
}

/// Con el número bloqueado por 24 horas, los 30 ingresos gastados y 1 000 códigos errados desde 100
/// conexiones, el dueño usa el suyo a la primera desde otra. Desde ahí todos sus topes están en cero.
///
/// Van 50 conexiones a la vez. Que un código errado no gaste el turno de cifrar lo prueba
/// [`ca_05_un_codigo_errado_no_cifra`].
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_05_nadie_le_impide_usar_el_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    prueba.codigo_puesto(DUENO, CODIGO).await;
    let app = detras_del_proxy(&prueba);
    let casa = "203.0.113.7";
    let entra = |pin: &str| con(ingreso(DUENO, pin), "dispositivo", aparato(3));
    let entra_de_su_casa =
        async |pin: &str| reenviado(&app, casa, "/v1/sesiones", &entra(pin)).await;
    for _ in 0..30 {
        entra_de_su_casa(PIN).await.token(201);
    }
    entra_de_su_casa(PIN).await.espera(DEMASIADOS_INGRESOS);
    for ronda in 0..2 {
        for _ in 0..5 {
            let r = reenviado(&app, "203.0.113.8", "/v1/sesiones", &entra(OTRO_PIN)).await;
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        }
        if ronda == 0 {
            prueba.pasan("15 minutes").await;
        }
    }
    let espera = entra_de_su_casa(PIN).await.espera(DEMASIADOS_INTENTOS);
    assert!(espera > 23 * 60 * 60, "{espera}");

    for tanda in 0..2 {
        let mut atacantes = JoinSet::new();
        for n in 0..50 {
            let app = app.clone();
            atacantes.spawn(async move {
                let conexion = format!("198.51.{}.{n}", 100 + tanda);
                for intento in 0..10 {
                    let codigo = format!("{:012}", 1_000 * tanda + 10 * n + intento);
                    let cuerpo = con_codigo(DUENO, &codigo, PIN_NUEVO, 9);
                    let r = reenviado(&app, &conexion, OLVIDADO, &cuerpo).await;
                    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "{conexion}, {intento}");
                }
            });
        }
        while let Some(termino) = atacantes.join_next().await {
            termino.unwrap();
        }
    }

    // Desde el celular que ya había entrado, que también gastó lo suyo.
    let r = reenviado(&app, "203.0.113.9", OLVIDADO, &del_dueno(1, CODIGO, 3)).await;
    let token = r.token(201);
    // Con el PIN nuevo, el bloqueo y los 30 ingresos ya no están: caben 30 otra vez.
    for n in 0..30 {
        let r = entra_de_su_casa(PIN_NUEVO).await;
        assert_eq!(r.estado, 201, "ingreso {n}: {}", r.texto);
    }
    entra_de_su_casa(PIN_NUEVO)
        .await
        .espera(DEMASIADOS_INGRESOS);
    assert_eq!(listar(&app, &token).await.estado, 200);
}

/// Un código que no sirve se contesta sin cifrar el PIN: si no, un extraño ocuparía el turno reservado del
/// dueño. Aquí el único hilo que puede cifrar está ocupado, y no se suelta hasta que contestaron todos. Con el
/// código bueno sí hace falta: espera a que se suelte.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_un_codigo_errado_no_cifra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let corre = async {
        let prueba = Prueba::nueva(conexion);
        prueba.con_dueno(2).await;
        prueba.con_dueno(3).await;
        prueba.codigo_puesto(&celular_de(3), CODIGO).await;
        prueba.creado_hace("24 hours").await;
        let app = con_su_codigo(&prueba).await;
        let mandar = |celular: &str, codigo: &str| {
            let (app, cuerpo) = (app.clone(), con_codigo(celular, codigo, PIN_NUEVO, 1));
            tokio::spawn(async move { usar(&app, cuerpo).await })
        };
        // El reloj se detiene con un hilo ocupado: es el único que hay.
        let mut ocupado = RelojDetenido::nuevo();
        for (caso, celular, codigo) in [
            ("errado", DUENO, "999999999999"),
            ("sin cuenta", "900000099", CODIGO),
            ("sin código", "900000002", CODIGO),
            ("vencido", "900000003", CODIGO),
            ("no son 12 cifras", DUENO, "1234"),
        ] {
            let pedido = mandar(celular, codigo);
            let inicio = Instant::now();
            while !pedido.is_finished() {
                // El tope es solo para no quedarse esperando: si cifra, no termina nunca.
                assert!(
                    inicio.elapsed() < Duration::from_secs(60),
                    "{caso}: quiso cifrar"
                );
                ocupado.vuelta(&prueba).await;
            }
            let r = pedido.await.unwrap();
            assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "{caso}");
        }
        let bueno = mandar(DUENO, CODIGO);
        for _ in 0..200 {
            ocupado.vuelta(&prueba).await;
        }
        assert!(!bueno.is_finished(), "el bueno contestó sin cifrar");
        drop(ocupado);
        bueno.await.unwrap().token(201);
    };
    std::thread::scope(|hilos| {
        let aparte = hilos.spawn(|| {
            tokio::runtime::Builder::new_current_thread()
                .max_blocking_threads(1)
                .enable_all()
                .build()
                .unwrap()
                .block_on(corre);
        });
        if let Err(fallo) = aparte.join() {
            std::panic::resume_unwind(fallo);
        }
    });
}

/// Usarlo pone en cero los cuatro topes de la persona: los dos del número, «Ingresos» y el de ese celular
/// conocido. El de otra persona y el de la conexión siguen, y el intento bueno se devuelve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_usarlo_pone_los_topes_en_cero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    prueba.con_dueno(2).await;
    let conocido = prueba.abierta(DUENO, 1).await;
    let suya = desde_otra(&app, 1);
    let ajeno = desde_otra(&app, 2);
    ingresar(&suya, DUENO, PIN).await.token(201);
    ingresar(&suya, &celular_de(2), PIN).await.token(201);
    for _ in 0..5 {
        let r = ingresar_con_pase(&suya, DUENO, OTRO_PIN, &conocido).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        let r = ingresar(&ajeno, DUENO, OTRO_PIN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    let r = ingresar(&ajeno, &celular_de(2), OTRO_PIN).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    ingresar_con_pase(&suya, DUENO, PIN, &conocido)
        .await
        .espera(DEMASIADOS_INTENTOS);
    ingresar(&suya, DUENO, PIN)
        .await
        .espera(DEMASIADOS_INTENTOS);
    // 1 y 1 de ingresos, 5 del conocido, 3 × 5 del número y su conexión, y 3 de la otra.
    prueba.quedan_contados(1 + 1 + 5 + 15 + 3).await;

    let nueva = usar(&suya, del_dueno(1, CODIGO, 1)).await.token(201);
    // Quedan los 6 de la conexión del ajeno, y de la otra persona, 1 ingreso y 2 de su número.
    prueba.quedan_contados(6 + 1 + 2).await;
    // Vuelve a tener sus cinco errores, sin conocer el celular y conociéndolo.
    for _ in 0..4 {
        let r = ingresar(&ajeno, DUENO, OTRO_PIN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        let r = ingresar_con_pase(&suya, DUENO, OTRO_PIN, &nueva).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    ingresar(&suya, DUENO, PIN_NUEVO).await.token(201);
    ingresar_con_pase(&suya, DUENO, PIN_NUEVO, &nueva)
        .await
        .token(201);
}

/// Desde una conexión, el error 31 da 429. Es la misma cuenta de los PIN errados, y una hora después se
/// empieza de cero. Ni con el código bueno se pasa, y no lo gasta: desde otra conexión sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_el_error_31_de_una_conexion_es_429(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    let casa = desde_otra(&app, 1);
    let errado = || con_codigo(DUENO, "999999999999", PIN_NUEVO, 1);
    // Diez son PIN errados, contra números sin cuenta.
    for n in 0..10 {
        let r = ingresar(&casa, &format!("91110000{n}"), PIN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
        for _ in 0..2 {
            let r = usar(&casa, errado()).await;
            assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "{n}");
        }
    }
    for cuerpo in [errado(), del_dueno(1, CODIGO, 1)] {
        let espera = usar(&casa, cuerpo).await.espera(CONEXION_FRENADA);
        assert!((3_540..=3_600).contains(&espera), "{espera}");
    }
    let r = ingresar(&casa, DUENO, PIN).await;
    r.espera(CONEXION_FRENADA);
    // Lo que se rechaza por mal escrito va antes.
    let r = usar(&casa, con_codigo("12345", CODIGO, PIN_NUEVO, 1)).await;
    assert_eq!(r.par(), CELULAR_INVALIDO);
    // El número no lleva ninguno: desde otra conexión, su PIN entra y su código sirve.
    let otra = desde_otra(&app, 2);
    ingresar(&otra, DUENO, PIN).await.token(201);
    usar(&otra, del_dueno(1, CODIGO, 1)).await.token(201);
    prueba.pasan("1 hour").await;
    let r = usar(&casa, errado()).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
}

/// Cuarenta a la vez desde una conexión: se miran 30. Cada uno se cuenta antes de mirarlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cuarenta_a_la_vez_y_se_miran_treinta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    prueba.codigo_puesto(DUENO, CODIGO).await;
    // Cada servidor tiene su fila: así se cruzan en la base.
    let servidores: Vec<Router> = (0..4)
        .map(|_| desde_otra(&prueba.servidor(CLAVE), 1))
        .collect();
    let mut juntos = JoinSet::new();
    for n in 0..40 {
        let app = servidores[n % 4].clone();
        juntos.spawn(async move {
            usar(&app, con_codigo(DUENO, &format!("{n:012}"), PIN_NUEVO, 1)).await
        });
    }
    let mut mirados = 0;
    for r in juntos.join_all().await {
        if r.estado == 401 {
            assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
            mirados += 1;
        } else {
            r.espera(CONEXION_FRENADA);
        }
    }
    assert_eq!(mirados, 30);
}

/// Un acierto no cuenta como error ni borra los que había: con 29, queda uno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_el_bueno_se_devuelve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    let errado = || con_codigo(DUENO, "999999999999", PIN_NUEVO, 1);
    for _ in 0..29 {
        let r = usar(&app, errado()).await;
        assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
    }
    for _ in 0..2 {
        prueba.codigo_puesto(DUENO, CODIGO).await;
        usar(&app, del_dueno(1, CODIGO, 1)).await.token(201);
        prueba.quedan_contados(29).await;
    }
    let r = usar(&app, errado()).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
    usar(&app, errado()).await.espera(CONEXION_FRENADA);
}

/// Cortar la conexión no ahorra un intento: el que ya estaba en la base queda contado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cortar_no_ahorra_un_intento(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    let mut candado = desde_fuera(&prueba).await;
    sqlx::raw_sql("LOCK TABLE intentos_ingreso IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let pedido = [tokio::spawn(async move {
        usar(&app, con_codigo(DUENO, "999999999999", PIN_NUEVO, 1)).await
    })];
    let inicio = Instant::now();
    let mut llego = false;
    while !llego && !pedido[0].is_finished() && inicio.elapsed() < Duration::from_secs(30) {
        llego = esperan(&prueba, "mb_plataforma", 1, &pedido).await;
    }
    pedido[0].abort();
    candado.rollback().await.unwrap();
    assert!(llego, "no llegó a contar el intento");
    let [pedido] = pedido;
    assert!(pedido.await.is_err_and(|e| e.is_cancelled()));
    prueba.quedan_contados(1).await;
}

/// Veinte códigos errados contra un número no lo bloquean, en ningún tope suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_un_error_nunca_cuenta_en_el_numero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    let conocido = prueba.abierta(DUENO, 1).await;
    for n in 0..20 {
        let r = usar(
            &desde_otra(&app, n),
            con_codigo(DUENO, "999999999999", PIN_NUEVO, 1),
        )
        .await;
        assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
    }
    prueba.quedan_contados(20).await;
    ingresar(&app, DUENO, PIN).await.token(201);
    ingresar_con_pase(&app, DUENO, PIN, &conocido)
        .await
        .token(201);
    let bloqueos = prueba.anotaron("ingreso_bloqueado").await;
    assert_eq!(bloqueos, [""; 0]);
}

// --- CA-6 ---

/// Un celular cerrado por el código conserva sus 6 ventas: con el PIN nuevo entran una vez cada una, a su
/// nombre, con su hora y sin marca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_las_seis_por_enviar_entran_una_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    con_leche(&prueba).await;
    // El 2 vendió sin conexión; el PIN se crea desde el 1.
    let cerrado = prueba.abierta(DUENO, 2).await;
    let ya = reloj();
    let seis: Vec<(u32, Value)> = (1..=6)
        .map(|v| (v, una_leche(ya - i64::from(v) * 60 * MINUTO)))
        .collect();
    usar(&app, del_dueno(1, CODIGO, 1)).await.token(201);

    let leches = "SELECT stock::text FROM productos";
    for (v, cuerpo) in &seis {
        let r = vender(&app, &cerrado, *v, cuerpo.clone()).await;
        assert_eq!(r.par(), CERRADA_POR_PIN_RESTABLECIDO, "venta {v}");
    }
    assert_eq!(prueba.filas(leches).await, ["24"]);

    let nuevo = entrar_con(&app, (DUENO, PIN_NUEVO), 2, json!({}))
        .await
        .token(201);
    for estado in [201, 200] {
        for (v, cuerpo) in &seis {
            let cuerpo = con(cuerpo.clone(), "reloj", reloj());
            let r = vender(&app, &nuevo, *v, cuerpo).await;
            assert_eq!(r.estado, estado, "venta {v}: {}", r.texto);
        }
        assert_eq!(prueba.filas(leches).await, ["18"]);
    }
    for (v, cuerpo) in &seis {
        let quedo = prueba.quedo(*v).await.unwrap();
        assert_eq!(quedo.hora, cuerpo["hora"].as_i64().unwrap(), "{v}");
        assert_eq!((quedo.marcas.len(), quedo.cierre), (0, None), "{v}");
        assert_eq!(quedo.persona, DUENO, "{v}");
    }
    let suman = "SELECT count(*) || '|' || sum(total) FROM ventas";
    assert_eq!(prueba.filas(suman).await, ["6|2700"]);
}

// --- CA-7 ---

/// Con cinco celulares de otros abiertos en Negocio, entra igual, y ninguno se cierra: quedan seis.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_la_bodega_llena_entra_igual(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = con_su_codigo(&prueba).await;
    let mut otros = Vec::new();
    for n in 11..=15 {
        let celular = format!("9000000{n}");
        prueba.vendedor(&bodega_id(1), &celular).await;
        otros.push(prueba.abierta(&celular, n).await);
    }
    // Con su PIN no cabe.
    tope(&ingresar(&app, DUENO, PIN).await);
    let nueva = usar(&app, del_dueno(1, CODIGO, 1)).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1, 11, 12, 13, 14, 15]);
    for token in otros.iter().chain([&nueva]) {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
}

/// En Básico queda solo el suyo: a los de otras personas les dice que se entró en otro celular; a los de él,
/// que se creó un PIN nuevo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_en_basico_queda_solo_el_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno_en_basico(1).await;
    prueba.codigo_puesto(DUENO, CODIGO).await;
    prueba.con_dueno(2).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    let app = prueba.servidor(CLAVE);
    let suya = prueba.abierta(DUENO, 1).await;
    // El vendedor tiene una en su celular, y otra en el mismo con que el dueño crea el PIN.
    let del_vendedor = prueba.abierta(VENDEDOR, 5).await;
    let en_el_mismo = prueba.sesion(VENDEDOR, &aparato(2), 6).await;
    let vecina = prueba.abierta(&celular_de(2), 7).await;
    let nueva = usar(&app, del_dueno(1, CODIGO, 2)).await.token(201);
    let r = listar(&app, &suya).await;
    assert_eq!(r.par(), CERRADA_POR_PIN_RESTABLECIDO);
    let r = listar(&app, &del_vendedor).await;
    assert_eq!(r.par(), CERRADA_POR_OTRO_CELULAR);
    // Es el mismo celular: como al ingresar, no lo cierra.
    for token in [&nueva, &en_el_mismo, &vecina] {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    // El del vendedor sigue siendo conocido.
    let r = ingresar_con_pase(&app, VENDEDOR, PIN, &del_vendedor).await;
    r.token(201);
}
