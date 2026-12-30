//! Crear un PIN nuevo con el código que dio el administrador o, a un vendedor, su dueño (spec 021 y 023,
//! RF-100 y RF-106; ADR 0015 y 0017).

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use contratos::{BodegaPropia, CodigoError, ErrorApi, PinConCodigo, PinCreado, TopeDeCelulares};
use datos::{Quien, Restablecer, Restablecido};
use dominio::acceso::{Celular, revisar_pin_nuevo};
use dominio::celulares::Modelo;
use uuid::Uuid;

use crate::Estado;
use crate::acceso::{el_rol, pin_rechazado, terminar};
use crate::conexion::Conexion;
use crate::fallo::{Fallo, a_tiempo};
use crate::intentos::Prueba;
use crate::pines::{Espera, limite_de_espera};
use crate::sesion::token_nuevo;

/// Crea un PIN nuevo con el código que dio el administrador o, a un vendedor, su dueño, y abre una sesión.
///
/// Cierra las demás sesiones de esa persona. El código sirve una vez.
#[utoipa::path(
    post,
    path = "/v1/pin/olvidado",
    operation_id = "crear_pin_con_codigo",
    tag = "acceso",
    request_body = PinConCodigo,
    responses(
        (status = 201, description = "PIN creado y sesión abierta", body = PinCreado),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "codigo_de_pin_errado: no dice si hay cuenta, si hay código ni si venció", body = ErrorApi),
        (status = 409, description = "tope_de_celulares, solo a un vendedor y sin lista. El código sigue sirviendo", body = TopeDeCelulares),
        (status = 422, description = "celular_invalido, pin_invalido o pin_facil", body = ErrorApi),
        (status = 429, description = "conexion_frenada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn crear(
    State(estado): State<Estado>,
    conexion: Conexion,
    cuerpo: Result<Json<PinConCodigo>, JsonRejection>,
) -> Result<(StatusCode, Json<PinCreado>), Fallo> {
    let Json(pedido) = cuerpo?;
    let celular = Celular::leer(&pedido.celular).ok_or(CodigoError::CelularInvalido)?;
    revisar_pin_nuevo(pedido.nuevo.texto(), &celular).map_err(pin_rechazado)?;
    let espera = Espera {
        // Solo llega a cifrar quien trae un código bueno: un extraño no gasta este turno.
        reservado: true,
        limite: limite_de_espera(),
    };
    let fila = estado.filas.de_conexion(&conexion, false, espera.limite);
    let fila = vec![fila.await?];
    let mut creado = None;
    let usar = async {
        creado = usar_codigo(&estado, &pedido, &celular, espera).await?;
        Ok(creado.is_some())
    };
    // El error cuenta solo en la conexión: si contara en el número, un extraño lo bloquearía.
    let contadores = [estado.intentos.de_conexion(&conexion)];
    let prueba = estado
        .intentos
        .probar(fila, (&celular, None), &contadores, &[], usar);
    match prueba.await? {
        Prueba::Acierto(devuelto) => terminar(devuelto).await,
        Prueba::Error(anotado) => anotado?,
    }
    let creado = creado.ok_or(CodigoError::CodigoDePinErrado)?;
    Ok((StatusCode::CREATED, Json(creado)))
}

/// Mira el código y, si sirve, lo gasta y abre la sesión. `None` si no sirve.
async fn usar_codigo(
    estado: &Estado,
    pedido: &PinConCodigo,
    celular: &Celular,
    espera: Espera,
) -> Result<Option<PinCreado>, Fallo> {
    let (base, intentos) = (&estado.base, &estado.intentos);
    let cuenta = a_tiempo(base.cuenta(celular)).await?;
    // Sin cuenta se busca igual, el de nadie: así tarda lo mismo.
    let (bodega, usuario) = cuenta
        .as_ref()
        .map_or((Uuid::nil(), Uuid::nil()), |c| (c.bodega, c.usuario));
    let codigo = intentos.huella_de_codigo(usuario, pedido.codigo.texto());
    let sirve = a_tiempo(base.codigo_de_pin_sirve(bodega, usuario, &codigo)).await?;
    let Some(cuenta) = cuenta.filter(|_| sirve) else {
        return Ok(None);
    };

    let pin_hash = estado.pines.cifrar(pedido.nuevo.texto(), espera).await?;
    let (token, sesion) = token_nuevo()?;
    let modelo = pedido.modelo.as_deref().and_then(Modelo::leer);
    let restablecer = Restablecer {
        quien: Quien {
            bodega,
            usuario,
            dispositivo: pedido.dispositivo,
        },
        codigo: &codigo,
        pin_hash: &pin_hash,
        sesion: &sesion,
        modelo: modelo.as_ref(),
        topes: &intentos.topes_de(celular, usuario, pedido.dispositivo),
    };
    // Mientras tanto pudo gastarse: ahí se mira otra vez.
    let usado = estado.en_turno_de_accesos(bodega, base.crear_pin_con_codigo(restablecer));
    match usado.await? {
        Restablecido::Listo { creado } => Ok(Some(PinCreado {
            token,
            bodega: BodegaPropia {
                id: bodega,
                nombre: cuenta.nombre_bodega,
            },
            restablecido: creado,
            rol: el_rol(cuenta.rol),
        })),
        Restablecido::NoSirve => Ok(None),
        Restablecido::Llena => Err(Fallo::tope(vec![])),
    }
}
