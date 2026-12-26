//! Con qué sesión llega una venta y con cuál se hizo, con el rol `mb_plataforma` (spec 014,
//! ADR 0006 y 0008). Una sesión cerrada todavía entrega lo que vendió, y no recibe nada.

use dominio::horas::Tramo;

use crate::{Base, Huella, Quien};

/// Quién envía una venta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entrega {
    pub quien: Quien,
    pub sesion: Tramo,
    /// Cuándo se le quitó el acceso, si fue el dueño y no la propia persona.
    pub apartado: Option<i64>,
    /// La hora de la base al llegar el pedido.
    pub ahora: i64,
}

impl Entrega {
    /// Solo una sesión abierta recibe datos.
    pub fn abierta(&self) -> bool {
        self.sesion.cierre.is_none()
    }
}

impl Base {
    /// De quién es el token con el que llega una venta, aunque la sesión ya esté cerrada. `None` si
    /// no existe, venció, o al cambiar el PIN dejó de ser conocida.
    ///
    /// No anota el uso: eso lo hace [`Base::sesion`]. El inicio sube al milisegundo: con `floor`, lo
    /// vendido una fracción antes de entrar sería de esta sesión.
    pub async fn entrega(&self, huella: &Huella) -> Result<Option<Entrega>, sqlx::Error> {
        let fila = sqlx::query!(
            r#"SELECT s.bodega_id, s.usuario_id, s.dispositivo,
                      ceil(extract(epoch FROM s.creada_en) * 1000)::bigint AS "inicio!",
                      floor(extract(epoch FROM s.cerrada_en) * 1000)::bigint AS cierre,
                      coalesce(s.motivo_cierre IN ('cerrado_por_el_dueno', 'retirado'), false)
                          AS "apartado!",
                      floor(extract(epoch FROM now()) * 1000)::bigint AS "ahora!"
                 FROM sesiones s
                 JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
                WHERE s.huella = $1 AND s.usada_en > now() - interval '90 days'
                  AND CASE WHEN s.cerrada_en IS NULL THEN u.activo ELSE s.conocido END"#,
            &huella[..]
        )
        .fetch_optional(&self.plataforma)
        .await?;
        Ok(fila.map(|fila| Entrega {
            quien: Quien {
                bodega: fila.bodega_id,
                usuario: fila.usuario_id,
                dispositivo: fila.dispositivo,
            },
            sesion: Tramo {
                inicio: fila.inicio,
                cierre: fila.cierre,
            },
            apartado: fila.cierre.filter(|_| fila.apartado),
            ahora: fila.ahora,
        }))
    }

    /// Quién vendió a esa hora desde ese celular, y en qué sesión: la que envía, si ya había
    /// empezado; si no, la que estaba abierta, o la última en cerrarse antes (`valores.md`, «De qué
    /// sesión es una venta»). Sin ninguna, la que envía.
    pub async fn quien_vendio(
        &self,
        entrega: &Entrega,
        calculada: i64,
    ) -> Result<(Quien, Tramo), sqlx::Error> {
        let la_que_envia = (entrega.quien, entrega.sesion);
        if calculada >= entrega.sesion.inicio {
            return Ok(la_que_envia);
        }
        // Primero las que seguían abiertas; las demás, desde la última en cerrarse.
        let fila = sqlx::query!(
            r#"SELECT s.usuario_id,
                      ceil(extract(epoch FROM s.creada_en) * 1000)::bigint AS "inicio!",
                      floor(extract(epoch FROM s.cerrada_en) * 1000)::bigint AS cierre
                 FROM sesiones s
                WHERE s.bodega_id = $1 AND s.dispositivo = $2
                  AND s.creada_en <= timestamptz 'epoch' + $3::bigint * interval '1 millisecond'
                ORDER BY CASE WHEN s.cerrada_en < timestamptz 'epoch'
                                                  + $3::bigint * interval '1 millisecond'
                              THEN s.cerrada_en END DESC NULLS FIRST,
                         s.creada_en DESC, s.id DESC
                LIMIT 1"#,
            entrega.quien.bodega,
            entrega.quien.dispositivo,
            // Tan atrás puede caer que la base no tenga fecha para ella. Antes de 1970 no hay sesiones.
            calculada.max(0)
        )
        .fetch_optional(&self.plataforma)
        .await?;
        Ok(fila.map_or(la_que_envia, |fila| {
            let quien = Quien {
                usuario: fila.usuario_id,
                ..entrega.quien
            };
            let sesion = Tramo {
                inicio: fila.inicio,
                cierre: fila.cierre,
            };
            (quien, sesion)
        }))
    }
}
