//! Con la base en marcha, `/v1/salud` dice 200.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use comun::{CLAVE, Prueba};
use contratos::{EstadoBase, Salud};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tower::ServiceExt;

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn da_200_si_la_base_responde(_: PgPoolOptions, conexion: PgConnectOptions) {
    let servidor = Prueba::nueva(conexion).servidor(CLAVE, false);
    let pedido = Request::get("/v1/salud").body(Body::empty()).unwrap();

    let respuesta = servidor.oneshot(pedido).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::OK);
    let cuerpo = to_bytes(respuesta.into_body(), 1024).await.unwrap();
    assert_eq!(&cuerpo[..], br#"{"base":"responde","version":"0.1.0"}"#);
    let salud: Salud = serde_json::from_slice(&cuerpo).unwrap();
    assert!(matches!(salud.base, EstadoBase::Responde));
}
