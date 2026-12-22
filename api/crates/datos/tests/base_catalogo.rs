//! Toda tabla nueva tiene que quedar clasificada aquí y, si es de tienda,
//! con seguridad por fila.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use sqlx::Row;
use sqlx::postgres::PgPool;

/// Tablas con datos de una bodega.
const TIENDA: &[&str] = &["bodegas"];
/// Tablas sin dueño de bodega, solo para `mb_plataforma`.
const PLATAFORMA: &[&str] = &[];

const ROLES: &[&str] = &["mb_tienda", "mb_plataforma"];

async fn denuncias(base: &PgPool) -> Vec<String> {
    let mut denuncias = Vec::new();

    let tablas = sqlx::query(
        "SELECT c.relname::text, c.relrowsecurity, c.relforcerowsecurity,
                EXISTS (SELECT FROM pg_policy p WHERE p.polrelid = c.oid)
           FROM pg_class c
          WHERE c.relnamespace = 'public'::regnamespace
            AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
            AND c.relname <> '_sqlx_migrations'
          ORDER BY c.relname",
    )
    .fetch_all(base)
    .await
    .unwrap();
    for fila in tablas {
        let tabla: String = fila.get(0);
        if TIENDA.contains(&tabla.as_str()) {
            let [activada, forzada, con_politica] = [1, 2, 3].map(|i| fila.get::<bool, _>(i));
            for (cumple, falta) in [
                (activada, "seguridad por fila"),
                (forzada, "seguridad por fila forzada"),
                (con_politica, "política"),
            ] {
                if !cumple {
                    denuncias.push(format!("{tabla}: sin {falta}"));
                }
            }
        } else if !PLATAFORMA.contains(&tabla.as_str()) {
            denuncias.push(format!("{tabla}: sin clasificar"));
        }
    }

    for rol in ROLES {
        let fila = sqlx::query(
            "SELECT r.rolsuper, r.rolbypassrls,
                    EXISTS (SELECT FROM pg_class c
                             WHERE c.relnamespace = 'public'::regnamespace
                               AND pg_has_role(r.oid, c.relowner, 'MEMBER'))
               FROM pg_roles r
              WHERE r.rolname = $1",
        )
        .bind(*rol)
        .fetch_one(base)
        .await
        .unwrap();
        for (indice, falta) in ["es superusuario", "salta la seguridad", "es dueño"]
            .iter()
            .enumerate()
        {
            if fila.get::<bool, _>(indice) {
                denuncias.push(format!("{rol}: {falta}"));
            }
        }
    }

    denuncias
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_catalogo_cumple_las_reglas(base: PgPool) {
    assert_eq!(denuncias(&base).await, Vec::<String>::new());
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_tabla_suelta_se_denuncia(base: PgPool) {
    sqlx::query("CREATE TABLE suelta (id uuid PRIMARY KEY)")
        .execute(&base)
        .await
        .unwrap();
    assert_eq!(denuncias(&base).await, ["suelta: sin clasificar"]);
}
