//! Anular una venta fiada, con la base en marcha (spec 011: CA-9 y CA-11; `contrato/valores.md`,
//! «Anular una venta fiada»). Qué redondeo se quita está en `base_pagos.rs`, y lo de las demás ventas,
//! en `base_anulacion.rs`. Los montos esperados están sacados a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NADA: [&str; 0] = [];
const DIA: i64 = 86_400_000;

/// Lo de CO-07: código, nombre, cómo se vende, precio y lo que hay.
const MOSTRADOR: [(&str, &str, &str, i64, i64); 4] = [
    ("7751271021975", "Leche Gloria 400 g", "unidad", 450, 24),
    ("96385074", "Gaseosa 500 ml", "unidad", 300, 24),
    ("7750000000014", "Pan francés", "unidad", 30, 24),
    ("2413860000017", "Papa amarilla", "kilo", 350, 3_000),
];
const LECHE: u32 = 1;
const GASEOSA: u32 = 2;
const PAN: u32 = 3;
const PAPA: u32 = 4;
const LUCIA: u32 = 1;
const CARMEN: u32 = 2;

/// Uno del mostrador, como sale en una respuesta.
fn visto(n: u32, stock: i64, version: i64) -> Value {
    let (codigo, nombre, forma, precio, _) = MOSTRADOR[n as usize - 1];
    json!({
        "id": id(n), "codigo": codigo, "nombre": nombre, "se_vende_por": forma, "precio": precio,
        "stock": stock, "contado": true, "version": version, "edicion": 1,
    })
}

/// Los cuatro del mostrador, y Lucía y Carmen sin deuda. Queda en la versión 10.
async fn con_mostrador(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    for (n, (codigo, nombre, forma, precio, hay)) in (1..).zip(MOSTRADOR) {
        prueba
            .producto(BODEGA, &id(n), codigo, nombre, forma, precio)
            .await;
        prueba
            .mover(BODEGA, &id(n), "correccion", "conteo", hay)
            .await;
    }
    prueba
        .sql("UPDATE bodegas SET creada_en = now() - interval '90 days'")
        .await;
    prueba.cliente(BODEGA, LUCIA, "Lucía del 302", None).await;
    prueba
        .cliente(BODEGA, CARMEN, "Sra. Carmen", Some("987654321"))
        .await;
    (app, token)
}

fn lucia() -> Value {
    sin_deuda(LUCIA, "Lucía del 302", None, 9)
}

/// CO-01, S/ 17.00: 1 leche, 3 gaseosas, «2 soles de papa» (571 g) y 5 panes.
fn co_01(pago: Value) -> Value {
    let lineas = [
        linea(LECHE, 1, 450),
        linea(GASEOSA, 3, 300),
        por_monto(PAPA, 200, 350),
        linea(PAN, 5, 30),
    ];
    venta(&lineas, pago, 1_700)
}

/// Lo que hay de cada uno, en orden.
async fn hay(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas("SELECT stock::text FROM productos ORDER BY id")
        .await
}

const COMO_ESTABA: [&str; 4] = ["24", "24", "24", "3000"];

// --- CA-9 ---

/// CO-07: Lucía se lleva CO-01 fiado, paga 10.00 y se anula la venta. Con todo lo que contesta y lo que se
/// guarda; después se lleva 12.00 y debe 2.00.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_co_07_lucia_queda_a_favor(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let cuerpo = co_01(fiado(LUCIA));
    let fiada = vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    assert_eq!(fiada["cliente"]["deuda"], 1_700);
    assert_eq!(hay(&prueba).await, ["23", "21", "19", "2429"]);
    let pagado = pagar(&app, &token, LUCIA, 1, 1_000, "efectivo").await;
    let pagado = pagado.json(201);
    assert_eq!(pagado["cliente"]["deuda"], 700);
    let mut vista = ver_venta(&app, &token, 1).await.json(200);
    assert_eq!(vista["anulada"], Value::Null);
    let libro = prueba.libro_de_cuentas().await;

    let anulada = anular(&app, &token, 1).await.json(201);
    let cuando = anulada["venta"]["anulada"].clone();
    assert!(cuando.is_i64());
    vista["anulada"] = cuando.clone();
    // Su última vez sigue siendo la del pago.
    let queda = debe(&lucia(), -1_000, &pagado["pago"]["hora"], 13);
    assert_eq!(
        anulada,
        json!({
            "venta": vista,
            "productos": [visto(LECHE, 24, 13), visto(GASEOSA, 24, 13), visto(PAPA, 3_000, 13),
                          visto(PAN, 24, 13)],
            "cliente": queda,
        })
    );
    assert_eq!(vista["pago"], fiado(LUCIA));
    assert_eq!(hay(&prueba).await, COMO_ESTABA);
    // Lo de antes no se toca: solo entra lo devuelto, con quién y desde dónde.
    let mut nuevo = prueba.libro_de_cuentas().await;
    assert_eq!(
        nuevo.split_off(2),
        [format!(
            "01|anulacion de fiado 1700|-|-1700|-|13|{CELULAR}|1"
        )]
    );
    assert_eq!(nuevo, libro);
    let anuladas = prueba.anulaciones().await;
    assert_eq!(anuladas.len(), 1);
    let quien = format!("01|13|{CELULAR}|{DISPOSITIVO}|");
    assert!(anuladas[0].starts_with(&quien), "{anuladas:?}");
    assert_eq!(prueba.devuelto().await.len(), 4);
    // El fiado sigue en la cuenta, con cuándo se anuló.
    let cuenta = ver_cuenta(&app, &token, LUCIA, None).await.json(200);
    assert_eq!(cuenta["cliente"], queda);
    let movimientos = cuenta["movimientos"].as_array().unwrap();
    assert_eq!(movimientos.len(), 2);
    assert_eq!(movimientos[0], pagado["pago"]);
    let suyo = &movimientos[1];
    assert_eq!(
        *suyo,
        json!({
            "id": suyo["id"], "tipo": "fiado", "hora": cuerpo["hora"], "cambio": 1_700,
            "venta_id": venta_id(1), "medio": null, "redondeo": 0, "anulado": cuando,
        })
    );

    let cuatro = venta(&[linea(GASEOSA, 4, 300)], fiado(LUCIA), 1_200);
    let fiada = vender(&app, &token, 2, cuatro).await.json(201);
    assert_eq!(fiada["cliente"]["deuda"], 200);
    assert_eq!(prueba.deudas().await, ["01|200|14|1", "02|0|10|1"]);
    assert_eq!(prueba.anotado(0).await, NADA);
}

// --- CA-11 ---

/// La misma persona desde el mismo celular la repite: 200, también con su `cliente`, como está ahora.
/// Cualquier otro, 409 sin decir a quién. Nada cambia dos veces.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_repetir_la_anulacion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    // El mismo celular que el del dueño, que prestó el suyo, y otro.
    let vendedor = prueba.sesion(VENDEDOR, DISPOSITIVO, 2).await;
    let vendedor_en_otro = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 3).await;
    let dueno_en_otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 4).await;
    vender(&app, &vendedor, 1, co_01(fiado(LUCIA)))
        .await
        .json(201);
    let primera = anular(&app, &dueno, 1).await.json(201);
    assert_eq!(primera["cliente"]["deuda"], 0);
    let foto = prueba.foto(None).await;
    for _ in 0..2 {
        assert_eq!(anular(&app, &dueno, 1).await.json(200), primera);
        assert_eq!(prueba.foto(None).await, foto);
    }
    for token in [&vendedor, &vendedor_en_otro, &dueno_en_otro] {
        assert_eq!(anular(&app, token, 1).await.par(), VENTA_YA_ANULADA);
        assert_eq!(prueba.foto(None).await, foto);
    }
    // Le fían más y la corrigen: repetirla trae a la persona como está ahora.
    vender(&app, &vendedor, 2, co_01(fiado(LUCIA)))
        .await
        .json(201);
    let nuevo = datos_de_cliente("Lucía Rojas", None);
    let corregida = corregir_cliente(&app, &dueno, LUCIA, nuevo, 1)
        .await
        .json(200);
    let repetida = anular(&app, &dueno, 1).await.json(200);
    assert_eq!(repetida["cliente"], corregida);
    assert_eq!(corregida["deuda"], 1_700);
    assert_eq!(repetida["venta"], primera["venta"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_veinte_a_la_vez_restan_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    vender(&app, &token, 1, co_01(fiado(LUCIA))).await.json(201);
    vender(&app, &token, 2, co_01(fiado(LUCIA))).await.json(201);
    let envio = (
        token.as_str(),
        ruta_anulacion(1),
        json!({ "hora": reloj() }),
    );
    let respuestas = poner_a_la_vez(&prueba, &app, vec![envio; 20]).await;
    let mut esperados = [200; 20];
    esperados[19] = 201;
    assert_eq!(estados(&respuestas), esperados);
    for respuesta in &respuestas {
        assert_eq!(respuesta.texto, respuestas[0].texto);
        let cliente = &respuesta.json(respuesta.estado)["cliente"];
        assert_eq!(cliente["deuda"], 1_700);
    }
    assert_eq!(hay(&prueba).await, ["23", "21", "19", "2429"]);
    assert_eq!(prueba.libro_de_cuentas().await.len(), 3);
}

/// Dos celulares a la vez: gana uno, y al otro nunca se le dice que salió.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_desde_dos_celulares_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    vender(&app, &dueno, 1, co_01(fiado(LUCIA))).await.json(201);
    let envios = [&dueno, &vendedor]
        .map(|token| {
            (
                token.as_str(),
                ruta_anulacion(1),
                json!({ "hora": reloj() }),
            )
        })
        .to_vec();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [201, 409]);
    let perdio = usize::from(respuestas[1].estado == 409);
    assert_eq!(respuestas[perdio].par(), VENTA_YA_ANULADA);
    assert_eq!(respuestas[1 - perdio].json(201)["cliente"]["deuda"], 0);
    assert_eq!(hay(&prueba).await, COMO_ESTABA);
}

/// La señal se corta en un momento distinto cada vez, y el celular repite: vuelve todo, una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cortada_y_repetida_queda_una_entera(_: PgPoolOptions, conexion: PgConnectOptions) {
    const CUANTAS: u32 = 30;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.fiado(BODEGA, LUCIA, 900, 5_003, reloj() - DIA).await;
    let mut ya_estaban = 0;
    for v in 1..=CUANTAS {
        vender(&app, &token, v, co_01(fiado(LUCIA))).await.json(201);
        let cortada = tokio::spawn({
            let (app, token) = (app.clone(), token.clone());
            async move { anular(&app, &token, v).await }
        });
        tokio::time::sleep(Duration::from_micros(u64::from(v) * 400)).await;
        cortada.abort();
        let respuesta = anular(&app, &token, v).await;
        assert!(
            matches!(respuesta.estado, 200 | 201),
            "{v}: {}",
            respuesta.texto
        );
        ya_estaban += u32::from(respuesta.estado == 200);
        let cliente = &respuesta.json(respuesta.estado)["cliente"];
        assert_eq!(cliente["deuda"], 5_003, "{v}");
        assert_eq!(hay(&prueba).await, COMO_ESTABA, "{v}");
    }
    assert!(ya_estaban < CUANTAS, "ningún corte llegó a tiempo");
    assert_eq!(prueba.anulaciones().await.len(), 30);
    assert_eq!(prueba.libro_de_cuentas().await.len(), 61);
}

/// Si falla cualquiera de sus partes no queda ninguna: ni el stock sin la deuda, ni la deuda sin su
/// redondeo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_entera_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let papa = venta(&[por_peso(PAPA, 677, 350)], fiado(LUCIA), 237);
    vender(&app, &token, 1, papa).await.json(201);
    prueba
        .pago(BODEGA, LUCIA, 1, (230, 7), "efectivo", reloj())
        .await;
    let foto = prueba.foto(None).await;
    for tabla in [
        "anulaciones",
        "movimientos_stock",
        "movimientos_cuenta",
        "clientes",
    ] {
        if tabla == "clientes" {
            romper_cambios(&prueba, tabla).await;
        } else {
            romper(&prueba, tabla).await;
        }
        let respuesta = anular(&app, &token, 1).await;
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{tabla}");
        assert_eq!(prueba.foto(None).await, foto, "{tabla}");
        reparar(&prueba, tabla).await;
    }
    prueba
        .sql(
            "ALTER TABLE movimientos_cuenta ADD CONSTRAINT nada
                 CHECK (tipo <> 'anulacion' OR cambio <> 7)",
        )
        .await;
    assert_eq!(anular(&app, &token, 1).await.par(), NO_DISPONIBLE);
    prueba
        .sql("ALTER TABLE movimientos_cuenta DROP CONSTRAINT nada")
        .await;
    assert_eq!(prueba.foto(None).await, foto);
    let anulada = anular(&app, &token, 1).await.json(201);
    // Lo que pagó, 2.30, y no 2.37.
    assert_eq!(anulada["cliente"]["deuda"], -230);
    assert_eq!(hay(&prueba).await, COMO_ESTABA);
}

/// Se resta de su día, igual que otra venta, y su producto que cambió de forma no vuelve: la deuda sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_se_resta_de_su_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let antes = reloj() - 2 * DIA;
    let atrasada = |cuerpo: Value| con(cuerpo, "hora", antes);
    vender(&app, &token, 1, atrasada(co_01(fiado(LUCIA))))
        .await
        .json(201);
    vender(&app, &token, 2, atrasada(co_01(yape())))
        .await
        .json(201);
    let de_carmen = venta(&[linea(PAN, 2, 30)], fiado(CARMEN), 60);
    vender(&app, &token, 3, atrasada(de_carmen)).await.json(201);
    let dia =
        format!("SELECT (to_timestamp({antes} / 1000.0) AT TIME ZONE 'America/Lima')::date::text");
    let dia = format!("dia={}", prueba.filas(&dia).await.remove(0));
    let suma = |ventas: i64, vendido: i64, anuladas: i64, anulado: i64| json!({ "ventas": ventas, "vendido": vendido, "anuladas": anuladas, "anulado": anulado });
    let lista = ventas_del_dia(&app, &token, &dia).await.json(200);
    assert_eq!(lista["suma"], suma(3, 3_460, 0, 0));
    // El pan pasa a kilo: lo que se vendió por unidad ya no se puede devolver.
    let a_kilo = json!({
        "codigo": "7750000000014", "nombre": "Pan francés", "se_vende_por": "kilo", "precio": 30,
        "edicion": 1,
    });
    guardar(&app, &token, &id(PAN), a_kilo).await.json(200);
    let anulada = anular(&app, &token, 1).await.json(201);
    let vuelve: Vec<&Value> = (0..4)
        .map(|k| &anulada["venta"]["lineas"][k]["al_anular"])
        .collect();
    assert_eq!(vuelve, ["vuelve", "vuelve", "vuelve", "no_vuelve"]);
    assert_eq!(anulada["cliente"]["deuda"], 0);
    let lista = ventas_del_dia(&app, &token, &dia).await.json(200);
    assert_eq!(lista["suma"], suma(2, 1_760, 1, 1_700));
    let suya = lista["ventas"].as_array().unwrap().iter();
    let suya: Vec<&Value> = suya.filter(|v| v["anulada"] == true).collect();
    assert_eq!(suya.len(), 1);
    assert_eq!(
        (&suya[0]["id"], &suya[0]["medio"]),
        (&json!(venta_id(1)), &json!("fiado"))
    );
    let hoy = ventas_del_dia(&app, &token, "").await.json(200);
    assert_eq!(hoy["suma"], suma(0, 0, 0, 0));
}

/// La cola del celular envía otra vez un fiado ya anulado: 200, y la deuda no se mueve, tampoco si había
/// pagado. A nombre de otro, 409.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_reenviar_un_fiado_anulado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let cuerpo = co_01(fiado(LUCIA));
    vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    pagar(&app, &token, LUCIA, 1, 1_000, "efectivo")
        .await
        .json(201);
    let anulada = anular(&app, &token, 1).await.json(201);
    let foto = prueba.foto(None).await;
    for _ in 0..2 {
        let otra_vez = con(cuerpo.clone(), "reloj", reloj() + 300_000);
        let repetida = vender(&app, &token, 1, otra_vez).await.json(200);
        assert_eq!(
            repetida,
            json!({
                "id": venta_id(1), "total": 1_700, "productos": anulada["productos"],
                "cliente": anulada["cliente"],
            })
        );
        assert_eq!(repetida["cliente"]["deuda"], -1_000);
    }
    for pago in [fiado(CARMEN), yape()] {
        let otra = vender(&app, &token, 1, con(cuerpo.clone(), "pago", pago)).await;
        assert_eq!(otra.par(), VENTA_YA_GUARDADA);
    }
    assert_eq!(prueba.foto(None).await, foto);
    let vista = ver_venta(&app, &token, 1).await.json(200);
    assert_eq!(vista, anulada["venta"]);
}

/// Un fiado ajeno es como si no existiera, y lo que no se entiende va antes: nada cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_uno_ajeno_no_se_anula(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba.cliente(OTRA_BODEGA, 5, "Doña Rosa", None).await;
    let hora = reloj() - DIA;
    prueba.fiado(OTRA_BODEGA, 5, 50, 700, hora).await;
    prueba.fiado(BODEGA, LUCIA, 1, 1_250, hora).await;
    let foto = prueba.foto(None).await;
    for v in [50, 9] {
        assert_eq!(anular(&app, &token, v).await.par(), VENTA_NO_EXISTE, "{v}");
    }
    // Ni por el identificador de su fila en la cuenta.
    let ruta = format!("/v1/ventas/{}/anulacion", movimiento_id(1));
    let respuesta = poner(&app, &token, &ruta, json!({ "hora": 0 })).await;
    assert_eq!(respuesta.par(), VENTA_NO_EXISTE);
    let mal = poner(&app, &token, &ruta_anulacion(1), json!({ "hora": -1 })).await;
    assert_eq!(mal.par(), PEDIDO_INVALIDO);
    assert_eq!(prueba.foto(None).await, foto);
}

/// Anular un pago mientras se anula su venta, en los dos órdenes: entran las dos y no debe nada ni tiene
/// a favor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_anular_a_la_vez_un_pago_y_su_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let hora = reloj() - DIA;
    for (n, primero_el_pago, en_medio) in [(LUCIA, true, 857), (CARMEN, false, -850)] {
        prueba.fiado(BODEGA, n, n, 857, hora).await;
        prueba
            .pago(BODEGA, n, n, (850, 7), "efectivo", hora + 1)
            .await;
        let el_pago = (dueno.as_str(), ruta_anular_pago(n), json!({}));
        let la_venta = (
            vendedor.as_str(),
            ruta_anulacion(n),
            json!({ "hora": reloj() }),
        );
        let envios = if primero_el_pago {
            [el_pago, la_venta]
        } else {
            [la_venta, el_pago]
        };
        let respuestas = poner_en_orden(&prueba, &app, envios).await;
        let deudas: Vec<i64> = respuestas
            .iter()
            .map(|r| r.json(201)["cliente"]["deuda"].as_i64().unwrap())
            .collect();
        assert_eq!(deudas, [en_medio, 0], "{n}");
    }
    // De cada una: el fiado, el pago, el redondeo y sus tres devoluciones, cada una una vez.
    assert_eq!(prueba.libro_de_cuentas().await.len(), 12);
}
