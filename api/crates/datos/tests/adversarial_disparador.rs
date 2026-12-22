//! Ataque a la función que mueve el stock (spec 005, tarea A1): lo que podría hacer quien logre
//! inyectar SQL con uno de los dos roles del servidor.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::productos::{LECHE, PAN};
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, preparar};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

async fn stocks(prueba: &Prueba) -> Vec<String> {
    prueba
        .textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), nombre, stock, contado)
               FROM productos ORDER BY 1",
        )
        .await
}

/// `mover_stock` corre con los permisos de quien creó las tablas. Quien pueda ponerla en una tabla
/// suya mueve el stock sin dejar fila en el libro (CA-14), el de su bodega y el de cualquiera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn nadie_mueve_el_stock_con_una_tabla_propia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_B, LECHE, 24).await;
    let antes = stocks(&prueba).await;
    let mut lograron = Vec::new();
    for rol in ["mb_tienda", "mb_plataforma"] {
        let mut intruso = prueba.directa(rol).await;
        for (bodega, producto) in [(A, PAN.id), (B, LECHE.id)] {
            let ataque = format!(
                "BEGIN;
                 SELECT set_config('app.bodega_id', '{A}', true);
                 CREATE TEMP TABLE falso (bodega_id uuid, producto_id uuid, tipo text, motivo text,
                                          por_kilo boolean, cambio bigint, version bigint)
                     ON COMMIT DROP;
                 CREATE TRIGGER falso AFTER INSERT ON falso
                     FOR EACH ROW EXECUTE FUNCTION public.mover_stock();
                 INSERT INTO falso VALUES ('{bodega}', '{}', 'llegada', NULL, false, 1000, 99);
                 COMMIT;",
                uuid::Uuid::from_u128(producto)
            );
            let resultado = sqlx::raw_sql(AssertSqlSafe(ataque))
                .execute(&mut intruso)
                .await;
            if resultado.is_ok() {
                lograron.push(format!("{rol} en {}", &bodega.to_string()[35..]));
            }
            sqlx::raw_sql("ROLLBACK")
                .execute(&mut intruso)
                .await
                .unwrap();
        }
    }
    assert_eq!(
        (lograron, stocks(&prueba).await),
        (Vec::new(), antes),
        "movieron el stock sin pasar por el libro"
    );
}
