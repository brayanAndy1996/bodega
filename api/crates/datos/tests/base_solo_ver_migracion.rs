//! Spec 022, CA-13: migrar una base de la 021 agrega dos columnas y no cambia ninguna otra, ninguna fila ni
//! ningún permiso. La que ya estaba vencida queda en «Solo ver» desde ese momento, sin perder lo que vendió.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{LUCIA, intentar_crear};
use comun::panel::poner_plan;
use comun::ventas::{DIA, DeVenta, MINUTO, YAPE, ahora, otro, vendida, venta};
use comun::{A, B, HUELLA_A, HUELLA_B, QUIEN_A, QUIEN_B, preparar};
use datos::{MIGRADOR, es_solo_ver};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const HORA: i64 = 60 * MINUTO;

/// De cada tabla, columna, regla y función, quién puede qué; y cómo es cada columna.
const COMO_ES: &str = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relowner::regrole,
                                         c.relacl, c.relrowsecurity, c.relforcerowsecurity)
      FROM pg_class c
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
    UNION ALL
    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, a.attacl,
                     format_type(a.atttypid, a.atttypmod), a.attnotnull, a.attgenerated,
                     pg_get_expr(d.adbin, d.adrelid))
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
    SELECT concat_ws(' ', 'funcion', proname, proowner::regrole, proacl, prosecdef, proconfig, prosrc)
      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
     ORDER BY 1";

/// Las dos primeras palabras de cada fila: qué es y cuál.
fn cuales<'a>(filas: impl Iterator<Item = &'a String>) -> Vec<String> {
    filas
        .map(|fila| fila.split(' ').take(3).collect::<Vec<_>>().join(" "))
        .collect()
}

#[sqlx::test(migrations = false)]
async fn ca_13_migrar_una_base_de_la_021_no_cambia_ninguna_otra_columna(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(18, &prueba.admin).await.unwrap();
    let hay = "SELECT count(*)::text FROM information_schema.columns
                WHERE table_schema = 'public' AND column_name IN ('suscripcion_en', 'solo_ver_desde')";
    assert_eq!(prueba.texto(hay).await, "0", "ya estaba la 022");
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
    }
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    // A pagó. B se quedó sin plan hace mucho, y hasta hoy seguía vendiendo.
    let hoy = prueba.hoy_en_lima().await;
    prueba.sql(&poner_plan("basico", Some(A))).await;
    prueba.prueba_hasta(B, hoy - 30).await;
    let filas = prueba.foto_del_panel().await;
    let era = prueba.textos(COMO_ES).await;

    let antes = prueba.ahora().await;
    // Hasta la 0019 y no más: lo que agregue otra spec se mira en la suya.
    MIGRADOR.run_to(19, &prueba.admin).await.unwrap();
    let despues = prueba.ahora().await;

    assert_eq!(prueba.texto(hay).await, "2");
    let mut ahora_hay = prueba.foto_del_panel().await;
    ahora_hay.retain(|fila| !fila.starts_with("solo ver "));
    assert_eq!(ahora_hay, filas);
    let es = prueba.textos(COMO_ES).await;
    let ya_no = cuales(era.iter().filter(|p| !es.contains(p)));
    let nuevo = cuales(es.iter().filter(|p| !era.contains(p)));
    let condicion = "condicion ventas ventas_marcas_check";
    let funcion = "funcion mover_suscripcion mb_migra";
    assert_eq!(ya_no, [condicion, funcion]);
    assert_eq!(
        nuevo,
        [
            "columna bodegas solo_ver_desde",
            "columna bodegas suscripcion_en",
            condicion,
            funcion,
        ]
    );
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");

    // Desde cuándo: A, tras su gracia, que la cuenta la base; B, desde que se instaló.
    let [desde_a, movido_a] = prueba.solo_ver_desde(A).await;
    // 16 días de prueba, 1 que agregó el pago sembrado y 5 de gracia.
    assert_eq!(desde_a, (hoy + 22) * DIA + 5 * HORA);
    let [desde_b, movido_b] = prueba.solo_ver_desde(B).await;
    assert_eq!(desde_b, movido_b);
    for movido in [movido_a, movido_b] {
        assert!((antes..=despues).contains(&movido), "{movido}");
    }

    // Las sesiones sirven. En A se vende y se anota; en B entra sin marca la de hace 20 días, que esperaba
    // en el celular, y ya no se anota nada.
    // Lo que sigue es el código de hoy: necesita también las que vinieron después.
    MIGRADOR.run(&prueba.admin).await.unwrap();
    let base = &prueba.base;
    assert_eq!(base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    assert_eq!(base.sesion(&HUELLA_B).await.unwrap(), Some(QUIEN_B));
    let llega = ahora();
    for quien in [QUIEN_A, QUIEN_B] {
        for (id, hora) in [(0xF1, llega - 20 * DIA), (0xF2, llega - 4 * MINUTO)] {
            let pedida = DeVenta {
                hora,
                reloj: llega,
                llega,
                ..venta(id, &[otro(150)], YAPE)
            };
            vendida(base, quien, &pedida).await;
        }
    }
    let marcadas = "SELECT count(*)::text FROM ventas WHERE 'en_solo_ver' = ANY (marcas)";
    assert_eq!(prueba.texto(marcadas).await, "0");
    intentar_crear(base, QUIEN_A, LUCIA_NUEVA).await.unwrap();
    let error = intentar_crear(base, QUIEN_B, LUCIA_NUEVA)
        .await
        .unwrap_err();
    assert!(es_solo_ver(&error), "{error:?}");
}

/// Alguien que no está entre los clientes del martes.
const LUCIA_NUEVA: comun::clientes::Escrito = comun::clientes::Escrito { id: 0xCF, ..LUCIA };
