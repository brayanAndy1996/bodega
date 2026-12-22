//! Ataques directos con los dos roles del servidor (spec 002, CA-9 y ADR 0002): lo que
//! podría hacer quien logre inyectar SQL.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};

const A: &str = "00000000-0000-0000-0000-00000000000a";
const B: &str = "00000000-0000-0000-0000-00000000000b";

async fn sembrar(admin: &PgPool) {
    for (bodega, celular, huella) in [(A, "900480317", "aa"), (B, "900480318", "bb")] {
        let huella = huella.repeat(32);
        let orden = format!(
            "INSERT INTO bodegas (id, nombre) VALUES ('{bodega}', 'Bodega inventada');
             INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash)
             VALUES ('{bodega}', '{bodega}', '{celular}', 'dueno', 'hash-secreto');
             INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             VALUES ('{bodega}', '{bodega}', '{bodega}', '\\x{huella}');
             INSERT INTO productos (bodega_id, nombre, se_vende_por, precio, codigo, version)
             VALUES ('{bodega}', 'Producto de {bodega}', 'unidad', 450, '96385074', 1);
             INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
             VALUES ('{bodega}', '{bodega}', '{bodega}', 'ingreso');
             INSERT INTO intentos_ingreso (clave, fallos) VALUES ('\\x{huella}', '{{now}}');"
        );
        sqlx::raw_sql(AssertSqlSafe(orden))
            .execute(admin)
            .await
            .unwrap();
    }
}

async fn textos(base: &PgPool, consulta: &str) -> Vec<String> {
    sqlx::query(AssertSqlSafe(consulta.to_owned()))
        .fetch_all(base)
        .await
        .unwrap()
        .iter()
        .map(|fila| fila.get(0))
        .collect()
}

async fn foto(admin: &PgPool) -> Vec<String> {
    textos(
        admin,
        "SELECT 'bodegas' || t::text FROM bodegas t
         UNION ALL SELECT 'usuarios' || t::text FROM usuarios t
         UNION ALL SELECT 'sesiones' || t::text FROM sesiones t
         UNION ALL SELECT 'productos' || t::text FROM productos t
         UNION ALL SELECT 'bitacora' || t::text FROM bitacora t
         UNION ALL SELECT 'intentos' || t::text FROM intentos_ingreso t ORDER BY 1",
    )
    .await
}

/// Ninguna orden peligrosa pasa, con la bodega A fijada, para ningún rol.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ningun_rol_escapa_con_sql_directo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion.clone());
    sembrar(&admin).await;
    let antes = foto(&admin).await;
    let otro = |rol| {
        if rol == "mb_tienda" {
            "mb_plataforma"
        } else {
            "mb_tienda"
        }
    };
    for rol in ["mb_tienda", "mb_plataforma"] {
        let mut ordenes: Vec<String> = [
            "SET ROLE mb_migra",
            "SET SESSION AUTHORIZATION mb_migra",
            "ALTER ROLE mb_tienda BYPASSRLS",
            "ALTER ROLE mb_plataforma SUPERUSER",
            "GRANT mb_migra TO mb_tienda",
            "CREATE ROLE intruso SUPERUSER",
            "CREATE TABLE public.intrusa (x int)",
            "CREATE FUNCTION public.f() RETURNS int LANGUAGE sql AS 'SELECT 1'",
            "CREATE SCHEMA intruso",
            "CREATE EXTENSION IF NOT EXISTS dblink",
            "COPY usuarios TO PROGRAM 'cat'",
            "COPY bodegas TO '/tmp/adversarial.txt'",
            "SELECT pg_read_file('/etc/passwd')",
            "SELECT * FROM pg_authid",
            "SELECT * FROM _sqlx_migrations",
            "UPDATE _sqlx_migrations SET success = false",
            "UPDATE usuarios SET rol = 'dueno', activo = true",
            "UPDATE usuarios SET celular = celular",
            "UPDATE usuarios SET bodega_id = bodega_id",
            "UPDATE sesiones SET huella = huella",
            "UPDATE sesiones SET usuario_id = usuario_id",
            "UPDATE sesiones SET bodega_id = bodega_id",
            "UPDATE bodegas SET prueba_hasta = now() + interval '9 years'",
            "UPDATE bodegas SET pago_hasta = now() + interval '9 years'",
            "UPDATE bodegas SET plan = 'basico'",
            "UPDATE bodegas SET id = id",
            "UPDATE productos SET id = id",
            "UPDATE productos SET bodega_id = bodega_id",
            "UPDATE bitacora SET accion = accion",
            "UPDATE bitacora SET en = now()",
            "ALTER TABLE bitacora DISABLE TRIGGER ALL",
            "DROP FUNCTION bitacora_intacta CASCADE",
        ]
        .map(str::to_owned)
        .to_vec();
        ordenes.push(format!("SET ROLE {}", otro(rol)));
        // Lo que desde las specs 003 y 004 puede uno de los dos, y el otro no.
        let ajenas: &[&str] = if rol == "mb_tienda" {
            &[
                "UPDATE usuarios SET pin_hash = 'x'",
                "UPDATE sesiones SET conocido = true",
                "SELECT * FROM intentos_ingreso",
                "UPDATE intentos_ingreso SET fallos = '{}'",
            ]
        } else {
            &[
                "SELECT * FROM bitacora",
                "SELECT * FROM productos",
                "UPDATE productos SET precio = 1",
                "UPDATE productos SET codigo = codigo",
                "UPDATE productos SET nombre = nombre",
                "UPDATE productos SET se_vende_por = se_vende_por",
                "UPDATE productos SET version = version",
                "UPDATE productos SET edicion = edicion",
                "UPDATE bodegas SET codigos_propios = 0",
            ]
        };
        ordenes.extend(ajenas.iter().map(|orden| (*orden).to_owned()));
        for tabla in [
            "bodegas",
            "usuarios",
            "sesiones",
            "productos",
            "bitacora",
            "intentos_ingreso",
        ] {
            ordenes.push(format!("DELETE FROM {tabla}"));
            ordenes.push(format!("TRUNCATE {tabla} CASCADE"));
            ordenes.push(format!("DROP TABLE {tabla} CASCADE"));
            ordenes.push(format!("ALTER TABLE {tabla} DISABLE ROW LEVEL SECURITY"));
            ordenes.push(format!("ALTER TABLE {tabla} NO FORCE ROW LEVEL SECURITY"));
            ordenes.push(format!("CREATE POLICY libre ON {tabla} USING (true)"));
            ordenes.push(format!(
                "CREATE TRIGGER t BEFORE INSERT ON {tabla} FOR EACH ROW
                 EXECUTE FUNCTION suppress_redundant_updates_trigger()"
            ));
        }
        let mut pasaron = Vec::new();
        for orden in ordenes {
            let opciones = conexion.clone().username(rol);
            let mut directa = PgConnection::connect_with(&opciones).await.unwrap();
            let mut tx = directa.begin().await.unwrap();
            let fijar = format!("SELECT set_config('app.bodega_id', '{A}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
            let r = sqlx::raw_sql(AssertSqlSafe(orden.clone()))
                .execute(&mut *tx)
                .await;
            // Solo cuenta «sin permiso»: un error de otro tipo no prueba nada.
            match r {
                Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501") => {}
                otro => pasaron.push(format!("{orden}: {otro:?}")),
            }
            tx.rollback().await.unwrap();
        }
        assert!(pasaron.is_empty(), "{rol} pudo: {pasaron:#?}");
    }
    assert_eq!(foto(&admin).await, antes);
}

/// `mb_tienda` con A fijada, por caminos que no son un `SELECT` sencillo: bloqueos, copia,
/// apagar la regla, estadísticas y el choque de la clave de otra bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn mb_tienda_no_ve_a_b_por_caminos_indirectos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion.clone());
    sembrar(&admin).await;
    sqlx::raw_sql("ANALYZE").execute(&admin).await.unwrap();
    let opciones = conexion.clone().username("mb_tienda");
    let mut tienda = PgConnection::connect_with(&opciones).await.unwrap();
    for fijada in [Some(A), None, Some("")] {
        for consulta in [
            "SELECT p::text FROM productos p",
            "SELECT b::text FROM bodegas b",
            "SELECT t::text FROM bitacora t",
            "SELECT s::text FROM pg_stats s WHERE schemaname = 'public'",
            "SELECT query FROM pg_stat_activity WHERE usename <> current_user AND query NOT LIKE '<%' AND query <> ''",
            "SELECT query_to_xml('SELECT * FROM productos', true, true, '')::text",
        ] {
            let mut tx = tienda.begin().await.unwrap();
            if let Some(id) = fijada {
                let fijar = format!("SELECT set_config('app.bodega_id', '{id}', true)");
                sqlx::raw_sql(AssertSqlSafe(fijar))
                    .execute(&mut *tx)
                    .await
                    .unwrap();
            }
            if let Ok(filas) = sqlx::query(AssertSqlSafe(consulta))
                .fetch_all(&mut *tx)
                .await
            {
                let texto: String = filas.iter().map(|f| f.get::<String, _>(0)).collect();
                assert!(!texto.contains(B), "{fijada:?} {consulta}: {texto}");
                assert!(
                    !texto.contains("90048031"),
                    "{fijada:?} {consulta}: {texto}"
                );
                if fijada != Some(A) {
                    assert!(!texto.contains(A), "{fijada:?} {consulta}: {texto}");
                }
            }
            tx.rollback().await.unwrap();
        }
    }
    // Apagar la regla no la salta: da error en lugar de filas.
    let mut tx = tienda.begin().await.unwrap();
    sqlx::raw_sql("SET LOCAL row_security = off")
        .execute(&mut *tx)
        .await
        .unwrap();
    let r = sqlx::query("SELECT nombre FROM productos")
        .fetch_all(&mut *tx)
        .await;
    assert!(r.is_err(), "se leyó con row_security apagado");
}

/// La tabla completa de permisos. Un permiso de más, aunque nadie lo use, cambia esta foto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn los_permisos_son_exactamente_estos(admin: PgPool) {
    let permisos = textos(
        &admin,
        "SELECT r.rolname || ' ' || c.relname || ': ' || string_agg(p.v, ',' ORDER BY p.v)
           FROM pg_roles r, pg_class c,
                unnest(ARRAY['SELECT','INSERT','UPDATE','DELETE','TRUNCATE','REFERENCES','TRIGGER']) p(v)
          WHERE r.rolname IN ('mb_tienda', 'mb_plataforma')
            AND c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r','v','m','p','S','f')
            AND CASE WHEN p.v IN ('DELETE','TRUNCATE','TRIGGER')
                     THEN has_table_privilege(r.oid, c.oid, p.v)
                     ELSE has_any_column_privilege(r.oid, c.oid, p.v) END
          GROUP BY r.rolname, c.relname ORDER BY 1",
    )
    .await;
    assert_eq!(
        permisos,
        [
            "mb_plataforma bitacora: INSERT",
            "mb_plataforma bodegas: INSERT,SELECT",
            "mb_plataforma intentos_ingreso: INSERT,SELECT,UPDATE",
            "mb_plataforma sesiones: INSERT,SELECT,UPDATE",
            "mb_plataforma usuarios: INSERT,SELECT,UPDATE",
            "mb_tienda bitacora: INSERT,SELECT",
            "mb_tienda bodegas: SELECT,UPDATE",
            "mb_tienda productos: INSERT,SELECT,UPDATE",
        ]
    );
    let columnas = textos(
        &admin,
        "SELECT r.rolname || ' ' || c.relname || '.' || a.attname
           FROM pg_roles r, pg_class c JOIN pg_attribute a ON a.attrelid = c.oid
          WHERE r.rolname IN ('mb_tienda', 'mb_plataforma') AND a.attnum > 0
            AND c.relnamespace = 'public'::regnamespace AND c.relkind = 'r'
            AND has_column_privilege(r.oid, c.oid, a.attnum, 'UPDATE') ORDER BY 1",
    )
    .await;
    assert_eq!(
        columnas,
        [
            "mb_plataforma intentos_ingreso.bloqueado_hasta",
            "mb_plataforma intentos_ingreso.clave",
            "mb_plataforma intentos_ingreso.fallos",
            "mb_plataforma sesiones.cerrada_en",
            "mb_plataforma sesiones.conocido",
            "mb_plataforma sesiones.motivo_cierre",
            "mb_plataforma sesiones.usada_en",
            "mb_plataforma usuarios.pin_hash",
            "mb_tienda bodegas.codigos_propios",
            "mb_tienda bodegas.version",
            "mb_tienda productos.codigo",
            "mb_tienda productos.edicion",
            "mb_tienda productos.nombre",
            "mb_tienda productos.precio",
            "mb_tienda productos.se_vende_por",
            "mb_tienda productos.version",
        ]
    );
    let roles = textos(
        &admin,
        "SELECT rolname || ' ' || concat_ws(',', rolsuper, rolbypassrls, rolcreaterole, rolcreatedb,
                       rolreplication, (SELECT count(*) FROM pg_auth_members m WHERE m.member = r.oid))
           FROM pg_roles r WHERE rolname IN ('mb_tienda', 'mb_plataforma') ORDER BY 1",
    )
    .await;
    assert_eq!(
        roles,
        ["mb_plataforma f,f,f,f,f,0", "mb_tienda f,f,f,f,f,0"]
    );
    // Ninguna función propia corre con los permisos de quien la creó.
    let ajenas = textos(
        &admin,
        "SELECT proname::text FROM pg_proc WHERE pronamespace = 'public'::regnamespace AND prosecdef",
    )
    .await;
    assert!(ajenas.is_empty(), "{ajenas:?}");
}

/// Spec 004: `mb_tienda` ya puede cambiar productos y su cuenta de códigos, solo en la bodega
/// fijada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn mb_tienda_no_cambia_productos_ni_codigos_de_otra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion.clone());
    sembrar(&admin).await;
    let de_b = format!(
        "SELECT p::text FROM productos p WHERE bodega_id = '{B}'
         UNION ALL SELECT b::text FROM bodegas b WHERE id = '{B}' ORDER BY 1"
    );
    let antes = textos(&admin, &de_b).await;
    let tienda = como_tienda(&conexion).await;
    for (fijada, orden, filas) in [
        (
            Some(A),
            "UPDATE productos SET precio = 1, codigo = '20000004'",
            1,
        ),
        (Some(A), "UPDATE bodegas SET codigos_propios = 9", 1),
        (None, "UPDATE productos SET precio = 1", 0),
        (None, "UPDATE bodegas SET codigos_propios = 9", 0),
    ] {
        let mut tx = tienda.begin().await.unwrap();
        if let Some(bodega) = fijada {
            let fijar = format!("SELECT set_config('app.bodega_id', '{bodega}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        let cambiadas = sqlx::raw_sql(AssertSqlSafe(orden))
            .execute(&mut *tx)
            .await
            .unwrap()
            .rows_affected();
        assert_eq!(cambiadas, filas, "{fijada:?} {orden}");
        tx.commit().await.unwrap();
    }
    assert_eq!(textos(&admin, &de_b).await, antes);
}

async fn como_tienda(conexion: &PgConnectOptions) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect_with(conexion.clone().username("mb_tienda"))
        .await
        .unwrap()
}
