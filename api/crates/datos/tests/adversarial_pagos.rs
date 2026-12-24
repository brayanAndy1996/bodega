//! Lo que la base sostiene por sí sola con los pagos (spec 011) cuando nadie toma el candado de la bodega:
//! dos sesiones con SQL directo a la vez, varias filas en una sola orden en el orden que convenga, y la
//! décima migración con un fiado de la 010 a medio guardar.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::clientes::{CARMEN, JULIO, LUCIA};
use comun::hechas::{HORA, anulada};
use comun::pagos::{pagado, pago, pago_anulado};
use comun::{A, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::MIGRADOR;
use dominio::ventas::Medio::{Efectivo, YapePlin};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

/// Los valores de una fila del libro de A, de la persona de siempre y su celular.
fn fila(id: u128, cliente: u128, tipo: &str, de: &str, cambio: i64) -> String {
    let (medio, de_pago, anula) = match tipo {
        "pago" => (format!("'{de}'"), "NULL".to_owned(), "NULL".to_owned()),
        "redondeo" => ("NULL".to_owned(), de.to_owned(), "NULL".to_owned()),
        _ => ("NULL".to_owned(), "NULL".to_owned(), de.to_owned()),
    };
    format!(
        "('{A}'::uuid, '{}'::uuid, '{}'::uuid, '{tipo}', {medio}, {de_pago}::uuid, {anula}::uuid,
          {cambio}, now(), 50, '{}'::uuid, '{}'::uuid)",
        Uuid::from_u128(id),
        Uuid::from_u128(cliente),
        QUIEN_A.usuario,
        QUIEN_A.dispositivo,
    )
}

fn agregar(filas: &[String]) -> String {
    format!(
        "INSERT INTO movimientos_cuenta (bodega_id, id, cliente_id, tipo, medio, de_pago, anula, cambio,
                                         hora, version, usuario_id, dispositivo)
         VALUES {}",
        filas.join(", ")
    )
}

fn que(id: u128) -> String {
    format!("'{}'", Uuid::from_u128(id))
}

/// El código con que la base rechazó la orden, o `None` si entró.
async fn hacer(conexion: &mut PgConnection, orden: String) -> Option<String> {
    match sqlx::raw_sql(AssertSqlSafe(orden)).execute(conexion).await {
        Ok(_) => None,
        Err(sqlx::Error::Database(e)) => Some(e.code().unwrap().into_owned()),
        Err(otro) => panic!("{otro:?}"),
    }
}

async fn fijar(conexion: &mut PgConnection) {
    let orden = format!("SELECT set_config('app.bodega_id', '{A}', true)");
    assert_eq!(hacer(conexion, orden).await, None);
}

/// El identificador del fiado de esa venta, entre comillas.
async fn su_fiado(prueba: &Prueba, venta: u128) -> String {
    let venta = que(venta);
    let consulta =
        format!("SELECT quote_literal(id) FROM movimientos_cuenta WHERE venta_id = {venta}");
    prueba.texto(&consulta).await
}

/// Dos sesiones de `mb_tienda` a la vez, sin el candado que toma el servidor. La segunda espera a la
/// primera y se rechaza: ni entre las dos se paga más que la deuda, ni se redondea una cuenta que ya no
/// queda en cero, ni se devuelve dos veces lo mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn sin_el_candado_dos_sesiones_tampoco_restan_de_mas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 2_003, HORA)
        .await;
    let uno = pago(0x71, CARMEN, 100, Efectivo);
    prueba.sembrar_pago(QUIEN_A, uno, 0, HORA).await;
    let foto = prueba.foto().await;
    // Debe 19.03.
    let paga = |id: u128, cambio: i64| fila(id, CARMEN.id, "pago", "efectivo", cambio);
    let vuelve =
        |id: u128, de: u128, cambio: i64| fila(id, CARMEN.id, "anulacion", &que(de), cambio);
    let redondeo = fila(0x7B, CARMEN.id, "redondeo", &que(0x7A), -3);
    for (caso, primera, segunda, codigo) in [
        (
            "dos pagos que juntos pasan",
            vec![paga(0x79, -1_500)],
            vec![paga(0x7A, -1_500)],
            Some("P0001"),
        ),
        (
            "todo, dos veces",
            vec![paga(0x79, -1_900)],
            vec![paga(0x7A, -1_900), redondeo.clone()],
            Some("P0001"),
        ),
        (
            "redondear mientras vuelve otro pago",
            vec![vuelve(0x79, 0x71, 100)],
            vec![paga(0x7A, -1_900), redondeo],
            Some("P0001"),
        ),
        (
            "anular lo mismo",
            vec![vuelve(0x79, 0x71, 100)],
            vec![vuelve(0x7A, 0x71, 100)],
            Some("23505"),
        ),
        (
            "el mismo pago",
            vec![paga(0x79, -500)],
            vec![paga(0x79, -500)],
            Some("23505"),
        ),
        (
            "dos que caben",
            vec![paga(0x79, -500)],
            vec![paga(0x7A, -500)],
            None,
        ),
    ] {
        let mut a = prueba.directa("mb_tienda").await;
        let mut b = prueba.directa("mb_tienda").await;
        let (mut a, mut b) = (a.begin().await.unwrap(), b.begin().await.unwrap());
        fijar(&mut a).await;
        fijar(&mut b).await;
        assert_eq!(hacer(&mut a, agregar(&primera)).await, None, "{caso}");
        let (salio, ()) = tokio::join!(hacer(&mut b, agregar(&segunda)), async {
            let espera = "SELECT count(*)::text FROM pg_stat_activity
                           WHERE datname = current_database() AND wait_event_type = 'Lock'";
            for _ in 0..500 {
                if prueba.texto(espera).await == "1" {
                    a.commit().await.unwrap();
                    return;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            panic!("{caso}: la segunda no esperó a la primera");
        });
        assert_eq!(salio.as_deref(), codigo, "{caso}");
        b.rollback().await.unwrap();
        // Entró solo la primera; se quita para el caso que sigue.
        let deuda =
            "SELECT (deuda = (SELECT sum(cambio) FROM movimientos_cuenta))::text FROM clientes";
        assert_eq!(prueba.texto(deuda).await, "true", "{caso}");
        prueba
            .sql(
                "WITH fuera AS (DELETE FROM movimientos_cuenta WHERE version = 50 RETURNING cambio)
                 UPDATE clientes SET deuda = deuda - (SELECT sum(cambio) FROM fuera),
                        version = (SELECT max(version) FROM movimientos_cuenta WHERE version < 50),
                        ultima_vez = (SELECT max(hora) FROM movimientos_cuenta WHERE version < 50)",
            )
            .await;
        assert_eq!(prueba.foto().await, foto, "{caso}");
    }
}

/// Varias filas en una sola orden: cuando la base revisa la primera, las demás ya están en la tabla. Ni así
/// se redondea antes de pagar, se paga lo que todavía no se debe, se devuelve dos veces o se toca a
/// alguien de otra bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn varias_filas_en_una_sola_orden_no_se_ayudan_entre_si(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (quien, cliente) in [(QUIEN_A, CARMEN), (QUIEN_A, LUCIA), (QUIEN_B, JULIO)] {
        prueba.sembrar_cliente(quien, cliente).await;
    }
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 2_003, HORA)
        .await;
    prueba.sembrar_fiado(QUIEN_A, 0x92, LUCIA, 3, HORA).await;
    prueba.sembrar_fiado(QUIEN_B, 0x93, JULIO, 900, HORA).await;
    let ajeno = pago(0x73, JULIO, 100, YapePlin);
    prueba.sembrar_pago(QUIEN_B, ajeno, 0, HORA).await;
    let (el_91, el_93) = (su_fiado(&prueba, 0x91).await, su_fiado(&prueba, 0x93).await);
    let foto = prueba.foto().await;
    let c = CARMEN.id;
    let todo = || fila(0x79, c, "pago", "efectivo", -2_000);
    let redondeo = |cliente: u128| fila(0x7A, cliente, "redondeo", &que(0x79), -3);
    for (caso, filas) in [
        ("el redondeo antes que su pago", vec![redondeo(c), todo()]),
        (
            "el redondeo a la cuenta de otra persona",
            vec![todo(), redondeo(LUCIA.id)],
        ),
        (
            "devolver el pago antes de anotarlo no deja pagar más",
            vec![
                fila(0x79, c, "pago", "yape_plin", -2_010),
                fila(0x7A, c, "anulacion", &que(0x79), 2_010),
            ],
        ),
        (
            "un pago que se redondea dos veces",
            vec![
                todo(),
                redondeo(c),
                fila(0x7B, c, "redondeo", &que(0x79), -3),
            ],
        ),
        (
            "devolver dos veces el fiado",
            vec![
                fila(0x79, c, "anulacion", &el_91, -2_003),
                fila(0x7A, c, "anulacion", &el_91, -2_003),
            ],
        ),
        (
            "devolver lo que devuelve",
            vec![
                fila(0x79, c, "anulacion", &que(0x7A), -2_003),
                fila(0x7A, c, "anulacion", &que(0x79), 2_003),
            ],
        ),
        (
            "una fila que se devuelve a sí misma",
            vec![fila(0x79, c, "anulacion", &que(0x79), -2_003)],
        ),
        (
            "el pago de otra bodega",
            vec![fila(0x79, c, "anulacion", &que(0x73), 100)],
        ),
        (
            "el fiado de otra bodega",
            vec![fila(0x79, c, "anulacion", &el_93, -900)],
        ),
        (
            "un pago de la gente de otra bodega",
            vec![fila(0x79, JULIO.id, "pago", "yape_plin", -100)],
        ),
        (
            "el mayor número que hay",
            vec![fila(0x79, c, "pago", "yape_plin", -i64::MAX)],
        ),
    ] {
        let mut tienda = prueba.directa("mb_tienda").await;
        let mut tx = tienda.begin().await.unwrap();
        fijar(&mut tx).await;
        let salio = hacer(&mut tx, agregar(&filas)).await;
        assert!(
            matches!(salio.as_deref(), Some("P0001" | "23503" | "23505")),
            "{caso}: {salio:?}"
        );
        tx.rollback().await.unwrap();
    }
    assert_eq!(prueba.foto().await, foto);
}

/// Se migra mientras el servidor de la 010 tiene un fiado a medio guardar. La migración lo espera, y aquel
/// servidor sigue fiando con sus órdenes de siempre; después los dos fiados se pagan y se anulan.
#[sqlx::test(migrations = false)]
async fn migrar_con_un_fiado_de_la_010_a_medias(_: PgPoolOptions, conexion: PgConnectOptions) {
    let aparte = conexion.clone();
    let prueba = preparar(conexion);
    MIGRADOR.run_to(9, &prueba.admin).await.unwrap();
    prueba.abrir().await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    // Lo que escribe el servidor de la 010, en su orden: 5.03 a Carmen.
    let fia = |venta: u128| {
        format!(
            "UPDATE bodegas SET version = version + 1 WHERE id = '{A}';
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, cliente_id, monto_exacto,
                                 redondeo, total, total_declarado, hora_celular, reloj_celular, hora,
                                 marcas, version)
             SELECT id, {0}, '{1}', '{2}', 'fiado', {3}, 503, 0, 503, 503, now(), now(), now(), '{{}}',
                    version FROM bodegas WHERE id = '{A}';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             VALUES ('{A}', {0}, 1, 'Otro monto', 'otro', 503);
             INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, venta_id, cambio, hora, version,
                                             usuario_id)
             SELECT bodega_id, cliente_id, 'fiado', id, total, hora, version, usuario_id
               FROM ventas WHERE id = {0}",
            que(venta),
            QUIEN_A.usuario,
            QUIEN_A.dispositivo,
            que(CARMEN.id),
        )
    };
    let mut vieja = prueba.directa("mb_tienda").await;
    let mut tx = vieja.begin().await.unwrap();
    fijar(&mut tx).await;
    assert_eq!(hacer(&mut tx, fia(0x91)).await, None);
    let migra = PgPoolOptions::new().connect_lazy_with(aparte);
    let (migrada, ()) = tokio::join!(MIGRADOR.run(&migra), async {
        let espera = "SELECT count(*)::text FROM pg_stat_activity
                       WHERE datname = current_database() AND wait_event_type = 'Lock'
                         AND query LIKE '%ALTER TABLE movimientos_cuenta%'";
        for _ in 0..500 {
            if prueba.texto(espera).await == "1" {
                tx.commit().await.unwrap();
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("la migración no esperó al fiado");
    });
    migrada.unwrap();
    let mut tx = vieja.begin().await.unwrap();
    fijar(&mut tx).await;
    assert_eq!(hacer(&mut tx, fia(0x92)).await, None);
    tx.commit().await.unwrap();

    // 10.06: paga 10.00 y se le perdonan 0.06. Anular el primero quita ese redondeo.
    let base = &prueba.base;
    let (fila, queda) = pagado(base, QUIEN_A, pago(0x71, CARMEN, 1_000, Efectivo)).await;
    assert_eq!((fila.redondeo, queda.deuda), (6, 0));
    let deuda = "SELECT deuda::text FROM clientes";
    anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(prueba.texto(deuda).await, "-497");
    let (_, queda) = pago_anulado(base, QUIEN_A, 0x71).await;
    assert_eq!(queda.deuda, 503);
    anulada(base, QUIEN_A, 0x92).await;
    assert_eq!(prueba.texto(deuda).await, "0");
}
