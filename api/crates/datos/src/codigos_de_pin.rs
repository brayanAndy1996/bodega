//! El código con que el dueño crea un PIN nuevo, y liberar el número de una bodega (spec 021, RF-073 y
//! RF-106; ADR 0015), con el rol `mb_plataforma`.

use dominio::celulares::{Modelo, Plan};
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::acceso::agregar_sesion;
use crate::administradores::{Hecho, anotar_del_panel};
use crate::bitacora::insertar;
use crate::celulares::{abiertos, dejar_solo_este};
use crate::intentos::olvidar_todos;
use crate::suscripcion::terminar;
use crate::{Accion, Base, ConPagos, DesdeElPanel, Detalle, Huella, Quien};

/// Qué pasó al crear un código. Solo con `Guardado` se cambió algo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodigoCreado {
    /// Cuándo vence: milisegundos desde 1970.
    Guardado { vence: i64 },
    /// Nadie entra con esa bodega.
    SinDueno,
    /// No hay esa bodega.
    NoExiste,
}

/// Lo que hace falta para crear un PIN con un código. Sin `Debug`: lleva el PIN cifrado.
#[derive(Clone, Copy)]
pub struct Restablecer<'a> {
    pub quien: Quien,
    pub codigo: &'a Huella,
    pub pin_hash: &'a str,
    /// La de la sesión que se abre.
    pub sesion: &'a Huella,
    pub modelo: Option<&'a Modelo>,
    /// Los topes de la persona que vuelven a cero, como en [`crate::Tope`].
    pub topes: &'a [Huella],
}

/// Qué pasó al usar un código. Solo con `Listo` se cambió algo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restablecido {
    /// Cuándo se creó el código: milisegundos desde 1970.
    Listo { creado: i64 },
    /// El código ya no sirve o la persona ya no está activa.
    NoSirve,
    /// Entra un vendedor y ya están ocupados todos los celulares. El código no se gastó.
    Llena,
}

/// Qué pasó al liberar un número.
#[derive(Clone, PartialEq, Eq)]
pub enum Liberada {
    /// Como está ahora. También si ya estaba liberada.
    Lista(ConPagos),
    /// Tiene algún pago anotado, aunque esté deshecho.
    Activada,
    /// No hay esa bodega.
    NoExiste,
}

/// Guarda la huella de un código para esa persona, en lugar de la que tuviera. Da cuándo vence.
pub(crate) async fn guardar_huella(
    ejecutor: impl PgExecutor<'_>,
    bodega: Uuid,
    persona: Uuid,
    huella: &Huella,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO codigos_de_pin (bodega_id, usuario_id, huella) VALUES ($1, $2, $3)
           ON CONFLICT (bodega_id, usuario_id)
              DO UPDATE SET huella = excluded.huella, creado_en = now()
           RETURNING floor(extract(epoch FROM creado_en + interval '24 hours') * 1000)::bigint
                         AS "vence!""#,
        bodega,
        persona,
        &huella[..]
    )
    .fetch_one(ejecutor)
    .await
}

impl Base {
    /// Guarda la huella de un código para el dueño activo de esa bodega, en lugar de la que tuviera, y
    /// lo anota. `huella` la calcula con el identificador de esa persona. No cambia nada más.
    pub async fn guardar_codigo_de_pin(
        &self,
        desde: DesdeElPanel,
        bodega: Uuid,
        huella: impl FnOnce(Uuid) -> Huella,
    ) -> Result<CodigoCreado, sqlx::Error> {
        // Al salir sin confirmar, la transacción se deshace. El candado es para no cruzarse con liberar.
        let Some((mut tx, _)) = self.con_candado_del_panel(desde, bodega).await? else {
            return Ok(CodigoCreado::NoExiste);
        };
        let dueno = sqlx::query_scalar!(
            "SELECT id FROM usuarios WHERE bodega_id = $1 AND rol = 'dueno' AND activo
              ORDER BY creado_en, id LIMIT 1",
            bodega
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(dueno) = dueno else {
            return Ok(CodigoCreado::SinDueno);
        };
        let vence = guardar_huella(&mut *tx, bodega, dueno, &huella(dueno)).await?;
        let detalle = Detalle {
            objeto: Some(dueno),
            ..Detalle::default()
        };
        let (quien, hecho) = (desde.quien.administrador, Hecho::CodigoDePinCreado);
        anotar_del_panel(&mut *tx, quien, hecho, Some(bodega), detalle).await?;
        tx.commit().await?;
        Ok(CodigoCreado::Guardado { vence })
    }

    /// Si ese código sirve ahora para esa persona. No lo gasta: eso lo hace
    /// [`Base::crear_pin_con_codigo`], que lo mira otra vez.
    pub async fn codigo_de_pin_sirve(
        &self,
        bodega: Uuid,
        usuario: Uuid,
        codigo: &Huella,
    ) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT FROM codigos_de_pin c
                     JOIN usuarios u ON u.bodega_id = c.bodega_id AND u.id = c.usuario_id
                    WHERE c.bodega_id = $1 AND c.usuario_id = $2 AND c.huella = $3
                      AND c.creado_en > now() - interval '24 hours' AND u.activo) AS "sirve!""#,
            bodega,
            usuario,
            &codigo[..]
        )
        .fetch_one(&self.plataforma)
        .await
    }

    /// Gasta el código, cambia el PIN, cierra las demás sesiones de la persona y abre una; todo o nada
    /// (`valores.md`, «Usar el código»). Un vendedor, además, solo si queda lugar para su celular.
    pub async fn crear_pin_con_codigo(
        &self,
        restablecer: Restablecer<'_>,
    ) -> Result<Restablecido, sqlx::Error> {
        let quien = restablecer.quien;
        // Al salir sin confirmar, la transacción se deshace y el código no se gasta.
        let Some((mut tx, plan)) = self.con_candado_si_existe(quien.bodega).await? else {
            return Ok(Restablecido::NoSirve);
        };
        // La persona, antes que su código: otra bodega puede estar soltando su número sin este candado.
        let es_dueno = sqlx::query_scalar!(
            r#"SELECT rol = 'dueno' AS "es_dueno!" FROM usuarios
                WHERE bodega_id = $1 AND id = $2 AND activo FOR NO KEY UPDATE"#,
            quien.bodega,
            quien.usuario
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(es_dueno) = es_dueno else {
            return Ok(Restablecido::NoSirve);
        };
        // En Básico no entra ningún vendedor.
        if !es_dueno && plan.tope_de_vendedores() == 0 {
            return Ok(Restablecido::NoSirve);
        }
        // De varios con el mismo código, los demás esperan el candado y ya no lo encuentran.
        let creado = sqlx::query_scalar!(
            r#"DELETE FROM codigos_de_pin
                WHERE bodega_id = $1 AND usuario_id = $2 AND huella = $3
                  AND creado_en > now() - interval '24 hours'
               RETURNING floor(extract(epoch FROM creado_en) * 1000)::bigint AS "creado!""#,
            quien.bodega,
            quien.usuario,
            &restablecer.codigo[..]
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(creado) = creado else {
            return Ok(Restablecido::NoSirve);
        };
        sqlx::query!(
            "UPDATE usuarios SET pin_hash = $3 WHERE bodega_id = $1 AND id = $2",
            quien.bodega,
            quien.usuario,
            restablecer.pin_hash
        )
        .execute(&mut *tx)
        .await?;
        let habia = abiertos(&mut *tx, quien.bodega, None).await?.len();
        // Las ya cerradas conservan cuándo y por qué, pero dejan de ser conocidas.
        sqlx::query!(
            "UPDATE sesiones
                SET conocido = false,
                    cerrada_en = coalesce(cerrada_en, now()),
                    motivo_cierre = coalesce(motivo_cierre, 'pin_restablecido')
              WHERE bodega_id = $1 AND usuario_id = $2",
            quien.bodega,
            quien.usuario
        )
        .execute(&mut *tx)
        .await?;
        if plan == Plan::Basico {
            dejar_solo_este(&mut tx, quien).await?;
        } else if !es_dueno {
            // Al dueño no se le mira el tope: si no, cinco vendedores lo dejarían afuera. Los que tenía esta
            // persona ya no cuentan y, como al entrar, si había de más no se empeora.
            let quedan = abiertos(&mut *tx, quien.bodega, None).await?;
            let este = quedan.iter().any(|a| a.dispositivo == quien.dispositivo);
            let quedarian = quedan.len() + usize::from(!este);
            if quedarian > plan.tope_de_celulares() as usize && quedarian > habia {
                return Ok(Restablecido::Llena);
            }
        }
        agregar_sesion(&mut *tx, quien, restablecer.sesion, restablecer.modelo).await?;
        insertar(&mut *tx, quien, Accion::PinRestablecido, Detalle::default()).await?;
        olvidar_todos(&mut tx, restablecer.topes).await?;
        tx.commit().await?;
        Ok(Restablecido::Listo { creado })
    }

    /// Lo que respondería [`Base::liberar_numero`] si no va a cambiar nada. `None` si hay a quién sacar.
    /// Lo decide ella, que lo mira otra vez con el candado.
    pub async fn nada_que_liberar(&self, bodega: Uuid) -> Result<Option<Liberada>, sqlx::Error> {
        let Some(vista) = self.bodega_del_panel(bodega).await? else {
            return Ok(Some(Liberada::NoExiste));
        };
        if !vista.pagos.is_empty() {
            return Ok(Some(Liberada::Activada));
        }
        let hay_alguien = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM usuarios WHERE bodega_id = $1 AND activo) AS "hay!""#,
            bodega
        )
        .fetch_one(&self.plataforma)
        .await?;
        Ok((!hay_alguien).then_some(Liberada::Lista(vista)))
    }

    /// Desactiva a las personas de una bodega que nunca tuvo un pago, y cierra sus sesiones. Todo o
    /// nada (`valores.md`, «Liberar»).
    pub async fn liberar_numero(
        &self,
        desde: DesdeElPanel,
        bodega: Uuid,
    ) -> Result<Liberada, sqlx::Error> {
        // Al salir sin confirmar, la transacción se deshace.
        let Some((mut tx, _)) = self.con_candado_del_panel(desde, bodega).await? else {
            return Ok(Liberada::NoExiste);
        };
        let pagada = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM pagos_suscripcion WHERE bodega_id = $1) AS "pagada!""#,
            bodega
        )
        .fetch_one(&mut *tx)
        .await?;
        if pagada {
            return Ok(Liberada::Activada);
        }
        let salen = sqlx::query!(
            "UPDATE usuarios SET activo = false WHERE bodega_id = $1 AND activo",
            bodega
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if salen > 0 {
            sqlx::query!(
                "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'numero_liberado'
                  WHERE bodega_id = $1 AND cerrada_en IS NULL",
                bodega
            )
            .execute(&mut *tx)
            .await?;
            sqlx::query!("DELETE FROM codigos_de_pin WHERE bodega_id = $1", bodega)
                .execute(&mut *tx)
                .await?;
            let (quien, hecho) = (desde.quien.administrador, Hecho::NumeroLiberado);
            let nada = Detalle::default();
            anotar_del_panel(&mut *tx, quien, hecho, Some(bodega), nada).await?;
        }
        Ok(Liberada::Lista(terminar(tx, bodega).await?))
    }
}
