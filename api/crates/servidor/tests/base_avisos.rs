//! Spec 017: el mínimo y el vencimiento por las rutas, con la base en marcha (CA-1 a CA-5;
//! `contrato/valores.md`, «Errores nuevos», «Topes», «Al guardar» y «Al recibir»). Los valores van
//! escritos a mano. Hoy, en los ejemplos, es el 22 de diciembre de 2026.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_VENDEDOR: &str = "900480320";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";

const DIC_24: &str = "2026-12-24";
const ENE_10: &str = "2027-01-10";

const MINIMO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"minimo_invalido","mensaje":"Esa cantidad para avisarte no sirve o es muy grande. Revísala, o déjala vacía."}"#,
);
const VENCIMIENTO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"vencimiento_invalido","mensaje":"Revisa la fecha de vencimiento: el año va de 2020 a 2099."}"#,
);

/// La leche, como se escribe, con lo que se agregue.
fn leche_con(extras: &[(&str, Value)]) -> Value {
    extras.iter().fold(leche(), |cuerpo, (campo, valor)| {
        con(cuerpo, campo, valor.clone())
    })
}

/// La leche (producto 1), como la devuelve la API: sin contar, con el mínimo y la fecha solo si
/// los tiene.
fn la_leche(minimo: Option<i64>, vence: Option<&str>, version: i64, edicion: i32) -> Value {
    let mut producto = json!({
        "id": id(1), "codigo": "7751271021975", "nombre": "Leche Gloria 400 g",
        "se_vende_por": "unidad", "precio": 450, "stock": 0, "contado": false,
        "version": version, "edicion": edicion,
    });
    if let Some(minimo) = minimo {
        producto["minimo"] = json!(minimo);
    }
    if let Some(vence) = vence {
        producto["vence"] = json!(vence);
    }
    producto
}

/// El producto `n` de la lista, como lo ve quien pregunta.
async fn en_la_lista(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(n)).unwrap().clone()
}

async fn anotaciones(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas("SELECT concat_ws(' ', accion, count(*)) FROM bitacora GROUP BY accion ORDER BY 1")
        .await
}

// --- CA-1 ---

/// CA-1: crear con mínimo 5 y 24/12/2026, repetir, chocar y cambiar de a uno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_guardar_los_dos_datos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let con_los_dos =
        |minimo: i64, vence: &str| leche_con(&[("minimo", json!(minimo)), ("vence", json!(vence))]);

    let creado = la_leche(Some(5), Some(DIC_24), 1, 1);
    let respuesta = guardar(&app, &token, &id(1), con_los_dos(5, DIC_24)).await;
    assert_eq!(respuesta.json(201), creado);
    assert_eq!(en_la_lista(&app, &token, 1).await, creado);

    let foto = prueba.foto(None).await;
    let respuesta = guardar(&app, &token, &id(1), con_los_dos(5, DIC_24)).await;
    assert_eq!(respuesta.json(200), creado, "el mismo pedido");
    assert_eq!(prueba.foto(None).await, foto);

    // Repetir la creación con otro mínimo o fecha, o sin uno de los dos.
    for cuerpo in [
        con_los_dos(6, DIC_24),
        con_los_dos(5, "2026-12-25"),
        leche_con(&[("minimo", json!(5))]),
        leche_con(&[("vence", json!(DIC_24))]),
        leche(),
    ] {
        let respuesta = guardar(&app, &token, &id(1), cuerpo.clone()).await;
        choque(&respuesta, PRODUCTO_CAMBIADO, &creado);
        assert_eq!(prueba.foto(None).await, foto, "{cuerpo}");
    }

    // Solo el mínimo.
    let editado = con(con_los_dos(8, DIC_24), "edicion", 1);
    let respuesta = guardar(&app, &token, &id(1), editado.clone()).await;
    let queda = la_leche(Some(8), Some(DIC_24), 2, 2);
    assert_eq!(respuesta.json(200), queda);
    assert_eq!(en_la_lista(&app, &token, 1).await, queda);
    let respuesta = guardar(&app, &token, &id(1), editado).await;
    assert_eq!(respuesta.json(200), queda, "repetir la edición");

    // Solo la fecha.
    let editado = con(con_los_dos(8, ENE_10), "edicion", 2);
    let respuesta = guardar(&app, &token, &id(1), editado).await;
    let queda = la_leche(Some(8), Some(ENE_10), 3, 3);
    assert_eq!(respuesta.json(200), queda);
    assert_eq!(en_la_lista(&app, &token, 1).await, queda);

    // Vacíos borran: sin el campo, y con `null`.
    let sin_minimo = leche_con(&[("vence", json!(ENE_10)), ("edicion", json!(3))]);
    let respuesta = guardar(&app, &token, &id(1), sin_minimo).await;
    assert_eq!(respuesta.json(200), la_leche(None, Some(ENE_10), 4, 4));
    let sin_nada = leche_con(&[
        ("minimo", Value::Null),
        ("vence", Value::Null),
        ("edicion", json!(4)),
    ]);
    let respuesta = guardar(&app, &token, &id(1), sin_nada).await;
    assert_eq!(respuesta.json(200), la_leche(None, None, 5, 5));
    assert_eq!(
        en_la_lista(&app, &token, 1).await,
        la_leche(None, None, 5, 5)
    );

    // Ninguno de los dos va a la bitácora.
    assert_eq!(anotaciones(&prueba).await, ["producto_creado 1"]);
}

/// CA-1: uno sin ninguno se responde igual que antes, sin los dos campos; `null` vale igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_sin_ninguno_se_responde_igual_que_antes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let antes = la_leche(None, None, 1, 1);
    let respuesta = guardar(&app, &token, &id(1), leche()).await;
    assert_eq!(respuesta.json(201), antes);
    assert!(!respuesta.texto.contains("minimo") && !respuesta.texto.contains("vence"));
    let nulos = leche_con(&[("minimo", Value::Null), ("vence", Value::Null)]);
    let respuesta = guardar(&app, &token, &id(1), nulos).await;
    assert_eq!(respuesta.json(200), antes);
    assert_eq!(en_la_lista(&app, &token, 1).await, antes);
}

/// CA-1: por la ruta del dueño, igual; y una fecha pasada vale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_por_la_ruta_del_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let cuerpo = leche_con(&[("minimo", json!(5)), ("vence", json!("2020-01-01"))]);
    let creado = la_leche(Some(5), Some("2020-01-01"), 1, 1);
    let respuesta = guardar_con_costo(&app, &token, 1, cuerpo.clone(), Some(380)).await;
    assert_eq!(respuesta.json(201)["producto"], creado);
    let respuesta = ver_con_costo(&app, &token, 1).await;
    assert_eq!(respuesta.json(200)["producto"], creado);
    let respuesta = guardar_con_costo(&app, &token, 1, cuerpo, Some(380)).await;
    assert_eq!(respuesta.json(200)["producto"], creado);
    let editado = leche_con(&[("minimo", json!(5)), ("edicion", json!(1))]);
    let respuesta = guardar_con_costo(&app, &token, 1, editado, Some(380)).await;
    assert_eq!(
        respuesta.json(200)["producto"],
        la_leche(Some(5), None, 2, 2)
    );
}

/// «Al guardar»: el mínimo se lee en la forma de venta de ese mismo pedido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_minimo_va_con_la_forma_del_pedido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    guardar(&app, &token, &id(1), leche()).await.json(201);
    let por_kilo = leche_con(&[
        ("se_vende_por", json!("kilo")),
        ("minimo", json!(150_000)),
        ("edicion", json!(1)),
    ]);
    let respuesta = guardar(&app, &token, &id(1), por_kilo).await;
    assert_eq!(respuesta.json(200)["minimo"], 150_000);
    let por_unidad = leche_con(&[("minimo", json!(150_000)), ("edicion", json!(2))]);
    let foto = prueba.foto(None).await;
    let respuesta = guardar(&app, &token, &id(1), por_unidad).await;
    assert_eq!(respuesta.par(), MINIMO_INVALIDO);
    assert_eq!(prueba.foto(None).await, foto);
}

// --- CA-2 ---

/// Las dos rutas de guardar, con el producto `n`.
fn rutas_de_guardar(n: u32, datos: &Value) -> [(String, Value); 2] {
    [
        (format!("/v1/productos/{}", id(n)), datos.clone()),
        (ruta_dueno(n), json!({ "datos": datos, "costo": null })),
    ]
}

/// CA-2, «Topes», al guardar: lo de fuera da su 422 y no guarda nada; los bordes entran.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_los_topes_al_guardar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let de = |kilo: bool, campo: &str, valor: Value| {
        let datos = datos(None, "Azúcar inventada", 400);
        let datos = con(datos, "se_vende_por", if kilo { "kilo" } else { "unidad" });
        con(datos, campo, valor)
    };
    let foto = prueba.foto(None).await;
    for (kilo, campo, valor, fallo) in [
        (false, "minimo", json!(0), MINIMO_INVALIDO),
        (false, "minimo", json!(-1), MINIMO_INVALIDO),
        (false, "minimo", json!(100_000), MINIMO_INVALIDO),
        (true, "minimo", json!(0), MINIMO_INVALIDO),
        (true, "minimo", json!(10_000_000), MINIMO_INVALIDO),
        (false, "vence", json!("1970-01-01"), VENCIMIENTO_INVALIDO),
        (false, "vence", json!("2019-12-31"), VENCIMIENTO_INVALIDO),
        (false, "vence", json!("2100-01-01"), VENCIMIENTO_INVALIDO),
        (true, "vence", json!("2100-01-01"), VENCIMIENTO_INVALIDO),
    ] {
        for (ruta, cuerpo) in rutas_de_guardar(1, &de(kilo, campo, valor.clone())) {
            let respuesta = poner(&app, &token, &ruta, cuerpo).await;
            assert_eq!(respuesta.par(), fallo, "{ruta} {campo} {valor}");
            assert_eq!(prueba.foto(None).await, foto, "{ruta} {campo} {valor}");
        }
    }
    for (n, kilo, campo, valor) in [
        (1, false, "minimo", json!(1)),
        (2, false, "minimo", json!(99_999)),
        (3, true, "minimo", json!(1)),
        (4, true, "minimo", json!(9_999_999)),
        (5, false, "vence", json!("2020-01-01")),
        (6, true, "vence", json!("2099-12-31")),
    ] {
        let respuesta = guardar(&app, &token, &id(n), de(kilo, campo, valor.clone())).await;
        assert_eq!(respuesta.json(201)[campo], valor, "{n}");
    }
}

/// CA-2: los 422 al guardar salen en orden: código, nombre, precio, cantidad, mínimo,
/// vencimiento y costo. Cada paso arregla el primero que falla.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_orden_de_los_422_al_guardar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let mut datos = json!({
        "codigo": "123", "nombre": "", "se_vende_por": "unidad", "precio": 0, "stock": 100_000,
        "minimo": 0, "vence": "2019-12-31",
    });
    let mut costo = json!(0);
    let foto = prueba.foto(None).await;
    for (fallo, campo, bueno) in [
        (CODIGO_INVALIDO, "codigo", json!(null)),
        (
            NOMBRE_DE_PRODUCTO_INVALIDO,
            "nombre",
            json!("Azúcar inventada"),
        ),
        (PRECIO_INVALIDO, "precio", json!(400)),
        (CANTIDAD_INVALIDA, "stock", json!(3)),
        (MINIMO_INVALIDO, "minimo", json!(5)),
        (VENCIMIENTO_INVALIDO, "vence", json!(DIC_24)),
        (COSTO_INVALIDO, "costo", json!(300)),
    ] {
        let cuerpo = json!({ "datos": datos.clone(), "costo": costo.clone() });
        let respuesta = poner(&app, &token, &ruta_dueno(1), cuerpo).await;
        assert_eq!(respuesta.par(), fallo, "{campo}");
        if campo != "costo" {
            let respuesta = guardar(&app, &token, &id(1), datos.clone()).await;
            assert_eq!(respuesta.par(), fallo, "{campo}, ruta de todos");
        }
        assert_eq!(prueba.foto(None).await, foto, "{campo}");
        if campo == "costo" {
            costo = bueno;
        } else {
            datos[campo] = bueno;
        }
    }
    let cuerpo = json!({ "datos": datos, "costo": costo });
    poner(&app, &token, &ruta_dueno(1), cuerpo).await.json(201);
}

/// CA-2: al recibir, el orden es cantidad, precio, vencimiento, lo pagado y proveedor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_orden_de_los_422_al_recibir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    guardar(&app, &token, &id(1), leche()).await.json(201);
    let mut llega = con(con(llegada(1, 0), "precio", 0), "vence", "2019-12-31");
    let mut pagado = json!(0);
    let mut proveedor = json!("a".repeat(61));
    let foto = prueba.foto(None).await;
    for (fallo, campo, bueno) in [
        (CANTIDAD_INVALIDA, "cantidad", json!(5)),
        (PRECIO_INVALIDO, "precio", json!(480)),
        (VENCIMIENTO_INVALIDO, "vence", json!(DIC_24)),
        (COSTO_INVALIDO, "pagado", json!(1000)),
        (PROVEEDOR_INVALIDO, "proveedor", json!("Molino inventado")),
    ] {
        let cuerpo = json!({ "llegada": llega, "pagado": pagado, "proveedor": proveedor });
        let respuesta = comprar(&app, &token, 1, cuerpo).await;
        assert_eq!(respuesta.par(), fallo, "{campo}");
        if ["cantidad", "precio", "vence"].contains(&campo) {
            let respuesta = recibir(&app, &token, 1, llega.clone()).await;
            assert_eq!(respuesta.par(), fallo, "{campo}, ruta de todos");
        }
        assert_eq!(prueba.foto(None).await, foto, "{campo}");
        match campo {
            "pagado" => pagado = bueno,
            "proveedor" => proveedor = bueno,
            _ => llega[campo] = bueno,
        }
    }
    let cuerpo = json!({ "llegada": llega, "pagado": pagado, "proveedor": proveedor });
    comprar(&app, &token, 1, cuerpo).await.json(201);
}

/// CA-2, «Topes», al recibir por las dos rutas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_los_topes_al_recibir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    guardar(&app, &token, &id(1), leche()).await.json(201);
    let foto = prueba.foto(None).await;
    for vence in ["1970-01-01", "2019-12-31", "2100-01-01"] {
        let llega = con(llegada(1, 5), "vence", vence);
        let respuesta = recibir(&app, &token, 1, llega.clone()).await;
        assert_eq!(respuesta.par(), VENCIMIENTO_INVALIDO, "{vence}");
        let respuesta = comprar(&app, &token, 2, compra(llega, None, None)).await;
        assert_eq!(respuesta.par(), VENCIMIENTO_INVALIDO, "{vence}, dueño");
        assert_eq!(prueba.foto(None).await, foto, "{vence}");
    }
    let llega = con(llegada(1, 5), "vence", "2020-01-01");
    recibir(&app, &token, 1, llega).await.json(201);
    let llega = con(llegada(1, 5), "vence", "2099-12-31");
    comprar(&app, &token, 2, compra(llega, None, None))
        .await
        .json(201);
}

/// CA-2: un decimal o un día que no existe dan 400, antes de mirar quién pide: también sin sesión,
/// y un vendedor en una ruta del dueño no llega al 403.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_lo_que_no_se_entiende_da_400_antes_de_mirar_quien_pide(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    guardar(&app, &token, &id(1), leche()).await.json(201);
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let mala = "f".repeat(64);
    let foto = prueba.foto(None).await;

    let mut pedidos = Vec::new();
    for (campo, valor) in [
        ("minimo", json!(5.5)),
        ("minimo", json!("5")),
        ("vence", json!("2026-02-29")),
        ("vence", json!("2027-02-29")),
        ("vence", json!("2026-04-31")),
        ("vence", json!("2026-13-01")),
        ("vence", json!("2026-12-00")),
        ("vence", json!("1969-12-31")),
        ("vence", json!("26-12-24")),
        ("vence", json!("2026-1-05")),
        ("vence", json!("24/12/2026")),
        ("vence", json!("2026-12-24T00:00:00")),
        ("vence", json!("")),
        ("vence", json!(20_261_224)),
    ] {
        let datos = leche_con(&[(campo, valor.clone())]);
        for (ruta, cuerpo) in rutas_de_guardar(2, &datos) {
            pedidos.push((ruta, cuerpo));
        }
        if campo == "vence" {
            let llega = con(llegada(1, 5), campo, valor);
            pedidos.push((ruta_llegada(1), llega.clone()));
            pedidos.push((ruta_compra(2), compra(llega, None, None)));
        }
    }
    for (ruta, cuerpo) in pedidos {
        for quien in [
            Some(token.as_str()),
            Some(vendedor.as_str()),
            Some(&mala),
            None,
        ] {
            let respuesta = pedir(&app, "PUT", &ruta, quien, Some(cuerpo.clone())).await;
            assert_eq!(
                respuesta.par(),
                PEDIDO_INVALIDO,
                "{ruta} {cuerpo} {quien:?}"
            );
        }
    }
    assert_eq!(prueba.foto(None).await, foto);
}

// --- CA-3 ---

/// Crea el producto `n` (pan a 30) con esa fecha y ese stock: `Some` es contado, y lo que falte
/// para bajo cero se vende. `None` se queda sin contar, y vende `vendidos`.
async fn sembrar_pan(
    app: &Router,
    token: &str,
    n: u32,
    vencia: Option<&str>,
    contado: Option<i64>,
    vendidos: i64,
) {
    let nombre = format!("Pan inventado {n}");
    let mut pan = datos(None, &nombre, 30);
    pan["vence"] = json!(vencia);
    pan["stock"] = json!(contado);
    guardar(app, token, &id(n), pan).await.json(201);
    if vendidos > 0 {
        let cuerpo = venta(&[linea(n, vendidos, 30)], yape(), 30 * vendidos);
        vender(app, token, n, cuerpo).await.json(201);
    }
}

/// Contado al crear, vendidos después, vencía, se escribe, stock al final y queda.
type Fila = (
    Option<i64>,
    i64,
    Option<&'static str>,
    Option<&'static str>,
    i64,
    Option<&'static str>,
);

/// CA-3: «Qué fecha queda», fila por fila, por las dos rutas. Si cambia, `edicion` sube una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_que_fecha_queda_por_las_dos_rutas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let filas: [Fila; 10] = [
        (Some(46), 0, Some(DIC_24), Some(ENE_10), 56, Some(DIC_24)),
        (Some(46), 0, Some(ENE_10), Some(DIC_24), 56, Some(DIC_24)),
        (Some(46), 0, Some(DIC_24), None, 56, Some(DIC_24)),
        (Some(46), 0, None, Some(ENE_10), 56, Some(ENE_10)),
        (Some(0), 0, Some(DIC_24), Some(ENE_10), 10, Some(ENE_10)),
        (Some(0), 0, Some(DIC_24), None, 10, None),
        (Some(0), 2, Some(DIC_24), None, 8, None),
        (None, 0, Some(DIC_24), Some(ENE_10), 10, Some(DIC_24)),
        // Sin contar y bajo cero: primero queda en 0 (`al_recibir`), y la fecha sigue.
        (None, 3, Some(DIC_24), Some(ENE_10), 10, Some(DIC_24)),
        (Some(0), 2, Some(DIC_24), Some(ENE_10), 8, Some(ENE_10)),
    ];
    let mut n = 0;
    for por_el_dueno in [false, true] {
        for (contado, vendidos, vencia, escrita, stock, queda) in filas {
            n += 1;
            let fila = format!("fila {n}: {contado:?} -{vendidos} {vencia:?} {escrita:?}");
            sembrar_pan(&app, &token, n, vencia, contado, vendidos).await;
            let antes = en_la_lista(&app, &token, n).await;
            assert_eq!(antes["edicion"], 1, "{fila}");

            let mut llega = llegada(n, 10);
            if let Some(escrita) = escrita {
                llega["vence"] = json!(escrita);
            }
            let producto = if por_el_dueno {
                let respuesta = comprar(&app, &token, n, compra(llega, None, None)).await;
                respuesta.json(201)["producto"].clone()
            } else {
                recibir(&app, &token, n, llega).await.json(201)
            };
            assert_eq!(producto["stock"], stock, "{fila}");
            assert_eq!(
                producto.get("vence"),
                queda.map(Value::from).as_ref(),
                "{fila}"
            );
            let edicion = if queda == vencia { 1 } else { 2 };
            assert_eq!(producto["edicion"], edicion, "{fila}");
            assert!(
                producto["version"].as_i64() > antes["version"].as_i64(),
                "{fila}"
            );
            assert_eq!(en_la_lista(&app, &token, n).await, producto, "{fila}");

            // La fila de la llegada guarda la fecha que se escribió, no la que quedó.
            let guardada = prueba
                .filas(&format!(
                    "SELECT coalesce(vence::text, '-') FROM movimientos_stock
                      WHERE id = '{}'",
                    llegada_id(n)
                ))
                .await;
            assert_eq!(guardada, [escrita.unwrap_or("-")], "{fila}");
        }
    }
    // Las dos filas sin contar y bajo cero pasaron por `al_recibir`.
    let a_cero = prueba
        .filas("SELECT count(*)::text FROM movimientos_stock WHERE motivo = 'al_recibir'")
        .await;
    assert_eq!(a_cero, ["2"]);
}

/// CA-3 y plan: precio y fecha van en un solo cambio; `edicion` sube una vez. La fecha no va a la
/// bitácora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_precio_y_fecha_suben_la_edicion_una_vez(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    sembrar_pan(&app, &token, 1, Some(ENE_10), Some(46), 0).await;
    let llega =
        |precio: i64, vence: &str| con(con(llegada(1, 1), "precio", precio), "vence", vence);
    for (l, precio, vence, edicion, queda) in [
        (1, 35, DIC_24, 2, DIC_24),
        (2, 35, DIC_24, 2, DIC_24),
        (3, 40, ENE_10, 3, DIC_24),
    ] {
        let producto = recibir(&app, &token, l, llega(precio, vence))
            .await
            .json(201);
        assert_eq!(
            (
                &producto["precio"],
                &producto["vence"],
                &producto["edicion"]
            ),
            (&json!(precio), &json!(queda), &json!(edicion)),
            "llegada {l}"
        );
    }
    assert_eq!(
        anotaciones(&prueba).await,
        [
            "mercaderia_recibida 3",
            "precio_cambiado 2",
            "producto_creado 1"
        ]
    );
}

// --- CA-4 ---

/// CA-4: repetir una llegada con su misma fecha da 200 aunque el producto tenga otra; con una
/// distinta, o sin ella, 409 `ya_guardado`. Por las dos rutas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_repetir_una_llegada_con_fecha(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    sembrar_pan(&app, &token, 1, Some(DIC_24), Some(46), 0).await;
    let con_fecha = con(llegada(1, 5), "vence", ENE_10);
    let sin_fecha = llegada(1, 7);
    let del_dueno = |llegada: &Value| compra(llegada.clone(), Some(100), None);

    recibir(&app, &token, 1, con_fecha.clone()).await.json(201);
    recibir(&app, &token, 2, sin_fecha.clone()).await.json(201);
    comprar(&app, &token, 3, del_dueno(&con_fecha))
        .await
        .json(201);
    comprar(&app, &token, 4, del_dueno(&sin_fecha))
        .await
        .json(201);

    // El producto, con la fecha de antes, con otra y sin ninguna.
    for (edicion, vence) in [
        (None, Some(DIC_24)),
        (Some(1), Some("2027-03-01")),
        (Some(2), None),
    ] {
        if let Some(edicion) = edicion {
            let mut pan = datos(None, "Pan inventado 1", 30);
            pan["vence"] = json!(vence);
            pan["edicion"] = json!(edicion);
            guardar(&app, &token, &id(1), pan).await.json(200);
        }
        let ahora = en_la_lista(&app, &token, 1).await;
        assert_eq!(ahora.get("vence"), vence.map(Value::from).as_ref());
        let foto = prueba.foto(None).await;

        let repetida = recibir(&app, &token, 1, con_fecha.clone()).await;
        assert_eq!(repetida.json(200), ahora, "{vence:?}");
        let repetida = comprar(&app, &token, 3, del_dueno(&con_fecha)).await;
        assert_eq!(repetida.json(200)["producto"], ahora, "{vence:?}");
        for cuerpo in [
            sin_fecha.clone(),
            con(sin_fecha.clone(), "vence", Value::Null),
        ] {
            let repetida = recibir(&app, &token, 2, cuerpo).await;
            assert_eq!(repetida.json(200), ahora, "{vence:?}");
        }
        let repetida = comprar(&app, &token, 4, del_dueno(&sin_fecha)).await;
        assert_eq!(repetida.json(200)["producto"], ahora, "{vence:?}");

        // Con una distinta (también la del producto), o sin ella.
        let mut otras = vec![
            llegada(1, 5),
            con(llegada(1, 5), "vence", "2027-01-11"),
            con(llegada(1, 5), "vence", DIC_24),
        ];
        if let Some(vence) = vence {
            otras.push(con(llegada(1, 5), "vence", vence));
        }
        for otra in otras {
            let respuesta = recibir(&app, &token, 1, otra.clone()).await;
            choque(&respuesta, YA_GUARDADO, &ahora);
            let respuesta = comprar(&app, &token, 3, del_dueno(&otra)).await;
            choque(&respuesta, YA_GUARDADO, &ahora);
        }
        // Una que se envió sin fecha no admite ninguna, ni la del producto.
        for fecha in [Some(DIC_24), Some(ENE_10), vence].into_iter().flatten() {
            let otra = con(sin_fecha.clone(), "vence", fecha);
            let respuesta = recibir(&app, &token, 2, otra.clone()).await;
            choque(&respuesta, YA_GUARDADO, &ahora);
            let respuesta = comprar(&app, &token, 4, del_dueno(&otra)).await;
            choque(&respuesta, YA_GUARDADO, &ahora);
        }
        assert_eq!(prueba.foto(None).await, foto, "{vence:?}");
    }
}

// --- CA-5 ---

/// CA-5 (RNF-06): dos bodegas iguales, A con costos y B sin ellos. El vendedor de cada una crea,
/// edita, recibe y baja la lista: responden lo mismo, y el dueño ve lo mismo que él.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_el_vendedor_ve_los_dos_datos_y_ningun_costo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno_a) = tienda(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let dueno_b = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.vendedor(OTRA_BODEGA, OTRO_VENDEDOR).await;
    let vendedor_a = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 3).await;
    let vendedor_b = prueba.sesion(OTRO_VENDEDOR, OTRO_DISPOSITIVO, 4).await;
    for (dueno, costo) in [(&dueno_a, Some(380)), (&dueno_b, None)] {
        guardar_con_costo(&app, dueno, 1, leche(), costo)
            .await
            .json(201);
    }

    let mut respuestas = Vec::new();
    for (vendedor, dueno) in [(&vendedor_a, &dueno_a), (&vendedor_b, &dueno_b)] {
        let mut suyas = Vec::new();
        let editada = leche_con(&[
            ("minimo", json!(5)),
            ("vence", json!(ENE_10)),
            ("edicion", json!(1)),
        ]);
        let editada = guardar(&app, vendedor, &id(1), editada).await;
        assert_eq!(editada.json(200)["minimo"], 5);
        assert_eq!(editada.json(200)["vence"], ENE_10);
        suyas.push(editada.json(200));

        let nuevo = con(
            con(datos(None, "Pan francés", 30), "minimo", 15),
            "vence",
            DIC_24,
        );
        // El código propio depende de cada bodega: no se compara.
        let mut nuevo = guardar(&app, vendedor, &id(2), nuevo).await.json(201);
        assert_eq!(
            (&nuevo["minimo"], &nuevo["vence"]),
            (&json!(15), &json!(DIC_24))
        );
        nuevo["codigo"] = Value::Null;
        suyas.push(nuevo);

        let llega = con(llegada(1, 10), "vence", DIC_24);
        let recibida = recibir(&app, vendedor, 1, llega.clone()).await.json(201);
        assert_eq!(recibida["vence"], DIC_24);
        suyas.push(recibida);
        let repetida = recibir(&app, vendedor, 1, llega).await.json(200);
        suyas.push(repetida);

        let lista = listar(&app, vendedor).await;
        assert!(!lista.texto.contains("costo") && !lista.texto.contains("pagado"));
        let mut lista = lista.json(200);
        assert_eq!(listar(&app, dueno).await.json(200), lista, "como el dueño");
        for producto in lista["productos"].as_array_mut().unwrap() {
            if producto["id"] == id(2) {
                producto["codigo"] = Value::Null;
            }
        }
        suyas.push(lista);
        for suya in &suyas {
            let texto = suya.to_string();
            assert!(
                !texto.contains("costo") && !texto.contains("pagado"),
                "{texto}"
            );
        }
        respuestas.push(suyas);
    }
    assert_eq!(respuestas[0], respuestas[1]);
}
