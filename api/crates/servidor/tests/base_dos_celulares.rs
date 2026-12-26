//! Dos celulares de una bodega venden sin internet y envían después (spec 007, CA-21; caso de oro
//! CO-10). El servidor no cambia en la 007: estas pruebas cuidan que siga así.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const MINUTO: i64 = 60_000;
const DIA: i64 = 24 * 60 * MINUTO;
const GASEOSA: u32 = 1;

/// Una bodega de hace 30 días con 2 gaseosas a S/ 3.00, y la sesión de sus dos celulares.
async fn con_dos_gaseosas(prueba: &Prueba) -> (Router, String, String) {
    let (app, uno) = tienda(prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    prueba
        .producto(
            BODEGA,
            &id(GASEOSA),
            "96385074",
            "Gaseosa inventada",
            "unidad",
            300,
        )
        .await;
    prueba
        .mover(BODEGA, &id(GASEOSA), "correccion", "conteo", 2)
        .await;
    prueba.desde_hace(BODEGA, "30 days").await;
    (app, uno, otro)
}

/// Gaseosas pagadas con Yape hace `hace` milisegundos, en un celular cuya hora va `corrida`.
fn vendida(cantidad: i64, total: i64, hace: i64, corrida: i64) -> Value {
    let marca = reloj() + corrida;
    json!({
        "lineas": [linea(GASEOSA, cantidad, 300)], "pago": yape(), "total": total,
        "hora": marca - hace, "reloj": marca,
    })
}

/// El total y el stock que contesta el servidor al guardarla.
async fn enviada(app: &Router, token: &str, v: u32, cuerpo: &Value, estado: u16) -> [i64; 2] {
    let quedo = vender(app, token, v, cuerpo.clone()).await.json(estado);
    [&quedo["total"], &quedo["productos"][0]["stock"]].map(|n| n.as_i64().unwrap())
}

/// Lo que quedó en la bodega: cuántas ventas, cuánto suman y el stock.
async fn queda(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas(
            "SELECT concat_ws('|', count(*), sum(total), (SELECT stock FROM productos))
               FROM ventas",
        )
        .await
}

/// `venta|marcas|hora` en milisegundos, de la que se vendió antes a la que se vendió después. Las
/// marcas, en orden alfabético.
async fn horas(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas(
            "SELECT concat_ws('|', right(id::text, 1), ARRAY(SELECT unnest(marcas) ORDER BY 1)::text,
                              round(extract(epoch FROM hora) * 1000)::bigint)
               FROM ventas ORDER BY hora",
        )
        .await
}

/// CO-10: hay 2, uno vende 2 y el otro 1. Entran las dos, S/ 9.00, y el stock queda en −1. Cada una
/// conserva la hora de su celular, llegue primero la que llegue, y repetirlas no cambia nada. Las
/// gaseosas se contaron hace un momento: las dos llegaron después (spec 014).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_21_dos_celulares_venden_sin_internet(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, uno, otro) = con_dos_gaseosas(&prueba).await;
    // El segundo vendió 25 minutos después, su hora va 2 minutos adelantada y envía primero.
    let de_dos = vendida(2, 600, 90 * MINUTO, 0);
    let de_una = vendida(1, 300, 65 * MINUTO, 2 * MINUTO);

    assert_eq!(enviada(&app, &otro, 2, &de_una, 201).await, [300, 1]);
    assert_eq!(enviada(&app, &uno, 1, &de_dos, 201).await, [600, -1]);
    let esperadas = [
        format!("1|{{llego_tras_contar}}|{}", de_dos["hora"]),
        format!("2|{{llego_tras_contar}}|{}", de_una["hora"]),
    ];
    assert_eq!(queda(&prueba).await, ["2|900|-1"]);
    assert_eq!(horas(&prueba).await, esperadas);

    // A los dos se les perdió la respuesta: envían otra vez.
    assert_eq!(enviada(&app, &uno, 1, &de_dos, 200).await, [600, -1]);
    assert_eq!(enviada(&app, &otro, 2, &de_una, 200).await, [300, -1]);
    assert_eq!(queda(&prueba).await, ["2|900|-1"]);
    assert_eq!(horas(&prueba).await, esperadas);
}

/// Lo mismo, con el segundo celular atrasado 2 días: entra igual, y solo a la suya se le corrige la
/// hora y se le pone esa marca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_21_uno_de_los_dos_tiene_mal_la_hora(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, uno, otro) = con_dos_gaseosas(&prueba).await;
    let de_dos = vendida(2, 600, 90 * MINUTO, 0);
    let de_una = vendida(1, 300, 65 * MINUTO, -2 * DIA);
    let de_verdad = reloj() - 65 * MINUTO;

    assert_eq!(enviada(&app, &uno, 1, &de_dos, 201).await, [600, 0]);
    assert_eq!(enviada(&app, &otro, 2, &de_una, 201).await, [300, -1]);
    assert_eq!(queda(&prueba).await, ["2|900|-1"]);

    let quedaron = horas(&prueba).await;
    assert_eq!(
        quedaron[0],
        format!("1|{{llego_tras_contar}}|{}", de_dos["hora"])
    );
    let corregida: i64 = quedaron[1]
        .strip_prefix("2|{hora_corregida,llego_tras_contar}|")
        .unwrap()
        .parse()
        .unwrap();
    // La máquina puede demorar entre armar la venta y enviarla.
    assert!(
        (0..MINUTO).contains(&(corregida - de_verdad)),
        "{corregida}"
    );
}
