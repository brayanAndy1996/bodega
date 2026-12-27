//! Toda tabla nueva tiene que quedar clasificada aquí y, si es de tienda, con seguridad
//! por fila y con `bodega_id` en su clave y en sus referencias (CA-9 de la spec 002).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::Saldos;
use sqlx::Row;
use sqlx::postgres::PgPool;

/// Tablas con datos de una bodega.
const TIENDA: &[&str] = &[
    "anulaciones",
    "bitacora",
    "bodegas",
    "clientes",
    "compras",
    "costos",
    "gastos",
    "movimientos_cuenta",
    "movimientos_stock",
    "productos",
    "sesiones",
    "usuarios",
    "venta_lineas",
    "ventas",
];
/// Tablas sin dueño de bodega, solo para `mb_plataforma`.
const PLATAFORMA: &[&str] = &["intentos_ingreso"];

const ROLES: &[&str] = &["mb_tienda", "mb_plataforma"];

/// Claves y referencias de una tabla de tienda que dejan fuera a la bodega.
async fn sin_bodega(base: &PgPool, tabla: &str) -> Vec<String> {
    // Una referencia une `bodega_id` con el `bodega_id` de la otra tabla, o con el `id` de
    // `bodegas`. Que la columna esté, pero unida con otra, no protege nada.
    let filas = sqlx::query(
        "SELECT r.conname::text
           FROM pg_constraint r
          WHERE r.conrelid = $1::regclass
            AND r.contype IN ('p', 'f')
            AND NOT EXISTS (
                SELECT FROM unnest(r.conkey, r.confkey) AS par (propia, ajena)
                  JOIN pg_attribute a ON a.attrelid = r.conrelid AND a.attnum = par.propia
                  LEFT JOIN pg_attribute b ON b.attrelid = r.confrelid AND b.attnum = par.ajena
                 WHERE a.attname = 'bodega_id'
                   AND (r.contype = 'p'
                        OR b.attname = CASE WHEN r.confrelid = 'bodegas'::regclass
                                            THEN 'id' ELSE 'bodega_id' END))
         UNION ALL
         SELECT 'clave (no tiene)'
          WHERE NOT EXISTS (SELECT FROM pg_constraint
                             WHERE conrelid = $1::regclass AND contype = 'p')
          ORDER BY 1",
    )
    .bind(tabla)
    .fetch_all(base)
    .await
    .unwrap();
    filas
        .iter()
        .map(|fila| format!("{tabla}: {} no incluye bodega_id", fila.get::<String, _>(0)))
        .collect()
}

async fn denuncias(base: &PgPool, tienda: &[&str]) -> Vec<String> {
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
        if tienda.contains(&tabla.as_str()) {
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
            if tabla != "bodegas" {
                denuncias.extend(sin_bodega(base, &tabla).await);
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
    let _saldos = Saldos::de(&base.connect_options());
    assert_eq!(denuncias(&base, TIENDA).await, Vec::<String>::new());
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_tabla_suelta_se_denuncia(base: PgPool) {
    let _saldos = Saldos::de(&base.connect_options());
    sqlx::query("CREATE TABLE suelta (id uuid PRIMARY KEY)")
        .execute(&base)
        .await
        .unwrap();
    assert_eq!(denuncias(&base, TIENDA).await, ["suelta: sin clasificar"]);
}

/// CA-9: comprueba que la revisión de claves y referencias sí denuncia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_una_clave_o_referencia_sin_bodega_se_denuncia(base: PgPool) {
    let _saldos = Saldos::de(&base.connect_options());
    sqlx::raw_sql(
        "CREATE TABLE buena (bodega_id uuid REFERENCES bodegas, id uuid, usuario_id uuid,
                             PRIMARY KEY (bodega_id, id),
                             CONSTRAINT buena_ref FOREIGN KEY (bodega_id, usuario_id)
                                 REFERENCES usuarios);
         CREATE TABLE mala (bodega_id uuid, id uuid, usuario_id uuid, 
                            CONSTRAINT mala_clave PRIMARY KEY (id),
                            CONSTRAINT mala_cruzada FOREIGN KEY (usuario_id, bodega_id)
                                REFERENCES usuarios (bodega_id, id));
         CREATE TABLE peor (bodega_id uuid, mala_id uuid,
                            CONSTRAINT peor_ref FOREIGN KEY (mala_id) REFERENCES mala);
         ALTER TABLE buena ENABLE ROW LEVEL SECURITY; ALTER TABLE buena FORCE ROW LEVEL SECURITY;
         ALTER TABLE mala ENABLE ROW LEVEL SECURITY; ALTER TABLE mala FORCE ROW LEVEL SECURITY;
         ALTER TABLE peor ENABLE ROW LEVEL SECURITY; ALTER TABLE peor FORCE ROW LEVEL SECURITY;
         CREATE POLICY p ON buena USING (true);
         CREATE POLICY p ON mala USING (true);
         CREATE POLICY p ON peor USING (true);",
    )
    .execute(&base)
    .await
    .unwrap();
    let tienda = [TIENDA, &["buena", "mala", "peor"]].concat();
    assert_eq!(
        denuncias(&base, &tienda).await,
        [
            "mala: mala_clave no incluye bodega_id",
            "mala: mala_cruzada no incluye bodega_id",
            "peor: clave (no tiene) no incluye bodega_id",
            "peor: peor_ref no incluye bodega_id",
        ]
    );
}
