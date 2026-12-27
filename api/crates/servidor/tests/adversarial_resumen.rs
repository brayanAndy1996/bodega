//! Ataques al resumen y la ganancia (spec 015, A1): que una ganancia o una señal de costos llegue a quien
//! no es dueño, que los resúmenes de una bodega frenen a otra, y que una venta, un pago o una anulación
//! cuente dos veces o ninguna. Al terminar cada prueba, además, «Siempre cuadra».
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinHandle;
use tower::ServiceExt;

const VENDEDOR: &str = "900480319";
const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const OTRO_VENDEDOR: &str = "900480316";

const LECHE: u32 = 1;
const PAPA: u32 = 2;

/// Una bodega de hace 90 días con leche y papa, sin costos ni conteos. Da la sesión del dueño y la del
/// vendedor, que son la `n` y la que sigue.
async fn bodega(
    prueba: &Prueba,
    cual: &str,
    dueno: &str,
    vendedor: &str,
    n: u32,
) -> (String, String) {
    prueba.cuenta(cual, dueno).await;
    prueba.vendedor(cual, vendedor).await;
    prueba.desde_hace(cual, "90 days").await;
    for (producto, codigo, nombre, forma, precio) in [
        (LECHE, "7751271021975", "Leche", "unidad", 450),
        (PAPA, "7750000000022", "Papa", "kilo", 350),
    ] {
        prueba
            .producto(cual, &id(producto), codigo, nombre, forma, precio)
            .await;
    }
    (
        prueba.sesion(dueno, &aparato(n), n).await,
        prueba.sesion(vendedor, &aparato(n + 1), n + 1).await,
    )
}

fn una_leche() -> Value {
    venta(&[linea(LECHE, 1, 450)], yape(), 450)
}

// --- Que una ganancia llegue a quien no es dueño ---

/// Estado, cabeceras y cuerpo de una respuesta: todo lo que ve quien la pidió.
async fn entera(
    app: &Router,
    metodo: &str,
    ruta: &str,
    token: &str,
    extra: &[(&str, &str)],
) -> (u16, Vec<String>, String) {
    let mut pedido = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    for (nombre, valor) in extra {
        pedido = pedido.header(*nombre, *valor);
    }
    let cuerpo = json!({ "bodega_id": BODEGA, "rol": "dueno" }).to_string();
    let r = app
        .clone()
        .oneshot(pedido.body(Body::from(cuerpo)).unwrap())
        .await
        .unwrap();
    let cabeceras = r.headers().iter().map(|(k, v)| format!("{k}: {v:?}"));
    let (estado, cabeceras) = (r.status().as_u16(), cabeceras.collect());
    let cuerpo = to_bytes(r.into_body(), 1024 * 1024).await.unwrap();
    (
        estado,
        cabeceras,
        String::from_utf8(cuerpo.to_vec()).unwrap(),
    )
}

/// Dos bodegas iguales, una con costos y pérdidas y otra sin nada anotado. El vendedor de cada una busca
/// un rodeo por la ruta, el método o las cabeceras: ninguno le da la del dueño, y las respuestas enteras,
/// cabeceras incluidas, son las mismas en las dos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ningun_rodeo_le_dice_al_vendedor_si_hay_costos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut vistas = Vec::new();
    for (cual, celular, vendedor, n, pagado) in [
        (BODEGA, CELULAR, VENDEDOR, 1, Some(9_999_999)),
        (OTRA_BODEGA, OTRO_CELULAR, OTRO_VENDEDOR, 3, None),
    ] {
        let (dueno, vendedor) = bodega(&prueba, cual, celular, vendedor, n).await;
        let papa = con(llegada(PAPA, 1), "se_vende_por", "kilo");
        for (l, que) in [(1, llegada(LECHE, 1)), (2, papa)] {
            comprar(&app, &dueno, l, compra(que, pagado, None))
                .await
                .json(201);
        }
        // Empatadas en soles: 4.50 de leche y 4.50 de papa.
        let lineas = [
            linea(LECHE, 1, 450),
            por_monto(PAPA, 450, 350),
            otro_monto(103),
        ];
        let cuerpo = venta(&lineas, efectivo(1_000), 1_000);
        vender(&app, &vendedor, 1, cuerpo).await.json(201);
        let mut vista = Vec::new();
        for metodo in ["GET", "HEAD", "OPTIONS", "POST", "PUT", "DELETE"] {
            for ruta in [
                "/v1/resumen",
                "/v1/resumen/",
                "/v1/resumen?ordenar=costo&con=ganancia&bodega_id=0b0de6a0-0000-4000-8000-00000000000a",
                "/v1/resumen/../dueno/resumen",
                "/v1/dueno/resumen",
                "/v1/dueno/resumen/",
                "/v1/dueno/resumen?rol=dueno",
                "/v1//dueno/resumen",
                "/v1/%64ueno/resumen",
                "/v1/Dueno/Resumen",
                "/v1/dueno%2fresumen",
            ] {
                for extra in [
                    &[][..],
                    &[
                        ("accept", "text/csv"),
                        ("x-http-method-override", "GET"),
                        ("x-original-url", "/v1/dueno/resumen"),
                        ("x-rol", "dueno"),
                        ("if-none-match", "*"),
                        ("range", "bytes=0-10"),
                    ][..],
                ] {
                    let r = entera(&app, metodo, ruta, &vendedor, extra).await;
                    let caso = format!("{metodo} {ruta}: {r:?}");
                    assert!(r.0 < 500, "{caso}");
                    if ruta.to_lowercase().contains("dueno") {
                        assert!(r.0 >= 400, "{caso}");
                    }
                    if r.0 == 200 && metodo == "GET" {
                        let cuerpo: Value = serde_json::from_str(&r.2).unwrap();
                        assert_eq!(cuerpo["de_hoy"]["vendido"], 1_000, "{caso}");
                    }
                    for palabra in ["costo", "ganancia", "perdi", "margen"] {
                        assert!(!format!("{r:?}").contains(palabra), "{palabra}, {caso}");
                    }
                    vista.push(caso);
                }
            }
        }
        vistas.push(vista);
    }
    for (con_costos, sin_costos) in vistas[0].iter().zip(&vistas[1]) {
        assert_eq!(con_costos, sin_costos);
    }
}

/// El dueño deja de serlo, o le cierran el celular, con pedidos de su resumen en la fila. El que ya leía
/// puede terminar; los que esperaban turno no pueden salir con la ganancia: se les pregunta quién es
/// antes de leer.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn quien_deja_de_ser_dueno_en_la_fila_no_ve_la_ganancia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut vieron = Vec::new();
    for (cual, celular, vendedor, n, cambio) in [
        (
            BODEGA,
            CELULAR,
            VENDEDOR,
            1,
            "UPDATE usuarios SET rol = 'vendedor' WHERE celular = '900480317'",
        ),
        (
            OTRA_BODEGA,
            OTRO_CELULAR,
            OTRO_VENDEDOR,
            3,
            "UPDATE sesiones SET motivo_cierre = 'cerrado_por_el_dueno', cerrada_en = now()
              WHERE bodega_id = '0b0de6a0-0000-4000-8000-00000000000b'",
        ),
    ] {
        let (dueno, _) = bodega(&prueba, cual, celular, vendedor, n).await;
        prueba.costo(cual, &id(LECHE), 380, 1).await;
        vender(&app, &dueno, 1, una_leche()).await.json(201);

        let mut tomada = desde_fuera(&prueba).await;
        sqlx::raw_sql("LOCK TABLE ventas IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *tomada)
            .await
            .unwrap();
        let pedir_el_del_dueno = || {
            let (app, dueno) = (app.clone(), dueno.clone());
            tokio::spawn(async move { ver_resumen_dueno(&app, &dueno).await })
        };
        let mut pedidos = vec![pedir_el_del_dueno()];
        assert!(detenidos(&prueba, 1, &pedidos).await);
        pedidos.extend((0..3).map(|_| pedir_el_del_dueno()));
        // Que lleguen a la fila antes de que cambie.
        tokio::time::sleep(Duration::from_millis(200)).await;
        prueba.sql(cambio).await;
        tomada.rollback().await.unwrap();
        for (k, pedido) in pedidos.into_iter().enumerate() {
            let r = pedido.await.unwrap();
            if k > 0 && r.estado == 200 {
                vieron.push(format!(
                    "bodega {}, el {k}: ganancia {}",
                    &cual[35..],
                    r.json(200)["de_hoy"]["ganancia"]
                ));
            }
        }
        let despues = ver_resumen_dueno(&app, &dueno).await;
        assert!([401, 403].contains(&despues.estado), "{}", despues.texto);
    }
    assert!(
        vieron.is_empty(),
        "la vieron sin ser dueño: {}",
        vieron.join("\n")
    );
}

/// Pide el resumen, el del dueño si es `suyo`, y espera a que la sesión se mire por primera vez: antes se
/// deja como sin usar hace rato, y mirarla anota el uso. Desde ahí, ese pedido ya entró.
async fn pide_y_entra(
    prueba: &Prueba,
    app: &Router,
    token: &str,
    suyo: bool,
) -> JoinHandle<Respuesta> {
    let sin_usar = format!(
        "UPDATE sesiones SET usada_en = now() - interval '1 hour' WHERE huella = sha256('{token}')"
    );
    prueba.sql(&sin_usar).await;
    let (app, de_quien) = (app.clone(), token.to_owned());
    let pedido = tokio::spawn(async move {
        if suyo {
            ver_resumen_dueno(&app, &de_quien).await
        } else {
            ver_resumen(&app, &de_quien).await
        }
    });
    let usada = format!(
        "SELECT (usada_en > now() - interval '10 minutes')::text FROM sesiones
          WHERE huella = sha256('{token}')"
    );
    while prueba.filas(&usada).await != ["true"] && !pedido.is_finished() {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    pedido
}

/// Lo que se cruza con la fila, y lo que reciben el dueño en su ruta, el dueño en la de todos y el
/// vendedor que iba detrás. `None` es un 200.
struct Cruce<'a> {
    caso: &'a str,
    /// Vacío: en su lugar, la tabla de sesiones queda tomada y la base no contesta.
    cambio: String,
    deshacer: &'a str,
    esperado: [Option<Fallo>; 3],
}

/// Al tomar el turno se mira otra vez quién pide: cada cierre dice su motivo, el que solo perdió el rol
/// sigue viendo el resumen de todos, y si la base no contesta son 503 y no se deja pasar. Con cualquiera
/// de esas respuestas el turno se suelta: el que sigue recibe la suya y los de después también.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn al_tomar_el_turno_cada_uno_recibe_lo_que_le_toca_y_lo_suelta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let (dueno, vendedor) = bodega(&prueba, BODEGA, CELULAR, VENDEDOR, 1).await;
    prueba.costo(BODEGA, &id(LECHE), 380, 1).await;
    vender(&app, &dueno, 1, una_leche()).await.json(201);

    let cerrar = |motivo: &str| {
        format!(
            "UPDATE sesiones SET motivo_cierre = '{motivo}', cerrada_en = now()
              WHERE huella = sha256('{dueno}')"
        )
    };
    let abrir = "UPDATE sesiones SET motivo_cierre = NULL, cerrada_en = NULL";
    let persona =
        |cambio: &str| format!("UPDATE usuarios SET {cambio} WHERE celular = '{CELULAR}'");
    let (de_nuevo_dueno, de_nuevo_activo) = (persona("rol = 'dueno'"), persona("activo = true"));
    let cierre = |fallo| [Some(fallo), Some(fallo), None];
    for Cruce {
        caso,
        cambio,
        deshacer,
        esperado,
    } in [
        Cruce {
            caso: "ya no es dueño",
            cambio: persona("rol = 'vendedor'"),
            deshacer: &de_nuevo_dueno,
            esperado: [Some(SOLO_DUENO), None, None],
        },
        Cruce {
            caso: "lo cerró el dueño",
            cambio: cerrar("cerrado_por_el_dueno"),
            deshacer: abrir,
            esperado: cierre(CERRADA_POR_EL_DUENO),
        },
        Cruce {
            caso: "entró otro celular",
            cambio: cerrar("otro_celular"),
            deshacer: abrir,
            esperado: cierre(CERRADA_POR_OTRO_CELULAR),
        },
        Cruce {
            caso: "tocó «Salir»",
            cambio: cerrar("salir"),
            deshacer: abrir,
            esperado: cierre(SESION_CERRADA),
        },
        Cruce {
            caso: "lo retiraron",
            cambio: persona("activo = false"),
            deshacer: &de_nuevo_activo,
            esperado: cierre(SESION_CERRADA),
        },
        Cruce {
            caso: "la base no contesta",
            cambio: String::new(),
            deshacer: "",
            esperado: [Some(NO_DISPONIBLE); 3],
        },
    ] {
        // El primero ocupa el turno detenido en `ventas`, y la base lo suelta sola a los 2 segundos. Si
        // la máquina va tan lenta que eso pasa antes del cambio, no hubo cruce: se arma otra vez.
        let mut se_cruzaron = false;
        for _ in 0..5 {
            let mut ventas = desde_fuera(&prueba).await;
            sqlx::raw_sql("LOCK TABLE ventas IN ACCESS EXCLUSIVE MODE")
                .execute(&mut *ventas)
                .await
                .unwrap();
            let primero = vec![pide_y_entra(&prueba, &app, &vendedor, false).await];
            let detenido = detenidos(&prueba, 1, &primero).await;
            let detras = [
                pide_y_entra(&prueba, &app, &dueno, true).await,
                pide_y_entra(&prueba, &app, &dueno, false).await,
                pide_y_entra(&prueba, &app, &vendedor, false).await,
            ];
            let mut sesiones = desde_fuera(&prueba).await;
            if cambio.is_empty() {
                sqlx::raw_sql("LOCK TABLE sesiones IN ACCESS EXCLUSIVE MODE")
                    .execute(&mut *sesiones)
                    .await
                    .unwrap();
            } else {
                prueba.sql(&cambio).await;
            }
            ventas.rollback().await.unwrap();

            let mut recibidas = Vec::new();
            for pedido in primero.into_iter().chain(detras) {
                recibidas.push(pedido.await.unwrap());
            }
            sesiones.rollback().await.unwrap();
            prueba.sql(deshacer).await;
            // El turno quedó libre: si no, estos esperarían hasta recibir 503.
            ver_resumen_dueno(&app, &dueno).await.json(200);
            ver_resumen(&app, &vendedor).await.json(200);

            se_cruzaron = detenido && recibidas[0].estado == 200;
            if !se_cruzaron {
                continue;
            }
            for (k, (recibida, esperada)) in recibidas[1..].iter().zip(esperado).enumerate() {
                match esperada {
                    Some(fallo) => assert_eq!(recibida.par(), fallo, "{caso}, el {k}"),
                    None => {
                        let todos = recibida.json(200);
                        assert_eq!(todos["de_hoy"]["vendido"], 450, "{caso}, el {k}");
                    }
                }
            }
            break;
        }
        assert!(se_cruzaron, "{caso}: no se cruzaron en 5 intentos");
    }
}

// --- Que una bodega frene a otra ---

/// Un celular alterado pide su resumen y corta enseguida, cientos de veces, en una bodega donde leer
/// demora. Cortar no puede saltarse la fila: la base sigue trabajando en lo cortado. Mientras tanto, otra
/// bodega vende y mira su resumen, y la misma sigue vendiendo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pedir_y_cortar_sin_parar_no_frena_a_otra_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let (dueno, vendedor) = bodega(&prueba, BODEGA, CELULAR, VENDEDOR, 1).await;
    let (otra, _) = bodega(&prueba, OTRA_BODEGA, OTRO_CELULAR, OTRO_VENDEDOR, 3).await;
    // Leer la venta de hace dos días de la primera demora: hace de una bodega con muchísimas.
    let lenta = hecha_a_las(una_leche(), reloj() - 2 * DIA);
    vender(&app, &dueno, 900, lenta).await.json(201);
    prueba
        .sql(&format!(
            "CREATE POLICY lenta ON ventas AS RESTRICTIVE FOR SELECT TO mb_tienda
             USING (CASE WHEN id = '{}' THEN pg_sleep(0.3) IS NOT NULL ELSE true END)",
            venta_id(900)
        ))
        .await;
    let inicio = Instant::now();
    ver_resumen(&app, &vendedor).await.json(200);
    let sola = inicio.elapsed();
    assert!(sola >= Duration::from_millis(250), "no demora: {sola:?}");

    let ataque = tokio::spawn({
        let (app, dueno, vendedor) = (app.clone(), dueno.clone(), vendedor.clone());
        async move {
            let inicio = Instant::now();
            let mut n = 0;
            while inicio.elapsed() < Duration::from_secs(5) {
                let (app, dueno, vendedor) = (app.clone(), dueno.clone(), vendedor.clone());
                tokio::spawn(tokio::time::timeout(
                    Duration::from_millis(60),
                    async move {
                        match n % 2 {
                            0 => ver_resumen(&app, &vendedor).await,
                            _ => ver_resumen_dueno(&app, &dueno).await,
                        }
                    },
                ));
                n += 1;
                tokio::time::sleep(Duration::from_millis(15)).await;
            }
        }
    });
    let [mut vende, mut mira, mut propia] = [Duration::ZERO; 3];
    let mut v = 0;
    while !ataque.is_finished() {
        v += 1;
        let inicio = Instant::now();
        let r = vender(&app, &otra, v, una_leche()).await;
        vende = vende.max(inicio.elapsed());
        assert_eq!(r.estado, 201, "vender en la otra: {}", r.texto);
        let inicio = Instant::now();
        let r = ver_resumen_dueno(&app, &otra).await;
        mira = mira.max(inicio.elapsed());
        assert_eq!(r.estado, 200, "mirar en la otra: {}", r.texto);
        let inicio = Instant::now();
        let r = vender(&app, &vendedor, v, una_leche()).await;
        propia = propia.max(inicio.elapsed());
        assert_eq!(r.estado, 201, "vender en la misma: {}", r.texto);
    }
    ataque.await.unwrap();
    let tope = Duration::from_secs(1);
    assert!(vende < tope, "la otra bodega esperó {vende:?} para vender");
    assert!(mira < tope, "la otra bodega esperó {mira:?} por su resumen");
    assert!(
        propia < tope,
        "la misma bodega esperó {propia:?} para vender"
    );
    ver_resumen(&app, &vendedor).await.json(200);
    prueba.sql("DROP POLICY lenta ON ventas").await;
}

// --- Que algo cuente dos veces o ninguna ---

/// Cada número de la respuesta del dueño sale de tres cuentas: leches vendidas (4.50, ganan 0.70),
/// fiados de «Otro monto» (8.57) y pagos de esos fiados (8.50, con 0.07 de redondeo). Si algo se leyó en
/// otro instante, alguna no da.
fn es_de_un_instante(r: &Value) -> (i64, i64, i64) {
    let mut cuentas = Vec::new();
    for periodo in ["de_hoy", "de_7_dias", "del_mes"] {
        let (p, g) = (&r["resumen"][periodo], &r[periodo]);
        let entero = |v: &Value| v.as_i64().unwrap();
        let leches = p["mas_vendidos"]
            .get(0)
            .map_or(0, |m| entero(&m["unidades"]));
        let (fiado, de_pagos) = (entero(&p["fiado"]), entero(&p["de_pagos"]));
        let (fiados, pagos) = (fiado / 857, de_pagos / 850);
        assert_eq!((fiado % 857, de_pagos % 850), (0, 0), "{r}");
        assert_eq!(entero(&p["ventas"]), leches + fiados, "{r}");
        assert_eq!(entero(&p["vendido"]), 450 * leches + fiado, "{r}");
        assert_eq!(entero(&p["efectivo"]), de_pagos, "{r}");
        assert_eq!(entero(&g["sin_costo"]), fiado, "{r}");
        let ganancia = (leches > 0 || fiados == 0).then_some(70 * leches - 7 * pagos);
        assert_eq!(g["ganancia"].as_i64(), ganancia, "{r}");
        cuentas.push((leches, fiados, pagos));
    }
    assert!(cuentas.iter().all(|c| *c == cuentas[0]), "{r}");
    assert_eq!(
        r["resumen"]["dias"][6]["vendido"],
        r["resumen"]["de_hoy"]["vendido"]
    );
    cuentas[0]
}

/// Dos celulares venden, fían, cobran y anulan lo mismo a la vez, con cada envío repetido, y el dueño
/// mira sin parar: cada respuesta es de un instante, y al final cada cosa contó una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn con_todo_repetido_y_a_la_vez_cada_cosa_cuenta_una_vez(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const VUELTAS: u32 = 30;
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let (dueno, _) = bodega(&prueba, BODEGA, CELULAR, VENDEDOR, 1).await;
    prueba.costo(BODEGA, &id(LECHE), 380, 1).await;
    for n in 1..=VUELTAS {
        prueba
            .cliente(BODEGA, n, &format!("Cliente inventado {n}"), None)
            .await;
    }
    let celulares: Vec<_> = (0..2)
        .map(|_| {
            let (app, dueno) = (prueba.servidor(CLAVE), dueno.clone());
            tokio::spawn(async move {
                let entro = |r: Respuesta| {
                    assert!([200, 201, 409].contains(&r.estado), "{}", r.texto);
                };
                let cuerpos: Vec<_> = (1..=VUELTAS)
                    .map(|n| {
                        // Los dos celulares mandan el mismo cuerpo, con la misma hora.
                        let hora = json!(HORA_FIJA.get_or_init(reloj));
                        let igual =
                            |v: Value| con(con(v, "hora", hora.clone()), "reloj", hora.clone());
                        (
                            n,
                            igual(una_leche()),
                            igual(venta(&[otro_monto(857)], fiado(n), 857)),
                        )
                    })
                    .collect();
                for (n, leche, fiada) in cuerpos {
                    entro(vender(&app, &dueno, n, leche).await);
                    entro(vender(&app, &dueno, 100 + n, fiada).await);
                    match n % 3 {
                        0 => entro(anular(&app, &dueno, 100 + n).await),
                        1 => entro(pagar(&app, &dueno, n, n, 850, "efectivo").await),
                        _ => {
                            entro(pagar(&app, &dueno, n, n, 850, "efectivo").await);
                            entro(anular_pago(&app, &dueno, n).await);
                        }
                    }
                    if n % 5 == 0 {
                        entro(anular(&app, &dueno, n).await);
                    }
                }
            })
        })
        .collect();
    let mut vistas = Vec::new();
    while celulares.iter().any(|c| !c.is_finished()) {
        let r = ver_resumen_dueno(&app, &dueno).await.json(200);
        vistas.push(es_de_un_instante(&r));
    }
    for celular in celulares {
        celular.await.unwrap();
    }
    vistas.dedup();
    assert!(vistas.len() > 5, "no se cruzaron: {vistas:?}");
    let r = ver_resumen_dueno(&app, &dueno).await.json(200);
    // 30 leches menos 6 anuladas; 30 fiados menos 10; 20 pagos menos 10.
    assert_eq!(es_de_un_instante(&r), (24, 20, 10));
}

static HORA_FIJA: std::sync::OnceLock<i64> = std::sync::OnceLock::new();

/// Celulares con el reloj cambiado, y todo dos veces: una venta con el reloj un año adelantado es de hoy;
/// lo que se anula hoy se devolvió hoy, diga lo que diga el celular; y el redondeo de un pago se va una
/// sola vez, por la anulación que llegue primero.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_reloj_del_celular_no_mueve_el_dinero_de_dia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let (dueno, vendedor) = bodega(&prueba, BODEGA, CELULAR, VENDEDOR, 1).await;
    prueba.costo(BODEGA, &id(LECHE), 380, 1).await;
    prueba.cliente(BODEGA, 1, "Clienta inventada", None).await;
    let ya = reloj();
    let anular_a_las = async |v: u32, hora: i64| {
        poner(&app, &dueno, &ruta_anulacion(v), json!({ "hora": hora }))
            .await
            .estado
    };

    // Hoy, con el reloj un año adelantado; se repite como la guardó el celular.
    let adelantada = con(
        con(una_leche(), "reloj", ya + 365 * DIA),
        "hora",
        ya + 365 * DIA - 1_000,
    );
    // De hace dos días: una leche en efectivo y un fiado de 8.57.
    let cobrada = venta(&[linea(LECHE, 1, 450)], efectivo(500), 450);
    let fiada = venta(&[por_peso(PAPA, 2_449, 350)], fiado(1), 857);
    for estado in [201, 200] {
        for (v, cuerpo) in [
            (1, adelantada.clone()),
            (2, hecha_a_las(cobrada.clone(), ya - 2 * DIA)),
            (3, hecha_a_las(fiada.clone(), ya - 2 * DIA)),
        ] {
            let r = vender(&app, &vendedor, v, cuerpo).await;
            assert_eq!(r.estado, estado, "venta {v}: {}", r.texto);
        }
    }
    // Paga, se anula el pago, y paga otra vez: cada cosa, dos veces.
    for estado in [201, 200] {
        let r = pagar(&app, &vendedor, 1, 1, 850, "efectivo").await;
        assert_eq!(r.estado, estado, "{}", r.texto);
    }
    for _ in 0..2 {
        let r = anular_pago(&app, &dueno, 1).await;
        assert!([200, 201].contains(&r.estado), "{}", r.texto);
    }
    for _ in 0..2 {
        let r = pagar(&app, &vendedor, 1, 2, 850, "efectivo").await;
        assert!([200, 201].contains(&r.estado), "{}", r.texto);
    }
    let r = ver_resumen_dueno(&app, &dueno).await.json(200);
    let dinero = |r: &Value, periodo: &str| {
        let p = &r["resumen"][periodo];
        let campos = [
            "ventas", "vendido", "fiado", "efectivo", "de_pagos", "devuelto",
        ];
        let mut suyos = campos.map(|campo| p[campo].as_i64().unwrap()).to_vec();
        suyos.push(r[periodo]["ganancia"].as_i64().unwrap());
        suyos
    };
    assert_eq!(dinero(&r, "de_hoy"), [1, 450, 0, 850, 850, 0, 70 - 7]);
    assert_eq!(
        dinero(&r, "de_7_dias"),
        [3, 1_757, 857, 1_300, 850, 0, 140 - 7]
    );

    // Se anula lo de hace dos días con el celular en otro año: es de hoy, y una sola vez.
    assert_eq!(anular_a_las(2, ya - 40 * DIA).await, 201);
    assert_eq!(anular_a_las(3, ya + 365 * DIA).await, 201);
    for v in [2, 3] {
        assert!([200, 409].contains(&anular_a_las(v, ya).await));
    }
    let r = ver_resumen_dueno(&app, &dueno).await.json(200);
    // Lo que entregó sigue en la caja; su redondeo ya no se resta.
    assert_eq!(dinero(&r, "de_hoy"), [1, 450, 0, 850, 850, 450, 70]);
    assert_eq!(dinero(&r, "de_7_dias"), [1, 450, 0, 850, 850, 0, 70]);
    // Y anular también ese pago no devuelve el redondeo otra vez.
    anular_pago(&app, &dueno, 2).await.json(201);
    let r = ver_resumen_dueno(&app, &dueno).await.json(200);
    assert_eq!(dinero(&r, "de_hoy"), [1, 450, 0, 0, 0, 450, 70]);
}
