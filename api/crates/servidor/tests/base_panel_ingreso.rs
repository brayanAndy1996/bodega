//! Spec 020: entrar al panel (`contrato/valores.md`, «Entrar» y «La sesión»; CA-2 a CA-6 y lo suyo de
//! CA-14). Los códigos se calculan para el paso que toca, y el tiempo de los topes pasa moviendo las horas
//! guardadas: nada se espera.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use comun::panel::*;
use comun::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const QUINCE_MINUTOS: u64 = 15 * 60;
const UNA_HORA: u64 = 60 * 60;
const UN_DIA: u64 = 24 * UNA_HORA;

/// La espera de algo que acaba de empezar. El minuto de menos es para máquinas lentas.
#[track_caller]
fn recien(espera: u64, esperada: u64) {
    assert!(
        (esperada - 60..=esperada).contains(&espera),
        "espera de {espera} segundos y no de {esperada}"
    );
}

/// Códigos malos con la contraseña correcta, cada uno desde su conexión.
async fn codigos_malos(app: &Router, cuenta: &Cuenta, conexiones: std::ops::Range<usize>) {
    for n in conexiones {
        let r = cuenta
            .entra(&desde_otra(app, n), &cuenta.codigo_malo())
            .await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "código malo {n}");
    }
}

/// Envía todos a la vez, cada uno a su servidor.
async fn a_la_vez(pedidos: Vec<(Router, Value)>) -> Vec<Respuesta> {
    let mut juntos = JoinSet::new();
    for (app, cuerpo) in pedidos {
        juntos.spawn(async move { entrar_al_panel(&app, cuerpo).await });
    }
    juntos.join_all().await
}

// --- CA-2 ---

/// Con los tres datos bien: 201, con el token, el usuario y cuándo empezó la anterior. El token no se
/// guarda, y sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_los_tres_datos_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    // La de otro administrador no cuenta como su ingreso anterior.
    prueba.crea_al_administrador(OTRO).await;
    prueba.sesion_del_panel(OTRO, 7).await;

    let codigo = cuenta.codigo();
    let primera = cuenta.entra(&app, &codigo).await;
    let token = primera.token(201);
    let es_token = token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit());
    assert!(es_token, "no son 64 cifras");
    assert_eq!(
        primera.json(201),
        json!({ "token": token, "usuario": EJEMPLO, "anterior": null })
    );
    assert_eq!(ver_bodega(&app, &token, 1).await.par(), BODEGA_NO_EXISTE);
    // El código, seis cifras, tampoco. Ni la contraseña.
    let secretos = [&*token, &codigo, &cuenta.clave, CLAVE];
    let nada = Vec::<String>::new();
    assert_eq!(prueba.donde_estan(&secretos).await, nada);
    let foto = prueba.foto(None).await.join("\n");
    let huella: String = Sha256::digest(&token)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(foto.contains(&huella), "no está su huella");

    // La segunda dice cuándo empezó la primera, aunque ya se haya cerrado.
    let empezo = "SELECT floor(extract(epoch FROM creada_en) * 1000)::bigint::text
                    FROM sesiones_admin s JOIN administradores a ON a.id = s.administrador_id
                   WHERE a.usuario = 'ejemplo' ORDER BY s.creada_en";
    let empezo: i64 = prueba.filas(empezo).await[0].parse().unwrap();
    assert_eq!(salir_del_panel(&app, &token).await.par(), (204, ""));
    let segunda = cuenta
        .entra(&app, &cuenta.codigo_que_sigue())
        .await
        .json(201);
    assert_eq!(segunda["anterior"], empezo);
    assert_ne!(segunda["token"], token);
    assert_eq!(
        prueba.bitacora_del_panel().await[2..],
        [
            "ejemplo|ingreso|-|-|-|-",
            "ejemplo|salida|-|-|-|-",
            "ejemplo|ingreso|-|-|-|-",
        ]
    );
}

/// Solo el servidor limpia lo escrito (`valores.md`, «Un dato, dos programas», y el contrato): en la
/// contraseña no cuentan guiones, espacios ni mayúsculas; en el código, los espacios. Del usuario, lo
/// que pone solo el teclado del celular: la mayúscula del principio y el espacio del final.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_los_tres_datos_como_los_escribe_una_persona(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let sin_guiones = cuenta.clave.replace('-', "");
    for (caso, usuario, clave, espacios) in [
        ("sin guiones", EJEMPLO, sin_guiones.clone(), false),
        ("en mayúsculas", EJEMPLO, cuenta.clave.to_uppercase(), false),
        (
            "con espacios",
            EJEMPLO,
            cuenta.clave.replace('-', " "),
            false,
        ),
        (
            "con espacios de más",
            EJEMPLO,
            format!("  {} ", cuenta.clave),
            false,
        ),
        ("el código partido", EJEMPLO, cuenta.clave.clone(), true),
        (
            "el usuario con mayúscula",
            "Ejemplo",
            cuenta.clave.clone(),
            false,
        ),
        (
            "el usuario con un espacio",
            "ejemplo ",
            cuenta.clave.clone(),
            false,
        ),
    ] {
        prueba.codigos_sin_usar().await;
        let codigo = cuenta.codigo();
        let codigo = if espacios {
            format!(" {} {} ", &codigo[..3], &codigo[3..])
        } else {
            codigo
        };
        let r = entrar_al_panel(&app, ingreso_del_panel(usuario, &clave, &codigo)).await;
        assert_eq!(r.estado, 201, "{caso}: {}", r.texto);
        assert_eq!(r.json(201)["usuario"], EJEMPLO, "{caso}");
    }
}

/// Con cualquiera de los tres errado, el mismo 401. Nada cambia fuera de los topes, tampoco la bitácora:
/// si no, cualquiera la llenaría.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_cualquiera_errado_es_el_mismo_401(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let otra = prueba.crea_al_administrador(OTRO).await;
    let antes = prueba.foto_sin_intentos().await;
    let bueno = cuenta.codigo();
    let muy_viejo = codigo_a_las(&cuenta.semilla, ahora() - 600);
    let corta = &cuenta.clave[..22];
    let larga = format!("{}a", cuenta.clave);
    let de_ayuda = "a".repeat(5_000);
    let casos = [
        ("la contraseña", EJEMPLO, CLAVE_ERRADA, bueno.as_str()),
        ("la contraseña vacía", EJEMPLO, "", &bueno),
        ("la contraseña sin la última", EJEMPLO, corta, &bueno),
        ("la contraseña con una de más", EJEMPLO, &larga, &bueno),
        ("una contraseña enorme", EJEMPLO, &de_ayuda, &bueno),
        ("la contraseña de otro", EJEMPLO, &otra.clave, &bueno),
        ("un usuario que no hay", "nadie", &cuenta.clave, &bueno),
        ("el usuario de otro", OTRO, &cuenta.clave, &bueno),
        ("un usuario imposible", "'; --\u{0}", &cuenta.clave, &bueno),
        ("un usuario vacío", "", &cuenta.clave, &bueno),
        ("un usuario enorme", &de_ayuda, &cuenta.clave, &bueno),
        ("los tres", "nadie", CLAVE_ERRADA, "000000"),
        ("el código", EJEMPLO, &cuenta.clave, &cuenta.codigo_malo()),
        ("un código de antes", EJEMPLO, &cuenta.clave, &muy_viejo),
        ("el código de otro", EJEMPLO, &cuenta.clave, &otra.codigo()),
        (
            "un código sin una cifra",
            EJEMPLO,
            &cuenta.clave,
            &bueno[..5],
        ),
    ];
    for (n, (caso, usuario, clave, codigo)) in casos.into_iter().enumerate() {
        let cuerpo = ingreso_del_panel(usuario, clave, codigo);
        // Cada uno desde su conexión: aquí no se miran los topes.
        let r = entrar_al_panel(&desde_otra(&app, n), cuerpo).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "{caso}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    // Ninguno gastó el código bueno.
    cuenta.entra(&desde_otra(&app, 99), &bueno).await.token(201);
}

/// Sin alguno de los tres no se entiende el pedido: 400, y no cuenta como error.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_sin_codigo_es_400(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let entero = cuenta.ingreso(&cuenta.codigo());
    let antes = prueba.foto(None).await;
    for campo in ["codigo", "clave", "usuario"] {
        let mut sin = entero.clone();
        sin.as_object_mut().unwrap().remove(campo);
        let nulo = con(entero.clone(), campo, Value::Null);
        let numero = con(entero.clone(), campo, 480_216);
        for (caso, cuerpo) in [("sin", sin), ("nulo", nulo), ("número", numero)] {
            let r = entrar_al_panel(&app, cuerpo).await;
            assert_eq!(r.par(), PEDIDO_INVALIDO, "{campo}, {caso}");
        }
    }
    let de_mas = con(entero.clone(), "dispositivo", DISPOSITIVO);
    assert_eq!(entrar_al_panel(&app, de_mas).await.par(), PEDIDO_INVALIDO);
    assert_eq!(prueba.foto(None).await, antes);
    entrar_al_panel(&app, entero).await.token(201);
}

/// Sin ese usuario se hace el mismo trabajo: el tiempo no dice cuáles existen. Se compara en caliente y
/// alternando.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_02_el_tiempo_no_dice_si_el_usuario_existe(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    prueba.crea_al_administrador(EJEMPLO).await;
    let mut tiempos = [Vec::new(), Vec::new()];
    // El primer par solo calienta. Cada vuelta, desde otra conexión: no llega a ningún tope.
    for vuelta in 0..=20 {
        let app = desde_otra(&app, vuelta);
        for (cual, usuario) in [EJEMPLO, "nadie"].into_iter().enumerate() {
            let cuerpo = ingreso_del_panel(usuario, CLAVE_ERRADA, "000000");
            let inicio = Instant::now();
            let r = entrar_al_panel(&app, cuerpo).await;
            if vuelta > 0 {
                tiempos[cual].push(inicio.elapsed());
            }
            assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "{usuario}");
        }
    }
    let [existe, no_existe] = tiempos.map(mediana);
    assert!(
        existe <= no_existe * 2 && no_existe <= existe * 2,
        "existe: {existe:?}; no existe: {no_existe:?}"
    );
}

// --- CA-3 ---

/// Un código usado no sirve más, ni otro anterior a ese; el siguiente, sí. También en otro servidor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_codigo_sirve_una_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let (uno, dos) = (cuenta.codigo(), cuenta.codigo_que_sigue());
    cuenta.entra(&servidores[0], &uno).await.token(201);
    for app in &servidores {
        assert_eq!(cuenta.entra(app, &uno).await.par(), CREDENCIALES_DEL_PANEL);
    }
    cuenta.entra(&servidores[1], &dos).await.token(201);
    // El primero todavía está en hora, y ya hay uno mayor usado.
    for (app, codigo) in [(&servidores[0], &uno), (&servidores[1], &dos)] {
        assert_eq!(
            cuenta.entra(app, codigo).await.par(),
            CREDENCIALES_DEL_PANEL
        );
    }
    assert_eq!(prueba.sesiones_del_panel_abiertas().await, 2);
}

/// El mismo código cuatro veces a la vez, en dos servidores y desde cuatro conexiones: entra uno solo.
/// Tres rondas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_a_la_vez_con_el_mismo_codigo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    for ronda in 1..=3 {
        prueba.codigos_sin_usar().await;
        prueba.olvidar_intentos().await;
        let cuerpo = cuenta.ingreso(&cuenta.codigo());
        // Cuatro: con más, algún tope de códigos podría llenarse antes.
        let pedidos = (0..4)
            .map(|n| (desde_otra(&servidores[n % 2], n), cuerpo.clone()))
            .collect();
        let respuestas = a_la_vez(pedidos).await;
        assert_eq!(estados(&respuestas), [201, 401, 401, 401], "ronda {ronda}");
        for r in respuestas.iter().filter(|r| r.estado == 401) {
            assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
        }
        assert_eq!(prueba.sesiones_del_panel_abiertas().await, ronda);
        // Lo que se devuelve puede llegar después de la respuesta: que no quede para otra ronda. Tres
        // errores: uno en su conexión y uno en cada tope de códigos.
        prueba.quedan_contados(9).await;
    }
}

// --- CA-4 ---

/// «Errores por conexión»: 10 en 1 hora. El undécimo ya no entra, ni con los tres datos bien, y desde otra
/// conexión sí. No se mezclan con los errores del PIN.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_diez_errores_frenan_esa_conexion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    prueba.cuenta(BODEGA, CELULAR).await;
    let (mala, buena) = (desde_otra(&app, 1), desde_otra(&app, 2));
    // De todo: sin ese usuario, con otra contraseña y con otro código.
    for n in 0..10 {
        let cuerpo = match n {
            0..5 => ingreso_del_panel("nadie", CLAVE_ERRADA, "000000"),
            5..8 => ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000"),
            _ => cuenta.ingreso(&cuenta.codigo_malo()),
        };
        let r = entrar_al_panel(&mala, cuerpo).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "error {n}");
    }
    for _ in 0..3 {
        let r = cuenta.entra(&mala, &cuenta.codigo()).await;
        recien(r.espera(CONEXION_FRENADA_EN_EL_PANEL), UNA_HORA);
    }
    cuenta.entra(&buena, &cuenta.codigo()).await.token(201);
    // Desde esa misma, quien vende entra a su bodega.
    ingresar(&mala, CELULAR, PIN).await.token(201);

    prueba.pasan("59 minutes").await;
    let r = cuenta.entra(&mala, &cuenta.codigo_que_sigue()).await;
    assert!(r.espera(CONEXION_FRENADA_EN_EL_PANEL) <= 60, "{}", r.texto);
    prueba.pasan("1 minute").await;
    prueba.codigos_sin_usar().await;
    cuenta.entra(&mala, &cuenta.codigo()).await.token(201);
}

/// Al revés: 30 PIN errados frenan esa conexión para las bodegas, y no para el panel.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_los_errores_del_pin_no_frenan_el_panel(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = desde_otra(&prueba.servidor(CLAVE), 1);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    for n in 0..30 {
        let r = ingresar(&app, &format!("9000001{n:02}"), "480219").await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "error {n}");
    }
    ingresar(&app, "900000150", "480219")
        .await
        .espera(CONEXION_FRENADA);
    cuenta.entra(&app, &cuenta.codigo()).await.token(201);
}

/// Un acierto se devuelve, y los errores de antes siguen contando: con 9, entrar tres veces no alcanza a
/// frenar la conexión, y un error más, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_acierto_se_devuelve_y_no_borra_los_errores(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let mia = desde_otra(&app, 1);
    let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
    for _ in 0..9 {
        let r = entrar_al_panel(&mia, errado.clone()).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
    }
    // Y a un código del bloqueo.
    codigos_malos(&app, &cuenta, 10..14).await;
    for _ in 0..3 {
        prueba.codigos_sin_usar().await;
        cuenta.entra(&mia, &cuenta.codigo()).await.token(201);
        // 9 de esta conexión; de los 4 códigos, uno en su conexión y uno en cada tope de códigos.
        prueba.quedan_contados(9 + 4 * 3).await;
    }
    let r = entrar_al_panel(&mia, errado).await;
    assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
    cuenta
        .entra(&mia, &cuenta.codigo_que_sigue())
        .await
        .espera(CONEXION_FRENADA_EN_EL_PANEL);
    codigos_malos(&app, &cuenta, 14..15).await;
    let r = cuenta
        .entra(&desde_otra(&app, 20), &cuenta.codigo_que_sigue())
        .await;
    recien(r.espera(CODIGOS_BLOQUEADOS), QUINCE_MINUTOS);
}

/// «Códigos malos con la contraseña correcta»: 5 bloquean 15 minutos, y 10 en un día, 24 horas, vengan de
/// donde vengan. Cada bloqueo queda anotado una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cinco_codigos_malos_bloquean_al_administrador(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let otra = prueba.crea_al_administrador(OTRO).await;
    let mia = desde_otra(&app, 50);
    let bloqueos = async || {
        let filas = prueba.bitacora_del_panel().await;
        let suyos = filas.iter().filter(|f| f.contains("bloqueado"));
        suyos.cloned().collect::<Vec<_>>()
    };

    codigos_malos(&app, &cuenta, 0..5).await;
    assert_eq!(bloqueos().await, ["ejemplo|codigo_bloqueado|-|-|-|-"]);
    for _ in 0..3 {
        let r = cuenta.entra(&mia, &cuenta.codigo()).await;
        recien(r.espera(CODIGOS_BLOQUEADOS), QUINCE_MINUTOS);
    }
    // El aviso es solo para quien sabe la contraseña: a los demás se les responde igual que siempre.
    let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, &cuenta.codigo());
    let r = entrar_al_panel(&desde_otra(&app, 51), errado).await;
    assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
    // Es por administrador.
    otra.entra(&desde_otra(&app, 52), &otra.codigo())
        .await
        .token(201);

    // Faltando un minuto sigue; al cumplirse, entra.
    prueba.pasan("14 minutes").await;
    let r = cuenta.entra(&desde_otra(&app, 53), &cuenta.codigo()).await;
    assert!(r.espera(CODIGOS_BLOQUEADOS) <= 60, "{}", r.texto);
    prueba.pasan("1 minute").await;
    cuenta
        .entra(&desde_otra(&app, 54), &cuenta.codigo())
        .await
        .token(201);
    prueba.codigos_sin_usar().await;

    // Otros cinco: son diez en un día.
    codigos_malos(&app, &cuenta, 5..10).await;
    let r = cuenta.entra(&desde_otra(&app, 55), &cuenta.codigo()).await;
    recien(r.espera(CODIGOS_BLOQUEADOS), UN_DIA);
    assert_eq!(bloqueos().await, ["ejemplo|codigo_bloqueado|-|-|-|-"; 2]);
    prueba.pasan("23 hours 59 minutes").await;
    let r = cuenta.entra(&desde_otra(&app, 56), &cuenta.codigo()).await;
    assert!(r.espera(CODIGOS_BLOQUEADOS) <= 60, "{}", r.texto);
    prueba.pasan("1 minute").await;
    cuenta
        .entra(&desde_otra(&app, 57), &cuenta.codigo())
        .await
        .token(201);
}

/// Vacío, o que no son 6 cifras, también es un código malo: el mismo 401, y cuenta en la conexión y en los
/// códigos. Al sexto ya no se mira ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_codigo_que_no_son_seis_cifras_tambien_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let bueno = cuenta.codigo();
    let de_mas = format!("{bueno}0");
    for (n, codigo) in ["", "   ", &bueno[..5], &de_mas, "abcdef"]
        .into_iter()
        .enumerate()
    {
        let r = cuenta.entra(&desde_otra(&app, n), codigo).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "{codigo:?}");
        // Uno en su conexión y uno en cada tope de códigos.
        prueba.quedan_contados((n + 1) * 3).await;
    }
    let r = cuenta.entra(&desde_otra(&app, 50), &cuenta.codigo()).await;
    recien(r.espera(CODIGOS_BLOQUEADOS), QUINCE_MINUTOS);
    assert_eq!(
        prueba.bitacora_del_panel().await[1..],
        ["ejemplo|codigo_bloqueado|-|-|-|-"]
    );
}

/// Con los códigos bloqueados, el 429 no suma otro error a la conexión: tras doce, desde ella todavía caben
/// sus diez errores.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_429_de_los_codigos_no_cuenta_en_la_conexion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    codigos_malos(&app, &cuenta, 0..5).await;
    let mia = desde_otra(&app, 50);
    for n in 0..12 {
        // Con el código bueno o con uno malo: no se mira.
        let codigo = if n % 2 == 0 {
            cuenta.codigo()
        } else {
            cuenta.codigo_malo()
        };
        let r = cuenta.entra(&mia, &codigo).await;
        recien(r.espera(CODIGOS_BLOQUEADOS), QUINCE_MINUTOS);
    }
    prueba.quedan_contados(5 * 3).await;
    let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
    for n in 0..10 {
        let r = entrar_al_panel(&mia, errado.clone()).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "error {n}");
    }
    let r = entrar_al_panel(&mia, errado).await;
    recien(r.espera(CONEXION_FRENADA_EN_EL_PANEL), UNA_HORA);
}

/// Quien quedó afuera 24 horas corre la orden y vuelve a entrar: cambia la sal, y con ella los topes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_la_orden_empieza_los_topes_de_cero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    codigos_malos(&app, &cuenta, 0..5).await;
    prueba.pasan("15 minutes").await;
    codigos_malos(&app, &cuenta, 5..10).await;
    let afuera = desde_otra(&app, 50);
    let r = cuenta.entra(&afuera, &cuenta.codigo()).await;
    recien(r.espera(CODIGOS_BLOQUEADOS), UN_DIA);

    let nueva = prueba.crea_al_administrador(EJEMPLO).await;
    codigos_malos(&app, &nueva, 20..24).await;
    nueva.entra(&afuera, &nueva.codigo()).await.token(201);
}

/// Veinte códigos a la vez con la contraseña correcta, desde veinte conexiones y en siete servidores: se
/// miran 5.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_veinte_codigos_a_la_vez_se_miran_cinco(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    // Siete: ninguno recibe más ingresos que los tres que puede calcular a la vez, y nadie agota sus
    // 5 segundos de espera en una máquina lenta.
    let servidores: Vec<Router> = (0..7).map(|_| prueba.servidor(CLAVE)).collect();
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let pedidos = otros_malos(&cuenta.semilla, ahora(), 20)
        .into_iter()
        .enumerate()
        .map(|(n, codigo)| (desde_otra(&servidores[n % 7], n), cuenta.ingreso(&codigo)))
        .collect();
    let respuestas = a_la_vez(pedidos).await;
    let mut mirados = 0;
    for r in &respuestas {
        if r.estado == 401 {
            assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
            mirados += 1;
        } else {
            recien(r.espera(CODIGOS_BLOQUEADOS), QUINCE_MINUTOS);
        }
    }
    assert_eq!(mirados, 5);
    let bloqueos = prueba.bitacora_del_panel().await;
    assert_eq!(
        bloqueos[1..],
        ["ejemplo|codigo_bloqueado|-|-|-|-"],
        "un solo bloqueo"
    );
}

/// Espera a que el pedido se detenga en la base. Antes calcula la contraseña, y eso tarda lo que tarde la
/// máquina: [`esperan`] da un segundo, y aquí no alcanza. `false` si terminó sin detenerse.
async fn se_detiene<T>(prueba: &Prueba, pedido: &tokio::task::JoinHandle<T>) -> bool {
    let detenidos = "SELECT count(*)::text FROM pg_stat_activity
                      WHERE datname = current_database() AND usename = 'mb_plataforma'
                        AND wait_event_type = 'Lock'";
    let inicio = Instant::now();
    while !pedido.is_finished() && inicio.elapsed() < Duration::from_secs(30) {
        if prueba.filas(detenidos).await != ["0"] {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(3)).await;
    }
    false
}

/// Cortar la conexión no ahorra un intento: el que ya estaba en la base queda contado, en la conexión y en
/// los códigos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cortar_no_ahorra_un_intento(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let enviar_y_cortar = async |app: Router, cuerpo: Value, candado: &str| {
        let mut fuera = desde_fuera(&prueba).await;
        sqlx::raw_sql(sqlx::AssertSqlSafe(candado.to_owned()))
            .execute(&mut *fuera)
            .await
            .unwrap();
        let pedido = [tokio::spawn(
            async move { entrar_al_panel(&app, cuerpo).await },
        )];
        let llego = se_detiene(&prueba, &pedido[0]).await;
        pedido[0].abort();
        fuera.rollback().await.unwrap();
        assert!(llego, "no llegó a contar el intento");
        let [pedido] = pedido;
        assert!(pedido.await.is_err_and(|e| e.is_cancelled()));
    };

    // Al contar el de la conexión, que es lo primero.
    let toda = "LOCK TABLE intentos_ingreso IN SHARE ROW EXCLUSIVE MODE";
    let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
    enviar_y_cortar(desde_otra(&app, 1), errado, toda).await;
    prueba.quedan_contados(1).await;

    // Al contar el código. Las filas de sus topes ya existen, y son las únicas tomadas.
    codigos_malos(&app, &cuenta, 2..3).await;
    prueba.quedan_contados(1 + 3).await;
    let filas = "SELECT clave FROM intentos_ingreso FOR UPDATE";
    let malo = cuenta.ingreso(&cuenta.codigo_malo());
    enviar_y_cortar(desde_otra(&app, 3), malo, filas).await;
    prueba.quedan_contados(1 + 3 + 3).await;
}

/// Tras 1 000 contraseñas erradas desde 100 conexiones, el administrador entra desde la suya. Nada quedó
/// anotado: una contraseña errada no llena la bitácora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_04_mil_contrasenas_erradas_no_lo_dejan_afuera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let mut atacantes = JoinSet::new();
    // De a diez conexiones: así ninguna agota los 5 segundos de espera en una máquina lenta.
    for tanda in 0..10 {
        for n in 0..10 {
            let app = desde_otra(&app, tanda * 10 + n);
            atacantes.spawn(async move {
                for _ in 0..10 {
                    let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
                    let r = entrar_al_panel(&app, errado).await;
                    assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
                }
                let otro = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
                let r = entrar_al_panel(&app, otro).await;
                r.espera(CONEXION_FRENADA_EN_EL_PANEL);
            });
        }
        while let Some(termino) = atacantes.join_next().await {
            termino.unwrap();
        }
    }
    cuenta
        .entra(&desde_otra(&app, 150), &cuenta.codigo())
        .await
        .token(201);
    prueba.quedan_contados(1_000).await;
    assert_eq!(
        prueba.bitacora_del_panel().await,
        [
            "ejemplo|administrador_creado|-|-|-|-",
            "ejemplo|ingreso|-|-|-|-"
        ]
    );
}

// --- CA-5 ---

/// 30 minutos sin pedir nada, u 8 horas desde que empezó, aunque se use: 401. Cada pedido vuelve a empezar
/// los 30 minutos, y no las 8 horas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cuanto_dura_la_sesion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let token = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    for (usada, creada, sirve) in [
        ("0 minutes", "0 minutes", true),
        ("29 minutes 30 seconds", "29 minutes 30 seconds", true),
        ("30 minutes", "30 minutes", false),
        ("30 minutes", "7 hours", false),
        ("0 minutes", "7 hours 59 minutes 30 seconds", true),
        ("0 minutes", "8 hours", false),
        ("0 minutes", "3 days", false),
    ] {
        let caso = format!("sin usar {usada}, abierta hace {creada}");
        let cambio = format!(
            "usada_en = now() - interval '{usada}', creada_en = now() - interval '{creada}'"
        );
        prueba.sesion_con(&token, &cambio).await;
        let r = ver_bodega(&app, &token, 1).await;
        if !sirve {
            assert_eq!(r.par(), SIN_SESION_DEL_PANEL, "{caso}");
            // Pedir otra vez no la revive.
            let r = ver_bodega(&app, &token, 1).await;
            assert_eq!(r.par(), SIN_SESION_DEL_PANEL, "{caso}, otra vez");
            continue;
        }
        assert_eq!(r.estado, 200, "{caso}: {}", r.texto);
        // Quedó usada ahora: otros 29 minutos después todavía sirve.
        let cambio = "usada_en = usada_en - interval '29 minutes'";
        prueba.sesion_con(&token, cambio).await;
        let r = ver_bodega(&app, &token, 1).await;
        assert_eq!(r.estado, 200, "{caso}, 29 minutos después: {}", r.texto);
    }
}

/// «Salir» cierra solo la suya, y se anota una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_salir_cierra_solo_la_suya(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let una = prueba.con_administrador().await;
    let otra = prueba.sesion_del_panel(EJEMPLO, 2).await;
    assert_eq!(salir_del_panel(&app, &una).await.par(), (204, ""));
    for _ in 0..2 {
        assert_eq!(
            salir_del_panel(&app, &una).await.par(),
            SIN_SESION_DEL_PANEL
        );
        assert_eq!(ver_bodega(&app, &una, 1).await.par(), SIN_SESION_DEL_PANEL);
    }
    assert_eq!(ver_bodega(&app, &otra, 1).await.par(), BODEGA_NO_EXISTE);
    assert_eq!(prueba.sesiones_del_panel_abiertas().await, 1);
    assert_eq!(
        prueba.bitacora_del_panel().await,
        ["ejemplo|salida|-|-|-|-"]
    );
}

/// Una cerrada, o vencida, mientras esperaba su turno no cambia nada: se mira otra vez al tomarlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cerrada_mientras_esperaba_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let primera = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    prueba.sembrar(&inventada(2)).await;
    // Una activación ya hecha en la segunda, para tener qué deshacer.
    activar_un_mes(&app, &primera, (2, 9), "negocio")
        .await
        .json(200);
    let sola =
        "SELECT id FROM bodegas WHERE id = '0b0de6a0-0000-4000-8000-000000000001' FOR UPDATE";
    let sigue = ver_bodega(&app, &primera, 2).await.json(200)["si_activas"][0].clone();
    let sigue = datos_de_activacion("basico", 1, 3_000, sigue.as_str().unwrap());

    for (n, como) in (10..).zip([
        "cerrada_en = now()",
        "usada_en = now() - interval '30 minutes'",
        "creada_en = now() - interval '8 hours'",
    ]) {
        for (metodo, ruta, cuerpo) in [
            ("PUT", ruta_activacion(2, n), Some(sigue.clone())),
            ("DELETE", ruta_activacion(2, 9), None),
            ("GET", ruta_bodega(2), None),
        ] {
            let caso = format!("{metodo}, {como}");
            let segunda = prueba.sesion_del_panel(EJEMPLO, n * 10 + 1).await;
            prueba.sin_mirar(&segunda).await;
            // El primer pedido ocupa el turno del administrador, detenido en la base.
            let mut candado = desde_fuera(&prueba).await;
            sqlx::raw_sql(sola).execute(&mut *candado).await.unwrap();
            let ocupa = {
                let (app, token) = (app.clone(), primera.clone());
                let ruta = ruta_activacion(1, n);
                // Un día que no será: al soltarlo no cambia nada.
                let datos = datos_de_activacion("negocio", 1, 0, "2020-01-01");
                [tokio::spawn(async move {
                    pedir(&app, "PUT", &ruta, Some(&token), Some(datos)).await
                })]
            };
            assert!(esperan(&prueba, "mb_plataforma", 1, &ocupa).await, "{caso}");
            let espera = {
                let (app, token) = (app.clone(), segunda.clone());
                tokio::spawn(async move { pedir(&app, metodo, &ruta, Some(&token), cuerpo).await })
            };
            prueba.la_miraron(&segunda).await;
            let antes = (prueba.libro_de_pagos().await, prueba.suscripcion(2).await);
            assert!(!espera.is_finished(), "{caso}: no esperó su turno");
            prueba.sesion_con(&segunda, como).await;
            candado.rollback().await.unwrap();

            let r = espera.await.unwrap();
            assert_eq!(r.par(), SIN_SESION_DEL_PANEL, "{caso}");
            let [ocupa] = ocupa;
            assert_eq!(ocupa.await.unwrap().par(), BODEGA_CAMBIADA, "{caso}");
            let despues = (prueba.libro_de_pagos().await, prueba.suscripcion(2).await);
            assert_eq!(despues, antes, "{caso}");
            prueba
                .sql(&format!(
                    "DELETE FROM sesiones_admin WHERE huella = sha256('{segunda}')"
                ))
                .await;
        }
    }
}

// --- CA-6 ---

/// Un pedido que se entiende para esa operación, con identificadores que existen.
fn pedido_de(contrato: &Value, ruta: &str, operacion: &Value) -> (String, Option<Value>) {
    let camino: Vec<&str> = ruta
        .split('/')
        .map(|parte| {
            if parte.starts_with('{') {
                BODEGA
            } else {
                parte
            }
        })
        .collect();
    let esquema = &operacion["requestBody"]["content"]["application/json"]["schema"];
    let cuerpo = (!esquema.is_null()).then(|| ejemplo(contrato, esquema, BODEGA));
    (camino.join("/"), cuerpo)
}

/// En cada ruta del panel, el token de un dueño, de un vendedor, uno cerrado, uno inventado o ninguno: 401
/// con el texto del panel. Recorre el contrato: una ruta nueva entra sola.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_en_el_panel_solo_sirve_el_del_panel(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, "900000002").await;
    let abierta = prueba.con_administrador().await;
    let salio = prueba.sesion_del_panel(EJEMPLO, 2).await;
    let vencio = prueba.sesion_del_panel(EJEMPLO, 3).await;
    prueba.sesion_con(&salio, "cerrada_en = now()").await;
    prueba
        .sesion_con(&vencio, "usada_en = now() - interval '30 minutes'")
        .await;
    let huella: String = Sha256::digest(&abierta)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let cerrada = prueba.sesion(CELULAR, DISPOSITIVO, 3).await;
    prueba.cerrar_token(&cerrada, "cerrado_por_el_dueno").await;
    let casos = [
        ("ninguno", None),
        (
            "de un dueño",
            Some(prueba.sesion(CELULAR, DISPOSITIVO, 1).await),
        ),
        (
            "de un vendedor",
            Some(prueba.sesion("900000002", DISPOSITIVO, 2).await),
        ),
        ("de una bodega, cerrado", Some(cerrada)),
        ("del panel, salió", Some(salio)),
        ("del panel, venció", Some(vencio)),
        ("inventado", Some("f".repeat(64))),
        ("la huella guardada", Some(huella)),
        ("en mayúsculas", Some(abierta.to_uppercase())),
        ("cortado", Some(abierta[1..].to_owned())),
        ("vacío", Some(String::new())),
    ];
    let antes = prueba.foto(None).await;
    let contrato = contrato();
    let mut rutas = 0;
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        if !ruta.starts_with(DEL_PANEL) || operacion["security"].is_null() {
            continue;
        }
        rutas += 1;
        let (camino, cuerpo) = pedido_de(&contrato, &ruta, operacion);
        for (caso, token) in &casos {
            let r = pedir(&app, &metodo, &camino, token.as_deref(), cuerpo.clone()).await;
            assert_eq!(r.par(), SIN_SESION_DEL_PANEL, "{metodo} {ruta}, {caso}");
        }
    }
    assert_eq!(rutas, 7);
    assert_eq!(prueba.foto(None).await, antes);
    assert_eq!(ver_bodega(&app, &abierta, 1).await.par(), BODEGA_NO_EXISTE);
}

/// El del panel, en todas las demás rutas que piden sesión, también al vender: 401 con el texto de la app.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_el_del_panel_no_sirve_en_las_demas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    prueba.cuenta(BODEGA, CELULAR).await;
    let token = prueba.con_administrador().await;
    // Sirve: lo que sigue no es porque no exista.
    assert_eq!(ver_bodega(&app, &token, 1).await.par(), BODEGA_NO_EXISTE);
    let antes = prueba.foto(None).await;
    let contrato = contrato();
    let mut rutas = 0;
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        if ruta.starts_with(DEL_PANEL) || operacion["security"].is_null() {
            continue;
        }
        rutas += 1;
        let (camino, cuerpo) = pedido_de(&contrato, &ruta, operacion);
        let r = pedir(&app, &metodo, &camino, Some(&token), cuerpo).await;
        assert_eq!(r.par(), SESION_CERRADA, "{metodo} {ruta}");
    }
    assert!(rutas >= 30, "{rutas}");
    assert_eq!(prueba.foto(None).await, antes);
    // Tampoco prueba que un celular ya entró.
    let r = ingresar_con_pase(&app, CELULAR, "480219", &token).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

/// Primero que se entienda: un pedido mal escrito da 400 aunque no traiga sesión, y con ella también.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_lo_que_no_se_entiende_va_antes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let abierta = prueba.con_administrador().await;
    prueba.sembrar(&inventada(1)).await;
    let bien = datos_de_activacion("negocio", 1, 3_000, "2027-02-06");
    let quita = |campo: &str| {
        let mut cuerpo = bien.clone();
        cuerpo.as_object_mut().unwrap().remove(campo);
        cuerpo
    };
    let (una, activa) = (ruta_bodega(1), ruta_activacion(1, 1));
    let mal_escrita = activa.replace("ac71a000", "no-es-uuid");
    let mut casos = vec![
        ("GET", format!("{DEL_PANEL}bodegas/uno"), None),
        ("PUT", mal_escrita.clone(), Some(bien.clone())),
        ("DELETE", mal_escrita, None),
        (
            "PUT",
            activa.clone(),
            Some(con(bien.clone(), "plan", "gratis")),
        ),
        ("PUT", activa.clone(), Some(con(bien.clone(), "meses", "1"))),
        ("PUT", activa.clone(), Some(con(bien.clone(), "meses", 1.5))),
        (
            "PUT",
            activa.clone(),
            Some(con(bien.clone(), "monto", 30.5)),
        ),
        (
            "PUT",
            activa.clone(),
            Some(con(bien.clone(), "nota", "algo")),
        ),
        ("POST", BUSCAR.to_owned(), Some(json!({}))),
        (
            "POST",
            BUSCAR.to_owned(),
            Some(json!({ "filtro": "vencidas" })),
        ),
        (
            "POST",
            BUSCAR.to_owned(),
            Some(json!({ "filtro": "todas", "bodega_id": BODEGA })),
        ),
    ];
    for campo in ["plan", "meses", "monto", "ultimo_dia"] {
        casos.push(("PUT", activa.clone(), Some(quita(campo))));
    }
    let antes = prueba.libro_de_pagos().await;
    for token in [None, Some(abierta.as_str())] {
        for (metodo, ruta, cuerpo) in &casos {
            let r = pedir(&app, metodo, ruta, token, cuerpo.clone()).await;
            assert_eq!(r.par(), PEDIDO_INVALIDO, "{metodo} {ruta} {cuerpo:?}");
        }
        // Lo que solo se nota al leerlo: con sesión, da lo mismo en qué paso se mira.
        if token.is_some() {
            for dia in [
                "",
                "2027-2-6",
                "06/02/2027",
                "2027-02-06T00:00",
                "2027-02-30",
                "hoy",
            ] {
                let cuerpo = con(bien.clone(), "ultimo_dia", dia);
                let r = pedir(&app, "PUT", &activa, token, Some(cuerpo)).await;
                assert_eq!(r.par(), PEDIDO_INVALIDO, "{dia:?}");
            }
        }
    }
    assert_eq!(prueba.libro_de_pagos().await, antes);
    assert_eq!(
        pedir(&app, "GET", &una, Some(&abierta), None).await.estado,
        200
    );
}

/// Si la base no contesta: 503, y no un 401 que haría creer que se venció.
#[tokio::test]
async fn ca_06_sin_base_es_503() {
    let app = sin_base();
    let inicio = Instant::now();
    let r = entrar_al_panel(&app, ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000")).await;
    assert_eq!(r.par(), NO_DISPONIBLE);
    let r = ver_bodega(&app, &"a".repeat(64), 1).await;
    assert_eq!(r.par(), NO_DISPONIBLE);
    // Dos plazos de la base, y margen.
    assert!(
        inicio.elapsed() < Duration::from_secs(9),
        "{:?}",
        inicio.elapsed()
    );
}

/// Si la base falla después de contar el intento, se responde enseguida: devolverlo sigue solo, y puede
/// tardar lo que la base. Aquí falla cada vez que se prueba, con un segundo entre una y otra; esperarla
/// serían 2.5 segundos más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_si_la_base_falla_no_se_queda_esperando(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    // En caliente: la conexión con la base ya está abierta.
    let r = entrar_al_panel(&app, ingreso_del_panel("nadie", CLAVE_ERRADA, "000000")).await;
    assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
    prueba
        .sql("REVOKE SELECT ON administradores FROM mb_plataforma")
        .await;
    // Contar el primero de una conexión agrega su fila, y sale bien; devolverlo la cambia, y falla.
    romper_cambios(&prueba, "intentos_ingreso").await;
    let mut tardaron = Vec::new();
    for n in 1..=3 {
        let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
        let inicio = Instant::now();
        let r = entrar_al_panel(&desde_otra(&app, n), errado).await;
        tardaron.push(inicio.elapsed());
        assert_eq!(r.par(), NO_DISPONIBLE);
    }
    // Quedaron contados: se llegó hasta ahí, y devolverlos falló.
    prueba.quedan_contados(1 + 3).await;
    let mejor = tardaron.iter().min().unwrap();
    assert!(*mejor < Duration::from_secs(2), "{tardaron:?}");
}
