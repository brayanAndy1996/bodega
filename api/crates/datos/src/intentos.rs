//! Cuentas de intentos con tope (RF-080 a RF-082, ADR 0008). Viven en la base: ni reiniciar el
//! servidor ni enviar varios a la vez las evita.

use std::time::Duration;

use dominio::acceso::Celular;
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{Accion, Base, Huella};

/// Cuántos intentos se aceptan en una cuenta.
pub struct Tope {
    /// Qué se cuenta, sin decir de quién: una huella hecha con la clave del servidor.
    pub clave: Huella,
    pub maximo: i32,
    /// Solo cuentan los de este último tiempo.
    pub ventana: Duration,
    /// Lo que se espera al llegar al máximo; después se empieza de cero. Sin bloqueo, se espera
    /// a que el más viejo salga de la ventana.
    pub bloqueo: Option<Duration>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Conteo {
    /// Quedó contado en todos los topes. `bloquea`: con este se llegó a un máximo con bloqueo.
    Contado { bloquea: bool },
    /// No se contó en ninguno. `cual` es el primer tope lleno.
    Rechazado { cual: usize, espera: Duration },
}

impl Base {
    /// Cuenta un intento **antes** de comprobarlo, en todos los topes o en ninguno.
    pub async fn contar_intento(&self, topes: &[Tope]) -> Result<Conteo, sqlx::Error> {
        // Las filas se toman siempre por orden de clave: así dos pedidos no se traban.
        let mut orden: Vec<(usize, &Tope)> = topes.iter().enumerate().collect();
        orden.sort_by_key(|(_, tope)| tope.clave);

        let mut tx = self.plataforma.begin().await?;
        let mut bloquea = false;
        // Se prueban todos: el primer lleno es el primero de `topes`, no el de menor clave.
        let mut lleno: Option<(usize, &Tope)> = None;
        for (puesto, tope) in orden {
            match sumar(&mut tx, tope).await? {
                Some(llega) => bloquea |= llega,
                None if lleno.is_none_or(|(primero, _)| puesto < primero) => {
                    lleno = Some((puesto, tope));
                }
                None => {}
            }
        }
        let Some((cual, tope)) = lleno else {
            tx.commit().await?;
            return Ok(Conteo::Contado { bloquea });
        };
        let espera = espera(&mut tx, tope).await?;
        tx.rollback().await?;
        Ok(Conteo::Rechazado { cual, espera })
    }

    /// El intento no era un error: quita uno de cada cuenta, y el bloqueo que haya causado.
    pub async fn devolver_intento(&self, claves: &[Huella]) -> Result<(), sqlx::Error> {
        let mut claves = claves.to_vec();
        claves.sort_unstable();
        let mut tx = self.plataforma.begin().await?;
        for clave in claves {
            // Se quita el más nuevo. Un bloqueo ya vencido se deja: esa cuenta empieza de cero.
            sqlx::query!(
                "UPDATE intentos_ingreso
                    SET fallos = fallos[1:cardinality(fallos) - 1], bloqueado_hasta = NULL
                  WHERE clave = $1
                    AND (bloqueado_hasta IS NULL OR bloqueado_hasta > clock_timestamp())",
                &clave[..]
            )
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await
    }

    /// Deja una cuenta en cero.
    pub async fn olvidar_intentos(&self, clave: &Huella) -> Result<(), sqlx::Error> {
        dejar_en_cero(&self.plataforma, clave).await
    }

    /// Anota un bloqueo en la cuenta activa de ese celular. Sin cuenta, no hace nada.
    /// `desde` es el celular conocido; `None` si nunca entró.
    pub async fn anotar_bloqueo(
        &self,
        celular: &Celular,
        desde: Option<Uuid>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
             SELECT bodega_id, id, $2::uuid, $3::text FROM usuarios WHERE celular = $1 AND activo",
            celular.cifras(),
            desde,
            Accion::IngresoBloqueado.nombre()
        )
        .execute(&self.plataforma)
        .await?;
        Ok(())
    }
}

async fn dejar_en_cero(ejecutor: impl PgExecutor<'_>, clave: &Huella) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE intentos_ingreso SET fallos = '{}', bloqueado_hasta = NULL WHERE clave = $1",
        &clave[..]
    )
    .execute(ejecutor)
    .await?;
    Ok(())
}

/// Deja varias cuentas en cero dentro de una transacción. Por orden de clave, como al contar: así no se
/// traba con un intento.
pub(crate) async fn olvidar_todos(
    conexion: &mut PgConnection,
    claves: &[Huella],
) -> Result<(), sqlx::Error> {
    let mut claves = claves.to_vec();
    claves.sort_unstable();
    for clave in &claves {
        dejar_en_cero(&mut *conexion, clave).await?;
    }
    Ok(())
}

/// Cuenta el intento en una sola sentencia: la fila queda tomada mientras se mira y se suma.
/// `None` si está llena; si no, si con este empieza un bloqueo.
///
/// La hora es `clock_timestamp()`: con `now()`, quien esperó la fila usaría la de antes de esperar.
async fn sumar(conexion: &mut PgConnection, tope: &Tope) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO intentos_ingreso AS i (clave, fallos, bloqueado_hasta)
           VALUES ($1, ARRAY[clock_timestamp()],
                   CASE WHEN $2::int <= 1 THEN clock_timestamp() + make_interval(secs => $4) END)
           ON CONFLICT (clave) DO UPDATE
              SET (fallos, bloqueado_hasta) = (
                  SELECT v.fallos || clock_timestamp(),
                         CASE WHEN cardinality(v.fallos) + 1 >= $2
                              THEN clock_timestamp() + make_interval(secs => $4) END
                    -- Tras un bloqueo vencido no queda ninguno vigente.
                    FROM (SELECT ARRAY(
                              SELECT f FROM unnest(i.fallos) f
                               WHERE i.bloqueado_hasta IS NULL
                                 AND f > clock_timestamp() - make_interval(secs => $3)
                               ORDER BY f) AS fallos) v)
            WHERE i.bloqueado_hasta <= clock_timestamp()
               OR (i.bloqueado_hasta IS NULL
                   AND (SELECT count(*) FROM unnest(i.fallos) f
                         WHERE f > clock_timestamp() - make_interval(secs => $3)) < $2)
           RETURNING bloqueado_hasta IS NOT NULL AS "bloquea!""#,
        &tope.clave[..],
        tope.maximo,
        tope.ventana.as_secs_f64(),
        tope.bloqueo.map(|bloqueo| bloqueo.as_secs_f64())
    )
    .fetch_optional(conexion)
    .await
}

/// Cuánto falta para que un tope lleno acepte otro intento.
async fn espera(conexion: &mut PgConnection, tope: &Tope) -> Result<Duration, sqlx::Error> {
    let segundos = sqlx::query_scalar!(
        "SELECT extract(epoch FROM coalesce(
                    bloqueado_hasta,
                    (SELECT min(f) FROM unnest(fallos) f
                      WHERE f > clock_timestamp() - make_interval(secs => $2))
                        + make_interval(secs => $2)
                ) - clock_timestamp())::float8
           FROM intentos_ingreso WHERE clave = $1",
        &tope.clave[..],
        tope.ventana.as_secs_f64()
    )
    .fetch_one(conexion)
    .await?;
    // Si venció justo ahora, igual se pide esperar un segundo.
    Ok(Duration::from_secs_f64(segundos.unwrap_or(0.0).max(1.0)))
}
