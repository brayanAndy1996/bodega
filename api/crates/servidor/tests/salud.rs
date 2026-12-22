//! Sin base de datos, `/v1/salud` dice 503 a tiempo.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::TcpListener;
use std::time::{Duration, Instant};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use contratos::{EstadoBase, Salud};
use datos::Base;
use secrecy::SecretString;
use tower::ServiceExt;

async fn comprobar_503(puerto: u16) {
    let url = |rol| SecretString::from(format!("postgres://{rol}@127.0.0.1:{puerto}/mi_bodega"));
    let base = Base::perezosa(&url("mb_tienda"), &url("mb_plataforma")).unwrap();
    let pedido = Request::get("/v1/salud").body(Body::empty()).unwrap();

    let inicio = Instant::now();
    let respuesta = servidor::rutas(base).oneshot(pedido).await.unwrap();
    assert!(inicio.elapsed() < Duration::from_secs(3));

    assert_eq!(respuesta.status(), StatusCode::SERVICE_UNAVAILABLE);
    let cuerpo = to_bytes(respuesta.into_body(), 1024).await.unwrap();
    let salud: Salud = serde_json::from_slice(&cuerpo).unwrap();
    assert!(matches!(salud.base, EstadoBase::NoResponde));
    assert_eq!(salud.version, "0.1.0");
}

#[tokio::test]
async fn da_503_si_la_base_rechaza_la_conexion() {
    // El puerto queda libre al soltar la escucha: nadie contesta en él.
    let puerto = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    comprobar_503(puerto).await;
}

#[tokio::test]
async fn da_503_si_la_base_no_contesta() {
    // Acepta la conexión y calla, como una base colgada.
    let mudo = TcpListener::bind("127.0.0.1:0").unwrap();
    comprobar_503(mudo.local_addr().unwrap().port()).await;
}
