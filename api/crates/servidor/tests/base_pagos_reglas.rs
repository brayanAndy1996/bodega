//! Lo que pagar y anular no deben dejar ver, cuánto tardan y qué pasa al migrar (spec 011: CA-16 a
//! CA-18; `contrato/valores.md`). Los pagos están en `base_pagos.rs`, y anular un fiado, en
//! `base_anular_fiado.rs`. Los montos esperados están sacados a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_VENDEDOR: &str = "900480320";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NADA: [&str; 0] = [];
const DIA: i64 = 86_400_000;
const LECHE: u32 = 1;
const PAPA: u32 = 2;

/// 24 leches y 3 kilos de papa, contados, en una bodega de hace 90 días: 4 versiones.
async fn productos(prueba: &Prueba, bodega: &str) {
    for (n, codigo, nombre, forma, precio, hay) in [
        (
            LECHE,
            "7751271021975",
            "Leche Gloria 400 g",
            "unidad",
            450,
            24,
        ),
        (PAPA, "2413860000017", "Papa amarilla", "kilo", 350, 3_000),
    ] {
        prueba
            .producto(bodega, &id(n), codigo, nombre, forma, precio)
            .await;
        prueba
            .mover(bodega, &id(n), "correccion", "conteo", hay)
            .await;
    }
    prueba.desde_hace(bodega, "90 days").await;
}

fn anotado_a(n: u32, total: i64) -> Value {
    venta(&[otro_monto(total)], fiado(n), total)
}

// --- CA-16 ---

/// Sin lo que cambia de una vez a otra: el identificador que la base le pone a un fiado y las horas del
/// servidor, que son las de `desde` en adelante.
fn sin_azar(respuesta: &Respuesta, desde: i64) -> String {
    let cuerpo: Value = serde_json::from_str(&respuesta.texto).unwrap();
    let mut texto = respuesta.texto.clone();
    for movimiento in cuerpo["movimientos"].as_array().into_iter().flatten() {
        if movimiento["tipo"] == "fiado" {
            texto = texto.replace(movimiento["id"].as_str().unwrap(), "azar");
        }
    }
    let mut limpio = String::new();
    let mut cifras = String::new();
    for letra in texto.chars().chain(['\n']) {
        if letra.is_ascii_digit() {
            cifras.push(letra);
            continue;
        }
        let es_hora = cifras.len() == 13 && cifras.parse::<i64>().unwrap() >= desde;
        limpio += if es_hora { "ahora" } else { &cifras };
        cifras.clear();
        limpio.push(letra);
    }
    limpio
}

/// Dos bodegas iguales, salvo que en una hay costos, y en esa todo lo hace el vendedor y en la otra el
/// dueño: registran pagos y anulan fiados igual, y leen lo mismo letra por letra, también en los errores.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_16_el_vendedor_hace_lo_mismo_y_nada_delata_costos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for (bodega, celular, del_vendedor) in [
        (BODEGA, CELULAR, VENDEDOR),
        (OTRA_BODEGA, OTRO_CELULAR, OTRO_VENDEDOR),
    ] {
        prueba.cuenta(bodega, celular).await;
        prueba.vendedor(bodega, del_vendedor).await;
        productos(&prueba, bodega).await;
        prueba.cliente(bodega, 1, "Sra. Carmen", None).await;
        prueba.cliente(bodega, 2, "Lucía del 302", None).await;
    }
    let vende = prueba.sesion(VENDEDOR, DISPOSITIVO, 1).await;
    let dueno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    prueba.costo(BODEGA, &id(LECHE), 7_319, 1).await;
    prueba.costo(BODEGA, &id(PAPA), 250, 1_000).await;
    // Horas del celular de hace rato: así se distinguen de las del servidor.
    let vieja = |cuerpo: Value| con(cuerpo, "hora", reloj() - 60_000);
    let leches = vieja(venta(&[linea(LECHE, 2, 450)], fiado(1), 900));
    let papa = vieja(venta(&[por_peso(PAPA, 677, 350)], fiado(2), 237));
    let suelta = con(anotado_a(1, 1_350), "hora", reloj() - 50_000);
    let desde = reloj();
    let cuenta = |n: u32| format!("{}/cuenta", ruta_cliente(n));
    let anula = || Some(json!({ "hora": 0 }));
    let paga = |monto: i64, medio: &str| Some(datos_de_pago(monto, medio));
    let mut vistos = BTreeSet::new();
    for (metodo, ruta, cuerpo) in [
        ("PUT", ruta_venta(1), Some(leches.clone())),
        ("PUT", ruta_venta(2), Some(papa)),
        ("PUT", ruta_venta(3), Some(suelta)),
        // Una parte, repetida, con otro monto y de más.
        ("PUT", ruta_pago(1, 1), paga(1_000, "efectivo")),
        ("PUT", ruta_pago(1, 1), paga(1_000, "efectivo")),
        ("PUT", ruta_pago(1, 1), paga(1_000, "tarjeta")),
        ("PUT", ruta_pago(1, 2), paga(99_990, "efectivo")),
        ("PUT", ruta_pago(1, 2), paga(857, "efectivo")),
        ("PUT", ruta_pago(1, 2), paga(100, "fiado")),
        ("PUT", ruta_pago(9, 2), paga(100, "efectivo")),
        // Todo, con su redondeo.
        ("PUT", ruta_pago(2, 3), paga(230, "efectivo")),
        ("GET", cuenta(2), None),
        // Anular: queda a favor, se repite y no hay otra.
        ("PUT", ruta_anulacion(2), anula()),
        ("PUT", ruta_anulacion(2), anula()),
        ("PUT", ruta_anulacion(1), anula()),
        ("PUT", ruta_anulacion(9), anula()),
        ("PUT", ruta_venta(1), Some(leches)),
        ("PUT", ruta_pago(2, 4), paga(10, "efectivo")),
        ("GET", cuenta(1), None),
        ("GET", cuenta(2), None),
        ("GET", "/v1/clientes".to_owned(), None),
        ("GET", ruta_venta(1), None),
    ] {
        let mut textos = Vec::new();
        for token in [&vende, &dueno] {
            let respuesta = pedir(&app, metodo, &ruta, Some(token), cuerpo.clone()).await;
            vistos.insert(respuesta.estado);
            textos.push((respuesta.estado, sin_azar(&respuesta, desde)));
        }
        assert_eq!(textos[0], textos[1], "{metodo} {ruta}");
        for palabra in [
            "costo",
            "7319",
            "ganancia",
            "marcas",
            "usuario",
            "vendedor",
            "dueno",
            "dispositivo",
            "d1590517",
        ] {
            assert!(
                !textos[0].1.contains(palabra),
                "{metodo} {ruta}, {palabra}: {}",
                textos[0].1
            );
        }
    }
    assert_eq!(vistos, BTreeSet::from([200, 201, 400, 404, 409, 422]));
    // 13.50 − 10.00, y −2.30.
    let deudas = ["01|350|13|1", "02|-230|12|1"];
    assert_eq!(prueba.deudas().await, [deudas, deudas].concat());
    // Quién fue queda en el libro, y ninguna ruta lo dice.
    let quienes = "SELECT DISTINCT u.rol FROM movimientos_cuenta m
                     JOIN usuarios u ON u.bodega_id = m.bodega_id AND u.id = m.usuario_id
                    WHERE m.bodega_id = ";
    for (bodega, rol) in [(BODEGA, "vendedor"), (OTRA_BODEGA, "dueno")] {
        assert_eq!(prueba.filas(&format!("{quienes}'{bodega}'")).await, [rol]);
    }
}

/// Anular una venta que no es fiada responde letra por letra lo que respondía la 009: sin `cliente`, ni
/// vacío, y con sus campos en el mismo orden.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_16_anular_una_que_no_es_fiada_responde_igual(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    productos(&prueba, BODEGA).await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    prueba.fiado(BODEGA, 1, 90, 857, reloj() - DIA).await;
    let tarjeta = json!({ "medio": "tarjeta" });
    // Lo que se cobra, el redondeo y cómo se escribe el pago. La venta es la leche y 677 g de papa.
    for (v, pago, redondeo, total, escrito) in [
        (
            1,
            efectivo(2_000),
            7,
            680,
            r#"{"medio":"efectivo","paga_con":2000}"#,
        ),
        (2, yape(), 0, 687, r#"{"medio":"yape_plin"}"#),
        (3, tarjeta, 0, 687, r#"{"medio":"tarjeta"}"#),
    ] {
        let lineas = [linea(LECHE, 1, 450), por_peso(PAPA, 677, 350)];
        let cuerpo = venta(&lineas, pago, total);
        vender(&app, &token, v, cuerpo.clone()).await.json(201);
        let anulada = anular(&app, &token, v).await;
        let cuando = anulada.json(201)["venta"]["anulada"].clone();
        assert!(cuando.is_i64());
        // Siembra 6 versiones, y cada vuelta, dos.
        let version = 6 + 2 * v;
        let espera = format!(
            concat!(
                r#"{{"venta":{{"id":"{}","hora":{},"lineas":["#,
                r#"{{"modo":"unidad","nombre":"Leche Gloria 400 g","cantidad":1,"precio":450,"#,
                r#""importe":450,"al_anular":"vuelve"}},"#,
                r#"{{"modo":"peso","nombre":"Papa amarilla","gramos":677,"precio":350,"#,
                r#""importe":237,"al_anular":"vuelve"}}],"#,
                r#""pago":{},"monto_exacto":687,"redondeo":{},"total":{},"anulada":{}}},"#,
                r#""productos":["#,
                r#"{{"id":"{}","codigo":"7751271021975","nombre":"Leche Gloria 400 g","#,
                r#""se_vende_por":"unidad","precio":450,"stock":24,"contado":true,"version":{},"#,
                r#""edicion":1}},"#,
                r#"{{"id":"{}","codigo":"2413860000017","nombre":"Papa amarilla","#,
                r#""se_vende_por":"kilo","precio":350,"stock":3000,"contado":true,"version":{},"#,
                r#""edicion":1}}]}}"#,
            ),
            venta_id(v),
            cuerpo["hora"],
            escrito,
            redondeo,
            total,
            cuando,
            id(LECHE),
            version,
            id(PAPA),
            version,
        );
        assert_eq!(anulada.par(), (201, espera.as_str()));
        let repetida = anular(&app, &token, v).await;
        assert_eq!(repetida.par(), (200, espera.as_str()));
    }
    // Y a la deuda de nadie le pasa nada.
    assert_eq!(prueba.deudas().await, ["01|857|6|1"]);
}

// --- CA-17 ---

const NOMBRE: &str = "Zenobia Quispe Inventada";
const SU_CELULAR: &str = "987123654";

/// Con el programa de verdad y un cliente reconocible: se provoca cada error al pagar, al anular el pago y
/// al anular la venta, y ni su nombre ni su celular salen en un mensaje, en lo que escribe el servidor ni
/// en la bitácora. Los errores de la base traen la fila entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_17_un_nombre_no_sale_al_pagar_ni_al_anular(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (_, dueno) = tienda(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    prueba.cliente(BODEGA, 1, NOMBRE, Some(SU_CELULAR)).await;
    let clave = archivo_de_clave("p011-registro.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "p011-registro",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        // Todo lo que sabe escribir.
        &[("CLAVE_PIN_ARCHIVO", &clave), ("RUST_LOG", "trace")],
    );
    programa.esperar_que_escuche();
    let secretos = [
        "enobia", "uispe", "987123", "987 123", "987-123", &dueno, &vendedor,
    ];
    let limpio = |donde: &str, texto: &str| {
        for secreto in secretos {
            assert!(!texto.contains(secreto), "{donde}: {secreto}: {texto}");
        }
    };
    let mut vistos: Vec<BTreeSet<u16>> = vec![BTreeSet::new(); 3];
    let mut manda = |ruta: &str, token: Option<&str>, cuerpo: Value, estado: u16| {
        let respuesta = programa
            .pedir("PUT", ruta, token, Some(cuerpo))
            .json(estado);
        let cual = if ruta.starts_with(DEL_DUENO) {
            1
        } else if ruta.ends_with("/anulacion") {
            2
        } else {
            0
        };
        if estado >= 400 {
            // El cliente de los dos 409 de un pago va aparte: es para quien lo está anotando.
            let mut error = respuesta.clone();
            let cliente = error.as_object_mut().unwrap().remove("cliente");
            assert_eq!(cliente.is_some(), cual == 0 && estado == 409, "{ruta}");
            limpio(ruta, &error.to_string());
            vistos[cual].insert(estado);
        }
    };
    let (yo, el_vendedor) = (Some(dueno.as_str()), Some(vendedor.as_str()));
    let pago = |monto: i64| datos_de_pago(monto, "efectivo");
    let ya = || json!({ "hora": reloj() });
    programa
        .pedir("PUT", &ruta_venta(1), yo, Some(anotado_a(1, 857)))
        .json(201);
    programa
        .pedir("PUT", &ruta_venta(2), yo, Some(anotado_a(1, 1_000)))
        .json(201);

    // 400: el nombre donde no va, y en la dirección.
    manda(&ruta_pago(1, 1), yo, con(pago(850), "nombre", NOMBRE), 400);
    manda(&ruta_pago(1, 1), yo, con(pago(850), "medio", NOMBRE), 400);
    let en_la_ruta = format!("/v1/clientes/{SU_CELULAR}/pagos/{}", pago_id(1));
    manda(&en_la_ruta, yo, pago(850), 400);
    let en_la_ruta = format!("{}/pagos/Zenobia", ruta_cliente(1));
    manda(&en_la_ruta, yo, pago(850), 400);
    manda(&ruta_anular_pago(1), yo, json!({ "nombre": NOMBRE }), 400);
    manda("/v1/dueno/pagos/Zenobia/anulacion", yo, json!({}), 400);
    manda(&ruta_anulacion(1), yo, con(ya(), "motivo", NOMBRE), 400);
    // 401, 403 y 404.
    manda(&ruta_pago(1, 1), None, pago(850), 401);
    manda(&ruta_anular_pago(1), None, json!({}), 401);
    manda(&ruta_anulacion(1), None, ya(), 401);
    manda(&ruta_pago(9, 1), yo, pago(850), 404);
    manda(&ruta_anular_pago(9), yo, json!({}), 404);
    manda(&ruta_anulacion(9), yo, ya(), 404);
    // 422 y 409.
    manda(&ruta_pago(1, 1), yo, pago(857), 422);
    manda(&ruta_pago(1, 1), yo, pago(9_990), 409);
    manda(&ruta_pago(1, 1), yo, pago(850), 201);
    manda(&ruta_pago(1, 1), yo, pago(840), 409);
    manda(&ruta_anular_pago(1), el_vendedor, json!({}), 403);
    manda(&ruta_anulacion(1), yo, ya(), 201);
    manda(&ruta_anulacion(1), el_vendedor, ya(), 409);

    // 503: la base rechaza la fila del libro o la del cliente, con un error que la trae entera.
    let antes = programa.registro().len();
    for tabla in ["movimientos_cuenta", "clientes"] {
        if tabla == "clientes" {
            romper_cambios(&prueba, tabla).await;
        } else {
            romper(&prueba, tabla).await;
        }
        manda(&ruta_pago(1, 2), yo, pago(10), 503);
        manda(&ruta_anular_pago(1), yo, json!({}), 503);
        manda(&ruta_anulacion(2), yo, ya(), 503);
        reparar(&prueba, tabla).await;
    }
    prueba.sql("REVOKE SELECT ON clientes FROM mb_tienda").await;
    manda(&ruta_pago(1, 2), yo, pago(10), 503);
    prueba.sql("GRANT SELECT ON clientes TO mb_tienda").await;
    assert!(
        programa.registro().len() > antes,
        "los 503 no quedaron registrados"
    );
    // Y lo que sale bien tampoco lo escribe.
    manda(&ruta_pago(1, 2), yo, pago(10), 201);
    manda(&ruta_pago(1, 2), yo, pago(10), 200);
    manda(&ruta_anular_pago(1), yo, json!({}), 201);
    manda(&ruta_anulacion(2), yo, ya(), 201);
    let comunes = [400, 401, 404, 503];
    for (hubo, ademas) in vistos.iter().zip([[409, 422], [403, 403], [409, 409]]) {
        let espera: BTreeSet<u16> = comunes.into_iter().chain(ademas).collect();
        assert_eq!(*hubo, espera);
    }

    limpio("el registro", &programa.registro());
    for fila in prueba.foto(None).await {
        if fila.starts_with("clientes (") {
            assert!(fila.contains(SU_CELULAR), "{fila}");
            continue;
        }
        limpio("la base", &fila);
    }
    // Nada de esto va a la bitácora: el libro dice quién, cuándo y desde qué celular.
    assert_eq!(prueba.anotado(0).await, NADA);
    // 8.57 + 10.00 − 8.50 − 8.57 − 0.10 + 8.50 − 10.00.
    assert_eq!(prueba.deudas().await, ["01|-10|8|1"]);
}

// --- CA-18 ---

/// Lo que hacen los cuatro pedidos de esta spec, del cliente 1 y con los números que se le den.
fn los_cuatro(
    pago_nuevo: u32,
    pago: u32,
    venta: u32,
) -> [(&'static str, String, Option<Value>); 4] {
    [
        (
            "PUT",
            ruta_pago(1, pago_nuevo),
            Some(datos_de_pago(100, "efectivo")),
        ),
        ("PUT", ruta_anular_pago(pago), Some(json!({}))),
        (
            "PUT",
            ruta_anulacion(venta),
            Some(json!({ "hora": reloj() })),
        ),
        ("GET", format!("{}/cuenta", ruta_cliente(1)), None),
    ]
}

/// La base se queda trabada: 503 en 3 segundos, y nada queda a medias.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_18_si_la_base_no_responde(_: PgPoolOptions, conexion: PgConnectOptions) {
    const TRES_SEGUNDOS: Duration = Duration::from_secs(3);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, 1, 1, 2_250, hora).await;
    prueba.fiado(BODEGA, 1, 2, 500, hora).await;
    prueba
        .pago(BODEGA, 1, 1, (1_000, 0), "efectivo", hora + 1)
        .await;
    let foto = prueba.foto(None).await;
    let pedidos = los_cuatro(2, 1, 2);
    // Con la bodega tomada, lo que escribe; con la tabla trabada, todo.
    for (candado, cuantos) in [
        ("SELECT id FROM bodegas FOR UPDATE", 3),
        ("LOCK TABLE movimientos_cuenta IN ACCESS EXCLUSIVE MODE", 4),
    ] {
        let mut fuera = desde_fuera(&prueba).await;
        sqlx::raw_sql(candado).execute(&mut *fuera).await.unwrap();
        // Cada uno en su servidor: así ninguno hace fila detrás de otro.
        let juntos: Vec<_> = pedidos[..cuantos]
            .iter()
            .cloned()
            .map(|(metodo, ruta, cuerpo)| {
                let (app, token) = (prueba.servidor(CLAVE), token.clone());
                tokio::spawn(async move {
                    let inicio = Instant::now();
                    let respuesta = pedir(&app, metodo, &ruta, Some(&token), cuerpo).await;
                    (ruta, respuesta, inicio.elapsed())
                })
            })
            .collect();
        for uno in juntos {
            let (ruta, respuesta, tardo) = uno.await.unwrap();
            assert_eq!(respuesta.par(), NO_DISPONIBLE, "{ruta}, {candado}");
            assert!(tardo <= TRES_SEGUNDOS, "{ruta} tardó {tardo:?}");
        }
        fuera.rollback().await.unwrap();
        assert_eq!(prueba.foto(None).await, foto, "{candado}");
    }
    // Al volver, sirve.
    for (metodo, ruta, cuerpo) in pedidos {
        let respuesta = pedir(&app, metodo, &ruta, Some(&token), cuerpo).await;
        assert!(respuesta.estado < 300, "{ruta}: {}", respuesta.texto);
    }
    // 22.50 + 5.00 − 10.00 − 1.00 + 10.00 − 5.00.
    assert_eq!(prueba.deudas().await, ["01|2150|7|1"]);
}

/// Una base de la 010 con fiados y una venta anulada: migrarla no cambia ninguna fila, sus cuentas se
/// leen igual, y enseguida se paga y se anula lo de antes. Borrar una bodega se lleva todo.
#[sqlx::test(migrations = false)]
async fn ca_18_migrar_una_base_de_la_010(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(9, &prueba.admin).await.unwrap();
    let hora = reloj() - DIA;
    let mut tokens = Vec::new();
    for (n, bodega, celular) in [(1, BODEGA, CELULAR), (2, OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
        tokens.push(prueba.sesion(celular, DISPOSITIVO, n).await);
        productos(&prueba, bodega).await;
        prueba
            .cliente(bodega, 1, "Sra. Carmen", Some("987654321"))
            .await;
        prueba.cliente(bodega, 2, "Lucía del 302", None).await;
        // Puestos a mano: el servidor de ahora ya no escribe en esa base.
        prueba.fiado(bodega, 1, 1, 857, hora).await;
        prueba.fiado(bodega, 1, 2, 1_000, hora + 1).await;
        let vieja = VentaVieja {
            id: venta_id(3),
            rol: "dueno",
            cuerpo: &venta(&[linea(LECHE, 1, 450)], yape(), 450),
            cobro: [450, 0],
            lineas: &[(Some(1), 450, None)],
            marcas: "{}",
        };
        vender_a_mano(&prueba.admin, bodega, vieja).await;
        prueba
            .sql(&format!(
                "UPDATE bodegas SET version = version + 1 WHERE id = '{bodega}';
                 INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                          version)
                 SELECT v.bodega_id, v.id, v.usuario_id, v.dispositivo, now(), b.version
                   FROM ventas v JOIN bodegas b ON b.id = v.bodega_id
                  WHERE b.id = '{bodega}' AND v.medio = 'yape_plin';
                 INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, por_kilo, cambio,
                                                version, usuario_id, anula)
                 SELECT m.bodega_id, m.producto_id, 'anulacion', m.por_kilo, -m.cambio, b.version,
                        m.usuario_id, m.id
                   FROM movimientos_stock m JOIN bodegas b ON b.id = m.bodega_id
                  WHERE b.id = '{bodega}' AND m.tipo = 'venta'"
            ))
            .await;
    }
    let antes = prueba.foto(None).await;
    let de_la_cuenta = |foto: &[String]| {
        let suyas = foto.iter().filter(|f| f.starts_with("movimientos_cuenta"));
        suyas.count()
    };
    assert_eq!(de_la_cuenta(&antes), 4);

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    let antes = con_la_columna_de_la_013(con_las_columnas_de_la_011(antes));
    let antes = con_las_columnas_de_la_017(con_las_columnas_de_la_014(antes));
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        antes
    );
    let app = prueba.servidor(CLAVE);
    let fila = |v: u32, cambio: i64, hora: i64| {
        json!({
            "id": movimiento_id(v), "tipo": "fiado", "hora": hora, "cambio": cambio,
            "venta_id": venta_id(v), "medio": null, "redondeo": 0, "anulado": null,
        })
    };
    for token in &tokens {
        let cuenta = ver_cuenta(&app, token, 1, None).await.json(200);
        let suyos = json!([fila(2, 1_000, hora + 1), fila(1, 857, hora)]);
        assert_eq!(cuenta["movimientos"], suyos);
        assert_eq!(cuenta["cliente"]["deuda"], 1_857);
        // La anulada de antes se repite sin decir de nadie.
        let repetida = anular(&app, token, 3).await.json(200);
        assert_eq!(repetida.get("cliente"), None);
    }
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        antes,
        "leer cambió algo"
    );
    for token in &tokens {
        let pagado = pagar(&app, token, 1, 1, 1_850, "efectivo").await.json(201);
        assert_eq!(pagado["pago"]["redondeo"], 7);
        assert_eq!(pagado["cliente"]["deuda"], 0);
        // El fiado de antes de migrar: queda a favor lo que pagó menos el otro fiado.
        let anulada = anular(&app, token, 1).await.json(201);
        assert_eq!(anulada["cliente"]["deuda"], -850);
        let sin_pago = anular_pago(&app, token, 1).await.json(201);
        assert_eq!(sin_pago["cliente"]["deuda"], 1_000);
    }

    let ajena = prueba.foto(Some(OTRA_BODEGA)).await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{BODEGA}'"))
        .await;
    assert_eq!(prueba.foto(Some(BODEGA)).await, NADA);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, ajena);
}

/// Con 5 000 clientes y 200 000 movimientos, 2 000 de ellos de una persona, pagar, anular y ver su cuenta
/// tardan medio segundo o menos, también anulando lo más antiguo. Se siembra con el disparador apagado:
/// encendido cambiaría miles de veces la misma fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_18_doscientos_mil_movimientos(_: PgPoolOptions, conexion: PgConnectOptions) {
    const MEDIO_SEGUNDO: Duration = Duration::from_millis(500);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    // Un fiado de 8.57 y su pago de 8.50 con Yape, uno por minuto, 100 000 veces: el cliente 1 tiene las
    // 1 000 primeras y debe 70.00, y las demás se reparten entre los otros 4 999. El primer fiado de todos
    // lleva tres céntimos más, para que pagar todo en efectivo los perdone.
    prueba.desde_hace(BODEGA, "1100 days").await;
    prueba
        .sql(&format!(
            "UPDATE bodegas SET version = 200000;
             INSERT INTO clientes (bodega_id, id, nombre, celular, version)
             SELECT '{BODEGA}', ('c11e27e0-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    rpad('Cliente inventado ' || n, 40, 'ñ'), (900000000 + n)::text, 0
               FROM generate_series(1, 5000) n;
             INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, cliente_id, monto_exacto, redondeo,
                  total, total_declarado, hora_celular, reloj_celular, hora, marcas, version)
             SELECT '{BODEGA}', ('7e47a000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid, u.id,
                    '{DISPOSITIVO}', 'fiado', c.id, t.total, 0, t.total, t.total, t.hora, t.hora, t.hora,
                    '{{}}', 2 * n - 1
               FROM usuarios u, generate_series(1, 100000) n,
                    LATERAL (SELECT CASE n WHEN 1 THEN 860 ELSE 857 END AS total,
                                    date_trunc('minute', now()) - (100001 - n) * interval '1 minute'
                                        AS hora) t,
                    LATERAL (SELECT ('c11e27e0-0000-4000-8000-'
                                     || lpad((CASE WHEN n <= 1000 THEN 1
                                                   ELSE 2 + (n - 1001) % 4999 END)::text, 12, '0')
                                    )::uuid AS id) c;
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', total FROM ventas;
             ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda;
             INSERT INTO movimientos_cuenta
                 (bodega_id, id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)
             SELECT bodega_id, ('c0e27a00' || substr(id::text, 9))::uuid, cliente_id, 'fiado', id,
                    total, hora, version, usuario_id
               FROM ventas;
             INSERT INTO movimientos_cuenta
                 (bodega_id, id, cliente_id, tipo, cambio, hora, version, usuario_id, medio, dispositivo)
             SELECT bodega_id, ('9a60a000' || substr(id::text, 9))::uuid, cliente_id, 'pago', -850,
                    hora + interval '1 second', version + 1, usuario_id, 'yape_plin', dispositivo
               FROM ventas;
             ALTER TABLE movimientos_cuenta ENABLE TRIGGER mover_deuda;
             UPDATE clientes c SET (deuda, ultima_vez, version) = (l.suma, l.ultima, l.version)
               FROM (SELECT cliente_id, sum(cambio) AS suma, max(hora) AS ultima,
                            max(version) AS version
                       FROM movimientos_cuenta GROUP BY cliente_id) l
              WHERE l.cliente_id = c.id"
        ))
        .await;
    let cuantos = format!(
        "SELECT concat_ws('|', (SELECT count(*) FROM clientes),
                               (SELECT count(*) FROM movimientos_cuenta),
                               (SELECT count(*) FROM movimientos_cuenta WHERE cliente_id = '{uno}'),
                               (SELECT deuda FROM clientes WHERE id = '{uno}'))",
        uno = cliente_id(1)
    );
    assert_eq!(prueba.filas(&cuantos).await, ["5000|200000|2000|7003"]);
    // En producción la base saca sus cuentas sola cada tanto.
    prueba.sql("ANALYZE").await;

    let mut peor = (Duration::ZERO, String::new());
    let mut medida = async |metodo: &str, ruta: String, cuerpo: Option<Value>| {
        let inicio = Instant::now();
        let respuesta = pedir(&app, metodo, &ruta, Some(&token), cuerpo).await;
        let tardo = inicio.elapsed();
        if tardo > peor.0 {
            peor = (tardo, format!("{metodo} {ruta}"));
        }
        assert!(respuesta.estado < 300, "{ruta}: {}", respuesta.texto);
        respuesta.json(respuesta.estado)
    };
    // Las 40 páginas de la cuenta larga.
    let mut vistos: Vec<Value> = Vec::new();
    loop {
        let sigue = vistos.last().map(|m| m["id"].as_str().unwrap());
        let sigue = sigue.map(|id| format!("?despues_de={id}"));
        let ruta = format!("{}/cuenta{}", ruta_cliente(1), sigue.unwrap_or_default());
        let pagina = medida("GET", ruta, None).await;
        vistos.extend(pagina["movimientos"].as_array().unwrap().iter().cloned());
        if pagina["hay_mas"] == false {
            break;
        }
        assert!(vistos.len() < 3_000, "no termina");
    }
    assert_eq!(vistos.len(), 2_000);
    assert_eq!(suma_de_la_cuenta(&vistos), 7_003);
    // Pagar todo, y repetirlo. Después, anular lo más antiguo, que mira la cuenta entera, y lo último. El
    // primer fiado se lleva el redondeo del pago que dejó la cuenta en cero.
    let hora = || Some(json!({ "hora": reloj() }));
    let nada = || Some(json!({}));
    for (ruta, cuerpo, deuda) in [
        (
            ruta_pago(1, 200_001),
            Some(datos_de_pago(7_000, "efectivo")),
            0,
        ),
        (
            ruta_pago(1, 200_001),
            Some(datos_de_pago(7_000, "efectivo")),
            0,
        ),
        (ruta_anulacion(1), hora(), -857),
        (ruta_anulacion(1), hora(), -857),
        (ruta_anular_pago(1), nada(), -7),
        (ruta_anular_pago(1), nada(), -7),
        (ruta_anular_pago(500), nada(), 843),
        (ruta_anular_pago(200_001), nada(), 7_843),
        (ruta_anulacion(1_000), hora(), 6_986),
        // Y a uno que tiene 20 fiados con sus pagos: debía 1.40.
        (
            ruta_pago(2, 200_002),
            Some(datos_de_pago(140, "efectivo")),
            0,
        ),
    ] {
        let respuesta = medida("PUT", ruta.clone(), cuerpo).await;
        assert_eq!(respuesta["cliente"]["deuda"], deuda, "{ruta}");
    }
    let (tardo, cual) = peor;
    assert!(tardo <= MEDIO_SEGUNDO, "{cual} tardó {tardo:?}");
}
