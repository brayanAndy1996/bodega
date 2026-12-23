//! Ataques a la lista y a anular por la ruta (spec 009): un modelo aparte contra todo mezclado, muchos
//! celulares a la vez, el mismo identificador en dos bodegas, un vendedor retirado con la anulación en
//! la fila, stock fuera de todo tope, una lista mirada mientras cambia y ventas muy antiguas.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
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
const NADA: [&str; 0] = [];

/// Azar que se repite: el mismo en cada corrida.
struct Azar(u64);

impl Azar {
    /// De 0 a `tope` − 1.
    fn hasta(&mut self, tope: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((self.0 >> 33) % u64::try_from(tope).unwrap()).unwrap()
    }
}

/// Tres productos sin contar, a S/ 1.00 la unidad o a S/ 10.00 el kilo (un céntimo el gramo), en una
/// bodega de hace 30 días. El 3 va por kilo.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for (n, forma) in [(1, "unidad"), (2, "unidad"), (3, "kilo")] {
        let (codigo, nombre) = (format!("24138600{n:05}"), format!("Producto {n}"));
        prueba
            .producto(bodega, &id(n), &codigo, &nombre, forma, 1_000)
            .await;
    }
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '30 days' WHERE id = '{bodega}'"
        ))
        .await;
}

async fn con_mostrador(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    sembrar(prueba, BODEGA).await;
    (app, token)
}

/// Dos unidades del producto 1, con Yape: S/ 2.00.
fn dos() -> Value {
    venta(&[linea(1, 2, 100)], yape(), 200)
}

async fn ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(n)).unwrap().clone()
}

/// `al_anular` de cada línea; `-` si no lleva.
fn al_anular(venta: &Value) -> Vec<&str> {
    let lineas = venta["lineas"].as_array().unwrap();
    lineas
        .iter()
        .map(|linea| linea["al_anular"].as_str().unwrap_or("-"))
        .collect()
}

// --- Qué vuelve ---

#[derive(Clone, Copy, Debug)]
struct Hoy {
    kilo: bool,
    stock: i64,
    contado: bool,
}

#[derive(Clone, Debug)]
struct Hecha {
    /// Producto, si va por kilo, cuánto, y si movió stock.
    lineas: Vec<Option<(u32, bool, i64, bool)>>,
    cuando: u32,
    total: i64,
    anulada: Option<Vec<&'static str>>,
}

/// Un modelo aparte, escrito solo con `valores.md`, contra 320 acciones al azar en tres productos:
/// ventas de las dos formas y de «Otro monto», cambios de forma, llegadas, conteos que dan lo mismo y
/// anulaciones de cualquier venta anterior, en cualquier orden. Se compara lo que se avisa antes, lo
/// que se contesta y lo que se lee después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn en_cualquier_orden_vuelve_lo_que_dice_el_modelo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let nuevo = |kilo| Hoy {
        kilo,
        stock: 0,
        contado: false,
    };
    let mut hoy = BTreeMap::from([(1, nuevo(false)), (2, nuevo(false)), (3, nuevo(true))]);
    let mut conteos: Vec<(u32, u32)> = Vec::new();
    let mut hechas: BTreeMap<u32, Hecha> = BTreeMap::new();
    let mut azar = Azar(9);
    let mut vistos: BTreeMap<&str, u32> = BTreeMap::new();
    for vez in 1..=320_u32 {
        let n = u32::try_from(1 + azar.hasta(3)).unwrap();
        let suyo = hoy[&n];
        let forma = if suyo.kilo { "kilo" } else { "unidad" };
        let cantidad = 1 + azar.hasta(60);
        match azar.hasta(12) {
            0..=3 => {
                let (mut cuerpo, mut lineas, mut total) = (Vec::new(), Vec::new(), 0);
                for _ in 0..=azar.hasta(4) {
                    let n = u32::try_from(1 + azar.hasta(3)).unwrap();
                    let cantidad = 1 + azar.hasta(60);
                    total += cantidad;
                    let kilo = match azar.hasta(5) {
                        0 => {
                            cuerpo.push(otro_monto(cantidad));
                            lineas.push(None);
                            continue;
                        }
                        // Como se vende hoy, salvo de vez en cuando.
                        1 => !hoy[&n].kilo,
                        _ => hoy[&n].kilo,
                    };
                    let movio = kilo == hoy[&n].kilo;
                    if movio {
                        hoy.get_mut(&n).unwrap().stock -= cantidad;
                    }
                    lineas.push(Some((n, kilo, cantidad, movio)));
                    cuerpo.push(match (kilo, cantidad % 2) {
                        (false, _) => linea(n, cantidad, 1),
                        (true, 0) => por_peso(n, cantidad, 1_000),
                        (true, _) => por_monto(n, cantidad, 1_000),
                    });
                }
                let hecha = Hecha {
                    lineas,
                    cuando: vez,
                    total,
                    anulada: None,
                };
                vender(&app, &token, vez, venta(&cuerpo, yape(), total))
                    .await
                    .json(201);
                hechas.insert(vez, hecha);
            }
            4 | 5 => {
                let cuerpo = con(llegada(n, cantidad), "se_vende_por", forma);
                let queda = recibir(&app, &token, vez, cuerpo).await.json(201);
                let suyo = hoy.get_mut(&n).unwrap();
                let parte_de = if suyo.contado {
                    suyo.stock
                } else {
                    suyo.stock.max(0)
                };
                (suyo.stock, suyo.contado) = (parte_de + cantidad, true);
                assert_eq!(queda["stock"], suyo.stock, "{vez}");
            }
            6 => {
                // La mitad de los conteos dan justo lo que decía la app.
                let hay = if suyo.stock >= 0 && azar.hasta(2) == 0 {
                    suyo.stock
                } else {
                    cantidad
                };
                let motivo = suyo.contado.then_some("conteo");
                let cuerpo = correccion(n, suyo.stock, hay, motivo);
                let cuerpo = con(cuerpo, "se_vende_por", forma);
                corregir(&app, &token, vez, cuerpo).await.json(201);
                conteos.push((n, vez));
                let suyo = hoy.get_mut(&n).unwrap();
                (suyo.stock, suyo.contado) = (hay, true);
            }
            // Uno sin contar y en 0 cambia de forma sin dejar fila: es el límite de «Siempre cuadra».
            7 if suyo.contado || suyo.stock != 0 => {
                let visto = ahora(&app, &token, n).await;
                let otra = if suyo.kilo { "unidad" } else { "kilo" };
                let cuerpo = json!({
                    "codigo": null, "nombre": visto["nombre"], "se_vende_por": otra,
                    "precio": 1_000, "edicion": visto["edicion"],
                });
                guardar(&app, &token, &id(n), cuerpo).await.json(200);
                hoy.insert(n, nuevo(!suyo.kilo));
            }
            _ if !hechas.is_empty() => {
                // Casi siempre una reciente; a veces, una repetida.
                let posibles: Vec<u32> = hechas.keys().rev().take(25).copied().collect();
                let cual = azar.hasta(i64::try_from(posibles.len()).unwrap());
                let v = posibles[usize::try_from(cual).unwrap()];
                let hecha = hechas.get_mut(&v).unwrap();
                let avisado = ver_venta(&app, &token, v).await.json(200);
                let nueva = hecha.anulada.is_none();
                if nueva {
                    let mut dice = Vec::new();
                    for linea in &hecha.lineas {
                        dice.push(match *linea {
                            None => "-",
                            Some((n, kilo, _, movio)) if !movio || kilo != hoy[&n].kilo => {
                                "no_vuelve"
                            }
                            Some((n, _, cantidad, _)) => {
                                hoy.get_mut(&n).unwrap().stock += cantidad;
                                match conteos.iter().any(|c| c.0 == n && c.1 > hecha.cuando) {
                                    true => "vuelve_y_se_conto",
                                    false => "vuelve",
                                }
                            }
                        });
                    }
                    dice.iter().for_each(|d| *vistos.entry(d).or_default() += 1);
                    hecha.anulada = Some(dice);
                }
                let dice = hecha.anulada.clone().unwrap();
                assert_eq!(al_anular(&avisado), dice, "antes, {vez}: {hecha:?}");
                assert_eq!(avisado["total"], hecha.total);
                let estado = if nueva { 201 } else { 200 };
                let contesta = anular(&app, &token, v).await.json(estado);
                assert_eq!(al_anular(&contesta["venta"]), dice, "al anular, {vez}");
                // Los de la venta, una vez cada uno y en el orden de las líneas.
                let mut suyos: Vec<u32> = Vec::new();
                for (n, ..) in hecha.lineas.iter().flatten() {
                    if !suyos.contains(n) {
                        suyos.push(*n);
                    }
                }
                let productos = contesta["productos"].as_array().unwrap();
                let responde: Vec<_> = productos
                    .iter()
                    .map(|p| (p["id"].clone(), p["stock"].clone(), p["contado"].clone()))
                    .collect();
                let esperados: Vec<_> = suyos
                    .iter()
                    .map(|n| (json!(id(*n)), json!(hoy[n].stock), json!(hoy[n].contado)))
                    .collect();
                assert_eq!(responde, esperados, "{vez}: {hecha:?}");
            }
            _ => {}
        }
        let queda = ahora(&app, &token, n).await;
        assert_eq!(queda["stock"], hoy[&n].stock, "{vez}");
        assert_eq!(queda["contado"], hoy[&n].contado, "{vez}");
    }
    // Se cruzó de todo, y nada de lo que pasó después cambió lo que se dijo al anular.
    for dice in ["-", "vuelve", "vuelve_y_se_conto", "no_vuelve"] {
        assert!(vistos.get(dice).is_some_and(|v| *v >= 5), "{vistos:?}");
    }
    let (mut vendido, mut anulado) = (0, 0);
    for (v, hecha) in &hechas {
        let vista = ver_venta(&app, &token, *v).await.json(200);
        match &hecha.anulada {
            Some(dice) => {
                assert_eq!(al_anular(&vista), *dice, "{v}");
                anulado += hecha.total;
            }
            None => vendido += hecha.total,
        }
        assert_eq!(!vista["anulada"].is_null(), hecha.anulada.is_some(), "{v}");
    }
    let lista = ventas_del_dia(&app, &token, "").await.json(200);
    assert_eq!(
        (&lista["suma"]["vendido"], &lista["suma"]["anulado"]),
        (&json!(vendido), &json!(anulado))
    );
}

/// Un conteo justo, 200 líneas de casi un millón y todas de vuelta: el stock pasa más de mil veces lo
/// que nadie puede contar. Se anula igual, y después se cuenta, se vende y se cambia de forma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_vuelve_no_tiene_tope(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let enorme = venta(&vec![por_peso(3, 999_999, 100); 200], yape(), 20_000_000);
    for v in 1..=5 {
        vender(&app, &token, v, enorme.clone()).await.json(201);
    }
    let cuenta = con(
        correccion(3, -999_999_000, 9_999_999, None),
        "se_vende_por",
        "kilo",
    );
    corregir(&app, &token, 1, cuenta).await.json(201);
    for v in 1..=5 {
        let anulada = anular(&app, &token, v).await.json(201);
        let hay = 9_999_999 + 199_999_800 * i64::from(v);
        assert_eq!(anulada["productos"][0]["stock"], hay);
        assert!(
            al_anular(&anulada["venta"])
                .iter()
                .all(|a| *a == "vuelve_y_se_conto")
        );
    }
    let lista = ventas_del_dia(&app, &token, "").await.json(200);
    assert_eq!(
        lista["suma"],
        json!({ "ventas": 0, "vendido": 0, "anuladas": 5, "anulado": 100_000_000 })
    );
    let kilo = |cuerpo: Value| con(cuerpo, "se_vende_por", "kilo");
    let hay = 1_009_998_999;
    recibir(&app, &token, 1, kilo(llegada(3, 1)))
        .await
        .json(201);
    let cuenta = kilo(correccion(3, hay + 1, 5, Some("conteo")));
    let papa = corregir(&app, &token, 2, cuenta).await.json(201);
    assert_eq!(papa["stock"], 5);
}

// --- Carreras ---

/// La venta sale con mala señal y se anula antes de que entre, o justo cuando se envía otra vez. En
/// cualquier orden y desde dos servidores, queda una venta y como mucho una anulación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn anular_cruzada_con_su_propia_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let hora = || json!({ "hora": reloj() });
    let cruces: [(u32, bool, [u16; 2], u16); 4] = [
        // Número, si ya había entrado, lo que contestan y lo que contesta anular otra vez.
        (1, false, [201, 201], 200),
        (2, false, [404, 201], 201),
        (3, true, [200, 201], 200),
        (4, true, [201, 200], 200),
    ];
    for (v, ya_entro, espera, al_final) in cruces {
        let cuerpo = dos();
        if ya_entro {
            vender(&app, &token, v, cuerpo.clone()).await.json(201);
        }
        let envio = (token.as_str(), ruta_venta(v), cuerpo.clone());
        let anula = (token.as_str(), ruta_anulacion(v), hora());
        let envios = match v % 2 {
            1 => [envio, anula],
            _ => [anula, envio],
        };
        let contestan = poner_en_orden(&prueba, &app, envios).await;
        assert_eq!([contestan[0].estado, contestan[1].estado], espera, "{v}");
        assert_eq!(anular(&app, &token, v).await.estado, al_final, "{v}");
        // Reenviar la anulada, otra vez: 200 y sigue anulada.
        vender(&app, &token, v, cuerpo).await.json(200);
        assert!(ver_venta(&app, &token, v).await.json(200)["anulada"].is_i64());
        assert_eq!(ahora(&app, &token, 1).await["stock"], 0, "{v}");
    }
    assert_eq!(prueba.anulaciones().await.len(), 4);
    assert_eq!(prueba.devuelto().await.len(), 4);
}

/// Lo que contestó una anulación: venta, estado y cuerpo.
type Contestada = (u32, u16, String);

/// Un celular que vende, recibe, cuenta, cambia de forma y anula ventas de cualquiera, sin parar; la
/// mitad de las anulaciones van dos veces a la vez, por dos servidores.
async fn celular(
    servidores: [Router; 2],
    token: String,
    quien: u32,
    ventas: Arc<Mutex<Vec<u32>>>,
) -> Vec<Contestada> {
    let mut azar = Azar(u64::from(quien) + 90);
    let mut contestadas = Vec::new();
    for vez in 0..40 {
        let n = u32::try_from(1 + azar.hasta(3)).unwrap();
        let clave = quien * 100 + vez;
        let app = &servidores[usize::try_from(azar.hasta(2)).unwrap()];
        let cantidad = 1 + azar.hasta(9);
        let hoy = ahora(app, &token, n).await;
        let forma = hoy["se_vende_por"].as_str().unwrap();
        let (ruta, cuerpo) = match azar.hasta(10) {
            0..=2 => {
                let lineas = [
                    linea(1, cantidad, 100),
                    por_peso(3, cantidad, 1_000),
                    linea(2, 1, 100),
                    linea(1, 1, 100),
                ];
                let cuerpo = venta(&lineas, yape(), 1);
                vender(app, &token, clave, cuerpo).await.json(201);
                ventas.lock().unwrap().push(clave);
                continue;
            }
            3 => {
                let cuerpo = con(llegada(n, cantidad), "se_vende_por", forma);
                (ruta_llegada(clave), cuerpo)
            }
            4 => {
                let habia = hoy["stock"].as_i64().unwrap();
                let motivo = (hoy["contado"] == true).then_some("conteo");
                let cuerpo = correccion(n, habia, cantidad, motivo);
                (ruta_correccion(clave), con(cuerpo, "se_vende_por", forma))
            }
            // El 3 no cambia: en 0 y sin contar es el límite de «Siempre cuadra».
            5 if n != 3 && hoy["contado"] == true => {
                let otra = if forma == "kilo" { "unidad" } else { "kilo" };
                let cuerpo = json!({
                    "codigo": null, "nombre": hoy["nombre"], "se_vende_por": otra,
                    "precio": 1_000, "edicion": hoy["edicion"],
                });
                (format!("/v1/productos/{}", id(n)), cuerpo)
            }
            _ => {
                let v = {
                    let ventas = ventas.lock().unwrap();
                    if ventas.is_empty() {
                        continue;
                    }
                    // De las últimas 6: así dos celulares caen en la misma.
                    let desde = ventas.len().saturating_sub(6);
                    let de_ahi = i64::try_from(ventas.len() - desde).unwrap();
                    ventas[desde + usize::try_from(azar.hasta(de_ahi)).unwrap()]
                };
                let (una, otra) = tokio::join!(
                    anular(&servidores[0], &token, v),
                    anular(&servidores[1], &token, v)
                );
                contestadas.push((v, una.estado, una.texto));
                contestadas.push((v, otra.estado, otra.texto));
                continue;
            }
        };
        let respuesta = poner(app, &token, &ruta, cuerpo).await;
        let bien = matches!(respuesta.estado, 200 | 201 | 409);
        assert!(bien, "{ruta}: {}", respuesta.texto);
    }
    contestadas
}

/// Cinco celulares de dos personas, por dos servidores. Cada venta se anula una vez, solo quien la
/// anuló recibe 200 al repetir, y cada 201 cuenta el stock de ese instante.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cinco_celulares_anulan_y_venden_lo_mismo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let servidores = [app.clone(), prueba.servidor(CLAVE)];
    let ventas = Arc::new(Mutex::new(Vec::new()));
    let mut celulares = Vec::new();
    for quien in 1..=5_u32 {
        let dispositivo = format!("d1590517-0000-4000-8000-0000000001{quien:02}");
        let persona = if quien % 2 == 0 { VENDEDOR } else { CELULAR };
        let token = prueba.sesion(persona, &dispositivo, 50 + quien).await;
        let suyo = celular(servidores.clone(), token, quien, ventas.clone());
        celulares.push((quien, tokio::spawn(suyo)));
    }
    let mut quien_anulo: BTreeMap<u32, u32> = BTreeMap::new();
    let mut todas = Vec::new();
    for (quien, celular) in celulares {
        for (v, estado, texto) in celular.await.unwrap() {
            assert!(matches!(estado, 200 | 201 | 409), "{texto}");
            if estado == 201 {
                assert_eq!(quien_anulo.insert(v, quien), None, "{v} dos veces");
            }
            todas.push((quien, v, estado, texto));
        }
    }
    assert!(quien_anulo.len() >= 20, "solo {}", quien_anulo.len());
    for (quien, v, estado, _) in &todas {
        let suya = quien_anulo[v] == *quien;
        assert_eq!(*estado != 409, suya, "{v} al {quien}: {estado}");
    }
    assert!(todas.iter().any(|t| t.2 == 409), "nadie se cruzó");
    assert_eq!(prueba.anulaciones().await.len(), quien_anulo.len());

    // El stock que contestó cada 201 es el que decía el libro en esa versión.
    let mut contestado = Vec::new();
    for (_, v, _, texto) in todas.iter().filter(|t| t.2 == 201) {
        let cuerpo: Value = serde_json::from_str(texto).unwrap();
        for p in cuerpo["productos"].as_array().unwrap() {
            let (cual, forma) = (p["id"].as_str().unwrap(), &p["se_vende_por"]);
            let kilo = forma == "kilo";
            contestado.push(format!("{}|{cual}|{kilo}|{}", venta_id(*v), p["stock"]));
        }
        // Y lo que dijo de cada línea es lo que se lee después.
        let token = format!("{:064x}", 51);
        let despues = ver_venta(&app, &token, *v).await.json(200);
        assert_eq!(cuerpo["venta"], despues, "{v}");
    }
    let mut guardado = Vec::new();
    for fila in &contestado {
        let partes: Vec<&str> = fila.split('|').collect();
        let consulta = format!(
            "SELECT concat_ws('|', a.venta_id, '{0}', '{1}',
                        (SELECT coalesce(sum(m.cambio), 0) FROM movimientos_stock m
                          WHERE m.bodega_id = a.bodega_id AND m.producto_id = '{0}'
                            AND m.version <= a.version AND m.por_kilo = {1}))
               FROM anulaciones a WHERE a.venta_id = '{2}'",
            partes[1], partes[2], partes[0]
        );
        guardado.extend(prueba.filas(&consulta).await);
    }
    assert_eq!(contestado, guardado);
}

/// Mientras se anulan 45 ventas y entran otras, la lista se mira sin parar: la suma y las filas de una
/// misma respuesta son del mismo instante, y el detalle nunca dice que una anulada vale otra vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_suma_y_las_filas_son_del_mismo_instante(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    for v in 1..=45 {
        vender(&app, &token, v, dos()).await.json(201);
    }
    let cambia = {
        let (app, token) = (prueba.servidor(CLAVE), token.clone());
        tokio::spawn(async move {
            for v in 1..=45 {
                anular(&app, &token, v).await.json(201);
                if v % 10 == 0 {
                    vender(&app, &token, 100 + v, dos()).await.json(201);
                }
            }
        })
    };
    let mut vistas = Vec::new();
    while !cambia.is_finished() {
        let lista = ventas_del_dia(&app, &token, "").await.json(200);
        let ventas = lista["ventas"].as_array().unwrap();
        let suma = |anulada: bool| {
            let suyas = ventas.iter().filter(|v| v["anulada"] == anulada);
            suyas.fold((0, 0), |(n, s), v| {
                (n + 1, s + v["total"].as_i64().unwrap())
            })
        };
        let ((valen, vendido), (anuladas, anulado)) = (suma(false), suma(true));
        assert_eq!(
            lista["suma"],
            json!({ "ventas": valen, "vendido": vendido, "anuladas": anuladas, "anulado": anulado })
        );
        assert!(vistas.last().is_none_or(|antes| *antes <= anuladas));
        vistas.push(anuladas);
    }
    cambia.await.unwrap();
    vistas.dedup();
    assert!(vistas.len() > 5, "no se cruzaron: {vistas:?}");
}

// --- Otra bodega ---

/// El mismo identificador de venta en dos bodegas, y otro que solo tiene la ajena. Anular, ver y pedir
/// la página siguiente solo miran la propia, también a la vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_mismo_identificador_en_dos_bodegas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, mio) = con_mostrador(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    vender(&app, &mio, 1, dos()).await.json(201);
    let otra = venta(&[linea(1, 7, 100), otro_monto(55)], efectivo(1_000), 750);
    vender(&app, &ajeno, 1, otra.clone()).await.json(201);
    vender(&app, &ajeno, 2, otra).await.json(201);

    let ajena = prueba.foto(Some(OTRA_BODEGA)).await;
    let anulada = anular(&app, &mio, 1).await.json(201);
    assert_eq!(anulada["venta"]["total"], 200);
    assert_eq!(anulada["productos"].as_array().unwrap().len(), 1);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, ajena);
    let vista = ver_venta(&app, &ajeno, 1).await.json(200);
    assert_eq!(
        (&vista["anulada"], &vista["total"]),
        (&Value::Null, &json!(750))
    );

    // La que solo tiene la otra es como si no existiera, también para seguir la lista.
    let foto = prueba.foto(None).await;
    for respuesta in [
        ver_venta(&app, &mio, 2).await,
        anular(&app, &mio, 2).await,
        ventas_del_dia(&app, &mio, &format!("despues_de={}", venta_id(2))).await,
    ] {
        assert_eq!(respuesta.par(), VENTA_NO_EXISTE);
    }
    assert_eq!(prueba.foto(None).await, foto);

    // A la vez y con el mismo identificador: cada una la suya.
    for v in 10..16 {
        for token in [&mio, &ajeno] {
            vender(&app, token, v, dos()).await.json(201);
        }
    }
    let hora = json!({ "hora": reloj() });
    let envios = (10..16)
        .flat_map(|v| [(&mio, v), (&ajeno, v), (&mio, v)])
        .map(|(token, v)| (token.as_str(), ruta_anulacion(v), hora.clone()))
        .collect();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let esperados = [vec![200; 6], vec![201; 12]].concat();
    assert_eq!(estados(&respuestas), esperados);
    assert_eq!(ahora(&app, &mio, 1).await["stock"], 0);
    assert_eq!(ahora(&app, &ajeno, 1).await["stock"], -14);
}

// --- Vendedor despedido ---

/// Lo retiran, o le cierran la sesión, mientras su anulación espera el candado. Entra a su nombre o da
/// 401; después no ve ni anula nada, y el dueño que repite se entera de que ya estaba anulada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn vendedor_retirado_con_anulaciones_en_la_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    for (vuelta, retirar) in [
        format!("UPDATE usuarios SET activo = false WHERE celular = '{VENDEDOR}'"),
        "DELETE FROM sesiones WHERE usuario_id IN (SELECT id FROM usuarios WHERE rol = 'vendedor')"
            .to_owned(),
    ]
    .into_iter()
    .rev()
    .enumerate()
    {
        let vuelta = u32::try_from(vuelta).unwrap();
        let vendedor = prueba.sesion(VENDEDOR, DISPOSITIVO, 20 + vuelta).await;
        let suyas: Vec<u32> = (1..=4).map(|v| vuelta * 10 + v).collect();
        for v in &suyas {
            vender(&app, &vendedor, *v, dos()).await.json(201);
        }
        let candado = con_candado(&prueba).await;
        let esperan: Vec<_> = suyas[..3]
            .iter()
            .map(|v| {
                let (app, vendedor, v) = (app.clone(), vendedor.clone(), *v);
                tokio::spawn(async move { anular(&app, &vendedor, v).await })
            })
            .collect();
        assert!(detenidos(&prueba, 1, &esperan).await);
        tokio::time::sleep(Duration::from_millis(50)).await;
        prueba.sql(&retirar).await;
        candado.rollback().await.unwrap();
        for (v, espera) in suyas.iter().zip(esperan) {
            let respuesta = espera.await.unwrap();
            assert!(matches!(respuesta.estado, 201 | 401), "{}", respuesta.texto);
            let del_dueno = anular(&app, &dueno, *v).await;
            match respuesta.estado {
                201 => assert_eq!(del_dueno.par(), VENTA_YA_ANULADA),
                _ => assert_eq!(del_dueno.estado, 201, "{}", del_dueno.texto),
            }
        }
        let foto = prueba.foto(None).await;
        for respuesta in [
            anular(&app, &vendedor, suyas[0]).await,
            anular(&app, &vendedor, suyas[3]).await,
            ver_venta(&app, &vendedor, suyas[3]).await,
            ventas_del_dia(&app, &vendedor, "").await,
        ] {
            assert_eq!(respuesta.par(), SESION_CERRADA);
        }
        assert_eq!(prueba.foto(None).await, foto);
    }
}

// --- Pedidos con trampa ---

/// Con la sesión buena: datos repetidos, identificadores escritos de otra forma y un cuerpo que miente
/// en su tamaño o en su tipo. Nada queda anulado, y ninguno da un error del servidor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pedidos_con_trampa_no_anulan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    vender(&app, &token, 1, dos()).await.json(201);
    let foto = prueba.foto(None).await;
    let crudo = async |metodo: &str, ruta: &str, tipo: &str, cuerpo: String| {
        let pedido = Request::builder()
            .method(metodo)
            .uri(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, tipo)
            .body(Body::from(cuerpo))
            .unwrap();
        enviar(&app, pedido).await
    };
    let ruta = ruta_anulacion(1);
    for cuerpo in [
        r#"{"hora":1,"hora":2}"#.to_owned(),
        r#"{"hora":1}{"hora":2}"#.to_owned(),
        r#"[1]"#.to_owned(),
        r#"[{"hora":1}]"#.to_owned(),
        r#"{"hora":1e3}"#.to_owned(),
        r#"{"hora":-0}"#.to_owned(),
        r#"{"hora":1,"motivo":"no salió"}"#.to_owned(),
        "null".to_owned(),
        "\u{feff}{\"hora\":1}".to_owned(),
        "[".repeat(10_000),
        format!("{{\"hora\":1{}}}", " ".repeat(20_000)),
    ] {
        let corto: String = cuerpo.chars().take(40).collect();
        let respuesta = crudo("PUT", &ruta, "application/json", cuerpo).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{corto}");
    }
    // Leer con otro método, o ver con cuerpo, no anula.
    let bueno = r#"{"hora":1}"#;
    for metodo in ["GET", "POST", "DELETE", "PATCH", "HEAD"] {
        let respuesta = crudo(metodo, &ruta, "application/json", bueno.to_owned()).await;
        assert_eq!(respuesta.estado, 405, "{metodo}: {}", respuesta.texto);
    }
    assert_eq!(prueba.foto(None).await, foto);
    assert_eq!(prueba.anulaciones().await, NADA);

    // Escrito en mayúsculas es la misma: no se anula dos veces.
    let gritada = format!("/v1/ventas/{}/anulacion", venta_id(1).to_uppercase());
    let hora = || json!({ "hora": 0 });
    poner(&app, &token, &gritada, hora()).await.json(201);
    poner(&app, &token, &ruta, hora()).await.json(200);
    assert_eq!(ahora(&app, &token, 1).await["stock"], 0);
}

// --- Ventas muy antiguas ---

/// 200 productos por unidad a S/ 0.50, del 1001 al 1200.
async fn doscientos_productos(prueba: &Prueba) {
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT '{BODEGA}', ('94094c70-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    lpad(n::text, 13, '0'), 'Producto ' || n, 'unidad', 50, 5
               FROM generate_series(1001, 1200) n"
        ))
        .await;
}

/// 1 000 ventas de esos 200 productos, ya en la base con su libro: así una venta anterior a todas tiene
/// detrás 200 000 movimientos. Con `uno_muy_vendido`, la mitad son solo del 1001.
async fn despues_se_vende(prueba: &Prueba, uno_muy_vendido: bool) {
    let producto = format!(
        "('94094c70-0000-4000-8000-' || lpad((1001 + CASE WHEN {uno_muy_vendido} AND v.version % 2 = 0
                                                          THEN 0 ELSE k % 200 END)::text, 12, '0'))::uuid"
    );
    prueba
        .sql(&format!(
            "ALTER TABLE movimientos_stock DISABLE TRIGGER mover_stock;
             INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                  total_declarado, hora_celular, reloj_celular, hora, marcas, version)
             SELECT u.bodega_id, ('7e47a000-0000-4000-9000-' || lpad(n::text, 12, '0'))::uuid, u.id,
                    gen_random_uuid(), 'yape_plin', 10000, 0, 10000, 10000, h, h, h, '{{}}', 1000 + n
               FROM usuarios u, generate_series(1, 1000) n,
                    LATERAL (SELECT now() - interval '20 days' + n * interval '1 minute' AS h) t
              WHERE u.rol = 'dueno' AND u.bodega_id = '{BODEGA}';
             INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
             SELECT v.bodega_id,
                    ('30013000-0000-4000-8000-' || lpad((v.version * 1000 + k)::text, 12, '0'))::uuid,
                    {producto},
                    'venta', false, -1, v.version, v.usuario_id
               FROM ventas v, generate_series(1, 200) k WHERE v.version > 1000
              ORDER BY v.version, k;
             INSERT INTO venta_lineas
                 (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad, precio,
                  precio_catalogo, importe, movimiento_id)
             SELECT v.bodega_id, v.id, k,
                    {producto},
                    'Producto', 'unidad', 1, 50, 50, 50,
                    ('30013000-0000-4000-8000-' || lpad((v.version * 1000 + k)::text, 12, '0'))::uuid
               FROM ventas v, generate_series(1, 200) k WHERE v.version > 1000
              ORDER BY v.version, k;
             UPDATE productos p SET stock = (SELECT coalesce(sum(cambio), 0) FROM movimientos_stock m
                                              WHERE m.producto_id = p.id AND m.bodega_id = p.bodega_id)
              WHERE p.codigo LIKE '000000000%';
             UPDATE bodegas SET version = 2000000 WHERE id = '{BODEGA}';
             ALTER TABLE movimientos_stock ENABLE TRIGGER mover_stock;"
        ))
        .await;
    // En producción la base saca sus cuentas sola cada tanto.
    prueba.sql("ANALYZE").await;
}

/// Una venta de 200 productos distintos, con 200 000 movimientos posteriores en el libro: abrirla,
/// anularla y repetirlo cumplen el segundo de CA-13.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_una_venta_muy_antigua_se_anula_en_un_segundo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const UN_SEGUNDO: Duration = Duration::from_secs(1);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    doscientos_productos(&prueba).await;
    let lineas: Vec<Value> = (1_001..=1_200).map(|n| linea(n, 1, 50)).collect();
    let antigua = venta(&lineas, yape(), 10_000);
    vender(&app, &token, 1, antigua).await.json(201);
    despues_se_vende(&prueba, false).await;
    let despues = "SELECT count(*)::text FROM movimientos_stock";
    assert_eq!(prueba.filas(despues).await, ["200200"]);

    let mut tiempos = Vec::new();
    for (que, estado) in [("ver", 200), ("anular", 201), ("ver", 200), ("anular", 200)] {
        let inicio = Instant::now();
        let respuesta = match que {
            "ver" => ver_venta(&app, &token, 1).await,
            _ => anular(&app, &token, 1).await,
        };
        tiempos.push((que, inicio.elapsed()));
        respuesta.json(estado);
    }
    for (que, tardo) in &tiempos {
        assert!(*tardo <= UN_SEGUNDO, "{que} tardó {tardo:?}: {tiempos:?}");
    }
}

/// Un solo celular abre muchas veces a la vez la misma venta antigua, de 200 líneas de un producto muy
/// vendido. Ver no hace fila: con las 10 conexiones del programa, otra bodega igual tiene que vender.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_abrir_una_venta_antigua_no_deja_a_otra_sin_vender(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let (_, token) = con_mostrador(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    let grupo = |rol| {
        PgPoolOptions::new()
            .max_connections(10)
            .connect_lazy_with(conexion.clone().username(rol))
    };
    let base = datos::Base::desde_grupos(grupo("mb_tienda"), grupo("mb_plataforma"));
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    doscientos_productos(&prueba).await;
    let antigua = venta(&vec![linea(1_001, 1, 50); 200], yape(), 10_000);
    vender(&app, &token, 1, antigua.clone()).await.json(201);
    despues_se_vende(&prueba, true).await;
    // La misma venta, sin nada detrás.
    vender(&app, &token, 2, antigua).await.json(201);

    for v in [2, 1] {
        let miran: Vec<_> = (0..30)
            .map(|_| {
                let (app, token) = (app.clone(), token.clone());
                tokio::spawn(async move { ver_venta(&app, &token, v).await.estado })
            })
            .collect();
        tokio::time::sleep(Duration::from_millis(20)).await;
        let inicio = Instant::now();
        let respuesta = vender(&app, &ajeno, v, dos()).await;
        let tardo = inicio.elapsed();
        for mira in miran {
            mira.await.unwrap();
        }
        assert_eq!(
            respuesta.estado, 201,
            "la {v}, tras {tardo:?}: {}",
            respuesta.texto
        );
        assert!(tardo < Duration::from_secs(1), "la {v}: {tardo:?}");
    }
}
