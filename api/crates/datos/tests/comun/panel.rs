//! El panel del administrador (spec 020): su cuenta, el libro de la suscripción y lo que se lee de
//! una bodega. Las fechas esperadas las suma PostgreSQL, no `dominio`.

use std::fmt::Write;
use std::time::Duration;

use datos::{Activacion, Activada, Base, ConPagos, DesdeElPanel, Deshecha, QuienAdministra};
use dominio::Dinero;
use dominio::celulares::Plan;
use dominio::dia::Dia;
use secrecy::SecretString;
use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, ConnectOptions, Connection};
use uuid::Uuid;

use super::Prueba;
use super::resumen::{dia_de_numero, dia_numero, escrito, numero_de};

pub const EJEMPLO: QuienAdministra = QuienAdministra {
    administrador: Uuid::from_u128(0xAD),
};
pub const OTRO_ADMINISTRADOR: QuienAdministra = QuienAdministra {
    administrador: Uuid::from_u128(0xAE),
};

/// El que migra en [`Prueba::migrar_sin_poder`].
pub const SIN_PODER: &str = "migra_sin_poder";

/// Lo que ese administrador hace desde el panel, con la sesión que le abre
/// [`Prueba::sembrar_administradores`].
pub fn desde(quien: QuienAdministra) -> DesdeElPanel {
    DesdeElPanel {
        quien,
        sesion: [quien.administrador.as_bytes()[15]; 32],
    }
}

/// Lo que no cuadra entre cada bodega y su libro (ADR 0014). `bodegas.plan` y `pago_hasta` son los de
/// la última fila y también los de la última activación sin deshacer; cada fila parte de donde quedó
/// la anterior, y la primera, de como nace una bodega; deshacer devuelve lo de antes, y solo de la que
/// era la última. Sin filas, la bodega está como nació.
///
/// `$1`: la bodega viene de antes de la 020. El plan se cambiaba entonces con una orden que no deja
/// fila, así que puede no ser el de nacimiento. La fecha no: nadie la escribía.
pub const DESCUADRES: &str = "
    WITH libro AS (
        SELECT p.*, right(p.bodega_id::text, 4) AS corta,
               row_number() OVER w AS puesto,
               lag(p.plan) OVER w AS plan_previo, lag(p.hasta) OVER w AS hasta_previo,
               lead(p.id) OVER w IS NULL AS ultima,
               (SELECT d.numero FROM pagos_suscripcion d
                 WHERE d.bodega_id = p.bodega_id AND d.deshace = p.id) AS deshecha_por
          FROM pagos_suscripcion p WINDOW w AS (PARTITION BY p.bodega_id ORDER BY p.numero)),
    debe AS (
        SELECT DISTINCT ON (bodega_id) bodega_id, plan, hasta
          FROM (SELECT bodega_id, numero, plan, hasta FROM libro
                 WHERE deshace IS NULL AND deshecha_por IS NULL
                UNION ALL
                SELECT bodega_id, 0, plan_antes, hasta_antes FROM libro WHERE puesto = 1) AS vivas
         ORDER BY bodega_id, numero DESC)
    SELECT concat_ws(' ', l.corta, 'está en', b.plan, b.pago_hasta, 'y su última fila dice',
                     l.plan, l.hasta)
      FROM libro l JOIN bodegas b ON b.id = l.bodega_id
     WHERE l.ultima AND (b.plan, b.pago_hasta) IS DISTINCT FROM (l.plan, l.hasta)
    UNION ALL
    SELECT concat_ws(' ', right(b.id::text, 4), 'está en', b.plan, b.pago_hasta,
                     'y su última activación sin deshacer dice', d.plan, d.hasta)
      FROM debe d JOIN bodegas b ON b.id = d.bodega_id
     WHERE (b.plan, b.pago_hasta) IS DISTINCT FROM (d.plan, d.hasta)
    UNION ALL
    SELECT concat_ws(' ', corta, 'fila', puesto, 'no parte de donde quedó la anterior')
      FROM libro WHERE puesto > 1
       AND (plan_antes, hasta_antes) IS DISTINCT FROM (plan_previo, hasta_previo)
    UNION ALL
    SELECT concat_ws(' ', corta, 'su primera fila no parte de una bodega nueva')
      FROM libro WHERE puesto = 1 AND (hasta_antes IS NOT NULL OR (plan_antes <> 'negocio' AND NOT $1))
    UNION ALL
    SELECT concat_ws(' ', d.corta, 'fila', d.puesto, 'no deshace bien')
      FROM libro d JOIN libro a ON a.bodega_id = d.bodega_id AND a.id = d.deshace
     WHERE a.deshace IS NOT NULL OR a.numero > d.numero
        OR (d.plan, d.hasta) IS DISTINCT FROM (a.plan_antes, a.hasta_antes)
        OR EXISTS (SELECT FROM libro x
                    WHERE x.bodega_id = d.bodega_id AND x.deshace IS NULL
                      AND x.numero > a.numero AND x.numero < d.numero
                      AND (x.deshecha_por IS NULL OR x.deshecha_por > d.numero))
    UNION ALL
    SELECT concat_ws(' ', right(b.id::text, 4), 'no tiene libro y está en', b.plan, b.pago_hasta)
      FROM bodegas b
     WHERE NOT EXISTS (SELECT FROM pagos_suscripcion p WHERE p.bodega_id = b.id)
       AND (b.pago_hasta IS NOT NULL OR (b.plan <> 'negocio' AND NOT $1))
     ORDER BY 1";

/// Las tablas de la 020 y las bodegas, enteras.
const FOTO: &str = "SELECT 'pago' || t::text FROM pagos_suscripcion t
    UNION ALL SELECT 'administrador' || t::text FROM administradores t
    UNION ALL SELECT 'sesion' || t::text FROM sesiones_admin t
    UNION ALL SELECT 'bitacora' || t::text FROM bitacora_admin t ORDER BY 1";

/// Las órdenes que dejan en `plan` a esa bodega, o a todas, pasando por su libro: así se siembra un
/// plan sin depender de `Base::activar`. No cierra ningún celular, y tampoco queda en la bitácora.
pub fn poner_plan(plan: &str, bodega: Option<Uuid>) -> String {
    let cual = bodega.map_or(String::new(), |id| format!("AND b.id = '{id}'"));
    format!(
        "INSERT INTO administradores (usuario, clave_hash, sal, ultimo_paso)
         VALUES ('sembrado', 'inventado', decode(repeat('00', 16), 'hex'), 0)
             ON CONFLICT DO NOTHING;
         INSERT INTO pagos_suscripcion (bodega_id, administrador_id, meses, monto, plan, hasta)
         SELECT b.id, a.id, 1, 0, '{plan}',
                greatest(b.prueba_hasta, b.pago_hasta) + interval '1 day'
           FROM bodegas b, administradores a WHERE a.usuario = 'sembrado' {cual}"
    )
}

/// Un pedido como lo manda el panel. `queda`: el primer día que ya no cubre.
pub fn activacion(id: u128, plan: Plan, meses: u32, monto: i64, queda: i64) -> Activacion {
    Activacion {
        id: Uuid::from_u128(id),
        plan,
        meses,
        monto: Dinero::centimos(monto),
        ultimo_dia: dia_de_numero(queda - 1),
    }
}

fn dia(dia: Dia) -> String {
    escrito(dia_numero(dia))
}

fn plan(plan: Plan) -> &'static str {
    match plan {
        Plan::Basico => "basico",
        Plan::Negocio => "negocio",
    }
}

/// Lo que se vio de una bodega: `plan|prueba|pago`, lo que quedaría al deshacer y sus pagos. Cada
/// fecha es el primer día que ya no cubre; los identificadores, su final.
pub fn visto(vista: &ConPagos) -> String {
    let plazo = |p: dominio::suscripcion::Plazo| {
        format!("{}|{}", dia(p.prueba), p.pago.map_or("-".to_owned(), dia))
    };
    let mut texto = format!("{}|{}", plan(vista.bodega.plan), plazo(vista.bodega.plazo));
    if let Some(si) = vista.al_deshacer {
        let id = si.activacion.to_string();
        let (plan, plazo) = (plan(si.plan), plazo(si.plazo));
        write!(texto, "\ndeshacer {}: {plan}|{plazo}", &id[32..]).unwrap();
    }
    for pago in &vista.pagos {
        write!(
            texto,
            "\n{}|{}|{}|{}|{}|{}|{}{}",
            &pago.id.to_string()[32..],
            dia(pago.dia),
            pago.administrador,
            plan(pago.plan),
            pago.meses,
            pago.monto.en_centimos(),
            dia(pago.hasta),
            if pago.deshecho { "|deshecho" } else { "" }
        )
        .unwrap();
    }
    texto
}

/// El primer día que ya no cubre nada.
pub fn fin(vista: &ConPagos) -> i64 {
    let plazo = vista.bodega.plazo;
    let prueba = dia_numero(plazo.prueba);
    plazo.pago.map_or(prueba, |p| prueba.max(dia_numero(p)))
}

/// Qué respondió, sin los datos de la bodega.
pub fn que_paso(activada: &Activada) -> &'static str {
    match activada {
        Activada::Lista(_) => "lista",
        Activada::YaGuardada => "ya guardada",
        Activada::PasaDelTope => "pasa del tope",
        Activada::Cambiada => "cambiada",
        Activada::SinDueno => "sin dueño",
        Activada::NoExiste => "no existe",
    }
}

pub fn que_paso_al_deshacer(deshecha: &Deshecha) -> &'static str {
    match deshecha {
        Deshecha::Lista(_) => "lista",
        Deshecha::Cambiada => "cambiada",
        Deshecha::NoEsSuya => "no es suya",
        Deshecha::NoExiste => "no existe",
    }
}

pub async fn activar(base: &Base, bodega: Uuid, pedido: Activacion) -> Activada {
    base.activar(desde(EJEMPLO), bodega, pedido).await.unwrap()
}

/// La activa, y tiene que quedar.
pub async fn activada(base: &Base, bodega: Uuid, pedido: Activacion) -> ConPagos {
    match activar(base, bodega, pedido).await {
        Activada::Lista(vista) => vista,
        otra => panic!("no se activó: {}", que_paso(&otra)),
    }
}

pub async fn deshacer(base: &Base, bodega: Uuid, id: u128) -> Deshecha {
    base.deshacer(desde(EJEMPLO), bodega, Uuid::from_u128(id))
        .await
        .unwrap()
}

/// La deshace, y tiene que quedar.
pub async fn deshecha(base: &Base, bodega: Uuid, id: u128) -> ConPagos {
    match deshacer(base, bodega, id).await {
        Deshecha::Lista(vista) => vista,
        otra => panic!("no se deshizo: {}", que_paso_al_deshacer(&otra)),
    }
}

pub async fn ver(base: &Base, bodega: Uuid) -> ConPagos {
    base.bodega_del_panel(bodega).await.unwrap().unwrap()
}

impl Prueba {
    /// Dos administradores, puestos con `mb_migra`: `ejemplo` y `otro`, cada uno con su sesión abierta.
    pub async fn sembrar_administradores(&self) {
        for (quien, usuario) in [(EJEMPLO, "ejemplo"), (OTRO_ADMINISTRADOR, "otro")] {
            let id = quien.administrador;
            self.sql(&format!(
                "INSERT INTO administradores (id, usuario, clave_hash, sal, ultimo_paso)
                 VALUES ('{id}', '{usuario}', 'inventado', decode(repeat('07', 16), 'hex'), 0);
                 INSERT INTO sesiones_admin (huella, administrador_id)
                 VALUES (decode(repeat('{:02x}', 32), 'hex'), '{id}')",
                desde(quien).sesion[0]
            ))
            .await;
        }
    }

    /// Con qué se conecta la orden que crea la cuenta.
    pub fn url_de_migra(&self) -> SecretString {
        self.url_de("mb_migra")
    }

    pub fn url_de(&self, rol: &str) -> SecretString {
        let conexion = self.conexion.clone().username(rol);
        SecretString::from(conexion.to_url_lossy().to_string())
    }

    /// Migra la base vacía con un rol que será el dueño de las tablas y no se salta la seguridad por fila,
    /// como puede pasar en publicación.
    pub async fn migrar_sin_poder(&self) {
        self.migrar_sin_poder_hasta(None).await;
    }

    /// Lo mismo hasta esa migración, para sembrar una base de antes.
    pub async fn migrar_sin_poder_hasta(&self, hasta: Option<i64>) {
        self.sql(
            "DO $$
             DECLARE rol text;
             BEGIN
                 FOREACH rol IN ARRAY ARRAY['mb_tienda', 'mb_plataforma', 'migra_sin_poder'] LOOP
                     BEGIN
                         EXECUTE format('CREATE ROLE %I LOGIN NOSUPERUSER NOBYPASSRLS', rol);
                     EXCEPTION WHEN duplicate_object OR unique_violation THEN NULL;
                     END;
                 END LOOP;
                 EXECUTE format('ALTER DATABASE %I OWNER TO migra_sin_poder', current_database());
             END $$;
             ALTER SCHEMA public OWNER TO migra_sin_poder",
        )
        .await;
        self.seguir_sin_poder(hasta).await;
    }

    /// Las migraciones que falten hasta esa, o todas, con ese mismo rol.
    pub async fn seguir_sin_poder(&self, hasta: Option<i64>) {
        let mut dueno = self.directa(SIN_PODER).await;
        let migrada = datos::MIGRADOR.run_direct(hasta, &mut dueno, false);
        migrada.await.unwrap();
        dueno.close().await.unwrap();
    }

    /// Otra [`Base`] con sitio para `cuantos` pedidos del panel a la vez.
    pub fn base_del_panel(&self, cuantos: u32) -> Base {
        let plataforma = PgPoolOptions::new()
            .max_connections(cuantos)
            .connect_lazy_with(self.conexion.clone().username("mb_plataforma"));
        Base::desde_grupos(self.tienda.clone(), plataforma)
    }

    /// El número del día de hoy en Lima. Si faltan menos de 2 minutos para que cambie, espera a que
    /// cambie: las pruebas dicen «hoy» y tienen que terminar en el mismo día.
    pub async fn hoy_en_lima(&self) -> i64 {
        let falta = "SELECT ceil(extract(epoch FROM
                (now() AT TIME ZONE 'America/Lima')::date + 1
                - (now() AT TIME ZONE 'America/Lima')))::text";
        let falta: u64 = self.texto(falta).await.parse().unwrap();
        if falta < 120 {
            tokio::time::sleep(Duration::from_secs(falta + 1)).await;
        }
        numero_de(&self.hoy().await)
    }

    /// `meses` después de ese día, según PostgreSQL.
    pub async fn mas_meses(&self, dia: i64, meses: u32) -> i64 {
        let dia = escrito(dia);
        let suma = format!("SELECT (date '{dia}' + interval '{meses} months')::date::text");
        numero_de(&self.texto(&suma).await)
    }

    /// Mueve la prueba de esa bodega: `fin` es el primer día que ya no cubre.
    pub async fn prueba_hasta(&self, bodega: Uuid, fin: i64) {
        self.sql(&format!(
            "UPDATE bodegas SET prueba_hasta = date '{}'::timestamp AT TIME ZONE 'America/Lima'
              WHERE id = '{bodega}'",
            escrito(fin)
        ))
        .await;
    }

    /// Un pago puesto a mano en el libro, con cualquier fecha: también una que ya pasó.
    pub async fn sembrar_pago_hasta(&self, bodega: Uuid, id: u128, plan: &str, fin: i64) {
        self.sql(&format!(
            "INSERT INTO pagos_suscripcion
                 (bodega_id, id, administrador_id, meses, monto, plan, hasta)
             VALUES ('{bodega}', '{}', '{}', 1, 3000, '{plan}',
                     date '{}'::timestamp AT TIME ZONE 'America/Lima')",
            Uuid::from_u128(id),
            EJEMPLO.administrador,
            escrito(fin)
        ))
        .await;
    }

    /// Las bodegas y las cuatro tablas del panel, con todo lo demás.
    pub async fn foto_del_panel(&self) -> Vec<String> {
        let mut todo = self.foto().await;
        todo.extend(self.textos(FOTO).await);
        todo
    }

    /// La bitácora del panel, en orden: `administrador|acción|bodega|objeto|céntimos`, con el final de
    /// cada identificador y `-` donde está vacío. Los céntimos, solo en `bodega_activada`.
    pub async fn bitacora_del_panel(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', a.usuario, b.accion, coalesce(right(b.bodega_id::text, 1), '-'),
                              coalesce(right(b.objeto::text, 2), '-'),
                              CASE WHEN b.accion = 'bodega_activada'
                                   THEN coalesce(b.despues::text, '-') END)
               FROM bitacora_admin b JOIN administradores a ON a.id = b.administrador_id
              ORDER BY b.en, b.xmin::text::bigint",
        )
        .await
    }

    /// Cada fila del libro tiene la suya en la bitácora, con la misma persona, y ninguna sobra.
    pub async fn bitacora_y_libro_cuadran(&self) {
        let sueltas = self
            .textos(
                "SELECT coalesce('sin anotar ' || l::text, 'de más ' || b::text)
                   FROM (SELECT bodega_id, administrador_id, coalesce(deshace, id) AS pago,
                                CASE WHEN deshace IS NULL THEN 'bodega_activada'
                                     ELSE 'activacion_deshecha' END AS accion,
                                coalesce(monto, -1) AS monto FROM pagos_suscripcion) AS l
                   FULL JOIN (SELECT *, CASE WHEN accion = 'bodega_activada'
                                             THEN coalesce(despues, -2) ELSE -1 END AS monto
                                FROM bitacora_admin
                               WHERE accion IN ('bodega_activada', 'activacion_deshecha')) AS b
                     ON (b.bodega_id, b.administrador_id, b.objeto, b.accion, b.monto)
                        = (l.bodega_id, l.administrador_id, l.pago, l.accion, l.monto)
                  WHERE l.pago IS NULL OR b.id IS NULL",
            )
            .await;
        assert_eq!(sueltas, Vec::<String>::new());
        let (libro, anotadas) = (
            "SELECT count(*)::text FROM pagos_suscripcion",
            "SELECT count(*)::text FROM bitacora_admin
              WHERE accion IN ('bodega_activada', 'activacion_deshecha')",
        );
        assert_eq!(self.texto(libro).await, self.texto(anotadas).await);
    }

    /// Lo mismo que se mira al terminar, en medio de la prueba.
    pub async fn suscripciones_que_no_cuadran(&self) -> Vec<String> {
        use sqlx::Row;
        let filas = sqlx::query(DESCUADRES).bind(false).fetch_all(&self.admin);
        filas.await.unwrap().iter().map(|f| f.get(0)).collect()
    }

    /// Lo que contesta una orden cualquiera con `mb_migra`, para las que tienen que fallar.
    pub async fn intentar_sql(&self, orden: &str) -> Result<(), sqlx::Error> {
        let orden = AssertSqlSafe(orden.to_owned());
        sqlx::raw_sql(orden).execute(&self.admin).await.map(|_| ())
    }
}
