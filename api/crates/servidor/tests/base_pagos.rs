//! Pagar lo que se debe y anular un pago, con la base en marcha (spec 011: CA-2 a CA-8, CA-10, CA-12 y
//! CA-14; `contrato/valores.md`). Anular un fiado está en `base_anular_fiado.rs`; lo que nadie debe
//! notar, los tiempos y migrar, en `base_pagos_reglas.rs`, y lo que no llega a la base, en `pagos.rs`.
//! Los montos esperados están sacados a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;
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
const MINUTO: i64 = 60_000;
const DIA: i64 = 86_400_000;
const CARMEN: u32 = 1;
const LUCIA: u32 = 2;
/// Lo que debe Carmen en CA-12: 5.57 + 3.00 + 0.04 − 8.57 + 0.07 + 8.57.
const DEBE: i64 = 868;

/// Una bodega de hace 90 días con Carmen y Lucía, que no deben nada. Queda en la versión 2.
async fn con_clientes(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    prueba
        .sql("UPDATE bodegas SET creada_en = now() - interval '90 days'")
        .await;
    prueba
        .cliente(BODEGA, CARMEN, "Sra. Carmen", Some("987654321"))
        .await;
    prueba.cliente(BODEGA, LUCIA, "Lucía del 302", None).await;
    (app, token)
}

async fn un_vendedor(prueba: &Prueba) -> String {
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await
}

fn carmen() -> Value {
    sin_deuda(CARMEN, "Sra. Carmen", Some("987654321"), 1)
}

/// `total` sin producto, fiado a ese cliente.
fn anotado_a(n: u32, total: i64) -> Value {
    venta(&[otro_monto(total)], fiado(n), total)
}

/// Un pago que vale, como sale en una respuesta.
fn el_pago(p: u32, hora: &Value, monto: i64, medio: &str, redondeo: i64) -> Value {
    json!({
        "id": pago_id(p), "tipo": "pago", "hora": hora, "cambio": -monto, "venta_id": null,
        "medio": medio, "redondeo": redondeo, "anulado": null,
    })
}

/// El cliente `n` como sale en la lista de ahora.
async fn ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar_clientes(app, token, 0).await.json(200);
    let clientes = lista["clientes"].as_array().unwrap();
    let suyo = clientes.iter().find(|c| c["id"] == cliente_id(n));
    suyo.unwrap().clone()
}

async fn deuda(app: &Router, token: &str, n: u32) -> i64 {
    ahora(app, token, n).await["deuda"].as_i64().unwrap()
}

// --- CA-2 ---

/// CO-06: fía 22.50, paga 10.00 en efectivo y fía 17.00. Con todo lo que contesta y lo que se guarda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_06_carmen_paga_una_parte(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let fiada = vender(&app, &token, 1, anotado_a(CARMEN, 2_250)).await;
    assert_eq!(fiada.json(201)["cliente"]["deuda"], 2_250);

    let antes = reloj();
    let pagado = pagar(&app, &token, CARMEN, 1, 1_000, "efectivo").await;
    let despues = reloj();
    let pagado = pagado.json(201);
    // La hora la pone el servidor.
    let hora = pagado["pago"]["hora"].clone();
    assert!(
        (antes..=despues).contains(&hora.as_i64().unwrap()),
        "{hora}"
    );
    let queda = debe(&carmen(), 1_250, &hora, 4);
    let pago = el_pago(1, &hora, 1_000, "efectivo", 0);
    assert_eq!(pagado, json!({ "pago": pago, "cliente": queda }));
    assert_eq!(ahora(&app, &token, CARMEN).await, queda);

    let segunda = con(anotado_a(CARMEN, 1_700), "hora", reloj());
    let segunda = vender(&app, &token, 2, segunda).await.json(201);
    assert_eq!(segunda["cliente"]["deuda"], 2_950);
    assert_eq!(
        prueba.libro_de_cuentas().await,
        [
            format!("01|fiado|01|2250|-|3|{CELULAR}|-"),
            format!("01|pago|-|-1000|efectivo|4|{CELULAR}|1"),
            format!("01|fiado|02|1700|-|5|{CELULAR}|-"),
        ]
    );
    // En su cuenta, en orden, y a Lucía no se le movió nada. Un pago no va a la bitácora.
    let cuenta = ver_cuenta(&app, &token, CARMEN, None).await.json(200);
    let movimientos = cuenta["movimientos"].as_array().unwrap();
    assert_eq!(movimientos.len(), 3);
    assert_eq!(movimientos[0]["venta_id"], venta_id(2));
    assert_eq!(movimientos[1], pago);
    assert_eq!(movimientos[2]["venta_id"], venta_id(1));
    assert_eq!(suma_de_la_cuenta(movimientos), 2_950);
    assert_eq!(prueba.deudas().await, ["01|2950|5|1", "02|0|2|1"]);
    assert_eq!(prueba.anotado(0).await, NADA);
}

// --- CA-3 ---

enum Sale {
    /// Lo que queda debiendo y el redondeo.
    Entra(i64, i64),
    /// 422.
    NoSirve,
    /// 409.
    DebeMenos,
}

/// La tabla «Pagar», fila por fila y por la ruta. Cada fila, con su cliente.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_la_tabla_de_pagar(_: PgPoolOptions, conexion: PgConnectOptions) {
    use Sale::{DebeMenos, Entra, NoSirve};
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let tabla = [
        (2_250, 1_000, "efectivo", Entra(1_250, 0)),
        (857, 850, "efectivo", Entra(0, 7)),
        (857, 850, "yape_plin", Entra(7, 0)),
        (857, 850, "tarjeta", Entra(7, 0)),
        (857, 857, "yape_plin", Entra(0, 0)),
        (857, 857, "tarjeta", Entra(0, 0)),
        (857, 840, "efectivo", Entra(17, 0)),
        (857, 857, "efectivo", NoSirve),
        (857, 860, "efectivo", DebeMenos),
        (7, 10, "efectivo", DebeMenos),
        // Fuera de la tabla: los bordes del redondeo, y lo más que se fía en una línea.
        (859, 850, "efectivo", Entra(0, 9)),
        (851, 850, "efectivo", Entra(0, 1)),
        (860, 850, "efectivo", Entra(10, 0)),
        (850, 850, "efectivo", Entra(0, 0)),
        (857, 858, "yape_plin", DebeMenos),
        (7, 7, "yape_plin", Entra(0, 0)),
        (9_999_999, 9_999_990, "efectivo", Entra(0, 9)),
        // No hay de más que no quepa: solo es más de lo que debe.
        (857, i64::MAX, "tarjeta", DebeMenos),
    ];
    let hora = reloj() - DIA;
    for (n, (debe, monto, medio, sale)) in (10..).zip(tabla) {
        let fila = format!("debe {debe} y paga {monto} con {medio}");
        prueba.cliente(BODEGA, n, "Ana", None).await;
        prueba.fiado(BODEGA, n, n, debe, hora).await;
        let estaba = ahora(&app, &token, n).await;
        let foto = prueba.foto(None).await;
        let libro = prueba.libro_de_cuentas().await.len();
        let respuesta = pagar(&app, &token, n, n, monto, medio).await;
        let (queda, redondeo) = match sale {
            Entra(queda, redondeo) => (queda, redondeo),
            NoSirve => {
                assert_eq!(respuesta.par(), PAGO_INVALIDO, "{fila}");
                assert_eq!(prueba.foto(None).await, foto, "{fila}");
                continue;
            }
            DebeMenos => {
                choque_de_cliente(&respuesta, PAGO_MAYOR_QUE_LA_DEUDA, &estaba);
                assert_eq!(prueba.foto(None).await, foto, "{fila}");
                continue;
            }
        };
        let pagado = respuesta.json(201);
        let hora = &pagado["pago"]["hora"];
        let pago = el_pago(n, hora, monto, medio, redondeo);
        assert_eq!(pagado["pago"], pago, "{fila}");
        let version = estaba["version"].as_i64().unwrap() + 1;
        let cliente = comun::debe(&estaba, queda, hora, version);
        assert_eq!(pagado["cliente"], cliente, "{fila}");
        // Una fila, y otra solo si se perdona algo, de la misma versión, persona y celular.
        let mut esperadas = vec![format!("{n}|pago|-|-{monto}|{medio}|{version}|{CELULAR}|1")];
        if redondeo > 0 {
            esperadas.push(format!(
                "{n}|redondeo de {n}|-|-{redondeo}|-|{version}|{CELULAR}|1"
            ));
        }
        let nuevas = prueba.libro_de_cuentas().await.split_off(libro);
        assert_eq!(nuevas, esperadas, "{fila}");
        let cuenta = ver_cuenta(&app, &token, n, None).await.json(200);
        let movimientos = cuenta["movimientos"].as_array().unwrap();
        assert_eq!(movimientos.len(), 2, "el redondeo no sale suelto: {fila}");
        assert_eq!(movimientos[0], pago, "{fila}");
        assert_eq!(suma_de_la_cuenta(movimientos), queda, "{fila}");
    }
}

/// A quien no debe nada, o tiene a favor, no se le cobra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_a_quien_no_debe_no_se_le_cobra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, LUCIA, 1, 1_700, hora).await;
    let pago = (1_000, 0);
    prueba
        .pago(BODEGA, LUCIA, 1, pago, "efectivo", hora + 1)
        .await;
    prueba.anulado(BODEGA, &movimiento_id(1), None).await;
    assert_eq!(deuda(&app, &token, LUCIA).await, -1_000);
    let foto = prueba.foto(None).await;
    for n in [CARMEN, LUCIA] {
        let esta = ahora(&app, &token, n).await;
        for (monto, medio) in [(10, "efectivo"), (1, "yape_plin"), (1_000, "tarjeta")] {
            let respuesta = pagar(&app, &token, n, 5, monto, medio).await;
            choque_de_cliente(&respuesta, PAGO_MAYOR_QUE_LA_DEUDA, &esta);
        }
    }
    assert_eq!(prueba.foto(None).await, foto);
}

// --- CA-4 ---

/// Repetirlo da 200 desde cualquier celular y no resta otra vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_repetir_un_pago_no_resta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    let pagado = pagar(&app, &vendedor, CARMEN, 1, 850, "efectivo").await;
    let pagado = pagado.json(201);
    assert_eq!(pagado["pago"]["redondeo"], 7);
    let foto = prueba.foto(None).await;
    for token in [&vendedor, &dueno, &vendedor] {
        // Ya no debe nada, y aun así es el mismo pago: no es «debe menos que eso».
        let repetido = pagar(&app, token, CARMEN, 1, 850, "efectivo").await;
        assert_eq!(repetido.json(200), pagado);
        assert_eq!(prueba.foto(None).await, foto);
    }
    // Después de otras cosas, el pago es el mismo y el cliente va como está ahora.
    vender(&app, &dueno, 2, anotado_a(CARMEN, 400))
        .await
        .json(201);
    let repetido = pagar(&app, &dueno, CARMEN, 1, 850, "efectivo").await;
    let repetido = repetido.json(200);
    assert_eq!(repetido["pago"], pagado["pago"]);
    assert_eq!(repetido["cliente"], ahora(&app, &dueno, CARMEN).await);
    assert_eq!(repetido["cliente"]["deuda"], 400);
    assert_eq!(
        prueba.libro_de_cuentas().await[1..3],
        [
            format!("01|pago|-|-850|efectivo|4|{VENDEDOR}|2"),
            format!("01|redondeo de 01|-|-7|-|4|{VENDEDOR}|2"),
        ]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_veinte_a_la_vez_son_un_pago(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    // Le sobra deuda para pagarlo veinte veces.
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 100_000, hora).await;
    let envio = (
        token.as_str(),
        ruta_pago(CARMEN, 1),
        datos_de_pago(1_000, "efectivo"),
    );
    let respuestas = poner_a_la_vez(&prueba, &app, vec![envio; 20]).await;
    let mut esperados = [200; 20];
    esperados[19] = 201;
    assert_eq!(estados(&respuestas), esperados);
    for respuesta in &respuestas {
        assert_eq!(respuesta.texto, respuestas[0].texto);
    }
    assert_eq!(prueba.deudas().await[0], "01|99000|4|1");
    assert_eq!(prueba.libro_de_cuentas().await.len(), 2);
}

/// El mismo identificador con otro monto, medio o cliente, o el de algo que no es un pago: 409 con el
/// cliente de la ruta como está, y ninguna deuda cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_con_otros_datos_da_409(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 2_250, hora).await;
    prueba.fiado(BODEGA, LUCIA, 2, 857, hora).await;
    pagar(&app, &token, CARMEN, 1, 1_000, "efectivo")
        .await
        .json(201);
    // El de Lucía deja un redondeo, y el tercero queda anulado: sus identificadores tampoco sirven.
    pagar(&app, &token, LUCIA, 2, 850, "efectivo")
        .await
        .json(201);
    pagar(&app, &token, CARMEN, 3, 50, "tarjeta")
        .await
        .json(201);
    prueba.anulado(BODEGA, &pago_id(3), None).await;
    let de = async |tipo: &str| {
        let suyo = format!("SELECT id::text FROM movimientos_cuenta WHERE tipo = '{tipo}'");
        prueba.filas(&suyo).await.remove(0)
    };
    let (redondeo, anulacion) = (de("redondeo").await, de("anulacion").await);
    let clientes = [
        ahora(&app, &token, CARMEN).await,
        ahora(&app, &token, LUCIA).await,
    ];
    assert_eq!(
        (&clientes[0]["deuda"], &clientes[1]["deuda"]),
        (&json!(1_250), &json!(0))
    );
    let foto = prueba.foto(None).await;
    for (n, id, monto, medio) in [
        (CARMEN, pago_id(1), 1_010, "efectivo"),
        (CARMEN, pago_id(1), 10, "efectivo"),
        (CARMEN, pago_id(1), 1_000, "yape_plin"),
        (CARMEN, pago_id(1), 1_000, "tarjeta"),
        // A nombre de otro, también con lo mismo. Y va antes que «debe menos que eso».
        (LUCIA, pago_id(1), 1_000, "efectivo"),
        (CARMEN, pago_id(2), 850, "efectivo"),
        (CARMEN, pago_id(1), 900_000, "efectivo"),
        (CARMEN, pago_id(3), 60, "tarjeta"),
        (CARMEN, movimiento_id(1), 1_000, "efectivo"),
        (LUCIA, movimiento_id(1), 1_000, "efectivo"),
        (LUCIA, redondeo, 7, "yape_plin"),
        (CARMEN, anulacion, 50, "tarjeta"),
    ] {
        let ruta = format!("{}/pagos/{id}", ruta_cliente(n));
        let respuesta = poner(&app, &token, &ruta, datos_de_pago(monto, medio)).await;
        choque_de_cliente(&respuesta, PAGO_YA_GUARDADO, &clientes[n as usize - 1]);
        assert_eq!(prueba.foto(None).await, foto, "{ruta} {monto} {medio}");
    }
    // Lo que no sirve y quien no está van antes.
    let respuesta = pagar(&app, &token, CARMEN, 1, 1_001, "efectivo").await;
    assert_eq!(respuesta.par(), PAGO_INVALIDO);
    let respuesta = pagar(&app, &token, 9, 1, 1_000, "efectivo").await;
    assert_eq!(respuesta.par(), CLIENTE_NO_EXISTE);
    assert_eq!(prueba.foto(None).await, foto);
}

/// La señal se corta en un momento distinto cada vez, y el celular repite: un pago entero, con su
/// redondeo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cortado_y_repetido_queda_uno_entero(_: PgPoolOptions, conexion: PgConnectOptions) {
    const CUANTOS: u32 = 30;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    let mut ya_estaban = 0;
    for p in 1..=CUANTOS {
        prueba.fiado(BODEGA, CARMEN, p, 857, hora).await;
        let cortado = tokio::spawn({
            let (app, token) = (app.clone(), token.clone());
            async move { pagar(&app, &token, CARMEN, p, 850, "efectivo").await }
        });
        tokio::time::sleep(Duration::from_micros(u64::from(p) * 400)).await;
        cortado.abort();
        let respuesta = pagar(&app, &token, CARMEN, p, 850, "efectivo").await;
        assert!(
            matches!(respuesta.estado, 200 | 201),
            "{p}: {}",
            respuesta.texto
        );
        ya_estaban += u32::from(respuesta.estado == 200);
        let pagado = respuesta.json(respuesta.estado);
        assert_eq!(pagado["pago"]["redondeo"], 7, "{p}");
        assert_eq!(pagado["cliente"]["deuda"], 0, "{p}");
    }
    assert!(ya_estaban < CUANTOS, "ningún corte llegó a tiempo");
    // De cada vuelta, el fiado, el pago y su redondeo.
    assert_eq!(prueba.libro_de_cuentas().await.len(), 90);
}

/// Si falla cualquiera de sus partes no queda ninguna, y el identificador sigue libre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_entero_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    let foto = prueba.foto(None).await;
    let paga = async || pagar(&app, &token, CARMEN, 1, 850, "efectivo").await;
    romper(&prueba, "movimientos_cuenta").await;
    assert_eq!(paga().await.par(), NO_DISPONIBLE);
    reparar(&prueba, "movimientos_cuenta").await;
    romper_cambios(&prueba, "clientes").await;
    assert_eq!(paga().await.par(), NO_DISPONIBLE);
    reparar(&prueba, "clientes").await;
    // Entra el pago y no su redondeo.
    prueba
        .sql("ALTER TABLE movimientos_cuenta ADD CONSTRAINT nada CHECK (tipo <> 'redondeo')")
        .await;
    assert_eq!(paga().await.par(), NO_DISPONIBLE);
    prueba
        .sql("ALTER TABLE movimientos_cuenta DROP CONSTRAINT nada")
        .await;
    assert_eq!(prueba.foto(None).await, foto);
    // Pagar no escribe en la bitácora: que esté llena no lo frena.
    romper(&prueba, "bitacora").await;
    assert_eq!(paga().await.json(201)["cliente"]["deuda"], 0);
}

// --- CA-5 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_dos_pagos_a_la_vez_contra_la_misma_deuda(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 2_000, hora).await;
    let quince = || datos_de_pago(1_500, "efectivo");
    let envios = vec![
        (dueno.as_str(), ruta_pago(CARMEN, 1), quince()),
        (vendedor.as_str(), ruta_pago(CARMEN, 2), quince()),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [201, 409]);
    let perdio = usize::from(respuestas[1].estado == 409);
    let queda = ahora(&app, &dueno, CARMEN).await;
    assert_eq!(queda["deuda"], 500);
    choque_de_cliente(&respuestas[perdio], PAGO_MAYOR_QUE_LA_DEUDA, &queda);
    assert_eq!(respuestas[1 - perdio].json(201)["cliente"], queda);
    assert_eq!(prueba.libro_de_cuentas().await.len(), 2);
}

/// Cuarenta de S/ 1.00 desde dos celulares contra S/ 30.00.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cuarenta_soles_contra_treinta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 3_000, hora).await;
    let envios = (1..=40)
        .map(|p| {
            let token = if p % 2 == 0 { &dueno } else { &vendedor };
            let sol = datos_de_pago(100, "efectivo");
            (token.as_str(), ruta_pago(CARMEN, p), sol)
        })
        .collect();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let mut esperados = vec![201; 30];
    esperados.extend([409; 10]);
    assert_eq!(estados(&respuestas), esperados);
    // Cada uno dice la deuda del instante en que entró.
    let mut quedaron: Vec<i64> = respuestas
        .iter()
        .filter(|r| r.estado == 201)
        .map(|r| r.json(201)["cliente"]["deuda"].as_i64().unwrap())
        .collect();
    quedaron.sort_unstable();
    assert_eq!(quedaron, (0..30).map(|n| n * 100).collect::<Vec<_>>());
    assert_eq!(prueba.deudas().await[0], "01|0|33|1");
    assert_eq!(prueba.libro_de_cuentas().await.len(), 31);
}

// --- CA-6 ---

/// Un pago de todo y un fiado a la vez, en los dos órdenes: entran los dos. El que llega cuando ya
/// deben más no era «todo», y no se redondea.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_pago_mientras_le_fian(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    let hora = reloj() - DIA;
    for (n, primero_paga, queda, redondeo) in [(CARMEN, true, 1_700, 7), (LUCIA, false, 1_707, 0)] {
        prueba.fiado(BODEGA, n, n, 857, hora).await;
        let paga = (
            dueno.as_str(),
            ruta_pago(n, n),
            datos_de_pago(850, "efectivo"),
        );
        let fia = (vendedor.as_str(), ruta_venta(n + 10), anotado_a(n, 1_700));
        let envios = if primero_paga {
            [paga, fia]
        } else {
            [fia, paga]
        };
        let mut respuestas = poner_en_orden(&prueba, &app, envios).await;
        assert_eq!(estados(&respuestas), [201, 201]);
        let pago = respuestas.remove(usize::from(!primero_paga)).json(201);
        assert_eq!(pago["pago"]["redondeo"], redondeo, "{n}");
        assert_eq!(
            pago["cliente"]["deuda"],
            if primero_paga { 0 } else { queda }
        );
        assert_eq!(deuda(&app, &dueno, n).await, queda, "{n}");
    }
}

/// Veinte fiados y veinte pagos revueltos: entran todos y la deuda es la suma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_veinte_fiados_y_veinte_pagos_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 90, 5_003, hora).await;
    let envios = (1..=40)
        .map(|k| {
            if k % 2 == 0 {
                let paga = datos_de_pago(200, "efectivo");
                (dueno.as_str(), ruta_pago(CARMEN, k), paga)
            } else {
                (vendedor.as_str(), ruta_venta(k), anotado_a(CARMEN, 101))
            }
        })
        .collect();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [201; 40]);
    // 50.03 + 20 × 1.01 − 20 × 2.00.
    assert_eq!(prueba.deudas().await[0], "01|3023|43|1");
    assert_eq!(prueba.libro_de_cuentas().await.len(), 41);
}

// --- CA-7 ---

/// Un cliente y un pago ajenos, o que no existen: 404, iguales letra por letra. Lo que no sirve va antes,
/// y nada se guarda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_ajeno_y_lo_que_no_sirve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let hora = reloj() - DIA;
    prueba.cliente(OTRA_BODEGA, 5, "Doña Rosa", None).await;
    prueba.fiado(OTRA_BODEGA, 5, 50, 700, hora).await;
    prueba
        .pago(OTRA_BODEGA, 5, 50, (100, 0), "efectivo", hora + 1)
        .await;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    prueba.fiado(BODEGA, LUCIA, 2, 857, hora).await;
    prueba
        .pago(BODEGA, LUCIA, 2, (850, 7), "efectivo", hora + 1)
        .await;
    prueba.anulado(BODEGA, &movimiento_id(2), Some(2)).await;
    let foto = prueba.foto(None).await;
    for (monto, medio) in [
        (0, "efectivo"),
        (0, "yape_plin"),
        (-10, "efectivo"),
        (-10, "tarjeta"),
        (-1, "yape_plin"),
        (857, "efectivo"),
        (1, "efectivo"),
        (1_009, "efectivo"),
        (i64::MIN, "yape_plin"),
        (i64::MAX, "efectivo"),
    ] {
        // También a quien no está: el 422 va antes que buscarlo.
        for n in [CARMEN, 5, 9] {
            let respuesta = pagar(&app, &token, n, 7, monto, medio).await;
            assert_eq!(respuesta.par(), PAGO_INVALIDO, "{n} {monto} {medio}");
        }
    }
    for (n, p) in [(5, 7), (9, 7), (5, 50), (9, 50), (9, 2)] {
        let respuesta = pagar(&app, &token, n, p, 100, "efectivo").await;
        assert_eq!(respuesta.par(), CLIENTE_NO_EXISTE, "{n} {p}");
    }
    // Con sesión, el 400 también va antes que el 404.
    let mal = con(datos_de_pago(100, "efectivo"), "medio", "fiado");
    let respuesta = poner(&app, &token, &ruta_pago(9, 7), mal).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);

    // Anular: uno ajeno, uno que no hay, un fiado, un redondeo, una anulación, una venta y un cliente.
    let mut no_son = prueba
        .filas("SELECT id::text FROM movimientos_cuenta WHERE tipo IN ('redondeo', 'anulacion')")
        .await;
    assert_eq!(no_son.len(), 3);
    no_son.extend([
        pago_id(50),
        pago_id(9),
        movimiento_id(1),
        movimiento_id(50),
        venta_id(1),
        cliente_id(CARMEN),
    ]);
    for id in no_son {
        let ruta = format!("/v1/dueno/pagos/{id}/anulacion");
        let respuesta = poner(&app, &token, &ruta, json!({})).await;
        assert_eq!(respuesta.par(), PAGO_NO_EXISTE, "{ruta}");
        // Al vendedor no se le dice ni eso.
        let respuesta = poner(&app, &vendedor, &ruta, json!({})).await;
        assert_eq!(respuesta.par(), SOLO_DUENO, "{ruta}");
    }
    assert_eq!(prueba.foto(None).await, foto);
}

// --- CA-8 ---

/// El dueño anula el pago de un vendedor: la deuda vuelve con su redondeo, el pago sigue en la cuenta con
/// cuándo, y repetirlo desde cualquier celular suyo no hace nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_anular_un_pago_devuelve_la_deuda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    let en_otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 3).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    let pagado = pagar(&app, &vendedor, CARMEN, 1, 850, "efectivo").await;
    let pagado = pagado.json(201);
    let quieto = prueba.libro_de_cuentas().await;

    let antes = reloj();
    let anulado = anular_pago(&app, &dueno, 1).await;
    let despues = reloj();
    let anulado = anulado.json(201);
    let cuando = anulado["pago"]["anulado"].as_i64().unwrap();
    assert!((antes..=despues).contains(&cuando), "{cuando}");
    // Lo que entregó no cambia, y el redondeo ya no vale. Su última vez sigue siendo la del pago.
    let hora = &pagado["pago"]["hora"];
    let pago = con(el_pago(1, hora, 850, "efectivo", 0), "anulado", cuando);
    let cliente = debe(&carmen(), 857, hora, 5);
    assert_eq!(anulado, json!({ "pago": pago, "cliente": cliente }));
    let mut libro = prueba.libro_de_cuentas().await;
    assert_eq!(
        libro.split_off(3),
        [
            format!("01|anulacion de pago -850|-|850|-|5|{CELULAR}|1"),
            format!("01|anulacion de redondeo -7|-|7|-|5|{CELULAR}|1"),
        ]
    );
    assert_eq!(libro, quieto, "lo de antes no se toca");
    let cuenta = ver_cuenta(&app, &vendedor, CARMEN, None).await.json(200);
    let movimientos = cuenta["movimientos"].as_array().unwrap();
    assert_eq!(movimientos.len(), 2);
    assert_eq!(movimientos[0], pago);
    assert_eq!(cuenta["cliente"], cliente);
    // Y no va a la bitácora: quién y desde dónde lo dice la fila.
    assert_eq!(prueba.anotado(0).await, NADA);

    let foto = prueba.foto(None).await;
    for token in [&dueno, &en_otro] {
        let repetido = anular_pago(&app, token, 1).await;
        assert_eq!(repetido.json(200), anulado);
        assert_eq!(prueba.foto(None).await, foto);
    }
    // Lo paga de nuevo con otro identificador; repetir la anulación del primero no toca el segundo.
    pagar(&app, &vendedor, CARMEN, 2, 850, "efectivo")
        .await
        .json(201);
    let repetido = anular_pago(&app, &dueno, 1).await.json(200);
    assert_eq!(repetido["pago"], pago);
    assert_eq!(repetido["cliente"]["deuda"], 0);
}

/// El celular que no se enteró envía otra vez un pago ya anulado: 200, dice que está anulado, y la deuda
/// no baja. Con otros datos, 409.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_repetir_un_pago_ya_anulado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    pagar(&app, &token, CARMEN, 1, 850, "efectivo")
        .await
        .json(201);
    let anulado = anular_pago(&app, &token, 1).await.json(201);
    let foto = prueba.foto(None).await;
    for _ in 0..2 {
        let repetido = pagar(&app, &token, CARMEN, 1, 850, "efectivo").await;
        assert_eq!(repetido.json(200), anulado);
    }
    let otro = pagar(&app, &token, CARMEN, 1, 840, "efectivo").await;
    choque_de_cliente(&otro, PAGO_YA_GUARDADO, &anulado["cliente"]);
    assert_eq!(prueba.foto(None).await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_veinte_anulaciones_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let en_otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 3).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    prueba
        .pago(BODEGA, CARMEN, 1, (850, 7), "efectivo", hora + 1)
        .await;
    let envios = (0..20)
        .map(|n| {
            let token = if n % 2 == 0 { &dueno } else { &en_otro };
            (token.as_str(), ruta_anular_pago(1), json!({}))
        })
        .collect();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let mut esperados = [200; 20];
    esperados[19] = 201;
    assert_eq!(estados(&respuestas), esperados);
    for respuesta in &respuestas {
        assert_eq!(respuesta.texto, respuestas[0].texto);
    }
    assert_eq!(prueba.deudas().await[0], "01|857|5|1");
    assert_eq!(prueba.libro_de_cuentas().await.len(), 5);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_un_vendedor_no_anula_un_pago(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_clientes(&prueba).await;
    let vendedor = un_vendedor(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 1_700, hora).await;
    // Ni el suyo ni el del dueño; y uno que no existe contesta igual.
    pagar(&app, &vendedor, CARMEN, 1, 100, "efectivo")
        .await
        .json(201);
    pagar(&app, &dueno, CARMEN, 2, 100, "efectivo")
        .await
        .json(201);
    let foto = prueba.foto(None).await;
    for p in [1, 2, 9] {
        let respuesta = anular_pago(&app, &vendedor, p).await;
        assert_eq!(respuesta.par(), SOLO_DUENO, "{p}");
    }
    // Tampoco por la ruta de anular ventas.
    let ruta = format!("/v1/ventas/{}/anulacion", pago_id(1));
    let respuesta = poner(&app, &vendedor, &ruta, json!({ "hora": reloj() })).await;
    assert_eq!(respuesta.par(), VENTA_NO_EXISTE);
    // El 400 va antes que el 403.
    let respuesta = poner(&app, &vendedor, &ruta_anular_pago(1), json!({ "a": 1 })).await;
    assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    assert_eq!(prueba.foto(None).await, foto);
    // Uno ya anulado, igual.
    anular_pago(&app, &dueno, 1).await.json(201);
    let respuesta = anular_pago(&app, &vendedor, 1).await;
    assert_eq!(respuesta.par(), SOLO_DUENO);
}

/// Si falla cualquiera de sus partes, el pago sigue valiendo entero.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_entera_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    prueba
        .pago(BODEGA, CARMEN, 1, (850, 7), "efectivo", hora + 1)
        .await;
    let foto = prueba.foto(None).await;
    romper(&prueba, "movimientos_cuenta").await;
    assert_eq!(anular_pago(&app, &token, 1).await.par(), NO_DISPONIBLE);
    reparar(&prueba, "movimientos_cuenta").await;
    romper_cambios(&prueba, "clientes").await;
    assert_eq!(anular_pago(&app, &token, 1).await.par(), NO_DISPONIBLE);
    reparar(&prueba, "clientes").await;
    // Vuelve el pago y no su redondeo.
    prueba
        .sql(
            "ALTER TABLE movimientos_cuenta ADD CONSTRAINT nada
                 CHECK (tipo <> 'anulacion' OR cambio <> 7)",
        )
        .await;
    assert_eq!(anular_pago(&app, &token, 1).await.par(), NO_DISPONIBLE);
    prueba
        .sql("ALTER TABLE movimientos_cuenta DROP CONSTRAINT nada")
        .await;
    assert_eq!(prueba.foto(None).await, foto);
    let anulado = anular_pago(&app, &token, 1).await.json(201);
    assert_eq!(anulado["cliente"]["deuda"], 857);
}

// --- CA-10 ---

/// Lo que se hace en una cuenta, por la ruta. Cada fiado y cada pago, por su número.
#[derive(Clone, Copy, Debug)]
enum Paso {
    Fia(u32, i64),
    /// Uno que se llevó hace dos días y llega ahora.
    FiaDeAntes(u32, i64),
    Paga(u32, i64, &'static str),
    AnulaFiado(u32),
    AnulaPago(u32),
}

/// La tabla «Qué redondeo se quita», fila por fila: qué pasó, y cuánto debe después de cada paso. Lo que
/// sigue a la tabla son los bordes de su regla.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_que_redondeo_se_quita(_: PgPoolOptions, conexion: PgConnectOptions) {
    use Paso::{AnulaFiado, AnulaPago, Fia, FiaDeAntes, Paga};
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let de_dos = [
        (Fia(1, 500), 500),
        (Fia(2, 357), 857),
        (Paga(1, 850, "efectivo"), 0),
    ];
    let de_uno = [(Fia(1, 857), 857), (Paga(1, 850, "efectivo"), 0)];
    let con_yape = [
        (Fia(1, 857), 857),
        (Paga(1, 500, "yape_plin"), 357),
        (Paga(2, 350, "efectivo"), 0),
    ];
    // Paga 20.00, y después 8.57 y 5.03 con sus redondeos; se anula todo menos el primer fiado.
    let dos_redondeos = [
        (Fia(1, 2_000), 2_000),
        (Paga(1, 2_000, "yape_plin"), 0),
        (Fia(2, 857), 857),
        (Paga(2, 850, "efectivo"), 0),
        (Fia(3, 503), 503),
        (Paga(3, 500, "efectivo"), 0),
        (AnulaPago(1), 2_000),
        (AnulaFiado(2), 1_143),
        (AnulaFiado(3), 640),
    ];
    let y = |pasos: &[(Paso, i64)], mas: &[(Paso, i64)]| [pasos, mas].concat();
    let tabla: Vec<Vec<(Paso, i64)>> = vec![
        y(&de_uno, &[(AnulaFiado(1), -850)]),
        y(&de_uno, &[(AnulaPago(1), 857)]),
        y(&de_dos, &[(AnulaFiado(1), -493)]),
        y(&de_dos, &[(AnulaFiado(1), -493), (AnulaFiado(2), -850)]),
        y(&de_uno, &[(Fia(2, 1_000), 1_000), (AnulaFiado(1), 150)]),
        vec![
            (Fia(1, 857), 857),
            (Paga(1, 857, "yape_plin"), 0),
            (Fia(2, 503), 503),
            (Paga(2, 500, "efectivo"), 0),
            (AnulaFiado(1), -857),
        ],
        y(&con_yape, &[(AnulaPago(1), 507)]),
        // Lo perdonado nunca pasa de lo fiado: al final, 5.00 y no 5.03.
        y(
            &de_uno,
            &[
                (Fia(2, 503), 503),
                (Paga(2, 500, "efectivo"), 0),
                (AnulaPago(1), 857),
                (AnulaFiado(2), 354),
                (AnulaFiado(1), -500),
            ],
        ),
        vec![
            (Fia(1, 1_700), 1_700),
            (Paga(1, 1_000, "efectivo"), 700),
            (AnulaFiado(1), -1_000),
            (Fia(2, 1_200), 200),
        ],
        // Los dos, en el otro orden: 3.57 y después 5.00.
        y(&de_dos, &[(AnulaFiado(2), -350), (AnulaFiado(1), -850)]),
        // El pago que lo dejó en cero ya se había anulado: no hay redondeo que quitar dos veces.
        y(&de_uno, &[(AnulaPago(1), 857), (AnulaFiado(1), 0)]),
        y(&de_uno, &[(AnulaFiado(1), -850), (AnulaPago(1), 0)]),
        // El que dejó en cero no redondeó: el del segundo pago sigue perdonado.
        vec![
            (Fia(1, 500), 500),
            (Paga(1, 500, "efectivo"), 0),
            (Fia(2, 857), 857),
            (Paga(2, 850, "efectivo"), 0),
            (AnulaFiado(1), -500),
            (AnulaFiado(2), -1_350),
        ],
        // El redondeo de antes de lo anulado no se toca.
        y(
            &de_uno,
            &[
                (Fia(2, 1_000), 1_000),
                (Paga(2, 1_000, "tarjeta"), 0),
                (AnulaFiado(2), -1_000),
            ],
        ),
        // Anular un pago quita el suyo. El del segundo no: la cuenta ya había quedado en cero antes.
        vec![
            (Fia(1, 857), 857),
            (Paga(1, 850, "efectivo"), 0),
            (Fia(2, 403), 403),
            (Paga(2, 400, "efectivo"), 0),
            (AnulaPago(1), 857),
            (AnulaPago(2), 1_260),
        ],
        // Manda el orden en que llegaron, no la hora: el atrasado entró después de ese pago.
        y(
            &de_uno,
            &[
                (FiaDeAntes(2, 300), 300),
                (AnulaFiado(2), 0),
                (AnulaFiado(1), -850),
            ],
        ),
        // Lo mismo con el atrasado todavía en pie, que por hora iría primero.
        y(&de_uno, &[(FiaDeAntes(2, 300), 300), (AnulaFiado(1), -550)]),
        // Dos redondeos sin ningún fiado que valga: se van los dos. Queda lo que pagó, 13.50.
        y(&dos_redondeos, &[(AnulaFiado(1), -1_350)]),
        // Con uno de 0.08 en pie se quita solo el último, 0.03: 0.07 ya no pasa de 0.08.
        y(&dos_redondeos, &[(Fia(4, 8), 648), (AnulaFiado(1), -1_349)]),
        // Con saldo a favor, un fiado más chico: la cuenta sigue bajo cero desde lo anulado.
        vec![
            (Fia(1, 1_000), 1_000),
            (Paga(1, 1_000, "efectivo"), 0),
            (AnulaFiado(1), -1_000),
            (Fia(2, 300), -700),
            (AnulaFiado(2), -1_000),
            (AnulaPago(1), 0),
        ],
    ];
    for (fila, pasos) in (0..).zip(&tabla) {
        // Diez números por cliente: los del 10 al 19 son del primero.
        let n = 10 + fila;
        prueba.cliente(BODEGA, n, "Ana", None).await;
        for (k, &(paso, queda)) in (0..).zip(pasos) {
            let ya = reloj() + k;
            let titulo = format!("fila {fila}, paso {k}: {paso:?} de {pasos:?}");
            let respuesta = match paso {
                Fia(v, total) | FiaDeAntes(v, total) => {
                    let atraso = i64::from(matches!(paso, FiaDeAntes(..))) * 2 * DIA;
                    let cuerpo = con(anotado_a(n, total), "hora", ya - atraso);
                    vender(&app, &token, n * 10 + v, con(cuerpo, "reloj", ya)).await
                }
                Paga(p, monto, medio) => pagar(&app, &token, n, n * 10 + p, monto, medio).await,
                AnulaFiado(v) => anular(&app, &token, n * 10 + v).await,
                AnulaPago(p) => anular_pago(&app, &token, n * 10 + p).await,
            };
            assert_eq!(respuesta.estado, 201, "{titulo}: {}", respuesta.texto);
            let cliente = &respuesta.json(201)["cliente"];
            assert_eq!(cliente["id"], cliente_id(n), "{titulo}");
            assert_eq!(cliente["deuda"], queda, "{titulo}");
        }
    }
    // El primero: su pago vale y ya no dice que se le perdonó nada.
    let cuenta = ver_cuenta(&app, &token, 10, None).await.json(200);
    let pago = cuenta["movimientos"].as_array().unwrap();
    let pago = pago.iter().find(|m| m["tipo"] == "pago").unwrap();
    assert_eq!(*pago, el_pago(101, &pago["hora"], 850, "efectivo", 0));
    // El de la sexta fila sí: se le perdonó en otro momento.
    let cuenta = ver_cuenta(&app, &token, 15, None).await.json(200);
    let segundo = cuenta["movimientos"].as_array().unwrap();
    let segundo = segundo.iter().find(|m| m["id"] == pago_id(152)).unwrap();
    assert_eq!(segundo["redondeo"], 3);
}

// --- CA-12 ---

/// 60 fiados y 60 pagos, con redondeos y anulados: 50, 50 y 20, cada uno una vez y en su lugar, y sumados
/// dan la deuda. Se siembran en la base: así cada uno tiene su hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_ciento_veinte_en_tres_paginas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_clientes(&prueba).await;
    let ayer = reloj() - DIA;
    // El fiado `k` va en el minuto 2k y su pago, uno después; del 34 al 36, los seis en el mismo
    // instante, que cae en el borde de la primera página.
    let hora = |minuto: i64| {
        ayer + MINUTO
            * if (68..=73).contains(&minuto) {
                68
            } else {
                minuto
            }
    };
    let mut esperados: Vec<(i64, String, Value)> = Vec::new();
    for k in 1..=60_u32 {
        let minuto = i64::from(k) * 2;
        // De cada cuatro, el último paga 3.00 con Yape y queda debiendo 5.57, que paga con el siguiente:
        // 14.14, en efectivo 14.10. Los demás deben 8.57 y dan 8.50.
        let (monto, redondeo, medio) = match k % 4 {
            0 => (300, 0, "yape_plin"),
            1 if k > 1 => (1_410, 4, "efectivo"),
            _ => (850, 7, "efectivo"),
        };
        prueba.fiado(BODEGA, CARMEN, k, 857, hora(minuto)).await;
        prueba
            .pago(
                BODEGA,
                CARMEN,
                k,
                (monto, redondeo),
                medio,
                hora(minuto + 1),
            )
            .await;
        esperados.push((
            hora(minuto),
            movimiento_id(k),
            json!(["fiado", 857, venta_id(k), null, 0, false]),
        ));
        esperados.push((
            hora(minuto + 1),
            pago_id(k),
            json!(["pago", -monto, null, medio, redondeo, false]),
        ));
    }
    // Quedaron 5.57. El pago 40, de Yape, se anula y con él el redondeo del 41, que dejó la cuenta en
    // cero: +3.00 y +0.04. El fiado 3, con el del pago 3: −8.57 y +0.07. El pago 2, con el suyo: +8.57.
    prueba.anulado(BODEGA, &pago_id(40), Some(41)).await;
    prueba.anulado(BODEGA, &movimiento_id(3), Some(3)).await;
    prueba.anulado(BODEGA, &pago_id(2), Some(2)).await;
    for (id, campo, valor) in [
        (pago_id(2), 5, json!(true)),
        (pago_id(2), 4, json!(0)),
        (movimiento_id(3), 5, json!(true)),
        (pago_id(3), 4, json!(0)),
        (pago_id(40), 5, json!(true)),
        (pago_id(41), 4, json!(0)),
    ] {
        esperados.iter_mut().find(|e| e.1 == id).unwrap().2[campo] = valor;
    }
    esperados.sort_by(|a, b| (b.0, &b.1).cmp(&(a.0, &a.1)));
    let esperados: Vec<Value> = esperados
        .into_iter()
        .map(|(hora, id, dice)| json!([hora, id, dice]))
        .collect();

    let dice = |m: &Value| {
        json!([
            m["hora"],
            m["id"],
            [
                m["tipo"],
                m["cambio"],
                m["venta_id"],
                m["medio"],
                m["redondeo"],
                m["anulado"].is_i64()
            ]
        ])
    };
    let mut vistos: Vec<Value> = Vec::new();
    let mut cuantos = Vec::new();
    let mut debe = DEBE;
    loop {
        let ultimo = vistos.last().map(|m| m["id"].as_str().unwrap());
        let pagina = ver_cuenta(&app, &token, CARMEN, ultimo).await.json(200);
        assert_eq!(pagina["cliente"]["deuda"], debe);
        let suyos = pagina["movimientos"].as_array().unwrap().clone();
        cuantos.push(suyos.len());
        vistos.extend(suyos);
        if pagina["hay_mas"] == false {
            break;
        }
        assert!(cuantos.len() < 9, "no termina");
        if cuantos.len() == 1 {
            // Entre una página y otra llega un pago: es más nuevo que todos y no corre a ninguno.
            let pagado = pagar(&app, &token, CARMEN, 900, 100, "efectivo").await;
            assert_eq!(pagado.estado, 201, "{}", pagado.texto);
            debe -= 100;
        }
    }
    assert_eq!(cuantos, [50, 50, 20]);
    assert_eq!(vistos.iter().map(dice).collect::<Vec<_>>(), esperados);
    assert_eq!(suma_de_la_cuenta(&vistos), DEBE);
    let ids: BTreeSet<&str> = vistos.iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), 120);

    // Un redondeo y una anulación no están en la cuenta: nada sigue a uno.
    let sueltos = "SELECT id::text FROM movimientos_cuenta WHERE tipo IN ('redondeo', 'anulacion')";
    let sueltos = prueba.filas(sueltos).await;
    // 45 pagos con redondeo, y seis devueltos.
    assert_eq!(sueltos.len(), 51);
    for suelto in sueltos {
        let respuesta = ver_cuenta(&app, &token, CARMEN, Some(&suelto)).await;
        assert_eq!(respuesta.par(), CLIENTE_NO_EXISTE, "{suelto}");
    }
}

// --- CA-14 ---

/// Los descuadres que traen los pagos y las anulaciones, sembrados uno por uno: cada uno hace fallar la
/// comprobación que corre al terminar cada prueba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_cada_descuadre_nuevo_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion.clone());
    let _ = con_clientes(&prueba).await;
    un_vendedor(&prueba).await;
    let hora = reloj() - DIA;
    // Carmen: fiado 8.57 y su pago con redondeo; fiado 17.00, anulado, y un pago de Yape de 5.00 a cuenta
    // de otro fiado de 6.00. Lucía: 20.00 y un pago de 3.00, anulado.
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    prueba
        .pago(BODEGA, CARMEN, 1, (850, 7), "efectivo", hora + 1)
        .await;
    prueba.fiado(BODEGA, CARMEN, 2, 1_700, hora + 2).await;
    prueba.anulado(BODEGA, &movimiento_id(2), None).await;
    prueba.fiado(BODEGA, CARMEN, 3, 600, hora + 3).await;
    prueba
        .pago(BODEGA, CARMEN, 3, (500, 0), "yape_plin", hora + 4)
        .await;
    prueba.fiado(BODEGA, LUCIA, 4, 2_000, hora + 5).await;
    prueba
        .pago(BODEGA, LUCIA, 4, (300, 0), "tarjeta", hora + 6)
        .await;
    prueba.anulado(BODEGA, &pago_id(4), None).await;
    assert_eq!(prueba.deudas().await, ["01|100|8|1", "02|2000|11|1"]);

    // Deja la deuda y la última vez como dice el libro: así solo falla lo que se cambió en él.
    let cuadrar = "UPDATE clientes c SET (deuda, ultima_vez) =
                       (SELECT coalesce(sum(cambio), 0), max(hora) FROM movimientos_cuenta m
                         WHERE m.cliente_id = c.id);";
    let cambia = |que: &str, cual: &str| {
        format!("UPDATE movimientos_cuenta SET {que} WHERE {cual}; {cuadrar}")
    };
    let devuelve = |id: String| format!("anula = '{id}'");
    let de_lucia = cliente_id(LUCIA);
    let el_vendedor = "usuario_id = (SELECT id FROM usuarios WHERE rol = 'vendedor')";
    let casos = [
        (
            cambia("cambio = 299", &devuelve(pago_id(4))),
            "cliente 02: su anulación de 299 no devuelve entero un pago de -300 por su monto",
        ),
        (
            cambia("hora = hora - interval '1 ms'", &devuelve(pago_id(4))),
            "cliente 02: su anulación de 300 no devuelve entero un pago de -300 por su hora",
        ),
        (
            cambia(
                &format!("cliente_id = '{}'", cliente_id(CARMEN)),
                &devuelve(pago_id(4)),
            ),
            "cliente 01: su anulación de 300 no devuelve entero un pago de -300 por su cliente",
        ),
        // Una anulación anulada.
        (
            format!(
                "INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, cambio, hora, version,
                                                 usuario_id, anula, dispositivo)
                 SELECT bodega_id, cliente_id, 'anulacion', -cambio, hora, 90, usuario_id, id,
                        dispositivo
                   FROM movimientos_cuenta WHERE {}; {cuadrar}",
                devuelve(pago_id(4))
            ),
            "cliente 02: su anulación de -300 no devuelve entero un anulacion de 300 por su tipo",
        ),
        (
            format!(
                "DELETE FROM movimientos_cuenta WHERE {}; {cuadrar}",
                devuelve(movimiento_id(2))
            ),
            "venta 02: está anulada y su fiado no está devuelto",
        ),
        (
            "DELETE FROM anulaciones".to_owned(),
            "venta 02: su fiado está devuelto y no está anulada",
        ),
        (
            cambia("version = version + 1", &devuelve(movimiento_id(2))),
            "venta 02: su fiado se devolvió en otra versión",
        ),
        (
            cambia(el_vendedor, &devuelve(movimiento_id(2))),
            "venta 02: su fiado lo devolvió otra persona",
        ),
        (
            cambia("medio = 'tarjeta'", &format!("id = '{}'", pago_id(1))),
            "cliente 01: su redondeo de -7 es de un pago con otro medio",
        ),
        (
            cambia("version = version + 90", "tipo = 'redondeo'"),
            "cliente 01: su redondeo de -7 es de un pago con otro versión",
        ),
        (
            cambia(&format!("cliente_id = '{de_lucia}'"), "tipo = 'redondeo'"),
            "cliente 02: su redondeo de -7 es de un pago con otro cliente",
        ),
        // El pago 1, anulado sin su redondeo.
        (
            format!(
                "INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, cambio, hora, version,
                                                 usuario_id, anula, dispositivo)
                 SELECT bodega_id, cliente_id, 'anulacion', 850, hora, 90, usuario_id, id, dispositivo
                   FROM movimientos_cuenta WHERE id = '{}'; {cuadrar}",
                pago_id(1)
            ),
            "pago 01: está anulado y su redondeo de -7 no",
        ),
        // Los fiados 1 y 3, anulados sin quitar el redondeo: tiene a favor 13.57 y pagó 13.50.
        (
            format!(
                "INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, cambio, hora, version,
                                                 usuario_id, anula, dispositivo)
                 SELECT bodega_id, cliente_id, 'anulacion', -cambio, hora, 90, usuario_id, id,
                        '{DISPOSITIVO}'
                   FROM movimientos_cuenta WHERE id IN ('{uno}', '{tres}');
                 INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                          version)
                 SELECT bodega_id, venta_id, usuario_id, '{DISPOSITIVO}', now(), 90
                   FROM movimientos_cuenta WHERE id IN ('{uno}', '{tres}'); {cuadrar}",
                uno = movimiento_id(1),
                tres = movimiento_id(3),
            ),
            "cliente 01: tiene a favor 1357 y pagó 1350",
        ),
        // La deuda y la última vez, como en la 010, ahora también con pagos.
        (
            "UPDATE clientes SET deuda = deuda - 7 WHERE deuda = 100".to_owned(),
            "cliente 01: debe 93 y su libro suma 100",
        ),
    ];
    for tabla in ["clientes", "movimientos_cuenta", "anulaciones"] {
        prueba
            .sql(&format!(
                "CREATE TABLE antes_{tabla} AS SELECT * FROM {tabla}"
            ))
            .await;
    }
    let regreso = "
        DELETE FROM anulaciones;
        INSERT INTO anulaciones SELECT * FROM antes_anulaciones;
        ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda;
        DELETE FROM movimientos_cuenta;
        INSERT INTO movimientos_cuenta SELECT * FROM antes_movimientos_cuenta;
        UPDATE clientes c SET (deuda, ultima_vez, version) = (a.deuda, a.ultima_vez, a.version)
          FROM antes_clientes a WHERE a.id = c.id;";
    // Apagado: encendido rechazaría varias de estas filas por sí solo.
    prueba
        .sql("ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda")
        .await;
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    for (cambio, dice) in casos {
        assert_eq!(soltar(), None, "antes de: {cambio}");
        prueba.sql(&cambio).await;
        let fallo = soltar().unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(fallo.contains("las deudas no cuadran"), "{cambio}: {fallo}");
        // Solo esa: las comillas cierran la única fila.
        assert!(
            fallo.contains(&format!("[\"{dice}\"]")),
            "{cambio}: {fallo}"
        );
        prueba.sql(regreso).await;
    }
    assert_eq!(soltar(), None);

    // Y lo que responde la cuenta. El libro cuadra; un permiso que falta hace que la ruta no responda, y
    // eso también se nota.
    prueba
        .sql("REVOKE SELECT ON movimientos_cuenta FROM mb_tienda")
        .await;
    let fallo = soltar().expect("no se notó");
    assert!(
        fallo.contains("lo que responde una cuenta no suma su deuda"),
        "{fallo}"
    );
    prueba
        .sql("GRANT SELECT ON movimientos_cuenta TO mb_tienda")
        .await;
}
