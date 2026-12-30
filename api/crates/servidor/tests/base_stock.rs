//! Recibir, corregir y contar por las rutas, con la base en marcha (spec 005: CA-4 a CA-9, CA-12 a
//! CA-14, CA-16, CA-17 y CA-25; `contrato/valores.md`). Lo que cuesta está en `base_costos.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NADA: [&str; 0] = [];

/// El pan de los ejemplos, que es el producto 1. `stock` nulo: sin contar y en 0.
fn pan(stock: impl Into<Value>, version: i64) -> Value {
    let stock = stock.into();
    json!({
        "id": id(1), "codigo": "7750000000014", "nombre": "Pan francés", "se_vende_por": "unidad",
        "precio": 30, "stock": stock.as_i64().unwrap_or(0), "contado": !stock.is_null(),
        "version": version, "edicion": 1,
    })
}

/// Una bodega con su sesión y el pan, puesto en la base: versión 1 sin contar, o 2 si ya hay.
async fn con_pan(prueba: &Prueba, stock: Option<i64>) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    prueba
        .producto(BODEGA, &id(1), "7750000000014", "Pan francés", "unidad", 30)
        .await;
    if let Some(stock) = stock {
        prueba
            .mover(BODEGA, &id(1), "correccion", "conteo", stock)
            .await;
    }
    (app, token)
}

/// El pan, como sale en la lista.
async fn ahora(app: &Router, token: &str) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(1)).unwrap().clone()
}

// --- CA-4 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_recibir_y_repetir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let costo = json!({ "pagado": 1000, "cantidad": 50 });
    let con_costo = |producto: Value| json!({ "producto": producto, "costo": costo });

    let escrito = compra(
        llegada(1, 50),
        Some(1000),
        Some("  Distribuidora\u{200b}   de ejemplo "),
    );
    let respuesta = comprar(&app, &token, 1, escrito.clone()).await;
    assert_eq!(respuesta.json(201), con_costo(pan(96, 3)));
    let del_libro = "llegada|-|01|unidad|50|3|900480317";
    assert_eq!(
        prueba.libro().await,
        ["correccion|conteo|01|unidad|46|2|900480317", del_libro]
    );
    assert_eq!(prueba.compras().await, ["01|Distribuidora de ejemplo|1000"]);
    assert_eq!(prueba.costos().await, ["01|unidad|1000|50|3|900480317"]);
    assert_eq!(
        prueba.anotado(0).await,
        ["mercaderia_recibida|900480317|01|46|96"]
    );

    // Tal cual, o con el proveedor escrito de otra forma: es el mismo pedido.
    let limpio = compra(llegada(1, 50), Some(1000), Some("Distribuidora de ejemplo"));
    let foto = prueba.foto(None).await;
    for cuerpo in [&escrito, &limpio] {
        let respuesta = comprar(&app, &token, 1, cuerpo.clone()).await;
        assert_eq!(respuesta.json(200), con_costo(pan(96, 3)));
        assert_eq!(prueba.foto(None).await, foto, "repetir no cambia nada");
    }

    // Después de otra llegada, repetir la primera da el stock de ahora.
    let otra = compra(llegada(1, 4), None, None);
    let respuesta = comprar(&app, &token, 2, otra).await;
    assert_eq!(respuesta.json(201), con_costo(pan(100, 4)));
    let foto = prueba.foto(None).await;
    let respuesta = comprar(&app, &token, 1, escrito).await;
    assert_eq!(respuesta.json(200), con_costo(pan(100, 4)));
    assert_eq!(prueba.foto(None).await, foto);
    // Sin lo pagado, el dueño igual deja su fila en compras.
    assert_eq!(
        prueba.compras().await,
        ["01|Distribuidora de ejemplo|1000", "02|-|-"]
    );
    assert_eq!(ahora(&app, &token).await, pan(100, 4));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_veinte_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let con_pago = compra(llegada(1, 50), Some(1000), None);
    let costo = json!({ "pagado": 1000, "cantidad": 50 });
    for (ruta, cuerpo, esperado) in [
        (
            ruta_compra(1),
            con_pago,
            json!({ "producto": pan(96, 3), "costo": costo }),
        ),
        (ruta_llegada(2), llegada(1, 50), pan(146, 4)),
        (
            ruta_correccion(3),
            correccion(1, 146, 100, Some("conteo")),
            pan(100, 5),
        ),
    ] {
        let envios = vec![(token.as_str(), ruta.clone(), cuerpo); 20];
        let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
        let mut esperados = vec![200; 19];
        esperados.push(201);
        assert_eq!(estados(&respuestas), esperados, "{ruta}");
        for respuesta in respuestas {
            assert_eq!(respuesta.json(respuesta.estado), esperado, "{ruta}");
        }
    }
    assert_eq!(
        prueba.libro().await[1..],
        [
            "llegada|-|01|unidad|50|3|900480317",
            "llegada|-|01|unidad|50|4|900480317",
            "correccion|conteo|01|unidad|-46|5|900480317",
        ]
    );
    assert_eq!(prueba.costos().await.len(), 1);
    // La segunda la anotó el dueño por la ruta de todos: cuenta como la de cualquiera.
    assert_eq!(prueba.compras().await, ["01|-|1000"]);
    assert_eq!(prueba.anotado(0).await.len(), 3);
}

// --- CA-5 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_el_mismo_identificador_con_otros_datos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_pan(&prueba, Some(46)).await;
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
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;

    let llega = con(llegada(1, 50), "precio", 35);
    let original = compra(llega.clone(), Some(1000), Some("Molino inventado"));
    let caro = |producto: Value| con(con(producto, "precio", 35), "edicion", 2);
    let creado = comprar(&app, &dueno, 1, original.clone()).await.json(201);
    assert_eq!(creado["producto"], caro(pan(96, 4)));

    let con_llegada = |llegada: Value| con(original.clone(), "llegada", llegada);
    let foto = prueba.foto(None).await;
    for (que, cuerpo) in [
        ("cantidad", con_llegada(con(llega.clone(), "cantidad", 49))),
        (
            "forma",
            con_llegada(con(llega.clone(), "se_vende_por", "kilo")),
        ),
        ("precio", con_llegada(con(llega.clone(), "precio", 30))),
        ("pago", con(original.clone(), "pagado", 1001)),
        ("proveedor", con(original.clone(), "proveedor", "Molino")),
    ] {
        let respuesta = comprar(&app, &dueno, 1, cuerpo).await;
        choque(&respuesta, YA_GUARDADO, &caro(pan(96, 4)));
        assert_eq!(prueba.foto(None).await, foto, "{que}");
    }
    // Con otro producto, el que va es el que se pidió. Si la bodega no lo tiene, 404.
    let galleta = json!({
        "id": id(2), "codigo": "96385074", "nombre": "Galleta inventada",
        "se_vende_por": "unidad", "precio": 100, "stock": 0, "contado": false, "version": 3,
        "edicion": 1,
    });
    let de_otro = |n: u32| con(llega.clone(), "producto_id", id(n));
    let respuesta = comprar(&app, &dueno, 1, con_llegada(de_otro(2))).await;
    choque(&respuesta, YA_GUARDADO, &galleta);
    let respuesta = recibir(&app, &vendedor, 1, de_otro(2)).await;
    choque(&respuesta, YA_GUARDADO, &galleta);
    let respuesta = comprar(&app, &dueno, 1, con_llegada(de_otro(8))).await;
    assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE);
    assert_eq!(prueba.foto(None).await, foto);
    // Lo que el pedido no dice de la compra no se compara (spec 023): repetirla es 200, también por la ruta de
    // todos, que no puede decirlo y no se entera de que hay una compra.
    for cuerpo in [
        con(original.clone(), "pagado", Value::Null),
        con(original.clone(), "proveedor", Value::Null),
        compra(llega.clone(), None, None),
    ] {
        let respuesta = comprar(&app, &dueno, 1, cuerpo.clone()).await;
        assert_eq!(respuesta.json(200), creado, "{cuerpo}");
    }
    let respuesta = recibir(&app, &vendedor, 1, llega.clone()).await;
    assert_eq!(respuesta.json(200), caro(pan(96, 4)));
    assert_eq!(prueba.foto(None).await, foto);
    recibir(&app, &vendedor, 2, llegada(1, 4)).await.json(201);
    let foto = prueba.foto(None).await;
    // La de un vendedor, repetida por el dueño sin decir nada, también es la misma. Con un monto o un proveedor
    // no: para eso está «Completar».
    let sin_decir = compra(llegada(1, 4), None, None);
    let respuesta = comprar(&app, &dueno, 2, sin_decir).await.json(200);
    assert_eq!(respuesta["producto"], caro(pan(100, 5)));
    for cuerpo in [
        compra(llegada(1, 4), Some(80), None),
        compra(llegada(1, 4), None, Some("Molino inventado")),
    ] {
        let respuesta = comprar(&app, &dueno, 2, cuerpo).await;
        choque(&respuesta, YA_GUARDADO, &caro(pan(100, 5)));
    }
    let respuesta = recibir(&app, &vendedor, 2, llegada(1, 5)).await;
    choque(&respuesta, YA_GUARDADO, &caro(pan(100, 5)));

    // El precio es el de ahora, no el que se envió. Sin precio no se compara.
    let repetida = recibir(&app, &vendedor, 2, con(llegada(1, 4), "precio", 35)).await;
    assert_eq!(repetida.json(200), caro(pan(100, 5)));
    let repetida = comprar(&app, &dueno, 1, con_llegada(llegada(1, 50))).await;
    assert_eq!(repetida.json(200)["producto"], caro(pan(100, 5)));
    assert_eq!(prueba.foto(None).await, foto);

    let editado = con(
        datos(Some("7750000000014"), "Pan francés", 40),
        "edicion",
        2,
    );
    let editado = guardar(&app, &dueno, &id(1), editado).await.json(200);
    let respuesta = comprar(&app, &dueno, 1, original).await;
    choque(&respuesta, YA_GUARDADO, &editado);
}

/// Un identificador es de una llegada o de una corrección, aunque muevan lo mismo. El conteo con
/// el que nació un producto también ocupa el suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_una_llegada_no_es_una_correccion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let ruta_de = |tipo: &str, id: &str| format!("/v1/{tipo}/{id}");
    let mas_cincuenta = correccion(1, 46, 96, Some("conteo"));

    recibir(&app, &token, 1, llegada(1, 50)).await.json(201);
    let ruta = ruta_de("correcciones", &llegada_id(1));
    let respuesta = poner(&app, &token, &ruta, mas_cincuenta.clone()).await;
    choque(&respuesta, YA_GUARDADO, &pan(96, 3));

    let otra = correccion(1, 96, 100, Some("conteo"));
    corregir(&app, &token, 1, otra).await.json(201);
    let foto = prueba.foto(None).await;
    for tipo in ["llegadas", "dueno/llegadas"] {
        let ruta = ruta_de(tipo, &correccion_id(1));
        let cuerpo = match tipo {
            "llegadas" => llegada(1, 4),
            _ => compra(llegada(1, 4), None, None),
        };
        let respuesta = poner(&app, &token, &ruta, cuerpo).await;
        choque(&respuesta, YA_GUARDADO, &pan(100, 4));
    }
    assert_eq!(prueba.foto(None).await, foto);

    let nuevo = con(
        datos(Some("96385074"), "Galleta inventada", 100),
        "stock",
        50,
    );
    let creado = guardar(&app, &token, &id(2), nuevo).await.json(201);
    let foto = prueba.foto(None).await;
    for (ruta, cuerpo) in [
        (ruta_de("llegadas", &id(2)), llegada(2, 50)),
        (
            ruta_de("correcciones", &id(2)),
            correccion(2, 0, 50, Some("conteo")),
        ),
        (ruta_de("correcciones", &id(2)), correccion(2, 0, 50, None)),
    ] {
        let respuesta = poner(&app, &token, &ruta, cuerpo).await;
        choque(&respuesta, YA_GUARDADO, &creado);
    }
    assert_eq!(prueba.foto(None).await, foto);
}

// --- CA-6 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_dos_celulares_reciben_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    let envios = vec![
        (
            token.as_str(),
            ruta_compra(1),
            compra(llegada(1, 10), Some(250), None),
        ),
        (
            otro.as_str(),
            ruta_compra(2),
            compra(llegada(1, 5), Some(130), None),
        ),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let vistos: Vec<Value> = respuestas.iter().map(|r| r.json(201)).collect();
    // Gane quien gane, la segunda ve las dos, y vale el costo de esa.
    let ultima = usize::from(vistos[1]["producto"]["version"] == 4);
    assert_eq!(vistos[ultima]["producto"], pan(61, 4));
    let primera = 46 + [10, 5][1 - ultima];
    assert_eq!(vistos[1 - ultima]["producto"], pan(primera, 3));
    let costo = [
        json!({ "pagado": 250, "cantidad": 10 }),
        json!({ "pagado": 130, "cantidad": 5 }),
    ][ultima]
        .clone();
    let queda = json!({ "producto": pan(61, 4), "costo": costo });
    assert_eq!(vistos[ultima], queda);
    assert_eq!(ver_con_costo(&app, &token, 1).await.json(200), queda);
}

/// CO-08: se vendieron 2 sin tenerlos anotados y llegan 10. Contado, quedan 8; sin contar parte de
/// 0 y quedan los 10 que se anotaron (spec 006, CA-31).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_co_08_con_menos_2_llegan_10(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(0)).await;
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
    for (n, precio) in [(1, 30), (2, 100)] {
        let dos = venta(&[linea(n, 2, precio)], yape(), 2 * precio);
        vender(&app, &token, n, dos).await.json(201);
    }
    for (n, antes, hay, anotado) in [(1, true, 8, "-2|8"), (2, false, 10, "-|10")] {
        let lista = listar(&app, &token).await.json(200);
        let visto = &lista["productos"][0];
        assert_eq!(
            [&visto["id"], &visto["stock"], &visto["contado"]],
            [&json!(id(n)), &json!(-2), &json!(antes)]
        );
        let queda = recibir(&app, &token, n, llegada(n, 10)).await.json(201);
        assert_eq!(
            (&queda["stock"], &queda["contado"]),
            (&json!(hay), &json!(true))
        );
        let fila = format!("mercaderia_recibida|900480317|0{n}|{anotado}");
        assert_eq!(prueba.anotado(n as usize - 1).await, [fila]);
    }
}

// --- CA-7 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_precio_nuevo_cambia_el_producto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let escrito = |nombre: &str, precio: i64, edicion: i32| {
        con(
            datos(Some("7750000000014"), nombre, precio),
            "edicion",
            edicion,
        )
    };

    // Solo se mueve el stock: con la edición de antes todavía se puede editar.
    recibir(&app, &token, 1, llegada(1, 4)).await.json(201);
    // Con el mismo precio, también.
    let mismo = con(llegada(1, 5), "precio", 30);
    let respuesta = recibir(&app, &token, 2, mismo).await;
    assert_eq!(respuesta.json(201), pan(55, 4));
    let cambio = correccion(1, 55, 50, Some("conteo"));
    corregir(&app, &token, 1, cambio).await.json(201);
    let editado = guardar(&app, &token, &id(1), escrito("Pan inventado", 30, 1)).await;
    let nombrado = |stock: i64, precio: i64, version: i64, edicion: i32| {
        let producto = con(pan(stock, version), "nombre", "Pan inventado");
        con(con(producto, "precio", precio), "edicion", edicion)
    };
    assert_eq!(editado.json(200), nombrado(50, 30, 6, 2));

    // Con otro precio, por debajo de lo que cuesta: se acepta, y sube la edición.
    let vistas = prueba.anotado(0).await.len();
    let barato = compra(con(llegada(1, 10), "precio", 20), Some(350), None);
    let respuesta = comprar(&app, &token, 3, barato).await;
    let queda = nombrado(60, 20, 7, 3);
    assert_eq!(
        respuesta.json(201),
        json!({ "producto": queda, "costo": { "pagado": 350, "cantidad": 10 } })
    );
    let mut anotado = prueba.anotado(vistas).await;
    anotado.sort();
    assert_eq!(
        anotado,
        [
            "mercaderia_recibida|900480317|01|50|60",
            "precio_cambiado|900480317|01|30|20",
        ]
    );
    let foto = prueba.foto(None).await;
    let respuesta = guardar(&app, &token, &id(1), escrito("Pan de yema", 20, 2)).await;
    choque(&respuesta, PRODUCTO_CAMBIADO, &queda);
    assert_eq!(prueba.foto(None).await, foto);

    // De dos precios vale el último que llega, también si lo anota otra persona.
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let caro = con(llegada(1, 1), "precio", 45);
    let respuesta = recibir(&app, &vendedor, 4, caro).await;
    assert_eq!(respuesta.json(201), nombrado(61, 45, 8, 4));
    assert_eq!(ahora(&app, &token).await, nombrado(61, 45, 8, 4));
}

// --- CA-8 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_corregir_y_repetir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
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
    let cuenta = correccion(1, 46, 40, Some("se_malogro"));

    let respuesta = corregir(&app, &token, 1, cuenta.clone()).await;
    assert_eq!(respuesta.json(201), pan(40, 4));
    assert_eq!(
        prueba.libro().await[1..],
        ["correccion|se_malogro|01|unidad|-6|4|900480317"]
    );
    assert_eq!(
        prueba.anotado(0).await,
        ["stock_corregido|900480317|01|46|40"]
    );

    // El stock ya es otro, y repetirlo no corrige otra vez.
    recibir(&app, &token, 1, llegada(1, 5)).await.json(201);
    let foto = prueba.foto(None).await;
    // Se compara la diferencia: 41 donde había 47 es el mismo pedido.
    for igual in [cuenta.clone(), correccion(1, 47, 41, Some("se_malogro"))] {
        let respuesta = corregir(&app, &token, 1, igual).await;
        assert_eq!(respuesta.json(200), pan(45, 5));
    }
    for (que, cuerpo) in [
        ("hay", con(cuenta.clone(), "hay", 41)),
        ("había", con(cuenta.clone(), "habia", 45)),
        ("al revés", correccion(1, 40, 46, Some("se_malogro"))),
        ("motivo", con(cuenta.clone(), "motivo", "conteo")),
        ("sin motivo", con(cuenta.clone(), "motivo", Value::Null)),
        ("forma", con(cuenta.clone(), "se_vende_por", "kilo")),
        ("había mínimo", con(cuenta.clone(), "habia", i64::MIN)),
        ("había máximo", con(cuenta.clone(), "habia", i64::MAX)),
    ] {
        let respuesta = corregir(&app, &token, 1, cuerpo).await;
        assert_eq!(respuesta.estado, 409, "{que}: {}", respuesta.texto);
        choque(&respuesta, YA_GUARDADO, &pan(45, 5));
    }
    // Con otro producto, el que va es el que se pidió. Si la bodega no lo tiene, 404.
    let respuesta = corregir(&app, &token, 1, con(cuenta.clone(), "producto_id", id(2))).await;
    let lista = listar(&app, &token).await.json(200);
    let galleta = &lista["productos"][0];
    assert_eq!(galleta["id"], id(2));
    choque(&respuesta, YA_GUARDADO, galleta);
    let respuesta = corregir(&app, &token, 1, con(cuenta, "producto_id", id(8))).await;
    assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE);
    assert_eq!(prueba.foto(None).await, foto);
}

/// Cada motivo se guarda con su nombre. Que no haya diferencia también se anota.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_los_cinco_motivos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let motivos = [
        "conteo",
        "se_malogro",
        "se_perdio",
        "uso_propio",
        "mal_anotado",
    ];
    for (n, motivo) in (1..).zip(motivos) {
        let habia = 47 - i64::from(n);
        let cuenta = correccion(1, habia, habia - 1, Some(motivo));
        let respuesta = corregir(&app, &token, n, cuenta).await;
        assert_eq!(respuesta.json(201), pan(habia - 1, 2 + i64::from(n)));
        assert_eq!(
            *prueba.libro().await.last().unwrap(),
            format!("correccion|{motivo}|01|unidad|-1|{}|900480317", 2 + n)
        );
    }
    let igual = correccion(1, 41, 41, Some("conteo"));
    let respuesta = corregir(&app, &token, 6, igual).await;
    assert_eq!(respuesta.json(201), pan(41, 8));
    assert_eq!(
        prueba.anotado(5).await,
        ["stock_corregido|900480317|01|41|41"]
    );
}

// --- CA-9 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_stock_cambio_mientras_contaban(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    recibir(&app, &token, 1, llegada(1, 5)).await.json(201);
    let foto = prueba.foto(None).await;
    for habia in [46, 50, 52, 0, -51, i64::MIN, i64::MAX] {
        let cuenta = correccion(1, habia, 40, Some("conteo"));
        let respuesta = corregir(&app, &token, 1, cuenta).await;
        choque(&respuesta, STOCK_CAMBIADO, &pan(51, 3));
        assert_eq!(prueba.foto(None).await, foto, "{habia}");
    }
    // El mismo identificador, con lo que dice ahora.
    let cuenta = correccion(1, 51, 40, Some("conteo"));
    let respuesta = corregir(&app, &token, 1, cuenta).await;
    assert_eq!(respuesta.json(201), pan(40, 4));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_sin_motivo_solo_la_primera_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, None).await;

    // Sin contar, `habia` también tiene que ser el de ahora.
    let respuesta = corregir(&app, &token, 1, correccion(1, 3, 40, None)).await;
    choque(&respuesta, STOCK_CAMBIADO, &pan(Value::Null, 1));

    let primera = correccion(1, 0, 40, None);
    let respuesta = corregir(&app, &token, 1, primera.clone()).await;
    assert_eq!(respuesta.json(201), pan(40, 2));
    assert_eq!(
        prueba.libro().await,
        ["correccion|primer_conteo|01|unidad|40|2|900480317"]
    );
    assert_eq!(
        prueba.anotado(0).await,
        ["stock_corregido|900480317|01|-|40"]
    );
    // Repetirla da 200, aunque ya esté contado. El campo puede faltar o ir vacío.
    let mut sin_campo = primera.clone();
    sin_campo.as_object_mut().unwrap().remove("motivo");
    for cuerpo in [primera, sin_campo] {
        let respuesta = corregir(&app, &token, 1, cuerpo).await;
        assert_eq!(respuesta.json(200), pan(40, 2));
    }

    // Ya contado, sin decir por qué, no: ni con lo que hay ahora, ni sin diferencia.
    let foto = prueba.foto(None).await;
    for hay in [30, 40] {
        let respuesta = corregir(&app, &token, 2, correccion(1, 40, hay, None)).await;
        choque(&respuesta, STOCK_CAMBIADO, &pan(40, 2));
    }
    assert_eq!(prueba.foto(None).await, foto);
    // También contado en 0.
    let a_cero = correccion(1, 40, 0, Some("se_perdio"));
    corregir(&app, &token, 2, a_cero).await.json(201);
    let respuesta = corregir(&app, &token, 3, correccion(1, 0, 12, None)).await;
    choque(&respuesta, STOCK_CAMBIADO, &pan(0, 3));
    let con_motivo = correccion(1, 0, 12, Some("mal_anotado"));
    let respuesta = corregir(&app, &token, 3, con_motivo).await;
    assert_eq!(respuesta.json(201), pan(12, 4));
}

/// Dos celulares sobre el mismo stock: gana uno, y el otro ve lo que quedó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_dos_celulares_cuentan_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, None).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    // Primero sin contar y sin motivo; después, desde lo que quedó, con motivo.
    let (mut habia, mut version) = (0, 1);
    for (vez, motivo, cuentan) in [(0, None, [46, 45]), (1, Some("conteo"), [40, 41])] {
        let envios = vec![
            (
                token.as_str(),
                ruta_correccion(10 + vez),
                correccion(1, habia, cuentan[0], motivo),
            ),
            (
                otro.as_str(),
                ruta_correccion(20 + vez),
                correccion(1, habia, cuentan[1], motivo),
            ),
        ];
        let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
        assert_eq!(estados(&respuestas), [201, 409]);
        let gano = usize::from(respuestas[0].estado != 201);
        habia = cuentan[gano];
        version += 1;
        assert_eq!(respuestas[gano].json(201), pan(habia, version));
        choque(&respuestas[1 - gano], STOCK_CAMBIADO, &pan(habia, version));
    }
    assert_eq!(prueba.libro().await.len(), 2);
}

/// De `ATAQUES.md`: se corrige el stock mientras entra otra cosa. Gane quien gane, no se pierde
/// ni se inventa nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_corregir_mientras_llega_o_cambia_de_forma(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    let cuenta = correccion(1, 46, 40, Some("conteo"));
    let envios = vec![
        (token.as_str(), ruta_correccion(1), cuenta),
        (otro.as_str(), ruta_llegada(1), llegada(1, 5)),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let stock = if respuestas[0].estado == 201 {
        assert_eq!(respuestas[0].json(201), pan(40, 3));
        assert_eq!(respuestas[1].json(201), pan(45, 4));
        45
    } else {
        assert_eq!(respuestas[1].json(201), pan(51, 3));
        choque(&respuestas[0], STOCK_CAMBIADO, &pan(51, 3));
        51
    };

    // Pasa a kilo mientras llegan 5 unidades: siempre queda por kilo, en 0 y sin contar.
    let a_kilo = con(
        datos(Some("7750000000014"), "Pan francés", 30),
        "edicion",
        1,
    );
    let envios = vec![
        (
            token.as_str(),
            format!("/v1/productos/{}", id(1)),
            con(a_kilo, "se_vende_por", "kilo"),
        ),
        (otro.as_str(), ruta_llegada(2), llegada(1, 5)),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let queda = respuestas[0].json(200);
    assert_eq!(
        [&queda["se_vende_por"], &queda["stock"], &queda["contado"]],
        [&json!("kilo"), &json!(0), &json!(false)]
    );
    if respuestas[1].estado == 201 {
        assert_eq!(respuestas[1].json(201)["stock"], stock + 5);
    } else {
        choque(&respuestas[1], FORMA_CAMBIADA, &queda);
    }
    assert_eq!(ahora(&app, &token).await, queda);
}

// --- CA-12 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_con_la_forma_vieja_no_se_mueve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(24)).await;
    recibir(&app, &token, 1, llegada(1, 6)).await.json(201);
    let cuenta = correccion(1, 30, 24, Some("conteo"));
    corregir(&app, &token, 1, cuenta.clone()).await.json(201);
    let vistas = prueba.anotado(0).await.len();

    let a_kilo = con(
        datos(Some("7750000000014"), "Pan francés", 30),
        "edicion",
        1,
    );
    let a_kilo = con(a_kilo, "se_vende_por", "kilo");
    let respuesta = guardar(&app, &token, &id(1), a_kilo).await;
    let por_kilo = |stock: Value, version: i64| {
        con(
            con(pan(stock, version), "se_vende_por", "kilo"),
            "edicion",
            2,
        )
    };
    assert_eq!(respuesta.json(200), por_kilo(Value::Null, 5));
    assert_eq!(
        *prueba.libro().await.last().unwrap(),
        "correccion|cambio_de_forma|01|unidad|-24|5|900480317"
    );
    let mut anotado = prueba.anotado(vistas).await;
    anotado.sort();
    assert_eq!(
        anotado,
        [
            "forma_de_venta_cambiada|900480317|01|0|1",
            "stock_corregido|900480317|01|24|-",
        ]
    );

    let foto = prueba.foto(None).await;
    for respuesta in [
        recibir(&app, &token, 2, llegada(1, 6)).await,
        comprar(&app, &token, 2, compra(llegada(1, 6), Some(120), None)).await,
        corregir(&app, &token, 2, correccion(1, 0, 6, None)).await,
        // Antes que «el stock cambió».
        corregir(&app, &token, 2, correccion(1, 24, 6, Some("conteo"))).await,
    ] {
        choque(&respuesta, FORMA_CAMBIADA, &por_kilo(Value::Null, 5));
    }
    // Lo que ya se había guardado antes del cambio se reconoce igual.
    for respuesta in [
        recibir(&app, &token, 1, llegada(1, 6)).await,
        corregir(&app, &token, 1, cuenta).await,
    ] {
        assert_eq!(respuesta.json(200), por_kilo(Value::Null, 5));
    }
    assert_eq!(prueba.foto(None).await, foto);

    // Por kilo, en gramos.
    let gramos = con(llegada(1, 2_500), "se_vende_por", "kilo");
    let respuesta = recibir(&app, &token, 2, gramos).await;
    assert_eq!(respuesta.json(201), por_kilo(json!(2_500), 6));
}

// --- CA-13 ---

/// Los 400 de las dos llegadas y de la corrección, con y sin sesión.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_lo_que_no_se_entiende_da_400(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let foto = prueba.foto(None).await;
    // Además está mal lo que daría 422 o 404: el 400 va antes que todo.
    let llega = con(con(llegada(8, 0), "precio", 0), "cantidad", 0);
    let cuenta = correccion(8, 0, -1, None);
    let nuevo = con(con(datos(Some("1"), "¡!", 0), "stock", -1), "nombre", "");
    let sin = |cuerpo: &Value, campo: &str| {
        let mut cuerpo = cuerpo.clone();
        cuerpo.as_object_mut().unwrap().remove(campo);
        cuerpo
    };
    let (a, b) = (ruta_llegada(9), ruta_compra(9));
    let (c, p, d) = (
        ruta_correccion(9),
        format!("/v1/productos/{}", id(9)),
        ruta_dueno(9),
    );

    let mut casos: Vec<(&str, Value)> = Vec::new();
    let enorme = json!(9_223_372_036_854_775_808_u64);
    let raros = [json!(2.5), json!(5.0), json!("5"), json!(true), enorme];
    for raro in &raros {
        for campo in ["cantidad", "precio"] {
            casos.push((&a, con(llega.clone(), campo, raro.clone())));
        }
        for campo in ["habia", "hay"] {
            casos.push((&c, con(cuenta.clone(), campo, raro.clone())));
        }
        casos.push((&p, con(nuevo.clone(), "stock", raro.clone())));
        casos.push((
            &b,
            con(compra(llega.clone(), None, None), "pagado", raro.clone()),
        ));
        casos.push((&d, json!({ "datos": nuevo, "costo": raro })));
    }
    for (campo, valor) in [
        ("cantidad", Value::Null),
        ("producto_id", json!("7750000000014")),
        ("se_vende_por", json!("litro")),
        // Lo que un vendedor no puede enviar, y lo que solo sabe el libro.
        ("pagado", json!(1000)),
        ("pagado", Value::Null),
        ("costo", json!(20)),
        ("proveedor", json!("Molino inventado")),
        ("contado", json!(true)),
        ("stock", json!(5)),
    ] {
        casos.push((&a, con(llega.clone(), campo, valor)));
    }
    for (campo, valor) in [
        ("hay", Value::Null),
        ("habia", Value::Null),
        ("costo", json!(20)),
        ("contado", json!(true)),
        ("motivo", json!("robo")),
        ("motivo", json!("")),
        // Estos los pone el servidor.
        ("motivo", json!("primer_conteo")),
        ("motivo", json!("al_crear")),
        ("motivo", json!("cambio_de_forma")),
    ] {
        casos.push((&c, con(cuenta.clone(), campo, valor)));
    }
    for (campo, valor) in [("contado", json!(true)), ("costo", json!(20))] {
        casos.push((&p, con(nuevo.clone(), campo, valor)));
    }
    for (campo, valor) in [
        ("contado", json!(true)),
        ("costo", json!(20)),
        ("cantidad", json!(5)),
        ("proveedor", json!(5)),
    ] {
        casos.push((&b, con(compra(llega.clone(), None, None), campo, valor)));
    }
    for (campo, valor) in [("contado", json!(true)), ("pagado", json!(5))] {
        casos.push((&d, con(json!({ "datos": nuevo }), campo, valor)));
        // Tampoco dentro de los datos que comparten las dos rutas.
        casos.push((&d, json!({ "datos": con(nuevo.clone(), campo, json!(1)) })));
        let dentro = con(llega.clone(), campo, json!(1));
        casos.push((&b, compra(dentro, None, None)));
    }
    for visto in [
        json!(380),
        json!("380"),
        json!({ "pagado": 380 }),
        json!({ "pagado": 380, "cantidad": null }),
        json!({ "pagado": 3.8, "cantidad": 1 }),
    ] {
        let cuerpo = json!({ "datos": nuevo, "costo": 390, "costo_visto": visto });
        casos.push((&d, cuerpo));
        casos.push((&p, con(nuevo.clone(), "costo_visto", visto)));
    }
    for campo in ["producto_id", "se_vende_por", "cantidad"] {
        casos.push((&a, sin(&llega, campo)));
    }
    for campo in ["producto_id", "se_vende_por", "habia", "hay"] {
        casos.push((&c, sin(&cuenta, campo)));
    }
    casos.push((&b, llega.clone()));
    casos.push((&d, nuevo.clone()));
    // El stock se dice al crear; al editar se corrige aparte.
    let editado = con(nuevo.clone(), "edicion", 1);
    casos.push((&p, editado.clone()));
    casos.push((&p, con(editado.clone(), "stock", 0)));
    casos.push((&d, json!({ "datos": editado })));

    let ajeno = "7750000000014";
    let rutas_mal = [
        "llegadas",
        "correcciones",
        "dueno/llegadas",
        "dueno/productos",
    ]
    .map(|tipo| format!("/v1/{tipo}/{ajeno}"));
    let cuerpos = [
        llega.clone(),
        cuenta,
        compra(llega, None, None),
        json!({ "datos": nuevo }),
    ];
    casos.extend(rutas_mal.iter().map(String::as_str).zip(cuerpos));

    assert!(casos.len() > 80);
    for (ruta, cuerpo) in casos {
        for token in [Some(token.as_str()), None] {
            let respuesta = pedir(&app, "PUT", ruta, token, Some(cuerpo.clone())).await;
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{ruta} {cuerpo}");
        }
    }
    let ruta = format!("/v1/dueno/productos/{ajeno}");
    let respuesta = pedir(&app, "GET", &ruta, Some(&token), None).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    assert_eq!(prueba.foto(None).await, foto);
}

/// Los 422, en su orden y antes que el 404; y lo que justo entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_los_topes_de_llegadas_y_correcciones(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    prueba
        .producto(BODEGA, &id(2), "96385074", "Queso inventado", "kilo", 2_800)
        .await;
    let foto = prueba.foto(None).await;
    let kilo = |cuerpo: Value| con(cuerpo, "se_vende_por", "kilo");
    let precio = |precio: i64| con(llegada(1, 5), "precio", precio);

    let largo = "ñ".repeat(61);
    let mut casos = Vec::new();
    for cantidad in [0, -1, 10_000, i64::MAX, i64::MIN] {
        casos.push((llegada(1, cantidad), None, None, CANTIDAD_INVALIDA));
    }
    for cantidad in [0, -1, 1_000_000] {
        casos.push((kilo(llegada(2, cantidad)), None, None, CANTIDAD_INVALIDA));
    }
    for malo in [0, -1, 10_000_000] {
        casos.push((precio(malo), None, None, PRECIO_INVALIDO));
        casos.push((llegada(1, 5), Some(malo), None, COSTO_INVALIDO));
    }
    for malo in [
        "",
        "   ",
        "¡!",
        "\u{200b}",
        "\u{3164}",
        "Mo\u{0}lino",
        &largo,
    ] {
        casos.push((llegada(1, 5), None, Some(malo), PROVEEDOR_INVALIDO));
    }
    // En orden: cantidad, precio, lo pagado y proveedor.
    let todo_mal = con(precio(0), "cantidad", 0);
    casos.push((todo_mal, Some(0), Some(""), CANTIDAD_INVALIDA));
    casos.push((precio(0), Some(0), Some(""), PRECIO_INVALIDO));
    casos.push((precio(30), Some(0), Some(""), COSTO_INVALIDO));
    for (llega, pagado, proveedor, esperado) in casos {
        // Antes que el 404, y que decir que ahora se vende de otra forma.
        let que = format!("{llega} {pagado:?} {proveedor:?}");
        let inexistente = con(llega.clone(), "producto_id", id(8));
        for llega in [llega, inexistente] {
            let cuerpo = compra(llega.clone(), pagado, proveedor);
            let respuesta = comprar(&app, &token, 1, cuerpo).await;
            assert_eq!(respuesta.par(), esperado, "{que}");
            if pagado.is_none() && proveedor.is_none() {
                let respuesta = recibir(&app, &token, 1, llega).await;
                assert_eq!(respuesta.par(), esperado, "{que}");
            }
        }
    }
    for cuenta in [
        correccion(1, 46, -1, Some("conteo")),
        correccion(1, 46, 100_000, Some("conteo")),
        correccion(1, 0, i64::MAX, None),
        correccion(8, 46, 100_000, Some("conteo")),
        kilo(correccion(2, 0, 10_000_000, None)),
        kilo(correccion(2, 0, -1, None)),
    ] {
        let respuesta = corregir(&app, &token, 1, cuenta.clone()).await;
        assert_eq!(respuesta.par(), CANTIDAD_INVALIDA, "{cuenta}");
    }
    assert_eq!(prueba.foto(None).await, foto);

    // Lo más chico y lo más grande que entra. El stock, que es una suma, no tiene tope.
    let sesenta = "ñ".repeat(60);
    for (n, llega, pagado, proveedor, stock) in [
        (1, precio(1), Some(1), Some("7"), 51),
        (
            2,
            con(precio(9_999_999), "cantidad", 9_999),
            Some(9_999_999),
            Some(sesenta.as_str()),
            10_050,
        ),
        (3, llegada(1, 1), None, None, 10_051),
        (4, kilo(llegada(2, 1)), None, None, 1),
        (5, kilo(llegada(2, 999_999)), None, None, 1_000_000),
    ] {
        let respuesta = comprar(&app, &token, n, compra(llega, pagado, proveedor)).await;
        assert_eq!(respuesta.json(201)["producto"]["stock"], stock, "{n}");
    }
    for (n, cuenta) in [
        (1, correccion(1, 10_051, 99_999, Some("conteo"))),
        (2, correccion(1, 99_999, 0, Some("conteo"))),
        (3, kilo(correccion(2, 1_000_000, 9_999_999, Some("conteo")))),
    ] {
        let hay = cuenta["hay"].clone();
        let respuesta = corregir(&app, &token, n, cuenta).await;
        assert_eq!(respuesta.json(201)["stock"], hay, "{n}");
    }
    let respuesta = comprar(
        &app,
        &token,
        6,
        compra(kilo(llegada(2, 999_999)), None, None),
    )
    .await;
    assert_eq!(respuesta.json(201)["producto"]["stock"], 10_999_998);
}

/// Uno de otra bodega y uno que no existe dan lo mismo, letra por letra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_un_producto_ajeno_da_404(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba
        .producto(OTRA_BODEGA, &id(9), "96385074", "Yuca ajena", "unidad", 380)
        .await;
    prueba
        .mover(OTRA_BODEGA, &id(9), "correccion", "conteo", 7)
        .await;
    prueba.costo(OTRA_BODEGA, &id(9), 1_900, 5).await;
    let foto = prueba.foto(None).await;
    let editado = con(leche(), "edicion", 1);
    for n in [8, 9] {
        for respuesta in [
            recibir(&app, &token, 1, llegada(n, 5)).await,
            // La forma tampoco delata nada.
            recibir(&app, &token, 1, con(llegada(n, 5), "se_vende_por", "kilo")).await,
            comprar(&app, &token, 1, compra(llegada(n, 5), Some(100), None)).await,
            corregir(&app, &token, 1, correccion(n, 7, 6, Some("conteo"))).await,
            corregir(&app, &token, 1, correccion(n, 0, 6, None)).await,
            ver_con_costo(&app, &token, n).await,
            guardar_con_costo(&app, &token, n, editado.clone(), Some(100)).await,
        ] {
            assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{n}");
        }
    }
    assert_eq!(prueba.foto(None).await, foto);
    // El identificador que dio 404 no quedó gastado. Usado, sigue sin delatar el ajeno.
    recibir(&app, &token, 1, llegada(1, 5)).await.json(201);
    for n in [8, 9] {
        let respuesta = recibir(&app, &token, 1, llegada(n, 5)).await;
        assert_eq!(respuesta.par(), PRODUCTO_NO_EXISTE, "{n}");
    }
}

// --- CA-14 ---

/// La comprobación que corre al terminar cada prueba, con cada descuadre sembrado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_un_descuadre_hace_fallar_la_prueba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    let _ = con_pan(&prueba, Some(46)).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba
        .producto(OTRA_BODEGA, &id(2), "96385074", "Yuca ajena", "kilo", 380)
        .await;
    // En cada caso cambia una cosa de uno de los dos productos.
    for (cambio, regreso, dice) in [
        (
            "stock = 47 WHERE stock = 46",
            "stock = 46 WHERE stock = 47",
            "stock 47 y su libro suma 46; contado t y su libro dice t",
        ),
        (
            "stock = -1 WHERE stock = 0",
            "stock = 0 WHERE stock = -1",
            "stock -1 y su libro suma 0; contado f y su libro dice f",
        ),
        (
            "contado = false WHERE stock = 46",
            "contado = true WHERE stock = 46",
            "stock 46 y su libro suma 46; contado f y su libro dice t",
        ),
        (
            "contado = true WHERE stock = 0",
            "contado = false WHERE stock = 0",
            "stock 0 y su libro suma 0; contado t y su libro dice f",
        ),
        // Pasó a kilo sin anotarlo: lo contado en unidades ya no vale.
        (
            "se_vende_por = 'kilo' WHERE stock = 46",
            "se_vende_por = 'unidad' WHERE stock = 46",
            "stock 46 y su libro suma 0; contado t y su libro dice f",
        ),
    ] {
        assert_eq!(al_soltar(Prueba::nueva(conexion.clone())), None, "{cambio}");
        prueba.sql(&format!("UPDATE productos SET {cambio}")).await;
        let fallo = al_soltar(Prueba::nueva(conexion.clone()));
        let fallo = fallo.unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(fallo.contains(dice), "{cambio}: {fallo}");
        assert!(fallo.contains("el stock no cuadra con su libro"), "{fallo}");
        prueba.sql(&format!("UPDATE productos SET {regreso}")).await;
    }
}

/// Si la base no contesta, la comprobación tampoco pasa.
#[tokio::test]
async fn ca_14_sin_poder_comprobar_tambien_falla() {
    let nadie = PgConnectOptions::new_without_pgpass()
        .host("127.0.0.1")
        .port(1);
    assert!(al_soltar(Prueba::nueva(nadie)).is_some());
}

/// Toda prueba con base, también una nueva, pasa por `Prueba` y su comprobación.
#[test]
fn ca_14_ninguna_prueba_con_base_se_la_salta() {
    let mut vistas = 0;
    for archivo in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests")).unwrap() {
        let ruta = archivo.unwrap().path();
        if ruta.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let codigo = std::fs::read_to_string(&ruta).unwrap();
        for prueba in codigo.split("\n#[sqlx::test").skip(1) {
            let prueba = prueba.split("\n}\n").next().unwrap();
            let nombre = prueba.lines().find(|l| l.contains("fn ")).unwrap();
            // `montar` y `Mundo` son los de los escenarios: llevan una `Prueba` dentro.
            assert!(
                ["Prueba::nueva(", "montar(", "Mundo::nuevo("]
                    .iter()
                    .any(|abre| prueba.contains(abre)),
                "{}: {nombre}",
                ruta.display()
            );
            vistas += 1;
        }
        // Un montaje la lleva de verdad, y no se suelta en la misma línea en que se crea.
        let monta = codigo.contains("\nfn montar(") || codigo.contains("\nstruct Mundo {");
        let lleva =
            codigo.contains("Prueba::nueva(") && !codigo.contains("Mundo::nuevo(&conexion).");
        assert!(
            !monta || lleva,
            "{}: el montaje no la lleva",
            ruta.display()
        );
    }
    assert!(vistas > 100, "solo encontró {vistas}");
}

// --- CA-16 ---

/// Un celular anota 500 llegadas de 500 productos; mientras, otro guarda y un tercero baja.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_16_quinientas_llegadas_no_frenan_a_los_demas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const CUANTOS: u32 = 500;
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT '{BODEGA}', ('94094c70-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    lpad(n::text, 13, '0'), 'Producto ' || n, 'unidad', 100, n
               FROM generate_series(1, {CUANTOS}) n;
             UPDATE bodegas SET version = {CUANTOS} WHERE id = '{BODEGA}';"
        ))
        .await;
    let sigue = Arc::new(AtomicBool::new(true));

    let llegan = {
        let (app, token, sigue) = (app.clone(), token.clone(), Arc::clone(&sigue));
        tokio::spawn(async move {
            for n in 1..=CUANTOS {
                let cuerpo = compra(llegada(n, i64::from(n)), Some(i64::from(n) * 80), None);
                let respuesta = comprar(&app, &token, n, cuerpo).await;
                assert_eq!(respuesta.estado, 201, "{n}: {}", respuesta.texto);
            }
            sigue.store(false, Ordering::SeqCst);
        })
    };
    let guarda = {
        let (app, sigue) = (app.clone(), Arc::clone(&sigue));
        tokio::spawn(async move {
            let mut tiempos = Vec::new();
            while sigue.load(Ordering::SeqCst) {
                let nuevo = datos(None, "Recién creado", 100);
                let inicio = Instant::now();
                let n = 5_000 + u32::try_from(tiempos.len()).unwrap();
                let respuesta = guardar(&app, &otro, &id(n), nuevo).await;
                tiempos.push(inicio.elapsed());
                assert_eq!(respuesta.estado, 201, "{}", respuesta.texto);
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            tiempos
        })
    };
    // Baja desde antes de la primera llegada, siempre desde lo último que ya tiene.
    let mut desde = i64::from(CUANTOS);
    let mut vistos = BTreeMap::new();
    let mut bajadas = 0;
    loop {
        let ultima = !sigue.load(Ordering::SeqCst) || llegan.is_finished();
        let ruta = format!("/v1/productos?desde={desde}");
        let lista = pedir(&app, "GET", &ruta, Some(&token), None)
            .await
            .json(200);
        for producto in lista["productos"].as_array().unwrap() {
            desde = producto["version"].as_i64().unwrap();
            let id = producto["id"].as_str().unwrap().to_owned();
            vistos.insert(id, producto["stock"].clone());
        }
        bajadas += 1;
        if ultima && lista["hay_mas"] == false {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    llegan.await.unwrap();
    let tiempos = guarda.await.unwrap();

    assert!(
        tiempos.len() >= 10 && bajadas >= 10,
        "no se cruzaron: {} guardados y {bajadas} bajadas",
        tiempos.len()
    );
    let peor = tiempos.iter().max().unwrap();
    assert!(*peor <= Duration::from_secs(1), "tardó {peor:?}");
    let faltan: Vec<u32> = (1..=CUANTOS)
        .filter(|n| vistos.get(&id(*n)) != Some(&json!(n)))
        .collect();
    assert_eq!(faltan, Vec::<u32>::new());
}

// --- CA-17 ---

#[sqlx::test(migrations = false)]
async fn ca_17_migrar_una_base_de_la_004(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(4, &prueba.admin).await.unwrap();
    let mut tokens = Vec::new();
    for (n, bodega, celular) in [(1, BODEGA, CELULAR), (2, OTRA_BODEGA, OTRO_CELULAR)] {
        prueba.cuenta(bodega, celular).await;
        tokens.push(prueba.sesion(celular, DISPOSITIVO, n).await);
        prueba
            .producto(bodega, &id(1), "7750000000014", "Pan francés", "unidad", 30)
            .await;
        prueba
            .producto(bodega, &id(2), "96385074", "Queso inventado", "kilo", 2_800)
            .await;
        prueba
            .sql(&format!(
                "UPDATE productos SET edicion = 3 WHERE id = '{}';
                 INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
                 SELECT bodega_id, id, '{DISPOSITIVO}', 'ingreso' FROM usuarios
                  WHERE bodega_id = '{bodega}'",
                id(2)
            ))
            .await;
    }
    let todo = "SELECT 'bodegas ' || t::text FROM bodegas t
                UNION ALL SELECT 'usuarios ' || t::text FROM usuarios t
                UNION ALL SELECT 'sesiones ' || t::text FROM sesiones t
                UNION ALL SELECT 'bitacora ' || t::text FROM bitacora t
                UNION ALL SELECT 'productos ' || (to_jsonb(t) - 'stock' - 'contado' - 'minimo' - 'vence'
                                                  - 'foto')::text
                            FROM productos t
                ORDER BY 1";
    let antes = prueba.filas(todo).await;
    assert_eq!(antes.len(), 12);

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    let antes = con_las_columnas_de_la_014(con_la_columna_de_la_013(antes));
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.filas(todo).await)),
        antes
    );
    let app = prueba.servidor(CLAVE);
    let queso = json!({
        "id": id(2), "codigo": "96385074", "nombre": "Queso inventado", "se_vende_por": "kilo",
        "precio": 2_800, "stock": 0, "contado": false, "version": 2, "edicion": 3,
    });
    for token in &tokens {
        assert_eq!(
            listar(&app, token).await.json(200),
            json!({ "productos": [pan(Value::Null, 1), queso], "hay_mas": false, "solo_ver": false })
        );
        for (n, producto) in [(1, pan(Value::Null, 1)), (2, queso.clone())] {
            assert_eq!(
                ver_con_costo(&app, token, n).await.json(200),
                json!({ "producto": producto, "costo": null })
            );
        }
        let respuesta = recibir(&app, token, 1, llegada(1, 50)).await;
        assert_eq!(respuesta.json(201), pan(50, 3));
    }
}

/// Sin su fila en la bitácora no se mueve nada, ni queda gastado el identificador.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_17_sin_su_fila_no_se_guarda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    prueba
        .sql(
            "CREATE FUNCTION rechazar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'no cabe'; END $$;
             CREATE TRIGGER rechazar BEFORE INSERT ON bitacora
                 FOR EACH ROW EXECUTE FUNCTION rechazar();",
        )
        .await;
    let foto = prueba.foto(None).await;
    let pedidos = [
        (ruta_llegada(1), llegada(1, 5)),
        (ruta_compra(2), compra(llegada(1, 5), Some(100), None)),
        (ruta_correccion(1), correccion(1, 56, 40, Some("conteo"))),
    ];
    // Todavía hay 46.
    for (ruta, cuerpo) in &pedidos {
        let mut cuerpo = cuerpo.clone();
        if ruta.contains("correcciones") {
            cuerpo["habia"] = json!(46);
        }
        let respuesta = poner(&app, &token, ruta, cuerpo).await;
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{ruta}");
        assert_eq!(prueba.foto(None).await, foto, "{ruta}");
    }
    prueba.sql("DROP TRIGGER rechazar ON bitacora").await;
    for (ruta, cuerpo) in pedidos {
        poner(&app, &token, &ruta, cuerpo).await.json(201);
    }
    assert_eq!(ahora(&app, &token).await, pan(40, 5));
}

/// Lo rechazado no deja filas: ni en la bitácora, ni en el libro, ni una versión de más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_17_lo_rechazado_no_anota_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_pan(&prueba, Some(46)).await;
    let llega = compra(llegada(1, 5), Some(100), None);
    comprar(&app, &token, 1, llega.clone()).await.json(201);
    let vistas = prueba.anotado(0).await.len();
    let foto = prueba.foto(None).await;
    let kilo = con(llegada(1, 5), "se_vende_por", "kilo");
    for (estado, ruta, cuerpo) in [
        (200, ruta_compra(1), llega.clone()),
        (409, ruta_compra(1), con(llega, "pagado", 101)),
        (409, ruta_llegada(2), kilo),
        (422, ruta_llegada(2), llegada(1, 0)),
        (404, ruta_llegada(2), llegada(8, 5)),
        (
            409,
            ruta_correccion(2),
            correccion(1, 46, 40, Some("conteo")),
        ),
        (409, ruta_correccion(2), correccion(1, 51, 40, None)),
    ] {
        let respuesta = poner(&app, &token, &ruta, cuerpo).await;
        assert_eq!(respuesta.estado, estado, "{ruta}: {}", respuesta.texto);
    }
    assert_eq!(prueba.anotado(vistas).await, NADA);
    assert_eq!(prueba.foto(None).await, foto);
}

// --- CA-25 ---

/// La tabla «Sin contar», paso a paso. Se vende y se anula por la ruta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_25_sin_contar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let cola = datos(Some("7750000000014"), "Pan francés", 30);
    let respuesta = guardar(&app, &token, &id(1), cola).await;
    assert_eq!(respuesta.json(201), pan(Value::Null, 1));
    let mira = async || {
        let visto = ahora(&app, &token).await;
        (visto["stock"].as_i64().unwrap(), visto["contado"] == true)
    };
    let vende = async |v: u32, cantidad: i64| {
        let suya = venta(&[linea(1, cantidad, 30)], yape(), cantidad * 30);
        vender(&app, &token, v, suya).await.json(201);
        mira().await
    };
    let anula = async |v: u32| {
        anular(&app, &token, v).await.json(201);
        mira().await
    };

    assert_eq!(vende(1, 2).await, (-2, false));
    assert_eq!(anula(1).await, (0, false));
    // Se cuenta con 2 vendidos: `habia` es −2, y no hace falta motivo.
    assert_eq!(vende(2, 2).await, (-2, false));
    let vistas = prueba.anotado(0).await.len();
    let respuesta = corregir(&app, &token, 1, correccion(1, -2, 10, None)).await;
    assert_eq!(respuesta.json(201), pan(10, 5));
    assert_eq!(
        *prueba.libro().await.last().unwrap(),
        "correccion|primer_conteo|01|unidad|12|5|900480317"
    );
    assert_eq!(
        prueba.anotado(vistas).await,
        ["stock_corregido|900480317|01|-|10"]
    );
    assert_eq!(vende(3, 10).await, (0, true));
    assert_eq!(vende(4, 1).await, (-1, true));
    assert_eq!(anula(4).await, (0, true));

    // Crear con 0 es haber contado, y contar 0 también.
    let vacio = con(
        datos(Some("96385074"), "Galleta inventada", 100),
        "stock",
        0,
    );
    let creado = guardar(&app, &token, &id(2), vacio).await.json(201);
    assert_eq!(
        (&creado["stock"], &creado["contado"]),
        (&json!(0), &json!(true))
    );
    let sin_contar = datos(Some("0036000291452"), "Piña en almíbar", 600);
    guardar(&app, &token, &id(3), sin_contar).await.json(201);
    let respuesta = corregir(&app, &token, 3, correccion(3, 0, 0, None)).await;
    let contado = respuesta.json(201);
    assert_eq!(
        (&contado["stock"], &contado["contado"]),
        (&json!(0), &json!(true))
    );
    // Decir por qué se acepta aunque nadie lo hubiera contado.
    let otro = datos(Some("4006381333931"), "Atún inventado", 700);
    guardar(&app, &token, &id(4), otro).await.json(201);
    let respuesta = corregir(&app, &token, 4, correccion(4, 0, 3, Some("conteo"))).await;
    assert_eq!(respuesta.json(201)["contado"], true);
    assert_eq!(
        *prueba.libro().await.last().unwrap(),
        "correccion|conteo|04|unidad|3|13|900480317"
    );
}
