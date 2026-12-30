//! Spec 021, CA-16: migrar una base de la 020 no cambia ninguna fila, los únicos permisos que cambian son
//! los de los códigos y los de liberar, y con miles de sesiones usar un código y entrar cerrando los demás
//! siguen siendo rápidos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use comun::codigos::{
    CODIGO, VENDEDOR, cerrando, crear_codigo, cuando_se_creo, en, liberar, restablecer,
};
use comun::panel::poner_plan;
use comun::{A, B, HUELLA_A, HUELLA_B, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{Apertura, CodigoCreado, MIGRADOR};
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

/// Las dos bodegas venían trabajando con la 020; B pagó y A no.
#[sqlx::test(migrations = false)]
async fn ca_16_migrar_una_base_de_la_020_no_cambia_ninguna_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(17, &prueba.admin).await.unwrap();
    let hay = "SELECT count(*)::text FROM pg_class WHERE relname = 'codigos_de_pin'";
    assert_eq!(prueba.texto(hay).await, "0", "ya estaba la 021");
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900000002", "vendedor")
        .await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
    }
    prueba
        .sql(&format!(
            "{};
             UPDATE usuarios SET activo = false WHERE rol = 'vendedor';
             INSERT INTO intentos_ingreso (clave, fallos) VALUES (sha256('x'), ARRAY[now()])",
            poner_plan("basico", Some(B))
        ))
        .await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    let filas = prueba.foto_del_panel().await;
    let permisos = prueba.textos(PERMISOS).await;

    // Hasta la 0018 y no más: lo que agregue otra spec se mira en la suya.
    MIGRADOR.run_to(18, &prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(hay).await, "1");
    assert_eq!(prueba.foto_del_panel().await, filas);
    assert_eq!(prueba.codigos_guardados().await, Vec::<String>::new());
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");
    // De lo de antes, solo que `mb_plataforma` puede desactivar a una persona. La tabla nueva se mira en
    // `adversarial_permisos.rs`.
    let despues = prueba.textos(PERMISOS).await;
    let ya_no: Vec<_> = permisos.iter().filter(|p| !despues.contains(p)).collect();
    assert_eq!(ya_no, ["columna usuarios activo"]);
    let ahora: Vec<_> = despues
        .iter()
        .filter(|p| !permisos.contains(p))
        .filter(|p| p.starts_with("funcion ") || !p.contains("codigos_de_pin"))
        .collect();
    assert_eq!(
        ahora,
        ["columna usuarios activo {mb_plataforma=w/mb_migra}"]
    );

    // Las sesiones sirven, y sobre lo de antes se puede todo: un código para B, y liberar A.
    // Lo que sigue es el código de hoy: necesita también las que vinieron después.
    MIGRADOR.run(&prueba.admin).await.unwrap();
    let base = &prueba.base;
    assert_eq!(base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    assert_eq!(base.sesion(&HUELLA_B).await.unwrap(), Some(QUIEN_B));
    let creado = crear_codigo(base, B, CODIGO).await;
    assert!(
        matches!(creado, CodigoCreado::Guardado { .. }),
        "{creado:?}"
    );
    let con = restablecer(QUIEN_B, &CODIGO, PIN_NUEVO, &[6; 32]);
    let usado = base.crear_pin_con_codigo(con).await.unwrap();
    assert!(cuando_se_creo(usado).is_some());
    assert!(base.sesion(&HUELLA_B).await.unwrap().is_none());
    assert_eq!(liberar(base, B).await, "activada");
    assert_eq!(liberar(base, A).await, "lista");
    assert!(base.sesion(&HUELLA_A).await.unwrap().is_none());
}

/// Un año de 30 ingresos al día en la bodega: de cada 11 sesiones, 5 siguen sin cerrarse en los cinco
/// celulares de siempre y 6 son de celulares que ya salieron. Además, 40 que se abandonaron abiertos.
async fn once_mil(prueba: &Prueba) {
    prueba
        .sql(&format!(
            "DELETE FROM sesiones WHERE bodega_id = '{A}';
             UPDATE usuarios SET pin_hash = '{PIN_HASH}' WHERE bodega_id = '{A}';
             INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en, usada_en,
                                   cerrada_en, motivo_cierre)
             SELECT '{A}', '{}',
                    CASE WHEN n % 11 < 5
                         THEN ('00000000-0000-0000-0000-0000000000d' || n % 11 + 1)::uuid
                         ELSE gen_random_uuid() END,
                    sha256(n::text::bytea), hora, hora,
                    CASE WHEN n % 11 >= 5 AND n > 80 THEN hora END,
                    CASE WHEN n % 11 >= 5 AND n > 80 THEN 'salir' END
               FROM generate_series(1, 11000) n,
                    LATERAL (SELECT now() - (11001 - n) * interval '48 minutes' AS hora) h;
             ANALYZE sesiones",
            QUIEN_A.usuario
        ))
        .await;
}

/// Lo que se mide es la operación, no un tropiezo de la máquina, que corre otras pruebas a la vez: vale la
/// mejor de hasta diez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_16_con_once_mil_sesiones_toma_medio_segundo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = &prueba.base;
    let [mut con_codigo, mut cerrando_los_demas] = [Duration::MAX; 2];
    let medio_segundo = Duration::from_millis(500);
    for _ in 0..10 {
        once_mil(&prueba).await;
        prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
        let con = restablecer(en(QUIEN_A, 9), &CODIGO, PIN_NUEVO, &[9; 32]);
        let inicio = Instant::now();
        let usado = base.crear_pin_con_codigo(con).await.unwrap();
        con_codigo = con_codigo.min(inicio.elapsed());
        assert!(cuando_se_creo(usado).is_some());
        let vivas = format!("bodega_id = '{A}' AND (cerrada_en IS NULL OR conocido)");
        assert_eq!(prueba.sesiones(&vivas).await, ["09"]);

        once_mil(&prueba).await;
        let huella = [9; 32];
        let inicio = Instant::now();
        let abierta = base.abrir_sesion(cerrando(en(QUIEN_A, 9), &huella)).await;
        cerrando_los_demas = cerrando_los_demas.min(inicio.elapsed());
        // Los abandonados se cierran, pero hace más de 90 días que no se usan: no se cuentan.
        assert_eq!(abierta.unwrap(), Apertura::Abierta { cerrados: 5 });
        assert_eq!(prueba.celulares_sin_cerrar().await, ["d9"]);
        if con_codigo.max(cerrando_los_demas) <= medio_segundo {
            break;
        }
    }
    for (que, tardo) in [
        ("usar un código", con_codigo),
        ("entrar cerrando los demás", cerrando_los_demas),
    ] {
        assert!(tardo <= medio_segundo, "{que}: {tardo:?}");
    }
}
