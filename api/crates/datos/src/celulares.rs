//! Los celulares con la sesión abierta en una bodega, con el rol `mb_plataforma` (spec 013,
//! ADR 0008). Un celular es un `dispositivo`, aunque tenga varias sesiones o entren varias personas.

use std::fmt;

use dominio::celulares::Plan;
use sqlx::{PgConnection, PgExecutor, Postgres, Transaction};
use uuid::Uuid;

use crate::bitacora::insertar;
use crate::{Accion, Base, Detalle, Huella, Quien, Rol};

/// Un celular con alguna sesión que sirve. No dice su `dispositivo`: quien lo copie entraría como él.
#[derive(Clone, PartialEq, Eq)]
pub struct CelularAbierto {
    /// El de su sesión más nueva.
    pub id: Uuid,
    pub modelo: Option<String>,
    /// Cuándo empezó esa sesión: milisegundos desde 1970.
    pub entro: i64,
    /// El último uso de cualquiera de sus sesiones: milisegundos desde 1970.
    pub usado: i64,
    /// Es el que lo pregunta.
    pub este: bool,
    /// El vendedor de esa sesión. Vacío si es el dueño.
    pub persona: Option<String>,
}

// A mano: el nombre del vendedor no debe llegar a un registro.
impl fmt::Debug for CelularAbierto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CelularAbierto")
            .field("id", &self.id)
            .field("modelo", &self.modelo)
            .field("entro", &self.entro)
            .field("usado", &self.usado)
            .field("este", &self.este)
            .finish_non_exhaustive()
    }
}

/// Los de una bodega, como los ve el dueño: primero el suyo y después del último usado al más
/// antiguo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Abiertos {
    pub celulares: Vec<CelularAbierto>,
    pub tope: u32,
}

/// Qué pasó al cerrar un celular.
#[derive(Debug, PartialEq, Eq)]
pub enum Cerrado {
    /// Los que quedan. También si ya estaba cerrado.
    Listo(Abiertos),
    /// La bodega nunca tuvo esa sesión.
    NoExiste,
    /// Quien lo pide ya no tiene la suya: alguien lo cerró mientras esperaba. No se cerró nada.
    SesionCerrada,
}

/// Por qué se cerró una sesión, cuando a la persona le sirve saberlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cierre {
    /// Plan Básico: entraron desde otro celular.
    OtroCelular,
    /// El dueño lo cerró desde otro.
    Dueno,
    /// La bodega quedó en plan Básico desde el panel.
    CambioDePlan,
    /// Lo mismo, a un vendedor: ya no puede entrar.
    PlanSinVendedores,
    /// Se creó un PIN nuevo con un código del administrador.
    PinRestablecido,
    /// Lo mismo, a un vendedor, con un código de su dueño.
    PinDeVendedor,
    /// El número era de otra persona y se liberó desde el panel.
    NumeroLiberado,
    /// Lo mismo, a un vendedor de esa bodega.
    BodegaLiberada,
    /// El dueño le quitó el acceso a la persona.
    Retirado,
}

/// Qué contarle a esa persona de un cierre. A quien ya no tiene acceso, solo lo que se lo quitó.
pub(crate) fn leer_cierre(motivo: Option<&str>, rol: Rol, activo: bool) -> Option<Cierre> {
    match (motivo?, rol) {
        ("retirado", _) => Some(Cierre::Retirado),
        ("numero_liberado", Rol::Dueno) => Some(Cierre::NumeroLiberado),
        ("numero_liberado", Rol::Vendedor) => Some(Cierre::BodegaLiberada),
        ("cambio_de_plan", Rol::Vendedor) => Some(Cierre::PlanSinVendedores),
        _ if !activo => None,
        ("cambio_de_plan", Rol::Dueno) => Some(Cierre::CambioDePlan),
        ("otro_celular", _) => Some(Cierre::OtroCelular),
        ("cerrado_por_el_dueno", _) => Some(Cierre::Dueno),
        ("pin_restablecido", Rol::Dueno) => Some(Cierre::PinRestablecido),
        ("pin_restablecido", Rol::Vendedor) => Some(Cierre::PinDeVendedor),
        _ => None,
    }
}

/// Un celular abierto y su `dispositivo`, que no sale de este crate.
pub(crate) struct Abierto {
    pub(crate) dispositivo: Uuid,
    pub(crate) celular: CelularAbierto,
}

/// Los que ve el dueño.
pub(crate) fn a_la_vista(abiertos: Vec<Abierto>) -> Vec<CelularAbierto> {
    abiertos.into_iter().map(|a| a.celular).collect()
}

/// Un plan que no se conoce es una falla: nunca se trata como Negocio.
pub(crate) fn leer_plan(texto: &str) -> Result<Plan, sqlx::Error> {
    Plan::leer(texto).ok_or_else(|| sqlx::Error::Decode("el plan no se conoce".into()))
}

/// Los celulares abiertos de una bodega, en el orden de la lista. Es el único lugar que dice qué es
/// uno: tiene alguna sesión sin cerrar, usada en los últimos 90 días y de una persona activa.
///
/// `este` es el de la sesión `sesion`, y solo si esa misma sesión sirve.
pub(crate) async fn abiertos(
    ejecutor: impl PgExecutor<'_>,
    bodega: Uuid,
    sesion: Option<&Huella>,
) -> Result<Vec<Abierto>, sqlx::Error> {
    let filas = sqlx::query!(
        r#"SELECT s.dispositivo,
                  (array_agg(s.id ORDER BY s.creada_en DESC, s.id DESC))[1] AS "id!",
                  (array_agg(s.modelo ORDER BY s.creada_en DESC, s.id DESC))[1] AS modelo,
                  floor(extract(epoch FROM max(s.creada_en)) * 1000)::bigint AS "entro!",
                  floor(extract(epoch FROM max(s.usada_en)) * 1000)::bigint AS "usado!",
                  coalesce(bool_or(s.huella = $2), false) AS "este!",
                  (array_agg(CASE WHEN u.rol = 'vendedor' THEN coalesce(u.nombre, 'Vendedor') END
                             ORDER BY s.creada_en DESC, s.id DESC))[1] AS persona
             FROM sesiones s
             JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
            WHERE s.bodega_id = $1 AND s.cerrada_en IS NULL AND u.activo
              AND s.usada_en > now() - interval '90 days'
            GROUP BY s.dispositivo
            ORDER BY 6 DESC, 5 DESC, 4 DESC, 2"#,
        bodega,
        sesion.map(|huella| &huella[..])
    )
    .fetch_all(ejecutor)
    .await?;
    let abiertos = filas.into_iter().map(|fila| Abierto {
        dispositivo: fila.dispositivo,
        celular: CelularAbierto {
            id: fila.id,
            modelo: fila.modelo,
            entro: fila.entro,
            usado: fila.usado,
            este: fila.este,
            persona: fila.persona,
        },
    });
    Ok(abiertos.collect())
}

/// De qué celular es una sesión de la bodega, abierta o cerrada.
pub(crate) async fn dispositivo_de(
    ejecutor: impl PgExecutor<'_>,
    bodega: Uuid,
    sesion: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT dispositivo FROM sesiones WHERE bodega_id = $1 AND id = $2",
        bodega,
        sesion
    )
    .fetch_optional(ejecutor)
    .await
}

/// Cierra todas las sesiones de `dispositivo` y lo anota si `estaba_abierto`, con el identificador que
/// se pidió. Necesita el candado de la bodega.
pub(crate) async fn cerrar_dispositivo(
    conexion: &mut PgConnection,
    quien: Quien,
    dispositivo: Uuid,
    pedido: Uuid,
    estaba_abierto: bool,
) -> Result<(), sqlx::Error> {
    let abierto = estaba_abierto.then_some((dispositivo, pedido));
    cerrar_dispositivos(conexion, quien, &[dispositivo], abierto.as_slice()).await?;
    Ok(())
}

/// Cierra todas las sesiones de esos `dispositivos` que nadie cerró, también las que ya no servían: si
/// no, revivirían al activar a su persona. En todas las que tuvieron, también las que ya estaban
/// cerradas, queda cuándo se les quitó el acceso. Anota y cuenta los que estaban `abiertos`: cada uno va
/// con el identificador que se anota. Necesita el candado de la bodega.
async fn cerrar_dispositivos(
    conexion: &mut PgConnection,
    quien: Quien,
    dispositivos: &[Uuid],
    abiertos: &[(Uuid, Uuid)],
) -> Result<u32, sqlx::Error> {
    let cerrados = sqlx::query_scalar!(
        r#"WITH cerradas AS (
               UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'cerrado_por_el_dueno'
                WHERE bodega_id = $1 AND dispositivo = ANY($2) AND cerrada_en IS NULL
                RETURNING dispositivo)
           SELECT DISTINCT dispositivo AS "dispositivo!" FROM cerradas"#,
        quien.bodega,
        dispositivos
    )
    .fetch_all(&mut *conexion)
    .await?;
    // Aparte: «Salir» pudo cerrar una mientras la primera orden esperaba su fila.
    sqlx::query!(
        "UPDATE sesiones SET apartada_en = now()
          WHERE bodega_id = $1 AND dispositivo = ANY($2) AND apartada_en IS NULL",
        quien.bodega,
        dispositivos
    )
    .execute(&mut *conexion)
    .await?;
    let mut cuantos = 0;
    for (dispositivo, pedido) in abiertos {
        // «Salir» no espera el candado: pudo cerrarlo recién.
        if cerrados.contains(dispositivo) {
            let detalle = Detalle {
                objeto: Some(*pedido),
                ..Detalle::default()
            };
            insertar(&mut *conexion, quien, Accion::CelularCerrado, detalle).await?;
            cuantos += 1;
        }
    }
    Ok(cuantos)
}

/// Cierra todos los celulares de la bodega menos el de `quien`, sean de quien sean, y da cuántos estaban
/// abiertos. Necesita el candado de la bodega.
pub(crate) async fn cerrar_los_demas(
    conexion: &mut PgConnection,
    quien: Quien,
) -> Result<u32, sqlx::Error> {
    let abiertos = abiertos(&mut *conexion, quien.bodega, None).await?;
    let otros: Vec<(Uuid, Uuid)> = abiertos
        .iter()
        .filter(|a| a.dispositivo != quien.dispositivo)
        .map(|a| (a.dispositivo, a.celular.id))
        .collect();
    // También los que ya no contaban como abiertos.
    let sin_cerrar = sqlx::query_scalar!(
        "SELECT DISTINCT dispositivo FROM sesiones
          WHERE bodega_id = $1 AND dispositivo <> $2 AND cerrada_en IS NULL",
        quien.bodega,
        quien.dispositivo
    )
    .fetch_all(&mut *conexion)
    .await?;
    cerrar_dispositivos(conexion, quien, &sin_cerrar, &otros).await
}

/// En plan Básico, al entrar en un celular salen los demás. Necesita el candado de la bodega.
pub(crate) async fn dejar_solo_este(
    conexion: &mut PgConnection,
    quien: Quien,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'otro_celular'
          WHERE bodega_id = $1 AND dispositivo <> $2 AND cerrada_en IS NULL",
        quien.bodega,
        quien.dispositivo
    )
    .execute(conexion)
    .await?;
    Ok(())
}

/// La bodega pasó de Negocio a Básico: queda abierto un solo celular, el que el dueño usó último o, si
/// no tiene ninguno, el último que usó alguien. Cuentan los mismos que en [`abiertos`]. Necesita el
/// candado de la bodega.
pub(crate) async fn dejar_uno(
    conexion: &mut PgConnection,
    bodega: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'cambio_de_plan'
          WHERE bodega_id = $1 AND cerrada_en IS NULL
            AND dispositivo IS DISTINCT FROM (
                SELECT s.dispositivo
                  FROM sesiones s
                  JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
                 WHERE s.bodega_id = $1 AND s.cerrada_en IS NULL AND u.activo
                   AND s.usada_en > now() - interval '90 days'
                 ORDER BY u.rol = 'dueno' DESC, s.usada_en DESC, s.creada_en DESC, s.id
                 LIMIT 1)",
        bodega
    )
    .execute(conexion)
    .await?;
    Ok(())
}

impl Base {
    /// Una transacción con el candado de la bodega (ADR 0007) y el plan que tiene. Entrar, salir de todo un
    /// celular, cerrar uno, cambiar el PIN, crearlo con un código, liberar el número y dar o quitar acceso
    /// empiezan aquí, antes de tocar otra fila: así no se traban.
    ///
    /// Falla con `RowNotFound` si la bodega no existe.
    pub(crate) async fn con_candado(
        &self,
        bodega: Uuid,
    ) -> Result<(Transaction<'static, Postgres>, Plan), sqlx::Error> {
        let mut tx = self.plataforma.begin().await?;
        // Sin `KEY`: agregar una fila que apunta a la bodega no tiene por qué esperar.
        let plan = sqlx::query_scalar!(
            "SELECT plan FROM bodegas WHERE id = $1 FOR NO KEY UPDATE",
            bodega
        )
        .fetch_one(&mut *tx)
        .await?;
        Ok((tx, leer_plan(&plan)?))
    }

    /// Los celulares abiertos de la bodega de `quien`. `sesion` dice cuál es el suyo.
    pub async fn celulares(&self, quien: Quien, sesion: &Huella) -> Result<Abiertos, sqlx::Error> {
        let plan = sqlx::query_scalar!("SELECT plan FROM bodegas WHERE id = $1", quien.bodega)
            .fetch_one(&self.plataforma)
            .await?;
        let tope = leer_plan(&plan)?.tope_de_celulares();
        let abiertos = abiertos(&self.plataforma, quien.bodega, Some(sesion)).await?;
        Ok(Abiertos {
            celulares: a_la_vista(abiertos),
            tope,
        })
    }

    /// Cierra todas las sesiones del celular de `celular` y lo anota (`valores.md`, «Cerrar un
    /// celular»).
    pub async fn cerrar_celular(
        &self,
        quien: Quien,
        sesion: &Huella,
        celular: Uuid,
    ) -> Result<Cerrado, sqlx::Error> {
        // Al salir sin confirmar, la transacción se deshace.
        let (mut tx, plan) = self.con_candado(quien.bodega).await?;
        let mut abiertos = abiertos(&mut *tx, quien.bodega, Some(sesion)).await?;
        if !abiertos.iter().any(|a| a.celular.este) {
            return Ok(Cerrado::SesionCerrada);
        }
        let Some(dispositivo) = dispositivo_de(&mut *tx, quien.bodega, celular).await? else {
            return Ok(Cerrado::NoExiste);
        };
        let habia = abiertos.len();
        abiertos.retain(|a| a.dispositivo != dispositivo);
        let estaba_abierto = abiertos.len() < habia;
        cerrar_dispositivo(&mut tx, quien, dispositivo, celular, estaba_abierto).await?;
        tx.commit().await?;
        Ok(Cerrado::Listo(Abiertos {
            celulares: a_la_vista(abiertos),
            tope: plan.tope_de_celulares(),
        }))
    }

    /// Por qué ya no sirve ese token, si hay algo que contarle a su persona.
    pub async fn por_que_se_cerro(&self, sesion: &Huella) -> Result<Option<Cierre>, sqlx::Error> {
        let sesion = sqlx::query!(
            "SELECT s.motivo_cierre, u.rol, u.activo
               FROM sesiones s
               JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
              WHERE s.huella = $1",
            &sesion[..]
        )
        .fetch_optional(&self.plataforma)
        .await?;
        Ok(sesion
            .and_then(|s| leer_cierre(s.motivo_cierre.as_deref(), Rol::leer(&s.rol), s.activo)))
    }
}
