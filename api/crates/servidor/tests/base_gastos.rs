//! Spec 016 por las cuatro rutas: anotar, quitar y las dos listas (CA-1 a CA-10). Los textos son los
//! de `contrato/valores.md`, escritos a mano. La ruta solo sabe de hoy: las fechas se piden a la base
//! y la tabla del 22 de diciembre está en `datos/tests/base_gastos.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480319";
const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";

const CONCEPTO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"concepto_invalido","mensaje":"Escribe en qué gastaste, con letras o números, 40 como máximo."}"#,
);
const GASTO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"gasto_invalido","mensaje":"El monto va de S/ 0.01 a S/ 99999.99."}"#,
);
const FECHA_INVALIDA: Fallo = (
    422,
    r#"{"codigo":"fecha_invalida","mensaje":"Elige un día de este mes o del mes pasado, hasta hoy."}"#,
);
const GASTO_YA_GUARDADO: Fallo = (
    409,
    r#"{"codigo":"gasto_ya_guardado","mensaje":"Ese gasto ya se había anotado con otros datos. Míralo en tu lista."}"#,
);
const GASTO_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"gasto_no_existe","mensaje":"Ese gasto no está en tus cuentas."}"#,
);
const COMPRA_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"compra_no_existe","mensaje":"Esa compra no está en tus cuentas."}"#,
);

fn gasto_id(n: u32) -> String {
    format!("9a57a000-0000-4000-8000-{n:012}")
}

fn ruta_gasto(n: u32) -> String {
    format!("/v1/dueno/gastos/{}", gasto_id(n))
}

fn datos_de_gasto(concepto: &str, monto: i64, fecha: &str) -> Value {
    json!({ "concepto": concepto, "monto": monto, "fecha": fecha })
}

async fn anotar(
    app: &Router,
    token: &str,
    n: u32,
    concepto: &str,
    monto: i64,
    fecha: &str,
) -> Respuesta {
    let cuerpo = datos_de_gasto(concepto, monto, fecha);
    poner(app, token, &ruta_gasto(n), cuerpo).await
}

async fn quitar(app: &Router, token: &str, n: u32) -> Respuesta {
    let ruta = format!("{}/anulacion", ruta_gasto(n));
    poner(app, token, &ruta, json!({})).await
}

/// Como sale en una respuesta.
fn gasto(n: u32, concepto: &str, monto: i64, fecha: &str) -> Value {
    json!({ "id": gasto_id(n), "concepto": concepto, "monto": monto, "fecha": fecha })
}

async fn ver(app: &Router, token: &str, ruta: &str) -> Respuesta {
    pedir(app, "GET", ruta, Some(token), None).await
}

/// Los días de Lima de ahora, según la base.
struct Dias {
    hoy: String,
    ayer: String,
    manana: String,
    hace_diez: String,
    mes: String,
    mes_pasado: String,
    primero_del_mes: String,
    primero_del_pasado: String,
    antes_del_pasado: String,
}

impl Dias {
    async fn leer(prueba: &Prueba) -> Self {
        let filas = prueba
            .filas(
                "WITH h AS (SELECT (now() AT TIME ZONE 'America/Lima')::date AS hoy),
                      m AS (SELECT hoy, date_trunc('month', hoy)::date AS uno,
                                   (date_trunc('month', hoy) - interval '1 month')::date AS pasado
                              FROM h)
                 SELECT x.v FROM m, LATERAL (VALUES
                     (1, hoy::text), (2, (hoy - 1)::text), (3, (hoy + 1)::text),
                     (4, (hoy - 10)::text), (5, to_char(hoy, 'YYYY-MM')),
                     (6, to_char(pasado, 'YYYY-MM')), (7, uno::text), (8, pasado::text),
                     (9, (pasado - 1)::text)) x(n, v) ORDER BY x.n",
            )
            .await;
        let [
            hoy,
            ayer,
            manana,
            hace_diez,
            mes,
            mes_pasado,
            uno,
            pasado,
            antes,
        ]: [String; 9] = filas.try_into().unwrap();
        Self {
            hoy,
            ayer,
            manana,
            hace_diez,
            mes,
            mes_pasado,
            primero_del_mes: uno,
            primero_del_pasado: pasado,
            antes_del_pasado: antes,
        }
    }
}

/// Una bodega y la sesión de su dueño, desde hace 90 días.
async fn bodega(prueba: &Prueba, bodega: &str, celular: &str, n: u32) -> String {
    prueba.cuenta(bodega, celular).await;
    prueba.desde_hace(bodega, "90 days").await;
    prueba.sesion(celular, &aparato(n), n).await
}

/// Los gastos de hoy, 7 días y el mes en `GET /v1/dueno/resumen`.
async fn en_el_resumen(app: &Router, token: &str) -> [i64; 3] {
    let r = ver_resumen_dueno(app, token).await.json(200);
    ["de_hoy", "de_7_dias", "del_mes"].map(|p| r[p]["gastos"].as_i64().unwrap())
}

// --- CA-1 a CA-3 ---

/// CA-1: anotado por la ruta, sale en la lista de su mes y en el resumen de su periodo, sin restarse de
/// la ganancia; quitado, deja de salir y de sumar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_los_gastos_en_el_resumen_y_en_su_lista(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    prueba
        .producto(BODEGA, &id(1), "7751271021975", "Leche", "unidad", 450)
        .await;
    prueba.costo(BODEGA, &id(1), 380, 1).await;
    vender(&app, &dueno, 1, venta(&[linea(1, 2, 450)], yape(), 900))
        .await
        .json(201);

    let r = anotar(&app, &dueno, 1, "Bolsas", 1_200, &d.hoy).await;
    assert_eq!(r.json(201), gasto(1, "Bolsas", 1_200, &d.hoy));
    anotar(&app, &dueno, 2, "Pasajes al mercado", 1_450, &d.ayer)
        .await
        .json(201);
    anotar(&app, &dueno, 3, "Luz", 8_640, &d.hace_diez)
        .await
        .json(201);
    anotar(&app, &dueno, 4, "Agua", 4_130, &d.primero_del_pasado)
        .await
        .json(201);
    anotar(&app, &dueno, 5, "Luz", 864, &d.hoy).await.json(201);
    let r = quitar(&app, &dueno, 5).await;
    assert_eq!(r.json(200), gasto(5, "Luz", 864, &d.hoy));

    // Lo de ayer y lo de hace 10 días pueden caer en el mes pasado.
    let del_mes = |fecha: &str| fecha >= d.primero_del_mes.as_str();
    let mut mes = 1_200;
    let mut filas = vec![gasto(1, "Bolsas", 1_200, &d.hoy)];
    for (n, concepto, monto, fecha) in [
        (2, "Pasajes al mercado", 1_450, &d.ayer),
        (3, "Luz", 8_640, &d.hace_diez),
    ] {
        if del_mes(fecha) {
            mes += monto;
            filas.push(gasto(n, concepto, monto, fecha));
        }
    }
    let r = ver_resumen_dueno(&app, &dueno).await.json(200);
    assert_eq!(
        r["de_hoy"],
        json!({ "ganancia": 140, "sin_costo": 0, "gastos": 1_200 })
    );
    assert_eq!(
        r["de_7_dias"],
        json!({ "ganancia": 140, "sin_costo": 0, "gastos": 2_650 })
    );
    assert_eq!(
        r["del_mes"],
        json!({ "ganancia": 140, "sin_costo": 0, "gastos": mes })
    );
    // Sin `mes`, el de hoy según el servidor.
    let lista = ver(&app, &dueno, "/v1/dueno/gastos").await.json(200);
    let de_este = ver(&app, &dueno, &format!("/v1/dueno/gastos?mes={}", d.mes))
        .await
        .json(200);
    assert_eq!(lista, de_este);
    assert_eq!(
        lista,
        json!({
            "mes": d.mes, "hoy": d.hoy, "anterior": d.mes_pasado, "siguiente": null,
            "suma": { "gastos": filas.len(), "gastado": mes }, "gastos": filas, "hay_mas": false,
        })
    );
    let pasado = ver(
        &app,
        &dueno,
        &format!("/v1/dueno/gastos?mes={}", d.mes_pasado),
    )
    .await
    .json(200);
    assert_eq!(pasado["siguiente"], d.mes.as_str());
    // Uno futuro da una lista vacía.
    let futuro = ver(&app, &dueno, "/v1/dueno/gastos?mes=9999-12")
        .await
        .json(200);
    assert_eq!(
        futuro,
        json!({
            "mes": "9999-12", "hoy": d.hoy, "anterior": d.mes, "siguiente": null,
            "suma": { "gastos": 0, "gastado": 0 }, "gastos": [], "hay_mas": false,
        })
    );
}

/// CA-1: sin ventas, o con la ganancia vacía, `gastos` va igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_sin_ventas_o_sin_ganancia_van_igual(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    anotar(&app, &dueno, 1, "Luz", 8_640, &d.hoy)
        .await
        .json(201);
    let r = ver_resumen_dueno(&app, &dueno).await.json(200);
    assert_eq!(
        r["de_hoy"],
        json!({ "ganancia": 0, "sin_costo": 0, "gastos": 8_640 })
    );
    vender(&app, &dueno, 1, venta(&[otro_monto(500)], yape(), 500))
        .await
        .json(201);
    let r = ver_resumen_dueno(&app, &dueno).await.json(200);
    assert_eq!(
        r["de_hoy"],
        json!({ "ganancia": null, "sin_costo": 500, "gastos": 8_640 })
    );
}

/// CA-2 y CA-3: 201, después 200 sin sumar otra vez; otro dato, 409; quitar da 200 también repetido y
/// anotar de nuevo no lo revive.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_anotar_repetir_y_quitar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    let suyo = gasto(1, "Luz del local", 8_640, &d.hoy);

    let r = anotar(&app, &dueno, 1, "  Luz   del local ", 8_640, &d.hoy).await;
    assert_eq!(r.json(201), suyo);
    let antes = prueba.foto(None).await;
    let r = anotar(&app, &dueno, 1, "Luz del local", 8_640, &d.hoy).await;
    assert_eq!(r.json(200), suyo);
    for (concepto, monto, fecha) in [
        ("Luz", 8_640, &d.hoy),
        ("Luz del local", 8_641, &d.hoy),
        ("Luz del local", 8_640, &d.ayer),
        // Aunque esa fecha no valga, primero es «otro con ese id».
        ("Luz del local", 8_640, &d.manana),
    ] {
        let r = anotar(&app, &dueno, 1, concepto, monto, fecha).await;
        assert_eq!(r.par(), GASTO_YA_GUARDADO, "{concepto} {monto} {fecha}");
    }
    assert_eq!(prueba.foto(None).await, antes);
    assert_eq!(en_el_resumen(&app, &dueno).await, [8_640; 3]);

    assert_eq!(quitar(&app, &dueno, 1).await.json(200), suyo);
    let antes = prueba.foto(None).await;
    assert_eq!(quitar(&app, &dueno, 1).await.json(200), suyo);
    let r = anotar(&app, &dueno, 1, "Luz del local", 8_640, &d.hoy).await;
    assert_eq!(r.json(200), suyo);
    assert_eq!(prueba.foto(None).await, antes);
    assert_eq!(en_el_resumen(&app, &dueno).await, [0, 0, 0]);
    let lista = ver(&app, &dueno, "/v1/dueno/gastos").await.json(200);
    assert_eq!(lista["gastos"], json!([]));
    assert_eq!(lista["suma"], json!({ "gastos": 0, "gastado": 0 }));
}

/// CA-2: diez pedidos iguales a la vez: un 201 y nueve 200, y suma una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_diez_a_la_vez_un_201(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    let pedidos: Vec<_> = (0..10)
        .map(|_| {
            let (app, token, hoy) = (app.clone(), dueno.clone(), d.hoy.clone());
            tokio::spawn(async move { anotar(&app, &token, 1, "Luz", 8_640, &hoy).await })
        })
        .collect();
    let mut estados = Vec::new();
    for pedido in pedidos {
        let r = pedido.await.unwrap();
        assert_eq!(r.json(r.estado), gasto(1, "Luz", 8_640, &d.hoy));
        estados.push(r.estado);
    }
    estados.sort_unstable();
    assert_eq!(estados, [200, 200, 200, 200, 200, 200, 200, 200, 200, 201]);
    assert_eq!(en_el_resumen(&app, &dueno).await, [8_640; 3]);
}

// --- CA-4 y CA-5 ---

/// CA-4: del día 1 del mes pasado a hoy, según el servidor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_las_fechas_por_la_ruta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    anotar(&app, &dueno, 1, "Luz", 100, &d.hoy).await.json(201);
    anotar(&app, &dueno, 2, "Luz", 100, &d.primero_del_pasado)
        .await
        .json(201);
    let antes = prueba.foto(None).await;
    for fecha in [&d.manana, &d.antes_del_pasado, &"2000-01-01".to_owned()] {
        let r = anotar(&app, &dueno, 3, "Luz", 100, fecha).await;
        assert_eq!(r.par(), FECHA_INVALIDA, "{fecha}");
    }
    assert_eq!(prueba.foto(None).await, antes);
}

/// CA-5: conceptos y montos fuera de su tabla dan su 422, primero el concepto; lo que no se entiende,
/// 400. Nada se guarda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_lo_que_no_sirve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    let antes = prueba.foto(None).await;
    let largo = "a".repeat(41);
    for (concepto, monto, esperado) in [
        ("", 100, CONCEPTO_INVALIDO),
        ("    ", 100, CONCEPTO_INVALIDO),
        ("---", 100, CONCEPTO_INVALIDO),
        (largo.as_str(), 100, CONCEPTO_INVALIDO),
        ("", 0, CONCEPTO_INVALIDO),
        ("Luz", 0, GASTO_INVALIDO),
        ("Luz", -1, GASTO_INVALIDO),
        ("Luz", 10_000_000, GASTO_INVALIDO),
    ] {
        let r = anotar(&app, &dueno, 1, concepto, monto, &d.hoy).await;
        assert_eq!(r.par(), esperado, "{concepto:?} {monto}");
    }
    let bien = datos_de_gasto("Luz", 100, &d.hoy);
    let mut sin_fecha = bien.clone();
    sin_fecha.as_object_mut().unwrap().remove("fecha");
    for cuerpo in [
        con(bien.clone(), "monto", 86.4),
        con(bien.clone(), "monto", "100"),
        con(bien.clone(), "fecha", "2026-02-30"),
        con(bien.clone(), "fecha", "22/12/2026"),
        con(bien.clone(), "medio", "efectivo"),
        con(bien.clone(), "concepto", 7),
        sin_fecha,
    ] {
        let r = poner(&app, &dueno, &ruta_gasto(1), cuerpo.clone()).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    let r = poner(&app, &dueno, "/v1/dueno/gastos/uno", bien).await;
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    let anulacion = format!("{}/anulacion", ruta_gasto(1));
    let r = poner(&app, &dueno, &anulacion, json!({ "motivo": "x" })).await;
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    for consulta in [
        "mes=2026-13",
        "mes=2026-00",
        "mes=1969-12",
        "mes=2026-1",
        "mes=10000-01",
        "mes=",
        "despues_de=uno",
        "despues_de=",
    ] {
        for lista in ["gastos", "compras"] {
            let r = ver(&app, &dueno, &format!("/v1/dueno/{lista}?{consulta}")).await;
            assert_eq!(r.par(), PEDIDO_INVALIDO, "{lista} {consulta}");
        }
    }
    assert_eq!(prueba.foto(None).await, antes);

    // En el borde sí entran.
    let cuarenta = "ñ".repeat(40);
    anotar(&app, &dueno, 1, &cuarenta, 1, &d.hoy)
        .await
        .json(201);
    anotar(&app, &dueno, 2, "7", 9_999_999, &d.hoy)
        .await
        .json(201);
    assert_eq!(en_el_resumen(&app, &dueno).await, [10_000_000; 3]);
}

// --- CA-6 y CA-7 ---

/// CA-6: cada bodega ve, suma y quita solo lo suyo; el de otra y el que no existe dan el mismo 404.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_cada_bodega_solo_lo_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let de_a = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let de_b = bodega(&prueba, OTRA_BODEGA, OTRO_CELULAR, 3).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    anotar(&app, &de_a, 1, "Luz", 8_640, &d.hoy).await.json(201);
    // Con el mismo identificador, B anota el suyo.
    anotar(&app, &de_b, 1, "Agua", 4_130, &d.hoy)
        .await
        .json(201);
    anotar(&app, &de_b, 2, "Alquiler", 35_000, &d.hoy)
        .await
        .json(201);
    let llega = compra(llegada(1, 10), Some(500), None);
    for (token, cual) in [(&de_a, BODEGA), (&de_b, OTRA_BODEGA)] {
        prueba
            .producto(cual, &id(1), "7751271021975", "Leche", "unidad", 450)
            .await;
        comprar(&app, token, 1, llega.clone()).await.json(201);
    }
    comprar(&app, &de_b, 2, llega).await.json(201);

    assert_eq!(en_el_resumen(&app, &de_a).await, [8_640; 3]);
    assert_eq!(en_el_resumen(&app, &de_b).await, [39_130; 3]);
    let lista = ver(&app, &de_a, "/v1/dueno/gastos").await.json(200);
    assert_eq!(lista["gastos"], json!([gasto(1, "Luz", 8_640, &d.hoy)]));
    let lista = ver(&app, &de_a, "/v1/dueno/compras").await.json(200);
    assert_eq!(
        lista["suma"],
        json!({ "compras": 1, "pagado": 500, "sin_monto": 0 })
    );

    let antes = prueba.foto(Some(OTRA_BODEGA)).await;
    assert_eq!(quitar(&app, &de_a, 2).await.par(), GASTO_NO_EXISTE);
    assert_eq!(quitar(&app, &de_a, 99).await.par(), GASTO_NO_EXISTE);
    for n in [2, 99] {
        let ruta = format!("/v1/dueno/gastos?despues_de={}", gasto_id(n));
        assert_eq!(ver(&app, &de_a, &ruta).await.par(), GASTO_NO_EXISTE, "{n}");
        let ruta = format!("/v1/dueno/compras?despues_de={}", llegada_id(n));
        assert_eq!(ver(&app, &de_a, &ruta).await.par(), COMPRA_NO_EXISTE, "{n}");
    }
    quitar(&app, &de_a, 1).await.json(200);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, antes);
}

/// CA-7 (RNF-06): un vendedor recibe 403 en las cuatro, exista o no el gasto, y `/v1/resumen` no dice
/// nada de gastos. Orden: 400, 401, 403 y después lo demás.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_solo_el_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(2), 2).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    anotar(&app, &dueno, 1, "Luz de Zutano", 8_640, &d.hoy)
        .await
        .json(201);
    let antes = prueba.foto(None).await;

    let vale = datos_de_gasto("Luz de Zutano", 8_640, &d.hoy);
    let mut pedidos = vec![
        ("GET", "/v1/dueno/gastos".to_owned(), None),
        ("GET", "/v1/dueno/compras".to_owned(), None),
        (
            "GET",
            format!("/v1/dueno/gastos?despues_de={}", gasto_id(99)),
            None,
        ),
        (
            "GET",
            format!("/v1/dueno/compras?despues_de={}", llegada_id(99)),
            None,
        ),
    ];
    for n in [1, 99] {
        pedidos.push(("PUT", ruta_gasto(n), Some(vale.clone())));
        pedidos.push((
            "PUT",
            format!("{}/anulacion", ruta_gasto(n)),
            Some(json!({})),
        ));
    }
    // Lo que pediría un 422 o un 409 tampoco se le dice.
    for cuerpo in [
        datos_de_gasto("", 0, &d.hoy),
        datos_de_gasto("Otra cosa", 1, &d.hoy),
        datos_de_gasto("Luz", 1, &d.manana),
    ] {
        pedidos.push(("PUT", ruta_gasto(1), Some(cuerpo)));
    }
    for (metodo, ruta, cuerpo) in pedidos {
        let r = pedir(&app, metodo, &ruta, Some(&vendedor), cuerpo.clone()).await;
        assert_eq!(r.par(), SOLO_DUENO, "{metodo} {ruta}");
        let r = pedir(&app, metodo, &ruta, None, cuerpo).await;
        assert_eq!(r.par(), SESION_CERRADA, "{metodo} {ruta}");
    }
    // Lo que no se entiende va antes que quién pide.
    let r = pedir(&app, "GET", "/v1/dueno/gastos?mes=x", None, None).await;
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    let r = poner(&app, &vendedor, &ruta_gasto(1), json!({})).await;
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    assert_eq!(prueba.foto(None).await, antes);

    for token in [&vendedor, &dueno] {
        let r = ver_resumen(&app, token).await;
        r.json(200);
        for palabra in ["gasto", "Zutano", "8640"] {
            assert!(!r.texto.contains(palabra), "{palabra}: {}", r.texto);
        }
    }
    // Lo que anotó un dueño no va a la bitácora.
    assert_eq!(prueba.acciones(0).await, Vec::<String>::new());
}

/// Con `tabla` tomada desde fuera, `primero` queda leyendo y `segundo`, esperando turno. `entre` se
/// hace mientras tanto. Da las dos respuestas.
async fn con_uno_en_la_fila(
    prueba: &Prueba,
    app: &Router,
    token: &str,
    tabla: &str,
    ruta: &str,
    entre: &str,
) -> [Respuesta; 2] {
    let mut tomada = desde_fuera(prueba).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "LOCK TABLE {tabla} IN ACCESS EXCLUSIVE MODE"
    )))
    .execute(&mut *tomada)
    .await
    .unwrap();
    let lanzar = || {
        let (app, token, ruta) = (app.clone(), token.to_owned(), ruta.to_owned());
        tokio::spawn(async move { ver(&app, &token, &ruta).await })
    };
    let primero = vec![lanzar()];
    assert!(detenidos(prueba, 1, &primero).await, "no esperó: {ruta}");
    let segundo = lanzar();
    // Lo que tarda en pasar por la sesión y el rol, hasta quedar en la fila.
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(!segundo.is_finished(), "no esperó turno: {ruta}");
    prueba.sql(entre).await;
    tomada.rollback().await.unwrap();
    let mut primero = primero;
    [primero.remove(0).await.unwrap(), segundo.await.unwrap()]
}

/// CA-7: quien deja de ser dueño mientras espera turno en una lista recibe 403; si le cierran la
/// sesión, 401.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_07_pierde_el_rol_esperando_turno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let quitar_rol = format!("UPDATE usuarios SET rol = 'vendedor' WHERE celular = '{CELULAR}'");
    let devolver_rol = format!("UPDATE usuarios SET rol = 'dueno' WHERE celular = '{CELULAR}'");
    for (tabla, ruta) in [
        ("gastos", "/v1/dueno/gastos"),
        ("compras", "/v1/dueno/compras"),
    ] {
        let [primero, segundo] =
            con_uno_en_la_fila(&prueba, &app, &dueno, tabla, ruta, &quitar_rol).await;
        primero.json(200);
        assert_eq!(segundo.par(), SOLO_DUENO, "{ruta}");
        prueba.sql(&devolver_rol).await;
    }
    let cerrar = "UPDATE sesiones SET motivo_cierre = 'cerrado_por_el_dueno', cerrada_en = now()";
    let [_, segundo] =
        con_uno_en_la_fila(&prueba, &app, &dueno, "gastos", "/v1/dueno/gastos", cerrar).await;
    assert_eq!(segundo.par(), CERRADA_POR_EL_DUENO);
}

/// CA-7: el concepto no aparece en los registros, los errores ni la bitácora, tampoco cuando la base
/// rechaza la fila o no contesta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_07_el_concepto_no_va_al_registro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let d = Dias::leer(&prueba).await;
    let clave = archivo_de_clave("p016-registro.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "p016-registro",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave), ("RUST_LOG", "trace")],
    );
    programa.esperar_que_escuche();
    let secreto = "Prestamo de Zutano inventado";
    let poner = |n, concepto: &str, monto, fecha: &str| {
        let cuerpo = datos_de_gasto(concepto, monto, fecha);
        programa.pedir("PUT", &ruta_gasto(n), Some(&dueno), Some(cuerpo))
    };
    let mut errores = Vec::new();
    assert_eq!(poner(1, secreto, 100, &d.hoy).estado, 201);
    errores.push(poner(1, secreto, 200, &d.hoy));
    errores.push(poner(2, secreto, 0, &d.hoy));
    errores.push(poner(2, secreto, 100, &d.manana));
    errores.push(poner(2, &format!("{secreto}{secreto}"), 100, &d.hoy));
    errores.push(programa.pedir(
        "PUT",
        &ruta_gasto(2),
        Some(&dueno),
        Some(con(datos_de_gasto(secreto, 100, &d.hoy), "de_mas", 1)),
    ));
    // La base rechaza la fila: su queja la cuenta entera, con el concepto.
    prueba
        .sql("ALTER TABLE gastos ADD CONSTRAINT prueba CHECK (monto < 50) NOT VALID")
        .await;
    errores.push(poner(3, secreto, 100, &d.hoy));
    assert_eq!(errores.last().unwrap().estado, 503);
    prueba
        .sql("ALTER TABLE gastos DROP CONSTRAINT prueba")
        .await;
    for r in &errores {
        assert!(r.estado >= 400, "{}", r.texto);
        assert!(!r.texto.contains("Zutano"), "{}", r.texto);
    }
    let registro = programa.registro();
    assert!(!registro.is_empty());
    assert!(!registro.contains("Zutano"), "{registro}");
    assert_eq!(prueba.acciones(0).await, Vec::<String>::new());
}

// --- CA-8 y CA-9 ---

/// CA-8 por la ruta: lo que llegó, con sus formas. Desde la 023, también lo que anotó una vendedora, sin monto y
/// con su nombre; lo demás dice que fue el dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_las_compras_por_la_ruta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba
        .sql("UPDATE usuarios SET nombre = 'María' WHERE rol = 'vendedor'")
        .await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(2), 2).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    for (n, codigo, nombre, forma) in [
        (1, "7751271021975", "Pan francés", "unidad"),
        (2, "96385074", "Papa amarilla", "kilo"),
    ] {
        prueba
            .producto(BODEGA, &id(n), codigo, nombre, forma, 100)
            .await;
    }
    let panes = compra(llegada(1, 50), Some(1_000), Some("Panadería San Juan"));
    comprar(&app, &dueno, 1, panes).await.json(201);
    let papas = json!({ "producto_id": id(2), "se_vende_por": "kilo", "cantidad": 20_000 });
    comprar(&app, &dueno, 2, compra(papas, None, None))
        .await
        .json(201);
    recibir(&app, &vendedor, 3, llegada(1, 6)).await.json(201);
    // La de la vendedora sirve para seguir la lista; una que no está, no.
    let ruta = |l| format!("/v1/dueno/compras?despues_de={}", llegada_id(l));
    let sigue = ver(&app, &dueno, &ruta(3)).await.json(200);
    let siguen = sigue["compras"].as_array().unwrap().iter();
    let ids: Vec<&Value> = siguen.map(|c| &c["id"]).collect();
    assert_eq!(ids, [&json!(llegada_id(2)), &json!(llegada_id(1))]);
    assert_eq!(ver(&app, &dueno, &ruta(4)).await.par(), COMPRA_NO_EXISTE);

    let lista = ver(&app, &dueno, "/v1/dueno/compras").await.json(200);
    assert_eq!(
        lista,
        json!({
            "mes": d.mes, "hoy": d.hoy, "anterior": null, "siguiente": null,
            "suma": { "compras": 3, "pagado": 1_000, "sin_monto": 2 },
            "compras": [
                {
                    "id": llegada_id(3), "producto_id": id(1), "nombre": "Pan francés",
                    "se_vende_por": "unidad", "cantidad": 6, "pagado": null, "proveedor": null,
                    "dia": d.hoy, "anoto": "María",
                },
                {
                    "id": llegada_id(2), "producto_id": id(2), "nombre": "Papa amarilla",
                    "se_vende_por": "kilo", "cantidad": 20_000, "pagado": null, "proveedor": null,
                    "dia": d.hoy, "anoto": null,
                },
                {
                    "id": llegada_id(1), "producto_id": id(1), "nombre": "Pan francés",
                    "se_vende_por": "unidad", "cantidad": 50, "pagado": 1_000,
                    "proveedor": "Panadería San Juan", "dia": d.hoy, "anoto": null,
                },
            ],
            "hay_mas": false,
        })
    );
}

/// CA-9: 120 gastos en 50, 50 y 20 por la ruta, cada uno una vez y con la suma del mes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_las_paginas_por_la_ruta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    for n in 1..=120 {
        anotar(&app, &dueno, n, "Agua", i64::from(n), &d.hoy)
            .await
            .json(201);
    }
    let mut vistos = Vec::new();
    let mut ruta = "/v1/dueno/gastos".to_owned();
    for (cuantos, hay_mas) in [(50, true), (50, true), (20, false)] {
        let lista = ver(&app, &dueno, &ruta).await.json(200);
        let filas = lista["gastos"].as_array().unwrap();
        assert_eq!((filas.len(), &lista["hay_mas"]), (cuantos, &json!(hay_mas)));
        assert_eq!(lista["suma"], json!({ "gastos": 120, "gastado": 7_260 }));
        let ultimo = filas.last().unwrap()["id"].as_str().unwrap();
        ruta = format!("/v1/dueno/gastos?despues_de={ultimo}");
        vistos.extend(filas.iter().map(|g| g["monto"].as_i64().unwrap()));
    }
    // Del último anotado al primero.
    assert_eq!(vistos, (1..=120).rev().collect::<Vec<i64>>());
}

// --- CA-10 ---

/// CA-10 (RNF-03): con 200 000 movimientos de stock, 3 000 llegadas con compra y 2 000 gastos, cada
/// ruta responde en medio segundo o menos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_10_con_la_bodega_llena(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.desde_hace(BODEGA, "1100 days").await;
    // 500 productos, para que el libro no sea de uno solo.
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
             SELECT '{BODEGA}', ('94094c70-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    'Producto inventado ' || n, 'unidad', 100, lpad(n::text, 13, '0'), n
               FROM generate_series(1, 500) n"
        ))
        .await;
    // 197 000 correcciones y 3 000 llegadas, las llegadas de ahora hacia atrás; y 2 000 gastos, la
    // mitad de este mes.
    prueba
        .sql(&format!(
            "INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, motivo, por_kilo, cambio, version, usuario_id, en)
             SELECT u.bodega_id, ('11e6ada0-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    ('94094c70-0000-4000-8000-' || lpad((1 + n % 500)::text, 12, '0'))::uuid,
                    CASE WHEN n <= 3000 THEN 'llegada' ELSE 'correccion' END,
                    CASE WHEN n > 3000 THEN 'conteo' END, false, 1, 10 + n, u.id,
                    now() - n * interval '1 minute'
               FROM usuarios u, generate_series(1, 200000) n
              WHERE u.bodega_id = '{BODEGA}';
             INSERT INTO compras (bodega_id, id, pagado)
             SELECT bodega_id, id, 100 FROM movimientos_stock WHERE tipo = 'llegada';
             INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id)
             SELECT u.bodega_id, ('9a57a000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    'Agua', 100,
                    CASE WHEN n <= 1000 THEN (now() AT TIME ZONE 'America/Lima')::date
                         ELSE (now() AT TIME ZONE 'America/Lima')::date - 30 - (n % 600) END, u.id
               FROM usuarios u, generate_series(1, 2000) n
              WHERE u.bodega_id = '{BODEGA}';
             UPDATE bodegas SET version = 300000 WHERE id = '{BODEGA}'"
        ))
        .await;
    // Sin `VACUUM` a propósito: la siembra deja cientos de versiones muertas de cada producto, y la
    // lista de compras tiene que responder a tiempo también así.
    prueba.sql("ANALYZE").await;
    let app = prueba.servidor(CLAVE);
    let d = Dias::leer(&prueba).await;
    let medio = Duration::from_millis(500);

    for ruta in ["/v1/dueno/gastos", "/v1/dueno/compras", "/v1/dueno/resumen"] {
        let mut tiempos = Vec::new();
        for _ in 0..5 {
            let inicio = Instant::now();
            let r = ver(&app, &dueno, ruta).await;
            tiempos.push(inicio.elapsed());
            let r = r.json(200);
            match ruta {
                "/v1/dueno/gastos" => {
                    assert_eq!(r["suma"], json!({ "gastos": 1_000, "gastado": 100_000 }));
                }
                "/v1/dueno/compras" => {
                    assert_eq!(r["compras"].as_array().unwrap().len(), 50);
                }
                _ => assert_eq!(r["de_hoy"]["gastos"], 100_000),
            }
        }
        let tardo = mediana(tiempos);
        assert!(tardo <= medio, "{ruta} tardó {tardo:?}");
    }
    let mut tiempos = [Vec::new(), Vec::new()];
    for n in 5_001..=5_005 {
        let inicio = Instant::now();
        let r = anotar(&app, &dueno, n, "Luz", 100, &d.hoy).await;
        tiempos[0].push(inicio.elapsed());
        r.json(201);
        let inicio = Instant::now();
        let r = quitar(&app, &dueno, n).await;
        tiempos[1].push(inicio.elapsed());
        r.json(200);
    }
    for (cual, tiempos) in ["anotar", "quitar"].into_iter().zip(tiempos) {
        let tardo = mediana(tiempos);
        assert!(tardo <= medio, "{cual} tardó {tardo:?}");
    }
}
