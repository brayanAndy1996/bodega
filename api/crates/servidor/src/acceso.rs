use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{
    BodegaPropia, CambioPin, CodigoError, ErrorApi, Ingreso, Registro, SesionAbierta, Token,
};
use datos::{Alta, Quien, ResultadoAlta};
use dominio::acceso::{Celular, NombreBodega, PinRechazado, revisar_pin_nuevo, tiene_forma_de_pin};
use uuid::Uuid;

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};
use crate::sesion::{Sesion, token_nuevo};

type Abierta = Result<(StatusCode, Json<SesionAbierta>), Fallo>;

fn abierta(token: Token, id: Uuid, nombre: String) -> Json<SesionAbierta> {
    Json(SesionAbierta {
        token,
        bodega: BodegaPropia { id, nombre },
    })
}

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
        (status = 429, description = "demasiados_intentos, conexion_frenada o registros_frenados", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn registrar(
    State(estado): State<Estado>,
    bodega: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<Registro>, JsonRejection>,
) -> Abierta {
    let Path(bodega) = bodega?;
    let Json(pedido) = cuerpo?;
    let nombre = NombreBodega::leer(&pedido.nombre).ok_or(Fallo(CodigoError::NombreInvalido))?;
    let celular = Celular::leer(&pedido.celular).ok_or(Fallo(CodigoError::CelularInvalido))?;
    let pin = pedido.pin.texto();
    revisar_pin_nuevo(pin, &celular).map_err(|rechazo| {
        Fallo(match rechazo {
            PinRechazado::Invalido => CodigoError::PinInvalido,
            PinRechazado::Facil => CodigoError::PinFacil,
        })
    })?;

    let pin_hash = estado.pines.cifrar(pin).await?;
    let (token, huella) = token_nuevo()?;
    let alta = Alta {
        bodega,
        nombre: &nombre,
        celular: &celular,
        pin_hash: &pin_hash,
        dispositivo: pedido.dispositivo,
        huella: &huella,
    };
    let (codigo, nombre) = match a_tiempo(estado.base.dar_de_alta(alta)).await? {
        ResultadoAlta::Creada => (StatusCode::CREATED, nombre.texto().to_owned()),
        // Es el mismo pedido otra vez solo si el celular es de esta bodega y el PIN coincide.
        ResultadoAlta::YaExiste => {
            let ocupado = || Fallo(CodigoError::CelularRegistrado);
            let cuenta = a_tiempo(estado.base.cuenta(&celular))
                .await?
                .filter(|cuenta| cuenta.bodega == bodega)
                .ok_or_else(ocupado)?;
            if !estado.pines.coincide(pin, Some(&cuenta.pin_hash)).await? {
                return Err(ocupado());
            }
            let quien = Quien {
                bodega,
                usuario: cuenta.usuario,
                dispositivo: pedido.dispositivo,
            };
            if !a_tiempo(estado.base.abrir_sesion(quien, &cuenta.pin_hash, &huella)).await? {
                return Err(ocupado());
            }
            (StatusCode::OK, cuenta.nombre_bodega)
        }
    };
    if estado.datos_de_ejemplo {
        a_tiempo(async {
            let mut escritura = estado.base.escribir(bodega).await?;
            escritura.poner_producto_de_ejemplo().await?;
            escritura.confirmar().await
        })
        .await?;
    }
    Ok((codigo, abierta(token, bodega, nombre)))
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
        (status = 429, description = "demasiados_intentos o conexion_frenada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ingresar(
    State(estado): State<Estado>,
    cuerpo: Result<Json<Ingreso>, JsonRejection>,
) -> Abierta {
    let Json(pedido) = cuerpo?;
    let celular = Celular::leer(&pedido.celular).ok_or(Fallo(CodigoError::CelularInvalido))?;
    let pin = pedido.pin.texto();
    if !tiene_forma_de_pin(pin) {
        return Err(Fallo(CodigoError::PinInvalido));
    }

    let cuenta = a_tiempo(estado.base.cuenta(&celular)).await?;
    let guardado = cuenta.as_ref().map(|cuenta| cuenta.pin_hash.as_str());
    let coincide = estado.pines.coincide(pin, guardado).await?;
    let Some(cuenta) = cuenta.filter(|_| coincide) else {
        return Err(Fallo(CodigoError::CredencialesInvalidas));
    };
    let (token, huella) = token_nuevo()?;
    let quien = Quien {
        bodega: cuenta.bodega,
        usuario: cuenta.usuario,
        dispositivo: pedido.dispositivo,
    };
    if !a_tiempo(estado.base.abrir_sesion(quien, &cuenta.pin_hash, &huella)).await? {
        return Err(Fallo(CodigoError::CredencialesInvalidas));
    }
    let respuesta = abierta(token, cuenta.bodega, cuenta.nombre_bodega);
    Ok((StatusCode::CREATED, respuesta))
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
pub async fn salir(State(estado): State<Estado>, sesion: Sesion) -> Result<StatusCode, Fallo> {
    a_tiempo(estado.base.cerrar_sesion(&sesion.huella, "salir")).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Cambia el PIN de quien hace el pedido y cierra sus otras sesiones.
#[utoipa::path(
    put,
    path = "/v1/pin",
    operation_id = "cambiar_pin",
    tag = "acceso",
    security(("sesion" = [])),
    request_body = CambioPin,
    responses(
        (status = 204, description = "PIN cambiado; esta sesión sigue abierta"),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "pin_actual_errado", body = ErrorApi),
        (status = 422, description = "pin_invalido, pin_facil o pin_igual", body = ErrorApi),
        (status = 429, description = "demasiados_intentos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn cambiar_pin() -> StatusCode {
    todo!()
}
