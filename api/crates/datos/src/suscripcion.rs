//! Lo que el administrador ve de las bodegas, y el libro que mueve su plan (spec 020, RF-070 y RF-071;
//! ADR 0014), con el rol `mb_plataforma`. Aquí no se lee nada del negocio de nadie.

use dominio::Dinero;
use dominio::celulares::Plan;
use dominio::dia::Dia;
use dominio::suscripcion::{DIAS_DE_GRACIA, Plazo};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use crate::administradores::{Hecho, anotar_del_panel, que_siga_abierta};
use crate::celulares::{dejar_uno, leer_plan};
use crate::gastos::escrito_el_dia;
use crate::vendedores::quitar_por_plan;
use crate::{Base, DesdeElPanel, Detalle};

/// Cuántas bodegas lleva cada página.
pub const BODEGAS_POR_PAGINA: i64 = 50;

/// Cuántos pagos se ven de una bodega: los más nuevos.
pub const ACTIVACIONES_A_LA_VISTA: i64 = 24;

/// Qué bodegas se piden. Las reglas están en `valores.md`, «Buscar»; cada una dice lo mismo que
/// [`Plazo::situacion`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filtro {
    PorVencer,
    SoloVer,
    Todas,
}

/// Dónde quedó una página: lo que ordena, según el filtro, y la bodega.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lugar {
    pub orden: i64,
    pub bodega: Uuid,
}

/// Lo que se busca. Sin `Debug`: puede ser un nombre o un celular.
#[derive(Clone, Copy)]
pub struct Busqueda<'a> {
    pub filtro: Filtro,
    /// Como se escribió, de 1 a 40 letras. La base decide si es un celular o parte de un nombre.
    pub texto: Option<&'a str>,
    pub despues_de: Option<Lugar>,
}

/// Una bodega como la ve el administrador. Sin `Debug`: lleva su nombre y el celular del dueño.
#[derive(Clone, PartialEq, Eq)]
pub struct Suscrita {
    pub id: Uuid,
    pub nombre: String,
    /// El del dueño activo, si hay.
    pub celular: Option<String>,
    pub plan: Plan,
    pub plazo: Plazo,
    /// El día de Lima en que se registró.
    pub registrada: Dia,
}

/// Hasta [`BODEGAS_POR_PAGINA`] bodegas.
#[derive(Clone, PartialEq, Eq)]
pub struct Pagina {
    /// El de Lima, según la base: con él se eligieron.
    pub hoy: Dia,
    pub bodegas: Vec<Suscrita>,
    /// Vacío si no hay más.
    pub siguiente: Option<Lugar>,
}

/// Un pago anotado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PagoAnotado {
    pub id: Uuid,
    /// El día de Lima en que se anotó.
    pub dia: Dia,
    /// El usuario de quien lo anotó.
    pub administrador: String,
    pub plan: Plan,
    pub meses: u32,
    pub monto: Dinero,
    /// El primer día que ya no cubre, como en [`Plazo`].
    pub hasta: Dia,
    pub deshecho: bool,
}

/// Cómo quedaría una bodega si se deshace la última activación sin deshacer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiSeDeshace {
    pub activacion: Uuid,
    pub plan: Plan,
    pub plazo: Plazo,
}

/// Una bodega con sus pagos.
#[derive(Clone, PartialEq, Eq)]
pub struct ConPagos {
    pub hoy: Dia,
    pub bodega: Suscrita,
    pub al_deshacer: Option<SiSeDeshace>,
    /// Del más nuevo al más viejo, hasta [`ACTIVACIONES_A_LA_VISTA`].
    pub pagos: Vec<PagoAnotado>,
}

/// Lo que se activa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Activacion {
    /// Lo crea el panel: repetirlo no anota otro pago.
    pub id: Uuid,
    pub plan: Plan,
    pub meses: u32,
    pub monto: Dinero,
    /// El último día que se vio que iba a quedar cubierto.
    pub ultimo_dia: Dia,
}

/// Qué pasó al activar. Solo si es un pago nuevo se cambió algo.
#[derive(Clone, PartialEq, Eq)]
pub enum Activada {
    /// Como está ahora. También si ese mismo pago ya estaba, aunque después se haya deshecho.
    Lista(ConPagos),
    /// Ese identificador ya es de un pago con otros datos.
    YaGuardada,
    /// Quedaría pagada a más de 24 meses de hoy.
    PasaDelTope,
    /// Ya no quedaría hasta el día que se vio.
    Cambiada,
    /// Se liberó su número: nadie entra con esa bodega.
    SinDueno,
    /// No hay esa bodega.
    NoExiste,
}

/// Qué pasó al deshacer.
#[derive(Clone, PartialEq, Eq)]
pub enum Deshecha {
    /// Como está ahora. También si ya estaba deshecha.
    Lista(ConPagos),
    /// No es la última sin deshacer.
    Cambiada,
    /// La bodega no tiene esa activación.
    NoEsSuya,
    /// No hay esa bodega.
    NoExiste,
}

/// Una bodega como sale de la base: los días van escritos, como «2027-02-06».
struct Fila {
    id: Uuid,
    nombre: String,
    celular: Option<String>,
    plan: String,
    prueba: String,
    pago: Option<String>,
    registrada: String,
}

impl Fila {
    fn leer(self) -> Result<Suscrita, sqlx::Error> {
        Ok(Suscrita {
            id: self.id,
            nombre: self.nombre,
            celular: self.celular,
            plan: leer_plan(&self.plan)?,
            plazo: Plazo {
                prueba: leer_dia(&self.prueba)?,
                pago: self.pago.as_deref().map(leer_dia).transpose()?,
            },
            registrada: leer_dia(&self.registrada)?,
        })
    }
}

pub(crate) fn leer_dia(texto: &str) -> Result<Dia, sqlx::Error> {
    Dia::leer(texto).ok_or_else(|| sqlx::Error::Decode("un día no tiene su forma".into()))
}

/// El día de Lima en que empezó la transacción.
pub(crate) async fn hoy(conexion: &mut PgConnection) -> Result<Dia, sqlx::Error> {
    let hoy = sqlx::query_scalar!(
        r#"SELECT to_char(now() AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "hoy!""#
    )
    .fetch_one(conexion)
    .await?;
    leer_dia(&hoy)
}

/// La activación que se puede deshacer: la última que nadie deshizo.
async fn al_deshacer(
    conexion: &mut PgConnection,
    bodega: Uuid,
    prueba: Dia,
) -> Result<Option<SiSeDeshace>, sqlx::Error> {
    let ultima = sqlx::query!(
        "SELECT p.id, p.plan_antes,
                to_char(p.hasta_antes AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS hasta_antes
           FROM pagos_suscripcion p
          WHERE p.bodega_id = $1 AND p.deshace IS NULL
            AND NOT EXISTS (SELECT FROM pagos_suscripcion d
                             WHERE d.bodega_id = p.bodega_id AND d.deshace = p.id)
          ORDER BY p.numero DESC LIMIT 1",
        bodega
    )
    .fetch_optional(conexion)
    .await?;
    let Some(ultima) = ultima else {
        return Ok(None);
    };
    Ok(Some(SiSeDeshace {
        activacion: ultima.id,
        plan: leer_plan(&ultima.plan_antes)?,
        plazo: Plazo {
            prueba,
            pago: ultima.hasta_antes.as_deref().map(leer_dia).transpose()?,
        },
    }))
}

/// La bodega con sus pagos, como la ve esta transacción. `None` si no existe.
async fn mirar(conexion: &mut PgConnection, id: Uuid) -> Result<Option<ConPagos>, sqlx::Error> {
    let hoy = hoy(conexion).await?;
    let fila = sqlx::query_as!(
        Fila,
        r#"SELECT b.id, b.nombre, d.celular AS "celular?", b.plan,
                  to_char(b.prueba_hasta AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "prueba!",
                  to_char(b.pago_hasta AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS pago,
                  to_char(b.creada_en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "registrada!"
             FROM bodegas b
             LEFT JOIN LATERAL (SELECT u.celular FROM usuarios u
                                 WHERE u.bodega_id = b.id AND u.rol = 'dueno' AND u.activo
                                 ORDER BY u.creado_en, u.id LIMIT 1) d ON true
            WHERE b.id = $1"#,
        id
    )
    .fetch_optional(&mut *conexion)
    .await?;
    let Some(fila) = fila else {
        return Ok(None);
    };
    let bodega = fila.leer()?;
    let al_deshacer = al_deshacer(conexion, id, bodega.plazo.prueba).await?;
    let pagos = sqlx::query!(
        r#"SELECT p.id, a.usuario, p.plan, p.meses AS "meses!", p.monto AS "monto!",
                  to_char(p.en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "dia!",
                  to_char(p.hasta AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "hasta!",
                  EXISTS (SELECT FROM pagos_suscripcion d
                           WHERE d.bodega_id = p.bodega_id AND d.deshace = p.id) AS "deshecho!"
             FROM pagos_suscripcion p
             JOIN administradores a ON a.id = p.administrador_id
            WHERE p.bodega_id = $1 AND p.deshace IS NULL
            ORDER BY p.numero DESC LIMIT $2"#,
        id,
        ACTIVACIONES_A_LA_VISTA
    )
    .fetch_all(conexion)
    .await?;
    let pagos = pagos.into_iter().map(|pago| {
        Ok(PagoAnotado {
            id: pago.id,
            dia: leer_dia(&pago.dia)?,
            administrador: pago.usuario,
            plan: leer_plan(&pago.plan)?,
            meses: u32::from(pago.meses.unsigned_abs()),
            monto: Dinero::centimos(pago.monto),
            hasta: leer_dia(&pago.hasta)?,
            deshecho: pago.deshecho,
        })
    });
    Ok(Some(ConPagos {
        hoy,
        bodega,
        al_deshacer,
        pagos: pagos.collect::<Result<_, sqlx::Error>>()?,
    }))
}

/// Cierra una transacción que cambió la bodega, o que encontró todo ya hecho, y da la bodega como queda.
pub(crate) async fn terminar(
    mut tx: Transaction<'static, Postgres>,
    bodega: Uuid,
) -> Result<ConPagos, sqlx::Error> {
    let vista = mirar(&mut tx, bodega)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    tx.commit().await?;
    Ok(vista)
}

impl Base {
    /// Como [`Base::con_candado`], pero `None` si la bodega no existe.
    pub(crate) async fn con_candado_si_existe(
        &self,
        bodega: Uuid,
    ) -> Result<Option<(Transaction<'static, Postgres>, Plan)>, sqlx::Error> {
        match self.con_candado(bodega).await {
            Ok(tomado) => Ok(Some(tomado)),
            Err(sqlx::Error::RowNotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Lo mismo, para lo que cambia un administrador: además mira que su sesión siga abierta.
    pub(crate) async fn con_candado_del_panel(
        &self,
        desde: DesdeElPanel,
        bodega: Uuid,
    ) -> Result<Option<(Transaction<'static, Postgres>, Plan)>, sqlx::Error> {
        let mut tomado = self.con_candado_si_existe(bodega).await?;
        if let Some((tx, _)) = &mut tomado {
            que_siga_abierta(tx, &desde.sesion).await?;
        }
        Ok(tomado)
    }

    /// Una página de bodegas (`valores.md`, «Buscar»).
    pub async fn buscar_bodegas(&self, busqueda: Busqueda<'_>) -> Result<Pagina, sqlx::Error> {
        let mut tx = self
            .plataforma
            .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .await?;
        let hoy = hoy(&mut tx).await?;
        // La base ordena siempre de menor a mayor: lo que va al revés lleva el signo cambiado.
        let (filtro, signo) = match busqueda.filtro {
            Filtro::PorVencer => ("por_vencer", 1),
            Filtro::SoloVer => ("solo_ver", -1),
            Filtro::Todas => ("todas", -1),
        };
        // El nombre y lo buscado pasan por la misma expresión. `fin` es el primer día que ya no cubre,
        // en días desde 1970.
        let mut filas = sqlx::query!(
            r#"WITH pedido AS (
                   SELECT lower(regexp_replace(normalize($3::text, NFD), '[\u0300-\u036f]', '', 'g'))
                              AS nombre,
                          CASE WHEN $3 !~ '[[:alpha:]]'
                                AND length(regexp_replace($3, '[^0-9]', '', 'g')) >= 3
                               -- Como al registrarse: solo las cifras, y sin el 51 si son 11. Con el
                               -- `+` escrito también se quita, aunque el número esté incompleto.
                               THEN regexp_replace(regexp_replace($3, '[^0-9]', '', 'g'),
                                                   CASE WHEN $3 ~ '^[^0-9]*\+[^0-9]*51'
                                                        THEN '^51' ELSE '^51(?=[0-9]{9}$)' END,
                                                   '') END AS celular),
               vistas AS (
                   SELECT b.*, d.celular,
                          (greatest(b.prueba_hasta, b.pago_hasta) AT TIME ZONE 'America/Lima')::date
                              - date '1970-01-01' AS fin
                     FROM bodegas b
                     LEFT JOIN LATERAL (SELECT u.celular FROM usuarios u
                                         WHERE u.bodega_id = b.id AND u.rol = 'dueno' AND u.activo
                                         ORDER BY u.creado_en, u.id LIMIT 1) d ON true),
               elegidas AS (
                   SELECT v.*, CASE $1::text
                                   WHEN 'por_vencer' THEN v.fin
                                   WHEN 'solo_ver' THEN -v.fin
                                   ELSE -(extract(epoch FROM v.creada_en) * 1000000)::bigint
                               END AS orden
                     FROM vistas v, pedido p, (SELECT $2::text::date - date '1970-01-01' AS dia) hoy
                    WHERE CASE $1
                              -- El último día, de 7 más a los de gracia menos: `fin` es el siguiente.
                              WHEN 'por_vencer' THEN v.fin > hoy.dia - $4::int AND v.fin <= hoy.dia + 8
                              WHEN 'solo_ver' THEN v.fin <= hoy.dia - $4
                              ELSE true END
                      AND CASE WHEN p.nombre IS NULL THEN true
                               WHEN p.celular IS NOT NULL THEN position(p.celular IN v.celular) > 0
                               ELSE position(p.nombre IN lower(regexp_replace(
                                        normalize(v.nombre, NFD), '[\u0300-\u036f]', '', 'g'))) > 0
                          END)
               SELECT id AS "id!", nombre AS "nombre!", celular AS "celular?", plan AS "plan!",
                      to_char(prueba_hasta AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "prueba!",
                      to_char(pago_hasta AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS pago,
                      to_char(creada_en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS "registrada!",
                      orden AS "orden!"
                 FROM elegidas
                WHERE $5::bigint IS NULL OR (orden, id) > ($5, $6::uuid)
                ORDER BY orden, id LIMIT $7"#,
            filtro,
            escrito_el_dia(hoy),
            busqueda.texto,
            DIAS_DE_GRACIA,
            busqueda.despues_de.map(|lugar| signo * lugar.orden),
            busqueda.despues_de.map(|lugar| lugar.bodega),
            // Una de más, para saber si hay otra página.
            BODEGAS_POR_PAGINA + 1
        )
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let mut siguiente = None;
        if filas.len() as i64 > BODEGAS_POR_PAGINA {
            filas.pop();
            siguiente = filas.last().map(|ultima| Lugar {
                orden: signo * ultima.orden,
                bodega: ultima.id,
            });
        }
        let bodegas = filas.into_iter().map(|fila| {
            Fila {
                id: fila.id,
                nombre: fila.nombre,
                celular: fila.celular,
                plan: fila.plan,
                prueba: fila.prueba,
                pago: fila.pago,
                registrada: fila.registrada,
            }
            .leer()
        });
        Ok(Pagina {
            hoy,
            bodegas: bodegas.collect::<Result<_, _>>()?,
            siguiente,
        })
    }

    /// Una bodega con sus pagos. `None` si no existe.
    pub async fn bodega_del_panel(&self, bodega: Uuid) -> Result<Option<ConPagos>, sqlx::Error> {
        let mut tx = self
            .plataforma
            .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .await?;
        let vista = mirar(&mut tx, bodega).await?;
        tx.commit().await?;
        Ok(vista)
    }

    /// Anota el pago, que mueve el plan y la fecha; al quedar en Básico les quita el acceso a los
    /// vendedores y cierra los demás celulares, y lo anota en la bitácora. Todo o nada (`valores.md`, «Activar y deshacer»).
    pub async fn activar(
        &self,
        desde: DesdeElPanel,
        bodega: Uuid,
        activacion: Activacion,
    ) -> Result<Activada, sqlx::Error> {
        // Al salir sin confirmar, la transacción se deshace.
        let Some((mut tx, plan)) = self.con_candado_del_panel(desde, bodega).await? else {
            return Ok(Activada::NoExiste);
        };
        // Con el candado ya tomado: si no, dos iguales a la vez no se verían.
        let guardada = sqlx::query!(
            "SELECT plan, meses, monto,
                    to_char(hasta AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') AS hasta
               FROM pagos_suscripcion WHERE bodega_id = $1 AND id = $2",
            bodega,
            activacion.id
        )
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(guardada) = guardada {
            // Una fila que deshace no tiene meses ni monto: nunca es la misma.
            let es_la_misma = guardada.plan == activacion.plan.nombre()
                && guardada.meses.map(i64::from) == Some(i64::from(activacion.meses))
                && guardada.monto == Some(activacion.monto.en_centimos())
                && guardada.hasta == activacion.ultimo_dia.mas_dias(1).map(escrito_el_dia);
            return Ok(if es_la_misma {
                Activada::Lista(terminar(tx, bodega).await?)
            } else {
                Activada::YaGuardada
            });
        }
        let vista = mirar(&mut tx, bodega)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?;
        // Se mira con el candado: si no, una que se está liberando quedaría pagada.
        if vista.bodega.celular.is_none() {
            return Ok(Activada::SinDueno);
        }
        let plazo = vista.bodega.plazo;
        let Some(hasta) = plazo.al_activar(vista.hoy, activacion.meses) else {
            return Ok(Activada::PasaDelTope);
        };
        let pago = Some(hasta);
        if (Plazo { pago, ..plazo }).ultimo_dia() != activacion.ultimo_dia {
            return Ok(Activada::Cambiada);
        }
        // Sin `ON CONFLICT`: con el candado no puede chocar, y si chocara tiene que fallar.
        sqlx::query!(
            "INSERT INTO pagos_suscripcion
                 (bodega_id, id, administrador_id, meses, monto, plan, hasta)
             VALUES ($1, $2, $3, $4::int, $5, $6,
                     $7::text::date::timestamp AT TIME ZONE 'America/Lima')",
            bodega,
            activacion.id,
            desde.quien.administrador,
            activacion.meses as i32,
            activacion.monto.en_centimos(),
            activacion.plan.nombre(),
            escrito_el_dia(hasta)
        )
        .execute(&mut *tx)
        .await?;
        if (plan, activacion.plan) == (Plan::Negocio, Plan::Basico) {
            quitar_por_plan(&mut tx, bodega).await?;
            dejar_uno(&mut tx, bodega).await?;
        }
        let detalle = Detalle {
            objeto: Some(activacion.id),
            despues: Some(activacion.monto.en_centimos()),
            ..Detalle::default()
        };
        let (quien, hecho) = (desde.quien.administrador, Hecho::BodegaActivada);
        anotar_del_panel(&mut *tx, quien, hecho, Some(bodega), detalle).await?;
        Ok(Activada::Lista(terminar(tx, bodega).await?))
    }

    /// Deshace la última activación: vuelven el plan y la fecha de antes. Todo o nada.
    pub async fn deshacer(
        &self,
        desde: DesdeElPanel,
        bodega: Uuid,
        activacion: Uuid,
    ) -> Result<Deshecha, sqlx::Error> {
        // Al salir sin confirmar, la transacción se deshace.
        let Some((mut tx, plan)) = self.con_candado_del_panel(desde, bodega).await? else {
            return Ok(Deshecha::NoExiste);
        };
        let deshecha = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM pagos_suscripcion d
                               WHERE d.bodega_id = p.bodega_id AND d.deshace = p.id) AS "deshecha!"
                 FROM pagos_suscripcion p
                WHERE p.bodega_id = $1 AND p.id = $2 AND p.deshace IS NULL"#,
            bodega,
            activacion
        )
        .fetch_optional(&mut *tx)
        .await?;
        match deshecha {
            None => return Ok(Deshecha::NoEsSuya),
            Some(true) => return Ok(Deshecha::Lista(terminar(tx, bodega).await?)),
            Some(false) => {}
        }
        // `None` si no es la última sin deshacer.
        let vuelve_a = sqlx::query_scalar!(
            "INSERT INTO pagos_suscripcion (bodega_id, administrador_id, deshace, plan, hasta)
             SELECT p.bodega_id, $3, p.id, p.plan_antes, p.hasta_antes
               FROM pagos_suscripcion p
              WHERE p.bodega_id = $1 AND p.id = $2
                AND NOT EXISTS (
                    SELECT FROM pagos_suscripcion x
                     WHERE x.bodega_id = p.bodega_id AND x.deshace IS NULL AND x.numero > p.numero
                       AND NOT EXISTS (SELECT FROM pagos_suscripcion d
                                        WHERE d.bodega_id = x.bodega_id AND d.deshace = x.id))
             RETURNING plan",
            bodega,
            activacion,
            desde.quien.administrador
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(vuelve_a) = vuelve_a else {
            return Ok(Deshecha::Cambiada);
        };
        if (plan, leer_plan(&vuelve_a)?) == (Plan::Negocio, Plan::Basico) {
            quitar_por_plan(&mut tx, bodega).await?;
            dejar_uno(&mut tx, bodega).await?;
        }
        let detalle = Detalle {
            objeto: Some(activacion),
            ..Detalle::default()
        };
        let (quien, hecho) = (desde.quien.administrador, Hecho::ActivacionDeshecha);
        anotar_del_panel(&mut *tx, quien, hecho, Some(bodega), detalle).await?;
        Ok(Deshecha::Lista(terminar(tx, bodega).await?))
    }
}
