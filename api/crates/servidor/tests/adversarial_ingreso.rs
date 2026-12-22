//! Ataques a los topes, la conexión, el cambio de PIN y la bitácora (spec 003, tarea A1).
//!
//! Escritas primero sin leer la implementación, solo con la spec y el contrato.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderValue, Request, header};
use comun::*;
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const OTRO_CELULAR: &str = "900480318";
const ERRADO: &str = "480217";
const NUEVO: &str = "480219";
const CASA: &str = "198.51.100.7";
const PROXY: &str = "192.0.2.1";
const DEMASIADOS_INGRESOS: Freno = ("demasiados_ingresos", "Entraste muchas veces hoy.");
/// Lo más que espera un dueño desde un celular conocido (CA-10 y CA-21).
const PLAZO_DEL_DUENO: Duration = Duration::from_secs(3);

fn numero(n: usize) -> String {
    format!("9111{n:05}")
}

fn bodega(n: usize) -> String {
    format!("0b0de6a0-0000-4000-8000-0000001{n:05}")
}

fn direccion(n: usize) -> String {
    format!("198.18.{}.{}", n / 250, n % 250)
}

async fn uno(prueba: &Prueba, consulta: &str) -> String {
    prueba.filas(consulta).await.remove(0)
}

// --- Más PIN de los que permiten los topes ---

/// Sesenta pedidos con PIN errado a la vez, cada uno desde su dirección. Los desconocidos
/// mezclan ingresos y registros repetidos; los conocidos, ingresos y cambios de PIN. Da cuántos
/// se compararon en cada grupo.
async fn rafaga(app: &Router, pase: &str, durante: Duration) -> [usize; 2] {
    let formas = [
        "900480317",
        "+51 900 480 317",
        "51900480317",
        "900-480-317",
        " 900480317 ",
    ];
    let mut pedidos = JoinSet::new();
    for n in 0..60u32 {
        let (app, pase) = (desde(app, &direccion(n as usize)), pase.to_owned());
        pedidos.spawn(async move {
            tokio::time::sleep(durante * n / 60).await;
            let celular = formas[n as usize % formas.len()];
            let r = match n % 4 {
                0 => ingresar(&app, celular, ERRADO).await,
                1 => registrar(&app, BODEGA, registro("Bodega", celular, ERRADO)).await,
                2 => ingresar_con_pase(&app, celular, ERRADO, &pase).await,
                _ => cambiar_pin(&app, &pase, ERRADO, NUEVO).await,
            };
            (n, r)
        });
    }
    let mut comparados = [0; 2];
    for (n, r) in pedidos.join_all().await {
        if r.estado == 429 {
            r.espera(DEMASIADOS_INTENTOS);
            continue;
        }
        let esperado = match n % 4 {
            1 => CELULAR_REGISTRADO,
            3 => PIN_ACTUAL_ERRADO,
            _ => CREDENCIALES_INVALIDAS,
        };
        assert_eq!(r.par(), esperado);
        comparados[usize::from(n % 4 >= 2)] += 1;
    }
    comparados
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn mezclar_rutas_no_da_mas_intentos_ni_al_vencer_el_bloqueo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let pase = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    assert_eq!(rafaga(&app, &pase, Duration::ZERO).await, [5, 5]);
    // El bloqueo vence a mitad de la ráfaga: tampoco ahí caben más de cinco.
    prueba.pasan("14 minutes 59.6 seconds").await;
    let comparados = rafaga(&app, &pase, Duration::from_millis(900)).await;
    assert_eq!(comparados, [5, 5]);
    // Diez en el día: el número queda cerrado; el celular conocido sigue con su cuenta.
    prueba.pasan("15 minutes").await;
    assert_eq!(rafaga(&app, &pase, Duration::ZERO).await, [0, 5]);
    let r = ingresar(&desde(&app, CASA), CELULAR, PIN).await;
    assert!(r.espera(DEMASIADOS_INTENTOS) > 80_000);
}

// --- Cortar la conexión ---

/// Pedidos cortados en cualquier paso: el servidor no se queda con una fila ni con un turno, y
/// cada uno cuenta una vez o ninguna, igual en todos sus topes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_en_cualquier_paso_no_deja_nada_tomado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let pase = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    // Primero el dueño: entra y cambia su PIN, cortado cada vez en otro paso.
    let mut pedidos = JoinSet::new();
    for n in 0..16u64 {
        let (app, pase) = (desde(&app, CASA), pase.clone());
        pedidos.spawn(tokio::time::timeout(
            Duration::from_millis(n * 6),
            async move {
                if n % 2 == 0 {
                    cambiar_pin(&app, &pase, PIN, NUEVO).await
                } else {
                    ingresar_con_pase(&app, CELULAR, PIN, &pase).await
                }
            },
        ));
    }
    pedidos.join_all().await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    prueba.olvidar_intentos().await;
    // Entra con el PIN que haya quedado: el cambio se hizo entero o no se hizo.
    let viejo = ingresar_con_pase(&app, CELULAR, PIN, &pase).await;
    let nuevo = ingresar_con_pase(&app, CELULAR, NUEVO, &pase).await;
    let estados = BTreeSet::from([viejo.estado, nuevo.estado]);
    assert_eq!(estados, BTreeSet::from([201, 401]));
    prueba.olvidar_intentos().await;

    // Después, desconocidos. De tres en tres contra un mismo número: uno calcula y dos esperan.
    let mut pedidos = JoinSet::new();
    for n in 0..120usize {
        let app = desde(&app, &direccion(n));
        pedidos.spawn(async move {
            let plazo = Duration::from_micros(n as u64 * 700);
            let _ = tokio::time::timeout(plazo, ingresar(&app, &numero(n / 3), ERRADO)).await;
        });
    }
    pedidos.join_all().await;

    // Nada quedó tomado: todos responden enseguida, sin esperar los 5 segundos de un turno.
    let mut despues = JoinSet::new();
    for n in 0..40usize {
        let app = desde(&app, &direccion(200 + n));
        despues.spawn(async move { ingresar(&app, &numero(n), ERRADO).await });
    }
    let inicio = Instant::now();
    for r in despues.join_all().await {
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    assert!(
        inicio.elapsed() < Duration::from_secs(4),
        "{:?}",
        inicio.elapsed()
    );

    // Cada error está en los dos topes de su número y en el de su conexión, o en ninguno.
    let suma = "SELECT sum(cardinality(fallos))::text FROM intentos_ingreso";
    let suma: usize = uno(&prueba, suma).await.parse().unwrap();
    assert!(suma.is_multiple_of(3), "{suma}");
    assert!((40 * 3..=(40 + 120) * 3).contains(&suma), "{suma}");
}

/// Pasa bytes entre el servidor y PostgreSQL. La base tarda `demora` en cada respuesta, como si
/// estuviera en otra máquina: así un corte puede caer entre lo que se guarda y su respuesta.
fn base_lejana(destino: u16, demora: Duration) -> u16 {
    let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let puerto = escucha.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for entrada in escucha.incoming() {
            let entrada = entrada.unwrap();
            let salida = TcpStream::connect((Ipv4Addr::LOCALHOST, destino)).unwrap();
            for (mut de, mut a, demora) in [
                (
                    entrada.try_clone().unwrap(),
                    salida.try_clone().unwrap(),
                    Duration::ZERO,
                ),
                (salida, entrada, demora),
            ] {
                std::thread::spawn(move || {
                    let mut trozo = [0; 8192];
                    while let Ok(n @ 1..) = de.read(&mut trozo) {
                        std::thread::sleep(demora);
                        if a.write_all(&trozo[..n]).is_err() {
                            break;
                        }
                    }
                });
            }
        }
    });
    puerto
}

/// Quien corta la conexión justo en el quinto error igual bloquea la cuenta. El dueño debe
/// poder verlo: el bloqueo y su fila van juntos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_el_error_que_bloquea_no_borra_el_rastro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const CUENTAS: usize = 32;
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let puerto = base_lejana(conexion.get_port(), Duration::from_millis(25));
    let url = |rol| {
        let base = conexion.get_database().unwrap();
        SecretString::from(format!("postgres://{rol}@127.0.0.1:{puerto}/{base}"))
    };
    let base = Base::perezosa(&url("mb_tienda"), &url("mb_plataforma")).unwrap();
    let app = servidor::rutas(base, ajustes(CLAVE, false)).unwrap();
    let mut primeros = JoinSet::new();
    for n in 0..CUENTAS {
        prueba.cuenta(&bodega(n), &numero(n)).await;
        let app = desde(&app, &direccion(n));
        primeros.spawn(async move { ingresar(&app, &numero(n), ERRADO).await.estado });
    }
    assert_eq!(primeros.join_all().await, [401; CUENTAS]);
    // Como si cada cuenta llevara cuatro.
    prueba
        .sql("UPDATE intentos_ingreso SET fallos = array_fill(fallos[1], ARRAY[4])")
        .await;

    // El corte cae en otro momento con cada cuenta, de a cuatro para no esperar a la base.
    let mut cortados = JoinSet::new();
    for n in 0..CUENTAS {
        let app = desde(&app, &direccion(n));
        cortados.spawn(async move {
            tokio::time::sleep(Duration::from_millis(350) * (n as u32 / 4)).await;
            let plazo = Duration::from_millis(30 + 8 * n as u64);
            let _ = tokio::time::timeout(plazo, ingresar(&app, &numero(n), ERRADO)).await;
        });
    }
    cortados.join_all().await;
    tokio::time::sleep(Duration::from_millis(500)).await;

    let bloqueadas = "SELECT count(*)::text FROM intentos_ingreso WHERE bloqueado_hasta > now()";
    let bloqueadas: usize = uno(&prueba, bloqueadas).await.parse().unwrap();
    assert!(
        (1..CUENTAS).contains(&bloqueadas),
        "los cortes cayeron todos del mismo lado: {bloqueadas}"
    );
    let consulta = "SELECT count(*)::text FROM bitacora WHERE accion = 'ingreso_bloqueado'";
    // Anotarlo puede tardar un poco más que el corte.
    let mut filas = 0;
    for _ in 0..30 {
        filas = uno(&prueba, consulta).await.parse().unwrap();
        if filas >= bloqueadas {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(
        filas, bloqueadas,
        "filas en la bitácora y cuentas bloqueadas"
    );
}

// --- Conexión ---

/// Un error contra ese número con una cabecera de bytes cualesquiera.
async fn reenviado(app: &Router, n: usize, lineas: &[&[u8]]) -> Respuesta {
    let mut pedido = Request::builder()
        .method("POST")
        .uri("/v1/sesiones")
        .header(header::CONTENT_TYPE, "application/json");
    for linea in lineas {
        pedido = pedido.header("X-Forwarded-For", HeaderValue::from_bytes(linea).unwrap());
    }
    let cuerpo = Body::from(ingreso(&numero(n), ERRADO).to_string());
    enviar(app, pedido.body(cuerpo).unwrap()).await
}

/// El último valor lo pone el proxy. Lo que el atacante escriba delante, aunque no sea texto,
/// no lo cambia: si no, sus errores irían a la cuenta del proxy, que es de todos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_escrito_delante_no_cambia_de_quien_es_la_conexion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let detras = prueba.servidor_con(servidor::Ajustes {
        proxy: Some(PROXY.parse().unwrap()),
        ..ajustes(CLAVE, false)
    });
    let proxy = desde(&detras, PROXY);
    let casos: &[(&str, &[&[u8]], &str)] = &[
        ("bytes delante", &[b"\xff\xfe, 198.51.100.7"], CASA),
        ("tilde delante", &["ñ, 198.51.100.7".as_bytes()], CASA),
        ("bytes en otra línea", &[b"\xff", b"198.51.100.7"], CASA),
        ("tabulador", &[b"203.0.113.1,\t198.51.100.7"], CASA),
        ("muchas comas", &[b",,,, ,198.51.100.7"], CASA),
        ("comillas delante", &[b"\"203.0.113.1, 198.51.100.7"], CASA),
        ("línea vacía al final", &[b"198.51.100.7", b""], PROXY),
        ("bytes al final", &[b"198.51.100.7, \xff"], PROXY),
        ("con puerto", &[b"198.51.100.7:4433"], PROXY),
        ("entre corchetes", &[b"[2001:db8:0:9::1]"], PROXY),
        ("con zona", &[b"fe80::1%eth0"], PROXY),
        ("con ceros", &[b"198.051.100.007"], PROXY),
        (
            "IPv6 larga",
            &[b"2001:0DB8:0000:0009:ffff:ffff:ffff:ffff"],
            "2001:db8:0:9::1",
        ),
        ("IPv4 en hexadecimal", &[b"::ffff:c633:6407"], CASA),
    ];
    let mut mal = Vec::new();
    for (n, (caso, lineas, esperada)) in casos.iter().enumerate() {
        prueba.olvidar_intentos().await;
        let r = reenviado(&proxy, 2 * n, lineas).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{caso}");
        let r = ingresar(&desde(&app, esperada), &numero(2 * n + 1), ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{caso}");
        // Las dos veces fue la misma conexión: es la única cuenta con dos.
        let juntas = "SELECT count(*)::text FROM intentos_ingreso WHERE cardinality(fallos) = 2";
        if uno(&prueba, juntas).await != "1" {
            mal.push(*caso);
        }
    }
    assert!(mal.is_empty(), "contaron para otra dirección: {mal:?}");
}

// --- El pase de otro ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn solo_el_pase_propio_y_vigente_hace_conocido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let propio = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    // Un vendedor de la misma bodega, y quien tuvo antes ese mismo número.
    prueba
        .sql(&format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('{BODEGA}', '{OTRO_CELULAR}', 'vendedor', '{HASH_DE_PIN}')"
        ))
        .await;
    let del_vendedor = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{CELULAR}'"
        ))
        .await;
    prueba.cuenta(OTRA_BODEGA, CELULAR).await;
    let del_de_ahora = prueba.sesion(CELULAR, DISPOSITIVO, 0xabc).await;
    for _ in 0..5 {
        let r = ingresar(&app, CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }

    let casos: Vec<(&str, Value)> = vec![
        ("del vendedor", json!(del_vendedor)),
        ("del dueño anterior del número", json!(propio)),
        ("con mayúsculas", json!(del_de_ahora.to_uppercase())),
        ("con espacio", json!(format!("{del_de_ahora} "))),
        ("con Bearer", json!(format!("Bearer {del_de_ahora}"))),
        ("con nulo dentro", json!(format!("{del_de_ahora}\0"))),
        ("vacío", json!("")),
        ("larguísimo", json!("0".repeat(3000))),
        ("nulo", json!(null)),
    ];
    for (caso, pase) in casos {
        let mut cuerpo = ingreso(CELULAR, PIN);
        cuerpo["pase"] = pase;
        let r = pedir(&app, "POST", "/v1/sesiones", None, Some(cuerpo)).await;
        assert_eq!(r.estado, 429, "{caso}: {}", r.texto);
        r.espera(DEMASIADOS_INTENTOS);
    }
    // Un vendedor retirado no entra ni con su pase, y el token de quien ya no está no cambia nada.
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{OTRO_CELULAR}'"
        ))
        .await;
    let r = ingresar_con_pase(&app, OTRO_CELULAR, PIN, &del_vendedor).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    for token in [&del_vendedor, &propio] {
        assert_eq!(
            cambiar_pin(&app, token, PIN, NUEVO).await.par(),
            SESION_CERRADA
        );
    }
    ingresar_con_pase(&app, CELULAR, PIN, &del_de_ahora)
        .await
        .token(201);
}

// --- Carreras con el cambio de PIN ---

/// Todo a la vez contra una cuenta: dos cambios desde el mismo celular, uno desde otro, «Salir»,
/// ingresos con el PIN viejo y con los nuevos, y registros repetidos. Al terminar, solo sirven
/// las sesiones que van con el PIN que quedó, y la bitácora dice lo mismo que las respuestas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todo_a_la_vez_contra_el_cambio_de_pin(_: PgPoolOptions, conexion: PgConnectOptions) {
    const NUEVOS: [&str; 3] = ["480219", "480221", "480223"];
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let mut cambiaron = 0;
    for ronda in 0..8u64 {
        let (bodega, celular) = (bodega(ronda as usize), numero(ronda as usize));
        prueba.cuenta(&bodega, &celular).await;
        let base = 10 * (ronda as u32 + 1);
        let a = prueba.sesion(&celular, DISPOSITIVO, base).await;
        let b = prueba.sesion(&celular, OTRO_DISPOSITIVO, base + 1).await;
        let c = prueba.sesion(&celular, OTRO_DISPOSITIVO, base + 2).await;
        let mut pedidos = JoinSet::new();
        for n in 0..12usize {
            let app = desde(&app, &direccion(n));
            let (bodega, celular) = (bodega.clone(), celular.clone());
            let (a, b, c) = (a.clone(), b.clone(), c.clone());
            pedidos.spawn(async move {
                tokio::time::sleep(Duration::from_millis(ronda * (n as u64 % 5))).await;
                match n {
                    0 => (n, cambiar_pin(&app, &a, PIN, NUEVOS[0]).await),
                    1 => (n, cambiar_pin(&app, &a, PIN, NUEVOS[1]).await),
                    2 => (n, cambiar_pin(&app, &b, PIN, NUEVOS[2]).await),
                    3 => (n, salir(&app, &b).await),
                    4 => (n, salir(&app, &c).await),
                    5 => (n, ingresar_con_pase(&app, &celular, PIN, &c).await),
                    6 => (n, ingresar_con_pase(&app, &celular, NUEVOS[0], &a).await),
                    7 => (n, ingresar(&app, &celular, NUEVOS[2]).await),
                    8 | 9 => (n, ingresar(&app, &celular, PIN).await),
                    _ => (
                        n,
                        registrar(&app, &bodega, registro("B", &celular, PIN)).await,
                    ),
                }
            });
        }
        let respuestas = pedidos.join_all().await;
        for (n, r) in &respuestas {
            assert!(r.estado < 500, "ronda {ronda}, pedido {n}: {}", r.texto);
        }
        let cambios: Vec<usize> = respuestas
            .iter()
            .filter(|(n, r)| *n < 3 && r.estado == 204)
            .map(|(n, _)| *n)
            .collect();
        assert!(cambios.len() <= 1, "ronda {ronda}: {cambios:?}");
        cambiaron += cambios.len();
        let vigente = cambios.first().map_or(PIN, |n| NUEVOS[*n]);
        let quien_cambio = cambios.first().map(|n| if *n == 2 { &b } else { &a });

        // Con qué PIN se abrió cada sesión nueva.
        for (n, r) in &respuestas {
            if !matches!(r.estado, 200 | 201) {
                continue;
            }
            let pin = match n {
                6 => NUEVOS[0],
                7 => NUEVOS[2],
                _ => PIN,
            };
            let sirve = listar(&app, &r.token(r.estado)).await.estado == 200;
            assert_eq!(sirve, pin == vigente, "ronda {ronda}, pedido {n}");
        }
        for (caso, token) in [("a", &a), ("b", &b), ("c", &c)] {
            if quien_cambio.is_some_and(|q| q != token) {
                let estado = listar(&app, token).await.estado;
                assert_eq!(estado, 401, "ronda {ronda}: sigue abierta {caso}");
            }
        }

        let hubo = |estado: &[u16], de: &dyn Fn(usize) -> bool| {
            let cuantos = respuestas
                .iter()
                .filter(|(n, r)| de(*n) && estado.contains(&r.estado))
                .count();
            cuantos.to_string()
        };
        let anotadas = async |accion: &str| {
            uno(
                &prueba,
                &format!(
                    "SELECT count(*)::text FROM bitacora
                      WHERE bodega_id = '{bodega}' AND accion = '{accion}'"
                ),
            )
            .await
        };
        assert_eq!(anotadas("pin_cambiado").await, cambios.len().to_string());
        assert_eq!(anotadas("ingreso").await, hubo(&[200, 201], &|n| n > 4));
        // «Salir» da 204 si la sesión se cerró entre medio, pero entonces no se anota.
        let motivos = uno(
            &prueba,
            &format!(
                "SELECT count(*)::text FROM sesiones
                  WHERE bodega_id = '{bodega}' AND motivo_cierre = 'salir'"
            ),
        )
        .await;
        assert_eq!(anotadas("salida").await, motivos, "ronda {ronda}");
        prueba.olvidar_intentos().await;
    }
    assert!(cambiaron > 0, "ningún cambio ganó su carrera");
}

// --- Registros ---

/// Veinticinco bodegas a la vez desde una conexión: entran diez. Y un registro enviado dos
/// veces por mala señal gasta un solo cupo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn registros_a_la_vez_no_pasan_el_cupo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let casa = desde(&app, CASA);
    let doble = async |n: usize| {
        let (una, otra) = (casa.clone(), casa.clone());
        let pedido = registro("Doble", &numero(n), PIN);
        let bodega = bodega(n);
        let (x, y) = tokio::join!(
            registrar(&una, &bodega, pedido.clone()),
            registrar(&otra, &bodega, pedido)
        );
        let mut estados = [x.estado, y.estado];
        estados.sort_unstable();
        assert_eq!(estados, [200, 201], "{} {}", x.texto, y.texto);
    };
    for n in 0..3 {
        doble(n).await;
    }
    // Tres cupos de registro y tres ingresos, los de repetirlo. Ningún error.
    prueba.quedan_contados(3 + 3).await;

    let mut pedidos = JoinSet::new();
    for n in 10..35 {
        let casa = casa.clone();
        pedidos.spawn(async move {
            registrar(&casa, &bodega(n), registro("Falsa", &numero(n), PIN)).await
        });
    }
    let mut creadas = 0;
    for r in pedidos.join_all().await {
        if r.estado == 201 {
            creadas += 1;
        } else {
            assert!(r.espera(REGISTROS_FRENADOS) > 80_000);
        }
    }
    assert_eq!(creadas, 7);
    assert_eq!(prueba.cuentas().await, [10, 10, 13]);
    prueba.quedan_contados(10 + 3).await;
    let filas = "SELECT count(*)::text FROM bitacora WHERE accion = 'bodega_registrada'";
    assert_eq!(uno(&prueba, filas).await, "10");
}

/// Alguien quema un número que todavía no tiene cuenta. Su dueño igual se registra, y desde ese
/// celular entra y cambia su PIN aunque el número siga cerrado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn quemar_un_numero_sin_cuenta_no_impide_registrarlo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    for vuelta in 0..2 {
        for n in 0..5 {
            let r = ingresar(&desde(&app, &direccion(n)), CELULAR, ERRADO).await;
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{vuelta}");
        }
        prueba.pasan("15 minutes").await;
    }
    let r = ingresar(&app, CELULAR, PIN).await;
    assert!(r.espera(DEMASIADOS_INTENTOS) > 80_000);

    let casa = desde(&app, CASA);
    let token = registrar(&casa, BODEGA, registro_ca_01()).await.token(201);
    ingresar_con_pase(&casa, CELULAR, PIN, &token)
        .await
        .token(201);
    assert_eq!(cambiar_pin(&casa, &token, PIN, NUEVO).await.estado, 204);
    ingresar_con_pase(&casa, CELULAR, NUEVO, &token)
        .await
        .token(201);
}

// --- Que nada crezca sin límite ---

/// Con los topes llenos, seguir enviando no agrega ni agranda filas: ni con números nuevos, ni
/// con celulares inventados, ni con bodegas inventadas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_rechazado_no_ocupa_lugar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let casa = desde(&app, CASA);
    prueba.cuenta(BODEGA, CELULAR).await;
    for _ in 0..5 {
        let r = ingresar(&casa, CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    for n in 0..25 {
        let r = ingresar(&casa, &numero(n), ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    let antes = prueba.foto(None).await;
    for n in 0..100 {
        let r = match n % 3 {
            0 => ingresar(&casa, &numero(100 + n), PIN).await,
            1 => registrar(&casa, &bodega(n), registro("Nueva", &numero(200 + n), PIN)).await,
            _ => {
                let mut cuerpo = ingreso(CELULAR, PIN);
                cuerpo["dispositivo"] = json!(bodega(n));
                pedir(
                    &desde(&app, &direccion(n)),
                    "POST",
                    "/v1/sesiones",
                    None,
                    Some(cuerpo),
                )
                .await
            }
        };
        r.espera(if n % 3 == 2 {
            DEMASIADOS_INTENTOS
        } else {
            CONEXION_FRENADA
        });
    }
    assert_eq!(prueba.foto(None).await, antes);
}

// --- Ocupar el turno reservado ---

/// Muchas cuentas del atacante entran a la vez con su PIN correcto y su pase: no gastan ningún
/// tope de errores. El dueño de otra bodega igual entra en 3 segundos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cuentas_propias_no_dejan_fuera_a_otro_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    const CUENTAS: usize = 300;
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let pase = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    prueba
        .sql(&format!(
            "INSERT INTO bodegas (id, nombre)
             SELECT ('0b0de6a0-0000-4000-8000-0000001' || lpad(n::text, 5, '0'))::uuid, 'Falsa'
               FROM generate_series(0, {CUENTAS} - 1) n;
             INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             SELECT id, '9111' || right(id::text, 5), 'dueno', '{HASH_DE_PIN}'
               FROM bodegas WHERE nombre = 'Falsa';
             INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             SELECT bodega_id, id, '{DISPOSITIVO}',
                    sha256(lpad(right(celular, 5), 64, 'f')::bytea)
               FROM usuarios WHERE celular <> '{CELULAR}'"
        ))
        .await;

    let mut ataque = JoinSet::new();
    for n in 0..CUENTAS {
        let app = desde(&app, CASA);
        ataque.spawn(async move {
            let pase = format!("{:f>64}", format!("{n:05}"));
            ingresar_con_pase(&app, &numero(n), PIN, &pase).await.estado
        });
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    let inicio = Instant::now();
    let r = ingresar_con_pase(&app, CELULAR, PIN, &pase).await;
    let tardo = inicio.elapsed();
    let estados = ataque.join_all().await;
    let entraron = estados.iter().filter(|e| **e == 201).count();
    assert!(entraron > 0, "el ataque no ocupó nada");
    assert!(
        r.estado == 201 && tardo <= PLAZO_DEL_DUENO,
        "el dueño recibió {} en {tardo:?}; del ataque entraron {entraron} de {CUENTAS}",
        r.estado
    );
}

/// Mil pedidos a la vez, sin parar, desde una conexión ya frenada, la mitad con un pase inventado. Solo se
/// demoran a sí mismos: ni al dueño de otra conexión ni al conocido que comparte esa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_conexion_frenada_no_demora_a_los_demas(_: PgPoolOptions, conexion: PgConnectOptions) {
    const PEDIDOS: usize = 1000;
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    for (bodega, celular) in [(BODEGA, CELULAR), (OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
    }
    let de_lejos = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let vecino = prueba.sesion(OTRO_CELULAR, OTRO_DISPOSITIVO, 2).await;
    let casa = desde(&app, CASA);
    let r = ingresar(&casa, &numero(0), ERRADO).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    // Como si esa conexión llevara treinta.
    prueba
        .sql("UPDATE intentos_ingreso SET fallos = array_fill(fallos[1], ARRAY[30])")
        .await;

    // Siempre hay mil en curso: quien recibe su respuesta vuelve a enviar.
    let frenados = Arc::new(AtomicUsize::new(0));
    let mut ataque = JoinSet::new();
    for n in 0..PEDIDOS {
        let (casa, frenados) = (casa.clone(), Arc::clone(&frenados));
        ataque.spawn(async move {
            let mut cuerpo = ingreso(&numero(1 + n), ERRADO);
            if n % 2 == 0 {
                cuerpo["pase"] = json!(format!("{n:064}"));
            }
            loop {
                let r = pedir(&casa, "POST", "/v1/sesiones", None, Some(cuerpo.clone())).await;
                if r.estado != 503 {
                    r.espera(CONEXION_FRENADA);
                    frenados.fetch_add(1, Ordering::Relaxed);
                }
            }
        });
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    let mut lentos = Vec::new();
    let lejos = desde(&app, &direccion(1));
    for ronda in 0..3 {
        let medido = async |caso: &str, app: &Router, celular: &str, pase: &str| {
            let inicio = Instant::now();
            let estado = ingresar_con_pase(app, celular, PIN, pase).await.estado;
            (format!("{caso}, ronda {ronda}"), estado, inicio.elapsed())
        };
        let (x, y) = tokio::join!(
            medido("otra conexión", &lejos, CELULAR, &de_lejos),
            medido("la misma conexión", &casa, OTRO_CELULAR, &vecino)
        );
        lentos.extend([x, y]);
    }
    lentos.retain(|(_, estado, tardo)| *estado != 201 || *tardo > PLAZO_DEL_DUENO);
    // Una respuesta que no se esperaba termina su tarea antes de tiempo.
    if let Some(roto) = ataque.try_join_next() {
        roto.unwrap();
    }
    ataque.abort_all();
    let frenados = frenados.load(Ordering::Relaxed);
    assert!(frenados > 0, "el ataque no llegó a contar");
    assert!(lentos.is_empty(), "{lentos:?}; frenados: {frenados}");
}

// --- Aciertos sin fin ---

/// Quien vio el PIN de otro entra una y otra vez, y cada acierto abre una sesión más. Con 30 al
/// día son unas diez mil en un año. Eso no puede impedir que el dueño cambie su PIN, que es lo
/// único que lo saca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn muchas_sesiones_no_impiden_cambiar_el_pin(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mia = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    prueba
        .sql(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             SELECT bodega_id, id, gen_random_uuid(), sha256(n::text::bytea)
               FROM usuarios, generate_series(1, 10000) n",
        )
        .await;
    let inicio = Instant::now();
    let r = cambiar_pin(&app, &mia, PIN, NUEVO).await;
    let tardo = inicio.elapsed();
    assert_eq!(r.par(), (204, ""), "en {tardo:?}");
    assert!(tardo <= PLAZO_DEL_DUENO, "{tardo:?}");
    let abiertas = "SELECT count(*)::text FROM sesiones WHERE cerrada_en IS NULL";
    assert_eq!(uno(&prueba, abiertas).await, "1");
}

/// Cuarenta aciertos a la vez de una persona, desde ocho conexiones: con pase, sin pase y
/// repitiendo su registro. Se abren treinta sesiones; el resto espera, sin cuenta de errado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cuarenta_aciertos_a_la_vez_abren_treinta_sesiones(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mia = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    let mut pedidos = JoinSet::new();
    for n in 0..40usize {
        let (app, mia) = (desde(&app, &direccion(n % 8)), mia.clone());
        pedidos.spawn(async move {
            match n % 5 {
                0 | 1 => ingresar_con_pase(&app, CELULAR, PIN, &mia).await,
                2 | 3 => ingresar(&app, CELULAR, PIN).await,
                _ => registrar(&app, BODEGA, registro_ca_01()).await,
            }
        });
    }
    let mut abiertas = Vec::new();
    let mut frenados = 0;
    for r in pedidos.join_all().await {
        if matches!(r.estado, 200 | 201) {
            abiertas.push(r.token(r.estado));
        } else {
            let espera = r.espera(DEMASIADOS_INGRESOS);
            assert!((86_000..=86_400).contains(&espera), "{espera}");
            frenados += 1;
        }
    }
    assert_eq!((abiertas.len(), frenados), (30, 10));
    // Las treinta y la que ya estaba; una fila por cada una.
    assert_eq!(prueba.cuentas().await, [1, 1, 31]);
    let filas = "SELECT count(*)::text FROM bitacora WHERE accion = 'ingreso'";
    assert_eq!(uno(&prueba, filas).await, "30");
    let bloqueos = "SELECT count(*)::text FROM bitacora WHERE accion = 'ingreso_bloqueado'";
    assert_eq!(uno(&prueba, bloqueos).await, "0");

    // Ninguno contó como PIN errado: los cinco intentos del número siguen enteros.
    let otra = desde(&app, CASA);
    for _ in 0..5 {
        let r = ingresar(&otra, CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    ingresar(&otra, CELULAR, PIN)
        .await
        .espera(DEMASIADOS_INTENTOS);

    // Quien ya tenía sesión sigue adentro y cambia su PIN, sin esperar. El tope es de la
    // persona: el PIN nuevo no lo borra.
    for token in [&mia, &abiertas[29]] {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    assert_eq!(cambiar_pin(&app, &mia, PIN, NUEVO).await.par(), (204, ""));
    ingresar_con_pase(&app, CELULAR, NUEVO, &mia)
        .await
        .espera(DEMASIADOS_INGRESOS);
    prueba.pasan("24 hours").await;
    ingresar_con_pase(&app, CELULAR, NUEVO, &mia)
        .await
        .token(201);
}
