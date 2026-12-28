//! El panel del administrador (spec 020, ADR 0009 y 0014). Toda ruta de aquí, menos la de entrar, pide
//! [`Administra`], y ninguna responde nada del negocio de una bodega.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{FromRequestParts, Path, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use contratos::{
    BodegaConPagos, BuscarBodegas, CodigoError, DatosActivacion, ErrorApi, IngresoDelPanel,
    ListaDeBodegas, SesionDelPanel,
};
use datos::{Huella, QuienAdministra};
use uuid::Uuid;

use crate::Estado;
use crate::conexion::Conexion;
use crate::fallo::{Fallo, a_tiempo};
use crate::sesion::huella_del_pedido;

/// La sesión del panel que hace el pedido. El token de una bodega no sirve aquí.
#[derive(Clone, Copy)]
pub(crate) struct Administra {
    pub(crate) quien: QuienAdministra,
    pub(crate) huella: Huella,
}

fn sin_sesion() -> Fallo {
    Fallo::from(CodigoError::SesionCerrada).en_el_panel()
}

impl FromRequestParts<Estado> for Administra {
    type Rejection = Fallo;

    async fn from_request_parts(pedido: &mut Parts, estado: &Estado) -> Result<Self, Fallo> {
        let huella = huella_del_pedido(pedido).ok_or_else(sin_sesion)?;
        let quien = a_tiempo(estado.base.sesion_del_panel(&huella)).await?;
        let quien = quien.ok_or_else(sin_sesion)?;
        Ok(Self { quien, huella })
    }
}

/// Entra con usuario, contraseña y el código de la app de códigos.
#[utoipa::path(
    post,
    path = "/v1/panel/sesiones",
    operation_id = "panel_ingresar",
    tag = "panel",
    request_body = IngresoDelPanel,
    responses(
        (status = 201, description = "Sesión abierta", body = SesionDelPanel),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "credenciales_invalidas: no dice cuál de los tres está mal", body = ErrorApi),
        (status = 429, description = "conexion_frenada o demasiados_intentos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ingresar(
    State(estado): State<Estado>,
    conexion: Conexion,
    cuerpo: Result<Json<IngresoDelPanel>, JsonRejection>,
) -> Result<(StatusCode, Json<SesionDelPanel>), Fallo> {
    let Json(ingreso) = cuerpo?;
    let _ = (estado, conexion, ingreso);
    todo!("spec 020, B1")
}

/// Cierra esta sesión del panel.
#[utoipa::path(
    delete,
    path = "/v1/panel/sesiones/actual",
    operation_id = "panel_salir",
    tag = "panel",
    security(("panel" = [])),
    responses(
        (status = 204, description = "Sesión cerrada"),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn salir(
    State(estado): State<Estado>,
    Administra { quien, huella }: Administra,
) -> Result<StatusCode, Fallo> {
    let _ = (estado, quien, huella);
    todo!("spec 020, B1")
}

/// Una página de bodegas. No cambia nada.
///
/// Es POST para que un celular buscado no quede en la dirección, que los servidores de delante anotan.
#[utoipa::path(
    post,
    path = "/v1/panel/bodegas/buscar",
    operation_id = "panel_buscar_bodegas",
    tag = "panel",
    security(("panel" = [])),
    request_body = BuscarBodegas,
    responses(
        (status = 200, description = "Hasta 50", body = ListaDeBodegas),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn buscar(
    State(estado): State<Estado>,
    administra: Result<Administra, Fallo>,
    cuerpo: Result<Json<BuscarBodegas>, JsonRejection>,
) -> Result<Json<ListaDeBodegas>, Fallo> {
    let Json(pedido) = cuerpo?;
    let Administra { quien, huella } = administra?;
    let _ = (estado, quien, huella, pedido);
    todo!("spec 020, B1")
}

/// Una bodega, sus pagos y qué pasa si se activa.
#[utoipa::path(
    get,
    path = "/v1/panel/bodegas/{bodega_id}",
    operation_id = "panel_ver_bodega",
    tag = "panel",
    security(("panel" = [])),
    params(("bodega_id" = Uuid, Path, description = "La bodega")),
    responses(
        (status = 200, description = "La bodega", body = BodegaConPagos),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "bodega_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(estado): State<Estado>,
    administra: Result<Administra, Fallo>,
    bodega: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<BodegaConPagos>, Fallo> {
    let Path(bodega) = bodega?;
    let Administra { quien, huella } = administra?;
    let _ = (estado, quien, huella, bodega);
    todo!("spec 020, B1")
}

/// Anota un pago, cambia el plan y alarga la suscripción. Repetir el mismo pedido no cambia nada.
#[utoipa::path(
    put,
    path = "/v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}",
    operation_id = "panel_activar",
    tag = "panel",
    security(("panel" = [])),
    params(
        ("bodega_id" = Uuid, Path, description = "La bodega"),
        ("activacion_id" = Uuid, Path, description = "Lo crea el panel, uno por cada activación, y es el mismo al repetir")
    ),
    request_body = DatosActivacion,
    responses(
        (status = 200, description = "La bodega como quedó, o como está si ya se había guardado", body = BodegaConPagos),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "bodega_no_existe", body = ErrorApi),
        (status = 409, description = "bodega_cambiada o activacion_ya_guardada", body = ErrorApi),
        (status = 422, description = "meses_invalidos o monto_invalido", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn activar(
    State(estado): State<Estado>,
    administra: Result<Administra, Fallo>,
    ruta: Result<Path<(Uuid, Uuid)>, PathRejection>,
    cuerpo: Result<Json<DatosActivacion>, JsonRejection>,
) -> Result<Json<BodegaConPagos>, Fallo> {
    let Path((bodega, activacion)) = ruta?;
    let Json(datos) = cuerpo?;
    let Administra { quien, huella } = administra?;
    let _ = (estado, quien, huella, bodega, activacion, datos);
    todo!("spec 020, B1")
}

/// Deshace la última activación: vuelven el plan y la fecha de antes. Repetirlo no cambia nada.
#[utoipa::path(
    delete,
    path = "/v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}",
    operation_id = "panel_deshacer",
    tag = "panel",
    security(("panel" = [])),
    params(
        ("bodega_id" = Uuid, Path, description = "La bodega"),
        ("activacion_id" = Uuid, Path, description = "La última sin deshacer")
    ),
    responses(
        (status = 200, description = "La bodega como quedó", body = BodegaConPagos),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "bodega_no_existe o activacion_no_existe", body = ErrorApi),
        (status = 409, description = "bodega_cambiada: hay otra más nueva", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn deshacer(
    State(estado): State<Estado>,
    administra: Result<Administra, Fallo>,
    ruta: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<Json<BodegaConPagos>, Fallo> {
    let Path((bodega, activacion)) = ruta?;
    let Administra { quien, huella } = administra?;
    let _ = (estado, quien, huella, bodega, activacion);
    todo!("spec 020, B1")
}
