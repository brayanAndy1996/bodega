//! Lo que la base debe sostener por sí sola con las deudas (spec 010): bajar una por caminos que no son
//! `UPDATE`, mirar o tocar las de otra bodega, y la novena migración con una venta de la 009 a
//! medio guardar.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::clientes::{CARMEN, JULIO, LUCIA, debe, fiada, fiado, sin_deuda};
use comun::hechas::{HORA, anulada};
use comun::productos::LECHE;
use comun::ventas::{otro, venta};
use comun::{A, B, QUIEN_A, QUIEN_B, preparar};
use datos::MIGRADOR;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

async fn fijar(conexion: &mut PgConnection, bodega: Uuid) {
    let orden = format!("SELECT set_config('app.bodega_id', '{bodega}', true)");
    sqlx::raw_sql(AssertSqlSafe(orden))
        .execute(conexion)
        .await
        .unwrap();
}

/// Con SQL inyectado en la sesión de A: ninguna orden baja lo que alguien debe, le quita su última vez,
/// cambia una fila de su cuenta, la borra o toca a la gente de B. Y `mb_plataforma` no se entera ni
/// de cuántos son.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn con_sql_inyectado_ninguna_deuda_baja_por_otro_camino(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (quien, cliente) in [(QUIEN_A, CARMEN), (QUIEN_A, LUCIA), (QUIEN_B, JULIO)] {
        prueba.sembrar_cliente(quien, cliente).await;
    }
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 1700, HORA)
        .await;
    prueba.sembrar_fiado(QUIEN_B, 0x92, JULIO, 900, HORA).await;
    let foto = prueba.foto().await;
    let [carmen, lucia, julio, venta_a, venta_b] =
        [CARMEN.id, LUCIA.id, JULIO.id, 0x91, 0x92].map(Uuid::from_u128);
    let otra_vez = |conflicto: &str| {
        format!(
            "INSERT INTO clientes (bodega_id, id, nombre, version)
             VALUES ('{A}', '{carmen}', 'x', 9) ON CONFLICT (bodega_id, id) DO UPDATE SET {conflicto}"
        )
    };
    let en_la_cuenta = "INSERT INTO movimientos_cuenta
             (bodega_id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)";
    let mut lograron = Vec::new();
    for (rol, orden) in [
        ("mb_tienda", otra_vez("deuda = 0")),
        ("mb_tienda", otra_vez("deuda = excluded.deuda")),
        ("mb_tienda", otra_vez("ultima_vez = NULL")),
        (
            "mb_tienda",
            "MERGE INTO clientes c USING bodegas b ON b.id = c.bodega_id
             WHEN MATCHED THEN UPDATE SET deuda = 0"
                .to_owned(),
        ),
        (
            "mb_tienda",
            "MERGE INTO movimientos_cuenta m USING bodegas b ON b.id = m.bodega_id
             WHEN MATCHED THEN DELETE"
                .to_owned(),
        ),
        (
            "mb_tienda",
            format!(
                "{en_la_cuenta} SELECT bodega_id, cliente_id, tipo, venta_id, 1, hora, version, usuario_id
                   FROM movimientos_cuenta
                 ON CONFLICT (bodega_id, venta_id) DO UPDATE SET cambio = 1"
            ),
        ),
        // Cambiar de quién es: la clave no se escribe.
        (
            "mb_tienda",
            format!("UPDATE clientes SET id = gen_random_uuid() WHERE id = '{carmen}'"),
        ),
        (
            "mb_tienda",
            format!("UPDATE ventas SET cliente_id = '{lucia}' WHERE id = '{venta_a}'"),
        ),
        (
            "mb_tienda",
            format!("UPDATE movimientos_cuenta SET cliente_id = '{lucia}'"),
        ),
        // Un cliente que ya nace con una deuda.
        (
            "mb_tienda",
            format!(
                "INSERT INTO clientes (bodega_id, id, nombre, version, deuda)
                 VALUES ('{A}', gen_random_uuid(), 'x', 9, -1700)"
            ),
        ),
        // La venta, la persona y la bodega de otro, juntas o de a una.
        (
            "mb_tienda",
            format!(
                "{en_la_cuenta} VALUES ('{A}', '{julio}', 'fiado', '{venta_a}', 5, now(), 9, '{}')",
                QUIEN_A.usuario
            ),
        ),
        (
            "mb_tienda",
            format!(
                "{en_la_cuenta} VALUES ('{A}', '{carmen}', 'fiado', '{venta_b}', 5, now(), 9, '{}')",
                QUIEN_A.usuario
            ),
        ),
        (
            "mb_tienda",
            format!(
                "{en_la_cuenta} VALUES ('{B}', '{julio}', 'fiado', '{venta_b}', 5, now(), 9, '{}')",
                QUIEN_B.usuario
            ),
        ),
        ("mb_tienda", "SET LOCAL ROLE mb_migra".to_owned()),
        (
            "mb_tienda",
            "SET LOCAL session_replication_role = replica".to_owned(),
        ),
        (
            "mb_tienda",
            "ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda".to_owned(),
        ),
        ("mb_tienda", "SELECT mover_deuda()".to_owned()),
        ("mb_tienda", "TRUNCATE movimientos_cuenta".to_owned()),
        (
            "mb_plataforma",
            "SELECT count(*) FROM clientes".to_owned(),
        ),
        (
            "mb_plataforma",
            "SELECT 1 FROM movimientos_cuenta".to_owned(),
        ),
        ("mb_plataforma", "SELECT cliente_id FROM ventas".to_owned()),
        (
            "mb_plataforma",
            "COPY clientes TO STDOUT".to_owned(),
        ),
    ] {
        let mut intruso = prueba.directa(rol).await;
        let mut tx = intruso.begin().await.unwrap();
        fijar(&mut tx, A).await;
        if sqlx::raw_sql(AssertSqlSafe(orden.clone()))
            .execute(&mut *tx)
            .await
            .is_ok()
        {
            lograron.push(format!("{rol}: {orden}"));
        }
        tx.rollback().await.unwrap();
    }
    // Lo que sí puede escribir no llega a la gente de B, ni mirando por sus reglas o sus estadísticas.
    let mut intruso = prueba.directa("mb_tienda").await;
    let mut tx = intruso.begin().await.unwrap();
    fijar(&mut tx, A).await;
    for (orden, esperadas) in [
        (
            "UPDATE clientes SET nombre = nombre WHERE nombre = 'Don Julio'",
            0,
        ),
        ("SELECT id FROM clientes FOR UPDATE", 2),
        ("SELECT cliente_id FROM movimientos_cuenta", 1),
        (
            "SELECT cliente_id FROM ventas WHERE cliente_id IS NOT NULL",
            1,
        ),
        (
            "SELECT 1 FROM pg_stats WHERE tablename IN ('clientes', 'movimientos_cuenta')",
            0,
        ),
    ] {
        let hecho = sqlx::query(orden).execute(&mut *tx).await.unwrap();
        assert_eq!(hecho.rows_affected(), esperadas, "{orden}");
    }
    tx.rollback().await.unwrap();
    assert_eq!(lograron, Vec::<String>::new());
    assert_eq!(prueba.foto().await, foto);
}

/// Se migra mientras el servidor de la 009 tiene una venta a medio guardar. La migración la espera y
/// no cambia ninguna fila; aquel servidor sigue vendiendo con sus órdenes de siempre; lo pagado se
/// anula, y ya se puede fiar.
#[sqlx::test(migrations = false)]
async fn migrar_con_una_venta_de_la_009_a_medias(_: PgPoolOptions, conexion: PgConnectOptions) {
    let aparte = conexion.clone();
    let prueba = preparar(conexion);
    MIGRADOR.run_to(8, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let foto = prueba.foto_sin_anular().await;
    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;

    // Lo que escribe el servidor de la 009 por una leche, en su orden.
    let una_leche = |venta: u128| {
        format!(
            "UPDATE bodegas SET version = version + 1 WHERE id = '{A}';
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo,
                                 total, total_declarado, hora_celular, reloj_celular, hora, marcas,
                                 version)
             SELECT id, '{0}', '{1}', '{2}', 'yape_plin', 450, 0, 450, 450, now(), now(), now(), '{{}}',
                    version FROM bodegas WHERE id = '{A}';
             INSERT INTO movimientos_stock (bodega_id, id, producto_id, tipo, por_kilo, cambio, version,
                                            usuario_id)
             SELECT id, '{0}', '{3}', 'venta', false, -1, version, '{1}' FROM bodegas WHERE id = '{A}';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad,
                                       precio, precio_catalogo, importe, movimiento_id)
             SELECT '{A}', '{0}', 1, id, nombre, 'unidad', 1, 450, precio, 450, '{0}'
               FROM productos WHERE bodega_id = '{A}' AND id = '{3}'",
            Uuid::from_u128(venta),
            QUIEN_A.usuario,
            QUIEN_A.dispositivo,
            Uuid::from_u128(LECHE.id),
        )
    };
    let mut vieja = prueba.directa("mb_tienda").await;
    let mut tx = vieja.begin().await.unwrap();
    fijar(&mut tx, A).await;
    sqlx::raw_sql(AssertSqlSafe(una_leche(0x95)))
        .execute(&mut *tx)
        .await
        .unwrap();
    let migra = PgPoolOptions::new().connect_lazy_with(aparte);
    let (migrada, ()) = tokio::join!(MIGRADOR.run(&migra), async {
        let espera = "SELECT count(*)::text FROM pg_stat_activity
                       WHERE datname = current_database() AND wait_event_type = 'Lock'
                         AND query LIKE '%CREATE TABLE clientes%'";
        for _ in 0..500 {
            if prueba.texto(espera).await == "1" {
                tx.commit().await.unwrap();
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("la migración no esperó a la venta");
    });
    migrada.unwrap();

    // Solo cambió lo que movió esa venta: la bodega y la leche; y hay una venta, su línea y su fila.
    let ahora = prueba.foto_sin_anular().await;
    let quedan = ahora.iter().filter(|fila| foto.contains(fila)).count();
    assert_eq!((ahora.len(), quedan), (foto.len() + 3, foto.len() - 2));

    // El servidor viejo sigue encendido un rato y vende otra igual.
    let mut tx = vieja.begin().await.unwrap();
    fijar(&mut tx, A).await;
    sqlx::raw_sql(AssertSqlSafe(una_leche(0x96)))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let base = &prueba.base;
    for (venta, stock) in [(0x95, 23), (0x96, 24)] {
        assert_eq!(anulada(base, QUIEN_A, venta).await.1[0].stock, stock);
    }
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    let pedida = venta(0x97, &[otro(1700)], fiado(CARMEN));
    let version = prueba.contadores(A).await;
    let queda = fiada(base, QUIEN_A, &pedida).await;
    let espera = debe(&sin_deuda(CARMEN, 1, 1), 1700, pedida.hora, queda.version);
    assert_eq!(queda, espera, "{version}");
}
