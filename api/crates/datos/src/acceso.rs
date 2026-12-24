//! Cuentas y sesiones, con el rol `mb_plataforma` (ADR 0008).

use dominio::acceso::{Celular, NombreBodega};
use dominio::celulares::Modelo;
use uuid::Uuid;

use crate::bitacora::insertar;
use crate::{Accion, Base, CelularAbierto, Detalle};

/// Huella SHA-256 de un token.
pub type Huella = [u8; 32];

/// Lo que hace falta para crear una bodega con su dueño y su primera sesión.
pub struct Alta<'a> {
    pub bodega: Uuid,
    pub nombre: &'a NombreBodega,
    pub celular: &'a Celular,
    pub pin_hash: &'a str,
    pub dispositivo: Uuid,
    pub modelo: Option<&'a Modelo>,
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

/// Lo que hace falta para entrar con el PIN correcto. Sin `Debug`: lleva el PIN cifrado.
#[derive(Clone, Copy)]
pub struct Entrada<'a> {
    pub quien: Quien,
    /// El PIN cifrado contra el que se comparó.
    pub pin_hash: &'a str,
    pub huella: &'a Huella,
    pub modelo: Option<&'a Modelo>,
    /// El celular que se cierra para hacer lugar. Solo cuenta si entra el dueño.
    pub cerrar: Option<Uuid>,
}

/// Qué pasó al entrar. Solo con `Abierta` se guardó algo.
#[derive(Debug, PartialEq, Eq)]
pub enum Apertura {
    Abierta,
    /// La persona ya no está activa o su PIN ya no es el que se comparó.
    NoEntra,
    /// Plan Negocio con todos los celulares ocupados. Van solo si quien entra es el dueño.
    Llena(Vec<CelularAbierto>),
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
        let quien = Quien {
            bodega: alta.bodega,
            usuario,
            dispositivo: alta.dispositivo,
        };
        insertar(
            &mut *tx,
            quien,
            Accion::BodegaRegistrada,
            Detalle::default(),
        )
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
        sqlx::query_scalar!(
            "SELECT s.dispositivo
               FROM sesiones s
               JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
              WHERE s.huella = $1 AND s.conocido AND u.celular = $2 AND u.activo",
            &pase[..],
            celular.cifras()
        )
        .fetch_optional(&self.plataforma)
        .await
    }

    /// Abre una sesión y lo anota, si el plan deja entrar a ese celular (`valores.md` de la 013,
    /// «Entrar»).
    pub async fn abrir_sesion(&self, entrada: Entrada<'_>) -> Result<Apertura, sqlx::Error> {
        // Falta la spec 013: por ahora entra siempre, sin guardar el modelo ni cerrar ninguno.
        let Entrada {
            quien,
            pin_hash,
            huella,
            ..
        } = entrada;
        let mut tx = self.plataforma.begin().await?;
        // El bloqueo compartido espera a un cambio de PIN a medias y vuelve a mirar la fila.
        let abiertas = sqlx::query!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             SELECT bodega_id, id, $3::uuid, $4::bytea FROM usuarios
              WHERE bodega_id = $1 AND id = $2 AND activo AND pin_hash = $5
                FOR SHARE",
            quien.bodega,
            quien.usuario,
            quien.dispositivo,
            &huella[..],
            pin_hash
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if abiertas == 0 {
            return Ok(Apertura::NoEntra);
        }
        insertar(&mut *tx, quien, Accion::Ingreso, Detalle::default()).await?;
        tx.commit().await?;
        Ok(Apertura::Abierta)
    }

    /// La persona que hace el pedido, si sigue activa.
    pub async fn persona(&self, quien: Quien) -> Result<Option<Persona>, sqlx::Error> {
        sqlx::query_as!(
            Persona,
            "SELECT celular, pin_hash FROM usuarios WHERE bodega_id = $1 AND id = $2 AND activo",
            quien.bodega,
            quien.usuario
        )
        .fetch_optional(&self.plataforma)
        .await
    }

    /// Cambia el PIN, cierra las demás sesiones de la persona, hace que sus otros celulares
    /// dejen de ser conocidos y lo anota; todo o nada.
    ///
    /// Da `false`, sin cambiar nada, si el PIN ya no es `anterior` o la sesión ya se cerró.
    pub async fn cambiar_pin(&self, cambio: NuevoPin<'_>) -> Result<bool, sqlx::Error> {
        let quien = cambio.quien;
        let mut tx = self.plataforma.begin().await?;
        // El PIN va primero: toma la fila que `abrir_sesion` pide compartida.
        let cambiados = sqlx::query!(
            "UPDATE usuarios SET pin_hash = $4
              WHERE bodega_id = $1 AND id = $2 AND activo AND pin_hash = $3",
            quien.bodega,
            quien.usuario,
            cambio.anterior,
            cambio.nuevo
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if cambiados == 0 {
            return Ok(false);
        }
        let abierta = sqlx::query!(
            "SELECT id FROM sesiones
              WHERE huella = $1 AND bodega_id = $2 AND usuario_id = $3 AND cerrada_en IS NULL
                FOR UPDATE",
            &cambio.sesion[..],
            quien.bodega,
            quien.usuario
        )
        .fetch_optional(&mut *tx)
        .await?;
        if abierta.is_none() {
            // Deshacer antes de responder suelta la fila enseguida.
            tx.rollback().await?;
            return Ok(false);
        }
        // Las ya cerradas conservan cuándo y por qué, pero dejan de ser conocidas.
        sqlx::query!(
            "UPDATE sesiones
                SET conocido = false,
                    cerrada_en = coalesce(cerrada_en, now()),
                    motivo_cierre = coalesce(motivo_cierre, 'pin_cambiado')
              WHERE bodega_id = $1 AND usuario_id = $2 AND huella <> $3",
            quien.bodega,
            quien.usuario,
            &cambio.sesion[..]
        )
        .execute(&mut *tx)
        .await?;
        insertar(&mut *tx, quien, Accion::PinCambiado, Detalle::default()).await?;
        tx.commit().await?;
        Ok(true)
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
        let mut tx = self.plataforma.begin().await?;
        let cerrada = sqlx::query_as!(
            Quien,
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = $2
              WHERE huella = $1 AND cerrada_en IS NULL
              RETURNING bodega_id AS bodega, usuario_id AS usuario, dispositivo",
            &huella[..],
            motivo
        )
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(quien) = cerrada
            && motivo == "salir"
        {
            insertar(&mut *tx, quien, Accion::Salida, Detalle::default()).await?;
        }
        tx.commit().await
    }
}
