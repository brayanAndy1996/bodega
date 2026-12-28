//! Ataque a las funciones que mueven el stock (spec 005, tarea A1), la deuda (spec 010, CA-10) y la
//! suscripción (spec 020, CA-8): lo que podría hacer quien logre inyectar SQL con uno de los dos
//! roles del servidor.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{CARMEN, JULIO};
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

/// `mover_deuda` tampoco: con una tabla suya, quien inyecte SQL borraría lo que alguien debe sin
/// dejar fila en su cuenta. La tabla lleva todo lo que lee la función de la 011: lo que lo impide es el
/// permiso, y no una columna que falta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_nadie_mueve_una_deuda_con_una_tabla_propia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (quien, cliente) in [(QUIEN_A, CARMEN), (QUIEN_B, JULIO)] {
        prueba.sembrar_cliente(quien, cliente).await;
        prueba
            .sembrar_fiado(quien, 0x91, cliente, 1700, 1_700_000_000_000)
            .await;
    }
    let antes = prueba.clientes().await;
    assert_eq!(
        antes,
        [
            "a|c1|Sra. Carmen|987654321|1700|2|1",
            "b|c3|Don Julio|912345678|1700|2|1"
        ]
    );
    let mut lograron = Vec::new();
    for rol in ["mb_tienda", "mb_plataforma"] {
        let mut intruso = prueba.directa(rol).await;
        for (bodega, cliente) in [(A, CARMEN), (B, JULIO)] {
            let ataque = format!(
                "BEGIN;
                 SELECT set_config('app.bodega_id', '{A}', true);
                 CREATE TEMP TABLE falso (bodega_id uuid, cliente_id uuid, cambio bigint,
                                          version bigint, hora timestamptz, tipo text, id uuid,
                                          venta_id uuid, medio text, de_pago uuid, anula uuid)
                                          ON COMMIT DROP;
                 CREATE TRIGGER falso AFTER INSERT ON falso
                     FOR EACH ROW EXECUTE FUNCTION public.mover_deuda();
                 INSERT INTO falso VALUES ('{bodega}', '{}', -1700, 99, now(), 'fiado');
                 COMMIT;",
                uuid::Uuid::from_u128(cliente.id)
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
        (lograron, prueba.clientes().await),
        (Vec::new(), antes),
        "movieron la deuda sin pasar por la cuenta"
    );
}

/// Spec 020, CA-8: con `mover_suscripcion` en una tabla suya, quien inyecte SQL se activaría la bodega
/// sin dejar fila en el libro. Con la que copia lo de antes no movería nada, pero tampoco le toca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_nadie_mueve_una_suscripcion_con_una_tabla_propia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let planes = "SELECT concat_ws('|', id, plan, coalesce(pago_hasta::text, '-')) FROM bodegas
                   ORDER BY 1";
    let antes = prueba.textos(planes).await;
    assert_eq!(antes, [A, B].map(|id| format!("{id}|negocio|-")));
    let mut lograron = Vec::new();
    for rol in ["mb_tienda", "mb_plataforma"] {
        let mut intruso = prueba.directa(rol).await;
        for (bodega, momento, funcion) in [
            (A, "AFTER", "mover_suscripcion"),
            (B, "AFTER", "mover_suscripcion"),
            (A, "BEFORE", "mover_suscripcion"),
            (A, "BEFORE", "pagos_suscripcion_antes"),
        ] {
            // Dice bien cómo está la bodega: solo la frena el permiso.
            let ataque = format!(
                "BEGIN;
                 SELECT set_config('app.bodega_id', '{A}', true);
                 CREATE TEMP TABLE falso (bodega_id uuid, plan text, hasta timestamptz,
                                          plan_antes text, hasta_antes timestamptz) ON COMMIT DROP;
                 CREATE TRIGGER falso {momento} INSERT ON falso
                     FOR EACH ROW EXECUTE FUNCTION public.{funcion}();
                 INSERT INTO falso
                 VALUES ('{bodega}', 'basico', now() + interval '9 years', 'negocio', NULL);
                 COMMIT;"
            );
            let resultado = sqlx::raw_sql(AssertSqlSafe(ataque))
                .execute(&mut intruso)
                .await;
            if resultado.is_ok() {
                let en = &bodega.to_string()[35..];
                lograron.push(format!("{rol} en {en}, {momento} {funcion}"));
            }
            sqlx::raw_sql("ROLLBACK")
                .execute(&mut intruso)
                .await
                .unwrap();
        }
    }
    assert_eq!(
        (lograron, prueba.textos(planes).await),
        (Vec::new(), antes),
        "movieron la suscripción sin pasar por su libro"
    );
}
