#![allow(clippy::unwrap_used, clippy::expect_used)]

use datos::Base;
use sqlx::Row;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

const A: Uuid = Uuid::from_u128(0xA);
const B: Uuid = Uuid::from_u128(0xB);

/// Grupo de una sola conexión, para ver qué queda en ella entre transacciones.
async fn como(rol: &str, conexion: &PgConnectOptions) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect_with(conexion.clone().username(rol))
        .await
        .unwrap()
}

struct Prueba {
    base: Base,
    tienda: PgPool,
    plataforma: PgPool,
}

async fn preparar(conexion: PgConnectOptions) -> Prueba {
    let tienda = como("mb_tienda", &conexion).await;
    let plataforma = como("mb_plataforma", &conexion).await;
    for (id, nombre) in [(A, "Bodega inventada A"), (B, "Bodega inventada B")] {
        sqlx::query("INSERT INTO bodegas (id, nombre) VALUES ($1, $2)")
            .bind(id)
            .bind(nombre)
            .execute(&plataforma)
            .await
            .unwrap();
    }
    Prueba {
        base: Base::desde_grupos(tienda.clone(), plataforma.clone()),
        tienda,
        plataforma,
    }
}

async fn visibles(grupo: &PgPool) -> i64 {
    sqlx::query("SELECT count(*) FROM bodegas")
        .fetch_one(grupo)
        .await
        .unwrap()
        .get(0)
}

async fn version(prueba: &Prueba, bodega: Uuid) -> i64 {
    sqlx::query("SELECT version FROM bodegas WHERE id = $1")
        .bind(bodega)
        .fetch_one(&prueba.plataforma)
        .await
        .unwrap()
        .get(0)
}

fn sin_permiso<T>(resultado: Result<T, sqlx::Error>) -> bool {
    matches!(resultado, Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501"))
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn fijada_una_bodega_solo_se_ve_esa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion).await;

    let mut lectura = prueba.base.leer(A).await.unwrap();
    let bodega = lectura.bodega().await.unwrap().unwrap();
    assert_eq!((bodega.id, bodega.version), (A, 0));
    assert_eq!(bodega.nombre, "Bodega inventada A");
    drop(lectura);

    // La misma consulta sin filtro, con la bodega fijada como la fija el envoltorio.
    let mut tx = prueba.tienda.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
        .bind(A.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let filas = sqlx::query("SELECT id FROM bodegas")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let ids: Vec<Uuid> = filas.iter().map(|f| f.get(0)).collect();
    assert_eq!(ids, [A]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn sin_fijar_no_se_ve_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion).await;
    assert_eq!(visibles(&prueba.tienda).await, 0);
    assert_eq!(visibles(&prueba.plataforma).await, 2);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_bodega_fijada_no_sobrevive_a_la_transaccion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion).await;

    let escritura = prueba.base.escribir(A).await.unwrap();
    escritura.confirmar().await.unwrap();
    assert_eq!(visibles(&prueba.tienda).await, 0);

    drop(prueba.base.leer(A).await.unwrap());
    assert_eq!(visibles(&prueba.tienda).await, 0);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn escribir_sube_la_version_en_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion).await;

    let mut escritura = prueba.base.escribir(A).await.unwrap();
    assert_eq!(escritura.bodega().await.unwrap().unwrap().version, 1);
    escritura.confirmar().await.unwrap();
    assert_eq!(version(&prueba, A).await, 1);
    assert_eq!(version(&prueba, B).await, 0);

    // Sin confirmar, no queda nada.
    drop(prueba.base.escribir(A).await.unwrap());
    assert_eq!(version(&prueba, A).await, 1);

    let inexistente = prueba.base.escribir(Uuid::from_u128(0xC)).await;
    assert!(matches!(inexistente, Err(sqlx::Error::RowNotFound)));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ningun_rol_en_ejecucion_puede_borrar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion).await;
    for grupo in [&prueba.tienda, &prueba.plataforma] {
        let borrado = sqlx::query("DELETE FROM bodegas").execute(grupo).await;
        assert!(sin_permiso(borrado));
    }
    assert_eq!(visibles(&prueba.plataforma).await, 2);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn responde_con_los_dos_roles(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion).await;
    assert!(prueba.base.responde().await);
}
