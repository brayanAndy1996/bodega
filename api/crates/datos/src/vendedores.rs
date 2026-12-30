//! Los vendedores de una bodega (spec 023, RF-060 y RF-099 a RF-102; ADR 0017), con el rol
//! `mb_plataforma`. Todo toma el candado de la bodega antes de tocar otra fila.

use dominio::acceso::Celular;
use dominio::celulares::Plan;
use dominio::clientes::NombreCliente;
use sqlx::{PgConnection, PgExecutor, Postgres, Transaction};
use uuid::Uuid;

use crate::bitacora::insertar;
use crate::celulares::leer_plan;
use crate::codigos_de_pin::guardar_huella;
use crate::{Accion, Base, Detalle, Huella, Quien, Rol};

/// Cómo está el acceso de un vendedor (`valores.md`, «La lista»).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoDeVendedor {
    /// Tiene acceso y todavía no creó su PIN.
    PorEntrar,
    ConAcceso,
    /// Se lo quitó el dueño.
    SinAcceso,
    /// La bodega bajó a Básico.
    SinAccesoPorPlan,
}

/// Un vendedor. Sin `Debug`: lleva su nombre y su celular.
#[derive(Clone, PartialEq, Eq)]
pub struct Vendedor {
    pub id: Uuid,
    pub nombre: String,
    pub celular: String,
    pub estado: EstadoDeVendedor,
    /// Hasta cuándo sirve su código: milisegundos desde 1970. Vacío si no tiene uno que sirva.
    pub codigo_vence: Option<i64>,
    /// El uso más nuevo de cualquiera de sus sesiones: milisegundos desde 1970.
    pub usado: Option<i64>,
}

/// Los de una bodega. Primero los que tienen acceso, por nombre; después, los 20 últimos sin acceso.
#[derive(Clone, PartialEq, Eq)]
pub struct Vendedores {
    pub vendedores: Vec<Vendedor>,
    /// Cuántos con acceso permite el plan.
    pub tope: u32,
}

/// El dueño que pide el cambio, con su PIN ya revisado. Su sesión se mira otra vez con el candado.
#[derive(Clone, Copy)]
pub struct PideElDueno<'a> {
    pub quien: Quien,
    pub sesion: &'a Huella,
}

/// Lo mismo, con el PIN cifrado contra el que se comparó: con el candado se mira que siga siendo el suyo.
#[derive(Clone, Copy)]
pub struct ConSuPin<'a> {
    pide: PideElDueno<'a>,
    /// Vacío: no se mira. El servidor siempre lo dice.
    anterior: Option<&'a str>,
}

impl<'a> PideElDueno<'a> {
    pub fn con_su_pin(self, anterior: &'a str) -> ConSuPin<'a> {
        ConSuPin {
            pide: self,
            anterior: Some(anterior),
        }
    }
}

impl<'a> From<PideElDueno<'a>> for ConSuPin<'a> {
    fn from(pide: PideElDueno<'a>) -> Self {
        Self {
            pide,
            anterior: None,
        }
    }
}

/// El dueño cambió su PIN mientras el pedido esperaba. Va dentro de un [`crate::Error`]; se reconoce con
/// [`cambio_el_pin`].
#[derive(Debug)]
struct OtroPin;

impl std::fmt::Display for OtroPin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("el PIN cambió mientras se esperaba")
    }
}

impl std::error::Error for OtroPin {}

/// Si algo no se guardó porque el PIN ya no es el que se comparó. No es una falla.
pub fn cambio_el_pin(error: &crate::Error) -> bool {
    matches!(error, sqlx::Error::Decode(causa) if causa.is::<OtroPin>())
}

/// Lo que hace falta para agregar a alguien. Sin `Debug`: lleva su nombre y su celular.
#[derive(Clone, Copy)]
pub struct NuevoVendedor<'a> {
    /// Lo crea el celular: repetirlo no agrega otro.
    pub id: Uuid,
    /// Se limpia igual que el de un cliente.
    pub nombre: &'a NombreCliente,
    pub celular: &'a Celular,
}

/// Qué pasó al crear un código para un vendedor. Solo con `Listo` se guardó algo.
#[derive(Clone, PartialEq, Eq)]
pub enum ConCodigo {
    /// `vence`: milisegundos desde 1970.
    Listo { vendedor: Vendedor, vence: i64 },
    /// Quien lo pide ya no tiene su sesión, o ya no es el dueño.
    SesionCerrada,
    /// La bodega no tiene ese vendedor. También con el identificador del dueño.
    NoExiste,
    /// Al agregar: ese identificador ya es de otros datos, o de alguien sin acceso.
    YaGuardado,
    /// Plan Básico.
    SinVendedores,
    /// Ya hay tantos con acceso como permite el plan.
    Lleno,
    /// El número entra a otra cuenta.
    NumeroAjeno,
    /// La bodega está en «Solo ver», y esto daría un acceso nuevo.
    SoloVer,
}

/// Qué pasó al quitarle el acceso a un vendedor.
#[derive(Clone, PartialEq, Eq)]
pub enum SinAcceso {
    /// Como quedó. También si ya no tenía.
    Listo(Vendedor),
    /// Como en [`ConCodigo`].
    SesionCerrada,
    NoExiste,
}

/// Los vendedores de una bodega, en el orden de la lista; o uno solo.
async fn mirar(
    ejecutor: impl PgExecutor<'_>,
    bodega: Uuid,
    uno: Option<Uuid>,
) -> Result<Vec<Vendedor>, sqlx::Error> {
    // Por nombre sin mirar mayúsculas ni tildes: si no, «Ángela» quedaría al final.
    let filas = sqlx::query!(
        r#"WITH suyos AS (
               SELECT u.*, row_number() OVER (PARTITION BY activo ORDER BY creado_en DESC, id DESC) AS puesto
                 FROM usuarios u
                WHERE bodega_id = $1 AND rol = 'vendedor' AND ($2::uuid IS NULL OR id = $2))
           SELECT u.id AS "id!", coalesce(u.nombre, 'Vendedor') AS "nombre!", u.celular AS "celular!",
                  u.activo AS "activo!", u.por_plan AS "por_plan!",
                  u.pin_hash IS NOT NULL AS "tiene_pin!",
                  (SELECT floor(extract(epoch FROM c.creado_en + interval '24 hours') * 1000)::bigint
                     FROM codigos_de_pin c
                    WHERE c.bodega_id = u.bodega_id AND c.usuario_id = u.id AND u.activo
                      AND c.creado_en > now() - interval '24 hours') AS codigo_vence,
                  (SELECT floor(extract(epoch FROM max(s.usada_en)) * 1000)::bigint
                     FROM sesiones s
                    WHERE s.bodega_id = u.bodega_id AND s.usuario_id = u.id) AS usado
             FROM suyos u
            WHERE u.activo OR u.puesto <= 20
            ORDER BY u.activo DESC, CASE WHEN NOT u.activo THEN u.puesto END,
                     lower(regexp_replace(normalize(u.nombre, NFD), '[\u0300-\u036f]', '', 'g')),
                     u.creado_en, u.id"#,
        bodega,
        uno
    )
    .fetch_all(ejecutor)
    .await?;
    let vendedores = filas.into_iter().map(|fila| Vendedor {
        id: fila.id,
        nombre: fila.nombre,
        celular: fila.celular,
        estado: match (fila.activo, fila.tiene_pin, fila.por_plan) {
            (true, false, _) => EstadoDeVendedor::PorEntrar,
            (true, true, _) => EstadoDeVendedor::ConAcceso,
            (false, _, false) => EstadoDeVendedor::SinAcceso,
            (false, _, true) => EstadoDeVendedor::SinAccesoPorPlan,
        },
        codigo_vence: fila.codigo_vence,
        usado: fila.usado,
    });
    Ok(vendedores.collect())
}

async fn mirar_uno(
    conexion: &mut PgConnection,
    bodega: Uuid,
    vendedor: Uuid,
) -> Result<Vendedor, sqlx::Error> {
    let mut suyo = mirar(conexion, bodega, Some(vendedor)).await?;
    suyo.pop().ok_or(sqlx::Error::RowNotFound)
}

/// Si quien pide sigue siendo el dueño, con esa misma sesión abierta.
async fn sigue_el_dueno(
    conexion: &mut PgConnection,
    pide: PideElDueno<'_>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT FROM sesiones s
                 JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
                WHERE s.huella = $1 AND s.bodega_id = $2 AND s.usuario_id = $3
                  AND s.cerrada_en IS NULL AND s.usada_en > now() - interval '90 days'
                  AND u.rol = 'dueno' AND u.activo) AS "sigue!""#,
        &pide.sesion[..],
        pide.quien.bodega,
        pide.quien.usuario
    )
    .fetch_one(conexion)
    .await
}

/// Falla si su PIN ya no es el que se comparó. Cambiarlo toma el mismo candado.
async fn que_sea_su_pin(
    conexion: &mut PgConnection,
    con_pin: ConSuPin<'_>,
) -> Result<(), sqlx::Error> {
    let Some(anterior) = con_pin.anterior else {
        return Ok(());
    };
    let es_el_suyo = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT FROM usuarios
                           WHERE bodega_id = $1 AND id = $2 AND pin_hash = $3) AS "es_el_suyo!""#,
        con_pin.pide.quien.bodega,
        con_pin.pide.quien.usuario,
        anterior
    )
    .fetch_one(conexion)
    .await?;
    if es_el_suyo {
        Ok(())
    } else {
        Err(sqlx::Error::Decode(OtroPin.into()))
    }
}

/// Le quita el lugar a quien ocupa ese número sin haber creado su PIN ni tener un código que sirva
/// (`valores.md`, «Un número ocupado por error»). Puede ser de otra bodega, y no toma su candado.
pub(crate) async fn soltar_numero(
    conexion: &mut PgConnection,
    celular: &str,
) -> Result<(), sqlx::Error> {
    // Solo a quien no tiene PIN. Con `FOR UPDATE` se trabaría con quien anota sin el candado.
    let ocupa = sqlx::query!(
        "SELECT bodega_id, id FROM usuarios
          WHERE celular = $1 AND activo AND pin_hash IS NULL FOR NO KEY UPDATE",
        celular
    )
    .fetch_optional(&mut *conexion)
    .await?;
    let Some(ocupa) = ocupa else {
        return Ok(());
    };
    // En otra orden: mientras esperaba esa fila, su dueño pudo darle un código.
    sqlx::query!(
        "UPDATE usuarios SET activo = false
          WHERE bodega_id = $1 AND id = $2
            AND NOT EXISTS (SELECT FROM codigos_de_pin
                             WHERE bodega_id = $1 AND usuario_id = $2
                               AND creado_en > now() - interval '24 hours')",
        ocupa.bodega_id,
        ocupa.id
    )
    .execute(conexion)
    .await?;
    Ok(())
}

/// La bodega bajó a Básico: sus vendedores pierden el acceso por el plan, salen de sus celulares y se
/// borran sus códigos. Va antes de `dejar_uno`: si no, podría quedar abierto el de uno. Necesita el candado
/// de la bodega.
pub(crate) async fn quitar_por_plan(
    conexion: &mut PgConnection,
    bodega: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE usuarios SET activo = false, por_plan = true
          WHERE bodega_id = $1 AND rol = 'vendedor' AND activo",
        bodega
    )
    .execute(&mut *conexion)
    .await?;
    sqlx::query!(
        "UPDATE sesiones s SET cerrada_en = now(), motivo_cierre = 'cambio_de_plan'
           FROM usuarios u
          WHERE s.bodega_id = $1 AND s.cerrada_en IS NULL
            AND u.bodega_id = s.bodega_id AND u.id = s.usuario_id AND u.rol = 'vendedor'",
        bodega
    )
    .execute(&mut *conexion)
    .await?;
    sqlx::query!(
        "DELETE FROM codigos_de_pin c USING usuarios u
          WHERE c.bodega_id = $1
            AND u.bodega_id = c.bodega_id AND u.id = c.usuario_id AND u.rol = 'vendedor'",
        bodega
    )
    .execute(conexion)
    .await?;
    Ok(())
}

/// Si ya no cabe otro vendedor con acceso.
async fn esta_lleno(
    conexion: &mut PgConnection,
    bodega: Uuid,
    plan: Plan,
) -> Result<bool, sqlx::Error> {
    let van = sqlx::query_scalar!(
        r#"SELECT count(*) AS "van!" FROM usuarios
            WHERE bodega_id = $1 AND rol = 'vendedor' AND activo"#,
        bodega
    )
    .fetch_one(conexion)
    .await?;
    Ok(van >= i64::from(plan.tope_de_vendedores()))
}

/// Se mira antes de dar un acceso nuevo, y antes que el número: si no, serviría para averiguar cuáles
/// tienen cuenta. `con_candado` no dice si la bodega está en «Solo ver», y
/// aquí nadie pasa por `Escritura::confirmar`.
async fn en_solo_ver(conexion: &mut PgConnection, bodega: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT solo_ver_desde <= now() AS "ya!" FROM bodegas WHERE id = $1"#,
        bodega
    )
    .fetch_one(conexion)
    .await
}

/// Guarda su código, lo anota y confirma.
async fn con_su_codigo(
    mut tx: Transaction<'static, Postgres>,
    quien: Quien,
    vendedor: Uuid,
    codigo: &Huella,
    accion: Accion,
) -> Result<ConCodigo, sqlx::Error> {
    let vence = guardar_huella(&mut *tx, quien.bodega, vendedor, codigo).await?;
    insertar(&mut *tx, quien, accion, a_quien(vendedor)).await?;
    let vendedor = mirar_uno(&mut tx, quien.bodega, vendedor).await?;
    tx.commit().await?;
    Ok(ConCodigo::Listo { vendedor, vence })
}

fn a_quien(vendedor: Uuid) -> Detalle {
    Detalle {
        objeto: Some(vendedor),
        ..Detalle::default()
    }
}

impl Base {
    /// Los vendedores de una bodega, con y sin acceso.
    pub async fn vendedores(&self, bodega: Uuid) -> Result<Vendedores, sqlx::Error> {
        let plan = sqlx::query_scalar!("SELECT plan FROM bodegas WHERE id = $1", bodega)
            .fetch_one(&self.plataforma)
            .await?;
        Ok(Vendedores {
            vendedores: mirar(&self.plataforma, bodega, None).await?,
            tope: leer_plan(&plan)?.tope_de_vendedores(),
        })
    }

    /// Agrega un vendedor y guarda la huella de su código (`valores.md`, «Dar un código»). Repetirlo con
    /// los mismos datos cambia solo el código.
    pub async fn agregar_vendedor(
        &self,
        pide: impl Into<ConSuPin<'_>>,
        nuevo: NuevoVendedor<'_>,
        codigo: &Huella,
    ) -> Result<ConCodigo, sqlx::Error> {
        let con_pin = pide.into();
        let quien = con_pin.pide.quien;
        // Al salir sin confirmar, la transacción se deshace: tampoco se suelta ningún número.
        let (mut tx, plan) = self.con_candado(quien.bodega).await?;
        if !sigue_el_dueno(&mut tx, con_pin.pide).await? {
            return Ok(ConCodigo::SesionCerrada);
        }
        que_sea_su_pin(&mut tx, con_pin).await?;
        if plan.tope_de_vendedores() == 0 {
            return Ok(ConCodigo::SinVendedores);
        }
        let (nombre, celular) = (nuevo.nombre.texto(), nuevo.celular.cifras());
        let guardado = sqlx::query!(
            "SELECT rol, activo, nombre, celular FROM usuarios
              WHERE bodega_id = $1 AND id = $2 FOR NO KEY UPDATE",
            quien.bodega,
            nuevo.id
        )
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(guardado) = guardado {
            let es_el_mismo = Rol::leer(&guardado.rol) == Rol::Vendedor
                && guardado.activo
                && guardado.nombre.as_deref() == Some(nombre)
                && guardado.celular == celular;
            if !es_el_mismo {
                return Ok(ConCodigo::YaGuardado);
            }
            return con_su_codigo(tx, quien, nuevo.id, codigo, Accion::VendedorConCodigo).await;
        }
        if en_solo_ver(&mut tx, quien.bodega).await? {
            return Ok(ConCodigo::SoloVer);
        }
        // Antes de contar: el que lo ocupa puede ser uno de los diez.
        soltar_numero(&mut tx, celular).await?;
        if esta_lleno(&mut tx, quien.bodega, plan).await? {
            return Ok(ConCodigo::Lleno);
        }
        let agregados = sqlx::query!(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, nombre)
             VALUES ($1, $2, $3, 'vendedor', $4) ON CONFLICT DO NOTHING",
            quien.bodega,
            nuevo.id,
            celular,
            nombre
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if agregados == 0 {
            return Ok(ConCodigo::NumeroAjeno);
        }
        con_su_codigo(tx, quien, nuevo.id, codigo, Accion::VendedorCreado).await
    }

    /// Guarda la huella de un código para ese vendedor, en lugar de la que tuviera. Si no tenía acceso, se
    /// lo devuelve.
    pub async fn dar_codigo(
        &self,
        pide: impl Into<ConSuPin<'_>>,
        vendedor: Uuid,
        codigo: &Huella,
    ) -> Result<ConCodigo, sqlx::Error> {
        let con_pin = pide.into();
        let quien = con_pin.pide.quien;
        // Al salir sin confirmar, la transacción se deshace: tampoco se suelta ningún número.
        let (mut tx, plan) = self.con_candado(quien.bodega).await?;
        if !sigue_el_dueno(&mut tx, con_pin.pide).await? {
            return Ok(ConCodigo::SesionCerrada);
        }
        que_sea_su_pin(&mut tx, con_pin).await?;
        let guardado = sqlx::query!(
            "SELECT activo, celular FROM usuarios
              WHERE bodega_id = $1 AND id = $2 AND rol = 'vendedor' FOR NO KEY UPDATE",
            quien.bodega,
            vendedor
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(guardado) = guardado else {
            return Ok(ConCodigo::NoExiste);
        };
        if plan.tope_de_vendedores() == 0 {
            return Ok(ConCodigo::SinVendedores);
        }
        if !guardado.activo {
            if en_solo_ver(&mut tx, quien.bodega).await? {
                return Ok(ConCodigo::SoloVer);
            }
            soltar_numero(&mut tx, &guardado.celular).await?;
            if esta_lleno(&mut tx, quien.bodega, plan).await? {
                return Ok(ConCodigo::Lleno);
            }
            let vuelve = sqlx::query!(
                "UPDATE usuarios SET activo = true, por_plan = false WHERE bodega_id = $1 AND id = $2",
                quien.bodega,
                vendedor
            )
            .execute(&mut *tx)
            .await;
            match vuelve {
                Err(sqlx::Error::Database(error))
                    if error.constraint() == Some("usuarios_celular_activo") =>
                {
                    return Ok(ConCodigo::NumeroAjeno);
                }
                vuelve => vuelve?,
            };
        }
        con_su_codigo(tx, quien, vendedor, codigo, Accion::VendedorConCodigo).await
    }

    /// Le quita el acceso, cierra sus sesiones y borra su código (`valores.md`, «Quitar»). Todo o nada.
    pub async fn quitar_vendedor(
        &self,
        pide: PideElDueno<'_>,
        vendedor: Uuid,
    ) -> Result<SinAcceso, sqlx::Error> {
        let quien = pide.quien;
        // Al salir sin confirmar, la transacción se deshace.
        let (mut tx, _) = self.con_candado(quien.bodega).await?;
        if !sigue_el_dueno(&mut tx, pide).await? {
            return Ok(SinAcceso::SesionCerrada);
        }
        let por_quitar = sqlx::query_scalar!(
            r#"SELECT activo OR por_plan AS "por_quitar!" FROM usuarios
                WHERE bodega_id = $1 AND id = $2 AND rol = 'vendedor' FOR NO KEY UPDATE"#,
            quien.bodega,
            vendedor
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(por_quitar) = por_quitar else {
            return Ok(SinAcceso::NoExiste);
        };
        if por_quitar {
            sqlx::query!(
                "UPDATE usuarios SET activo = false, por_plan = false WHERE bodega_id = $1 AND id = $2",
                quien.bodega,
                vendedor
            )
            .execute(&mut *tx)
            .await?;
            // Las ya cerradas conservan cuándo y por qué.
            sqlx::query!(
                "UPDATE sesiones
                    SET cerrada_en = coalesce(cerrada_en, now()),
                        motivo_cierre = coalesce(motivo_cierre, 'retirado'),
                        apartada_en = coalesce(apartada_en, now())
                  WHERE bodega_id = $1 AND usuario_id = $2
                    AND (cerrada_en IS NULL OR apartada_en IS NULL)",
                quien.bodega,
                vendedor
            )
            .execute(&mut *tx)
            .await?;
            sqlx::query!(
                "DELETE FROM codigos_de_pin WHERE bodega_id = $1 AND usuario_id = $2",
                quien.bodega,
                vendedor
            )
            .execute(&mut *tx)
            .await?;
            insertar(&mut *tx, quien, Accion::VendedorQuitado, a_quien(vendedor)).await?;
        }
        let vendedor = mirar_uno(&mut tx, quien.bodega, vendedor).await?;
        tx.commit().await?;
        Ok(SinAcceso::Listo(vendedor))
    }

    /// «Salir»: cierra todas las sesiones abiertas de ese celular en esa bodega, de quien sean, y anota
    /// una salida, la de `quien`. Sin ninguna abierta, no cambia nada.
    pub async fn salir_del_celular(&self, quien: Quien) -> Result<(), sqlx::Error> {
        // Con el candado: toca varias filas y, sin él, se trabaría con quitar.
        let (mut tx, _) = self.con_candado(quien.bodega).await?;
        let cerradas = sqlx::query!(
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'salir'
              WHERE bodega_id = $1 AND dispositivo = $2 AND cerrada_en IS NULL",
            quien.bodega,
            quien.dispositivo
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if cerradas > 0 {
            insertar(&mut *tx, quien, Accion::Salida, Detalle::default()).await?;
        }
        tx.commit().await
    }
}
