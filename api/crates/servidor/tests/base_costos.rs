//! Lo que cuesta cada producto, por las rutas del dueño y con la base en marcha (spec 005: CA-2,
//! CA-3, CA-7, CA-10 a CA-13, CA-15 y CA-17; `contrato/valores.md`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const CODIGO: &str = "7750000000014";

/// Lo que nunca debe salir de las rutas del dueño: un monto que no se confunde con otro número, y
/// a quién se le compró.
const SECRETO: i64 = 7_319_083;
const PROVEEDOR: &str = "Molino secreto";

/// El pan nuevo, tal como se escribe.
fn escrito() -> Value {
    datos(Some(CODIGO), "Pan francés", 30)
}

/// El pan por unidad, contado y con `stock`.
fn pan(stock: i64, version: i64, edicion: i32) -> Value {
    json!({
        "id": id(1), "codigo": CODIGO, "nombre": "Pan francés", "se_vende_por": "unidad",
        "precio": 30, "stock": stock, "contado": true, "version": version, "edicion": edicion,
    })
}

/// Un producto como lo ve el dueño, con lo pagado y lo que llegó.
fn vista(producto: Value, costo: Option<(i64, i64)>) -> Value {
    let costo = costo.map(|(pagado, cantidad)| json!({ "pagado": pagado, "cantidad": cantidad }));
    json!({ "producto": producto, "costo": costo })
}

async fn costo_de(app: &Router, token: &str, n: u32) -> Value {
    ver_con_costo(app, token, n).await.json(200)["costo"].clone()
}

/// Hace que la base rechace toda fila nueva de esa tabla.
async fn romper(prueba: &Prueba, tabla: &str) {
    prueba
        .sql(&format!(
            "CREATE OR REPLACE FUNCTION rechazar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'no cabe %', NEW USING DETAIL = NEW::text; END $$;
             CREATE TRIGGER rechazar BEFORE INSERT ON {tabla}
                 FOR EACH ROW EXECUTE FUNCTION rechazar()"
        ))
        .await;
}

// --- CA-2 y CA-3 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_ca_03_el_costo_sale_de_lo_pagado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    // Tres gaseosas por S/ 10.00: se guardan los dos números, sin dividir.
    let gaseosa = datos(Some("96385074"), "Gaseosa inventada", 350);
    guardar(&app, &token, &id(2), gaseosa).await.json(201);
    let sin_saber = ver_con_costo(&app, &token, 2).await.json(200);
    assert_eq!(sin_saber["costo"], Value::Null);
    assert_eq!(sin_saber.as_object().unwrap().len(), 2);
    let tres = compra(llegada(2, 3), Some(1000), None);
    comprar(&app, &token, 1, tres).await.json(201);
    let exacto = json!({ "pagado": 1000, "cantidad": 3 });
    assert_eq!(costo_de(&app, &token, 2).await, exacto);

    // CA-3 y CO-05: costaba 3.80, llegan 10 por S/ 42.00 y pasa a 4.20.
    let respuesta = guardar_con_costo(&app, &token, 1, leche(), Some(380)).await;
    let costo = respuesta.json(201)["costo"].clone();
    assert_eq!(costo, json!({ "pagado": 380, "cantidad": 1 }));
    let diez = compra(llegada(1, 10), Some(4_200), None);
    let respuesta = comprar(&app, &token, 2, diez).await;
    let nuevo = json!({ "pagado": 4_200, "cantidad": 10 });
    assert_eq!(respuesta.json(201)["costo"], nuevo);
    // Sin lo pagado no cambia, la anote el dueño o por la ruta de todos.
    let cinco = compra(llegada(1, 5), None, Some("Molino inventado"));
    let respuesta = comprar(&app, &token, 3, cinco).await;
    assert_eq!(respuesta.json(201)["costo"], nuevo);
    recibir(&app, &token, 4, llegada(1, 5)).await.json(201);
    assert_eq!(costo_de(&app, &token, 1).await, nuevo);
    // Y el de otro producto, tampoco.
    assert_eq!(costo_de(&app, &token, 2).await, exacto);
    assert_eq!(
        prueba.costos().await,
        [
            "02|unidad|1000|3|2|900480317",
            "01|unidad|380|1|3|900480317",
            "01|unidad|4200|10|4|900480317",
        ]
    );
}

// --- CA-7 ---

/// Se escribe un costo viendo S/ 3.80 y, mientras tanto, otro celular anota una compra. Vale el de
/// la compra hasta que la persona vea el nuevo y decida.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_costo_escrito_viendo_otro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let editado = |precio: i64| con(con(escrito(), "precio", precio), "edicion", 1);
    let galleta = datos(Some("96385074"), "Galleta inventada", 100);
    guardar(&app, &token, &id(2), galleta).await.json(201);
    // Al crear, lo que se veía no importa.
    let nuevo = con(escrito(), "stock", 5);
    let creado = cambiar_costo(&app, &token, 1, nuevo, 380, Some((7, 7))).await;
    assert_eq!(creado.json(201), vista(pan(5, 2, 1), Some((380, 1))));
    let llega = compra(llegada(1, 10), Some(4_200), None);
    comprar(&app, &token, 1, llega).await.json(201);

    let foto = prueba.foto(None).await;
    for visto in [
        Some((380, 1)),
        None,
        // Es el par exacto, no lo que se muestra de uno.
        Some((420, 1)),
        Some((4_200, 11)),
        Some((4_201, 10)),
    ] {
        let respuesta = cambiar_costo(&app, &token, 1, editado(30), 390, visto).await;
        choque(&respuesta, PRODUCTO_CAMBIADO, &pan(15, 3, 1));
        // Con otro cambio en el mismo pedido no se guarda la mitad.
        let respuesta = cambiar_costo(&app, &token, 1, editado(35), 390, visto).await;
        choque(&respuesta, PRODUCTO_CAMBIADO, &pan(15, 3, 1));
    }
    // Se avisa antes que del código de otro producto; y sin el producto, 404.
    let repetido = con(editado(30), "codigo", "96385074");
    let respuesta = cambiar_costo(&app, &token, 1, repetido, 390, Some((380, 1))).await;
    choque(&respuesta, PRODUCTO_CAMBIADO, &pan(15, 3, 1));
    let respuesta = cambiar_costo(&app, &token, 8, editado(30), 390, Some((380, 1))).await;
    assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE);
    // El que ya se muestra no es un cambio, se viera lo que se viera.
    let respuesta = cambiar_costo(&app, &token, 1, editado(30), 420, Some((380, 1))).await;
    let de_la_compra = vista(pan(15, 3, 1), Some((4_200, 10)));
    assert_eq!(respuesta.json(200), de_la_compra);
    assert_eq!(prueba.foto(None).await, foto);
    assert_eq!(ver_con_costo(&app, &token, 1).await.json(200), de_la_compra);

    // El segundo toque, viendo el de ahora, se guarda. Repetirlo da 200 aunque lo que veía ya no
    // sea el de ahora.
    let viendo = Some((4_200, 10));
    let queda = vista(pan(15, 3, 1), Some((390, 1)));
    let respuesta = cambiar_costo(&app, &token, 1, editado(30), 390, viendo).await;
    assert_eq!(respuesta.json(200), queda);
    let foto = prueba.foto(None).await;
    for visto in [viendo, Some((380, 1)), None] {
        let respuesta = cambiar_costo(&app, &token, 1, editado(30), 390, visto).await;
        assert_eq!(respuesta.json(200), queda, "{visto:?}");
    }
    assert_eq!(prueba.foto(None).await, foto);
    assert_eq!(prueba.costos().await.len(), 3);

    // Sin escribir un costo, lo que se veía no se mira.
    let cuerpo = json!({
        "datos": editado(35), "costo": null, "costo_visto": { "pagado": 7, "cantidad": 7 },
    });
    let respuesta = poner(&app, &token, &ruta_dueno(1), cuerpo).await;
    let caro = con(pan(15, 5, 2), "precio", 35);
    assert_eq!(respuesta.json(200), vista(caro, Some((390, 1))));

    // De uno que nunca tuvo costo: vale no ver ninguno, y no vale decir que se veía otro.
    let galleta = datos(Some("96385074"), "Galleta inventada", 100);
    let galleta = con(galleta, "edicion", 1);
    let respuesta = cambiar_costo(&app, &token, 2, galleta.clone(), 60, Some((50, 1))).await;
    assert_eq!(respuesta.json(409)["codigo"], "producto_cambiado");
    let respuesta = cambiar_costo(&app, &token, 2, galleta, 60, None).await;
    let costo = respuesta.json(200)["costo"].clone();
    assert_eq!(costo, json!({ "pagado": 60, "cantidad": 1 }));
}

/// Dos celulares del dueño escriben otro costo a la vez, y después uno compra mientras el otro
/// escribe: nunca se pisa lo que alguien no vio.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_dos_costos_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    guardar_con_costo(&app, &token, 1, escrito(), Some(20))
        .await
        .json(201);
    let escribir = |costo: i64, visto: i64| {
        json!({
            "datos": con(escrito(), "edicion", 1), "costo": costo,
            "costo_visto": { "pagado": visto, "cantidad": 1 },
        })
    };
    let envios = vec![
        (token.as_str(), ruta_dueno(1), escribir(21, 20)),
        (otro.as_str(), ruta_dueno(1), escribir(22, 20)),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [200, 409]);
    let vale = if respuestas[0].estado == 200 { 21 } else { 22 };
    let costo = costo_de(&app, &token, 1).await;
    assert_eq!(costo, json!({ "pagado": vale, "cantidad": 1 }));

    let llega = compra(llegada(1, 10), Some(420), None);
    let envios = vec![
        (token.as_str(), ruta_dueno(1), escribir(25, vale)),
        (otro.as_str(), ruta_compra(1), llega),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    respuestas[1].json(201);
    assert!(matches!(respuestas[0].estado, 200 | 409));
    // Si la compra fue segunda, vale por ser la última; si fue primera, porque el otro no la vio.
    let costo = costo_de(&app, &token, 1).await;
    assert_eq!(costo, json!({ "pagado": 420, "cantidad": 10 }));
}

// --- CA-10 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_crear_con_stock_y_costo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let nuevo = con(escrito(), "stock", 60);
    let creado = vista(pan(60, 1, 1), Some((55, 1)));

    let respuesta = guardar_con_costo(&app, &token, 1, nuevo.clone(), Some(55)).await;
    assert_eq!(respuesta.json(201), creado);
    assert_eq!(
        prueba.libro().await,
        ["correccion|al_crear|01|unidad|60|1|900480317"]
    );
    let suyo = prueba.filas("SELECT id::text FROM movimientos_stock").await;
    assert_eq!(suyo, [id(1)]);
    assert_eq!(prueba.costos().await, ["01|unidad|55|1|1|900480317"]);
    assert_eq!(prueba.compras().await, Vec::<String>::new());
    assert_eq!(
        prueba.anotado(0).await,
        ["producto_creado|900480317|01|-|30"]
    );

    // El mismo pedido. Sin costo, o con edición y sin stock, son los mismos datos.
    let foto = prueba.foto(None).await;
    let editado = con(escrito(), "edicion", 1);
    for (cuerpo, costo) in [
        (nuevo.clone(), Some(55)),
        (nuevo.clone(), None),
        (editado.clone(), Some(55)),
        (editado, None),
    ] {
        let respuesta = guardar_con_costo(&app, &token, 1, cuerpo.clone(), costo).await;
        assert_eq!(respuesta.json(200), creado, "{cuerpo} {costo:?}");
    }
    // Por la ruta de todos también, y no dice lo que cuesta.
    let respuesta = guardar(&app, &token, &id(1), nuevo.clone()).await;
    assert_eq!(respuesta.json(200), pan(60, 1, 1));
    // Con otro stock, sin stock o con otro costo, no es el mismo.
    for (stock, costo) in [
        (json!(50), Some(55)),
        (json!(0), Some(55)),
        (Value::Null, Some(55)),
        (Value::Null, None),
        (json!(60), Some(56)),
    ] {
        let cuerpo = con(nuevo.clone(), "stock", stock);
        let respuesta = guardar_con_costo(&app, &token, 1, cuerpo.clone(), costo).await;
        choque(&respuesta, PRODUCTO_CAMBIADO, &pan(60, 1, 1));
        if costo.is_none() {
            let respuesta = guardar(&app, &token, &id(1), cuerpo).await;
            choque(&respuesta, PRODUCTO_CAMBIADO, &pan(60, 1, 1));
        }
    }
    assert_eq!(prueba.foto(None).await, foto);

    // Vale el stock que se puso al crear, no el de ahora.
    let cuenta = correccion(1, 60, 50, Some("conteo"));
    corregir(&app, &token, 1, cuenta).await.json(201);
    let respuesta = guardar_con_costo(&app, &token, 1, nuevo.clone(), Some(55)).await;
    assert_eq!(respuesta.json(200), vista(pan(50, 2, 1), Some((55, 1))));
    let cincuenta = con(nuevo.clone(), "stock", 50);
    let respuesta = guardar_con_costo(&app, &token, 1, cincuenta, Some(55)).await;
    choque(&respuesta, PRODUCTO_CAMBIADO, &pan(50, 2, 1));

    // Si el costo ya es otro, repetir la creación tampoco vale; sin costo, sí.
    let llega = compra(llegada(1, 10), Some(700), None);
    comprar(&app, &token, 1, llega).await.json(201);
    let respuesta = guardar_con_costo(&app, &token, 1, nuevo.clone(), Some(55)).await;
    choque(&respuesta, PRODUCTO_CAMBIADO, &pan(60, 3, 1));
    let respuesta = guardar_con_costo(&app, &token, 1, nuevo.clone(), None).await;
    assert_eq!(respuesta.json(200), vista(pan(60, 3, 1), Some((700, 10))));

    // El código de otro: se dice cuál es, y no lo que cuesta.
    let respuesta = guardar_con_costo(&app, &token, 2, nuevo, Some(99)).await;
    choque(&respuesta, CODIGO_REPETIDO, &pan(60, 3, 1));
}

/// Vacío y 0 son distintos. Por kilo, el costo es el de 1 000 g.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_crear_sin_stock_con_0_y_por_kilo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let galleta = datos(Some("96385074"), "Galleta inventada", 100);
    let con_cero = con(galleta.clone(), "stock", 0);
    let creado = guardar_con_costo(&app, &token, 1, escrito(), None).await;
    let sin_contar = con(pan(0, 1, 1), "contado", false);
    assert_eq!(creado.json(201), vista(sin_contar.clone(), None));
    let creado = guardar_con_costo(&app, &token, 2, con_cero.clone(), None).await;
    let agotado = creado.json(201)["producto"].clone();
    assert_eq!(
        (&agotado["stock"], &agotado["contado"]),
        (&json!(0), &json!(true))
    );
    assert_eq!(
        prueba.libro().await,
        ["correccion|al_crear|02|unidad|0|2|900480317"]
    );
    let foto = prueba.foto(None).await;
    for (n, bien, mal, ahora) in [
        (1, escrito(), con(escrito(), "stock", 0), sin_contar),
        (2, con_cero, galleta, agotado),
    ] {
        let respuesta = guardar_con_costo(&app, &token, n, bien, None).await;
        assert_eq!(respuesta.json(200), vista(ahora.clone(), None));
        let respuesta = guardar_con_costo(&app, &token, n, mal, None).await;
        choque(&respuesta, PRODUCTO_CAMBIADO, &ahora);
    }
    assert_eq!(prueba.foto(None).await, foto);

    let queso = con(datos(None, "Queso fresco", 2_800), "se_vende_por", "kilo");
    let queso = con(queso, "stock", 2_500);
    let respuesta = guardar_con_costo(&app, &token, 3, queso, Some(1_900)).await;
    let creado = respuesta.json(201);
    assert_eq!(
        creado["costo"],
        json!({ "pagado": 1_900, "cantidad": 1_000 })
    );
    assert_eq!(creado["producto"]["stock"], 2_500);
    assert_eq!(
        prueba.libro().await[1],
        "correccion|al_crear|03|kilo|2500|3|900480317"
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_veinte_a_la_vez_crean_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let cuerpo = json!({ "datos": con(escrito(), "stock", 60), "costo": 55 });
    let envios = vec![(token.as_str(), ruta_dueno(1), cuerpo); 20];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let mut esperados = vec![200; 19];
    esperados.push(201);
    assert_eq!(estados(&respuestas), esperados);
    for respuesta in respuestas {
        let creado = vista(pan(60, 1, 1), Some((55, 1)));
        assert_eq!(respuesta.json(respuesta.estado), creado);
    }
    assert_eq!(prueba.libro().await.len(), 1);
    assert_eq!(prueba.costos().await.len(), 1);
}

/// Si una de las partes no se puede guardar, no queda ninguna.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_todo_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let galleta = datos(Some("96385074"), "Galleta inventada", 100);
    guardar(&app, &token, &id(2), galleta).await.json(201);
    let nuevo = json!({ "datos": con(escrito(), "stock", 60), "costo": 55 });
    let llega = compra(llegada(2, 5), Some(100), Some("Molino inventado"));
    let foto = prueba.foto(None).await;
    for (tabla, rutas) in [
        ("costos", vec![ruta_dueno(1), ruta_compra(1)]),
        ("movimientos_stock", vec![ruta_dueno(1), ruta_compra(1)]),
        ("compras", vec![ruta_compra(1)]),
    ] {
        romper(&prueba, tabla).await;
        for ruta in rutas {
            let cuerpo = if ruta.contains("llegadas") {
                &llega
            } else {
                &nuevo
            };
            let respuesta = poner(&app, &token, &ruta, cuerpo.clone()).await;
            assert_eq!(respuesta.par(), NO_DISPONIBLE, "{tabla} {ruta}");
            assert_eq!(prueba.foto(None).await, foto, "{tabla} {ruta}");
        }
        prueba
            .sql(&format!("DROP TRIGGER rechazar ON {tabla}"))
            .await;
    }
    let respuesta = poner(&app, &token, &ruta_dueno(1), nuevo).await;
    assert_eq!(respuesta.json(201), vista(pan(60, 2, 1), Some((55, 1))));
    let respuesta = poner(&app, &token, &ruta_compra(1), llega).await;
    assert_eq!(respuesta.json(201)["producto"]["stock"], 5);
}

// --- CA-11 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_editar_no_toca_el_costo_exacto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let nombrado =
        |nombre: &str, edicion: i32| con(datos(Some(CODIGO), nombre, 30), "edicion", edicion);
    guardar(&app, &token, &id(1), con(escrito(), "stock", 3))
        .await
        .json(201);
    let doce = compra(llegada(1, 12), Some(1000), None);
    comprar(&app, &token, 1, doce).await.json(201);
    let vistas = prueba.anotado(0).await.len();

    // Se ve «S/ 0.83»: enviarlo, o no enviar nada, deja 1000 entre 12.
    for (edicion, nombre, costo) in [(1, "Pan de yema", Some(83)), (2, "Pan de agua", None)] {
        let respuesta = guardar_con_costo(&app, &token, 1, nombrado(nombre, edicion), costo).await;
        let producto = pan(15, i64::from(edicion) + 2, edicion + 1);
        let queda = vista(con(producto, "nombre", nombre), Some((1000, 12)));
        assert_eq!(respuesta.json(200), queda);
    }
    let foto = prueba.foto(None).await;
    let respuesta = guardar_con_costo(&app, &token, 1, nombrado("Pan de agua", 3), Some(83)).await;
    let agua = |version: i64, edicion: i32| con(pan(15, version, edicion), "nombre", "Pan de agua");
    assert_eq!(respuesta.json(200), vista(agua(4, 3), Some((1000, 12))));
    assert_eq!(prueba.foto(None).await, foto);
    assert_eq!(prueba.costos().await, ["01|unidad|1000|12|2|900480317"]);

    // Con la edición de antes y otro costo, choca. Con la de ahora, vale el escrito, y ni la
    // edición ni la versión se mueven.
    let visto = Some((1000, 12));
    let viejo = nombrado("Pan de agua", 2);
    let respuesta = cambiar_costo(&app, &token, 1, viejo, 84, visto).await;
    choque(&respuesta, PRODUCTO_CAMBIADO, &agua(4, 3));
    assert_eq!(prueba.foto(None).await, foto);
    for edicion in [3, 3] {
        // La segunda vez ya está guardado así.
        let cuerpo = nombrado("Pan de agua", edicion);
        let respuesta = cambiar_costo(&app, &token, 1, cuerpo, 84, visto).await;
        assert_eq!(respuesta.json(200), vista(agua(4, 3), Some((84, 1))));
    }
    assert_eq!(
        prueba.costos().await,
        [
            "01|unidad|1000|12|2|900480317",
            "01|unidad|84|1|5|900480317"
        ]
    );
    // El monto no va en la bitácora.
    assert_eq!(
        prueba.anotado(vistas).await,
        [
            "nombre_cambiado|900480317|01|-|-",
            "nombre_cambiado|900480317|01|-|-",
            "costo_cambiado|900480317|01|-|-",
        ]
    );
    // Editar por la ruta de todos no lo toca.
    let respuesta = guardar(&app, &token, &id(1), nombrado("Pan francés", 3)).await;
    assert_eq!(respuesta.json(200), pan(15, 6, 4));
    let costo = costo_de(&app, &token, 1).await;
    assert_eq!(costo, json!({ "pagado": 84, "cantidad": 1 }));
}

// --- CA-12 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_pasar_a_kilo_y_volver(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let nuevo = con(escrito(), "stock", 24);
    guardar_con_costo(&app, &token, 1, nuevo, Some(55))
        .await
        .json(201);
    let guardar_por = async |forma: &str, edicion: i32, costo: Option<i64>| {
        let cuerpo = con(con(escrito(), "edicion", edicion), "se_vende_por", forma);
        let respuesta = guardar_con_costo(&app, &token, 1, cuerpo, costo).await;
        respuesta.json(200)
    };
    // Al cambiar de forma no se mira qué costo se veía: era el de la otra.
    let cambiar_a = async |forma: &str, edicion: i32, costo: i64, visto: (i64, i64)| {
        let cuerpo = con(con(escrito(), "edicion", edicion), "se_vende_por", forma);
        let respuesta = cambiar_costo(&app, &token, 1, cuerpo, costo, Some(visto)).await;
        respuesta.json(200)
    };
    let queda = |forma: &str, version: i64, edicion: i32, costo| {
        let producto = con(pan(0, version, edicion), "se_vende_por", forma);
        vista(con(producto, "contado", false), costo)
    };

    assert_eq!(
        guardar_por("kilo", 1, None).await,
        queda("kilo", 2, 2, None)
    );
    let del_cambio = [
        "correccion|al_crear|01|unidad|24|1|900480317",
        "correccion|cambio_de_forma|01|unidad|-24|2|900480317",
    ];
    assert_eq!(prueba.libro().await, del_cambio);
    let mut anotado = prueba.anotado(1).await;
    anotado.sort();
    assert_eq!(
        anotado,
        [
            "forma_de_venta_cambiada|900480317|01|0|1",
            "stock_corregido|900480317|01|24|-",
        ]
    );
    // El mismo número que por unidad es otro costo: el de un kilo.
    let por_kilo = Some((55, 1_000));
    assert_eq!(
        guardar_por("kilo", 2, Some(55)).await,
        queda("kilo", 2, 2, por_kilo)
    );
    // De vuelta: reaparece el costo de antes, y el stock no. Ya no había nada que descontar.
    let por_unidad = Some((55, 1));
    assert_eq!(
        guardar_por("unidad", 2, None).await,
        queda("unidad", 4, 3, por_unidad)
    );
    // Un costo en el mismo pedido es ya por la forma nueva.
    let nuevo = Some((380, 1_000));
    assert_eq!(
        cambiar_a("kilo", 3, 380, (55, 1)).await,
        queda("kilo", 5, 4, nuevo)
    );
    // Al volver con el último costo de esa forma no se agrega otra fila.
    assert_eq!(
        cambiar_a("unidad", 4, 55, (380, 1_000)).await,
        queda("unidad", 6, 5, por_unidad)
    );
    assert_eq!(prueba.libro().await, del_cambio);
    assert_eq!(
        prueba.costos().await,
        [
            "01|unidad|55|1|1|900480317",
            "01|kilo|55|1000|3|900480317",
            "01|kilo|380|1000|5|900480317",
        ]
    );
}

// --- CA-13 ---

/// Los 422 al guardar un producto, en su orden y antes que el 404; y lo que justo entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_los_topes_al_guardar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let foto = prueba.foto(None).await;
    let kilo = con(escrito(), "se_vende_por", "kilo");
    let mal = json!({
        "codigo": "1", "nombre": "¡!", "se_vende_por": "unidad", "precio": 0, "stock": -1,
    });
    let con_codigo = con(mal.clone(), "codigo", CODIGO);
    let con_nombre = con(con_codigo.clone(), "nombre", "Pan francés");
    let con_precio = con(con_nombre.clone(), "precio", 30);
    let mut casos = vec![
        (mal, Some(0), CODIGO_INVALIDO),
        (con_codigo, Some(0), NOMBRE_DE_PRODUCTO_INVALIDO),
        (con_nombre, Some(0), PRECIO_INVALIDO),
        (con_precio, Some(0), CANTIDAD_INVALIDA),
        (con(escrito(), "stock", 60), Some(0), COSTO_INVALIDO),
        // Al editar uno que no existe, antes que el 404.
        (con(escrito(), "edicion", 1), Some(0), COSTO_INVALIDO),
    ];
    for stock in [-1, 100_000, i64::MAX, i64::MIN] {
        let cuerpo = con(escrito(), "stock", stock);
        casos.push((cuerpo, None, CANTIDAD_INVALIDA));
    }
    for stock in [-1, 10_000_000] {
        casos.push((con(kilo.clone(), "stock", stock), None, CANTIDAD_INVALIDA));
    }
    for costo in [0, -1, 10_000_000, i64::MAX, i64::MIN] {
        casos.push((escrito(), Some(costo), COSTO_INVALIDO));
    }
    for (cuerpo, costo, esperado) in casos {
        let respuesta = guardar_con_costo(&app, &token, 1, cuerpo.clone(), costo).await;
        assert_eq!(respuesta.par(), esperado, "{cuerpo} {costo:?}");
        if esperado != COSTO_INVALIDO {
            let respuesta = guardar(&app, &token, &id(1), cuerpo.clone()).await;
            assert_eq!(respuesta.par(), esperado, "{cuerpo}");
        }
    }
    let ajeno = datos(Some("20000004"), "Queso fresco", 900);
    let respuesta = guardar_con_costo(&app, &token, 1, ajeno, Some(55)).await;
    assert_eq!(respuesta.par(), DE_OTRA_TIENDA);
    assert_eq!(prueba.foto(None).await, foto);

    for (n, forma, stock, costo) in [
        (1, "unidad", 99_999, 9_999_999),
        (2, "kilo", 9_999_999, 1),
        (3, "unidad", 0, 1),
    ] {
        let cuerpo = con(datos(None, "Al límite", 1), "se_vende_por", forma);
        let cuerpo = con(cuerpo, "stock", stock);
        let respuesta = guardar_con_costo(&app, &token, n, cuerpo, Some(costo)).await;
        let creado = respuesta.json(201);
        assert_eq!(creado["producto"]["stock"], stock);
        assert_eq!(creado["costo"]["pagado"], costo);
    }
}

// --- CA-15 ---

/// Un pedido bien hecho para esa operación, sin escribir su caso a mano: una ruta nueva entra sola.
async fn pedido_de(
    openapi: &Value,
    app: &Router,
    token: &str,
    (metodo, ruta, operacion): &(String, String, &Value),
    id: &str,
) -> Respuesta {
    let ruta: Vec<&str> = ruta
        .split('/')
        .map(|parte| if parte.starts_with('{') { id } else { parte })
        .collect();
    let esquema = &operacion["requestBody"]["content"]["application/json"]["schema"];
    let cuerpo = (!esquema.is_null()).then(|| ejemplo(openapi, esquema, id));
    pedir(app, metodo, &ruta.join("/"), Some(token), cuerpo).await
}

/// El pan con un costo y un proveedor secretos, una galleta sin costo y una yuca de otra bodega.
/// Da las sesiones del dueño y de un vendedor.
async fn con_secretos(prueba: &Prueba) -> (Router, String, String) {
    let (app, dueno) = tienda(prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    prueba
        .producto(BODEGA, &id(1), CODIGO, "Pan francés", "unidad", 30)
        .await;
    prueba
        .producto(
            BODEGA,
            &id(2),
            "96385074",
            "Galleta inventada",
            "unidad",
            100,
        )
        .await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba
        .producto(OTRA_BODEGA, &id(9), "96385074", "Yuca ajena", "unidad", 380)
        .await;
    prueba.costo(OTRA_BODEGA, &id(9), 1_900, 5).await;
    let cuerpo = compra(llegada(1, 50), Some(SECRETO), Some(PROVEEDOR));
    comprar(&app, &dueno, 1, cuerpo).await.json(201);
    (app, dueno, vendedor)
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_un_vendedor_recibe_403_en_toda_ruta_del_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_secretos(&prueba).await;
    let contrato = contrato();
    let del_dueno: Vec<_> = operaciones(&contrato)
        .into_iter()
        .filter(|(_, ruta, _)| ruta.starts_with(DEL_DUENO))
        .collect();
    assert!(del_dueno.len() >= 3);
    let foto = prueba.foto(None).await;
    for operacion in &del_dueno {
        let titulo = format!("{} {}", operacion.0, operacion.1);
        // Con costo, sin costo, inexistente y ajeno: la misma respuesta. También si el
        // identificador es el de una llegada que ya está.
        for id in [id(1), id(2), id(8), id(9), llegada_id(1)] {
            let respuesta = pedido_de(&contrato, &app, &vendedor, operacion, &id).await;
            assert_eq!(respuesta.par(), SOLO_DUENO, "{titulo} {id}");
        }
    }
    // Lo que daría 422 tampoco se le dice; lo que no se entiende, sí. Sin sesión, 401.
    let (nueva, mala) = (con(escrito(), "stock", -1), con(escrito(), "contado", true));
    let respuesta = guardar_con_costo(&app, &vendedor, 3, nueva, Some(0)).await;
    assert_eq!(respuesta.par(), SOLO_DUENO);
    let en_cero = compra(llegada(1, 0), Some(0), Some(""));
    let respuesta = comprar(&app, &vendedor, 3, en_cero).await;
    assert_eq!(respuesta.par(), SOLO_DUENO);
    let respuesta = guardar_con_costo(&app, &vendedor, 3, mala, None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    let respuesta = comprar(&app, &vendedor, 3, llegada(1, 5)).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    let respuesta = pedir(&app, "GET", "/v1/dueno/productos/1", Some(&vendedor), None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    let respuesta = pedir(&app, "GET", &ruta_dueno(1), None, None).await;
    assert_eq!(respuesta.par(), SESION_CERRADA);
    assert_eq!(prueba.foto(None).await, foto);

    // Los mismos pedidos, hechos por el dueño, sí llegan: lo de arriba no es por estar mal hechos.
    for operacion in &del_dueno {
        let respuesta = pedido_de(&contrato, &app, &dueno, operacion, &id(1)).await;
        assert!(
            matches!(respuesta.estado, 200 | 201 | 404 | 409),
            "{} {}: {} {}",
            operacion.0,
            operacion.1,
            respuesta.estado,
            respuesta.texto
        );
    }
    // Se mira en cada pedido, no al entrar.
    prueba
        .sql(&format!(
            "UPDATE usuarios SET rol = 'vendedor' WHERE celular = '{CELULAR}'"
        ))
        .await;
    let respuesta = ver_con_costo(&app, &dueno, 1).await;
    assert_eq!(respuesta.par(), SOLO_DUENO);
    prueba
        .sql(&format!(
            "UPDATE usuarios SET rol = 'dueno' WHERE celular = '{CELULAR}'"
        ))
        .await;
    ver_con_costo(&app, &dueno, 1).await.json(200);
}

/// Los campos con nombre de costos en cualquier parte de una respuesta.
fn campos_de_costos(valor: &Value) -> Vec<String> {
    let mut hallados = Vec::new();
    for (campo, dentro) in valor.as_object().into_iter().flatten() {
        if es_de_costos(campo) {
            hallados.push(campo.clone());
        }
        hallados.extend(campos_de_costos(dentro));
    }
    for dentro in valor.as_array().into_iter().flatten() {
        hallados.extend(campos_de_costos(dentro));
    }
    hallados
}

/// Lo que de verdad responde cada ruta de todos, y no solo lo que promete el contrato.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_ninguna_ruta_de_todos_responde_un_costo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_secretos(&prueba).await;
    let limpia = |titulo: &str, respuesta: &Respuesta| {
        let cuerpo: Value = serde_json::from_str(&respuesta.texto).unwrap_or_default();
        assert_eq!(campos_de_costos(&cuerpo), Vec::<String>::new(), "{titulo}");
        for secreto in [&SECRETO.to_string(), PROVEEDOR] {
            assert!(!respuesta.texto.contains(secreto), "{titulo}: {secreto}");
        }
    };
    // Si lo dijera, se vería: por la ruta del dueño sale.
    let con_costo = ver_con_costo(&app, &dueno, 1).await.json(200);
    assert_eq!(campos_de_costos(&con_costo), ["costo", "pagado"]);

    let contrato = contrato();
    let mut con_exito = 0;
    for (n, operacion) in (100..).zip(operaciones(&contrato)) {
        if operacion.1.starts_with(DEL_DUENO) {
            continue;
        }
        for (celular, n) in [(VENDEDOR, n), (CELULAR, n + 100)] {
            // Una sesión por pedido: «Salir» cierra la suya.
            let token = prueba.sesion(celular, DISPOSITIVO, n).await;
            let respuesta = pedido_de(&contrato, &app, &token, &operacion, &id(1)).await;
            let titulo = format!("{} {}, {celular}", operacion.0, operacion.1);
            assert!(respuesta.estado < 500, "{titulo}: {}", respuesta.texto);
            limpia(&titulo, &respuesta);
            con_exito += u32::from(respuesta.estado < 300);
        }
    }
    assert!(con_exito >= 6, "solo salieron bien {con_exito}");
}

/// Por la ruta de todos, el vendedor recibe, corrige y crea; y no ve ni cambia lo que cuesta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_un_vendedor_recibe_y_corrige(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_secretos(&prueba).await;
    let vistas = prueba.anotado(0).await.len();

    let llega = con(llegada(1, 10), "precio", 35);
    let caro = |producto: Value| con(producto, "precio", 35);
    let respuesta = recibir(&app, &vendedor, 2, llega.clone()).await;
    assert_eq!(respuesta.json(201), caro(pan(60, 4, 2)));
    let respuesta = recibir(&app, &vendedor, 2, llega.clone()).await;
    assert_eq!(respuesta.json(200), caro(pan(60, 4, 2)));
    let cuenta = correccion(1, 60, 58, Some("uso_propio"));
    let respuesta = corregir(&app, &vendedor, 1, cuenta).await;
    assert_eq!(respuesta.json(201), caro(pan(58, 5, 2)));
    let nuevo = con(datos(None, "Atún inventado", 700), "stock", 12);
    let atun = guardar(&app, &vendedor, &id(3), nuevo.clone())
        .await
        .json(201);
    assert_eq!(
        (&atun["stock"], &atun["contado"]),
        (&json!(12), &json!(true))
    );
    let editado = con(datos(Some(CODIGO), "Pan de yema", 35), "edicion", 2);
    let yema = guardar(&app, &vendedor, &id(1), editado.clone()).await;
    let yema = yema.json(200);
    assert_eq!(yema, con(caro(pan(58, 7, 3)), "nombre", "Pan de yema"));

    assert_eq!(
        prueba.libro().await[1..],
        [
            "llegada|-|01|unidad|10|4|900480319",
            "correccion|uso_propio|01|unidad|-2|5|900480319",
            "correccion|al_crear|03|unidad|12|6|900480319",
        ]
    );
    let mut anotado = prueba.anotado(vistas).await;
    anotado.sort();
    assert_eq!(
        anotado,
        [
            "mercaderia_recibida|900480319|01|50|60",
            "nombre_cambiado|900480319|01|-|-",
            "precio_cambiado|900480319|01|30|35",
            "producto_creado|900480319|03|-|700",
            "stock_corregido|900480319|01|60|58",
        ]
    );

    // S8: sin lo pagado no hay compra, y el dueño sigue viendo el costo de antes.
    assert_eq!(prueba.compras().await.len(), 1);
    let costo = json!({ "pagado": SECRETO, "cantidad": 50 });
    assert_eq!(
        ver_con_costo(&app, &dueno, 1).await.json(200),
        json!({ "producto": yema, "costo": costo })
    );

    // Un costo por la ruta de todos se rechaza entero, con el nombre que sea.
    let foto = prueba.foto(None).await;
    let nuevo = con(nuevo, "nombre", "Otro atún");
    for (ruta, cuerpo) in [
        (ruta_llegada(3), con(llegada(1, 5), "pagado", 100)),
        (ruta_llegada(3), con(llegada(1, 5), "proveedor", PROVEEDOR)),
        (ruta_llegada(3), compra(llegada(1, 5), Some(100), None)),
        (
            format!("/v1/productos/{}", id(4)),
            con(nuevo.clone(), "costo", 100),
        ),
        (
            format!("/v1/productos/{}", id(4)),
            json!({ "datos": nuevo, "costo": 100 }),
        ),
        (
            format!("/v1/productos/{}", id(1)),
            con(con(editado, "edicion", 3), "costo", 100),
        ),
        (
            ruta_correccion(3),
            con(correccion(1, 58, 50, Some("conteo")), "costo", 100),
        ),
    ] {
        let respuesta = poner(&app, &vendedor, &ruta, cuerpo.clone()).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{ruta} {cuerpo}");
    }
    assert_eq!(prueba.foto(None).await, foto);
}

/// El dueño cambia solo el costo: el vendedor recibe letra por letra lo mismo que antes, no baja
/// nada nuevo y guarda lo que estaba escribiendo sin ningún choque.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_un_vendedor_no_nota_un_cambio_de_costo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_secretos(&prueba).await;
    let mira = async || {
        let mut visto = Vec::new();
        for ruta in [
            "/v1/productos",
            "/v1/productos?desde=2",
            "/v1/productos?desde=3",
        ] {
            let respuesta = pedir(&app, "GET", ruta, Some(&vendedor), None).await;
            visto.push((respuesta.estado, respuesta.texto));
        }
        visto
    };
    let antes = mira().await;
    assert_eq!(antes[2], (200, SIN_PRODUCTOS.1.to_owned()));
    let editado = |nombre: &str| con(datos(Some(CODIGO), nombre, 30), "edicion", 1);
    let vistas = prueba.anotado(0).await.len();

    let visto = Some((SECRETO, 50));
    let respuesta = cambiar_costo(&app, &dueno, 1, editado("Pan francés"), 25, visto).await;
    assert_eq!(respuesta.json(200), vista(pan(50, 3, 1), Some((25, 1))));
    // El primer costo de un producto tampoco se nota.
    let galleta = con(
        datos(Some("96385074"), "Galleta inventada", 100),
        "edicion",
        1,
    );
    let respuesta = cambiar_costo(&app, &dueno, 2, galleta, 60, None).await;
    let producto = respuesta.json(200)["producto"].clone();
    assert_eq!(
        (&producto["version"], &producto["edicion"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(mira().await, antes);
    assert_eq!(
        prueba.anotado(vistas).await,
        [
            "costo_cambiado|900480317|01|-|-",
            "costo_cambiado|900480317|02|-|-"
        ]
    );

    let respuesta = guardar(&app, &vendedor, &id(1), editado("Pan de yema")).await;
    let guardado = respuesta.json(200);
    assert_eq!(
        (&guardado["nombre"], &guardado["edicion"]),
        (&json!("Pan de yema"), &json!(2))
    );
    let costo = costo_de(&app, &dueno, 1).await;
    assert_eq!(costo, json!({ "pagado": 25, "cantidad": 1 }));
}

/// Con el programa de verdad: la base rechaza una compra con un error que trae la fila entera, y
/// ni la respuesta ni el registro dicen cuánto se pagó, a quién o qué producto es.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_17_un_costo_no_llega_al_registro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    guardar(&app, &token, &id(1), escrito()).await.json(201);
    let clave = archivo_de_clave("p005-ca17.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "p005-ca17",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave)],
    );
    programa.esperar_que_escuche();
    let al_arrancar = programa.registro();
    let llega = compra(llegada(1, 50), Some(SECRETO), Some(PROVEEDOR));
    let con_costo = con(escrito(), "edicion", 1);
    let con_costo = json!({ "datos": con_costo, "costo": SECRETO });
    let mut textos = Vec::new();
    for (tabla, ruta, cuerpo) in [
        ("compras", ruta_compra(1), llega),
        ("costos", ruta_dueno(1), con_costo),
    ] {
        romper(&prueba, tabla).await;
        let respuesta = programa.pedir("PUT", &ruta, Some(&token), Some(cuerpo));
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{tabla}");
        textos.push(respuesta.texto);
    }
    let registro = programa.registro();
    assert_ne!(registro, al_arrancar, "el fallo no quedó registrado");
    textos.push(registro);
    let textos = textos.join("\n");
    for dato in [&SECRETO.to_string(), PROVEEDOR, "Pan franc", &token] {
        assert!(!textos.contains(dato), "{dato}: {textos}");
    }
}
