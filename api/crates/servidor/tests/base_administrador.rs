//! Spec 020, CA-1: la orden que crea o renueva al administrador (`valores.md`, «La cuenta del
//! administrador»), con una terminal simulada, cortada en cada paso y también con el programa de verdad. Y
//! lo suyo de CA-16: la contraseña y la clave de los códigos se ven una vez, y en ningún otro lado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;

use argon2::password_hash::PasswordVerifier;
use argon2::password_hash::phc::PasswordHash;
use argon2::{Algorithm, Argon2, Params, Version};
use comun::panel::*;
use comun::*;
use servidor::NoSeGuardo;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// 2026-12-28, a las 10:00:07 de Lima.
const HORA: u64 = 1_798_470_007;

/// El texto sin saltos de línea ni espacios de más: dónde corta la terminal no importa.
fn seguido(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lo que la orden muestra antes de pedir el código, copiado de `valores.md`.
fn hoja(usuario: &str, clave: &str, llave: &str) -> String {
    format!(
        "Usuario: {usuario} Contraseña: {clave} Clave para tu app de códigos (tipo: basada en la hora): \
         {llave} Guarda la contraseña donde solo tú la veas. No se vuelve a mostrar. Agrega la clave en tu \
         app y escribe el código de 6 números que ves:"
    )
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Los administradores: `usuario|id|último paso|clave cifrada|sal`.
async fn guardados(prueba: &Prueba) -> Vec<Vec<String>> {
    let filas = prueba
        .filas(
            "SELECT concat_ws('|', usuario, id, ultimo_paso, clave_hash, encode(sal, 'hex'))
               FROM administradores ORDER BY usuario",
        )
        .await;
    let partes = |fila: &String| fila.split('|').map(str::to_owned).collect();
    filas.iter().map(partes).collect()
}

/// Que en la base no esté nada de lo que la orden mostró, escrito de ninguna forma.
async fn no_esta_en_la_base(prueba: &Prueba, clave: &str, semilla: &[u8; 20], llave: &str) {
    let foto = prueba.foto(None).await.join("\n");
    let sin_guiones = clave.replace('-', "");
    for secreto in [
        clave,
        &sin_guiones,
        &hexadecimal(clave.as_bytes()),
        &hexadecimal(sin_guiones.as_bytes()),
        llave,
        &llave.replace(' ', ""),
        &hexadecimal(semilla),
        CLAVE,
    ] {
        assert!(!foto.contains(secreto), "un secreto quedó en la base");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_con_el_codigo_correcto_crea_al_administrador(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let corrida = prueba.orden(EJEMPLO, &[Tecla::Codigo(0)], HORA).await;
    assert_eq!(corrida.resultado, Ok(()));
    assert_eq!(corrida.leidas, 1);

    // Muestra eso y nada más.
    let texto = corrida.pantalla.texto();
    let (clave, llave) = (clave_en(&texto), llave_en(&texto));
    let esperado = format!("{} {LISTO}", hoja(EJEMPLO, &clave, &llave));
    assert_eq!(seguido(&texto), esperado);
    // La contraseña: 20 signos de los 32 que no se confunden. La clave: 8 grupos de 4.
    let grupos =
        |texto: &str, con: char| -> Vec<usize> { texto.split(con).map(str::len).collect() };
    assert_eq!(grupos(&clave, '-'), [5; 4]);
    let signos = "abcdefghijkmnpqrstuvwxyz23456789-";
    assert!(clave.chars().all(|c| signos.contains(c)));
    assert_eq!(grupos(&llave, ' '), [4; 8]);

    // Queda la cuenta, con el paso del código que probó: ese ya no sirve para entrar.
    let filas = guardados(&prueba).await;
    assert_eq!(filas.len(), 1);
    let [usuario, _, paso, hash, sal] = &filas[0][..] else {
        panic!("faltan columnas");
    };
    assert_eq!(usuario, EJEMPLO);
    // 1 798 470 007 / 30.
    assert_eq!(paso, "59949000");
    assert_eq!(
        prueba.bitacora_del_panel().await,
        ["ejemplo|administrador_creado|-|-|-|-"]
    );
    assert_eq!(prueba.sesiones_del_panel_abiertas().await, 0);

    // Se guarda como un PIN: Argon2id, con la clave del servidor.
    let resto = hash.strip_prefix("$argon2id$v=19$m=19456,t=2,p=1$");
    assert!(resto.is_some(), "otros parámetros");
    let parametros = || Params::new(19456, 2, 1, None).unwrap();
    let (tipo, version) = (Algorithm::Argon2id, Version::V0x13);
    let con_clave = Argon2::new_with_secret(CLAVE.as_bytes(), tipo, version, parametros()).unwrap();
    let sin_clave = Argon2::new(tipo, version, parametros());
    let hash = PasswordHash::new(hash).unwrap();
    // Con guiones o sin ellos: cómo la cifra no lo dice la spec.
    let formas = [clave.clone(), clave.replace('-', "")];
    let abre = |argon2: &Argon2<'_>| {
        formas
            .iter()
            .any(|clave| argon2.verify_password(clave.as_bytes(), &hash).is_ok())
    };
    assert!(abre(&con_clave));
    assert!(!abre(&sin_clave));

    // La clave de los códigos no se guarda: sale de la del servidor y de la sal.
    let sal: Vec<u8> = (0..16)
        .map(|n| u8::from_str_radix(&sal[2 * n..2 * n + 2], 16).unwrap())
        .collect();
    let huella = Sha256::new()
        .chain_update(CLAVE)
        .chain_update("|totp|")
        .chain_update(sal)
        .finalize();
    let semilla = corrida.pantalla.semilla();
    assert_eq!(semilla, huella[..20]);
    no_esta_en_la_base(&prueba, &clave, &semilla, &llave).await;
}

/// Todo sale al azar: dos veces la orden, dos contraseñas y dos claves.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cada_vez_es_otra_contrasena(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let mut vistas = Vec::new();
    for usuario in ["ejemplo", "ejemplo2", "abc", "a2345678901234567890", "123"] {
        let corrida = prueba.orden(usuario, &[Tecla::Codigo(0)], HORA).await;
        assert_eq!(corrida.resultado, Ok(()), "{usuario}");
        vistas.push(corrida.pantalla.clave());
        vistas.push(llave_en(&corrida.pantalla.texto()));
    }
    vistas.sort();
    vistas.dedup();
    assert_eq!(vistas.len(), 10, "una se repitió");
    assert_eq!(guardados(&prueba).await.len(), 5);
}

/// Los 32 signos salen por igual: en 200 contraseñas son 4 000 signos, 125 de cada uno. Con la mitad o el
/// doble habría un error en cómo se eligen; por azar no pasa ni 1 vez en 100 millones. Nadie escribe el
/// código, así que no se guarda ninguna ni se gasta un cálculo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_los_32_signos_salen_por_igual(_: PgPoolOptions, conexion: PgConnectOptions) {
    const SIGNOS: &str = "abcdefghijkmnpqrstuvwxyz23456789";
    let prueba = Prueba::nueva(conexion);
    let mut veces: BTreeMap<char, usize> = SIGNOS.chars().map(|signo| (signo, 0)).collect();
    assert_eq!(veces.len(), 32);
    for _ in 0..200 {
        let corrida = prueba.orden("ejemplo", &[], HORA).await;
        assert_eq!(corrida.resultado, Err(NoSeGuardo::SinCodigo));
        let clave = corrida.pantalla.clave().replace('-', "");
        assert_eq!(clave.len(), 20, "no son 20 signos");
        for signo in clave.chars() {
            let van = veces.get_mut(&signo);
            *van.unwrap_or_else(|| panic!("{signo:?} no es de los 32")) += 1;
        }
    }
    assert!(
        veces.values().all(|van| (62..=250).contains(van)),
        "no salen por igual: {veces:?}"
    );
}

/// El reloj del celular puede ir corrido un paso; dos, no. Tras uno o dos errores todavía se puede.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cuales_codigos_acepta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    for (n, (teclas, entra)) in [
        (vec![Tecla::Codigo(-1)], Some(-1)),
        (vec![Tecla::Codigo(1)], Some(1)),
        (vec![Tecla::Codigo(-2)], None),
        (vec![Tecla::Codigo(2)], None),
        (vec![Tecla::Malo, Tecla::Codigo(0)], Some(0)),
        (
            vec![Tecla::Malo, Tecla::Codigo(-2), Tecla::Codigo(0)],
            Some(0),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let usuario = format!("ejemplo{n}");
        let antes = prueba.foto(None).await;
        let corrida = prueba.orden(&usuario, &teclas, HORA).await;
        let caso = format!("{teclas:?}");
        let Some(corrido) = entra else {
            assert_eq!(corrida.resultado, Err(NoSeGuardo::SinCodigo), "{caso}");
            assert_eq!(prueba.foto(None).await, antes, "{caso}");
            continue;
        };
        assert_eq!(corrida.resultado, Ok(()), "{caso}");
        assert!(
            corrida.pantalla.texto().trim_end().ends_with(LISTO),
            "{caso}"
        );
        // Se guarda el paso del código, no el de la hora.
        let filas = guardados(&prueba).await;
        let suya = filas.iter().find(|fila| fila[0] == usuario).unwrap();
        assert_eq!(suya[2], (59_949_000 + corrido).to_string(), "{caso}");
    }
}

/// Tres códigos malos, o nadie que escriba: no se guarda nada, se dice, y no se lee un cuarto. Tampoco si
/// ya existía: sigue con lo de antes, y sus sesiones, abiertas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_sin_un_codigo_correcto_la_base_no_cambia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    use Tecla::{Codigo, Falla, Malo};
    let prueba = Prueba::nueva(conexion);
    prueba.crea_al_administrador(EJEMPLO).await;
    prueba.sesion_del_panel(EJEMPLO, 1).await;
    let antes = prueba.foto(None).await;
    for usuario in [EJEMPLO, OTRO] {
        for (teclas, lee) in [
            (&[][..], 0),
            (&[Malo], 1),
            (&[Malo, Malo], 2),
            (&[Malo, Malo, Malo], 3),
            // El cuarto es el bueno, y ya es tarde.
            (&[Malo, Malo, Malo, Codigo(0)], 3),
            (&[Codigo(5), Codigo(-5), Malo, Codigo(0)], 3),
        ] {
            let caso = format!("{usuario}, {teclas:?}");
            let corrida = prueba.orden(usuario, teclas, HORA).await;
            assert_eq!(corrida.resultado, Err(NoSeGuardo::SinCodigo), "{caso}");
            assert_eq!(corrida.leidas, lee, "{caso}");
            let texto = corrida.pantalla.texto();
            assert!(texto.trim_end().ends_with(NO_SE_GUARDO), "{caso}");
            assert!(!texto.contains(LISTO), "{caso}");
            assert_eq!(prueba.foto(None).await, antes, "{caso}");
        }
        // La terminal falla al leer: sin código, o como falla. No se guarda nada.
        for teclas in [&[Falla][..], &[Malo, Falla]] {
            let corrida = prueba.orden(usuario, teclas, HORA).await;
            assert!(corrida.resultado.is_err(), "{usuario}, {teclas:?}");
            assert_eq!(prueba.foto(None).await, antes, "{usuario}, {teclas:?}");
        }
    }
}

/// La terminal se cierra en cualquier momento, también al renovar. Hasta que lee el código correcto la
/// base no cambia; después, está todo o nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cortada_en_cada_paso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.crea_al_administrador(EJEMPLO).await;
    let mut sesion = 0;
    for usuario in [EJEMPLO, OTRO] {
        let mut veces = 0;
        loop {
            // Lo que cambia una corrida que terminó bien: la cuenta, su fila y sus sesiones.
            sesion += 1;
            prueba.sesion_del_panel(EJEMPLO, sesion).await;
            let antes = prueba.foto(None).await;
            let anotadas = prueba.bitacora_del_panel().await.len();
            let orden = Orden {
                usuario,
                clave: CLAVE,
                base: prueba.base_de_la_orden(),
                teclas: &[Tecla::Malo, Tecla::Codigo(0)],
                hora: HORA,
                escribe: Some(veces),
            };
            let corrida = orden.correr().await;
            let termino = corrida.pantalla.texto().contains(LISTO);
            if corrida.leidas < 2 {
                assert!(corrida.resultado.is_err(), "{usuario}, {veces}");
                assert_eq!(prueba.foto(None).await, antes, "{usuario}, {veces}");
            } else if prueba.foto(None).await != antes {
                // Se guardó entero, aunque después no pudiera decirlo.
                assert_eq!(prueba.bitacora_del_panel().await.len(), anotadas + 1);
                let abiertas = prueba.sesiones_del_panel_abiertas().await;
                assert_eq!(abiertas == 0, usuario == EJEMPLO, "{veces}: {abiertas}");
            } else {
                assert!(corrida.resultado.is_err(), "{usuario}, {veces}");
            }
            if corrida.resultado.is_ok() {
                assert!(termino, "{usuario}, {veces}: no dijo que terminó");
                break;
            }
            veces += 1;
            assert!(veces < 400, "nunca termina bien");
        }
        assert!(veces > 0, "no escribió nada");
        prueba
            .sql("UPDATE sesiones_admin SET cerrada_en = now() WHERE cerrada_en IS NULL")
            .await;
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_un_usuario_que_no_sirve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let antes = prueba.foto(None).await;
    for usuario in [
        "",
        "ab",
        "a23456789012345678901",
        "Ejemplo",
        "ejem plo",
        " ejemplo",
        "ejemplo\n",
        "ejempló",
        "ñandu",
        "ejemplo-2",
        "ejemplo_2",
        "ejemplo'--",
        "٣٤٥",
    ] {
        let corrida = prueba.orden(usuario, &[Tecla::Codigo(0)], HORA).await;
        let dice = corrida.resultado;
        assert_eq!(dice, Err(NoSeGuardo::UsuarioInvalido), "{usuario:?}");
        // Ni contraseña ni clave: solo eso.
        assert_eq!(
            corrida.pantalla.texto().trim(),
            USUARIO_INVALIDO,
            "{usuario:?}"
        );
        assert_eq!(corrida.leidas, 0, "{usuario:?}");
    }
    assert_eq!(prueba.foto(None).await, antes);
}

/// Corrida otra vez: otra contraseña, otra clave, y sus sesiones cerradas. La cuenta es la misma, y a los
/// demás no les pasa nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_corrida_otra_vez_lo_de_antes_deja_de_servir(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let vieja = prueba.crea_al_administrador(EJEMPLO).await;
    let ajena = prueba.crea_al_administrador(OTRO).await;
    let suya = vieja.entra(&app, &vieja.codigo()).await.token(201);
    let de_otro = ajena.entra(&app, &ajena.codigo()).await.token(201);
    let de_antes = guardados(&prueba).await;

    let corrida = prueba
        .orden(EJEMPLO, &[Tecla::Codigo(0)], ahora() - 3_600)
        .await;
    assert_eq!(corrida.resultado, Ok(()));
    let texto = corrida.pantalla.texto();
    let nueva = Cuenta {
        clave: clave_en(&texto),
        semilla: semilla_en(&texto),
        ..vieja.clone()
    };
    assert_ne!(nueva.clave, vieja.clave);
    assert_ne!(nueva.semilla, vieja.semilla);
    let hoja = hoja(EJEMPLO, &nueva.clave, &llave_en(&texto));
    let dice = seguido(&texto);
    // Antes de terminar avisa qué va a dejar de servir.
    let aviso = dice.find(YA_EXISTE).expect("no avisó que ya existe");
    let pide = dice.find("escribe el código de 6 números").unwrap();
    assert!(aviso < pide);
    assert_eq!(
        dice.replacen(YA_EXISTE, "", 1).trim().replace("  ", " "),
        format!("{hoja} {LISTO}")
    );

    let filas = guardados(&prueba).await;
    assert_eq!(filas[0][1], de_antes[0][1], "es otra cuenta");
    assert_ne!(filas[0][4], de_antes[0][4], "es la misma sal");
    assert_eq!(filas[1], de_antes[1]);
    assert_eq!(
        prueba.bitacora_del_panel().await,
        [
            "ejemplo|administrador_creado|-|-|-|-",
            "ejemplo2|administrador_creado|-|-|-|-",
            "ejemplo|ingreso|-|-|-|-",
            "ejemplo2|ingreso|-|-|-|-",
            "ejemplo|administrador_renovado|-|-|-|-",
        ]
    );

    // La sesión de antes ya no sirve, ni lo que tenía para entrar. Se mezcla de todas las formas.
    assert_eq!(ver_bodega(&app, &suya, 1).await.par(), SIN_SESION_DEL_PANEL);
    assert_eq!(ver_bodega(&app, &de_otro, 1).await.par(), BODEGA_NO_EXISTE);
    for (clave, semilla) in [
        (&vieja.clave, vieja.semilla),
        (&vieja.clave, nueva.semilla),
        (&nueva.clave, vieja.semilla),
    ] {
        let mezcla = Cuenta {
            clave: clave.clone(),
            semilla,
            ..nueva.clone()
        };
        let respuesta = mezcla.entra(&app, &mezcla.codigo_que_sigue()).await;
        assert_eq!(respuesta.par(), CREDENCIALES_DEL_PANEL);
    }
    nueva.entra(&app, &nueva.codigo()).await.token(201);
}

/// El código con que se probó la app ya se usó: para entrar hay que esperar al siguiente.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_codigo_de_la_orden_no_sirve_para_entrar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let hora = ahora();
    let corrida = prueba.orden(EJEMPLO, &[Tecla::Codigo(0)], hora).await;
    assert_eq!(corrida.resultado, Ok(()));
    let cuenta = Cuenta {
        usuario: EJEMPLO.to_owned(),
        clave: corrida.pantalla.clave(),
        semilla: corrida.pantalla.semilla(),
    };
    let usado = codigo_a_las(&cuenta.semilla, hora);
    let respuesta = cuenta.entra(&app, &usado).await;
    assert_eq!(respuesta.par(), CREDENCIALES_DEL_PANEL);
    cuenta
        .entra(&app, &codigo_a_las(&cuenta.semilla, hora + 30))
        .await
        .token(201);
}

/// Sin base, con la clave del servidor corta o si la base no guarda: falla, y no dice que quedó. El error
/// que da la base trae la fila entera, y nada de eso sale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_ca_16_si_algo_falla_no_se_guarda_y_no_se_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let antes = prueba.foto(None).await;
    let correr = async |clave: &str, base: String| {
        let orden = Orden {
            usuario: EJEMPLO,
            clave,
            base,
            teclas: &[Tecla::Codigo(0)],
            hora: HORA,
            escribe: None,
        };
        orden.correr().await
    };
    let sin_base = "postgres://mb_migra:clave-de-mentira@127.0.0.1:1/mi_bodega".to_owned();
    let corridas = [
        correr(CLAVE, sin_base).await,
        // 31 caracteres.
        correr("clave-inventada-que-le-falta-un", prueba.base_de_la_orden()).await,
    ];
    for corrida in corridas {
        assert_eq!(corrida.resultado, Err(NoSeGuardo::Fallo));
        let texto = corrida.pantalla.texto();
        assert!(!texto.contains(LISTO));
        assert!(!texto.contains("clave-de-mentira"), "{texto}");
        assert_eq!(prueba.foto(None).await, antes);
    }
    for tabla in ["administradores", "bitacora_admin"] {
        romper(&prueba, tabla).await;
        let corrida = correr(CLAVE, prueba.base_de_la_orden()).await;
        assert_eq!(corrida.resultado, Err(NoSeGuardo::Fallo), "{tabla}");
        let texto = corrida.pantalla.texto();
        assert!(!texto.contains(LISTO), "{tabla}");
        assert!(!texto.contains("$argon2"), "{tabla}: muestra la fila");
        assert!(!texto.contains("no cabe"), "{tabla}: muestra el error");
        assert_eq!(prueba.foto(None).await, antes, "{tabla}");
        reparar(&prueba, tabla).await;
    }
    assert_eq!(
        correr(CLAVE, prueba.base_de_la_orden()).await.resultado,
        Ok(())
    );
}

// --- Con el programa de verdad ---

/// `servidor administrador ejemplo`: crea la cuenta, y lo que mostró solo está en la terminal. Ni en los
/// registros, ni en los argumentos del programa, que cualquiera ve con `ps`, ni en la base.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_ca_16_el_programa_crea_la_cuenta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let archivo = archivo_de_clave("orden.clave", CLAVE);
    let base = prueba.base_de_la_orden();
    let entorno = [
        ("CLAVE_PIN_ARCHIVO", archivo.as_str()),
        ("DATABASE_URL_MIGRA", base.as_str()),
    ];
    let mut orden = EnTerminal::arrancar(&["administrador", EJEMPLO], &entorno);
    orden.hasta_que_pide_el_codigo();
    assert!(
        orden.pantalla.contains("Contraseña:"),
        "no la mostró: {}",
        orden.termina().2
    );
    let argumentos = std::fs::read(format!("/proc/{}/cmdline", orden.proceso())).unwrap();
    let argumentos = String::from_utf8(argumentos).unwrap();
    let mostrado = orden.pantalla.clone();
    let (clave, semilla) = (clave_en(&mostrado), semilla_en(&mostrado));
    let llave = llave_en(&mostrado);
    // Todavía no guardó nada.
    assert!(guardados(&prueba).await.is_empty());

    orden.escribe(&codigo_malo(&semilla, ahora()));
    let codigo = codigo_a_las(&semilla, ahora());
    orden.escribe(&codigo);
    let (bien, mostro, registro) = orden.termina();
    assert!(bien, "{registro}");
    assert!(mostro.trim_end().ends_with(LISTO));
    assert_eq!(guardados(&prueba).await[0][0], EJEMPLO);

    for (donde, texto) in [("los argumentos", &argumentos), ("el registro", &registro)] {
        for secreto in [
            &clave,
            &clave.replace('-', ""),
            &llave,
            &llave.replace(' ', ""),
            &hexadecimal(&semilla),
            &codigo,
            CLAVE,
        ] {
            assert!(!texto.contains(secreto), "un secreto salió en {donde}");
        }
    }
    no_esta_en_la_base(&prueba, &clave, &semilla, &llave).await;

    // Con esos tres datos se entra.
    let cuenta = Cuenta {
        usuario: EJEMPLO.to_owned(),
        clave,
        semilla,
    };
    let app = prueba.servidor(CLAVE);
    let codigo = codigo_a_las(&cuenta.semilla, ahora() + 30);
    cuenta.entra(&app, &codigo).await.token(201);
}

/// Sin código sale con error, y no guarda nada: nadie que escriba, tres malos, o cortado de golpe mientras
/// espera el código o mientras guarda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_programa_cortado_no_guarda_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let archivo = archivo_de_clave("orden-cortada.clave", CLAVE);
    let base = prueba.base_de_la_orden();
    let entorno = [
        ("CLAVE_PIN_ARCHIVO", archivo.as_str()),
        ("DATABASE_URL_MIGRA", base.as_str()),
    ];
    let antes = prueba.foto(None).await;
    let abrir = || {
        let mut orden = EnTerminal::arrancar(&["administrador", EJEMPLO], &entorno);
        orden.hasta_que_pide_el_codigo();
        orden
    };
    for malos in [0, 3] {
        let mut orden = abrir();
        for _ in 0..malos {
            let semilla = semilla_en(&orden.pantalla);
            orden.escribe(&codigo_malo(&semilla, ahora()));
        }
        let (bien, mostro, registro) = orden.termina();
        assert!(!bien, "con {malos} malos salió bien");
        let dijo = mostro + &registro;
        assert!(dijo.contains(NO_SE_GUARDO), "con {malos} malos");
        assert_eq!(prueba.foto(None).await, antes, "con {malos} malos");
    }

    let mut orden = abrir();
    orden.mata();
    assert_eq!(prueba.foto(None).await, antes);

    // Ya escribió el código bueno: se corta cuando la base le está guardando la cuenta. Queda entera, o
    // no queda nada.
    let mut candado = desde_fuera(&prueba).await;
    sqlx::raw_sql("LOCK TABLE administradores IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let mut orden = abrir();
    let codigo = codigo_a_las(&semilla_en(&orden.pantalla), ahora());
    orden.escribe(&codigo);
    let nadie: [tokio::task::JoinHandle<()>; 1] = [tokio::spawn(std::future::pending())];
    assert!(
        esperan(&prueba, "mb_migra", 1, &nadie).await,
        "no llegó a guardar"
    );
    orden.mata();
    candado.rollback().await.unwrap();
    // La base termina de notar que se fue.
    let quedan = "SELECT count(*)::text FROM pg_stat_activity
                   WHERE datname = current_database() AND usename = 'mb_migra' AND state <> 'idle'
                     AND pid <> pg_backend_pid()";
    let inicio = std::time::Instant::now();
    while prueba.filas(quedan).await != ["0"] {
        assert!(inicio.elapsed().as_secs() < 10, "la orden sigue en la base");
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    if prueba.foto(None).await != antes {
        assert_eq!(guardados(&prueba).await.len(), 1);
        assert_eq!(
            prueba.bitacora_del_panel().await,
            ["ejemplo|administrador_creado|-|-|-|-"]
        );
    }
}

/// Lo que falta lo dice, sin mostrar ningún valor.
#[test]
fn ca_01_el_programa_dice_que_le_falta() {
    let archivo = archivo_de_clave("orden-falta.clave", CLAVE);
    let nadie = "postgres://mb_migra:clave-de-mentira@127.0.0.1:1/mi_bodega";
    let clave = ("CLAVE_PIN_ARCHIVO", archivo.as_str());
    let base = ("DATABASE_URL_MIGRA", nadie);
    for (argumentos, entorno, dice) in [
        (&["administrador"][..], vec![clave, base], "uso: servidor"),
        (
            &["administrador", EJEMPLO, "de-mas"],
            vec![clave, base],
            "uso: servidor",
        ),
        (
            &["administrador", EJEMPLO],
            vec![base],
            "falta la variable CLAVE_PIN_ARCHIVO",
        ),
        (
            &["administrador", EJEMPLO],
            vec![clave],
            "falta la variable DATABASE_URL_MIGRA",
        ),
        (
            &["administrador", "Ejemplo"],
            vec![clave, base],
            USUARIO_INVALIDO,
        ),
        (&["administrador", EJEMPLO], vec![clave, base], ""),
    ] {
        let (bien, mostro, registro) = EnTerminal::arrancar(argumentos, &entorno).termina();
        let todo = mostro + &registro;
        assert!(!bien, "{argumentos:?}: {todo}");
        assert!(todo.contains(dice), "{argumentos:?}: {todo}");
        assert!(!todo.contains(LISTO), "{argumentos:?}");
        assert!(!todo.contains("clave-de-mentira"), "{argumentos:?}: {todo}");
        // Hoy cualquier palabra de más da el modo de uso, que todavía no nombra esta orden.
        assert!(
            dice != "uso: servidor" || registro.contains("administrador"),
            "el modo de uso no la nombra: {registro}"
        );
    }
}
