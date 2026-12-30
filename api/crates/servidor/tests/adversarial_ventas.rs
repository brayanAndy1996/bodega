//! Ataques a vender por la ruta (spec 006): dinero en los bordes, la misma venta con trampa,
//! carreras, relojes imposibles, pedidos cortados o lentos y una bodega que ahoga a otra.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const ULTIMO_MILISEGUNDO: i64 = 253_402_300_799_999;

fn tarjeta() -> Value {
    json!({ "medio": "tarjeta" })
}

/// Pone en esa bodega, que existe desde hace 30 días, los productos 1, 2 y 3, por unidad y sin
/// contar, a 4.50, 3.00 y 0.30.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for (n, precio) in [(1, 450), (2, 300), (3, 30)] {
        let (codigo, nombre) = (format!("24138600{n:05}"), format!("Producto {n}"));
        prueba
            .producto(bodega, &id(n), &codigo, &nombre, "unidad", precio)
            .await;
    }
    prueba.desde_hace(bodega, "30 days").await;
}

/// La bodega de siempre, con un dueño y un vendedor.
async fn con_mostrador(prueba: &Prueba) -> (Router, String, String) {
    let (app, dueno) = tienda(prueba).await;
    sembrar(prueba, BODEGA).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, DISPOSITIVO, 2).await;
    (app, dueno, vendedor)
}

async fn otra_bodega(prueba: &Prueba) -> String {
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(prueba, OTRA_BODEGA).await;
    prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await
}

/// El producto `n` como se ve ahora.
async fn ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(n)).unwrap().clone()
}

/// Edita el producto `n`, visto como `hoy`. Conserva su código propio.
async fn editar(app: &Router, token: &str, hoy: &Value, precio: i64, forma: &str) -> Respuesta {
    let cuerpo = json!({
        "codigo": null, "nombre": hoy["nombre"], "se_vende_por": forma, "precio": precio,
        "edicion": hoy["edicion"],
    });
    guardar(app, token, hoy["id"].as_str().unwrap(), cuerpo).await
}

// --- Dinero ---

/// Los bordes del dinero con muchas líneas de lo mismo: se redondea una vez por venta, lo que se
/// pasa no se desborda, y lo que declara el celular nunca decide nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_dinero_cierra_en_los_bordes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_mostrador(&prueba).await;
    let veces = |cuantas: usize, linea: Value| vec![linea; cuantas];

    let foto = prueba.foto(None).await;
    let tope = 9_999_999;
    let mut un_centimo_mas = veces(10, linea(1, 1, tope));
    un_centimo_mas.push(linea(1, 1, 10));
    for (lineas, pago) in [
        // 200 líneas del máximo no dan la vuelta al número.
        (veces(200, linea(1, 9_999, tope)), tarjeta()),
        (veces(200, linea(1, i64::MAX, i64::MAX)), tarjeta()),
        (vec![linea(1, i64::MIN, i64::MIN)], tarjeta()),
        // Una línea negativa no rebaja a las demás.
        (vec![linea(1, 5, 450), linea(2, -1, 300)], tarjeta()),
        (vec![linea(1, 5, 450), linea(2, 1, -300)], tarjeta()),
        (veces(9, linea(1, 1, 1)), efectivo(10)),
        (un_centimo_mas.clone(), tarjeta()),
        // El redondeo no rescata a una que se pasa por un céntimo.
        (un_centimo_mas, efectivo(100)),
        (vec![linea(1, 1, 450)], efectivo(i64::MAX)),
        (vec![linea(1, 1, 450)], efectivo(-450)),
    ] {
        let respuesta = vender(&app, &dueno, 1, venta(&lineas, pago, 1)).await;
        assert_eq!(respuesta.par(), VENTA_INVALIDA, "{} líneas", lineas.len());
    }
    assert_eq!(prueba.foto(None).await, foto);

    let mut justo = veces(10, linea(1, 1, tope));
    justo.push(linea(1, 1, 9));
    for (v, lineas, pago, declarado, total) in [
        (1, veces(10, linea(1, 1, 1)), efectivo(10), i64::MIN, 10),
        (2, veces(2, linea(1, 1, 5)), efectivo(1), i64::MAX, 10),
        (
            3,
            veces(200, linea(1, 1, 9)),
            efectivo(99_999_999),
            0,
            1_800,
        ),
        (4, veces(1, linea(1, 1, 1)), yape(), -1, 1),
        (5, justo.clone(), tarjeta(), 99_999_999, 99_999_999),
        (6, justo, efectivo(1), 99_999_990, 99_999_990),
    ] {
        let respuesta = vender(&app, &dueno, v, venta(&lineas, pago, declarado))
            .await
            .json(201);
        assert_eq!(respuesta["total"], total, "venta {v}");
        assert_eq!(respuesta["productos"].as_array().unwrap().len(), 1);
    }
    let ventas = prueba.ventas().await;
    assert!(ventas[0].contains(&format!("|10|0|10|{}|10|", i64::MIN)));
    assert!(ventas[5].contains("|99999999|9|99999990|99999990|1|{precio_distinto}|"));
    let vendidos = 10 + 2 + 200 + 1 + 11 + 11;
    assert_eq!(ahora(&app, &dueno, 1).await["stock"], -vendidos);
    // La base también lo cree: nada cobrado de menos ni de más.
    let suma = "SELECT sum(importe)::text FROM venta_lineas";
    let suma: i64 = prueba.filas(suma).await[0].parse().unwrap();
    assert_eq!(suma, 10 + 10 + 1_800 + 1 + 2 * 99_999_999);
}

// --- La misma venta ---

/// La venta del dueño, repetida cuando ya todo cambió, por el vendedor y escrita de otra forma:
/// sigue siendo la misma y de su autor. Partida, juntada o en otro orden, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_misma_venta_se_reconoce_aunque_todo_cambie(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_mostrador(&prueba).await;
    let lineas = [linea(1, 1, 450), linea(1, 2, 450), linea(2, 3, 300)];
    let primera = venta(&lineas, efectivo(5_000), 2_250);
    vender(&app, &dueno, 1, primera.clone()).await.json(201);

    // Después suben el precio, llega mercadería con otro costo y uno pasa a kilo.
    let hoy = ahora(&app, &dueno, 1).await;
    editar(&app, &dueno, &hoy, 500, "unidad").await.json(200);
    comprar(&app, &dueno, 1, compra(llegada(1, 7), Some(700), None))
        .await
        .json(201);
    let hoy = ahora(&app, &dueno, 2).await;
    editar(&app, &dueno, &hoy, 900, "kilo").await.json(200);
    let foto = prueba.foto(None).await;

    // La misma, con los identificadores en mayúsculas o sin guiones y el reloj de otro intento.
    let texto = con(primera.clone(), "reloj", 0).to_string();
    let en_mayusculas = texto.replace(&id(1), &id(1).to_uppercase());
    let sin_guiones = texto.replace(&id(1), &id(1).replace('-', ""));
    assert_ne!(en_mayusculas, sin_guiones);
    for (ruta, texto) in [
        (ruta_venta(1), texto),
        (
            format!("/v1/ventas/{}", venta_id(1).to_uppercase()),
            en_mayusculas,
        ),
        (
            format!("/v1/ventas/{}", venta_id(1).replace('-', "")),
            sin_guiones,
        ),
    ] {
        let cuerpo: Value = serde_json::from_str(&texto).unwrap();
        for token in [&vendedor, &dueno] {
            let repetida = poner(&app, token, &ruta, cuerpo.clone()).await.json(200);
            assert_eq!(repetida["id"], venta_id(1));
            assert_eq!(repetida["total"], 2_250);
            assert_eq!(repetida["productos"].as_array().unwrap().len(), 2);
        }
    }
    // Otra, aunque sume lo mismo o apunte a algo que no existe.
    for lineas in [
        vec![linea(1, 2, 450), linea(1, 1, 450), linea(2, 3, 300)],
        vec![linea(1, 3, 450), linea(2, 3, 300)],
        vec![linea(1, 1, 450), linea(1, 2, 450)],
        vec![linea(2, 3, 300), linea(1, 1, 450), linea(1, 2, 450)],
        vec![
            linea(1, 1, 450),
            linea(1, 2, 450),
            linea(2, 3, 300),
            linea(3, 1, 30),
        ],
        vec![linea(1, 1, 500), linea(1, 2, 500), linea(2, 3, 300)],
        vec![linea(1, 1, 450), linea(1, 2, 450), linea(77, 3, 300)],
    ] {
        let cuerpo = con(primera.clone(), "lineas", lineas.clone());
        let respuesta = vender(&app, &vendedor, 1, cuerpo).await;
        assert_eq!(respuesta.par(), VENTA_YA_GUARDADA, "{lineas:?}");
    }
    assert_eq!(prueba.foto(None).await, foto);
    assert!(prueba.ventas().await[0].ends_with(CELULAR));
}

/// El mismo identificador como producto, llegada, corrección y venta, y en dos bodegas a la vez.
/// Nada estorba ni dice qué hay en la otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_identificador_de_venta_usado_para_todo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_mostrador(&prueba).await;
    let ajeno = otra_bodega(&prueba).await;
    guardar(&app, &dueno, &id(8), datos(None, "Solo de A", 100))
        .await
        .json(201);

    let mismo = |clase: &str| format!("/v1/{clase}/{}", id(1));
    for token in [&dueno, &ajeno] {
        poner(&app, token, &mismo("llegadas"), llegada(1, 10))
            .await
            .json(201);
    }
    let una = venta(&[linea(1, 4, 450)], yape(), 1_800);
    let envios = vec![
        (dueno.as_str(), mismo("ventas"), una.clone()),
        (ajeno.as_str(), mismo("ventas"), una.clone()),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [201, 201]);
    // Gastado en una venta, ese número todavía sirve para corregir; y al revés, se repite igual.
    let ruta = format!("/v1/correcciones/{}", venta_id(5));
    vender(&app, &dueno, 5, una.clone()).await.json(201);
    poner(&app, &dueno, &ruta, correccion(1, 2, 9, Some("conteo")))
        .await
        .json(201);
    vender(&app, &dueno, 5, una).await.json(200);
    assert_eq!(ahora(&app, &dueno, 1).await["stock"], 9);
    assert_eq!(ahora(&app, &ajeno, 1).await["stock"], 6);

    // B usa el número de una venta de A, con algo de A o con algo que nadie tiene: es lo mismo.
    let foto = prueba.foto(None).await;
    for (v, n) in [(5, 8), (5, 77), (6, 8), (6, 77)] {
        let lineas = [linea(1, 1, 450), linea(n, 1, 100)];
        let respuesta = vender(&app, &ajeno, v, venta(&lineas, yape(), 550)).await;
        assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{v} {n}");
    }
    assert_eq!(prueba.foto(None).await, foto);
}

// --- Carreras ---

/// Azar que se repite: el mismo en cada corrida.
struct Azar(u64);

impl Azar {
    fn hasta(&mut self, tope: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        u32::try_from((self.0 >> 33) % u64::from(tope)).unwrap()
    }
}

/// Un celular que vende, recibe, compra, corrige y edita sin parar; la mitad de lo que manda va
/// dos veces a la vez. Da lo que contestó cada venta que entró.
async fn celular(servidores: [Router; 2], token: String, quien: u32) -> Vec<Value> {
    let mut azar = Azar(u64::from(quien) + 6);
    let mut entraron = Vec::new();
    for vez in 0..22 {
        let (n, m) = (1 + azar.hasta(3), 1 + azar.hasta(3));
        let app = &servidores[azar.hasta(2) as usize];
        let clave = quien * 100 + vez;
        let hoy = ahora(app, &token, n).await;
        let por_kilo = hoy["se_vende_por"] == "kilo";
        let cantidad = i64::from(1 + azar.hasta(9));
        let que = azar.hasta(10);
        let (ruta, cuerpo) = match que {
            0..=4 => {
                let precio = hoy["precio"].as_i64().unwrap();
                let lineas = [
                    linea(n, cantidad, precio),
                    linea(m, 1, 300),
                    linea(n, 1, precio),
                ];
                (ruta_venta(clave), venta(&lineas, yape(), 1))
            }
            5 | 6 => {
                let llego = con(
                    llegada(n, cantidad),
                    "se_vende_por",
                    hoy["se_vende_por"].clone(),
                );
                let pagado = i64::from(1 + azar.hasta(5_000));
                (ruta_compra(clave), compra(llego, Some(pagado), None))
            }
            7 => {
                let habia = hoy["stock"].as_i64().unwrap();
                let motivo = (hoy["contado"] == true).then_some("conteo");
                let cuenta = con(
                    correccion(n, habia, cantidad, motivo),
                    "se_vende_por",
                    hoy["se_vende_por"].clone(),
                );
                (ruta_correccion(clave), cuenta)
            }
            _ => {
                let forma = if por_kilo || que == 8 {
                    "unidad"
                } else {
                    "kilo"
                };
                let precio = i64::from(1 + azar.hasta(900));
                let cuerpo = json!({
                    "codigo": null, "nombre": hoy["nombre"], "se_vende_por": forma,
                    "precio": precio, "edicion": hoy["edicion"],
                });
                (format!("/v1/productos/{}", id(n)), cuerpo)
            }
        };
        let otra_vez = azar.hasta(2) == 0;
        let (una, otra) = tokio::join!(
            poner(&servidores[0], &token, &ruta, cuerpo.clone()),
            async {
                match otra_vez {
                    true => Some(poner(&servidores[1], &token, &ruta, cuerpo.clone()).await),
                    false => None,
                }
            }
        );
        let respuestas: Vec<_> = [Some(una), otra].into_iter().flatten().collect();
        for respuesta in &respuestas {
            let bien = matches!(respuesta.estado, 200 | 201 | 409);
            assert!(bien, "{ruta} {cuerpo}: {}", respuesta.texto);
        }
        if que <= 4 {
            let nuevas: Vec<_> = respuestas.iter().filter(|r| r.estado == 201).collect();
            assert_eq!(nuevas.len(), 1, "{:?}", estados(&respuestas));
            assert!(respuestas.iter().all(|r| r.estado != 409), "{ruta}");
            entraron.push(nuevas[0].json(201));
        }
    }
    entraron
}

/// Cinco celulares y dos servidores a la vez sobre tres productos sin contar que cambian de
/// precio, de costo y de forma. Cada línea guarda el precio y el costo que valían justo al entrar,
/// y cada respuesta cuenta el stock de ese instante.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todo_a_la_vez_y_cada_linea_cuenta_su_instante(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_mostrador(&prueba).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let celulares: Vec<_> = (1..=5)
        .map(|quien| tokio::spawn(celular(servidores.clone(), dueno.clone(), quien)))
        .collect();
    let mut entraron = Vec::new();
    for celular in celulares {
        entraron.extend(celular.await.unwrap());
    }
    assert!(entraron.len() > 20, "solo {}", entraron.len());
    let cuantas = prueba.filas("SELECT count(*)::text FROM ventas").await;
    assert_eq!(cuantas, [entraron.len().to_string()]);

    // Lo que contestó cada venta es lo que decía el libro en su versión.
    let mut contestado: Vec<String> = Vec::new();
    for venta in &entraron {
        for p in venta["productos"].as_array().unwrap() {
            let precio = match p["se_vende_por"] == "unidad" {
                true => p["precio"].to_string(),
                false => "-".to_owned(),
            };
            contestado.push(format!(
                "{}|{}|{}|{}",
                venta["id"].as_str().unwrap(),
                p["id"].as_str().unwrap(),
                p["stock"],
                precio
            ));
        }
    }
    contestado.sort();
    let guardado = prueba
        .filas(
            "SELECT DISTINCT concat_ws('|', v.id, l.producto_id,
                        (SELECT coalesce(sum(m.cambio), 0) FROM movimientos_stock m
                          WHERE m.bodega_id = v.bodega_id AND m.producto_id = l.producto_id
                            AND m.version <= v.version
                            AND m.por_kilo = (l.movimiento_id IS NULL)),
                        coalesce(l.precio_catalogo::text, '-')) COLLATE \"C\"
               FROM ventas v JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
              ORDER BY 1",
        )
        .await;
    assert_eq!(contestado, guardado);

    // Regla 6 con el último costo por unidad anotado antes de esa venta.
    let costos_malos = prueba
        .filas(
            "SELECT concat_ws('|', v.id, l.numero, l.costo, c.costo)
               FROM ventas v
               JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
               LEFT JOIN LATERAL (
                   SELECT (2 * c.pagado * l.cantidad + c.cantidad) / (2 * c.cantidad) AS costo
                     FROM costos c
                    WHERE c.bodega_id = v.bodega_id AND c.producto_id = l.producto_id
                      AND NOT c.por_kilo AND c.version < v.version
                    ORDER BY c.version DESC LIMIT 1) c ON true
              WHERE l.costo IS DISTINCT FROM c.costo",
        )
        .await;
    assert_eq!(costos_malos, Vec::<String>::new());
    let con_costo = "SELECT count(*)::text FROM venta_lineas WHERE costo IS NOT NULL";
    assert_ne!(prueba.filas(con_costo).await, ["0"]);
}

// --- La hora ---

/// Relojes en cero, al revés, en el año 9999 y a los dos lados de los 5 minutos. Nunca queda en el
/// futuro ni antes de la bodega, ninguna da 503, y el día es el de Lima.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ningun_reloj_rompe_la_hora(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_mostrador(&prueba).await;
    const DIA: i64 = 86_400_000;
    let hoy = reloj();
    let puntos = [
        0,
        1,
        hoy - 40 * DIA,
        hoy - 300_000,
        hoy,
        hoy + 1,
        hoy + 300_000,
        hoy + 730 * DIA,
        ULTIMO_MILISEGUNDO - 1,
        ULTIMO_MILISEGUNDO,
    ];
    let mut v = 0;
    for hora in puntos {
        for reloj in puntos {
            v += 1;
            let cuerpo = con(
                con(venta(&[linea(3, 1, 30)], yape(), 30), "hora", hora),
                "reloj",
                reloj,
            );
            let respuesta = vender(&app, &dueno, v, cuerpo.clone()).await;
            assert_eq!(respuesta.estado, 201, "{hora} {reloj}: {}", respuesta.texto);
            // Repetida con otro reloj no se mueve: lo que cuenta es la primera.
            let respuesta = vender(&app, &dueno, v, con(cuerpo, "reloj", 0)).await;
            assert_eq!(respuesta.estado, 200, "{hora} {reloj}: {}", respuesta.texto);
        }
    }
    let malas = prueba
        .filas(
            "SELECT concat_ws('|', v.hora_celular, v.reloj_celular, v.hora, v.dia)
               FROM ventas v JOIN bodegas b ON b.id = v.bodega_id
              WHERE v.hora > v.recibida_en OR v.hora < b.creada_en
                 OR v.dia <> (v.hora - interval '5 hours')::timestamptz AT TIME ZONE 'UTC'
                             - ((v.hora - interval '5 hours') AT TIME ZONE 'UTC')::time",
        )
        .await;
    assert_eq!(malas, Vec::<String>::new());
    // Lo que dijo el celular queda tal cual, al milisegundo.
    let dichas = prueba
        .filas(
            "SELECT DISTINCT (extract(epoch FROM hora_celular) * 1000)::bigint::text FROM ventas",
        )
        .await;
    assert_eq!(dichas.len(), puntos.len());
    assert!(puntos.iter().all(|p| dichas.contains(&p.to_string())));
}

// --- Una bodega que ahoga a otra ---

/// 200 líneas de lo mismo, como pedido listo para enviar.
fn enorme(token: &str, v: u32) -> Request<Body> {
    let cuerpo = venta(&vec![linea(1, 9_999, 50); 200], yape(), 99_990_000);
    Request::builder()
        .method("PUT")
        .uri(ruta_venta(v))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(cuerpo.to_string()))
        .unwrap()
}

/// Una bodega manda ventas enormes y las corta apenas entran, sin parar: soltar el turno antes que
/// la conexión dejaría pasar a todas. La otra sigue vendiendo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_ventas_enormes_no_se_salta_la_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_mostrador(&prueba).await;
    let ajeno = otra_bodega(&prueba).await;
    let pedidos: Vec<_> = (100..300).map(|v| enorme(&dueno, v)).collect();
    let cortes = tokio::spawn({
        let app = app.clone();
        async move {
            for (n, pedido) in (0_u64..).zip(pedidos) {
                let app = app.clone();
                let venta = tokio::spawn(async move { enviar(&app, pedido).await });
                tokio::time::sleep(Duration::from_micros(1_000 + n % 8 * 1_000)).await;
                venta.abort();
            }
        }
    });
    let (mut peor, mut n) = (Duration::ZERO, 0);
    while !cortes.is_finished() {
        let inicio = Instant::now();
        let una = venta(&[linea(1, 1, 450)], yape(), 450);
        let respuesta = vender(&app, &ajeno, n, una).await;
        assert_eq!(respuesta.estado, 201, "{}", respuesta.texto);
        peor = peor.max(inicio.elapsed());
        n += 1;
    }
    eprintln!("la otra vendió {n}; la peor tardó {peor:?}");
    assert!(peor < Duration::from_secs(1), "{peor:?} en {n} ventas");
    // Nada quedó tomado para la que cortaba.
    let inicio = Instant::now();
    vender(&app, &dueno, 1, venta(&[linea(2, 1, 300)], yape(), 300))
        .await
        .json(201);
    assert!(inicio.elapsed() < Duration::from_secs(1));
}

/// Escribe eso en una conexión nueva, sin esperar respuesta.
fn a_medias(puerto: u16, texto: &str) -> TcpStream {
    let mut conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, puerto)).unwrap();
    conexion
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    conexion.write_all(texto.as_bytes()).unwrap();
    conexion
}

fn lo_que_contesta(mut conexion: TcpStream) -> String {
    let mut respuesta = String::new();
    conexion.read_to_string(&mut respuesta).unwrap();
    respuesta
}

/// Contra el programa de verdad: 40 ventas de una bodega que se quedan a medio subir no le quitan
/// el turno a ella ni a la otra. Y nadie manda más de lo que toca escribiendo la ruta de otra
/// forma, con parámetros o sin decir el tamaño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ventas_a_medio_subir_y_rutas_con_trampa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, dueno, _) = con_mostrador(&prueba).await;
    let ajeno = otra_bodega(&prueba).await;
    let clave = archivo_de_clave("adversarial-ventas.clave", CLAVE);
    let (tienda, plataforma) = (prueba.url("mb_tienda"), prueba.url("mb_plataforma"));
    let mut programa = Programa::arrancar(
        "adversarial-ventas",
        &tienda,
        &plataforma,
        &[("CLAVE_PIN_ARCHIVO", &clave)],
    );
    programa.esperar_que_escuche();
    let cabeza = |ruta: &str, tamano: &str| {
        format!(
            "PUT {ruta} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Authorization: Bearer {dueno}\r\nContent-Type: application/json\r\n{tamano}\r\n\r\n"
        )
    };
    let una = venta(&[linea(1, 1, 450)], yape(), 450);
    let texto = una.to_string();
    let (mitad, resto) = texto.split_at(texto.len() / 2);
    let largo = format!("Content-Length: {}", texto.len());
    let lentas: Vec<_> = (0..40)
        .map(|v| a_medias(programa.puerto, &(cabeza(&ruta_venta(v), &largo) + mitad)))
        .collect();
    let inicio = Instant::now();
    for (v, token) in [(50, &dueno), (50, &ajeno)] {
        programa
            .pedir("PUT", &ruta_venta(v), Some(token), Some(una.clone()))
            .json(201);
    }
    let tardo = inicio.elapsed();
    assert!(tardo < Duration::from_secs(1), "{tardo:?}");
    // La mitad se corta y la otra mitad termina de llegar.
    for (v, mut lenta) in lentas.into_iter().enumerate() {
        if v % 2 == 0 {
            lenta.write_all(resto.as_bytes()).unwrap();
            assert!(lo_que_contesta(lenta).starts_with("HTTP/1.1 201"), "{v}");
        }
    }
    assert_eq!(prueba.ventas().await.len(), 22);

    // Cada una, entendible y rellenada con espacios hasta pasarse del tope.
    let foto = prueba.foto(None).await;
    let producto = datos(None, "Otro", 100).to_string();
    let id_producto = id(9);
    let id_venta = venta_id(60);
    for (ruta, cuerpo, tamano) in [
        (
            format!("/v1/productos/{id_producto}?/v1/ventas/{id_venta}"),
            &producto,
            16_385,
        ),
        (
            format!("/v1/productos/{id_producto}?x=/v1/ventas/"),
            &producto,
            16_385,
        ),
        (
            format!("/v1/ventas/../productos/{id_producto}"),
            &producto,
            16_385,
        ),
        (
            format!("/v1/ventas/..%2Fproductos%2F{id_producto}"),
            &producto,
            16_385,
        ),
        (format!("/v1//ventas/{id_venta}"), &texto, 400),
        (format!("//v1/ventas/{id_venta}"), &texto, 400),
        (format!("/v1/ventas/{id_venta}/"), &texto, 400),
        (format!("/V1/Ventas/{id_venta}"), &texto, 400),
        (format!("/v1/ventas/{id_venta}%00"), &texto, 400),
        (format!("/v1/ventas/{id_venta}?a=1"), &texto, 32_769),
        (format!("/v1/%76entas/{id_venta}"), &texto, 32_769),
    ] {
        let relleno = format!("{cuerpo:<tamano$}");
        let entero = cabeza(&ruta, &format!("Content-Length: {tamano}")) + &relleno;
        let por_trozos = format!(
            "{}{:x}\r\n{relleno}\r\n0\r\n\r\n",
            cabeza(&ruta, "Transfer-Encoding: chunked"),
            relleno.len()
        );
        for pedido in [entero, por_trozos] {
            let respuesta = lo_que_contesta(a_medias(programa.puerto, &pedido));
            let estado = &respuesta[9..12];
            assert!(
                matches!(estado, "400" | "404" | "405"),
                "{ruta}: {respuesta}"
            );
        }
    }
    assert_eq!(prueba.foto(None).await, foto);
    // Justo en el tope y con parámetros sí entra.
    let justo = format!("{texto:<32768}");
    let ruta = format!("{}?a=1", ruta_venta(61));
    let pedido = cabeza(&ruta, "Content-Length: 32768") + &justo;
    let respuesta = lo_que_contesta(a_medias(programa.puerto, &pedido));
    assert!(respuesta.starts_with("HTTP/1.1 201"), "{respuesta}");
}

// --- Vendedor despedido ---

/// Lo retiran, o le cierran la sesión, mientras su venta espera el candado y mientras otra espera
/// su turno detrás. Después no vende más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn vendedor_retirado_con_ventas_en_la_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_mostrador(&prueba).await;
    let una = venta(&[linea(1, 1, 450)], yape(), 450);
    let candado = con_candado(&prueba).await;
    let esperan: Vec<_> = (1..=3)
        .map(|v| {
            let (app, vendedor, una) = (app.clone(), vendedor.clone(), una.clone());
            tokio::spawn(async move { vender(&app, &vendedor, v, una).await })
        })
        .collect();
    assert!(detenidos(&prueba, 1, &esperan).await);
    tokio::time::sleep(Duration::from_millis(50)).await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{VENDEDOR}'"
        ))
        .await;
    candado.rollback().await.unwrap();
    // Ya ocurrieron: o entran a su nombre o dan 401, pero ninguna queda a medias ni a nombre ajeno.
    for espera in esperan {
        let respuesta = espera.await.unwrap();
        assert!(matches!(respuesta.estado, 201 | 401), "{}", respuesta.texto);
    }
    assert!(prueba.ventas().await.iter().all(|v| v.ends_with(VENDEDOR)));
    let foto = prueba.foto(None).await;
    for v in [1, 9] {
        let respuesta = vender(&app, &vendedor, v, una.clone()).await;
        assert_eq!(respuesta.par(), SESION_CERRADA);
    }
    assert_eq!(prueba.foto(None).await, foto);
    vender(&app, &dueno, 9, una).await.json(201);
}

/// La fila protege de las ventas, pero no de lo demás que escribe la misma bodega: con llegadas,
/// correcciones y ediciones esperando su candado, la otra bodega igual tiene que poder vender.
///
/// Con las 10 conexiones del programa. El candado tomado desde fuera hace de avalancha: contra el
/// programa de verdad pasa lo mismo con 2 000 llegadas a la vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn escribir_mucho_en_una_bodega_no_deja_a_otra_sin_vender(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion.clone());
    let (_, dueno, _) = con_mostrador(&prueba).await;
    let ajeno = otra_bodega(&prueba).await;
    let grupo = |rol| {
        PgPoolOptions::new()
            .max_connections(10)
            .connect_lazy_with(conexion.clone().username(rol))
    };
    let base = datos::Base::desde_grupos(grupo("mb_tienda"), grupo("mb_plataforma"));
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    let mut candado = desde_fuera(&prueba).await;
    let solo_a = format!("SELECT id FROM bodegas WHERE id = '{BODEGA}' FOR UPDATE");
    sqlx::raw_sql(sqlx::AssertSqlSafe(solo_a))
        .execute(&mut *candado)
        .await
        .unwrap();
    let escrituras: Vec<_> = (1..=6)
        .flat_map(|n| {
            [
                (ruta_llegada(n), llegada(1, 1)),
                (ruta_correccion(n), correccion(2, 0, 5, None)),
                (
                    format!("/v1/productos/{}", id(10 + n)),
                    datos(None, "Otro", 100),
                ),
            ]
        })
        .map(|(ruta, cuerpo)| {
            let (app, dueno) = (app.clone(), dueno.clone());
            tokio::spawn(async move { poner(&app, &dueno, &ruta, cuerpo).await.estado })
        })
        .collect();
    assert!(detenidos(&prueba, 1, &escrituras).await);
    tokio::time::sleep(Duration::from_millis(150)).await;
    let inicio = Instant::now();
    let una = venta(&[linea(1, 1, 450)], yape(), 450);
    let respuesta = vender(&app, &ajeno, 1, una).await;
    let tardo = inicio.elapsed();
    candado.rollback().await.unwrap();
    for escritura in escrituras {
        escritura.await.unwrap();
    }
    assert_eq!(respuesta.estado, 201, "tras {tardo:?}: {}", respuesta.texto);
    assert!(tardo < Duration::from_secs(1), "{tardo:?}");
}

// --- La base de la 005 ---

/// Una base de la 005 con lo más raro que pudo quedar: costos que por línea dan 0 o miles de
/// millones, un producto que fue y volvió de kilo, otro por kilo con costo solo de cuando iba por
/// unidad, y un dueño retirado. Se migra, no cambia nada, y se vende con todo eso.
#[sqlx::test(migrations = false)]
async fn vender_con_lo_raro_que_dejo_la_005(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(5, &prueba.admin).await.unwrap();
    let (app, dueno, vendedor) = con_mostrador(&prueba).await;
    prueba
        .sql(&format!(
            "UPDATE productos SET nombre = repeat('ñ', 60), precio = 9999999
              WHERE bodega_id = '{BODEGA}' AND id = '{}'",
            id(2)
        ))
        .await;
    prueba.costo(BODEGA, &id(1), 1, 999_999).await;
    prueba.costo(BODEGA, &id(2), 9_999_999, 1).await;
    prueba.mover(BODEGA, &id(3), "llegada", "", 40).await;
    prueba.costo(BODEGA, &id(3), 200, 40).await;
    prueba
        .mover(BODEGA, &id(3), "correccion", "cambio_de_forma", -40)
        .await;
    prueba
        .sql("UPDATE productos SET se_vende_por = 'kilo', edicion = 2 WHERE precio = 30")
        .await;
    prueba.mover(BODEGA, &id(3), "llegada", "", 5_000).await;
    prueba.costo(BODEGA, &id(3), 7_777, 5_000).await;
    prueba
        .sql(&format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash, activo)
             VALUES ('{BODEGA}', '{OTRO_CELULAR}', 'dueno', '{HASH_DE_PIN}', false)"
        ))
        .await;
    let foto = prueba.foto(None).await;
    datos::MIGRADOR.run(&prueba.admin).await.unwrap();
    let foto = con_la_columna_de_la_013(con_la_columna_de_la_009(foto));
    let foto = con_las_columnas_de_la_017(con_las_columnas_de_la_014(foto));
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        foto
    );

    let lineas = [linea(1, 9_999, 1), linea(2, 9_999, 1), linea(3, 10, 30)];
    let una = venta(&lineas, tarjeta(), 20_298);
    let contestado = vender(&app, &vendedor, 1, una.clone()).await;
    assert_eq!(contestado.json(201)["productos"][2]["stock"], 5_000);
    // 5 céntimos cada uno por unidad; los 77.77 del kilo no cuentan.
    let lineas = prueba.lineas().await;
    let costos: Vec<_> = lineas
        .iter()
        .map(|l| l.split('|').nth(6).unwrap())
        .collect();
    assert_eq!(costos, ["0", "99989990001", "50"]);
    assert!(prueba.ventas().await[0].contains("{forma_cambiada,precio_distinto}"));
    // Vuelve a unidad: parte de 0, y la venta de antes no cambia.
    let hoy = ahora(&app, &dueno, 3).await;
    editar(&app, &dueno, &hoy, 30, "unidad").await.json(200);
    vender(&app, &dueno, 1, una).await.json(200);
    let otra = venta(&[linea(3, 2, 30)], yape(), 60);
    vender(&app, &vendedor, 2, otra).await.json(201);
    let hoy = ahora(&app, &dueno, 3).await;
    assert_eq!(
        (&hoy["stock"], &hoy["contado"]),
        (&json!(-2), &json!(false))
    );
    recibir(&app, &vendedor, 1, llegada(3, 6)).await.json(201);
    assert_eq!(ahora(&app, &dueno, 3).await["stock"], 6);
}
