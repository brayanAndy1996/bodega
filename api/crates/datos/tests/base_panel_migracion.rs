//! Spec 020, CA-17: migrar una base de la 019 no cambia ninguna fila, y los únicos permisos que cambian
//! son los del panel. Y CA-8: el libro mueve la suscripción aunque el dueño de las tablas no sea
//! superusuario, como puede pasar en publicación.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::panel::{EJEMPLO, activacion, activada, deshecha, fin, ver, visto};
use comun::resumen::escrito;
use comun::{A, B, HUELLA_A, HUELLA_B, QUIEN_A, QUIEN_B, preparar};
use datos::MIGRADOR;
use dominio::celulares::Plan::{Basico, Negocio};
use sqlx::Connection;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// De cada tabla, columna, regla y función, quién puede qué.
const PERMISOS: &str = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relowner::regrole,
                                          c.relacl, c.relrowsecurity, c.relforcerowsecurity)
      FROM pg_class c
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
    UNION ALL
    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, a.attacl)
      FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND a.attnum > 0
       AND NOT a.attisdropped
    UNION ALL SELECT 'regla ' || p::text FROM pg_policies p
    UNION ALL
    SELECT concat_ws(' ', 'funcion', proname, proowner::regrole, proacl, prosecdef, prosrc)
      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
     ORDER BY 1";

const NUEVAS: [&str; 4] = [
    "administradores",
    "bitacora_admin",
    "pagos_suscripcion",
    "sesiones_admin",
];

/// Las dos bodegas venían trabajando con la 019. B está en Básico por la orden de antes, que no dejaba
/// fila en ningún libro, y vencida; en A pagaron por esa misma vía.
#[sqlx::test(migrations = false)]
async fn ca_17_migrar_una_base_de_la_019_no_cambia_ninguna_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(16, &prueba.admin).await.unwrap();
    prueba.vienen_de_antes_de_la_020();
    let hay = "SELECT count(*)::text FROM pg_class
                WHERE relname IN ('administradores', 'bitacora_admin', 'pagos_suscripcion',
                                  'sesiones_admin', 'mover_suscripcion')";
    assert_eq!(prueba.texto(hay).await, "0", "ya estaba la 020");
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
    }
    let hoy = prueba.hoy_en_lima().await;
    prueba.prueba_hasta(B, hoy - 20).await;
    prueba
        .sql(&format!(
            "UPDATE bodegas SET plan = 'basico' WHERE id = '{B}';
             UPDATE productos SET minimo = 6, vence = '2027-01-15', foto = id
              WHERE nombre LIKE 'Leche%';
             INSERT INTO intentos_ingreso (clave, fallos) VALUES (sha256('x'), ARRAY[now()])"
        ))
        .await;
    let filas = prueba.foto().await;
    let permisos = prueba.textos(PERMISOS).await;

    // Hasta la 0017 y no más: lo que agregue otra spec se mira en la suya.
    MIGRADOR.run_to(17, &prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(hay).await, "4");
    assert_eq!(prueba.foto().await, filas);
    for tabla in NUEVAS {
        let cuantas = format!("SELECT count(*)::text FROM {tabla}");
        assert_eq!(prueba.texto(&cuantas).await, "0", "{tabla}");
    }
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");
    // De lo de antes solo cambia registrar una bodega: ahora, únicamente su identificador y su nombre.
    let despues = prueba.textos(PERMISOS).await;
    let ya_no: Vec<_> = permisos.iter().filter(|p| !despues.contains(p)).collect();
    let bodegas = "tabla bodegas r mb_migra {mb_migra=arwdDxt/mb_migra,mb_tienda=r/mb_migra,";
    assert_eq!(
        ya_no,
        [
            "columna bodegas id",
            "columna bodegas nombre",
            &format!("{bodegas}mb_plataforma=ar/mb_migra}} t t"),
        ]
    );
    // Lo de las tablas nuevas se mira en `adversarial_permisos.rs`. Las funciones van todas, aunque se
    // llamen como una de ellas.
    let de_una_nueva =
        |p: &str| !p.starts_with("funcion ") && NUEVAS.iter().any(|tabla| p.contains(tabla));
    let ahora: Vec<_> = despues
        .iter()
        .filter(|p| !permisos.contains(p) && !de_una_nueva(p))
        .map(|p| {
            p.split(" BEGIN")
                .next()
                .unwrap()
                .split('\n')
                .next()
                .unwrap()
        })
        .collect();
    assert_eq!(
        ahora,
        [
            "columna bodegas id {mb_plataforma=a/mb_migra}",
            "columna bodegas nombre {mb_plataforma=a/mb_migra}",
            // Un disparador que solo rechaza: no importa quién la pueda ejecutar.
            "funcion bitacora_admin_intacta mb_migra f ",
            "funcion mover_suscripcion mb_migra {mb_migra=X/mb_migra} t ",
            // La que copia lo de antes corre con los permisos de quien agrega la fila.
            "funcion pagos_suscripcion_antes mb_migra {mb_migra=X/mb_migra} f ",
            "regla (public,bodegas,libro_de_suscripcion,PERMISSIVE,{mb_migra},ALL,true,)",
            &format!("{bodegas}mb_plataforma=r/mb_migra}} t t"),
        ]
    );

    // Las sesiones sirven, y las dos se activan: B, desde el plan que ya tenía.
    let base = &prueba.base;
    assert_eq!(base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    assert_eq!(base.sesion(&HUELLA_B).await.unwrap(), Some(QUIEN_B));
    prueba.sembrar_administradores().await;
    let antes = visto(&ver(base, B).await);
    assert_eq!(antes, format!("basico|{}|-", escrito(hoy - 20)));
    let queda = prueba.mas_meses(hoy, 1).await;
    let vista = activada(base, B, activacion(0xC1, Negocio, 1, 5000, queda)).await;
    assert_eq!((vista.bodega.plan, fin(&vista)), (Negocio, queda));
    let vista = deshecha(base, B, 0xC1).await;
    assert_eq!(vista.bodega.plan, Basico);
    let queda = prueba.mas_meses(fin(&ver(base, A).await), 1).await;
    activada(base, A, activacion(0xC2, Basico, 1, 3000, queda)).await;
}

/// La base entera, migrada por alguien que no se salta la seguridad por fila: el libro mueve el plan
/// igual, solo en su bodega, y los roles del servidor siguen sin poder.
#[sqlx::test(migrations = false)]
async fn ca_08_el_libro_mueve_el_plan_sin_un_dueno_superusuario(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba
        .sql(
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
    let mut dueno = prueba.directa("migra_sin_poder").await;
    MIGRADOR.run_direct(None, &mut dueno, false).await.unwrap();
    dueno.close().await.unwrap();
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    let hasta = "2027-02-07 05:00:00+00";
    let pago = format!(
        "INSERT INTO pagos_suscripcion (bodega_id, administrador_id, meses, monto, plan, hasta)
         VALUES ('{A}', '{}', 1, 3000, 'basico', '{hasta}')",
        EJEMPLO.administrador
    );
    let pago = sqlx::AssertSqlSafe(pago);
    sqlx::raw_sql(pago)
        .execute(&prueba.plataforma)
        .await
        .unwrap();
    let planes = "SELECT concat_ws('|', right(id::text, 1), plan, pago_hasta AT TIME ZONE 'UTC')
                    FROM bodegas ORDER BY 1";
    assert_eq!(
        prueba.textos(planes).await,
        ["a|basico|2027-02-07 05:00:00", "b|negocio"]
    );
    let directo = sqlx::raw_sql("UPDATE bodegas SET plan = 'negocio'");
    let directo = directo.execute(&prueba.plataforma).await;
    assert!(comun::sin_permiso(directo));
}
