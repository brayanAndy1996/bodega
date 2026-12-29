//! Escenarios de la spec 002, contra las rutas, una base real y el programa: cada uno junta
//! varios criterios, como en un día real.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use datos::Base;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::task::JoinSet;
use uuid::Uuid;

type R<T = ()> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Identificadores fijos: hacen legible una falla.
fn id(numero: u128) -> Uuid {
    Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0000 + numero)
}

struct Montaje {
    rutas: Router,
    prueba: Prueba,
    grupos: [PgPool; 2],
}

trait Comprobar {
    fn es_error(&self, fallo: Fallo, caso: &str);
    /// Token de una sesión recién abierta, tras comprobar estado, bodega y forma.
    fn abierta(&self, estado: u16, bodega: Uuid, nombre: &str, caso: &str) -> String;
}

impl Comprobar for Respuesta {
    #[track_caller]
    fn es_error(&self, fallo: Fallo, caso: &str) {
        assert_eq!(self.par(), fallo, "{caso}");
    }

    #[track_caller]
    fn abierta(&self, estado: u16, bodega: Uuid, nombre: &str, caso: &str) -> String {
        let cuerpo = self.json(estado);
        assert_eq!(
            cuerpo["bodega"],
            json!({"id": bodega.to_string(), "nombre": nombre}),
            "{caso}"
        );
        let token = cuerpo["token"].as_str().unwrap().to_owned();
        assert!(
            token.len() == 64
                && token
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "{caso}: forma del token"
        );
        token
    }
}

/// Como `Prueba::servidor`, pero eligiendo cuántas conexiones tiene `mb_tienda`.
fn montar(admin: &PgPool, conexiones_tienda: u32) -> R<Montaje> {
    let opciones = admin.connect_options();
    let grupo = |rol: &str, conexiones| {
        PgPoolOptions::new()
            .max_connections(conexiones)
            .connect_lazy_with(opciones.as_ref().clone().username(rol))
    };
    let tienda = grupo("mb_tienda", conexiones_tienda);
    let plataforma = grupo("mb_plataforma", 8);
    let base = Base::desde_grupos(tienda.clone(), plataforma.clone());
    Ok(Montaje {
        rutas: servidor::rutas(base, ajustes(CLAVE))?,
        prueba: Prueba::nueva(opciones.as_ref().clone()),
        grupos: [tienda, plataforma],
    })
}

/// Como el de `comun`, pero desde el celular que se diga.
fn registro(nombre: &str, celular: &str, pin: &str, dispositivo: Uuid) -> Value {
    json!({"nombre": nombre, "celular": celular, "pin": pin, "dispositivo": dispositivo})
}

impl Montaje {
    async fn registrar(&self, bodega: Uuid, cuerpo: Value) -> Respuesta {
        comun::registrar(&self.rutas, &bodega.to_string(), cuerpo).await
    }

    async fn ingresar(&self, celular: &str, pin: &str, dispositivo: Uuid) -> Respuesta {
        let cuerpo = json!({"celular": celular, "pin": pin, "dispositivo": dispositivo});
        pedir(&self.rutas, "POST", "/v1/sesiones", None, Some(cuerpo)).await
    }

    async fn listar(&self, token: &str) -> Respuesta {
        comun::listar(&self.rutas, token).await
    }

    async fn salir(&self, token: &str) -> Respuesta {
        comun::salir(&self.rutas, token).await
    }

    async fn foto(&self, bodega: Uuid) -> Vec<String> {
        self.prueba.foto(Some(&bodega.to_string())).await
    }

    /// Nombres de los productos que ve una sesión abierta.
    async fn nombres(&self, token: &str, caso: &str) -> R<Vec<String>> {
        let respuesta = self.listar(token).await;
        assert_eq!(respuesta.estado, 200, "{caso}: {}", respuesta.texto);
        let cuerpo = respuesta.json(200);
        let productos = cuerpo["productos"].as_array().ok_or("sin productos")?;
        Ok(productos
            .iter()
            .map(|p| p["nombre"].as_str().unwrap_or_default().to_owned())
            .collect())
    }

    /// Un producto puesto en la base, con un código de fábrica inventado.
    async fn producto(&self, bodega: Uuid, codigo: &str, nombre: &str, por: &str, precio: i64) {
        static SIGUIENTE: AtomicU32 = AtomicU32::new(0);
        let numero = 10_000 + u128::from(SIGUIENTE.fetch_add(1, Ordering::Relaxed));
        let (bodega, id) = (bodega.to_string(), id(numero).to_string());
        self.prueba
            .producto(&bodega, &id, codigo, nombre, por, precio)
            .await;
    }

    /// Cuántas filas hay de bodegas, usuarios, sesiones y productos.
    async fn filas(&self) -> R<(i64, i64, i64, i64)> {
        Ok(sqlx::query_as(
            "SELECT (SELECT count(*) FROM bodegas), (SELECT count(*) FROM usuarios),
                    (SELECT count(*) FROM sesiones), (SELECT count(*) FROM productos)",
        )
        .fetch_one(&self.prueba.admin)
        .await?)
    }

    async fn cerrar(self) {
        for grupo in &self.grupos {
            grupo.close().await;
        }
    }
}

/// CA-1, CA-2, CA-3, CA-4, CA-6, CA-10 y CA-12, en el orden en que le pasan a una persona.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn formulario_corregido_y_mala_senal(admin: PgPool) -> R {
    let m = montar(&admin, 4)?;
    let (vecina, mia, otra) = (id(1), id(2), id(3));
    let (equipo, tableta) = (id(101), id(102));
    m.registrar(
        vecina,
        registro("Bodega vecina", "987654321", "135790", id(100)),
    )
    .await
    .abierta(201, vecina, "Bodega vecina", "vecina");
    m.producto(vecina, "96385074", "Galleta vecina", "unidad", 100)
        .await;
    let antes = m.filas().await?;
    assert_eq!(antes, (1, 1, 1, 1));

    // Corrige de a uno; siempre se informa el primer error y nada queda guardado.
    let nombre = "  Bodega   inventada  ";
    let ene = "ñ".repeat(41);
    let pasos = [
        ("¡!", "887654321", "123456", NOMBRE_INVALIDO),
        (ene.as_str(), "987654321", "12345", NOMBRE_INVALIDO),
        (nombre, "887654321", "12345", CELULAR_INVALIDO),
        (nombre, "0051987654321", "123456", CELULAR_INVALIDO),
        (nombre, "987 654 321", "12345", PIN_INVALIDO),
        (nombre, "987 654 321", "١٢٣٤٥٦", PIN_INVALIDO),
        (nombre, "987 654 321", "480216 ", PIN_INVALIDO),
        (nombre, "987 654 321", "654321", PIN_FACIL),
        (nombre, "987 654 321", "480216", CELULAR_REGISTRADO),
        (nombre, "+51 900.480-317", "480317", PIN_FACIL),
    ];
    for (paso, (nombre, celular, pin, error)) in pasos.into_iter().enumerate() {
        m.registrar(mia, registro(nombre, celular, pin, equipo))
            .await
            .es_error(error, &format!("paso {paso}"));
    }
    // El 400 va antes que cualquier 422.
    let sin_equipo = json!({"nombre": "¡!", "celular": "1", "pin": "1"});
    let pin_numero = json!({"nombre": "¡!", "celular": "1", "pin": 480_216, "dispositivo": equipo});
    let enorme = registro(&"n".repeat(17_000), "1", "1", equipo);
    for (caso, cuerpo) in [
        ("sin dispositivo", sin_equipo),
        ("PIN como número", pin_numero),
        ("más de 16 KiB", enorme),
    ] {
        m.registrar(mia, cuerpo)
            .await
            .es_error(PEDIDO_INVALIDO, caso);
    }
    pedir(
        &m.rutas,
        "PUT",
        "/v1/bodegas/900480317",
        None,
        Some(registro("¡!", "1", "1", equipo)),
    )
    .await
    .es_error(PEDIDO_INVALIDO, "bodega que no es un identificador");
    assert_eq!(m.filas().await?, antes, "los intentos no guardan nada");

    // Se crea, pero la respuesta «se pierde»: 10 días después reintenta cuatro veces a la vez.
    let primero = m
        .registrar(mia, registro(nombre, "+51 900 480 317", "480216", equipo))
        .await
        .abierta(201, mia, "Bodega inventada", "registro");
    let bien: bool = sqlx::query_scalar(
        "SELECT plan = 'negocio' AND pago_hasta IS NULL AND prueba_hasta AT TIME ZONE 'America/Lima'
                = ((creada_en AT TIME ZONE 'America/Lima')::date + 16)::timestamp
         FROM bodegas WHERE id = $1",
    )
    .bind(mia)
    .fetch_one(&m.prueba.admin)
    .await?;
    assert!(bien, "plan y fin de la prueba");
    sqlx::query(
        "UPDATE bodegas SET creada_en = creada_en - interval '10 days',
                prueba_hasta = prueba_hasta - interval '10 days' WHERE id = $1",
    )
    .bind(mia)
    .execute(&m.prueba.admin)
    .await?;
    let prueba = "SELECT prueba_hasta::text FROM bodegas WHERE id = $1";
    let hasta: String = sqlx::query_scalar(prueba)
        .bind(mia)
        .fetch_one(&m.prueba.admin)
        .await?;

    // Cada uno llega de otra conexión: los de una misma pasan de uno en uno.
    let mut juntos = JoinSet::new();
    for (n, celular) in [
        "+51 900 480 317",
        "900480317",
        "51900480317",
        "(900) 480-317",
    ]
    .into_iter()
    .enumerate()
    {
        let rutas = desde(&m.rutas, &format!("198.18.0.{}", n + 1));
        let ruta = format!("/v1/bodegas/{mia}");
        let cuerpo = registro(nombre, celular, "480216", equipo);
        juntos.spawn(async move { pedir(&rutas, "PUT", &ruta, None, Some(cuerpo)).await });
    }
    let mut tokens = vec![primero.clone()];
    while let Some(respuesta) = juntos.join_next().await {
        tokens.push(respuesta?.abierta(200, mia, "Bodega inventada", "reintento"));
    }
    let despues: String = sqlx::query_scalar(prueba)
        .bind(mia)
        .fetch_one(&m.prueba.admin)
        .await?;
    assert_eq!(despues, hasta, "reintentar no alarga la prueba gratis");

    // Cambia el nombre: la app usa otro identificador, y el celular ya está tomado.
    m.registrar(
        otra,
        registro("Bodega cambiada", "900480317", "480216", equipo),
    )
    .await
    .es_error(CELULAR_REGISTRADO, "otro identificador");

    // «Ya tengo cuenta», desde otro equipo.
    m.ingresar("900480317", "123456", tableta).await.es_error(
        CREDENCIALES_INVALIDAS,
        "un PIN fácil al ingresar es solo un PIN errado",
    );
    m.ingresar("887654321", "12345", tableta).await.es_error(
        CELULAR_INVALIDO,
        "al ingresar, el celular va antes que el PIN",
    );
    tokens.push(
        m.ingresar("(+51) 900 480 317", "480216", tableta)
            .await
            .abierta(201, mia, "Bodega inventada", "ingreso"),
    );
    let mut unicos = tokens.clone();
    unicos.sort();
    unicos.dedup();
    assert_eq!(unicos.len(), 6, "cada sesión tiene su token");

    // Ya adentro, crea su primer producto.
    let id_leche = id(800).to_string();
    let creado = guardar(&m.rutas, &tokens[0], &id_leche, leche()).await;
    assert_eq!(creado.estado, 201, "{}", creado.texto);
    let lista = json!({"productos": [{
        "id": id_leche, "codigo": "7751271021975", "nombre": "Leche Gloria 400 g",
        "se_vende_por": "unidad", "precio": 450, "stock": 0, "contado": false, "version": 1,
        "edicion": 1
    }], "hay_mas": false, "solo_ver": false});
    for token in &tokens {
        let respuesta = m.listar(token).await;
        assert_eq!(
            respuesta.json(200),
            lista,
            "la misma lista en todas las sesiones"
        );
    }

    // Salir cierra esa sesión y ninguna otra; volver a registrarse no la revive.
    let salida = m.salir(&primero).await;
    assert_eq!((salida.estado, salida.texto.as_str()), (204, ""));
    m.salir(&primero)
        .await
        .es_error(SESION_CERRADA, "salir dos veces");
    m.registrar(mia, registro(nombre, "900480317", "480216", equipo))
        .await
        .abierta(200, mia, "Bodega inventada", "tras salir");
    m.listar(&primero)
        .await
        .es_error(SESION_CERRADA, "la sesión cerrada no revive");
    for token in &tokens[1..] {
        assert_eq!(m.nombres(token, "las demás").await?, ["Leche Gloria 400 g"]);
    }
    let abiertas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sesiones WHERE bodega_id = $1 AND cerrada_en IS NULL",
    )
    .bind(mia)
    .fetch_one(&m.prueba.admin)
    .await?;
    assert_eq!(abiertas, 6);
    assert_eq!(m.filas().await?, (2, 2, 8, 2));
    m.cerrar().await;
    Ok(())
}

/// CA-4, CA-5, CA-6, CA-8 y CA-9: una cuenta legítima usada para llegar a otra bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_vecino_que_intenta_colarse(admin: PgPool) -> R {
    let _turno = sin_vecinos();
    // Una sola conexión para todas las bodegas: lo que quede fijado en ella se notaría.
    let m = montar(&admin, 1)?;
    let (rosa, vecino) = (id(1), id(2));
    let (equipo_rosa, equipo_vecino) = (id(101), id(102));
    let de_rosa = m
        .registrar(
            rosa,
            registro("Bodega Rosa inventada", "900480317", "480216", equipo_rosa),
        )
        .await
        .abierta(201, rosa, "Bodega Rosa inventada", "Rosa");
    let del_vecino = m
        .registrar(
            vecino,
            registro("Bodega del vecino", "987654321", "135790", equipo_vecino),
        )
        .await
        .abierta(201, vecino, "Bodega del vecino", "vecino");
    m.producto(rosa, "96385074", "Papa de Rosa", "kilo", 350)
        .await;
    m.producto(rosa, "4006381333931", "Arroz de Rosa", "unidad", 9_999_999)
        .await;
    m.producto(vecino, "01234565", "Galleta ajena", "unidad", 1)
        .await;
    let foto = m.foto(rosa).await;
    let filas = m.filas().await?;

    // Registros cruzados, siempre con la sesión del vecino puesta.
    for (caso, bodega, celular, pin) in [
        ("bodega de Rosa, mis datos", rosa, "987654321", "135790"),
        ("bodega de Rosa, celular libre", rosa, "911222333", "135790"),
        (
            "bodega de Rosa, su celular, mi PIN",
            rosa,
            "900480317",
            "135790",
        ),
        (
            "mi bodega, sus datos completos",
            vecino,
            "900480317",
            "480216",
        ),
        (
            "mi bodega, su celular, mi PIN",
            vecino,
            "900480317",
            "135790",
        ),
        (
            "bodega nueva, sus datos completos",
            id(3),
            "900480317",
            "480216",
        ),
    ] {
        pedir(
            &m.rutas,
            "PUT",
            &format!("/v1/bodegas/{bodega}"),
            Some(&del_vecino),
            Some(registro("Bodega del vecino", celular, pin, equipo_rosa)),
        )
        .await
        .es_error(CELULAR_REGISTRADO, caso);
    }

    // Los PIN de cada uno no sirven en la cuenta del otro, y no se distingue de no tener cuenta.
    let sin_cuenta = m.ingresar("911222333", "480216", equipo_rosa).await;
    sin_cuenta.es_error(CREDENCIALES_INVALIDAS, "sin cuenta");
    for (celular, pin) in [("900480317", "135790"), ("987654321", "480216")] {
        let respuesta = m.ingresar(celular, pin, equipo_rosa).await;
        assert_eq!(respuesta.estado, 401);
        assert_eq!(respuesta.texto, sin_cuenta.texto, "byte por byte");
    }

    // Con una copia de la base tampoco se entra: ni la huella ni el hash sirven.
    let (huella, hash): (String, String) = sqlx::query_as(
        "SELECT encode(s.huella, 'hex'), u.pin_hash
         FROM sesiones s JOIN usuarios u ON u.bodega_id = s.bodega_id WHERE s.bodega_id = $1",
    )
    .bind(rosa)
    .fetch_one(&m.prueba.admin)
    .await?;
    m.ingresar("900480317", &hash, equipo_rosa)
        .await
        .es_error(PIN_INVALIDO, "el hash como PIN");
    for (caso, token) in [
        ("huella como token", huella),
        ("en mayúsculas", de_rosa.to_uppercase()),
        ("con una cifra más", format!("{de_rosa}0")),
        ("con una cifra menos", de_rosa[..63].to_owned()),
        ("dos tokens", format!("{del_vecino},{de_rosa}")),
        ("identificador de Rosa", rosa.to_string()),
        ("vacío", String::new()),
    ] {
        m.listar(&token).await.es_error(SESION_CERRADA, caso);
        m.salir(&token).await.es_error(SESION_CERRADA, caso);
    }

    // Su propia cuenta desde el celular de Rosa, pidiendo la bodega de Rosa en la dirección.
    let con_su_equipo = m
        .ingresar("987654321", "135790", equipo_rosa)
        .await
        .abierta(201, vecino, "Bodega del vecino", "dispositivo ajeno");
    let ruta = format!("/v1/productos?bodega_id={rosa}&bodega={rosa}");
    let cuerpo = json!({"bodega_id": rosa});
    let respuesta = pedir(&m.rutas, "GET", &ruta, Some(&con_su_equipo), Some(cuerpo)).await;
    assert!(
        !respuesta.texto.contains("Rosa") && !respuesta.texto.contains(&rosa.to_string()),
        "{}",
        respuesta.texto
    );

    // Pedidos alternados sobre la única conexión, con salidas del vecino por el medio.
    let mut juntos = JoinSet::new();
    for vuelta in 0..40 {
        let rutas = m.rutas.clone();
        let es_rosa = vuelta % 2 == 0;
        let token = if es_rosa { &de_rosa } else { &del_vecino }.clone();
        juntos.spawn(async move {
            let respuesta = pedir(&rutas, "GET", "/v1/productos", Some(&token), None).await;
            (es_rosa, respuesta)
        });
        if vuelta == 20 {
            assert_eq!(m.salir(&con_su_equipo).await.estado, 204);
        }
    }
    while let Some(resultado) = juntos.join_next().await {
        let (es_rosa, respuesta) = resultado?;
        let vistos: Vec<Value> = respuesta.json(200)["productos"]
            .as_array()
            .ok_or("sin productos")?
            .iter()
            .map(|p| json!([p["nombre"], p["se_vende_por"], p["precio"]]))
            .collect();
        let esperados = if es_rosa {
            vec![
                json!(["Papa de Rosa", "kilo", 350]),
                json!(["Arroz de Rosa", "unidad", 9_999_999]),
            ]
        } else {
            vec![json!(["Galleta ajena", "unidad", 1])]
        };
        assert_eq!(vistos, esperados, "cada sesión ve solo su bodega");
    }

    assert_eq!(m.foto(rosa).await, foto, "nada de Rosa cambió");
    let (bodegas, usuarios, sesiones, productos) = filas;
    assert_eq!(
        m.filas().await?,
        (bodegas, usuarios, sesiones + 1, productos),
        "solo se agregó la sesión del vecino"
    );
    m.cerrar().await;
    Ok(())
}

/// CA-3, CA-4, CA-7 y CA-12: dos familias con el mismo PIN se cruzan en el mismo segundo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn registros_cruzados_en_el_mismo_segundo(admin: PgPool) -> R {
    let _turno = sin_vecinos();
    let m = montar(&admin, 8)?;
    const RONDAS: usize = 5;
    for ronda in 0..RONDAS {
        let base = 10 * (ronda as u128 + 1);
        let bodegas = [id(base), id(base + 1)];
        let celulares = [format!("91234{ronda}706"), format!("91234{ronda}807")];
        // Las cuatro parejas, cada una dos veces, todas a la vez. Cada pedido llega de otra
        // conexión: los de una misma pasan de uno en uno y no se cruzarían.
        let mut juntos = JoinSet::new();
        for pedido in 0..8 {
            let (bodega, celular) = (pedido % 2, (pedido / 2) % 2);
            let rutas = desde(&m.rutas, &format!("198.18.{ronda}.{}", pedido + 1));
            let ruta = format!("/v1/bodegas/{}", bodegas[bodega]);
            let nombre = format!("Bodega {bodega}{celular}");
            let cuerpo = registro(
                &nombre,
                &celulares[celular],
                "480216",
                id(500 + pedido as u128),
            );
            juntos.spawn(async move {
                let respuesta = pedir(&rutas, "PUT", &ruta, None, Some(cuerpo)).await;
                (bodega, celular, nombre, respuesta)
            });
        }
        let (mut creadas, mut repetidas, mut rechazadas) = (vec![], vec![], 0);
        while let Some(resultado) = juntos.join_next().await {
            let (bodega, celular, nombre, respuesta) = resultado?;
            if respuesta.estado == 409 {
                respuesta.es_error(CELULAR_REGISTRADO, "pareja que perdió");
                rechazadas += 1;
                continue;
            }
            let estado = if respuesta.estado == 201 { 201 } else { 200 };
            let token = respuesta.abierta(estado, bodegas[bodega], &nombre, "pareja que ganó");
            // La que ganó estrena su producto; la repetida manda lo mismo y ve ese y ninguno más.
            let suyo = format!("Producto de {nombre}");
            let cuerpo = datos(None, &suyo, 450);
            let id_producto = id(800 + bodega as u128).to_string();
            let guardado = guardar(&m.rutas, &token, &id_producto, cuerpo).await;
            assert!(
                matches!(guardado.estado, 200 | 201),
                "{nombre}: {}",
                guardado.texto
            );
            assert_eq!(m.nombres(&token, &nombre).await?, [suyo]);
            let lista = if estado == 201 {
                &mut creadas
            } else {
                &mut repetidas
            };
            lista.push((bodega, celular));
        }
        creadas.sort_unstable();
        repetidas.sort_unstable();
        assert_eq!(rechazadas, 4, "ronda {ronda}");
        assert!(
            creadas == [(0, 0), (1, 1)] || creadas == [(0, 1), (1, 0)],
            "cada bodega con un solo celular: {creadas:?}"
        );
        assert_eq!(repetidas, creadas, "la repetida entra a la misma bodega");
        for (bodega, celular) in creadas {
            m.ingresar(&celulares[celular], "480216", id(600))
                .await
                .abierta(
                    201,
                    bodegas[bodega],
                    &format!("Bodega {bodega}{celular}"),
                    "ingreso tras el cruce",
                );
        }
    }
    let rondas = i64::try_from(RONDAS)?;
    assert_eq!(
        m.filas().await?,
        (2 * rondas, 2 * rondas, 6 * rondas, 2 * rondas),
        "los que perdieron no dejaron nada"
    );
    let (hashes, con_parametros): (i64, i64) = sqlx::query_as(
        "SELECT count(DISTINCT pin_hash),
                count(*) FILTER (WHERE starts_with(pin_hash, '$argon2id$v=19$m=19456,t=2,p=1$'))
         FROM usuarios",
    )
    .fetch_one(&m.prueba.admin)
    .await?;
    assert_eq!(
        (hashes, con_parametros),
        (2 * rondas, 2 * rondas),
        "el mismo PIN nunca da el mismo hash"
    );

    // Un mismo identificador con cuatro celulares: a quien pierde le queda libre el suyo.
    let disputada = id(900);
    let mut juntos = JoinSet::new();
    for numero in 0..4_u128 {
        let rutas = desde(&m.rutas, &format!("198.18.100.{}", numero + 1));
        let ruta = format!("/v1/bodegas/{disputada}");
        let celular = format!("92345678{numero}");
        let cuerpo = registro("Bodega disputada", &celular, "480216", id(700));
        juntos.spawn(async move {
            let respuesta = pedir(&rutas, "PUT", &ruta, None, Some(cuerpo)).await;
            (numero, celular, respuesta)
        });
    }
    let mut perdieron = vec![];
    while let Some(resultado) = juntos.join_next().await {
        let (numero, celular, respuesta) = resultado?;
        if respuesta.estado == 201 {
            respuesta.abierta(201, disputada, "Bodega disputada", "ganador");
        } else {
            respuesta.es_error(CELULAR_REGISTRADO, "disputa");
            perdieron.push((numero, celular));
        }
    }
    assert_eq!(perdieron.len(), 3);
    for (numero, celular) in perdieron {
        m.ingresar(&celular, "480216", id(700))
            .await
            .es_error(CREDENCIALES_INVALIDAS, "quien perdió no tiene cuenta");
        let propia = id(901 + numero);
        m.registrar(
            propia,
            registro("Bodega propia", &celular, "480216", id(700)),
        )
        .await
        .abierta(201, propia, "Bodega propia", "celular que quedó libre");
    }
    m.cerrar().await;
    Ok(())
}

/// CA-3 a CA-6 y CA-8: sesiones que envejecen y un número que pasa a otra persona.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_numero_que_cambio_de_duena(admin: PgPool) -> R {
    let m = montar(&admin, 4)?;
    let (rosa, nueva) = (id(1), id(2));
    let alta = registro("Bodega de Rosa", "900480317", "480216", id(101));
    let diario = m
        .registrar(rosa, alta.clone())
        .await
        .abierta(201, rosa, "Bodega de Rosa", "Rosa");
    let mut sesiones = vec![];
    for equipo in [102, 103] {
        sesiones.push(m.ingresar("900480317", "480216", id(equipo)).await.abierta(
            201,
            rosa,
            "Bodega de Rosa",
            "otro equipo",
        ));
    }
    let (cajon, reciente) = (sesiones[0].clone(), sesiones[1].clone());
    m.producto(rosa, "96385074", "Fideos de Rosa", "unidad", 280)
        .await;

    let envejecer = async |equipo: u128, tiempo: &str| -> R {
        sqlx::query(
            "UPDATE sesiones SET creada_en = now() - interval '200 days',
                    usada_en = now() - $2::text::interval WHERE dispositivo = $1",
        )
        .bind(id(equipo))
        .bind(tiempo)
        .execute(&m.prueba.admin)
        .await?;
        Ok(())
    };
    // Fila completa y la transacción que la escribió: delata hasta una escritura sin cambios.
    let fila = async |equipo: u128| -> R<String> {
        Ok(sqlx::query_scalar(
            "SELECT s.xmin::text || s::text FROM sesiones s WHERE dispositivo = $1",
        )
        .bind(id(equipo))
        .fetch_one(&m.prueba.admin)
        .await?)
    };
    envejecer(101, "89 days").await?;
    envejecer(102, "90 days").await?;
    envejecer(103, "9 minutes").await?;
    let reciente_antes = fila(103).await?;

    // Dos veces 89 días: cuenta desde el último uso, no desde que se abrió.
    for vuelta in ["primera", "segunda"] {
        assert_eq!(m.nombres(&diario, vuelta).await?, ["Fideos de Rosa"]);
        let renovada: bool = sqlx::query_scalar(
            "SELECT usada_en > now() - interval '1 minute' FROM sesiones WHERE dispositivo = $1",
        )
        .bind(id(101))
        .fetch_one(&m.prueba.admin)
        .await?;
        assert!(renovada, "{vuelta}: se renueva");
        envejecer(101, "89 days").await?;
    }
    m.listar(&cajon)
        .await
        .es_error(SESION_CERRADA, "90 días en un cajón");
    m.salir(&cajon)
        .await
        .es_error(SESION_CERRADA, "salir de una sesión vencida");

    // Volver a entrar en ese mismo equipo no revive la sesión vieja ni toca las demás.
    let devuelta = m.ingresar("900480317", "480216", id(102)).await.abierta(
        201,
        rosa,
        "Bodega de Rosa",
        "de nuevo en el mismo equipo",
    );
    m.listar(&cajon)
        .await
        .es_error(SESION_CERRADA, "la vencida sigue vencida");
    for _ in 0..3 {
        assert_eq!(m.nombres(&reciente, "reciente").await?, ["Fideos de Rosa"]);
    }
    assert_eq!(
        fila(103).await?,
        reciente_antes,
        "usada hace menos de 10 minutos: no se escribe"
    );

    // Rosa deja de estar activa: caen todas sus sesiones y el ingreso no dice por qué.
    sqlx::query("UPDATE usuarios SET activo = false WHERE bodega_id = $1")
        .bind(rosa)
        .execute(&m.prueba.admin)
        .await?;
    for token in [&diario, &reciente, &devuelta] {
        m.listar(token)
            .await
            .es_error(SESION_CERRADA, "lista de una persona inactiva");
        m.salir(token)
            .await
            .es_error(SESION_CERRADA, "salida de una persona inactiva");
    }
    let sin_cuenta = m.ingresar("911222333", "480216", id(104)).await;
    let inactiva = m.ingresar("900480317", "480216", id(104)).await;
    inactiva.es_error(CREDENCIALES_INVALIDAS, "persona inactiva");
    assert_eq!(inactiva.texto, sin_cuenta.texto);
    let foto = m.foto(rosa).await;
    let repetido = m.registrar(rosa, alta.clone()).await;
    assert!(
        (400..500).contains(&repetido.estado) && !repetido.texto.contains("token"),
        "repetir el registro no es una puerta trasera: {} {}",
        repetido.estado,
        repetido.texto
    );
    assert_eq!(m.foto(rosa).await, foto);

    // El número pasa a otra persona, que elige por casualidad el mismo PIN.
    let de_nueva = m
        .registrar(
            nueva,
            registro("Bodega nueva", "+51 900 480 317", "480216", id(201)),
        )
        .await
        .abierta(201, nueva, "Bodega nueva", "el número quedó libre");
    assert!(m.nombres(&de_nueva, "empieza vacía").await?.is_empty());
    m.producto(nueva, "96385074", "Jabón nuevo", "unidad", 320)
        .await;
    let entrada = m.ingresar("900480317", "480216", id(101)).await.abierta(
        201,
        nueva,
        "Bodega nueva",
        "desde el equipo de Rosa",
    );
    assert_eq!(m.nombres(&entrada, "la nueva").await?, ["Jabón nuevo"]);
    m.registrar(rosa, alta)
        .await
        .es_error(CELULAR_REGISTRADO, "la bodega vieja con el número de otra");
    for token in [&diario, &cajon, &reciente, &devuelta] {
        m.listar(token)
            .await
            .es_error(SESION_CERRADA, "las sesiones de Rosa no heredan nada");
    }
    assert_eq!(m.foto(rosa).await, foto, "lo de Rosa sigue igual");
    m.cerrar().await;
    Ok(())
}

/// Deja la base sin conexiones para los roles del servidor, o las devuelve.
async fn base_disponible(admin: &PgPool, disponible: bool) -> R {
    let opciones = admin.connect_options();
    let base = opciones.get_database().ok_or("sin nombre de base")?;
    let limite = if disponible { -1 } else { 0 };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "ALTER DATABASE \"{base}\" CONNECTION LIMIT {limite}"
    )))
    .execute(admin)
    .await?;
    if !disponible {
        sqlx::query(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity
             WHERE datname = current_database() AND usename IN ('mb_tienda', 'mb_plataforma')",
        )
        .execute(admin)
        .await?;
    }
    Ok(())
}

/// Espera hasta que `/v1/salud` dé 200.
fn esperar_salud(servidor: &mut Programa) {
    servidor.esperar_que_escuche();
    let limite = Instant::now() + Duration::from_secs(20);
    while servidor.pedir("GET", "/v1/salud", None, None).estado != 200 {
        assert!(Instant::now() < limite, "la base no volvió");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Un ingreso con el cuerpo tal cual, aunque no sea JSON.
fn ingresar_con_cuerpo(servidor: &Programa, cuerpo: &str) -> Respuesta {
    let mut conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, servidor.puerto)).unwrap();
    let pedido = format!(
        "POST /v1/sesiones HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{cuerpo}",
        cuerpo.len()
    );
    conexion.write_all(pedido.as_bytes()).unwrap();
    let mut respuesta = String::new();
    conexion.read_to_string(&mut respuesta).unwrap();
    let (cabeza, texto) = respuesta.split_once("\r\n\r\n").unwrap();
    Respuesta {
        estado: cabeza.split(' ').nth(1).unwrap().parse().unwrap(),
        texto: texto.to_owned(),
    }
}

/// La sesión ve su leche y nada más.
#[track_caller]
fn ve_su_leche(servidor: &Programa, token: &str, caso: &str) {
    let lista = servidor.pedir("GET", "/v1/productos", Some(token), None);
    assert_eq!(lista.estado, 200, "{caso}: {}", lista.texto);
    let productos = &lista.json(200)["productos"];
    assert_eq!(productos.as_array().unwrap().len(), 1, "{caso}");
    assert_eq!(productos[0]["nombre"], "Leche Gloria 400 g", "{caso}");
    assert_eq!(productos[0]["precio"], 450, "{caso}");
    assert_eq!(productos[0]["stock"], 0, "{caso}");
    assert_eq!(productos[0]["contado"], false, "{caso}");
}

/// CA-3, CA-4, CA-6, CA-7, CA-10, CA-11 y CA-12: un mal día del servidor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn se_cae_la_base_y_cambia_la_clave(admin: PgPool) -> R {
    const OTRA_CLAVE: &str = "otra-clave-inventada-solo-para-pruebas";
    // 31 caracteres: con el espacio y el salto del archivo parecería alcanzar.
    const CLAVE_CORTA: &str = "clave-corta-de-31-caracteres-ab";
    let _turno = sin_vecinos();
    let (de_rosa, de_otra) = (id(1), id(2));
    let prueba = Prueba::nueva(admin.connect_options().as_ref().clone());
    let lanzar = |nombre: &str, clave: &str| {
        let archivo = archivo_de_clave(&format!("{nombre}.clave"), &format!("{clave} \n"));
        Programa::arrancar(
            nombre,
            &prueba.url("mb_tienda"),
            &prueba.url("mb_plataforma"),
            &[("CLAVE_PIN_ARCHIVO", &archivo)],
        )
    };
    let registrar = |servidor: &Programa, bodega: Uuid, celular: &str, pin: &str| {
        let cuerpo = registro("Bodega inventada", celular, pin, id(101));
        servidor.pedir("PUT", &format!("/v1/bodegas/{bodega}"), None, Some(cuerpo))
    };
    let ingresar = |servidor: &Programa, celular: &str, pin: &str| {
        let cuerpo = json!({"celular": celular, "pin": pin, "dispositivo": id(101)});
        servidor.pedir("POST", "/v1/sesiones", None, Some(cuerpo))
    };

    let ruta_producto = format!("/v1/productos/{}", id(800));
    let crear_leche = |servidor: &Programa, token: &str| {
        servidor.pedir("PUT", &ruta_producto, Some(token), Some(leche()))
    };

    let mut servidor = lanzar("un-mal-dia-1", CLAVE);
    esperar_salud(&mut servidor);
    let rosa = registrar(&servidor, de_rosa, "+51 900 480 317", "480216").token(201);
    crear_leche(&servidor, &rosa).json(201);
    ve_su_leche(&servidor, &rosa, "recién creada");
    registrar(&servidor, de_otra, "900480317", "480216").es_error(CELULAR_REGISTRADO, "ocupado");
    for cuerpo in [
        r#"{"celular":"900480317","pin":"480216""#,
        r#"{"celular":"900480317","pin":"480216","dispositivo":"900480317"}"#,
        r#"{"celular":900480317,"pin":480216}"#,
    ] {
        ingresar_con_cuerpo(&servidor, cuerpo).es_error(PEDIDO_INVALIDO, cuerpo);
    }

    // Se cae la base a mitad del día: once pedidos a la vez, todos responden a tiempo.
    base_disponible(&admin, false).await?;
    let poner = |ruta: String, cuerpo| servidor.pedir("PUT", &ruta, Some(&rosa), Some(cuerpo));
    let suya = id(800);
    let llega = json!({ "producto_id": suya, "se_vende_por": "unidad", "cantidad": 50 });
    let pedidos: [(&str, &(dyn Fn() -> Respuesta + Sync)); 11] = [
        ("registro", &|| {
            registrar(&servidor, de_otra, "987654321", "135790")
        }),
        ("repetir registro", &|| {
            registrar(&servidor, de_rosa, "900480317", "480216")
        }),
        ("ingreso", &|| ingresar(&servidor, "900480317", "480216")),
        ("salida", &|| {
            servidor.pedir("DELETE", "/v1/sesiones/actual", Some(&rosa), None)
        }),
        ("lista", &|| {
            servidor.pedir("GET", "/v1/productos", Some(&rosa), None)
        }),
        ("guardar un producto", &|| {
            let mut cambio = leche();
            cambio["precio"] = json!(999);
            cambio["edicion"] = json!(1);
            servidor.pedir("PUT", &ruta_producto, Some(&rosa), Some(cambio))
        }),
        ("ver el costo", &|| {
            let ruta = format!("/v1/dueno/productos/{suya}");
            servidor.pedir("GET", &ruta, Some(&rosa), None)
        }),
        ("guardar con costo", &|| {
            let mut cambio = leche();
            cambio["edicion"] = json!(1);
            let ruta = format!("/v1/dueno/productos/{suya}");
            poner(ruta, json!({ "datos": cambio, "costo": 380 }))
        }),
        ("recibir", &|| {
            poner(format!("/v1/llegadas/{}", id(810)), llega.clone())
        }),
        ("recibir con lo pagado", &|| {
            let ruta = format!("/v1/dueno/llegadas/{}", id(811));
            poner(ruta, compra(llega.clone(), Some(1000), None))
        }),
        ("corregir", &|| {
            let ruta = format!("/v1/correcciones/{}", id(812));
            let cuerpo = json!({
                "producto_id": suya, "se_vende_por": "unidad", "habia": 0, "hay": 40
            });
            poner(ruta, cuerpo)
        }),
    ];
    let caidos = std::thread::scope(|hilos| {
        let hilos = pedidos.map(|(caso, pedido)| {
            hilos.spawn(move || {
                let inicio = Instant::now();
                (caso, pedido(), inicio.elapsed())
            })
        });
        hilos.map(|hilo| hilo.join().unwrap())
    });
    base_disponible(&admin, true).await?;
    for (caso, respuesta, tardo) in caidos {
        respuesta.es_error(NO_DISPONIBLE, caso);
        assert!(tardo <= Duration::from_secs(3), "{caso} tardó {tardo:?}");
    }

    // Vuelve la base: nada quedó a medias, y la salida que falló no cerró la sesión.
    esperar_salud(&mut servidor);
    ve_su_leche(&servidor, &rosa, "la salida fallida no cerró nada");
    // El registro que falló se puede repetir.
    let vecino = registrar(&servidor, de_otra, "987654321", "135790").token(201);
    crear_leche(&servidor, &vecino).json(201);
    ve_su_leche(&servidor, &vecino, "vecino");
    let mut registros = servidor.registro();
    drop(servidor);

    // Arranca con otra clave: ningún PIN sirve, pero las sesiones abiertas siguen.
    let mut servidor = lanzar("un-mal-dia-2", OTRA_CLAVE);
    esperar_salud(&mut servidor);
    ve_su_leche(&servidor, &rosa, "la sesión no depende de la clave");
    ingresar(&servidor, "900480317", "480216").es_error(CREDENCIALES_INVALIDAS, "otra clave");
    registrar(&servidor, de_rosa, "900480317", "480216").es_error(CELULAR_REGISTRADO, "otra clave");
    registros += &servidor.registro();
    drop(servidor);

    // Con la clave de siempre todo vuelve a funcionar.
    let mut servidor = lanzar("un-mal-dia-3", CLAVE);
    esperar_salud(&mut servidor);
    let ingreso = ingresar(&servidor, "900 480 317", "480216").token(201);
    let repetido = registrar(&servidor, de_rosa, "900480317", "480216").token(200);
    for sesion in [&rosa, &ingreso, &repetido] {
        ve_su_leche(&servidor, sesion, "clave de siempre");
    }
    registros += &servidor.registro();
    drop(servidor);

    // Con una clave corta no arranca y dice por qué, sin mostrarla.
    let mut corto = lanzar("un-mal-dia-4", CLAVE_CORTA);
    let estado = corto.esperar_que_termine();
    assert!(
        !estado
            .expect("arrancó con una clave de 31 caracteres")
            .success()
    );
    let motivo = corto.registro();
    assert!(motivo.contains("32"), "no dice por qué: {motivo}");
    registros += &motivo;

    // Nada de lo que se escribió en el registro sirve para entrar o saber quién es.
    for secreto in [
        "900480317",
        "900 480 317",
        "987654321",
        "480216",
        "135790",
        rosa.as_str(),
        vecino.as_str(),
        ingreso.as_str(),
        repetido.as_str(),
        CLAVE,
        OTRA_CLAVE,
        CLAVE_CORTA,
        "$argon2",
    ] {
        assert!(
            !registros.contains(secreto),
            "{secreto} aparece en el registro:\n{registros}"
        );
    }
    Ok(())
}
