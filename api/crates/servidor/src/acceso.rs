use std::collections::HashMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use contratos::{
    BodegaPropia, CambioPin, CodigoError, ErrorApi, Ingreso, Registro, Rol, SesionAbierta, Todas,
    Token, TopeDeCelulares,
};
use datos::{Alta, Apertura, Cuenta, Entrada, Huella, NuevoPin, Persona, Quien, ResultadoAlta};
use dominio::acceso::{Celular, NombreBodega, PinRechazado, revisar_pin_nuevo, tiene_forma_de_pin};
use dominio::celulares::Modelo;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use uuid::Uuid;

use crate::Estado;
use crate::celulares::para_la_app;
use crate::conexion::Conexion;
use crate::fallo::{Fallo, PLAZO_BASE, a_tiempo};
use crate::filas::con_filas;
use crate::intentos::{Contador, Prueba};
use crate::pines::{Espera, limite_de_espera};
use crate::sesion::{Sesion, huella_de, token_nuevo};

type Abierta = Result<(StatusCode, Json<SesionAbierta>), Fallo>;

pub(crate) fn el_rol(rol: datos::Rol) -> Rol {
    match rol {
        datos::Rol::Dueno => Rol::Dueno,
        datos::Rol::Vendedor => Rol::Vendedor,
    }
}

fn abierta(token: Token, id: Uuid, nombre: String, rol: Rol) -> Json<SesionAbierta> {
    Json(SesionAbierta {
        token,
        bodega: BodegaPropia { id, nombre },
        rol,
        celulares_cerrados: None,
    })
}

pub(crate) fn pin_rechazado(rechazo: PinRechazado) -> Fallo {
    match rechazo {
        PinRechazado::Invalido => CodigoError::PinInvalido,
        PinRechazado::Facil => CodigoError::PinFacil,
    }
    .into()
}

/// El celular desde el que se entra.
struct Desde<'a> {
    dispositivo: Uuid,
    modelo: Option<&'a Modelo>,
    /// El que se cierra para hacer lugar.
    cerrar: Option<Uuid>,
    cerrar_los_demas: bool,
}

/// Abre la sesión de quien acertó su PIN, mientras se devuelve su intento. Da un 429 si ya abrió
/// demasiadas.
async fn abrir(
    estado: &Estado,
    cuenta: &Cuenta,
    desde: Desde<'_>,
    huella: &Huella,
    devuelto: JoinHandle<()>,
) -> Result<Apertura, Fallo> {
    let quien = Quien {
        bodega: cuenta.bodega,
        usuario: cuenta.usuario,
        dispositivo: desde.dispositivo,
    };
    let (base, intentos) = (estado.base.clone(), estado.intentos.clone());
    // Aquí llega quien acertó su PIN: tiene uno. Si no, vacío no es el de nadie.
    let (pin_hash, huella) = (cuenta.pin_hash.clone().unwrap_or_default(), *huella);
    let (modelo, cerrar) = (desde.modelo.cloned(), desde.cerrar);
    let cerrar_los_demas = desde.cerrar_los_demas;
    // En una tarea aparte: si el pedido se corta, no queda contada una sesión que no se abrió.
    let sesion = tokio::spawn(async move {
        let ingresos = [intentos.de_ingresos(quien.usuario)];
        intentos.contar(&ingresos).await?;
        let entrada = Entrada {
            quien,
            pin_hash: &pin_hash,
            huella: &huella,
            modelo: modelo.as_ref(),
            cerrar,
            cerrar_los_demas,
        };
        let abierta = a_tiempo(base.abrir_sesion(entrada)).await;
        if !matches!(abierta, Ok(Apertura::Abierta { .. })) {
            let devuelto = intentos.devolver(&ingresos, vec![]);
            // Con un fallo no se espera: puede que lo que falle sea la base.
            if abierta.is_ok() {
                terminar(devuelto).await;
            }
        }
        abierta
    });
    let abierta = sesion
        .await
        .map_err(|_| Fallo::interno("se interrumpió abrir una sesión"))??;
    terminar(devuelto).await;
    Ok(abierta)
}

/// Responder antes dejaría que el pedido siguiente todavía viera contado este intento. Si la base
/// se demora, se responde igual: la devolución sigue sola.
pub(crate) async fn terminar(devuelto: JoinHandle<()>) {
    let _ = timeout(PLAZO_BASE, devuelto).await;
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
        (status = 409, description = "celular_registrado o tope_de_celulares", body = ErrorApi),
        (status = 422, description = "nombre_invalido, celular_invalido, pin_invalido o pin_facil", body = ErrorApi),
        (status = 429, description = "demasiados_intentos, demasiados_ingresos, conexion_frenada o registros_frenados", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn registrar(
    State(estado): State<Estado>,
    conexion: Conexion,
    bodega: Result<Path<Uuid>, PathRejection>,
    cuerpo: Result<Json<Registro>, JsonRejection>,
) -> Abierta {
    let Path(bodega) = bodega?;
    let Json(pedido) = cuerpo?;
    let nombre = NombreBodega::leer(&pedido.nombre).ok_or(CodigoError::NombreInvalido)?;
    let celular = Celular::leer(&pedido.celular).ok_or(CodigoError::CelularInvalido)?;
    let pin = pedido.pin.texto();
    revisar_pin_nuevo(pin, &celular).map_err(pin_rechazado)?;
    let modelo = pedido.modelo.as_deref().and_then(Modelo::leer);
    let (token, huella) = token_nuevo()?;

    let intentos = &estado.intentos;
    let cupos = [
        intentos.de_registros(&conexion),
        intentos.de_conexion(&conexion),
    ];
    let [de_registros, de_conexion] = cupos;
    let espera = Espera {
        reservado: false,
        limite: limite_de_espera(),
    };
    let fila = estado.filas.de_conexion(&conexion, false, espera.limite);
    let fila = [fila.await?];
    con_filas(&fila, intentos.contar(&cupos)).await?;
    let pedido_de_alta = PorCrear {
        bodega,
        nombre: &nombre,
        celular: &celular,
        pin,
        dispositivo: pedido.dispositivo,
        modelo: modelo.as_ref(),
        huella: &huella,
    };
    let alta = crear_o_comparar(&estado, pedido_de_alta, &cupos, espera);
    let (codigo, nombre, rol) = match con_filas(&fila, alta).await {
        Ok(Registrado::Creada) => {
            terminar(intentos.devolver(&[de_conexion], fila.into())).await;
            (StatusCode::CREATED, nombre.texto().to_owned(), Rol::Dueno)
        }
        Ok(Registrado::Repetida(cuenta, devuelto)) => {
            let desde = Desde {
                dispositivo: pedido.dispositivo,
                modelo: modelo.as_ref(),
                cerrar: None,
                cerrar_los_demas: false,
            };
            match abrir(&estado, &cuenta, desde, &huella, devuelto).await? {
                Apertura::Abierta { .. } => {}
                Apertura::NoEntra => return Err(CodigoError::CelularRegistrado.into()),
                Apertura::Llena(_) => return Err(CodigoError::TopeDeCelulares.into()),
            }
            (StatusCode::OK, cuenta.nombre_bodega, el_rol(cuenta.rol))
        }
        Ok(Registrado::Ajena(anotado)) => {
            terminar(intentos.devolver(&[de_registros], fila.into())).await;
            anotado?;
            return Err(CodigoError::CelularRegistrado.into());
        }
        Err(fallo) => {
            // No se espera: puede que lo que falle sea la base.
            intentos.devolver(&cupos, fila.into());
            return Err(fallo);
        }
    };
    Ok((codigo, abierta(token, bodega, nombre, rol)))
}

struct PorCrear<'a> {
    bodega: Uuid,
    nombre: &'a NombreBodega,
    celular: &'a Celular,
    pin: &'a str,
    dispositivo: Uuid,
    modelo: Option<&'a Modelo>,
    huella: &'a Huella,
}

enum Registrado {
    Creada,
    /// Es el mismo pedido otra vez: falta abrir la sesión. Todo lo contado se está devolviendo.
    Repetida(Cuenta, JoinHandle<()>),
    /// La bodega o el celular ya son de otro registro, o el PIN no es ese. Lleva un fallo si
    /// hubo un bloqueo y no se pudo anotar.
    Ajena(Result<(), Fallo>),
}

/// El registro, con sus `cupos` ya contados. Con un fallo, quien llama los devuelve.
async fn crear_o_comparar(
    estado: &Estado,
    pedido: PorCrear<'_>,
    cupos: &[Contador],
    espera: Espera,
) -> Result<Registrado, Fallo> {
    let alta = Alta {
        bodega: pedido.bodega,
        nombre: pedido.nombre,
        celular: pedido.celular,
        pin_hash: &estado.pines.cifrar(pedido.pin, espera).await?,
        dispositivo: pedido.dispositivo,
        modelo: pedido.modelo,
        huella: pedido.huella,
    };
    if a_tiempo(estado.base.dar_de_alta(alta)).await? == ResultadoAlta::Creada {
        return Ok(Registrado::Creada);
    }
    // Es el mismo pedido otra vez solo si el celular es de esta bodega y el PIN coincide.
    let cuenta = a_tiempo(estado.base.cuenta(pedido.celular)).await?;
    let Some(cuenta) = cuenta.filter(|cuenta| cuenta.bodega == pedido.bodega) else {
        return Ok(Registrado::Ajena(Ok(())));
    };
    let fila = estado.filas.de_numero(pedido.celular, false, espera.limite);
    let contadores = estado.intentos.de_numero(pedido.celular);
    let prueba = estado.intentos.probar(
        vec![fila.await?],
        (pedido.celular, None),
        &contadores,
        cupos,
        estado
            .pines
            .coincide(pedido.pin, cuenta.pin_hash.as_deref(), espera),
    );
    Ok(match prueba.await? {
        Prueba::Acierto(devuelto) => Registrado::Repetida(cuenta, devuelto),
        Prueba::Error(anotado) => Registrado::Ajena(anotado),
    })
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
        (status = 409, description = "tope_de_celulares", body = TopeDeCelulares),
        (status = 422, description = "celular_invalido o pin_invalido", body = ErrorApi),
        (status = 429, description = "demasiados_intentos, demasiados_ingresos o conexion_frenada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn ingresar(
    State(estado): State<Estado>,
    conexion: Conexion,
    cuerpo: Result<Json<Ingreso>, JsonRejection>,
) -> Abierta {
    let Json(pedido) = cuerpo?;
    let celular = Celular::leer(&pedido.celular).ok_or(CodigoError::CelularInvalido)?;
    let pin = pedido.pin.texto();
    if !tiene_forma_de_pin(pin) {
        return Err(CodigoError::PinInvalido.into());
    }
    let (token, huella) = token_nuevo()?;

    let limite = limite_de_espera();
    let conocido = match &pedido.pase {
        Some(pase) => {
            let pase = huella_de(pase.texto());
            a_tiempo(estado.base.celular_conocido(&celular, &pase)).await?
        }
        None => None,
    };
    let filas = estado
        .filas
        .tomar_las_dos(&conexion, &celular, conocido.is_some(), limite)
        .await?;
    // Después de las filas: mientras se esperaba, el PIN pudo cambiar.
    let cuenta = con_filas(&filas, a_tiempo(estado.base.cuenta(&celular))).await?;
    let conocido = cuenta.as_ref().zip(conocido);
    let intentos = &estado.intentos;
    let contadores = match conocido {
        Some((cuenta, dispositivo)) => vec![intentos.de_conocido(cuenta.usuario, dispositivo)],
        None => {
            let [largo, corto] = intentos.de_numero(&celular);
            vec![largo, corto, intentos.de_conexion(&conexion)]
        }
    };
    let espera = Espera {
        reservado: conocido.is_some(),
        limite,
    };
    // Un vendedor que todavía no creó su PIN es como un número sin cuenta.
    let guardado = cuenta.as_ref().and_then(|c| c.pin_hash.as_deref());
    let prueba = intentos.probar(
        filas,
        (&celular, conocido.map(|(_, dispositivo)| dispositivo)),
        &contadores,
        &[],
        estado.pines.coincide(pin, guardado, espera),
    );
    let devuelto = match prueba.await? {
        Prueba::Acierto(devuelto) => devuelto,
        Prueba::Error(anotado) => {
            anotado?;
            return Err(CodigoError::CredencialesInvalidas.into());
        }
    };
    let cuenta = cuenta.ok_or(CodigoError::CredencialesInvalidas)?;
    let modelo = pedido.modelo.as_deref().and_then(Modelo::leer);
    let desde = Desde {
        dispositivo: pedido.dispositivo,
        modelo: modelo.as_ref(),
        cerrar: pedido.cerrar,
        cerrar_los_demas: pedido.cerrar_los_demas == Some(true),
    };
    let cerrados = match abrir(&estado, &cuenta, desde, &huella, devuelto).await? {
        Apertura::Abierta { cerrados } => cerrados,
        Apertura::NoEntra => return Err(CodigoError::CredencialesInvalidas.into()),
        Apertura::Llena(celulares) => {
            let celulares = celulares.into_iter().map(para_la_app).collect();
            return Err(Fallo::tope(celulares));
        }
    };
    let rol = el_rol(cuenta.rol);
    let mut respuesta = abierta(token, cuenta.bodega, cuenta.nombre_bodega, rol);
    respuesta.celulares_cerrados = (pedido.cerrar_los_demas == Some(true)).then_some(cerrados);
    Ok((StatusCode::CREATED, respuesta))
}

/// Cierra la sesión que hace el pedido.
///
/// Con `todas=si` cierra también las demás de ese celular en esa bodega, de quien sean.
#[utoipa::path(
    delete,
    path = "/v1/sesiones/actual",
    operation_id = "salir",
    tag = "acceso",
    security(("sesion" = [])),
    params(
        ("todas" = inline(Option<Todas>), Query, description = "`si` cuando la persona toca «Salir». Otro valor: pedido_invalido")
    ),
    responses(
        (status = 204, description = "Sesión cerrada"),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn salir(
    State(estado): State<Estado>,
    sesion: Result<Sesion, Fallo>,
    consulta: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Result<StatusCode, Fallo> {
    let Query(consulta) = consulta?;
    let todas = match consulta.get("todas").map(String::as_str) {
        None => false,
        Some("si") => true,
        Some(_) => return Err(CodigoError::PedidoInvalido.into()),
    };
    let sesion = sesion?;
    if todas {
        let salir = estado.base.salir_del_celular(sesion.quien);
        estado
            .en_turno_de_accesos(sesion.quien.bodega, salir)
            .await?;
        return Ok(StatusCode::NO_CONTENT);
    }
    a_tiempo(estado.base.cerrar_sesion(&sesion.huella, "salir")).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// La persona que hace el pedido, con su celular ya leído.
pub(crate) async fn con_su_celular(
    estado: &Estado,
    quien: Quien,
) -> Result<(Persona, Celular), Fallo> {
    let persona = a_tiempo(estado.base.persona(quien)).await?;
    let persona = persona.ok_or(CodigoError::SesionCerrada)?;
    let celular = Celular::leer(&persona.celular)
        .ok_or_else(|| Fallo::interno("un celular guardado no tiene su forma"))?;
    Ok((persona, celular))
}

/// Compara el PIN que escribió quien ya tiene su sesión abierta, y lo cuenta (spec 003, «Cambiar mi PIN»).
/// Errado, es un 403; si acertó, su intento se está devolviendo.
pub(crate) async fn probar_su_pin(
    estado: &Estado,
    conexion: &Conexion,
    quien: Quien,
    (persona, celular): (&Persona, &Celular),
    pin: &str,
    espera: Espera,
) -> Result<JoinHandle<()>, Fallo> {
    let filas = estado
        .filas
        .tomar_las_dos(conexion, celular, true, espera.limite)
        .await?;
    let contadores = [estado
        .intentos
        .de_conocido(quien.usuario, quien.dispositivo)];
    let prueba = estado.intentos.probar(
        filas,
        (celular, Some(quien.dispositivo)),
        &contadores,
        &[],
        estado.pines.coincide(pin, Some(&persona.pin_hash), espera),
    );
    match prueba.await? {
        Prueba::Acierto(devuelto) => Ok(devuelto),
        Prueba::Error(anotado) => {
            anotado?;
            Err(CodigoError::PinActualErrado.into())
        }
    }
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
pub async fn cambiar_pin(
    State(estado): State<Estado>,
    conexion: Conexion,
    sesion: Result<Sesion, Fallo>,
    cuerpo: Result<Json<CambioPin>, JsonRejection>,
) -> Result<StatusCode, Fallo> {
    let Json(cambio) = cuerpo?;
    let Sesion { quien, huella } = sesion?;
    let (actual, nuevo) = (cambio.actual.texto(), cambio.nuevo.texto());
    if !tiene_forma_de_pin(actual) || !tiene_forma_de_pin(nuevo) {
        return Err(CodigoError::PinInvalido.into());
    }
    if actual == nuevo {
        return Err(CodigoError::PinIgual.into());
    }
    let (persona, celular) = con_su_celular(&estado, quien).await?;
    revisar_pin_nuevo(nuevo, &celular).map_err(pin_rechazado)?;

    let espera = Espera {
        reservado: true,
        limite: limite_de_espera(),
    };
    let suyo = (&persona, &celular);
    let devuelto = probar_su_pin(&estado, &conexion, quien, suyo, actual, espera).await?;
    let nuevo = estado.pines.cifrar(nuevo, espera).await?;
    let nuevo = NuevoPin {
        quien,
        sesion: &huella,
        anterior: &persona.pin_hash,
        nuevo: &nuevo,
    };
    let base = &estado.base;
    // En su turno, aparte del de las ventas, y con un solo plazo para las tres consultas.
    let guardar = async {
        Ok(if base.cambiar_pin(nuevo).await? {
            Ok(StatusCode::NO_CONTENT)
        } else if base.sesion(&huella).await?.is_some() {
            // Otro pedido cambió el PIN mientras tanto.
            Err(CodigoError::PinActualErrado.into())
        } else {
            Err(Fallo::sesion_cerrada(base.por_que_se_cerro(&huella).await?))
        })
    };
    let cambiado = estado.en_turno_de_accesos(quien.bodega, guardar).await?;
    terminar(devuelto).await;
    cambiado
}
