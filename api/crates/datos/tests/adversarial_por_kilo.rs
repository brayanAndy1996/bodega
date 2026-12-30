//! Lo que la base debe parar por sí sola al vender por kilo, por monto y «Otro monto», y la séptima
//! migración con una venta de la 006 a medio guardar (spec 008, CA-10 y CA-12).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::productos::{LECHE, PAN, Pedido, bajar};
use comun::ventas::{PAPA, YAPE, monto, otro, peso, vender, vendida, venta};
use comun::{A, B, QUIEN_A, QUIEN_B, preparar};
use datos::{MIGRADOR, Vendido};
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

/// Con el rol de tienda y la bodega A fijada: signos que se compensan, números que se desbordan,
/// productos, ventas y movimientos de B, y cambiar una pesada ya guardada para que parezca otra cosa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_base_para_lo_ajeno_y_lo_negativo_por_kilo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const YUCA: Pedido = Pedido {
        id: 0x88,
        nombre: "Yuca ajena",
        ..PAPA
    };
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, PAPA, 3_000).await;
    prueba.con_stock(QUIEN_B, YUCA, 3_000).await;
    let de_a = [peso(PAPA.id, 677, 350, 237), otro(305)];
    prueba.sembrar_venta(QUIEN_A, Some(0x91), &de_a).await;
    let de_b = [monto(YUCA.id, 200, 350, 571)];
    prueba.sembrar_venta(QUIEN_B, Some(0x92), &de_b).await;
    let foto = prueba.foto().await;

    let [papa, yuca, de_a, de_b] = [PAPA.id, YUCA.id, 0x91, 0x92].map(Uuid::from_u128);
    let suelto = |bodega: Uuid| {
        format!(
            "SELECT movimiento_id::text FROM venta_lineas WHERE bodega_id = '{bodega}' AND numero = 1"
        )
    };
    let [mov_a, mov_b] = [
        prueba.texto(&suelto(A)).await,
        prueba.texto(&suelto(B)).await,
    ];
    let linea = |bodega: Uuid, venta: Uuid, datos: String| {
        format!(
            "INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, producto_id, modo,
                                       cantidad, precio, importe, movimiento_id)
             VALUES ('{bodega}', '{venta}', 3, 'x', {datos})"
        )
    };
    let nuestra = |datos: &str| linea(A, de_a, format!("'{papa}', {datos}, NULL"));
    let i64_max = i64::MAX;
    // 42501: sin permiso; 23505: ya hay uno; 23514: no cumple una regla; 23503: no existe;
    // 22003: no cabe.
    for (orden, codigo) in [
        (nuestra("'peso', 677, 350, 237"), ""),
        (nuestra("'monto', 571, 350, 200"), ""),
        // Menos por menos es más, y un monto siempre da 1 gramo aunque el precio sea negativo.
        (nuestra("'peso', -677, -350, 237"), "23514"),
        (nuestra("'unidad', -2, -350, 700"), "23514"),
        (nuestra("'monto', 1, -350, 200"), "23514"),
        (nuestra("'monto', 571, 350, -200"), "23514"),
        // Más caro que lo más caro, aunque la cuenta salga.
        (nuestra("'monto', 1000, 10000000, 9999999"), "23514"),
        (nuestra("'monto', 1000, 9999999, 9999999"), ""),
        (nuestra("'peso', 1, 10000000, 10000"), "23514"),
        // Lo que se desborda no pasa por no poder contarse.
        (nuestra(&format!("'peso', {i64_max}, 350, 237")), "23514"),
        (nuestra(&format!("'monto', 571, 350, {i64_max}")), "23514"),
        (nuestra(&format!("'peso', 677, {i64_max}, 237")), "22003"),
        // De B: su producto, su venta, su bodega y su movimiento.
        (
            linea(A, de_a, format!("'{yuca}', 'peso', 677, 350, 237, NULL")),
            "23503",
        ),
        (
            linea(A, de_a, format!("'{yuca}', 'monto', 571, 350, 200, NULL")),
            "23503",
        ),
        (
            linea(A, de_b, format!("'{papa}', 'peso', 677, 350, 237, NULL")),
            "23503",
        ),
        (
            linea(A, de_b, "NULL, 'otro', NULL, NULL, 305, NULL".to_owned()),
            "23503",
        ),
        (
            linea(B, de_b, "NULL, 'otro', NULL, NULL, 305, NULL".to_owned()),
            "42501",
        ),
        (
            linea(
                A,
                de_a,
                format!("'{papa}', 'monto', 571, 350, 200, '{mov_b}'"),
            ),
            "23503",
        ),
        // El movimiento de otra pesada, para que esta no descuente nada.
        (
            linea(
                A,
                de_a,
                format!("'{papa}', 'peso', 677, 350, 237, '{mov_a}'"),
            ),
            "23505",
        ),
        // Volver «Otro monto» una pesada, o borrarla.
        (
            "UPDATE venta_lineas SET modo = 'otro', producto_id = NULL, cantidad = NULL,
                                     precio = NULL, precio_catalogo = NULL, movimiento_id = NULL"
                .to_owned(),
            "42501",
        ),
        (
            "UPDATE movimientos_stock SET cambio = 0".to_owned(),
            "42501",
        ),
        (
            format!(
                "{} ON CONFLICT (bodega_id, venta_id, numero) DO UPDATE SET importe = 1",
                nuestra("'peso', 677, 350, 237")
            ),
            "42501",
        ),
        (
            "ALTER TABLE venta_lineas DROP CONSTRAINT venta_lineas_cuenta_check".to_owned(),
            "42501",
        ),
        (
            "SET LOCAL session_replication_role = replica".to_owned(),
            "42501",
        ),
    ] {
        let mut tienda = prueba.directa("mb_tienda").await;
        let mut tx = tienda.begin().await.unwrap();
        fijar(&mut tx, A).await;
        let resultado = sqlx::raw_sql(AssertSqlSafe(orden.clone()))
            .execute(&mut *tx)
            .await;
        let dio = match &resultado {
            Ok(_) => String::new(),
            Err(sqlx::Error::Database(e)) => e.code().unwrap().into_owned(),
            Err(otro) => panic!("{orden}: {otro}"),
        };
        assert_eq!(dio, codigo, "{orden}: {resultado:?}");
        tx.rollback().await.unwrap();
    }
    assert_eq!(prueba.foto().await, foto);
}

/// Se migra mientras el servidor de la 006 tiene una venta a medio guardar, con líneas en los topes
/// de entonces y sobre productos que cambiaron de forma. La migración espera, la venta queda, nada de
/// lo guardado cambia y las viejas se siguen reconociendo.
#[sqlx::test(migrations = false)]
async fn migrar_con_una_venta_de_la_006_a_medias(_: PgPoolOptions, conexion: PgConnectOptions) {
    let aparte = conexion.clone();
    let prueba = preparar(conexion);
    MIGRADOR.run_to(6, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_A, PAPA, 3_000).await;
    // Lo más chico, lo más caro y lo más que se podía llevar; y 200 líneas, unas de papa por unidad.
    for (v, lineas) in [
        (0x91, vec![(PAN.id, 1, 1)]),
        (0x92, vec![(LECHE.id, 1, 9_999_999), (LECHE.id, 9_999, 1)]),
        (0x93, vec![(LECHE.id, 9_999, 10_000)]),
        (0x94, [[(PAN.id, 1, 30), (PAPA.id, 9_999, 4)]; 100].concat()),
    ] {
        prueba.sembrar_venta(QUIEN_A, Some(v), &lineas).await;
    }
    let foto = prueba.foto_sin_anular().await;
    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;

    // El servidor de la 006 ya guardó la línea y todavía no confirma.
    let mut vieja = prueba.directa("mb_tienda").await;
    let mut tx = vieja.begin().await.unwrap();
    fijar(&mut tx, A).await;
    let a_medias = format!(
        "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo,
                             total, total_declarado, hora_celular, reloj_celular, hora, marcas,
                             version)
         SELECT bodega_id, '{0}', usuario_id, dispositivo, 'yape_plin', 360, 0, 360, 360,
                hora_celular, reloj_celular, hora, ARRAY['forma_cambiada'], version
           FROM ventas WHERE id = '{1}';
         INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad,
                                   precio, importe)
         VALUES ('{A}', '{0}', 1, '{2}', 'Papa de antes', 'unidad', 3, 120, 360)",
        Uuid::from_u128(0x95),
        Uuid::from_u128(0x91),
        Uuid::from_u128(PAPA.id),
    );
    sqlx::raw_sql(AssertSqlSafe(a_medias))
        .execute(&mut *tx)
        .await
        .unwrap();
    let migra = PgPoolOptions::new().connect_lazy_with(aparte);
    let (migrada, ()) = tokio::join!(MIGRADOR.run(&migra), async {
        let espera = "SELECT count(*)::text FROM pg_stat_activity
                       WHERE datname = current_database() AND wait_event_type = 'Lock'
                         AND query LIKE '%ALTER TABLE venta_lineas%'";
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

    let mut ahora = prueba.foto_sin_anular().await;
    let nuevas = ahora.len() - foto.len();
    ahora.retain(|fila| foto.contains(fila));
    assert_eq!((ahora, nuevas), (foto, 2));
    let de_antes = "a|95|1|66|Papa de antes|unidad|3|120|-|360|-|-".to_owned();
    assert!(prueba.lineas().await.contains(&de_antes));
    let base = &prueba.base;
    // La vieja de 200 líneas, la última que llegó, se reconoce; y en gramos sería otra.
    let hora = "round(extract(epoch FROM v.hora_celular) * 1000)::bigint";
    let hora = prueba.de_las_ventas(A, hora).await[4].parse().unwrap();
    let mut en_papas = venta(
        0x94,
        &[[(PAN.id, 1, 30), (PAPA.id, 9_999, 4)]; 100].concat(),
        YAPE,
    );
    en_papas.hora = hora;
    let repetida = vender(base, QUIEN_A, &en_papas).await;
    assert!(matches!(repetida, Vendido::Repetida { .. }), "{repetida:?}");
    let mut en_gramos = venta(
        0x94,
        &[[peso(PAN.id, 1, 30_000, 30), peso(PAPA.id, 9_999, 4, 40)]; 100].concat(),
        YAPE,
    );
    en_gramos.hora = hora;
    let otra = vender(base, QUIEN_A, &en_gramos).await;
    assert_eq!(otra, Vendido::YaGuardada);
    // La papa sigue en 3 kilos: ninguna de las viejas la movió. Ahora sí.
    let lineas = [monto(PAPA.id, 200, 350, 571)];
    vendida(base, QUIEN_A, &venta(0x96, &lineas, YAPE)).await;
    let (productos, _) = bajar(base, A, 0).await;
    let papa = productos.iter().find(|p| p.nombre == PAPA.nombre).unwrap();
    assert_eq!((papa.stock, papa.contado), (2_429, true));
}
