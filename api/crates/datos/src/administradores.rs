//! La cuenta del administrador, sus sesiones y su bitácora (spec 020, RF-104 y RF-105; ADR 0014).
//! El servidor las usa con el rol `mb_plataforma`; crear o renovar una cuenta, solo con `mb_migra`.

use std::str::FromStr;

use secrecy::{ExposeSecret, SecretString};
use sqlx::postgres::PgConnectOptions;
use sqlx::{ConnectOptions, Connection, PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{Base, Detalle, Huella};

/// La cuenta de un administrador. Sin `Debug`: lleva la contraseña cifrada y la sal.
pub struct Administrador {
    pub id: Uuid,
    pub usuario: String,
    pub clave_hash: String,
    /// Con la clave del servidor da la clave de los códigos.
    pub sal: [u8; 16],
}

/// Lo que guarda la orden, cuando la persona ya probó un código. Sin `Debug`, por lo mismo.
#[derive(Clone, Copy)]
pub struct NuevoAdministrador<'a> {
    pub usuario: &'a str,
    pub clave_hash: &'a str,
    pub sal: [u8; 16],
    /// El paso del código que probó: ya no sirve para entrar.
    pub paso: i64,
}

/// Quién hace un pedido del panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuienAdministra {
    pub administrador: Uuid,
}

/// Una sesión del panel recién abierta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entrado {
    /// Cuándo empezó la anterior de este administrador: milisegundos desde 1970.
    pub anterior: Option<i64>,
}

/// Lo que se anota en `bitacora_admin` (`valores.md`, «Qué queda anotado»).
#[derive(Clone, Copy)]
pub(crate) enum Hecho {
    AdministradorCreado,
    AdministradorRenovado,
    Ingreso,
    Salida,
    CodigoBloqueado,
    /// `despues`: céntimos.
    BodegaActivada,
    /// `objeto`: el pago deshecho.
    ActivacionDeshecha,
    /// `objeto`: la persona. El código no se anota.
    CodigoDePinCreado,
    NumeroLiberado,
}

impl Hecho {
    fn nombre(self) -> &'static str {
        match self {
            Hecho::AdministradorCreado => "administrador_creado",
            Hecho::AdministradorRenovado => "administrador_renovado",
            Hecho::Ingreso => "ingreso",
            Hecho::Salida => "salida",
            Hecho::CodigoBloqueado => "codigo_bloqueado",
            Hecho::BodegaActivada => "bodega_activada",
            Hecho::ActivacionDeshecha => "activacion_deshecha",
            Hecho::CodigoDePinCreado => "codigo_de_pin_creado",
            Hecho::NumeroLiberado => "numero_liberado",
        }
    }
}

/// La fila de lo que hizo un administrador, dentro de la transacción que lo hace.
pub(crate) async fn anotar_del_panel(
    ejecutor: impl PgExecutor<'_>,
    administrador: Uuid,
    hecho: Hecho,
    bodega: Option<Uuid>,
    detalle: Detalle,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO bitacora_admin (administrador_id, accion, bodega_id, objeto, antes, despues)
         VALUES ($1, $2, $3, $4, $5, $6)",
        administrador,
        hecho.nombre(),
        bodega,
        detalle.objeto,
        detalle.antes,
        detalle.despues
    )
    .execute(ejecutor)
    .await?;
    Ok(())
}

/// Una conexión para la orden, que corre una vez y termina.
async fn conectar(url: &SecretString) -> Result<PgConnection, sqlx::Error> {
    PgConnectOptions::from_str(url.expose_secret())?
        .connect()
        .await
}

/// Si ya hay un administrador con ese usuario. Con el rol `mb_migra`.
pub async fn hay_administrador(url: &SecretString, usuario: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT FROM administradores WHERE usuario = $1) AS "hay!""#,
        usuario
    )
    .fetch_one(&mut conectar(url).await?)
    .await
}

/// Crea al administrador o, si ese usuario ya existe, le cambia la contraseña y la sal y cierra sus
/// sesiones. Todo o nada, y queda anotado. Con el rol `mb_migra`.
///
/// `true` si lo creó; `false` si lo renovó.
pub async fn guardar_administrador(
    url: &SecretString,
    nuevo: NuevoAdministrador<'_>,
) -> Result<bool, sqlx::Error> {
    let mut conexion = conectar(url).await?;
    let mut tx = conexion.begin().await?;
    // Va primero: quien está entrando con lo de antes toma esta misma fila.
    let renovado = sqlx::query_scalar!(
        "UPDATE administradores SET clave_hash = $2, sal = $3, ultimo_paso = $4
          WHERE usuario = $1 RETURNING id",
        nuevo.usuario,
        nuevo.clave_hash,
        &nuevo.sal[..],
        nuevo.paso
    )
    .fetch_optional(&mut *tx)
    .await?;
    let (administrador, hecho) = match renovado {
        Some(id) => {
            sqlx::query!(
                "UPDATE sesiones_admin SET cerrada_en = now()
                  WHERE administrador_id = $1 AND cerrada_en IS NULL",
                id
            )
            .execute(&mut *tx)
            .await?;
            (id, Hecho::AdministradorRenovado)
        }
        None => {
            let id = sqlx::query_scalar!(
                "INSERT INTO administradores (usuario, clave_hash, sal, ultimo_paso)
                 VALUES ($1, $2, $3, $4) RETURNING id",
                nuevo.usuario,
                nuevo.clave_hash,
                &nuevo.sal[..],
                nuevo.paso
            )
            .fetch_one(&mut *tx)
            .await?;
            (id, Hecho::AdministradorCreado)
        }
    };
    anotar_del_panel(&mut *tx, administrador, hecho, None, Detalle::default()).await?;
    tx.commit().await?;
    Ok(renovado.is_none())
}

impl Base {
    /// La cuenta de ese usuario, si existe.
    pub async fn administrador(&self, usuario: &str) -> Result<Option<Administrador>, sqlx::Error> {
        let cuenta = sqlx::query!(
            "SELECT id, clave_hash, sal FROM administradores WHERE usuario = $1",
            usuario
        )
        .fetch_optional(&self.plataforma)
        .await?;
        let Some(cuenta) = cuenta else {
            return Ok(None);
        };
        let sal = <[u8; 16]>::try_from(cuenta.sal.as_slice())
            .map_err(|_| sqlx::Error::Decode("la sal no tiene su forma".into()))?;
        Ok(Some(Administrador {
            id: cuenta.id,
            usuario: usuario.to_owned(),
            clave_hash: cuenta.clave_hash,
            sal,
        }))
    }

    /// Gasta el código de ese `paso`, abre la sesión y lo anota; todo o nada.
    ///
    /// `None`, sin guardar nada, si ese paso o uno mayor ya se usó, o si mientras tanto la cuenta se
    /// renovó y ya no es la de `administrador`.
    pub async fn entrar_al_panel(
        &self,
        administrador: &Administrador,
        paso: i64,
        huella: &Huella,
    ) -> Result<Option<Entrado>, sqlx::Error> {
        // Al salir sin confirmar, la transacción se deshace.
        let mut tx = self.plataforma.begin().await?;
        // De dos con el mismo código, el segundo espera esta fila y ya no la encuentra.
        let gastados = sqlx::query!(
            "UPDATE administradores SET ultimo_paso = $4
              WHERE id = $1 AND clave_hash = $2 AND sal = $3 AND ultimo_paso < $4",
            administrador.id,
            administrador.clave_hash,
            &administrador.sal[..],
            paso
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if gastados == 0 {
            return Ok(None);
        }
        let anterior = sqlx::query_scalar!(
            "SELECT floor(extract(epoch FROM max(creada_en)) * 1000)::bigint
               FROM sesiones_admin WHERE administrador_id = $1",
            administrador.id
        )
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query!(
            "INSERT INTO sesiones_admin (huella, administrador_id) VALUES ($1, $2)",
            &huella[..],
            administrador.id
        )
        .execute(&mut *tx)
        .await?;
        let nada = Detalle::default();
        anotar_del_panel(&mut *tx, administrador.id, Hecho::Ingreso, None, nada).await?;
        tx.commit().await?;
        Ok(Some(Entrado { anterior }))
    }

    /// De quién es una sesión del panel que sigue abierta, y anota su uso. `None` si se cerró, si lleva
    /// 30 minutos sin pedir nada o si empezó hace 8 horas.
    pub async fn sesion_del_panel(
        &self,
        huella: &Huella,
    ) -> Result<Option<QuienAdministra>, sqlx::Error> {
        let abierta = sqlx::query!(
            r#"SELECT administrador_id, usada_en < now() - interval '1 second' AS "por_anotar!"
                 FROM sesiones_admin
                WHERE huella = $1 AND cerrada_en IS NULL
                  AND usada_en > now() - interval '30 minutes'
                  AND creada_en > now() - interval '8 hours'"#,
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
                "UPDATE sesiones_admin SET usada_en = now()
                  WHERE huella = $1 AND usada_en < now() - interval '1 second'",
                &huella[..]
            )
            .execute(&self.plataforma)
            .await?;
        }
        Ok(Some(QuienAdministra {
            administrador: sesion.administrador_id,
        }))
    }

    /// Cierra esa sesión del panel y lo anota. Cerrarla otra vez no cambia nada.
    pub async fn salir_del_panel(&self, huella: &Huella) -> Result<(), sqlx::Error> {
        let mut tx = self.plataforma.begin().await?;
        let cerrada = sqlx::query_scalar!(
            "UPDATE sesiones_admin SET cerrada_en = now()
              WHERE huella = $1 AND cerrada_en IS NULL RETURNING administrador_id",
            &huella[..]
        )
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(administrador) = cerrada {
            let nada = Detalle::default();
            anotar_del_panel(&mut *tx, administrador, Hecho::Salida, None, nada).await?;
        }
        tx.commit().await
    }

    /// Anota que los códigos de ese administrador quedaron bloqueados: alguien sabe su contraseña.
    pub async fn anotar_codigo_bloqueado(&self, administrador: Uuid) -> Result<(), sqlx::Error> {
        let nada = Detalle::default();
        let hecho = Hecho::CodigoBloqueado;
        anotar_del_panel(&self.plataforma, administrador, hecho, None, nada).await
    }
}
