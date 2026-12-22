//! Registro, ingreso, sesión y lista de productos con la base en marcha (spec 002).
//!
//! Comprobar un PIN cuesta unos 25 ms: las pruebas de sesión siembran las suyas en la base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Instant;

use argon2::password_hash::PasswordVerifier;
use argon2::password_hash::phc::PasswordHash;
use argon2::{Algorithm, Argon2, Params, Version};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const SIN_PRODUCTOS: (u16, &str) = (200, r#"{"productos":[]}"#);

fn es_token(texto: &str) -> bool {
    texto.len() == 64
        && texto
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Envía ocho registros a la vez y da sus respuestas, con el 201 primero si lo hay.
async fn ocho_a_la_vez(app: &Router, bodega: impl Fn(usize) -> String) -> Vec<Respuesta> {
    let mut pedidos = JoinSet::new();
    for n in 0..8 {
        let (app, bodega) = (app.clone(), bodega(n));
        pedidos.spawn(async move { registrar(&app, &bodega, registro_ca_01()).await });
    }
    let mut respuestas = pedidos.join_all().await;
    respuestas.sort_by_key(|r| r.estado != 201);
    respuestas
}

// --- Registro ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_registrarse_crea_la_bodega_y_abre_la_sesion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);

    let respuesta = registrar(&app, BODEGA, registro_ca_01()).await;
    let token = respuesta.token(201);
    assert!(es_token(&token), "{token}");
    assert_eq!(
        respuesta.json(201),
        json!({ "token": token, "bodega": { "id": BODEGA, "nombre": "Bodega inventada" } })
    );

    // Lima va 5 horas detrás de UTC todo el año: medianoche allá son las 05:00 UTC.
    let guardado = prueba
        .filas(
            "SELECT concat_ws('|', b.id, b.nombre, b.plan, b.pago_hasta IS NULL,
                              to_char(b.prueba_hasta AT TIME ZONE 'UTC', 'HH24:MI:SS.US'),
                              (b.prueba_hasta AT TIME ZONE 'UTC')::date
                                  - (b.creada_en AT TIME ZONE 'UTC' - interval '5 hours')::date,
                              now() - b.creada_en < interval '1 minute',
                              u.celular, u.rol, u.activo, s.dispositivo, s.cerrada_en IS NULL)
               FROM bodegas b
               JOIN usuarios u ON u.bodega_id = b.id
               JOIN sesiones s ON s.bodega_id = b.id AND s.usuario_id = u.id",
        )
        .await;
    assert_eq!(
        guardado,
        [
            "0b0de6a0-0000-4000-8000-00000000000a|Bodega inventada|negocio|t|05:00:00.000000|16|t|\
          900480317|dueno|t|d1590517-0000-4000-8000-000000000001|t"
        ]
    );
    assert_eq!(prueba.cuentas().await, [1, 1, 1]);
    assert_eq!(listar(&app, &token).await.estado, 200);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_repetir_el_registro_abre_otra_sesion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let primera = registrar(&app, BODEGA, registro_ca_01()).await;
    let bodega = prueba
        .filas("SELECT t::text FROM bodegas t UNION ALL SELECT t::text FROM usuarios t")
        .await;

    // La segunda vez llega con otro nombre: quedan los datos de la primera.
    let otro_nombre = registro("Otro nombre", CELULAR, PIN);
    let mut tokens = vec![primera.token(201)];
    for cuerpo in [registro_ca_01(), otro_nombre] {
        let respuesta = registrar(&app, BODEGA, cuerpo).await;
        assert_eq!(
            respuesta.json(200)["bodega"],
            json!({ "id": BODEGA, "nombre": "Bodega inventada" })
        );
        tokens.push(respuesta.token(200));
    }

    assert_eq!(prueba.cuentas().await, [1, 1, 3]);
    let despues = prueba
        .filas("SELECT t::text FROM bodegas t UNION ALL SELECT t::text FROM usuarios t")
        .await;
    assert_eq!(despues, bodega);
    for token in &tokens {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_ca_12_ocho_registros_iguales_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, true);

    let respuestas = ocho_a_la_vez(&app, |_| BODEGA.to_owned()).await;
    let estados: Vec<u16> = respuestas.iter().map(|r| r.estado).collect();
    assert_eq!(estados, [201, 200, 200, 200, 200, 200, 200, 200]);

    assert_eq!(prueba.cuentas().await, [1, 1, 8]);
    for respuesta in &respuestas {
        let token = respuesta.token(respuesta.estado);
        let lista = listar(&app, &token).await.json(200);
        assert_eq!(lista["productos"].as_array().unwrap().len(), 1);
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_choque_da_409_y_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, true);
    registrar(&app, BODEGA, registro_ca_01()).await.token(201);
    let ajena = registro("Bodega ajena", OTRO_CELULAR, "480217");
    registrar(&app, OTRA_BODEGA, ajena).await.token(201);

    let antes = prueba.foto_sin_intentos().await;
    let nueva = "0b0de6a0-0000-4000-8000-00000000000c";
    for (caso, bodega, celular, pin) in [
        ("la misma bodega con otro PIN", BODEGA, CELULAR, "480219"),
        ("la misma bodega con otro celular", BODEGA, "900480319", PIN),
        ("otra bodega con el mismo celular", nueva, CELULAR, PIN),
        ("una bodega ajena con mi celular", OTRA_BODEGA, CELULAR, PIN),
    ] {
        let respuesta = registrar(&app, bodega, registro("Bodega inventada", celular, pin)).await;
        assert_eq!(respuesta.par(), CELULAR_REGISTRADO, "{caso}");
        assert_eq!(prueba.foto_sin_intentos().await, antes, "{caso}");
    }

    // Una persona retirada no vuelve a entrar repitiendo su registro.
    let retirar = format!("UPDATE usuarios SET activo = false WHERE celular = '{CELULAR}'");
    prueba.sql(&retirar).await;
    let antes = prueba.foto_sin_intentos().await;
    let respuesta = registrar(&app, BODEGA, registro_ca_01()).await;
    assert_eq!(respuesta.par(), CELULAR_REGISTRADO, "persona inactiva");
    assert_eq!(prueba.foto_sin_intentos().await, antes, "persona inactiva");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_ocho_bodegas_a_la_vez_con_un_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let respuestas = ocho_a_la_vez(&app, |n| {
        format!("0b0de6a0-0000-4000-8000-0000000001{n:02}")
    })
    .await;
    let token = respuestas[0].token(201);
    for respuesta in &respuestas[1..] {
        assert_eq!(respuesta.par(), CELULAR_REGISTRADO);
    }
    // Las que chocaron no dejan ni la bodega.
    assert_eq!(prueba.cuentas().await, [1, 1, 1]);
    assert_eq!(listar(&app, &token).await.par(), SIN_PRODUCTOS);
}

// --- Ingreso ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ingresar_abre_otra_sesion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    let primera = registrar(&app, BODEGA, registro_ca_01()).await.token(201);

    let respuesta = ingresar(&app, "(+51) 900.480.317", PIN).await;
    let segunda = respuesta.token(201);
    assert!(es_token(&segunda) && segunda != primera);
    assert_eq!(
        respuesta.json(201),
        json!({ "token": segunda, "bodega": { "id": BODEGA, "nombre": "Bodega inventada" } })
    );
    for token in [&primera, &segunda] {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }

    // Un PIN de la lista de fáciles, al ingresar, es solo un PIN errado.
    let facil = ingresar(&app, CELULAR, "123456").await;
    assert_eq!(facil.par(), CREDENCIALES_INVALIDAS);

    // A una persona retirada se le responde como si no tuviera cuenta.
    prueba.sql("UPDATE usuarios SET activo = false").await;
    let inactiva = ingresar(&app, CELULAR, PIN).await;
    assert_eq!(inactiva.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(prueba.cuentas().await, [1, 1, 2]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_pin_errado_y_celular_sin_cuenta_no_se_distinguen(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    registrar(&app, BODEGA, registro_ca_01()).await.token(201);

    let mut tiempos = [Vec::new(), Vec::new()];
    // El primer par solo calienta conexiones y memoria. Los intentos van alternados: si la
    // máquina se pone lenta, les toca a los dos.
    for vuelta in 0..=20 {
        // Sin esto, desde la sexta vuelta los topes de la 003 no dejarían comparar el PIN.
        prueba.olvidar_intentos().await;
        for (tipo, celular) in [CELULAR, OTRO_CELULAR].into_iter().enumerate() {
            let inicio = Instant::now();
            let respuesta = ingresar(&app, celular, "480219").await;
            if vuelta > 0 {
                tiempos[tipo].push(inicio.elapsed());
            }
            assert_eq!(respuesta.par(), CREDENCIALES_INVALIDAS, "{celular}");
        }
    }
    let [con_cuenta, sin_cuenta] = tiempos.map(mediana);
    assert!(
        con_cuenta <= sin_cuenta * 2 && sin_cuenta <= con_cuenta * 2,
        "PIN errado: {con_cuenta:?}; sin cuenta: {sin_cuenta:?}"
    );
    assert_eq!(prueba.cuentas().await, [1, 1, 1]);
}

// --- Sesión ---

const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTRO_TOKEN: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

/// Una bodega con su dueño y dos sesiones, sin calcular ningún PIN.
async fn sembrar(prueba: &Prueba) {
    let sesiones = [TOKEN, OTRO_TOKEN].map(|token| {
        let huella = hexadecimal(&Sha256::digest(token));
        format!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             SELECT bodega_id, id, '{DISPOSITIVO}', '\\x{huella}' FROM usuarios;"
        )
    });
    prueba
        .sql(&format!(
            "INSERT INTO bodegas (id, nombre) VALUES ('{BODEGA}', 'Bodega inventada');
             INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('{BODEGA}', '{CELULAR}', 'dueno', 'no se usa');
             {}",
            sesiones.concat()
        ))
        .await;
}

/// Las dos rutas que piden sesión responden que está cerrada.
async fn comprobar_cerrada(app: &Router, autorizacion: Option<&str>, caso: &str) {
    for (metodo, ruta) in [("GET", "/v1/productos"), ("DELETE", "/v1/sesiones/actual")] {
        let mut pedido = Request::builder().method(metodo).uri(ruta);
        if let Some(valor) = autorizacion {
            pedido = pedido.header(header::AUTHORIZATION, valor);
        }
        let respuesta = enviar(app, pedido.body(Body::empty()).unwrap()).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "{metodo} {caso}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_sin_token_o_con_uno_alterado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    sembrar(&prueba).await;
    assert_eq!(listar(&app, TOKEN).await.par(), SIN_PRODUCTOS);
    let antes = prueba.foto(None).await;

    let huella = hexadecimal(&Sha256::digest(TOKEN));
    for (caso, valor) in [
        ("sin token", None),
        ("vacío", Some(String::new())),
        ("sin valor", Some("Bearer ".to_owned())),
        ("sin Bearer", Some(TOKEN.to_owned())),
        ("de otro tipo", Some(format!("Basic {TOKEN}"))),
        (
            "con la última cifra cambiada",
            Some(format!("Bearer {}e", &TOKEN[..63])),
        ),
        ("cortado", Some(format!("Bearer {}", &TOKEN[..63]))),
        ("con una cifra de más", Some(format!("Bearer {TOKEN}0"))),
        (
            "en mayúsculas",
            Some(format!("Bearer {}", TOKEN.to_uppercase())),
        ),
        // Quien lea la base no puede entrar con lo que encuentra.
        ("la huella", Some(format!("Bearer {huella}"))),
    ] {
        comprobar_cerrada(&app, valor.as_deref(), caso).await;
    }
    assert_eq!(prueba.foto(None).await, antes);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_salir_cierra_solo_esa_sesion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    sembrar(&prueba).await;

    assert_eq!(salir(&app, TOKEN).await.par(), (204, ""));
    comprobar_cerrada(&app, Some(&format!("Bearer {TOKEN}")), "cerrada").await;
    assert_eq!(listar(&app, OTRO_TOKEN).await.par(), SIN_PRODUCTOS);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_noventa_dias_sin_uso_o_persona_inactiva(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    sembrar(&prueba).await;
    let sin_uso = async |tiempo: &str| {
        let orden = format!("UPDATE sesiones SET usada_en = now() - interval '{tiempo}'");
        prueba.sql(&orden).await;
    };
    let bearer = format!("Bearer {TOKEN}");

    sin_uso("90 days").await;
    comprobar_cerrada(&app, Some(&bearer), "90 días").await;

    // Con 89 funciona y vuelve a empezar la cuenta.
    sin_uso("89 days").await;
    assert_eq!(listar(&app, TOKEN).await.par(), SIN_PRODUCTOS);
    let al_dia = "SELECT count(*)::text FROM sesiones WHERE now() - usada_en < interval '1 minute'";
    assert_eq!(prueba.filas(al_dia).await, ["1"]);

    // Usada hace menos de un día: `xmin` cambiaría hasta con una escritura igual.
    sin_uso("23 hours").await;
    let versiones = "SELECT xmin::text || t::text FROM sesiones t ORDER BY 1";
    let antes = prueba.filas(versiones).await;
    assert_eq!(listar(&app, TOKEN).await.par(), SIN_PRODUCTOS);
    assert_eq!(prueba.filas(versiones).await, antes);

    prueba.sql("UPDATE usuarios SET activo = false").await;
    comprobar_cerrada(&app, Some(&bearer), "inactiva").await;
}

// --- Secretos ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_pin_y_el_token_no_se_guardan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, true);
    let a = registrar(&app, BODEGA, registro_ca_01()).await.token(201);
    let b = registro("Bodega ajena", OTRO_CELULAR, PIN);
    let b = registrar(&app, OTRA_BODEGA, b).await.token(201);

    let hashes = prueba.filas("SELECT pin_hash FROM usuarios").await;
    assert_eq!(hashes.len(), 2);
    assert_ne!(hashes[0], hashes[1]);
    let parametros = || Params::new(19456, 2, 1, None).unwrap();
    let (tipo, version) = (Algorithm::Argon2id, Version::V0x13);
    let con_clave = Argon2::new_with_secret(CLAVE.as_bytes(), tipo, version, parametros()).unwrap();
    let sin_clave = Argon2::new(tipo, version, parametros());
    for hash in &hashes {
        let resto = hash
            .strip_prefix("$argon2id$v=19$m=19456,t=2,p=1$")
            .unwrap_or_else(|| panic!("otros parámetros: {hash}"));
        // 16 bytes de sal son 22 letras en base 64 sin relleno.
        assert_eq!(resto.split_once('$').unwrap().0.len(), 22, "{hash}");
        let hash = PasswordHash::new(hash).unwrap();
        assert!(con_clave.verify_password(PIN.as_bytes(), &hash).is_ok());
        assert!(sin_clave.verify_password(PIN.as_bytes(), &hash).is_err());
    }

    let mut huellas = [&a, &b].map(|token| hexadecimal(&Sha256::digest(token)));
    huellas.sort();
    let guardadas = "SELECT encode(huella, 'hex') FROM sesiones ORDER BY 1";
    assert_eq!(prueba.filas(guardadas).await, huellas);

    // Ni como texto ni como bytes, en ninguna columna de ninguna tabla.
    let foto = prueba.foto(None).await.join("\n");
    for secreto in [PIN, CLAVE, &a, &b] {
        assert!(!foto.contains(secreto), "{secreto} está en la base");
        let en_bytes = hexadecimal(secreto.as_bytes());
        assert!(!foto.contains(&en_bytes), "{secreto} está en bytes");
    }

    // Con otra clave, el PIN correcto no sirve; con la misma, sí.
    let otra_clave = prueba.servidor("otra-clave-inventada-para-pruebas", true);
    let respuesta = ingresar(&otra_clave, CELULAR, PIN).await;
    assert_eq!(respuesta.par(), CREDENCIALES_INVALIDAS);
    ingresar(&app, CELULAR, PIN).await.token(201);
}

// --- Fallas ---

/// Con el programa de verdad: la base rechaza el alta con un error que trae el celular, y el
/// texto que sale del programa no lo tiene.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_registro_del_programa_no_tiene_datos_de_nadie(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    prueba
        .sql(
            "CREATE FUNCTION rechazar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
                 RAISE EXCEPTION 'ya existe %', NEW.celular USING ERRCODE = 'unique_violation',
                     DETAIL = format('Key (celular)=(%s) already exists.', NEW.celular);
             END $$;
             CREATE TRIGGER rechazar BEFORE INSERT ON usuarios
                 FOR EACH ROW EXECUTE FUNCTION rechazar();",
        )
        .await;
    let clave = archivo_de_clave("ca10.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "ca10",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave)],
    );
    programa.esperar_que_escuche();
    let al_arrancar = programa.registro();

    let ruta = format!("/v1/bodegas/{BODEGA}");
    let respuesta = programa.pedir("PUT", &ruta, None, Some(registro_ca_01()));
    assert_eq!(respuesta.par(), NO_DISPONIBLE);
    let respuesta = programa.pedir("POST", "/v1/sesiones", None, Some(ingreso(CELULAR, PIN)));
    assert_eq!(respuesta.par(), CREDENCIALES_INVALIDAS);
    let respuesta = programa.pedir("GET", "/v1/productos", Some(TOKEN), None);
    assert_eq!(respuesta.par(), SESION_CERRADA);

    let registro = programa.registro();
    assert_ne!(registro, al_arrancar, "el fallo no quedó registrado");
    for dato in [CELULAR, "900 480 317", PIN, TOKEN, "inventada"] {
        assert!(!registro.contains(dato), "{dato}: {registro}");
    }
}

// --- Productos de ejemplo ---

const UNA_LECHE: [&str; 1] = ["Leche de ejemplo|unidad|450"];

/// Lo que ve la app, sin los identificadores.
fn productos(respuesta: &Respuesta) -> Vec<String> {
    respuesta.json(200)["productos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let texto = |campo: &str| p[campo].as_str().unwrap().to_owned();
            format!(
                "{}|{}|{}",
                texto("nombre"),
                texto("se_vende_por"),
                p["precio"]
            )
        })
        .collect()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_con_datos_de_ejemplo_hay_una_leche(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    // Un registro que se cortó antes de poner el producto: al repetirlo, aparece.
    let sin_ejemplo = prueba.servidor(CLAVE, false);
    let token = registrar(&sin_ejemplo, BODEGA, registro_ca_01())
        .await
        .token(201);
    assert_eq!(listar(&sin_ejemplo, &token).await.par(), SIN_PRODUCTOS);

    let app = prueba.servidor(CLAVE, true);
    for _ in 0..2 {
        let token = registrar(&app, BODEGA, registro_ca_01()).await.token(200);
        assert_eq!(productos(&listar(&app, &token).await), UNA_LECHE);
    }
}

/// `DATOS_DE_EJEMPLO` se lee en el programa, no en `servidor::rutas`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_programa_lee_datos_de_ejemplo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let clave = archivo_de_clave("ca12.clave", CLAVE);
    let bodegas = [(BODEGA, CELULAR), (OTRA_BODEGA, OTRO_CELULAR)];
    for ((bodega, celular), con_ejemplo) in bodegas.into_iter().zip([true, false]) {
        let mut extra = vec![("CLAVE_PIN_ARCHIVO", clave.as_str())];
        if con_ejemplo {
            extra.push(("DATOS_DE_EJEMPLO", "si"));
        }
        let mut programa = Programa::arrancar(
            &format!("ca12-{con_ejemplo}"),
            &prueba.url("mb_tienda"),
            &prueba.url("mb_plataforma"),
            &extra,
        );
        programa.esperar_que_escuche();
        let ruta = format!("/v1/bodegas/{bodega}");
        let cuerpo = registro("Bodega inventada", celular, PIN);
        let token = programa.pedir("PUT", &ruta, None, Some(cuerpo)).token(201);
        let lista = programa.pedir("GET", "/v1/productos", Some(&token), None);
        let esperado: &[&str] = if con_ejemplo { &UNA_LECHE } else { &[] };
        assert_eq!(productos(&lista), esperado);
    }
}
