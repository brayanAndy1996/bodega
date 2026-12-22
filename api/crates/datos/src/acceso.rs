//! Cuentas y sesiones, con el rol `mb_plataforma` (ADR 0008).

use dominio::acceso::{Celular, NombreBodega};
use uuid::Uuid;

use crate::Base;

/// Huella SHA-256 de un token.
pub type Huella = [u8; 32];

/// Lo que hace falta para crear una bodega con su dueño y su primera sesión.
pub struct Alta<'a> {
    pub bodega: Uuid,
    pub nombre: &'a NombreBodega,
    pub celular: &'a Celular,
    pub pin_hash: &'a str,
    pub dispositivo: Uuid,
    pub huella: &'a Huella,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResultadoAlta {
    Creada,
    /// Ya hay una bodega con ese identificador, o una cuenta activa con ese celular.
    /// No se guardó nada.
    YaExiste,
}

/// Cuenta activa de un celular. Sin `Debug`: lleva el PIN cifrado.
pub struct Cuenta {
    pub bodega: Uuid,
    pub nombre_bodega: String,
    pub usuario: Uuid,
    pub pin_hash: String,
}

/// Quién hace un pedido, y desde qué celular.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quien {
    pub bodega: Uuid,
    pub usuario: Uuid,
    pub dispositivo: Uuid,
}

/// Con qué entra una persona activa. Sin `Debug`: lleva el PIN cifrado.
pub struct Persona {
    pub celular: String,
    pub pin_hash: String,
}

/// Lo que hace falta para cambiar un PIN. Sin `Debug`: lleva los PIN cifrados.
pub struct NuevoPin<'a> {
    pub quien: Quien,
    /// La sesión que lo pide: es la única que sigue abierta.
    pub sesion: &'a Huella,
    /// El PIN cifrado contra el que se comparó.
    pub anterior: &'a str,
    pub nuevo: &'a str,
}

impl Base {
    /// Crea bodega, dueño y sesión, o nada.
    pub async fn dar_de_alta(&self, alta: Alta<'_>) -> Result<ResultadoAlta, sqlx::Error> {
        let mut tx = self.plataforma.begin().await?;
        // Al salir sin confirmar, la transacción se deshace.
        let bodegas = sqlx::query!(
            "INSERT INTO bodegas (id, nombre) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            alta.bodega,
            alta.nombre.texto()
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if bodegas == 0 {
            return Ok(ResultadoAlta::YaExiste);
        }
        let usuario = sqlx::query_scalar!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ($1, $2, 'dueno', $3) ON CONFLICT DO NOTHING RETURNING id",
            alta.bodega,
            alta.celular.cifras(),
            alta.pin_hash
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(usuario) = usuario else {
            return Ok(ResultadoAlta::YaExiste);
        };
        sqlx::query!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             VALUES ($1, $2, $3, $4)",
            alta.bodega,
            usuario,
            alta.dispositivo,
            &alta.huella[..]
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(ResultadoAlta::Creada)
    }

    /// La cuenta activa de un celular, si tiene.
    pub async fn cuenta(&self, celular: &Celular) -> Result<Option<Cuenta>, sqlx::Error> {
        sqlx::query_as!(
            Cuenta,
            "SELECT u.bodega_id AS bodega, b.nombre AS nombre_bodega, u.id AS usuario, u.pin_hash
               FROM usuarios u
               JOIN bodegas b ON b.id = u.bodega_id
              WHERE u.celular = $1 AND u.activo",
            celular.cifras()
        )
        .fetch_optional(&self.plataforma)
        .await
    }

    /// Desde qué celular se abrió la sesión de `pase`, si es de la cuenta activa de ese celular
    /// y sigue siendo conocida. Que esté cerrada no importa.
    pub async fn celular_conocido(
        &self,
        celular: &Celular,
        pase: &Huella,
    ) -> Result<Option<Uuid>, sqlx::Error> {
        todo!()
    }

    /// Abre una sesión más y lo anota. No cierra ninguna.
    ///
    /// Da `false`, sin guardar nada, si la persona ya no está activa o su PIN ya no es
    /// `pin_hash`, el que se comparó.
    pub async fn abrir_sesion(
        &self,
        quien: Quien,
        pin_hash: &str,
        huella: &Huella,
    ) -> Result<bool, sqlx::Error> {
        todo!()
    }

    /// La persona que hace el pedido, si sigue activa.
    pub async fn persona(&self, quien: Quien) -> Result<Option<Persona>, sqlx::Error> {
        todo!()
    }

    /// Cambia el PIN, cierra las demás sesiones de la persona, hace que sus otros celulares
    /// dejen de ser conocidos y lo anota; todo o nada.
    ///
    /// Da `false`, sin cambiar nada, si el PIN ya no es `anterior` o la sesión ya se cerró.
    pub async fn cambiar_pin(&self, cambio: NuevoPin<'_>) -> Result<bool, sqlx::Error> {
        todo!()
    }

    /// De quién es una sesión que sigue abierta. Anota el uso como máximo una vez al día.
    pub async fn sesion(&self, huella: &Huella) -> Result<Option<Quien>, sqlx::Error> {
        let abierta = sqlx::query!(
            r#"SELECT s.bodega_id, s.usuario_id, s.dispositivo,
                      s.usada_en < now() - interval '1 day' AS "por_anotar!"
                 FROM sesiones s
                 JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
                WHERE s.huella = $1 AND s.cerrada_en IS NULL AND u.activo
                  AND s.usada_en > now() - interval '90 days'"#,
            &huella[..]
        )
        .fetch_optional(&self.plataforma)
        .await?;
        let Some(sesion) = abierta else {
            return Ok(None);
        };
        if sesion.por_anotar {
            sqlx::query!(
                "UPDATE sesiones SET usada_en = now() WHERE huella = $1",
                &huella[..]
            )
            .execute(&self.plataforma)
            .await?;
        }
        Ok(Some(Quien {
            bodega: sesion.bodega_id,
            usuario: sesion.usuario_id,
            dispositivo: sesion.dispositivo,
        }))
    }

    /// Cierra una sesión abierta y lo anota. Cerrarla otra vez no cambia nada.
    pub async fn cerrar_sesion(&self, huella: &Huella, motivo: &str) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = $2
              WHERE huella = $1 AND cerrada_en IS NULL",
            &huella[..],
            motivo
        )
        .execute(&self.plataforma)
        .await?;
        Ok(())
    }
}
