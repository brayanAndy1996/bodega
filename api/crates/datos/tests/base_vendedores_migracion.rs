//! Spec 023, CA-14: migrar una base de la 022 con la 0020 no cambia ninguna fila y agrega solo lo suyo, la
//! corra un superusuario o no, y lo de antes sigue sirviendo. Lo de la 0021, que es de las compras, va aparte.
//!
//! Casi todo pasa desde que está la migración: mira lo que hace la base y no el código.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, entrar};
use comun::codigos::{CODIGO, en};
use comun::panel::SIN_PODER;
use comun::vendedores::{COMO_MARIA, DE_MARIA, MARIA, PIDE_A, dar_codigo, listo, quitado, quitar};
use comun::{A, B, HUELLA_A, PIN_HASH, Prueba, QUIEN_A, QUIEN_B, celular, preparar};
use datos::{MIGRADOR, Rol};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Cómo es cada tabla, columna, regla y función, y quién puede qué. Sin quién la creó: eso cambia con el
/// que migra.
const COMO_ES: &str = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relrowsecurity,
                                         c.relforcerowsecurity)
      FROM pg_class c
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
    UNION ALL
    SELECT concat_ws(' ', 'permiso', table_name, column_name, grantee, privilege_type)
      FROM information_schema.column_privileges
     WHERE table_schema = 'public' AND grantee IN ('mb_tienda', 'mb_plataforma')
    UNION ALL
    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, format_type(a.atttypid, a.atttypmod),
                     CASE WHEN a.attnotnull THEN 'obligatoria' END, pg_get_expr(d.adbin, d.adrelid))
      FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
      LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND a.attnum > 0
       AND NOT a.attisdropped
    UNION ALL SELECT concat_ws(' ', 'indice', indexdef) FROM pg_indexes WHERE schemaname = 'public'
    UNION ALL
    SELECT concat_ws(' ', 'condicion', conrelid::regclass, conname, pg_get_constraintdef(oid))
      FROM pg_constraint WHERE connamespace = 'public'::regnamespace
    UNION ALL
    SELECT concat_ws(' ', 'disparador', tgrelid::regclass, pg_get_triggerdef(oid))
      FROM pg_trigger WHERE NOT tgisinternal
    UNION ALL SELECT 'regla ' || p::text FROM pg_policies p
    UNION ALL
    SELECT concat_ws(' ', 'funcion', proname, prosecdef, proconfig, prosrc)
      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
     ORDER BY 1";

/// Las dos bodegas venían trabajando con la 022: ventas, stock, costos, fiado, un vendedor con PIN y sin
/// nombre, otro ya retirado, sesiones de todos y un código sin usar.
async fn sembrar_como_antes(prueba: &Prueba) {
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
    }
    prueba.quitar_las_columnas_de_la_023().await;
    prueba.sembrar_persona(A, MARIA, DE_MARIA, "vendedor").await;
    let ana = uuid::Uuid::from_u128(0xA4);
    prueba
        .sembrar_persona(A, ana, "900000004", "vendedor")
        .await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE id = '{ana}';
             INSERT INTO intentos_ingreso (clave, fallos) VALUES (sha256('x'), ARRAY[now()])"
        ))
        .await;
    for n in [1, 2] {
        prueba
            .abrir_a_mano(en(COMO_MARIA, n), n, None, DIA, HORA)
            .await;
    }
    prueba.cerrar_en(2, "salir", prueba.ahora().await).await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
}

/// Lo que agrega la 0020, y nada más.
const LO_NUEVO: [&str; 21] = [
    "columna usuarios nombre text",
    "columna usuarios pin_hash text",
    "columna usuarios por_plan boolean obligatoria false",
    "columna ventas entrego_id uuid",
    "condicion usuarios usuarios_nombre_check \
     CHECK (((char_length(nombre) >= 1) AND (char_length(nombre) <= 40)))",
    "condicion usuarios usuarios_por_plan CHECK ((NOT (activo AND por_plan)))",
    "condicion usuarios usuarios_sin_pin CHECK (((pin_hash IS NOT NULL) OR ((rol = 'vendedor'::text) AND \
     (nombre IS NOT NULL))))",
    "condicion ventas ventas_entrego_check CHECK ((entrego_id <> usuario_id))",
    "condicion ventas ventas_entrego_fkey \
     FOREIGN KEY (bodega_id, entrego_id) REFERENCES usuarios(bodega_id, id)",
    "permiso usuarios activo mb_tienda SELECT",
    "permiso usuarios bodega_id mb_tienda SELECT",
    "permiso usuarios id mb_tienda SELECT",
    "permiso usuarios nombre mb_plataforma INSERT",
    "permiso usuarios nombre mb_plataforma SELECT",
    "permiso usuarios nombre mb_tienda SELECT",
    "permiso usuarios por_plan mb_plataforma INSERT",
    "permiso usuarios por_plan mb_plataforma SELECT",
    "permiso usuarios por_plan mb_plataforma UPDATE",
    "permiso usuarios rol mb_tienda SELECT",
    "permiso ventas entrego_id mb_tienda INSERT",
    "permiso ventas entrego_id mb_tienda SELECT",
];

/// La base que ya se sembró, antes y después de la 0020. Después se usa con el código de hoy.
async fn no_cambia_nada(prueba: &Prueba, sin_poder: bool) {
    let hay = "SELECT count(*)::text FROM information_schema.columns
                WHERE table_schema = 'public' AND column_name IN ('por_plan', 'entrego_id')";
    assert_eq!(prueba.texto(hay).await, "0", "ya estaba la 0020");
    let filas = prueba.foto_entera().await;
    let era = prueba.textos(COMO_ES).await;

    if sin_poder {
        prueba.seguir_sin_poder(Some(20)).await;
    } else {
        MIGRADOR.run_to(20, &prueba.admin).await.unwrap();
    }

    assert_eq!(prueba.foto_entera().await, filas);
    let vacias = "SELECT concat_ws(' ', count(*), count(nombre), count(*) FILTER (WHERE por_plan),
                                   (SELECT count(entrego_id) FROM ventas)) FROM usuarios";
    assert_eq!(prueba.texto(vacias).await, "4 0 0 0");
    let es = prueba.textos(COMO_ES).await;
    let ya_no: Vec<_> = era.iter().filter(|fila| !es.contains(fila)).collect();
    assert_eq!(ya_no, ["columna usuarios pin_hash text obligatoria"]);
    let nuevo: Vec<_> = es.iter().filter(|fila| !era.contains(fila)).collect();
    assert_eq!(nuevo, LO_NUEVO);
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");

    // Con las que falten, todo lo de antes sirve: la sesión, el PIN y el vendedor sin nombre.
    if sin_poder {
        prueba.seguir_sin_poder(None).await;
    } else {
        MIGRADOR.run(&prueba.admin).await.unwrap();
    }
    let base = &prueba.base;
    assert_eq!(base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    let maria = en(COMO_MARIA, 1);
    assert_eq!(base.sesion(&[1; 32]).await.unwrap(), Some(maria));
    let cuenta = base.cuenta(&celular(DE_MARIA)).await.unwrap().unwrap();
    assert_eq!(cuenta.rol, Rol::Vendedor);
    assert_eq!(cuenta.pin_hash.as_deref(), Some(PIN_HASH));
    assert!(entrar(base, maria, PIN_HASH, &[3; 32]).await.unwrap());
}

#[sqlx::test(migrations = false)]
async fn ca_14_migrar_una_base_de_la_022_no_cambia_ninguna_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(19, &prueba.admin).await.unwrap();
    sembrar_como_antes(&prueba).await;
    no_cambia_nada(&prueba, false).await;
}

/// En publicación el dueño de las tablas puede no ser superusuario, y con la seguridad por fila forzada no
/// vería ninguna.
#[sqlx::test(migrations = false)]
async fn ca_14_migrar_sin_superusuario_tampoco_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.migrar_sin_poder_hasta(Some(19)).await;
    sembrar_como_antes(&prueba).await;
    let de_quien = "SELECT DISTINCT tableowner::text FROM pg_tables WHERE schemaname = 'public'";
    assert_eq!(prueba.textos(de_quien).await, [SIN_PODER]);
    no_cambia_nada(&prueba, true).await;
}

/// Y en las dos, sobre lo de antes, el dueño ya da un código y quita: también a quien no tiene nombre.
#[sqlx::test(migrations = false)]
async fn ca_14_sobre_una_base_de_antes_ya_se_dan_y_se_quitan_accesos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.migrar_sin_poder_hasta(Some(19)).await;
    sembrar_como_antes(&prueba).await;
    prueba.seguir_sin_poder(None).await;
    let base = &prueba.base;
    assert_eq!(base.vendedores(A).await.unwrap().vendedores.len(), 2);
    assert_eq!(base.vendedores(B).await.unwrap().vendedores.len(), 0);
    listo(dar_codigo(base, PIDE_A, MARIA, &CODIGO).await);
    quitado(quitar(base, PIDE_A, MARIA).await);
    assert_eq!(base.sesion(&[1; 32]).await.unwrap(), None);
}

/// Las reglas de la base: solo un vendedor puede no tener PIN, y entonces lleva nombre; nadie con acceso lo
/// perdió por el plan; y un nombre va de 1 a 40, contados en letras y no en bytes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_lo_que_la_base_no_acepta_de_una_persona(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let cuarenta = "ñ".repeat(40);
    let largo = "a".repeat(41);
    for (rol, pin, nombre, activo, por_plan, regla) in [
        ("vendedor", "NULL", "'María'", true, false, None),
        ("vendedor", "'x'", "NULL", true, false, None),
        ("vendedor", "NULL", "'María'", false, true, None),
        (
            "vendedor",
            "'x'",
            &*format!("'{cuarenta}'"),
            true,
            false,
            None,
        ),
        ("dueno", "'x'", "NULL", false, false, None),
        (
            "vendedor",
            "NULL",
            "NULL",
            true,
            false,
            Some("usuarios_sin_pin"),
        ),
        (
            "dueno",
            "NULL",
            "'María'",
            true,
            false,
            Some("usuarios_sin_pin"),
        ),
        (
            "vendedor",
            "NULL",
            "'María'",
            true,
            true,
            Some("usuarios_por_plan"),
        ),
        (
            "vendedor",
            "'x'",
            "''",
            true,
            false,
            Some("usuarios_nombre_check"),
        ),
        (
            "vendedor",
            "'x'",
            &*format!("'{largo}'"),
            true,
            false,
            Some("usuarios_nombre_check"),
        ),
    ] {
        let orden = format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash, nombre, activo, por_plan)
             VALUES ('{A}', '900000009', '{rol}', {pin}, {nombre}, {activo}, {por_plan})"
        );
        let sale = prueba.intentar_sql(&orden).await.err();
        let sale = sale.map(|e| e.into_database_error().unwrap());
        let choco = sale.as_ref().and_then(|e| e.constraint());
        assert_eq!(choco, regla, "{orden}");
        prueba
            .sql("DELETE FROM usuarios WHERE celular = '900000009'")
            .await;
    }
}
