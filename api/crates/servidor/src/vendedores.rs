//! El dueño da y quita acceso a sus vendedores (spec 023, RF-060 y RF-099 a RF-102; ADR 0017).

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contratos::{
    CodigoError, ConfirmaConPin, DatosVendedor, ErrorApi, EstadoDeVendedor, ListaVendedores, Pin,
    Vendedor, VendedorConCodigo,
};
use datos::{ConCodigo, NuevoVendedor, PideElDueno, SinAcceso};
use dominio::acceso::{Celular, tiene_forma_de_pin};
use dominio::clientes::NombreCliente;
use secrecy::ExposeSecret;
use uuid::Uuid;

use crate::Estado;
use crate::acceso::{con_su_celular, probar_su_pin, terminar};
use crate::codigos::codigo_de_pin_nuevo;
use crate::conexion::Conexion;
use crate::fallo::{Fallo, a_tiempo};
use crate::pines::{Espera, limite_de_espera};
use crate::sesion::{Dueno, Sesion};

fn para_la_app(vendedor: datos::Vendedor) -> Vendedor {
    Vendedor {
        id: vendedor.id,
        nombre: vendedor.nombre,
        celular: vendedor.celular,
        estado: match vendedor.estado {
            datos::EstadoDeVendedor::PorEntrar => EstadoDeVendedor::PorEntrar,
            datos::EstadoDeVendedor::ConAcceso => EstadoDeVendedor::ConAcceso,
            datos::EstadoDeVendedor::SinAcceso => EstadoDeVendedor::SinAcceso,
            datos::EstadoDeVendedor::SinAccesoPorPlan => EstadoDeVendedor::SinAccesoPorPlan,
        },
        codigo_vence: vendedor.codigo_vence,
        usado: vendedor.usado,
    }
}

/// Lo que se hace con el código nuevo: con `nuevo` se agrega a esa persona; si no, ya es un vendedor. Sin
/// `Debug`: lleva un nombre, un celular y un PIN.
struct ParaDar {
    vendedor: Uuid,
    nuevo: Option<(NombreCliente, Celular)>,
    /// El del dueño, sin comparar.
    pin: Pin,
}

/// La única puerta por donde alguien recibe acceso (ADR 0017): compara el PIN del dueño, cuenta el código
/// y recién ahí lo guarda.
async fn crear_codigo(
    estado: Estado,
    conexion: Conexion,
    sesion: Sesion,
    para: ParaDar,
) -> Result<(StatusCode, Json<VendedorConCodigo>), Fallo> {
    if !tiene_forma_de_pin(para.pin.texto()) {
        return Err(CodigoError::PinInvalido.into());
    }
    let codigo =
        codigo_de_pin_nuevo().map_err(|_| Fallo::interno("el sistema no dio bytes al azar"))?;
    // En una tarea aparte: si el pedido se corta, no queda contado lo que no se hizo.
    let creado = tokio::spawn(async move {
        let dado = guardar_codigo(&estado, &conexion, &sesion, &para, codigo.expose_secret()).await;
        let codigo_de_error = match dado? {
            ConCodigo::Listo { vendedor, vence } => {
                return Ok(VendedorConCodigo {
                    vendedor: para_la_app(vendedor),
                    codigo: codigo.expose_secret().to_owned(),
                    vence,
                });
            }
            ConCodigo::SesionCerrada => {
                // Aquí ya no hay ninguna transacción abierta.
                let cierre = a_tiempo(estado.base.por_que_se_cerro(&sesion.huella)).await?;
                return Err(Fallo::sesion_cerrada(cierre));
            }
            ConCodigo::NoExiste => CodigoError::VendedorNoExiste,
            ConCodigo::YaGuardado => CodigoError::VendedorYaGuardado,
            ConCodigo::SinVendedores => CodigoError::PlanSinVendedores,
            ConCodigo::Lleno => CodigoError::TopeDeVendedores,
            ConCodigo::NumeroAjeno => CodigoError::NumeroDeOtraCuenta,
            ConCodigo::SoloVer => CodigoError::SoloVer,
        };
        Err(codigo_de_error.into())
    });
    let creado = creado
        .await
        .map_err(|_| Fallo::interno("se interrumpió crear un código"))??;
    Ok((StatusCode::CREATED, Json(creado)))
}

/// Con el PIN del dueño bien escrito, cuenta el código entre los del día y guarda su huella.
async fn guardar_codigo(
    estado: &Estado,
    conexion: &Conexion,
    sesion: &Sesion,
    para: &ParaDar,
    codigo: &str,
) -> Result<ConCodigo, Fallo> {
    let quien = sesion.quien;
    let (persona, celular) = con_su_celular(estado, quien).await?;
    let espera = Espera {
        reservado: true,
        limite: limite_de_espera(),
    };
    let (suyo, pin) = ((&persona, &celular), para.pin.texto());
    let devuelto = probar_su_pin(estado, conexion, quien, suyo, pin, espera).await?;
    // Antes de contar el código: quien no sabe el PIN no ocupa los del dueño.
    terminar(devuelto).await;
    let cupo = [estado.intentos.de_codigos_de_vendedores(quien.bodega)];
    estado.intentos.contar(&cupo).await?;
    let huella = estado.intentos.huella_de_codigo(para.vendedor, codigo);
    let pide = PideElDueno {
        quien,
        sesion: &sesion.huella,
    };
    let pide = pide.con_su_pin(&persona.pin_hash);
    let guardar = async {
        match &para.nuevo {
            Some((nombre, celular)) => {
                let nuevo = NuevoVendedor {
                    id: para.vendedor,
                    nombre,
                    celular,
                };
                estado.base.agregar_vendedor(pide, nuevo, &huella).await
            }
            None => estado.base.dar_codigo(pide, para.vendedor, &huella).await,
        }
    };
    let dado = estado.en_turno_de_accesos(quien.bodega, guardar).await;
    // Un número ajeno también cuenta: si no, serviría para averiguar quién tiene cuenta.
    if !matches!(dado, Ok(ConCodigo::Listo { .. } | ConCodigo::NumeroAjeno)) {
        let devuelto = estado.intentos.devolver(&cupo, vec![]);
        // Con un fallo de adentro no se espera: puede que lo que falle sea la base.
        if !matches!(&dado, Err(fallo) if fallo.interno) {
            terminar(devuelto).await;
        }
    }
    dado
}

/// Los vendedores de la bodega, con y sin acceso.
#[utoipa::path(
    get,
    path = "/v1/dueno/vendedores",
    operation_id = "ver_vendedores",
    tag = "dueno",
    security(("sesion" = [])),
    responses(
        (status = 200, description = "Primero los que tienen acceso", body = ListaVendedores),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ver(
    State(estado): State<Estado>,
    Dueno(quien): Dueno,
) -> Result<Json<ListaVendedores>, Fallo> {
    let lista = a_tiempo(estado.base.vendedores(quien.bodega)).await?;
    Ok(Json(ListaVendedores {
        vendedores: lista.vendedores.into_iter().map(para_la_app).collect(),
        tope: lista.tope,
    }))
}

/// Agrega un vendedor y crea el código con el que hará su PIN.
///
/// Repetir el mismo pedido no agrega otro: da otro código, y el de antes deja de servir.
#[utoipa::path(
    put,
    path = "/v1/dueno/vendedores/{vendedor_id}",
    operation_id = "agregar_vendedor",
    tag = "dueno",
    security(("sesion" = [])),
    params(("vendedor_id" = Uuid, Path, description = "Lo crea la app")),
    request_body = DatosVendedor,
    responses(
        (status = 201, description = "Agregado, o ya estaba igual. El código, esta única vez", body = VendedorConCodigo),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno, pin_actual_errado o solo_ver", body = ErrorApi),
        (status = 409, description = "vendedor_ya_guardado, plan_sin_vendedores, tope_de_vendedores o numero_de_otra_cuenta", body = ErrorApi),
        (status = 422, description = "nombre_de_vendedor_invalido, celular_invalido o pin_invalido", body = ErrorApi),
        (status = 429, description = "demasiados_codigos o demasiados_intentos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn agregar(
    State(estado): State<Estado>,
    conexion: Conexion,
    dueno: Result<Dueno, Fallo>,
    sesion: Result<Sesion, Fallo>,
    vendedor: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<DatosVendedor>, JsonRejection>,
) -> Result<(StatusCode, Json<VendedorConCodigo>), Fallo> {
    let Path(id) = vendedor?;
    let Json(pedido) = cuerpo?;
    dueno?;
    let nombre =
        NombreCliente::leer(&pedido.nombre).ok_or(CodigoError::NombreDeVendedorInvalido)?;
    let celular = Celular::leer(&pedido.celular).ok_or(CodigoError::CelularInvalido)?;
    let para = ParaDar {
        vendedor: id,
        nuevo: Some((nombre, celular)),
        pin: pedido.pin,
    };
    crear_codigo(estado, conexion, sesion?, para).await
}

/// Crea un código para que un vendedor haga su PIN. Si no tenía acceso, se lo devuelve.
///
/// Hasta que lo use, su PIN y sus celulares siguen igual.
#[utoipa::path(
    post,
    path = "/v1/dueno/vendedores/{vendedor_id}/codigos-de-pin",
    operation_id = "dar_codigo_a_vendedor",
    tag = "dueno",
    security(("sesion" = [])),
    params(("vendedor_id" = Uuid, Path)),
    request_body = ConfirmaConPin,
    responses(
        (status = 201, description = "El código, esta única vez. El de antes deja de servir", body = VendedorConCodigo),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno, pin_actual_errado o solo_ver", body = ErrorApi),
        (status = 404, description = "vendedor_no_existe", body = ErrorApi),
        (status = 409, description = "plan_sin_vendedores, tope_de_vendedores o numero_de_otra_cuenta", body = ErrorApi),
        (status = 422, description = "pin_invalido", body = ErrorApi),
        (status = 429, description = "demasiados_codigos o demasiados_intentos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn dar_codigo(
    State(estado): State<Estado>,
    conexion: Conexion,
    dueno: Result<Dueno, Fallo>,
    sesion: Result<Sesion, Fallo>,
    vendedor: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<ConfirmaConPin>, JsonRejection>,
) -> Result<(StatusCode, Json<VendedorConCodigo>), Fallo> {
    let Path(id) = vendedor?;
    let Json(pedido) = cuerpo?;
    dueno?;
    let para = ParaDar {
        vendedor: id,
        nuevo: None,
        pin: pedido.pin,
    };
    crear_codigo(estado, conexion, sesion?, para).await
}

/// Le quita el acceso a un vendedor y cierra sus celulares.
///
/// Lo que hizo queda a su nombre. Su número queda libre.
#[utoipa::path(
    delete,
    path = "/v1/dueno/vendedores/{vendedor_id}",
    operation_id = "quitar_vendedor",
    tag = "dueno",
    security(("sesion" = [])),
    params(("vendedor_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Sin acceso, desde ahora o desde antes", body = Vendedor),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 403, description = "solo_dueno", body = ErrorApi),
        (status = 404, description = "vendedor_no_existe", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn quitar(
    State(estado): State<Estado>,
    dueno: Result<Dueno, Fallo>,
    sesion: Result<Sesion, Fallo>,
    vendedor: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Vendedor>, Fallo> {
    let Path(id) = vendedor?;
    let Dueno(quien) = dueno?;
    let Sesion { huella, .. } = sesion?;
    let base = &estado.base;
    let pide = PideElDueno {
        quien,
        sesion: &huella,
    };
    // En su turno, aparte del de las ventas, y con un solo plazo para las dos consultas.
    let quitar = async {
        Ok(match base.quitar_vendedor(pide, id).await? {
            SinAcceso::Listo(vendedor) => Ok(Json(para_la_app(vendedor))),
            SinAcceso::NoExiste => Err(CodigoError::VendedorNoExiste.into()),
            SinAcceso::SesionCerrada => {
                Err(Fallo::sesion_cerrada(base.por_que_se_cerro(&huella).await?))
            }
        })
    };
    estado.en_turno_de_accesos(quien.bodega, quitar).await?
}
