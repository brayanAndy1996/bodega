//! El panel del administrador (spec 020, ADR 0009 y 0014). Toda ruta de aquí, menos la de entrar, pide
//! [`Administra`], y ninguna responde nada del negocio de una bodega.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{FromRequestParts, Path, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use contratos::{
    AlDeshacer, BodegaConPagos, BodegaDelPanel, BuscarBodegas, Centimos, CodigoDePin, CodigoError,
    DatosActivacion, ErrorApi, EstadoDeBodega, IngresoDelPanel, ListaDeBodegas, SesionDelPanel,
};
use datos::{
    Activada, Busqueda, CodigoCreado, ConPagos, DesdeElPanel, Deshecha, Huella, Liberada, Lugar,
    QuienAdministra, Suscrita,
};
use dominio::Dinero;
use dominio::celulares::Plan;
use dominio::dia::Dia;
use dominio::suscripcion::{MESES_POR_PAGO, Plazo, Situacion};
use secrecy::ExposeSecret;
use tokio::time::Instant;
use uuid::Uuid;

use crate::Estado;
use crate::acceso::terminar;
use crate::administrador::{limpiar_codigo, limpiar_contrasena, sirve_de_usuario};
use crate::codigos::{codigo_de_pin_nuevo, paso_del_codigo, segundos_desde_1970};
use crate::conexion::Conexion;
use crate::fallo::{Fallo, a_tiempo};
use crate::filas::{Fila, con_filas};
use crate::intentos::{Contador, Intentos};
use crate::pines::{Espera, limite_de_espera};
use crate::sesion::{huella_del_pedido, token_nuevo};

/// Lo más largo que se busca, en letras.
const TEXTO_MAXIMO: usize = 40;
/// S/ 99999.99.
const MONTO_MAXIMO: i64 = 9_999_999;

/// La sesión del panel que hace el pedido. El token de una bodega no sirve aquí.
#[derive(Clone, Copy)]
pub(crate) struct Administra {
    pub(crate) quien: QuienAdministra,
    pub(crate) huella: Huella,
}

impl From<Administra> for DesdeElPanel {
    fn from(administra: Administra) -> Self {
        Self {
            quien: administra.quien,
            sesion: administra.huella,
        }
    }
}

pub(crate) fn sin_sesion() -> Fallo {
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

/// Como «2026-12-22».
pub(crate) fn escrito(Dia { anio, mes, dia }: Dia) -> String {
    format!("{anio:04}-{mes:02}-{dia:02}")
}

pub(crate) fn plan_escrito(plan: Plan) -> contratos::Plan {
    match plan {
        Plan::Basico => contratos::Plan::Basico,
        Plan::Negocio => contratos::Plan::Negocio,
    }
}

pub(crate) fn estado_de(plazo: Plazo, hoy: Dia) -> EstadoDeBodega {
    match plazo.situacion(hoy) {
        Situacion::Prueba => EstadoDeBodega::Prueba,
        Situacion::Activa => EstadoDeBodega::Activa,
        Situacion::Gracia => EstadoDeBodega::Gracia,
        Situacion::SoloVer => EstadoDeBodega::SoloVer,
    }
}

fn para_el_panel(suscrita: Suscrita, hoy: Dia) -> BodegaDelPanel {
    BodegaDelPanel {
        id: suscrita.id,
        nombre: suscrita.nombre,
        celular: suscrita.celular,
        plan: plan_escrito(suscrita.plan),
        estado: estado_de(suscrita.plazo, hoy),
        ultimo_dia: escrito(suscrita.plazo.ultimo_dia()),
        registrada: escrito(suscrita.registrada),
    }
}

/// El último día cubierto si lo pagado llega hasta ahí. `hasta` es el primero que ya no cubre.
fn ultimo_pagado(plazo: Plazo, hasta: Dia) -> String {
    let pago = Some(hasta);
    escrito(Plazo { pago, ..plazo }.ultimo_dia())
}

fn con_pagos(vista: ConPagos) -> Json<BodegaConPagos> {
    let (hoy, plazo) = (vista.hoy, vista.bodega.plazo);
    let si_activas = (1..=MESES_POR_PAGO)
        .map_while(|meses| plazo.al_activar(hoy, meses))
        .map(|hasta| ultimo_pagado(plazo, hasta));
    let deshacer = vista.al_deshacer.map(|si| AlDeshacer {
        activacion_id: si.activacion,
        plan: plan_escrito(si.plan),
        estado: estado_de(si.plazo, hoy),
        ultimo_dia: escrito(si.plazo.ultimo_dia()),
    });
    let activaciones = vista.pagos.into_iter().map(|pago| contratos::Activacion {
        id: pago.id,
        dia: escrito(pago.dia),
        administrador: pago.administrador,
        plan: plan_escrito(pago.plan),
        meses: pago.meses as i32,
        monto: Centimos(pago.monto.en_centimos()),
        // El que se vio al activar, aunque la prueba llegue más lejos.
        ultimo_dia: escrito(pago.hasta.mas_dias(-1).unwrap_or(pago.hasta)),
        deshecha: pago.deshecho,
    });
    Json(BodegaConPagos {
        si_activas: si_activas.collect(),
        deshacer,
        activaciones: activaciones.collect(),
        bodega: para_el_panel(vista.bodega, hoy),
    })
}

/// Lo que se comprobó de un ingreso.
enum Comprobado {
    /// Los intentos con código que se contaron: hay que devolverlos.
    Entra(SesionDelPanel, [Contador; 2]),
    /// Alguno de los tres está mal, y queda contado. Lleva un fallo si había un bloqueo y no se pudo
    /// anotar.
    Errado(Result<(), Fallo>),
}

/// Mira los tres datos, en el orden de `valores.md`, «Entrar». Un fallo quiere decir que no se llegó a
/// saber si están bien: nada de lo que cuenta aquí queda contado.
async fn comprobar(
    estado: &Estado,
    ingreso: &IngresoDelPanel,
    limite: Instant,
) -> Result<Comprobado, Fallo> {
    let usuario = ingreso.usuario.trim().to_lowercase();
    let cuenta = if sirve_de_usuario(&usuario) {
        a_tiempo(estado.base.administrador(&usuario)).await?
    } else {
        None
    };
    let espera = Espera {
        reservado: false,
        limite,
    };
    let clave = limpiar_contrasena(ingreso.clave.texto());
    let guardada = cuenta.as_ref().map(|cuenta| cuenta.clave_hash.as_str());
    let coincide = estado
        .pines
        .coincide(clave.expose_secret(), guardada, espera);
    let Some(cuenta) = coincide.await?.then_some(cuenta).flatten() else {
        return Ok(Comprobado::Errado(Ok(())));
    };

    let codigos = estado.intentos.de_codigos(&cuenta);
    let bloquea = estado.intentos.contar(&codigos).await?;
    let semilla = estado.intentos.semilla(&cuenta.sal);
    let codigo = limpiar_codigo(ingreso.codigo.texto());
    let paso = paso_del_codigo(&semilla, codigo.expose_secret(), segundos_desde_1970());
    if let Some(paso) = paso {
        let abrir = async {
            let (token, huella) = token_nuevo()?;
            let entrado = a_tiempo(estado.base.entrar_al_panel(&cuenta, paso, &huella)).await?;
            Ok(entrado.map(|entrado| (token, entrado.anterior)))
        };
        match abrir.await {
            Ok(Some((token, anterior))) => {
                let sesion = SesionDelPanel {
                    token,
                    usuario: cuenta.usuario,
                    anterior,
                };
                return Ok(Comprobado::Entra(sesion, codigos));
            }
            // Ese código ya se usó.
            Ok(None) => {}
            Err(fallo) => {
                estado.intentos.devolver(&codigos, vec![]);
                return Err(fallo);
            }
        }
    }
    Ok(Comprobado::Errado(if bloquea {
        a_tiempo(estado.base.anotar_codigo_bloqueado(cuenta.id)).await
    } else {
        Ok(())
    }))
}

/// Cuenta el intento en la conexión, lo comprueba y devuelve lo que no era un error.
async fn entrar(
    estado: Estado,
    ingreso: IngresoDelPanel,
    de_conexion: Contador,
    fila: Fila,
    limite: Instant,
) -> Result<SesionDelPanel, Fallo> {
    let (intentos, filas) = (&estado.intentos, vec![fila]);
    con_filas(&filas, intentos.contar(&[de_conexion])).await?;
    match con_filas(&filas, comprobar(&estado, &ingreso, limite)).await {
        Ok(Comprobado::Entra(sesion, [largo, corto])) => {
            terminar(intentos.devolver(&[de_conexion, largo, corto], filas)).await;
            Ok(sesion)
        }
        Ok(Comprobado::Errado(anotado)) => {
            anotado?;
            Err(CodigoError::CredencialesInvalidas.into())
        }
        Err(fallo) => {
            let devuelto = intentos.devolver(&[de_conexion], filas);
            // Si falló la base, no se espera.
            if !fallo.interno {
                terminar(devuelto).await;
            }
            Err(fallo)
        }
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
    let limite = limite_de_espera();
    let de_conexion = estado.intentos.de_conexion_del_panel(&conexion);
    let fila = estado.filas.de_conexion(&conexion, false, limite).await?;
    // En una tarea aparte: cortar la conexión no ahorra un intento, ni un bloqueo sin anotar.
    let sesion = tokio::spawn(entrar(estado, ingreso, de_conexion, fila, limite))
        .await
        .map_err(|_| Fallo::interno("se interrumpió un ingreso al panel"))?
        .map_err(Fallo::en_el_panel)?;
    Ok((StatusCode::CREATED, Json(sesion)))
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
    administra: Administra,
) -> Result<StatusCode, Fallo> {
    let salida = estado.base.salir_del_panel(&administra.huella);
    estado.en_turno_del_panel(administra, None, salida).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Lo que se busca, sin los espacios de los extremos. Vacío es como no enviarlo.
fn lo_buscado(texto: Option<&str>) -> Result<Option<&str>, Fallo> {
    let texto = texto.map(str::trim).filter(|texto| !texto.is_empty());
    // Ningún nombre lleva el carácter nulo, y PostgreSQL no lo recibe.
    if texto.is_some_and(|texto| texto.chars().count() > TEXTO_MAXIMO || texto.contains('\0')) {
        return Err(CodigoError::PedidoInvalido.into());
    }
    Ok(texto)
}

/// El `siguiente` de una página: de 1 a 16 cifras, un punto y la bodega.
fn leer_lugar(texto: &str) -> Result<Lugar, Fallo> {
    let lugar = texto.split_once('.').and_then(|(orden, bodega)| {
        let son_cifras =
            (1..=16).contains(&orden.len()) && orden.bytes().all(|b| b.is_ascii_digit());
        // Con otro largo sería un identificador escrito de otra forma.
        (son_cifras && bodega.len() == 36).then_some(())?;
        Some(Lugar {
            orden: orden.parse().ok()?,
            bodega: bodega.parse().ok()?,
        })
    });
    lugar.ok_or(CodigoError::PedidoInvalido.into())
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
    let texto = lo_buscado(pedido.texto.as_deref())?;
    let despues_de = pedido.siguiente.as_deref().map(leer_lugar).transpose()?;
    let busqueda = Busqueda {
        filtro: match pedido.filtro {
            contratos::Filtro::PorVencer => datos::Filtro::PorVencer,
            contratos::Filtro::SoloVer => datos::Filtro::SoloVer,
            contratos::Filtro::Todas => datos::Filtro::Todas,
        },
        texto,
        despues_de,
    };
    let busca = estado.base.buscar_bodegas(busqueda);
    let pagina = estado.en_turno_del_panel(administra?, None, busca).await?;
    let hoy = pagina.hoy;
    let bodegas = pagina.bodegas.into_iter();
    Ok(Json(ListaDeBodegas {
        hoy: escrito(hoy),
        bodegas: bodegas.map(|bodega| para_el_panel(bodega, hoy)).collect(),
        siguiente: pagina
            .siguiente
            .map(|Lugar { orden, bodega }| format!("{orden}.{bodega}")),
    }))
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
    let mira = estado.base.bodega_del_panel(bodega);
    let vista = estado.en_turno_del_panel(administra?, None, mira).await?;
    Ok(con_pagos(vista.ok_or(CodigoError::BodegaNoExiste)?))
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
        (status = 409, description = "bodega_cambiada, activacion_ya_guardada o bodega_sin_dueno", body = ErrorApi),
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
    let ultimo_dia = Dia::leer(&datos.ultimo_dia).ok_or(CodigoError::PedidoInvalido)?;
    let administra = administra?;
    let guardar = async {
        // Dentro del turno: quien ya no tiene sesión recibe el 401, y no estos.
        let meses = u32::try_from(datos.meses).unwrap_or(0);
        if !(1..=MESES_POR_PAGO).contains(&meses) {
            return Ok(Err(CodigoError::MesesInvalidos));
        }
        let Centimos(monto) = datos.monto;
        if !(0..=MONTO_MAXIMO).contains(&monto) {
            return Ok(Err(CodigoError::MontoInvalido));
        }
        let activacion = datos::Activacion {
            id: activacion,
            plan: match datos.plan {
                contratos::Plan::Basico => Plan::Basico,
                contratos::Plan::Negocio => Plan::Negocio,
            },
            meses,
            monto: Dinero::centimos(monto),
            ultimo_dia,
        };
        let activada = estado.base.activar(administra.into(), bodega, activacion);
        Ok(match activada.await? {
            Activada::Lista(vista) => Ok(vista),
            Activada::YaGuardada => Err(CodigoError::ActivacionYaGuardada),
            Activada::PasaDelTope => Err(CodigoError::MesesInvalidos),
            Activada::Cambiada => Err(CodigoError::BodegaCambiada),
            Activada::SinDueno => Err(CodigoError::BodegaSinDueno),
            Activada::NoExiste => Err(CodigoError::BodegaNoExiste),
        })
    };
    let turno = estado.en_turno_del_panel(administra, Some(bodega), guardar);
    Ok(con_pagos(turno.await??))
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
    let administra = administra?;
    let quitar = estado.base.deshacer(administra.into(), bodega, activacion);
    let turno = estado.en_turno_del_panel(administra, Some(bodega), quitar);
    Ok(con_pagos(match turno.await? {
        Deshecha::Lista(vista) => vista,
        Deshecha::Cambiada => return Err(CodigoError::BodegaCambiada.into()),
        Deshecha::NoEsSuya => return Err(CodigoError::ActivacionNoExiste.into()),
        Deshecha::NoExiste => return Err(CodigoError::BodegaNoExiste.into()),
    }))
}

/// Corre `hacer`, que cambia una bodega, en su turno y contándolo en `tope`; el 429 va al final.
///
/// `mirar` va antes de contar: si ya sabe qué responder, eso se responde. Lo que no se hizo se devuelve.
async fn con_tope<T: Send + 'static>(
    estado: Estado,
    administra: Administra,
    bodega: Uuid,
    tope: fn(&Intentos, Uuid, &[u8; 16]) -> Contador,
    mirar: impl Future<Output = Result<Option<Result<T, Fallo>>, datos::Error>> + Send + 'static,
    hacer: impl Future<Output = Result<Result<T, Fallo>, datos::Error>> + Send + 'static,
) -> Result<T, Fallo> {
    // En una tarea aparte: si el pedido se corta, no queda contado lo que no se hizo.
    let hecho = tokio::spawn(async move {
        let intentos = &estado.intentos;
        let mut contado = None;
        let en_orden = async {
            if let Some(respuesta) = mirar.await? {
                return Ok(respuesta);
            }
            let quien = administra.quien;
            let sal = estado.base.sal_del_administrador(quien).await?;
            let tope = [tope(intentos, quien.administrador, &sal)];
            if let Err(lleno) = intentos.contar_sin_plazo(&tope).await? {
                return Ok(Err(lleno));
            }
            contado = Some(tope);
            hacer.await
        };
        let turno = estado.en_turno_del_panel(administra, Some(bodega), en_orden);
        let hecho = turno.await;
        if let Some(tope) = contado
            && !matches!(hecho, Ok(Ok(_)))
        {
            // No se espera: casi siempre es que falló la base.
            intentos.devolver(&tope, vec![]);
        }
        hecho?
    });
    hecho
        .await
        .map_err(|_| Fallo::interno("se interrumpió algo con tope del panel"))?
}

/// Crea un código para que el dueño haga un PIN nuevo. El anterior deja de servir.
///
/// No cambia el PIN ni cierra ningún celular. No se puede volver a pedir el mismo.
#[utoipa::path(
    post,
    path = "/v1/panel/bodegas/{bodega_id}/codigos-de-pin",
    operation_id = "panel_crear_codigo_de_pin",
    tag = "panel",
    security(("panel" = [])),
    params(("bodega_id" = Uuid, Path, description = "La bodega")),
    responses(
        (status = 201, description = "El código, esta única vez", body = CodigoDePin),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "bodega_no_existe", body = ErrorApi),
        (status = 409, description = "bodega_sin_dueno", body = ErrorApi),
        (status = 429, description = "demasiados_codigos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn crear_codigo_de_pin(
    State(estado): State<Estado>,
    administra: Result<Administra, Fallo>,
    bodega: Result<Path<Uuid>, PathRejection>,
) -> Result<(StatusCode, Json<CodigoDePin>), Fallo> {
    let Path(bodega) = bodega?;
    let administra = administra?;
    let codigo =
        codigo_de_pin_nuevo().map_err(|_| Fallo::interno("el sistema no dio bytes al azar"))?;
    let (base, intentos) = (estado.base.clone(), estado.intentos.clone());
    let mirar = {
        let base = base.clone();
        async move {
            Ok(match base.bodega_del_panel(bodega).await? {
                None => Some(Err(CodigoError::BodegaNoExiste.into())),
                Some(vista) if vista.bodega.celular.is_none() => {
                    Some(Err(CodigoError::BodegaSinDueno.into()))
                }
                Some(_) => None,
            })
        }
    };
    let crear = async move {
        let huella = |persona| intentos.huella_de_codigo(persona, codigo.expose_secret());
        let creado = base.guardar_codigo_de_pin(administra.into(), bodega, huella);
        Ok(match creado.await? {
            CodigoCreado::Guardado { vence } => Ok(CodigoDePin {
                codigo: codigo.expose_secret().to_owned(),
                vence,
            }),
            CodigoCreado::SinDueno => Err(CodigoError::BodegaSinDueno.into()),
            CodigoCreado::NoExiste => Err(CodigoError::BodegaNoExiste.into()),
        })
    };
    let tope = Intentos::de_codigos_de_pin;
    let creado = con_tope(estado, administra, bodega, tope, mirar, crear).await?;
    Ok((StatusCode::CREATED, Json(creado)))
}

/// Libera el número de una bodega que nunca tuvo un pago. Repetirlo no cambia nada.
///
/// Nadie vuelve a entrar con ella. Sus datos no se borran.
#[utoipa::path(
    put,
    path = "/v1/panel/bodegas/{bodega_id}/liberacion",
    operation_id = "panel_liberar_numero",
    tag = "panel",
    security(("panel" = [])),
    params(("bodega_id" = Uuid, Path, description = "La bodega")),
    responses(
        (status = 200, description = "La bodega como quedó, sin `celular`", body = BodegaConPagos),
        (status = 400, description = "pedido_invalido", body = ErrorApi),
        (status = 401, description = "sesion_cerrada", body = ErrorApi),
        (status = 404, description = "bodega_no_existe", body = ErrorApi),
        (status = 409, description = "bodega_activada", body = ErrorApi),
        (status = 429, description = "demasiados_codigos", body = ErrorApi),
        (status = 503, description = "no_disponible", body = ErrorApi)
    )
)]
pub async fn liberar_numero(
    State(estado): State<Estado>,
    administra: Result<Administra, Fallo>,
    bodega: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<BodegaConPagos>, Fallo> {
    let Path(bodega) = bodega?;
    let administra = administra?;
    let base = estado.base.clone();
    let mirar = {
        let base = base.clone();
        async move { Ok(base.nada_que_liberar(bodega).await?.map(al_liberar)) }
    };
    let liberar = async move {
        let liberada = base.liberar_numero(administra.into(), bodega);
        Ok(al_liberar(liberada.await?))
    };
    let tope = Intentos::de_numeros_liberados;
    let vista = con_tope(estado, administra, bodega, tope, mirar, liberar).await?;
    Ok(con_pagos(vista))
}

fn al_liberar(liberada: Liberada) -> Result<ConPagos, Fallo> {
    match liberada {
        Liberada::Lista(vista) => Ok(vista),
        Liberada::Activada => Err(CodigoError::BodegaActivada.into()),
        Liberada::NoExiste => Err(CodigoError::BodegaNoExiste.into()),
    }
}
