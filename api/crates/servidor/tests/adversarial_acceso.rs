//! Ataques al registro, el ingreso y las sesiones (spec 002, tarea A1).
//!
//! Escritas primero sin leer la implementación, solo con la spec y el contrato.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use axum::body::{Body, to_bytes};
use axum::http::{HeaderValue, Request, header};
use comun::*;
use datos::Base;
use secrecy::SecretString;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;
use tower::ServiceExt;

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const TOKEN_B: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

const PRODUCTO: &str = "94094c70-0000-4000-8000-000000000001";

fn huella(token: &str) -> String {
    Sha256::digest(token)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Dos bodegas, cada una con su dueño, una sesión y un producto; sin calcular ningún PIN.
async fn sembrar_dos(prueba: &Prueba) {
    for (bodega, celular, token, producto) in [
        (BODEGA, CELULAR, TOKEN, "Arroz de A"),
        (OTRA_BODEGA, OTRO_CELULAR, TOKEN_B, "Yuca de B"),
    ] {
        let huella = huella(token);
        prueba
            .sql(&format!(
                "INSERT INTO bodegas (id, nombre) VALUES ('{bodega}', 'Bodega inventada');
                 INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
                 VALUES ('{bodega}', '{celular}', 'dueno', 'no se usa');
                 INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
                 SELECT bodega_id, id, '{DISPOSITIVO}', '\\x{huella}'
                   FROM usuarios WHERE bodega_id = '{bodega}';"
            ))
            .await;
        prueba
            .producto(bodega, PRODUCTO, "96385074", producto, "kilo", 380)
            .await;
    }
}

fn programa(prueba: &Prueba, nombre: &str) -> Programa {
    let clave = archivo_de_clave(&format!("{nombre}.clave"), CLAVE);
    let mut programa = Programa::arrancar(
        nombre,
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[
            ("CLAVE_PIN_ARCHIVO", &clave),
            ("PROXY_DE_CONFIANZA", "127.0.0.1"),
        ],
    );
    programa.esperar_que_escuche();
    programa
}

/// Envía bytes tal cual y da lo que responde el programa; vacío si cortó sin responder.
fn crudo(puerto: u16, pedido: &[u8]) -> String {
    let mut conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, puerto)).unwrap();
    conexion
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    // El servidor puede responder y cortar antes de leerlo todo.
    let _ = conexion.write_all(pedido);
    let mut respuesta = Vec::new();
    let _ = conexion.read_to_end(&mut respuesta);
    String::from_utf8_lossy(&respuesta).into_owned()
}

// --- Registros cruzados ---

/// Tres bodegas y tres celulares en todas las combinaciones, a la vez y mezclados con
/// ingresos: cada bodega queda con un dueño, cada celular en una bodega, ningún pedido da
/// 5xx y cada token abre justo la bodega que dice su respuesta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn registros_cruzados_a_la_vez_no_mezclan_bodegas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for ronda in 0..6 {
        let bodega = |n: usize| format!("0b0de6a0-0000-4000-8000-0000000{ronda}000{n}");
        let celular = |n: usize| format!("90048{ronda}31{n}");
        let mut pedidos = JoinSet::new();
        for n in 0..18 {
            let (b, c) = (n % 3, (n / 3) % 3);
            // Cada pedido con su dirección: aquí no se prueban los topes por conexión.
            let app = desde(&app, &format!("198.51.{ronda}.{n}"));
            let (bodega, celular) = (bodega(b), celular(c));
            pedidos.spawn(async move {
                if n % 6 == 5 {
                    let r = ingresar(&app, &celular, PIN).await;
                    ("ingreso", celular, r)
                } else {
                    let cuerpo = registro(&format!("Bodega {b}{c}"), &celular, PIN);
                    let r = registrar(&app, &bodega, cuerpo).await;
                    if r.estado < 300 {
                        assert_eq!(r.json(r.estado)["bodega"]["id"], bodega.as_str());
                    }
                    ("registro", celular, r)
                }
            });
        }
        let respuestas = pedidos.join_all().await;
        let mut creadas = 0;
        let mut dueno_de = BTreeMap::new();
        for (tipo, celular, r) in &respuestas {
            assert!(
                matches!(r.estado, 200 | 201 | 401 | 409),
                "{tipo}: {} {}",
                r.estado,
                r.texto
            );
            creadas += usize::from(*tipo == "registro" && r.estado == 201);
            if r.estado < 300 {
                let cuerpo = r.json(r.estado);
                let id = cuerpo["bodega"]["id"].as_str().unwrap().to_owned();
                // Un celular abre siempre la misma bodega.
                assert_eq!(dueno_de.entry(celular.clone()).or_insert(id.clone()), &id);
                let token = cuerpo["token"].as_str().unwrap();
                let de_quien = prueba
                    .filas(&format!(
                        "SELECT u.celular || ' ' || s.bodega_id FROM sesiones s
                           JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
                          WHERE huella = '\\x{}'",
                        huella(token)
                    ))
                    .await;
                assert_eq!(de_quien, [format!("{celular} {id}")]);
                // Con su token guarda el producto de su bodega y ve ese, ninguno más.
                let suyo = format!("Producto de {id}");
                let guardado = guardar(&app, token, PRODUCTO, datos(None, &suyo, 450)).await;
                assert!(matches!(guardado.estado, 200 | 201), "{}", guardado.texto);
                let lista = listar(&app, token).await.json(200);
                let productos = lista["productos"].as_array().unwrap();
                assert_eq!(productos.len(), 1, "{}", lista);
                assert_eq!(productos[0]["nombre"], suyo.as_str());
            }
        }
        let bodegas = prueba
            .filas(&format!(
                "SELECT count(DISTINCT u.id)::text || '/' || count(DISTINCT p.id)
                   FROM bodegas b
                   LEFT JOIN usuarios u ON u.bodega_id = b.id
                   LEFT JOIN productos p ON p.bodega_id = b.id
                  WHERE b.id::text LIKE '%{ronda}000_' GROUP BY b.id"
            ))
            .await;
        assert_eq!(bodegas.len(), creadas, "ronda {ronda}");
        assert!(bodegas.iter().all(|b| b == "1/1"), "{bodegas:?}");
    }
}

/// La persona retirada: su celular queda libre, otra bodega lo toma, y ni repitiendo su
/// registro ni con su sesión de antes ve la bodega vieja o la nueva.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_celular_liberado_no_abre_la_bodega_anterior(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let vieja = registrar(&app, BODEGA, registro_ca_01()).await.token(201);
    prueba.sql("UPDATE usuarios SET activo = false").await;

    let nueva = registro("Bodega nueva", CELULAR, "480219");
    let respuesta = registrar(&app, OTRA_BODEGA, nueva).await;
    assert_eq!(respuesta.json(201)["bodega"]["id"], OTRA_BODEGA);

    // Con el PIN viejo nada; con el nuevo, solo la nueva.
    let r = ingresar(&app, CELULAR, PIN).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let r = ingresar(&app, CELULAR, "480219").await;
    assert_eq!(r.json(201)["bodega"]["id"], OTRA_BODEGA);
    for pin in [PIN, "480219"] {
        let r = registrar(&app, BODEGA, registro("Bodega", CELULAR, pin)).await;
        assert_eq!(r.par(), CELULAR_REGISTRADO, "{pin}");
    }
    assert_eq!(listar(&app, &vieja).await.par(), SESION_CERRADA);
    assert_eq!(salir(&app, &vieja).await.par(), SESION_CERRADA);
}

// --- Identificadores ---

/// El mismo identificador escrito de otra forma es la misma bodega; y apropiarse de uno
/// ajeno, o mandar permisos de más en el cuerpo, no da nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn identificadores_raros_y_datos_de_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut cuerpo = registro_ca_01();
    for (campo, valor) in [
        ("plan", json!("basico")),
        ("prueba_hasta", json!("2099-01-01T00:00:00Z")),
        ("pago_hasta", json!("2099-01-01T00:00:00Z")),
        ("rol", json!("administrador")),
        ("bodega_id", json!(OTRA_BODEGA)),
        ("id", json!(OTRA_BODEGA)),
    ] {
        cuerpo[campo] = valor;
    }
    registrar(&app, BODEGA, cuerpo.clone()).await.token(201);
    let datos = "SELECT concat_ws('|', b.id, plan, pago_hasta IS NULL,
                        prueba_hasta < now() + interval '17 days', rol)
                   FROM bodegas b JOIN usuarios u ON u.bodega_id = b.id";
    assert_eq!(
        prueba.filas(datos).await,
        [format!("{BODEGA}|negocio|t|t|dueno")]
    );

    let sin_guiones = BODEGA.replace('-', "");
    for id in [
        BODEGA.to_uppercase(),
        sin_guiones,
        format!("urn:uuid:{BODEGA}"),
        format!("%7B{BODEGA}%7D"),
    ] {
        let r = registrar(&app, &id, registro_ca_01()).await;
        assert!(
            matches!(r.estado, 200 | 400),
            "{id}: {} {}",
            r.estado,
            r.texto
        );
        if r.estado == 200 {
            assert_eq!(r.json(200)["bodega"]["id"], BODEGA, "{id}");
        }
        // Con otro dueño nunca se entra a la que ya existe.
        let r = registrar(&app, &id, registro("Intrusa", OTRO_CELULAR, PIN)).await;
        assert!(matches!(r.estado, 400 | 409), "{id}: {}", r.texto);
    }
    assert_eq!(prueba.cuentas().await[..2], [1, 1]);

    for ruta in [
        format!("/v1/bodegas/{BODEGA}/../{OTRA_BODEGA}"),
        format!("/v1/bodegas/{BODEGA}%2F{OTRA_BODEGA}"),
        format!("/v1/bodegas/{BODEGA}%00"),
        "/v1/bodegas/".to_owned(),
        format!("//v1/bodegas/{OTRA_BODEGA}"),
    ] {
        let r = pedir(
            &app,
            "PUT",
            &ruta,
            None,
            Some(registro("X1", OTRO_CELULAR, PIN)),
        )
        .await;
        assert!((400..500).contains(&r.estado), "{ruta}: {}", r.estado);
    }
    assert_eq!(prueba.cuentas().await[..2], [1, 1]);
}

// --- Entradas raras ---

/// Con la base en marcha, ninguna entrada rara da 5xx, se guarda a medias ni se repite.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn textos_raros_no_llegan_a_la_base(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let ruta = format!("/v1/bodegas/{BODEGA}");

    // Nulos y demás caracteres de control, en cualquier lugar.
    for c in [
        '\0', '\u{1}', '\u{8}', '\u{1b}', '\u{7f}', '\u{80}', '\u{9f}',
    ] {
        for nombre in [
            format!("Bode{c}ga"),
            format!("{c}Bodega"),
            format!("Bodega{c}"),
        ] {
            let r = registrar(&app, BODEGA, registro(&nombre, CELULAR, PIN)).await;
            assert_eq!(r.par(), NOMBRE_INVALIDO, "{nombre:?}");
        }
        let r = registrar(
            &app,
            BODEGA,
            registro("Bodega", &format!("{CELULAR}{c}"), PIN),
        )
        .await;
        assert_eq!(r.par(), CELULAR_INVALIDO, "{c:?}");
        let r = registrar(
            &app,
            BODEGA,
            registro("Bodega", CELULAR, &format!("48021{c}")),
        )
        .await;
        assert_eq!(r.par(), PIN_INVALIDO, "{c:?}");
        let r = ingresar(&app, CELULAR, &format!("48021{c}")).await;
        assert_eq!(r.par(), PIN_INVALIDO, "{c:?}");
    }
    // Cifras que no son ASCII: el mismo PIN o celular escrito de dos formas.
    for pin in [
        "４８０２１６",
        "٤٨٠٢١٦",
        "48021６",
        " 480216",
        "480216 ",
        "+48021",
        "",
    ] {
        let r = registrar(&app, BODEGA, registro("Bodega", CELULAR, pin)).await;
        assert_eq!(r.par(), PIN_INVALIDO, "{pin}");
    }
    let r = registrar(&app, BODEGA, registro("Bodega", "9٠٠480317", PIN)).await;
    assert_eq!(r.par(), CELULAR_INVALIDO);

    // JSON enredado.
    let base = registro_ca_01().to_string();
    let repetido = base.replacen('{', &format!(r#"{{"celular":"{OTRO_CELULAR}","#), 1);
    let hondo = base.replacen(
        '{',
        &format!(r#"{{"x":{}{},"#, "[".repeat(5000), "]".repeat(5000)),
        1,
    );
    let enorme = base.replacen('{', &format!(r#"{{"x":{},"#, "9".repeat(400)), 1);
    let suelto = base.replacen("Bodega", r"\ud800", 1);
    let doble = format!("{base}{base}");
    for (caso, cuerpo) in [
        ("repetido", repetido),
        ("sustituto suelto", suelto),
        ("dos documentos", doble),
    ] {
        for (metodo, ruta) in [("PUT", ruta.as_str()), ("POST", "/v1/sesiones")] {
            let pedido = Request::builder()
                .method(metodo)
                .uri(ruta)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(cuerpo.clone()))
                .unwrap();
            let r = enviar(&app, pedido).await;
            // En el ingreso, `nombre` sobra: puede ignorarse, pero nunca entrar.
            assert!(
                (400..500).contains(&r.estado),
                "{metodo} {caso}: {} {}",
                r.estado,
                r.texto
            );
            assert!(!r.texto.contains("48031"), "{caso}: {}", r.texto);
        }
    }
    assert_eq!(prueba.cuentas().await, [0, 0, 0]);

    // Un dato de más, enorme o muy anidado, no rompe nada.
    for (cuerpo, esperado) in [(enorme, 201), (hondo, 200)] {
        let pedido = Request::builder()
            .method("PUT")
            .uri(&ruta)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(cuerpo))
            .unwrap();
        let r = enviar(&app, pedido).await;
        assert!(r.estado == esperado || r.estado == 400, "{}", r.texto);
    }
}

/// Letras que no se ven o que dan vuelta al texto: dos bodegas que se leen igual, o un
/// nombre que en el panel se lee como otro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_nombre_no_queda_vacio_a_la_vista(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for nombre in [
        "\u{200b}",
        "\u{202e}\u{202c}",
        "\u{feff}",
        "\u{2028}",
        "\u{3000}\u{a0}",
        "🙂",
    ] {
        let r = registrar(&app, BODEGA, registro(nombre, CELULAR, PIN)).await;
        assert_eq!(r.par(), NOMBRE_INVALIDO, "{nombre:?}");
    }
    // 40 letras de 4 bytes sirven y vuelven iguales; 41, no.
    let largo = "𝒜".repeat(40);
    let r = registrar(&app, BODEGA, registro(&format!("{largo}𝒜"), CELULAR, PIN)).await;
    assert_eq!(r.par(), NOMBRE_INVALIDO);
    let r = registrar(&app, BODEGA, registro(&largo, CELULAR, PIN)).await;
    assert_eq!(r.json(201)["bodega"]["nombre"], largo.as_str());
}

/// Contra el programa de verdad: cuerpos en trozos pasados de tamaño, dos cabeceras que se
/// contradicen, y nada de lo enviado en la respuesta ni en lo que escribe el programa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cuerpos_en_trozos_y_fugas_del_programa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let programa = programa(&prueba, "adv_trozos");
    let ruta = format!("/v1/bodegas/{BODEGA}");
    let r = programa.pedir("PUT", &ruta, None, Some(registro_ca_01()));
    let token = r.token(201);

    let trozo = |texto: &str| format!("{:x}\r\n{texto}\r\n", texto.len());
    let cabeza = |metodo: &str, ruta: &str, extra: &str| {
        format!(
            "{metodo} {ruta} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Content-Type: application/json\r\n{extra}\r\n"
        )
    };
    let cuerpo = ingreso(CELULAR, PIN).to_string();
    let en_trozos = |relleno: usize| {
        let mut pedido = cabeza("POST", "/v1/sesiones", "Transfer-Encoding: chunked\r\n");
        pedido += &trozo(&cuerpo);
        for _ in 0..relleno {
            pedido += &trozo(&" ".repeat(1024));
        }
        pedido + "0\r\n\r\n"
    };
    let corto = crudo(programa.puerto, en_trozos(2).as_bytes());
    assert!(corto.starts_with("HTTP/1.1 201"), "{corto}");
    let largo = crudo(programa.puerto, en_trozos(64).as_bytes());
    assert!(largo.starts_with("HTTP/1.1 400"), "{largo}");
    assert!(largo.ends_with(PEDIDO_INVALIDO.1), "{largo}");

    // Mensajes de error que traerían la fila completa.
    prueba
        .sql(
            "ALTER TABLE sesiones ADD CONSTRAINT falla
                 CHECK (dispositivo <> 'd1590517-0000-4000-8000-000000000001') NOT VALID;
             ALTER TABLE usuarios ADD CONSTRAINT falla CHECK (celular <> '900480318') NOT VALID;",
        )
        .await;
    let mut vistas = vec![largo];
    for (metodo, ruta, cuerpo) in [
        ("POST", "/v1/sesiones", ingreso(CELULAR, PIN)),
        (
            "PUT",
            &*format!("/v1/bodegas/{OTRA_BODEGA}"),
            registro("Inventada", OTRO_CELULAR, PIN),
        ),
    ] {
        let r = programa.pedir(metodo, ruta, None, Some(cuerpo));
        assert_eq!(r.par(), NO_DISPONIBLE, "{metodo}");
        vistas.push(r.texto);
    }
    prueba
        .sql("ALTER TABLE productos RENAME COLUMN precio TO otro")
        .await;
    let r = programa.pedir("GET", "/v1/productos", Some(&token), None);
    assert_eq!(r.par(), NO_DISPONIBLE);
    let ruta_producto = format!("/v1/productos/{PRODUCTO}");
    let r = programa.pedir("PUT", &ruta_producto, Some(&token), Some(leche()));
    assert_eq!(r.par(), NO_DISPONIBLE);
    vistas.push(r.texto);
    // El celular en la dirección, donde muchos programas lo anotan.
    programa.pedir(
        "PUT",
        &format!("/v1/bodegas/{CELULAR}"),
        None,
        Some(registro_ca_01()),
    );
    programa.pedir(
        "GET",
        &format!("/v1/productos?celular={CELULAR}&pin={PIN}"),
        Some("zz"),
        None,
    );

    vistas.push(programa.registro());
    let texto = vistas.join("\n");
    for dato in [
        CELULAR,
        "900 480 317",
        OTRO_CELULAR,
        PIN,
        CLAVE,
        &token,
        "nventada",
        "argon2id",
    ] {
        assert!(!texto.contains(dato), "se ve {dato}: {texto}");
    }
    assert!(!texto.contains(&huella(&token)), "se ve la huella");
}

// --- Tokens ---

/// Formas raras de mandar el token: ninguna abre la bodega ajena ni da 5xx.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn formas_raras_de_mandar_el_token(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    sembrar_dos(&prueba).await;
    let enviar_con = async |metodo: &str, ruta: &str, valores: &[&[u8]]| {
        let mut pedido = Request::builder().method(metodo).uri(ruta);
        for valor in valores {
            pedido = pedido.header(
                header::AUTHORIZATION,
                HeaderValue::from_bytes(valor).unwrap(),
            );
        }
        enviar(&app, pedido.body(Body::empty()).unwrap()).await
    };
    let a = format!("Bearer {TOKEN}");
    let b = format!("Bearer {TOKEN_B}");

    let control = enviar_con("GET", "/v1/productos", &[a.as_bytes()]).await;
    assert_eq!(control.json(200)["productos"][0]["nombre"], "Arroz de A");
    assert_eq!(control.json(200)["productos"].as_array().unwrap().len(), 1);

    // Ambiguas: pueden aceptarse, pero solo como A y sin mezclar.
    for valor in [
        format!("bearer {TOKEN}"),
        format!("BEARER {TOKEN}"),
        format!("Bearer  {TOKEN}"),
        format!("Bearer {TOKEN} "),
        format!("Bearer\t{TOKEN}"),
        format!("Bearer {TOKEN}, Bearer {TOKEN_B}"),
        format!("Bearer {TOKEN} {TOKEN_B}"),
        format!("Bearer {TOKEN};{BODEGA}"),
    ] {
        let r = enviar_con("GET", "/v1/productos", &[valor.as_bytes()]).await;
        if r.estado == 200 {
            assert_eq!(r.texto, control.texto, "{valor}");
        } else {
            assert_eq!(r.par(), SESION_CERRADA, "{valor}");
        }
    }
    let largo = vec![b'a'; 100_000];
    for valor in [
        &b"\xff\xfe"[..],
        &[b"Bearer \xff", TOKEN.as_bytes()].concat(),
        &largo,
        format!("Bearer {}", "'; DROP TABLE sesiones; --").as_bytes(),
    ] {
        let r = enviar_con("GET", "/v1/productos", &[valor]).await;
        assert_eq!(r.par(), SESION_CERRADA);
    }
    // En la dirección o en una galleta, el token no vale: ahí queda anotado.
    let r = enviar_con("GET", &format!("/v1/productos?access_token={TOKEN}"), &[]).await;
    assert_eq!(r.par(), SESION_CERRADA);

    // Dos cabeceras: leer y salir deben entender lo mismo, y salir cierra una como máximo.
    let leida = enviar_con("GET", "/v1/productos", &[a.as_bytes(), b.as_bytes()]).await;
    let salida = enviar_con(
        "DELETE",
        "/v1/sesiones/actual",
        &[a.as_bytes(), b.as_bytes()],
    )
    .await;
    let abiertas = prueba
        .filas("SELECT bodega_id::text FROM sesiones WHERE cerrada_en IS NULL ORDER BY 1")
        .await;
    match leida.estado {
        401 => assert_eq!((salida.estado, abiertas.len()), (401, 2)),
        200 => {
            let de_a = leida.texto == control.texto;
            let queda = if de_a { OTRA_BODEGA } else { BODEGA };
            assert_eq!((salida.estado, abiertas), (204, vec![queda.to_owned()]));
        }
        otro => panic!("{otro} {}", leida.texto),
    }
    // Cada ruta con su método: HEAD no salta el control.
    let r = enviar_con("HEAD", "/v1/productos", &[]).await;
    assert_eq!(r.estado, 401);
}

/// «Salir» en carrera con pedidos que renuevan la sesión: al terminar queda cerrada, y nada
/// que empiece después del 204 entra. Salir dos veces a la vez la cierra una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn salir_gana_a_los_pedidos_en_curso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    sembrar_dos(&prueba).await;
    for ronda in 0..25 {
        prueba
            .sql(
                "UPDATE sesiones SET usada_en = now() - interval '2 days',
                                     cerrada_en = NULL, motivo_cierre = NULL",
            )
            .await;
        let mut pedidos = JoinSet::new();
        for n in 0..12 {
            let app = app.clone();
            pedidos.spawn(async move {
                if n % 4 == 3 {
                    let r = salir(&app, TOKEN).await;
                    // Lo que empieza después de cualquier salida ya respondida.
                    let despues = listar(&app, TOKEN).await;
                    assert_eq!(despues.par(), SESION_CERRADA);
                    assert!(matches!(r.estado, 204 | 401), "{}", r.texto);
                    r.estado
                } else {
                    let r = listar(&app, TOKEN).await;
                    assert!(matches!(r.estado, 200 | 401), "{}", r.texto);
                    0
                }
            });
        }
        let salidas = pedidos.join_all().await;
        assert!(salidas.contains(&204), "ronda {ronda}");
        let abiertas = "SELECT bodega_id::text FROM sesiones WHERE cerrada_en IS NULL";
        assert_eq!(prueba.filas(abiertas).await, [OTRA_BODEGA], "ronda {ronda}");
    }
}

/// El borde de los 90 días, y que ni «salir» ni un ingreso revivan una sesión vencida.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_borde_de_los_90_dias(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    sembrar_dos(&prueba).await;
    let usada = async |hace: &str| {
        let orden = format!("UPDATE sesiones SET usada_en = now() - interval '{hace}'");
        prueba.sql(&orden).await;
    };
    // Una sesión vencida no se puede cerrar ni renovar: no cambia nada.
    usada("90 days").await;
    let antes = prueba.foto(None).await;
    assert_eq!(salir(&app, TOKEN).await.par(), SESION_CERRADA);
    assert_eq!(listar(&app, TOKEN).await.par(), SESION_CERRADA);
    assert_eq!(prueba.foto(None).await, antes);

    // Vence sola mientras se mira.
    usada("89 days 23 hours 59 minutes 58 seconds").await;
    tokio::time::sleep(Duration::from_millis(2100)).await;
    assert_eq!(listar(&app, TOKEN).await.par(), SESION_CERRADA);
    usada("89 days 23 hours 59 minutes 30 seconds").await;
    assert_eq!(listar(&app, TOKEN).await.estado, 200);
    // Se renovó: sigue viva como recién usada, y la de B no.
    let renovadas =
        "SELECT bodega_id::text FROM sesiones WHERE now() - usada_en < interval '1 minute'";
    assert_eq!(prueba.filas(renovadas).await, [BODEGA]);
    // Salir con una de 89 días funciona.
    assert_eq!(salir(&app, TOKEN_B).await.par(), (204, ""));
}

// --- Tiempos ---

fn mediana(mut tiempos: Vec<Duration>) -> Duration {
    tiempos.sort();
    tiempos[tiempos.len() / 2]
}

/// PIN errado, sin cuenta, persona inactiva y PIN fácil: mismo cuerpo, mismas cabeceras y
/// tiempo parecido. En el registro, ni el cuerpo ni el tiempo dicen si el PIN de otro es ese.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ni_el_tiempo_ni_las_cabeceras_delatan_una_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let retirada = "900480319";
    registrar(&app, BODEGA, registro_ca_01()).await.token(201);
    registrar(&app, OTRA_BODEGA, registro("Otra", retirada, PIN))
        .await
        .token(201);
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{retirada}'"
        ))
        .await;

    let nueva = "0b0de6a0-0000-4000-8000-00000000000c";
    let casos: [(&str, &str, &str, &str); 6] = [
        ("PIN errado", "", CELULAR, "480219"),
        ("sin cuenta", "", OTRO_CELULAR, PIN),
        ("retirada", "", retirada, PIN),
        ("PIN fácil", "", CELULAR, "123456"),
        ("registro, PIN bueno", nueva, CELULAR, PIN),
        ("registro, PIN errado", nueva, CELULAR, "480219"),
    ];
    let mut tiempos: Vec<Vec<Duration>> = vec![Vec::new(); casos.len()];
    let mut vistas = BTreeSet::new();
    let mut del_registro = BTreeSet::new();
    for vuelta in 0..=20 {
        // Cada vuelta empieza de cero: aquí se comparan errores, no bloqueos.
        prueba.olvidar_intentos().await;
        for (n, (caso, bodega, celular, pin)) in casos.iter().enumerate() {
            let (metodo, ruta, cuerpo) = if bodega.is_empty() {
                ("POST", "/v1/sesiones".to_owned(), ingreso(celular, pin))
            } else {
                (
                    "PUT",
                    format!("/v1/bodegas/{bodega}"),
                    registro("Otra más", celular, pin),
                )
            };
            let pedido = Request::builder()
                .method(metodo)
                .uri(ruta)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(cuerpo.to_string()))
                .unwrap();
            let inicio = Instant::now();
            let r = app.clone().oneshot(pedido).await.unwrap();
            let tardo = inicio.elapsed();
            if vuelta > 0 {
                tiempos[n].push(tardo);
            }
            let vista = format!("{} {:?}", r.status(), r.headers());
            let texto = to_bytes(r.into_body(), 10_000).await.unwrap();
            let vista = format!("{vista} {}", String::from_utf8_lossy(&texto));
            if bodega.is_empty() {
                assert!(vista.starts_with("401"), "{caso}: {vista}");
                vistas.insert(vista);
            } else {
                assert!(vista.starts_with("409"), "{caso}: {vista}");
                del_registro.insert(vista);
            }
        }
    }
    assert_eq!(vistas.len(), 1, "{vistas:?}");
    assert_eq!(del_registro.len(), 1, "{del_registro:?}");
    let medianas: Vec<_> = tiempos.into_iter().map(mediana).collect();
    for grupo in [&medianas[..4], &medianas[4..]] {
        let (menor, mayor) = (grupo.iter().min().unwrap(), grupo.iter().max().unwrap());
        assert!(*mayor <= *menor * 2, "{medianas:?}");
    }
}

// --- Agotamiento ---

/// 300 ingresos y registros a la vez contra el programa: quien ya tiene su sesión abierta
/// sigue viendo sus productos en menos de un segundo, y nadie recibe un 5xx. Desde la 003 hay
/// una excepción: quien ya esperó 5 segundos por un turno recibe 503.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_avalancha_de_ingresos_no_deja_fuera_a_quien_vende(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let programa = programa(&prueba, "adv_avalancha");
    sembrar_dos(&prueba).await;
    let (peor, respuestas) = std::thread::scope(|hilos| {
        let programa = &programa;
        let avalancha: Vec<_> = (0..300)
            .map(|n| {
                hilos.spawn(move || {
                    let celular = format!("9111{n:05}");
                    // Cada uno desde su conexión, contada por el proxy: si no, los topes de la
                    // 003 frenarían la avalancha.
                    let desde = format!("X-Forwarded-For: 198.51.{}.{}\r\n", n / 200, n % 200);
                    let (metodo, ruta, cuerpo) = if n % 3 == 0 {
                        let ruta = format!("/v1/bodegas/0b0de6a0-0000-4000-8000-1000000{n:05}");
                        ("PUT", ruta, registro("Nueva", &celular, PIN))
                    } else {
                        ("POST", "/v1/sesiones".to_owned(), ingreso(&celular, PIN))
                    };
                    let inicio = Instant::now();
                    let r = programa.pedir_con(metodo, &ruta, None, &desde, Some(cuerpo));
                    (metodo, r.estado, inicio.elapsed())
                })
            })
            .collect();
        std::thread::sleep(Duration::from_millis(100));
        let mut peor = Duration::ZERO;
        let mut vueltas = 0;
        while avalancha.iter().any(|h| !h.is_finished()) || vueltas == 0 {
            let inicio = Instant::now();
            let r = programa.pedir("GET", "/v1/productos", Some(TOKEN), None);
            assert_eq!(r.estado, 200, "{}", r.texto);
            peor = peor.max(inicio.elapsed());
            vueltas += 1;
            std::thread::sleep(Duration::from_millis(20));
        }
        let respuestas: Vec<_> = avalancha.into_iter().map(|h| h.join().unwrap()).collect();
        (peor, respuestas)
    });
    assert!(peor < Duration::from_secs(3), "tardó {peor:?}");
    assert_eq!(respuestas.len(), 300);
    let malas: Vec<_> = respuestas
        .into_iter()
        .filter(|respuesta| match respuesta {
            ("PUT", 201, _) | ("POST", 401, _) => false,
            (_, 503, tardo) => *tardo < Duration::from_secs(5),
            _ => true,
        })
        .collect();
    assert!(malas.is_empty(), "{malas:?}");
}

const PLAZO: Duration = Duration::from_secs(15);

/// Envía un pedido a medias y da cuánto tardó el servidor en cortar, o `None` si a los 15 s
/// sigue abierto. Con `goteo` manda una letra más por segundo, sin terminar nunca.
fn hasta_que_corte(puerto: u16, pedido: &str, goteo: bool) -> Option<Duration> {
    let inicio = Instant::now();
    let mut conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, puerto)).unwrap();
    conexion
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    conexion.write_all(pedido.as_bytes()).unwrap();
    while inicio.elapsed() < PLAZO {
        match conexion.read(&mut [0; 512]) {
            // Respondió: falta que cierre.
            Ok(1..) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if goteo {
                    // Si ya cortó, lo dice la lectura siguiente.
                    let _ = conexion.write_all(b"a");
                }
            }
            Ok(0) | Err(_) => return Some(inicio.elapsed()),
        }
    }
    None
}

/// SIGTERM, como lo manda Docker, al programa que escucha en ese puerto.
fn pedir_que_se_apague(puerto: u16) {
    let puerto = format!("PUERTO={puerto}");
    let pid = std::fs::read_dir("/proc")
        .unwrap()
        .filter_map(|entrada| entrada.unwrap().file_name().into_string().ok())
        .find(|pid| {
            let de = |archivo| std::fs::read(format!("/proc/{pid}/{archivo}")).unwrap_or_default();
            de("comm") == b"servidor\n"
                && de("environ")
                    .split(|b| *b == 0)
                    .any(|v| v == puerto.as_bytes())
        })
        .unwrap();
    let mandado = std::process::Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .unwrap();
    assert!(mandado.success());
}

/// Un pedido que no termina de llegar (mala señal o mala intención) se corta a los 10 s, y
/// tampoco impide apagar el servidor (CA-10). Si no, unas mil conexiones a medias dejan sin
/// servidor a todas las bodegas. Todo corre a la vez: la prueba dura 20 s como máximo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_pedido_a_medias_no_se_espera_para_siempre(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let abierto = programa(&prueba, "adv_a_medias");
    let mut por_apagar = programa(&prueba, "adv_apagado");
    let cabeza = "POST /v1/sesiones HTTP/1.1\r\nHost: localhost\r\n";
    let con_cuerpo = |largo: u32| {
        format!("{cabeza}Content-Type: application/json\r\nContent-Length: {largo}\r\n\r\n{{")
    };
    let cuerpo = con_cuerpo(90);
    let gigante = con_cuerpo(2_147_483_648);

    let (abiertos, apagado) = std::thread::scope(|hilos| {
        let casos = [
            ("cabecera a medias", cabeza, false),
            ("cuerpo a medias", &cuerpo, false),
            ("cuerpo de 2 GiB", &gigante, false),
            // El plazo es para el pedido entero: mandar de a poco no lo alarga.
            ("cabecera a gotas", cabeza, true),
            ("cuerpo a gotas", &cuerpo, true),
        ]
        .map(|(caso, pedido, goteo)| {
            let puerto = abierto.puerto;
            let hilo = hilos.spawn(move || hasta_que_corte(puerto, pedido, goteo));
            (caso, hilo)
        });
        // Siguen abiertas hasta después de esperar: si las soltara el celular, taparían la falla.
        let colgadas = [cabeza, &cuerpo].map(|pedido| {
            let destino = (Ipv4Addr::LOCALHOST, por_apagar.puerto);
            let mut conexion = TcpStream::connect(destino).unwrap();
            conexion.write_all(pedido.as_bytes()).unwrap();
            conexion
        });
        // Que los pedidos a medias ya estén adentro.
        std::thread::sleep(Duration::from_millis(500));
        pedir_que_se_apague(por_apagar.puerto);
        let inicio = Instant::now();
        // La ayuda espera 10 s; la segunda vuelta completa el plazo.
        let termino = por_apagar
            .esperar_que_termine()
            .or_else(|| por_apagar.esperar_que_termine());
        let apagado = termino.map(|estado| (estado.success(), inicio.elapsed()));
        drop(colgadas);
        let abiertos: Vec<_> = casos
            .into_iter()
            .filter_map(|(caso, hilo)| hilo.join().unwrap().is_none().then_some(caso))
            .collect();
        (abiertos, apagado)
    });
    let a_tiempo = matches!(apagado, Some((true, tardo)) if tardo <= PLAZO);
    assert!(
        abiertos.is_empty() && a_tiempo,
        "a los 15 s siguen abiertos {abiertos:?}; apagado: {apagado:?}"
    );
}

/// Pasa bytes entre el servidor y PostgreSQL hasta que se le pide congelarse.
fn paso_congelable(destino: u16) -> (u16, Arc<AtomicBool>) {
    let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let puerto = escucha.local_addr().unwrap().port();
    let congelado = Arc::new(AtomicBool::new(false));
    let estado = Arc::clone(&congelado);
    std::thread::spawn(move || {
        for entrada in escucha.incoming() {
            let entrada = entrada.unwrap();
            let salida = TcpStream::connect((Ipv4Addr::LOCALHOST, destino)).unwrap();
            for (mut de, mut a) in [
                (entrada.try_clone().unwrap(), salida.try_clone().unwrap()),
                (salida, entrada),
            ] {
                let estado = Arc::clone(&estado);
                std::thread::spawn(move || {
                    let mut trozo = [0; 8192];
                    while let Ok(n @ 1..) = de.read(&mut trozo) {
                        while estado.load(Ordering::SeqCst) {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        if a.write_all(&trozo[..n]).is_err() {
                            break;
                        }
                    }
                });
            }
        }
    });
    (puerto, congelado)
}

/// La base deja de contestar con las conexiones ya abiertas, unas libres y otras a mitad de
/// una consulta: todos los pedidos dan 503 en 3 segundos o menos (CA-10), y al volver, sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_base_se_congela_con_conexiones_abiertas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    sembrar_dos(&prueba).await;
    let token_c = prueba.sesion(CELULAR, DISPOSITIVO, 3).await;
    let (puerto, congelado) = paso_congelable(conexion.get_port());
    let url = |rol| {
        let base = conexion.get_database().unwrap();
        SecretString::from(format!("postgres://{rol}@127.0.0.1:{puerto}/{base}"))
    };
    let base = Base::perezosa(&url("mb_tienda"), &url("mb_plataforma")).unwrap();
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    // Abre varias conexiones de cada grupo.
    let mut calentar = JoinSet::new();
    for _ in 0..6 {
        let app = app.clone();
        calentar.spawn(async move { listar(&app, TOKEN).await.estado });
    }
    assert_eq!(calentar.join_all().await, [200; 6]);

    let pedidos = |app: &axum::Router| {
        let token_c = token_c.clone();
        let mut pedidos = JoinSet::new();
        for caso in [
            "listar",
            "salir",
            "ingresar",
            "ingresar conocido",
            "cambiar el PIN",
            "registrar",
            "bajar productos",
            "guardar un producto",
            "ver el costo",
            "guardar con costo",
            "recibir",
            "recibir con lo pagado",
            "corregir",
            "vender",
            "vender otra",
        ] {
            let (app, token_c) = (app.clone(), token_c.clone());
            pedidos.spawn(async move {
                let inicio = Instant::now();
                let pedido = async {
                    match caso {
                        "listar" => listar(&app, TOKEN).await,
                        "salir" => salir(&app, TOKEN_B).await,
                        "ingresar" => ingresar(&app, CELULAR, PIN).await,
                        "ingresar conocido" => {
                            ingresar_con_pase(&app, CELULAR, PIN, &token_c).await
                        }
                        "cambiar el PIN" => cambiar_pin(&app, &token_c, PIN, "480219").await,
                        "bajar productos" => {
                            let ruta = "/v1/productos?desde=0";
                            pedir(&app, "GET", ruta, Some(TOKEN), None).await
                        }
                        "guardar un producto" => guardar(&app, TOKEN, PRODUCTO, leche()).await,
                        "ver el costo" => ver_con_costo(&app, TOKEN, 1).await,
                        "guardar con costo" => {
                            guardar_con_costo(&app, TOKEN, 1, leche(), Some(380)).await
                        }
                        "recibir" => recibir(&app, TOKEN, 1, llegada(1, 50)).await,
                        "recibir con lo pagado" => {
                            let cuerpo = compra(llegada(1, 50), Some(1000), None);
                            comprar(&app, TOKEN, 2, cuerpo).await
                        }
                        "corregir" => corregir(&app, TOKEN, 1, correccion(1, 0, 40, None)).await,
                        "vender" | "vender otra" => {
                            let cuerpo = venta(&[linea(1, 1, 380)], yape(), 380);
                            vender(&app, TOKEN, u32::from(caso == "vender"), cuerpo).await
                        }
                        _ => {
                            let id = "0b0de6a0-0000-4000-8000-00000000000c";
                            registrar(&app, id, registro("Nueva", "900480319", PIN)).await
                        }
                    }
                    .estado
                };
                let estado = tokio::time::timeout(Duration::from_secs(12), pedido).await;
                (caso, estado.unwrap_or(0), inicio.elapsed())
            });
        }
        pedidos
    };
    let comprobar = |cuando: &str, vistos: Vec<(&str, u16, Duration)>| {
        let malos: Vec<_> = vistos
            .into_iter()
            .filter(|(_, estado, tardo)| *estado != 503 || *tardo > Duration::from_secs(3))
            .collect();
        (!malos.is_empty()).then(|| format!("{cuando}: {malos:?}"))
    };
    congelado.store(true, Ordering::SeqCst);
    let libres = comprobar("conexiones libres", pedidos(&app).join_all().await);
    congelado.store(false, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(listar(&app, TOKEN).await.estado, 200);

    // Un candado los deja a mitad de la consulta; ahí se congela.
    let mut candado = prueba.admin.begin().await.unwrap();
    sqlx::raw_sql(
        "LOCK TABLE bodegas, usuarios, sesiones, productos, intentos_ingreso, bitacora,
                    movimientos_stock, costos, compras, ventas, venta_lineas
           IN ACCESS EXCLUSIVE MODE",
    )
    .execute(&mut *candado)
    .await
    .unwrap();
    let en_curso = pedidos(&app);
    tokio::time::sleep(Duration::from_millis(500)).await;
    congelado.store(true, Ordering::SeqCst);
    candado.rollback().await.unwrap();
    let en_curso = comprobar("a mitad de una consulta", en_curso.join_all().await);
    congelado.store(false, Ordering::SeqCst);
    let fallas: Vec<_> = [libres, en_curso].into_iter().flatten().collect();
    assert!(fallas.is_empty(), "{fallas:#?}");
}

/// El teléfono corta la conexión en cualquier punto del registro, o al guardar un producto:
/// repetirlo siempre entra, y queda una bodega entera con un solo producto y su anotación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_el_registro_a_la_mitad_no_deja_media_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for n in 0..40u64 {
        let bodega = format!("0b0de6a0-0000-4000-8000-0000000001{n:02}");
        let celular = format!("9004803{n:02}");
        // Cada registro con su dirección: son más de los 10 que se aceptan de una.
        let app = desde(&app, &format!("198.51.100.{n}"));
        let pedido = registrar(&app, &bodega, registro("Bodega", &celular, PIN));
        let _ = tokio::time::timeout(Duration::from_millis(15 + n), pedido).await;
        let r = registrar(&app, &bodega, registro("Bodega", &celular, PIN)).await;
        assert!(matches!(r.estado, 200 | 201), "{n}: {}", r.texto);
        let token = r.token(r.estado);
        let cortado = guardar(&app, &token, PRODUCTO, datos(None, "Pan inventado", 30));
        let _ = tokio::time::timeout(Duration::from_micros(250 * n), cortado).await;
        let r = guardar(&app, &token, PRODUCTO, datos(None, "Pan inventado", 30)).await;
        assert!(matches!(r.estado, 200 | 201), "{n}: {}", r.texto);
        let hay = prueba
            .filas(&format!(
                "SELECT concat_ws('/', (SELECT count(*) FROM usuarios WHERE bodega_id = b.id),
                                  (SELECT count(*) FROM productos WHERE bodega_id = b.id),
                                  (SELECT count(*) FROM bitacora WHERE bodega_id = b.id
                                      AND accion = 'producto_creado'),
                                  b.version, b.codigos_propios)
                   FROM bodegas b WHERE id = '{bodega}'"
            ))
            .await;
        assert_eq!(hay, ["1/1/1/1/1"], "{n}");
    }
}

/// Caracteres que no se ven, o que dan vuelta a lo que sigue: desde la 004 las marcas se quitan
/// y los rellenos coreanos pasan a espacio (`valores.md`, «Nombre del producto»). Lo guardado
/// nunca los lleva, y un nombre que queda vacío no sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_nombre_invisible_o_dado_vuelta_queda_limpio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let cuarenta = "n".repeat(40);
    let mut casos = vec![(format!("\u{200b}{cuarenta}\u{202e}"), cuarenta)];
    let mut mal = Vec::new();
    for (c, en_medio) in [
        ('\u{115f}', "Bodega Rosa"),
        ('\u{1160}', "Bodega Rosa"),
        ('\u{3164}', "Bodega Rosa"),
        ('\u{ffa0}', "Bodega Rosa"),
        ('\u{200b}', "Bodega Rosa"),
        ('\u{202e}', "Bodega Rosa"),
        ('\u{2066}', "Bodega Rosa"),
    ] {
        let solo = registrar(&app, BODEGA, registro(&c.to_string(), CELULAR, PIN)).await;
        if solo.par() != NOMBRE_INVALIDO {
            mal.push((c.to_string(), solo.estado, solo.texto));
        }
        casos.push((format!("Bodega {c}Rosa"), en_medio.to_owned()));
        casos.push((format!("Bodega{c}"), "Bodega".to_owned()));
    }
    assert_eq!(prueba.cuentas().await, [0, 0, 0]);
    for (n, (nombre, queda)) in casos.iter().enumerate() {
        // Cada uno con su bodega, su celular y su conexión: aquí no se prueban los topes.
        let app = desde(&app, &format!("198.51.100.{n}"));
        let bodega = format!("0b0de6a0-0000-4000-8000-0000000001{n:02}");
        let cuerpo = registro(nombre, &format!("9004804{n:02}"), PIN);
        let r = registrar(&app, &bodega, cuerpo).await;
        let guardado = prueba
            .filas(&format!("SELECT nombre FROM bodegas WHERE id = '{bodega}'"))
            .await;
        if r.estado != 201
            || r.json(201)["bodega"]["nombre"] != **queda
            || guardado != [queda.as_str()]
        {
            mal.push((nombre.clone(), r.estado, r.texto));
        }
    }
    assert!(mal.is_empty(), "{mal:#?}");
}

/// Un número copiado de los contactos trae marcas invisibles y guiones que no son `-`: es el
/// mismo celular al registrarse y al ingresar, y se guardan solo sus 9 cifras.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_celular_pegado_de_los_contactos_sirve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut mal = Vec::new();
    for (n, celular) in [
        "\u{202a}+51 900 480 317\u{202c}",
        "\u{202b}900480317\u{202c}",
        "\u{200e}900480317",
        "+51\u{200e} 900480317\u{200e}",
        "900\u{2011}480\u{2011}317",
        "900–480–317",
        "\u{202a}51900\u{2011}480–317\u{202c}",
    ]
    .into_iter()
    .enumerate()
    {
        // La bitácora no deja vaciar, pero se va con su bodega.
        prueba.sql("DELETE FROM bodegas").await;
        let bodega = format!("0b0de6a0-0000-4000-8000-00000000010{n}");
        let alta = registrar(&app, &bodega, registro("Bodega", celular, PIN)).await;
        let guardado = prueba.filas("SELECT celular FROM usuarios").await;
        let pegado = ingresar(&app, celular, PIN).await;
        let escrito = ingresar(&app, CELULAR, PIN).await;
        let estados = [alta.estado, pegado.estado, escrito.estado];
        if estados != [201; 3] || guardado != [CELULAR] {
            mal.push((celular, estados, guardado));
        }
    }
    assert!(mal.is_empty(), "{mal:#?}");
}
