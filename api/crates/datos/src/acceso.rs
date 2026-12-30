//! Cuentas y sesiones, con el rol `mb_plataforma` (ADR 0008).

use dominio::acceso::{Celular, NombreBodega};
use dominio::celulares::{Modelo, Plan};
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::bitacora::insertar;
use crate::celulares::{
    a_la_vista, abiertos, cerrar_dispositivo, cerrar_los_demas, dejar_solo_este, dispositivo_de,
};
use crate::{Accion, Base, CelularAbierto, Detalle, Rol};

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
    /// Vacío: es un vendedor que todavía no usó su código. Se responde como si no hubiera cuenta.
    pub pin_hash: Option<String>,
    pub rol: Rol,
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
    /// Cierra antes todos los demás de la bodega. También, solo si entra el dueño. Manda sobre `cerrar`.
    pub cerrar_los_demas: bool,
}

/// Qué pasó al entrar. Solo con `Abierta` se guardó algo.
#[derive(Debug, PartialEq, Eq)]
pub enum Apertura {
    /// `cerrados`: cuántos celulares abiertos cerró `cerrar_los_demas`.
    Abierta { cerrados: u32 },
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

/// La fila de una sesión que se abre, dentro de la transacción que la abre.
pub(crate) async fn agregar_sesion(
    ejecutor: impl PgExecutor<'_>,
    quien: Quien,
    huella: &Huella,
    modelo: Option<&Modelo>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, modelo)
         VALUES ($1, $2, $3, $4, $5)",
        quien.bodega,
        quien.usuario,
        quien.dispositivo,
        &huella[..],
        modelo.map(Modelo::texto)
    )
    .execute(ejecutor)
    .await?;
    Ok(())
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
        let quien = Quien {
            bodega: alta.bodega,
            usuario,
            dispositivo: alta.dispositivo,
        };
        agregar_sesion(&mut *tx, quien, alta.huella, alta.modelo).await?;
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
        let fila = sqlx::query!(
            "SELECT u.bodega_id AS bodega, b.nombre AS nombre_bodega, u.id AS usuario, u.pin_hash
               FROM usuarios u
               JOIN bodegas b ON b.id = u.bodega_id
              WHERE u.celular = $1 AND u.activo",
            celular.cifras()
        )
        .fetch_optional(&self.plataforma)
        .await?;
        // Spec 023, B1: que `rol` salga de la misma consulta, y que `pin_hash` pueda venir vacío. Sin cuenta se
        // pregunta igual, por nadie: así hace el mismo trabajo.
        let (bodega, usuario) = fila.as_ref().map_or((Uuid::nil(), Uuid::nil()), |fila| {
            (fila.bodega, fila.usuario)
        });
        let quien = Quien {
            bodega,
            usuario,
            dispositivo: Uuid::nil(),
        };
        let es_dueno = self.es_dueno(quien).await?;
        Ok(fila.map(|fila| Cuenta {
            bodega,
            nombre_bodega: fila.nombre_bodega,
            usuario,
            pin_hash: Some(fila.pin_hash),
            rol: if es_dueno { Rol::Dueno } else { Rol::Vendedor },
        }))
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
    /// «Entrar», y de la 021, «Entrar cerrando los demás»).
    pub async fn abrir_sesion(&self, entrada: Entrada<'_>) -> Result<Apertura, sqlx::Error> {
        let quien = entrada.quien;
        // Al salir sin confirmar, la transacción se deshace.
        let (mut tx, plan) = self.con_candado(quien.bodega).await?;
        let es_dueno = sqlx::query_scalar!(
            r#"SELECT rol = 'dueno' AS "es_dueno!" FROM usuarios
                WHERE bodega_id = $1 AND id = $2 AND activo AND pin_hash = $3
                  FOR SHARE"#,
            quien.bodega,
            quien.usuario,
            entrada.pin_hash
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(es_dueno) = es_dueno else {
            return Ok(Apertura::NoEntra);
        };
        let mut cerrados = 0;
        match plan {
            // No queda otro celular: el plan y el tope no tienen qué mirar.
            _ if es_dueno && entrada.cerrar_los_demas => {
                cerrados = cerrar_los_demas(&mut tx, quien).await?;
            }
            Plan::Basico => dejar_solo_este(&mut tx, quien).await?,
            Plan::Negocio => {
                let abiertos = abiertos(&mut *tx, quien.bodega, None).await?;
                let esta = |cual: Uuid| abiertos.iter().any(|a| a.dispositivo == cual);
                let elegido = match entrada.cerrar.filter(|_| es_dueno) {
                    Some(id) => dispositivo_de(&mut *tx, quien.bodega, id)
                        .await?
                        .filter(|&cual| cual != quien.dispositivo)
                        .map(|cual| (id, cual, esta(cual))),
                    None => None,
                };
                let sale = elegido.is_some_and(|(_, _, abierto)| abierto);
                let quedarian =
                    abiertos.len() + usize::from(!esta(quien.dispositivo)) - usize::from(sale);
                // Si ya había de más, no se empeora: el dueño no queda afuera.
                if quedarian > plan.tope_de_celulares() as usize && quedarian > abiertos.len() {
                    let celulares = if es_dueno { abiertos } else { vec![] };
                    return Ok(Apertura::Llena(a_la_vista(celulares)));
                }
                if let Some((id, cual, abierto)) = elegido {
                    cerrar_dispositivo(&mut tx, quien, cual, id, abierto).await?;
                }
            }
        }
        agregar_sesion(&mut *tx, quien, entrada.huella, entrada.modelo).await?;
        insertar(&mut *tx, quien, Accion::Ingreso, Detalle::default()).await?;
        tx.commit().await?;
        Ok(Apertura::Abierta { cerrados })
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
        // El candado va primero: si no, dos pedidos se traban.
        let (mut tx, _) = self.con_candado(quien.bodega).await?;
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

    /// De quién es una sesión que sigue abierta. Anota el uso como máximo cada 10 minutos.
    pub async fn sesion(&self, huella: &Huella) -> Result<Option<Quien>, sqlx::Error> {
        let abierta = sqlx::query!(
            r#"SELECT s.bodega_id, s.usuario_id, s.dispositivo,
                      s.usada_en < now() - interval '10 minutes' AS "por_anotar!"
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
            // Se mira otra vez: de varios pedidos juntos, escribe uno.
            sqlx::query!(
                "UPDATE sesiones SET usada_en = now()
                  WHERE huella = $1 AND usada_en < now() - interval '10 minutes'",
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
