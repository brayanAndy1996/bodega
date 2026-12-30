//! Lo que la base debe sostener por sí sola en la lista y al anular (spec 009): páginas desde cualquier
//! venta aunque se diferencien en un microsegundo, lo ajeno con SQL inyectado, y la octava migración
//! con una venta de la 008 a medio guardar.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::hechas::{anulada, pagina, ver};
use comun::productos::LECHE;
use comun::ventas::{PAPA, monto, otro, peso};
use comun::{A, B, QUIEN_A, QUIEN_B, preparar};
use datos::{AlAnular, MIGRADOR};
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

/// 420 ventas de tres días pegadas a la medianoche de Lima, separadas por microsegundos o empatadas, con
/// identificadores de cualquier parte y unas anuladas. Desde cada una, y para cada día, la página
/// siguiente es la que sale de ordenarlas aparte; y siguiendo hasta el final no falta ninguna.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn desde_cualquier_venta_sigue_la_que_toca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    // A los dos lados de cada medianoche, como mucho a 40 microsegundos. Las de B estorban.
    prueba
        .sql(&format!(
            "WITH nuevas AS (
                 INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                     redondeo, total, total_declarado, hora_celular, reloj_celular,
                                     hora, marcas, version)
                 SELECT b, md5(b::text || n)::uuid, u, '{}', 'yape_plin', n, 0, n, n, h, h, h, '{{}}', n
                   FROM (VALUES ('{A}'::uuid, '{}'::uuid, 420), ('{B}', '{}', 60)) AS t (b, u, van),
                        generate_series(1, van) AS n,
                        LATERAL (SELECT (date '2026-03-22' + n % 2) AT TIME ZONE 'UTC'
                                        + interval '5 hours'
                                        + (n * 7919 % 81 - 40) * interval '1 microsecond' AS h) AS en
                 RETURNING bodega_id, id, total)
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', total FROM nuevas",
            QUIEN_A.dispositivo, QUIEN_A.usuario, QUIEN_B.usuario
        ))
        .await;
    // Ordenadas sin la base: la hora en microsegundos y luego el identificador, de mayor a menor.
    let mut todas: Vec<(i64, Uuid, String)> = prueba
        .textos(&format!(
            "SELECT concat_ws('|', (extract(epoch FROM hora) * 1000000)::bigint, id, dia)
               FROM ventas WHERE bodega_id = '{A}'"
        ))
        .await
        .iter()
        .map(|fila| {
            let partes: Vec<&str> = fila.split('|').collect();
            let id = partes[1].parse().unwrap();
            (partes[0].parse().unwrap(), id, partes[2].to_owned())
        })
        .collect();
    todas.sort_by(|a, b| b.cmp(a));
    assert_eq!(todas.len(), 420);
    let empatadas = todas.windows(2).filter(|w| w[0].0 == w[1].0).count();
    assert!(empatadas > 200, "{empatadas}");
    let base = &prueba.base;
    for (hora, id, _) in todas.iter().step_by(7) {
        anulada(base, QUIEN_A, id.as_u128()).await;
        for dia in ["2026-03-21", "2026-03-22", "2026-03-23"] {
            let siguen = todas
                .iter()
                .filter(|v| v.2 == dia && (v.0, v.1) < (*hora, *id));
            let siguen: Vec<Uuid> = siguen.map(|v| v.1).collect();
            let vista = pagina(base, A, Some(dia), Some(*id)).await.unwrap();
            let van: Vec<Uuid> = vista.ventas.iter().map(|v| v.id).collect();
            assert_eq!(van, siguen[..siguen.len().min(50)], "{dia} desde {id}");
            assert_eq!(vista.hay_mas, siguen.len() > 50, "{dia} desde {id}");
        }
    }
    for dia in ["2026-03-21", "2026-03-22", "2026-03-23"] {
        let suyas: Vec<Uuid> = todas.iter().filter(|v| v.2 == dia).map(|v| v.1).collect();
        let (mut vistas, mut ultima) = (Vec::new(), None);
        loop {
            let vista = pagina(base, A, Some(dia), ultima).await.unwrap();
            vistas.extend(vista.ventas.iter().map(|v| v.id));
            ultima = vistas.last().copied();
            assert_eq!(
                vista.suma.ventas + vista.suma.anuladas,
                i64::try_from(suyas.len()).unwrap()
            );
            if !vista.hay_mas {
                break;
            }
        }
        assert_eq!(vistas, suyas, "{dia}");
    }
}

/// Con el rol de tienda y A fijada: anular la venta de B, devolver su movimiento a un producto de A o
/// escribir en B. Y con B fijada no se ve ni se sabe que A anuló.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn con_sql_inyectado_no_se_anula_lo_ajeno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, PAPA, 3_000).await;
    prueba.con_stock(QUIEN_B, PAPA, 3_000).await;
    for (quien, venta) in [(QUIEN_A, 0x91), (QUIEN_B, 0x92)] {
        let lineas = [peso(PAPA.id, 677, 350, 237), otro(305)];
        prueba.sembrar_venta(quien, Some(venta), &lineas).await;
    }
    anulada(&prueba.base, QUIEN_A, 0x91).await;
    let foto = prueba.foto().await;
    let de_b = Uuid::from_u128(0x92);
    let mov_b = format!(
        "SELECT movimiento_id::text FROM venta_lineas WHERE venta_id = '{de_b}' AND numero = 1"
    );
    let mov_b = prueba.texto(&mov_b).await;
    let anular = |bodega: Uuid, usuario: Uuid| {
        format!(
            "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular, version)
             VALUES ('{bodega}', '{de_b}', '{usuario}', '{}', now(), 99)",
            QUIEN_A.dispositivo
        )
    };
    let devolver = |bodega: Uuid, usuario: Uuid| {
        format!(
            "INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, por_kilo, cambio, version,
                                            usuario_id, anula)
             VALUES ('{bodega}', '{}', 'anulacion', true, 677, 99, '{usuario}', '{mov_b}')",
            Uuid::from_u128(PAPA.id)
        )
    };
    let (dueno_a, dueno_b) = (QUIEN_A.usuario, QUIEN_B.usuario);
    for (orden, codigo) in [
        (anular(A, dueno_a), "23503"),
        (anular(B, dueno_b), "42501"),
        (devolver(A, dueno_a), "23503"),
        (devolver(B, dueno_b), "42501"),
    ] {
        let mut tienda = prueba.directa("mb_tienda").await;
        let mut tx = tienda.begin().await.unwrap();
        fijar(&mut tx, A).await;
        let resultado = sqlx::raw_sql(AssertSqlSafe(orden.clone()))
            .execute(&mut *tx)
            .await;
        let Err(sqlx::Error::Database(error)) = resultado else {
            panic!("{orden}: {resultado:?}");
        };
        assert_eq!(error.code().as_deref(), Some(codigo), "{orden}: {error}");
    }
    for (bodega, ve) in [(A, 1_i64), (B, 0)] {
        let mut tienda = prueba.directa("mb_tienda").await;
        let mut tx = tienda.begin().await.unwrap();
        fijar(&mut tx, bodega).await;
        let cuantas = "SELECT count(*) + (SELECT count(anula) FROM movimientos_stock)
                         FROM anulaciones";
        let cuantas: i64 = sqlx::query_scalar(cuantas)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(cuantas, 2 * ve, "{bodega}");
    }
    assert_eq!(prueba.foto().await, foto);
}

/// Se migra mientras el servidor de la 008 tiene una venta a medio guardar. La migración la espera, no
/// cambia nada, aquel servidor sigue vendiendo con sus órdenes de siempre, y lo de antes se anula.
#[sqlx::test(migrations = false)]
async fn migrar_con_una_venta_de_la_008_a_medias(_: PgPoolOptions, conexion: PgConnectOptions) {
    let aparte = conexion.clone();
    let prueba = preparar(conexion);
    MIGRADOR.run_to(7, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    prueba.con_stock(QUIEN_A, PAPA, 3_000).await;
    let lineas = [monto(PAPA.id, 200, 350, 571), otro(305)];
    prueba.sembrar_venta(QUIEN_A, Some(0x91), &lineas).await;
    let foto = prueba.foto_sin_anular().await;
    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;

    // Lo que escribe el servidor de la 008 por una leche, en su orden.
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
                         AND query LIKE '%CREATE TABLE anulaciones%'";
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
        let (hecha, productos) = anulada(base, QUIEN_A, venta).await;
        assert_eq!(hecha.lineas[0].al_anular, AlAnular::Vuelve);
        assert_eq!(productos[0].stock, stock);
    }
    let (_, productos) = anulada(base, QUIEN_A, 0x91).await;
    assert_eq!((productos.len(), productos[0].stock), (1, 3_000));
    assert!(ver(base, A, 0x91).await.unwrap().anulada.is_some());
}
