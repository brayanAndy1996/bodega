//! Lo que podría hacerle a una venta ya guardada quien logre escribir SQL con `mb_tienda` (spec
//! 006, CA-10), por caminos que no son un `UPDATE` ni un `DELETE` sencillos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::productos::PAN;
use comun::{A, B, QUIEN_A, QUIEN_B, preparar};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};

/// Aun fijando la bodega que quiera, ninguna orden cambia una venta que ya estaba, su línea o su
/// movimiento, ni pega una venta a lo que movió otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_venta_guardada_no_se_cambia_por_otros_caminos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        let lineas = [(PAN.id, 2, PAN.precio)];
        prueba.sembrar_venta(quien, Some(0x91), &lineas).await;
    }
    let foto = prueba.foto().await;
    let copia =
        "SELECT bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                        total_declarado, hora_celular, reloj_celular, hora, marcas, version
                   FROM ventas";
    let columnas = "bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                    total_declarado, hora_celular, reloj_celular, hora, marcas, version";
    let linea = |numero: &str, movimiento: &str| {
        format!(
            "INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo,
                                       cantidad, precio, precio_catalogo, importe, movimiento_id)
             SELECT bodega_id, venta_id, {numero}, producto_id, nombre, modo, cantidad, precio,
                    precio_catalogo, importe, {movimiento} FROM venta_lineas"
        )
    };
    // 42501: sin permiso; 23505: ya hay uno; 23514: no cumple una regla; 23503: no existe.
    let ordenes = [
        (
            format!(
                "INSERT INTO ventas ({columnas}) {copia}
                 ON CONFLICT (bodega_id, id) DO UPDATE SET total = 1"
            ),
            "42501",
        ),
        (format!("INSERT INTO ventas ({columnas}) {copia}"), "23505"),
        (
            "MERGE INTO ventas v USING bodegas b ON b.id = v.bodega_id
             WHEN MATCHED THEN UPDATE SET hora = now() - interval '1 day'"
                .to_owned(),
            "42501",
        ),
        (
            "MERGE INTO venta_lineas l USING bodegas b ON b.id = l.bodega_id
             WHEN MATCHED THEN DELETE"
                .to_owned(),
            "42501",
        ),
        // Dejarlas tomadas frenaría a quien las lea para anular.
        ("SELECT * FROM ventas FOR UPDATE".to_owned(), "42501"),
        ("SELECT * FROM ventas FOR KEY SHARE".to_owned(), "42501"),
        ("LOCK TABLE ventas IN EXCLUSIVE MODE".to_owned(), "42501"),
        ("LOCK TABLE venta_lineas".to_owned(), "42501"),
        (linea("numero", "NULL"), "23505"),
        (linea("0", "NULL"), "23514"),
        (linea("201", "NULL"), "23514"),
        (linea("2", "movimiento_id"), "23505"),
        (linea("2", "gen_random_uuid()"), "23503"),
        ("SELECT setval('ventas_id_seq', 1)".to_owned(), "42P01"),
        (
            "ALTER TABLE venta_lineas ALTER COLUMN costo SET DEFAULT 0".to_owned(),
            "42501",
        ),
        (
            "SELECT lo_import('/etc/passwd') FROM ventas".to_owned(),
            "42501",
        ),
    ];
    let mut tienda = prueba.directa("mb_tienda").await;
    for bodega in [A, B] {
        for (orden, codigo) in &ordenes {
            let mut tx = tienda.begin().await.unwrap();
            let fijar = format!("SELECT set_config('app.bodega_id', '{bodega}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
            let resultado = sqlx::raw_sql(AssertSqlSafe(orden.clone()))
                .execute(&mut *tx)
                .await;
            match resultado {
                Err(sqlx::Error::Database(e)) => {
                    assert_eq!(e.code().as_deref(), Some(*codigo), "{orden}: {e}");
                }
                otro => panic!("{orden}: {otro:?}"),
            }
            tx.rollback().await.unwrap();
        }
    }
    assert_eq!(prueba.foto().await, foto);
}
