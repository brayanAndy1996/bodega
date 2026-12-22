use axum::http::StatusCode;
use contratos::{ErrorApi, Ingreso, Registro, SesionAbierta};
use uuid::Uuid;

/// Registra una bodega con su dueño y abre su primera sesión.
///
/// Repetir el mismo pedido no crea otra bodega: abre una sesión de la que ya existe.
#[utoipa::path(
    put,
    path = "/v1/bodegas/{bodega_id}",
    operation_id = "registrar_bodega",
    tag = "acceso",
    params(("bodega_id" = Uuid, Path, description = "Lo crea la app")),
    request_body = Registro,
    responses(
        (status = 200, description = "Ya estaba registrada con estos datos", body = SesionAbierta),
        (status = 201, description = "Bodega creada", body = SesionAbierta),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 409, description = "celular_registrado", body = ErrorApi),
        (status = 422, description = "nombre_invalido, celular_invalido, pin_invalido o pin_facil", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn registrar() -> StatusCode {
    todo!()
}

/// Entra con celular y PIN.
#[utoipa::path(
    post,
    path = "/v1/sesiones",
    operation_id = "ingresar",
    tag = "acceso",
    request_body = Ingreso,
    responses(
        (status = 201, description = "Sesión abierta", body = SesionAbierta),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "credenciales_invalidas", body = ErrorApi),
        (status = 422, description = "celular_invalido o pin_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ingresar() -> StatusCode {
    todo!()
}

/// Cierra la sesión que hace el pedido.
#[utoipa::path(
    delete,
    path = "/v1/sesiones/actual",
    operation_id = "salir",
    tag = "acceso",
    security(("sesion" = [])),
    responses(
        (status = 204, description = "Sesión cerrada"),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn salir() -> StatusCode {
    todo!()
}
