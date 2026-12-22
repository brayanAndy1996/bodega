//! Topes por conexión y qué dirección vale (spec 003, CA-7 a CA-9).
//!
//! Llenar una conexión cuesta 30 cálculos: cada prueba lo hace pocas veces y luego pregunta
//! desde qué otras direcciones se nota.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const CASA: &str = "198.51.100.7";
const VECINO: &str = "203.0.113.7";
const PROXY: &str = "192.0.2.1";
const PIN_COMUN: &str = "123456";

fn numero(n: usize) -> String {
    format!("9111{n:05}")
}

fn bodega(n: usize) -> String {
    format!("0b0de6a0-0000-4000-8000-0000001{n:05}")
}

/// Un PIN muy usado contra los números de ese rango, de a 25 a la vez: los de una conexión
/// pasan de uno en uno, y todos juntos podrían agotar su espera en una máquina lenta. Da cuántos fueron 401 y
/// la espera de los demás, que deben ser `conexion_frenada`.
async fn barrer(app: &Router, numeros: std::ops::Range<usize>) -> (usize, Vec<u64>) {
    let (mut errados, mut esperas) = (0, Vec::new());
    for tanda in numeros.collect::<Vec<_>>().chunks(25) {
        let mut pedidos = JoinSet::new();
        for &n in tanda {
            let app = app.clone();
            pedidos.spawn(async move { ingresar(&app, &numero(n), PIN_COMUN).await });
        }
        for r in pedidos.join_all().await {
            if r.estado == 401 {
                assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
                errados += 1;
            } else {
                esperas.push(r.espera(CONEXION_FRENADA));
            }
        }
    }
    (errados, esperas)
}

// --- CA-7 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_pin_contra_mil_numeros(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    // La víctima está entre los números del final: con el freno puesto no se prueba.
    prueba.cuenta(BODEGA, &numero(999)).await;
    let conocido = prueba.sesion(&numero(999), DISPOSITIVO, 1).await;
    let casa = desde(&app, CASA);

    let (mut errados, mut frenados) = (0, 0);
    for tanda in 0..20 {
        let (mal, esperas) = barrer(&casa, tanda * 50..(tanda + 1) * 50).await;
        assert!(esperas.iter().all(|s| (3000..=3600).contains(s)));
        errados += mal;
        frenados += esperas.len();
    }
    assert_eq!((errados, frenados), (30, 970));

    // El celular conocido entra desde ahí, y sus errores ni sufren ni gastan ese tope.
    let r = ingresar_con_pase(&casa, &numero(999), "480219", &conocido).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    ingresar_con_pase(&casa, &numero(999), PIN, &conocido)
        .await
        .token(201);
    let r = cambiar_pin(&casa, &conocido, PIN, "480219").await;
    assert_eq!(r.par(), (204, ""));
    // Uno nuevo, con el PIN correcto, solo desde otra conexión.
    let r = ingresar(&casa, &numero(999), "480219").await;
    r.espera(CONEXION_FRENADA);
    ingresar(&desde(&app, VECINO), &numero(999), "480219")
        .await
        .token(201);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_la_hora_corre_desde_el_error_mas_viejo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = desde(&prueba.servidor(CLAVE, false), CASA);
    prueba.cuenta(BODEGA, CELULAR).await;
    let conocido = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;

    assert_eq!(barrer(&app, 0..1).await, (1, vec![]));
    prueba.pasan("10 minutes").await;
    assert_eq!(barrer(&app, 1..29).await, (28, vec![]));
    // Con 29, un acierto y un error de un conocido no cuentan; el que falta, sí.
    ingresar(&app, CELULAR, PIN).await.token(201);
    let r = ingresar_con_pase(&app, CELULAR, "480219", &conocido).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(barrer(&app, 29..30).await, (1, vec![]));

    let (_, esperas) = barrer(&app, 30..32).await;
    assert_eq!(esperas.len(), 2);
    assert!(
        esperas.iter().all(|s| (2940..=3000).contains(s)),
        "{esperas:?}"
    );

    // El más viejo cumple su hora: se acepta uno más, y la espera pasa a ser la del segundo.
    prueba.pasan("50 minutes").await;
    let (errados, esperas) = barrer(&app, 32..37).await;
    assert_eq!((errados, esperas.len()), (1, 4));
    assert!(
        esperas.iter().all(|s| (540..=600).contains(s)),
        "{esperas:?}"
    );
}

/// Lo rechazado no gasta otros topes, y con dos llenos se informa el del número.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_pedido_frenado_no_cuenta_en_ningun_tope(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = desde(&prueba.servidor(CLAVE, false), CASA);
    prueba.cuenta(BODEGA, CELULAR).await;
    for _ in 0..5 {
        let r = ingresar(&app, CELULAR, PIN_COMUN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    for _ in 0..30 {
        let r = ingresar(&app, CELULAR, PIN_COMUN).await;
        r.espera(DEMASIADOS_INTENTOS);
    }
    // La conexión lleva 5 y no 35: caben 25.
    let (errados, esperas) = barrer(&app, 0..31).await;
    assert_eq!((errados, esperas.len()), (25, 6));
    let r = ingresar(&app, CELULAR, PIN_COMUN).await;
    r.espera(DEMASIADOS_INTENTOS);

    // Y al número tampoco se le suma lo que frenó la conexión.
    for _ in 0..6 {
        let r = ingresar(&app, "900480318", PIN_COMUN).await;
        r.espera(CONEXION_FRENADA);
    }
    let otra = desde(&prueba.servidor(CLAVE, false), VECINO);
    let r = ingresar(&otra, "900480318", PIN_COMUN).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

/// Un `pase` de otra cuenta no salva a nadie del tope por conexión.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_un_pase_ajeno_la_conexion_sigue_contando(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = desde(&prueba.servidor(CLAVE, false), CASA);
    prueba.cuenta(BODEGA, CELULAR).await;
    let ajeno = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    for n in 0..31 {
        let r = ingresar_con_pase(&app, &numero(n), PIN_COMUN, &ajeno).await;
        if n < 30 {
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
        } else {
            r.espera(CONEXION_FRENADA);
        }
    }
}

// --- CA-8 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_diez_bodegas_al_dia_por_conexion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let casa = desde(&app, CASA);
    // Dieciséis a la vez: entran diez, ni una más.
    let mut pedidos = JoinSet::new();
    for n in 0..16 {
        let casa = casa.clone();
        pedidos.spawn(async move {
            let r = registrar(&casa, &bodega(n), registro("Bodega", &numero(n), PIN)).await;
            (n, r)
        });
    }
    let mut creadas = Vec::new();
    for (n, r) in pedidos.join_all().await {
        if r.estado == 201 {
            creadas.push(n);
        } else {
            let espera = r.espera(REGISTROS_FRENADOS);
            assert!((86_340..=86_400).contains(&espera), "{espera}");
        }
    }
    assert_eq!(creadas.len(), 10);
    assert_eq!(prueba.cuentas().await, [10, 10, 10]);

    // El undécimo no guarda nada, ni repitiendo uno que ya se hizo.
    let antes = prueba.foto(None).await;
    for n in [20, creadas[0]] {
        let r = registrar(&casa, &bodega(n), registro("Bodega", &numero(n), PIN)).await;
        r.espera(REGISTROS_FRENADOS);
    }
    assert_eq!(prueba.foto(None).await, antes);
    // Tampoco se llega a mirar el número: aunque esté bloqueado, sale el del cupo.
    let vecino = desde(&app, VECINO);
    let mio = numero(creadas[0]);
    for _ in 0..5 {
        let r = ingresar(&vecino, &mio, PIN_COMUN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    let repetido = registro("Bodega", &mio, PIN);
    let r = registrar(&casa, &bodega(creadas[0]), repetido.clone()).await;
    r.espera(REGISTROS_FRENADOS);
    let r = registrar(&vecino, &bodega(creadas[0]), repetido).await;
    r.espera(DEMASIADOS_INTENTOS);
    let r = registrar(&casa, &bodega(20), registro("¡!", &numero(20), PIN)).await;
    assert_eq!(r.par(), NOMBRE_INVALIDO, "los 422 van antes que el 429");
    assert_eq!(prueba.cuentas().await, [10, 10, 10]);

    // Registrar no gasta los errores: caben los 30.
    let (errados, esperas) = barrer(&casa, 100..131).await;
    assert_eq!((errados, esperas.len()), (30, 1));
    let r = registrar(&vecino, &bodega(20), registro("Bodega", &numero(20), PIN)).await;
    r.token(201);

    prueba.pasan("23 hours 59 minutes").await;
    let r = registrar(&casa, &bodega(21), registro("Bodega", &numero(21), PIN)).await;
    assert!(r.espera(REGISTROS_FRENADOS) <= 60, "{}", r.texto);
    prueba.pasan("1 minute").await;
    let r = registrar(&casa, &bodega(21), registro("Bodega", &numero(21), PIN)).await;
    r.token(201);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_un_409_cuenta_como_error_y_no_como_registro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = desde(&prueba.servidor(CLAVE, false), CASA);
    prueba.cuenta(BODEGA, CELULAR).await;
    let choca = async || registrar(&app, &bodega(0), registro("Bodega", CELULAR, PIN)).await;

    // Más de diez: si contaran como registros, el undécimo sería otro mensaje.
    for _ in 0..12 {
        assert_eq!(choca().await.par(), CELULAR_REGISTRADO);
    }
    let r = registrar(&app, &bodega(1), registro("Bodega", &numero(1), PIN)).await;
    r.token(201);
    let (errados, esperas) = barrer(&app, 100..119).await;
    assert_eq!((errados, esperas.len()), (18, 1));

    // Con 30 errores ya no se averigua nada, tampoco registrando.
    let espera = choca().await.espera(CONEXION_FRENADA);
    assert!((3000..=3600).contains(&espera), "{espera}");
    let r = registrar(&app, &bodega(2), registro("Bodega", &numero(2), PIN)).await;
    r.espera(CONEXION_FRENADA);
    assert_eq!(prueba.cuentas().await, [2, 2, 1]);
}

// --- CA-9 ---

fn detras_de(prueba: &Prueba, proxy: &str) -> Router {
    prueba.servidor_con(servidor::Ajustes {
        proxy: Some(proxy.parse().unwrap()),
        ..ajustes(CLAVE, false)
    })
}

/// Un error contra un número, con las líneas de `X-Forwarded-For` que se indiquen.
async fn reenviado(app: &Router, n: usize, lineas: &[&str]) -> Respuesta {
    let mut pedido = Request::builder()
        .method("POST")
        .uri("/v1/sesiones")
        .header(header::CONTENT_TYPE, "application/json");
    for linea in lineas {
        pedido = pedido.header("X-Forwarded-For", *linea);
    }
    let cuerpo = Body::from(ingreso(&numero(n), PIN_COMUN).to_string());
    enviar(app, pedido.body(cuerpo).unwrap()).await
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_sin_proxy_la_cabecera_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let casa = desde(&app, CASA);
    for n in 0..30 {
        let r = reenviado(&casa, n, &[&format!("203.0.113.{n}")]).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    for linea in ["203.0.113.99", VECINO, "127.0.0.1", ""] {
        let r = reenviado(&casa, 30, &[linea]).await;
        r.espera(CONEXION_FRENADA);
    }
    // Ni sirve para dejar fuera a otro.
    let r = reenviado(&desde(&app, VECINO), 31, &[CASA]).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_con_proxy_vale_la_ultima_direccion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = detras_de(&prueba, PROXY);
    let proxy = desde(&app, PROXY);
    // Direcciones inventadas delante: la última la puso el proxy.
    for n in 0..30 {
        let r = reenviado(&proxy, n, &[&format!("203.0.113.{n}, {CASA}")]).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
    }
    for lineas in [
        vec!["203.0.113.99, 198.51.100.7"],
        vec!["198.51.100.7"],
        vec!["203.0.113.99,198.51.100.7"],
        vec!["203.0.113.99", "198.51.100.7"],
        vec!["203.0.113.98, 203.0.113.99", "192.0.2.50, 198.51.100.7"],
        vec!["no-es-direccion, 198.51.100.7"],
        vec!["::ffff:198.51.100.7"],
    ] {
        let r = reenviado(&proxy, 30, &lineas).await;
        assert_eq!(r.estado, 429, "{lineas:?}: {}", r.texto);
        r.espera(CONEXION_FRENADA);
    }
    // Quien llega sin pasar por el proxy es quien dice el socket.
    let r = reenviado(&desde(&app, CASA), 31, &[VECINO]).await;
    r.espera(CONEXION_FRENADA);
    let r = reenviado(&desde(&app, VECINO), 31, &[CASA]).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    // Los demás clientes del proxy, y el proxy cuando no dice por quién llama, siguen entrando.
    for (n, lineas) in [
        vec!["198.51.100.7, 198.51.100.8"],
        vec!["198.51.100.7", "198.51.100.8"],
        vec!["198.51.100.7, no-es-direccion"],
        vec!["198.51.100.7,"],
        vec![],
    ]
    .into_iter()
    .enumerate()
    {
        let r = reenviado(&proxy, 40 + n, &lineas).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{lineas:?}");
    }

    // Otros servidores con la misma base. El proxy es el mismo escrito como IPv4 o como IPv6…
    let como_ipv6 = format!("::ffff:{PROXY}");
    for (configurado, extremo) in [(PROXY, &*como_ipv6), (&como_ipv6, PROXY)] {
        let proxy = desde(&detras_de(&prueba, configurado), extremo);
        let r = reenviado(&proxy, 50, &[CASA]).await;
        assert_eq!(r.estado, 429, "{configurado}, {extremo}: {}", r.texto);
        r.espera(CONEXION_FRENADA);
    }
    // … pero no lo es su vecino de red: aquí se compara la dirección entera.
    let app = detras_de(&prueba, "2001:db8:0:9::1");
    let r = reenviado(&desde(&app, "2001:db8:0:9::1"), 51, &[CASA]).await;
    r.espera(CONEXION_FRENADA);
    let r = reenviado(&desde(&app, "2001:db8:0:9::2"), 51, &[CASA]).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

/// Si la cabecera falta o no sirve, la dirección es la del proxy: no se abre una cuenta por
/// cada texto inventado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_una_cabecera_que_no_sirve_cuenta_como_el_proxy(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = detras_de(&prueba, PROXY);
    let proxy = desde(&app, PROXY);
    for n in 0..30 {
        let r = match n % 3 {
            0 => reenviado(&proxy, n, &[]).await,
            1 => reenviado(&proxy, n, &[&format!("198.51.100.7, inventada-{n}")]).await,
            _ => reenviado(&proxy, n, &[&format!("198.51.100.{n}, ")]).await,
        };
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
    }
    for lineas in [vec![], vec!["otra"], vec![PROXY]] {
        let r = reenviado(&proxy, 30, &lineas).await;
        assert_eq!(r.estado, 429, "{lineas:?}: {}", r.texto);
        r.espera(CONEXION_FRENADA);
    }
    let r = reenviado(&proxy, 31, &[CASA]).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_una_ipv6_vale_por_sus_primeros_64_bits(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    for n in 0..30 {
        let app = desde(&app, &format!("2001:db8:0:7:{n:x}::{n:x}"));
        let r = ingresar(&app, &numero(n), PIN_COMUN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
    }
    for misma in ["2001:db8:0:7::", "2001:db8:0:7:ffff:ffff:ffff:ffff"] {
        let r = ingresar(&desde(&app, misma), &numero(30), PIN_COMUN).await;
        assert_eq!(r.estado, 429, "{misma}");
        r.espera(CONEXION_FRENADA);
    }
    for (n, otra) in ["2001:db8:0:8::1", "2001:db8:1:7::1"].iter().enumerate() {
        let r = ingresar(&desde(&app, otra), &numero(31 + n), PIN_COMUN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{otra}");
    }

    // Una IPv4 escrita como IPv6 es esa IPv4, no una red compartida por todas.
    for n in 0..30 {
        let forma = if n % 2 == 0 {
            CASA
        } else {
            "::ffff:198.51.100.7"
        };
        let r = ingresar(&desde(&app, forma), &numero(40 + n), PIN_COMUN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
    }
    for misma in [CASA, "::ffff:198.51.100.7"] {
        let r = ingresar(&desde(&app, misma), &numero(70), PIN_COMUN).await;
        r.espera(CONEXION_FRENADA);
    }
    let r = ingresar(&desde(&app, "::ffff:198.51.100.8"), &numero(71), PIN_COMUN).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

/// Con el programa de verdad: lee `PROXY_DE_CONFIANZA`, y no escribe a quién frenó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_programa_lee_su_proxy(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let clave = archivo_de_clave("ca09.clave", CLAVE);
    let arrancar = |nombre: &str, proxy: Option<&str>| {
        let mut extra = vec![("CLAVE_PIN_ARCHIVO", clave.as_str())];
        extra.extend(proxy.map(|proxy| ("PROXY_DE_CONFIANZA", proxy)));
        let (tienda, plataforma) = (prueba.url("mb_tienda"), prueba.url("mb_plataforma"));
        let mut programa = Programa::arrancar(nombre, &tienda, &plataforma, &extra);
        programa.esperar_que_escuche();
        programa
    };
    let errar = |programa: &Programa, n: usize, direccion: &str| {
        let linea = format!("X-Forwarded-For: 203.0.113.{n}, {direccion}\r\n");
        let cuerpo = Some(ingreso(&numero(n), PIN_COMUN));
        programa.pedir_con("POST", "/v1/sesiones", None, &linea, cuerpo)
    };

    let con_proxy = arrancar("ca09-proxy", Some("127.0.0.1"));
    for n in 0..30 {
        assert_eq!(errar(&con_proxy, n, CASA).par(), CREDENCIALES_INVALIDAS);
    }
    errar(&con_proxy, 30, CASA).espera(CONEXION_FRENADA);
    assert_eq!(errar(&con_proxy, 31, VECINO).par(), CREDENCIALES_INVALIDAS);

    // Sin la variable, todos llegan desde 127.0.0.1, digan lo que digan.
    let sin_proxy = arrancar("ca09-directo", None);
    for n in 40..70 {
        let r = errar(&sin_proxy, n, &format!("198.51.100.{n}"));
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
    }
    errar(&sin_proxy, 70, VECINO).espera(CONEXION_FRENADA);

    for programa in [con_proxy, sin_proxy] {
        let registro = programa.registro();
        for dato in [CASA, VECINO, "203.0.113", "127.0.0.1", "911100", PIN_COMUN] {
            assert!(!registro.contains(dato), "{dato}: {registro}");
        }
    }
}
