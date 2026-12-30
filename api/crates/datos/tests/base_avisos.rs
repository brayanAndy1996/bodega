//! Spec 017: migrar una base de la 016 con filas (CA-6). Los dos datos nacen vacíos, ninguna
//! `version` cambia y `mb_plataforma` no gana permisos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::productos::{LECHE, PAN, bajar};
use comun::stock::{Llego, recibir};
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::MIGRADOR;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Las columnas que agrega la 0015, por tabla.
const NUEVAS: [(&str, &str); 3] = [
    ("productos", "minimo"),
    ("productos", "vence"),
    ("movimientos_stock", "vence"),
];

/// De cada tabla: permisos, también por columna, dueño y seguridad por fila; sus reglas; y las
/// funciones con quién las usa. Sin las columnas de la 0015, que se miran aparte, ni la de
/// la 0016, que mira `base_fotos.rs`.
const PERMISOS: &str = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relowner::regrole,
                                          c.relacl, c.relrowsecurity, c.relforcerowsecurity)
      FROM pg_class c
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
    UNION ALL
    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, a.attacl)
      FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND a.attnum > 0
       AND NOT a.attisdropped
       AND NOT (c.relname IN ('productos', 'movimientos_stock') AND a.attname IN ('minimo', 'vence'))
       AND NOT (c.relname = 'productos' AND a.attname = 'foto')
    UNION ALL SELECT 'regla ' || p::text FROM pg_policies p
    UNION ALL
    SELECT concat_ws(' ', 'funcion', proname, proowner::regrole, proacl, prosecdef, prosrc)
      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
     ORDER BY 1";

const VERSIONES: &str = "SELECT concat_ws(' ', 'bodega', id, version) FROM bodegas
    UNION ALL SELECT concat_ws(' ', 'producto', bodega_id, id, version, edicion) FROM productos
    UNION ALL SELECT concat_ws(' ', 'movimiento', bodega_id, id, version) FROM movimientos_stock
    ORDER BY 1";

async fn columnas_de_la_017(prueba: &Prueba) -> String {
    prueba
        .texto(
            "SELECT count(*)::text FROM information_schema.columns
              WHERE table_schema = 'public' AND column_name IN ('minimo', 'vence')
                AND table_name IN ('productos', 'movimientos_stock')",
        )
        .await
}

/// CA-6: las dos bodegas venían trabajando con la 016, con productos, ventas y llegadas.
#[sqlx::test(migrations = false)]
async fn ca_06_migrar_una_base_de_la_016_deja_los_dos_vacios(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(14, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
        for (id, pedido) in [(1, PAN), (2, LECHE)] {
            let llego = Llego {
                id,
                producto: pedido.id,
                por_kilo: false,
                cantidad: 10,
                precio: None,
                compra: Some((Some(1_000), None)),
            };
            recibir(&prueba.base, quien, llego).await;
        }
    }
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    // La foto, con las columnas prestadas y vacías: al final de cada fila, como las deja migrar.
    let foto = prueba.foto().await;
    prueba.quitar_las_columnas_de_la_017().await;
    assert_eq!(columnas_de_la_017(&prueba).await, "0", "ya estaba la 017");
    let versiones = prueba.textos(VERSIONES).await;
    let permisos = prueba.textos(PERMISOS).await;
    let filas = |tabla: &str| format!("SELECT count(*)::text FROM {tabla}");
    let productos = prueba.texto(&filas("productos")).await;
    let movimientos = prueba.texto(&filas("movimientos_stock")).await;
    assert_ne!(productos, "0");
    assert_ne!(movimientos, "0");

    // Hasta la 0016: la 0017 sí cambia permisos, y los mira `base_panel_migracion.rs`.
    MIGRADOR.run_to(16, &prueba.admin).await.unwrap();

    assert_eq!(columnas_de_la_017(&prueba).await, "3");
    assert_eq!(prueba.textos(VERSIONES).await, versiones);
    assert_eq!(prueba.foto().await, foto);
    assert_eq!(prueba.textos(PERMISOS).await, permisos);
    for (tabla, columna) in NUEVAS {
        let llenas = format!("SELECT count({columna})::text FROM {tabla}");
        assert_eq!(prueba.texto(&llenas).await, "0", "{tabla}.{columna}");
        for permiso in ["SELECT", "INSERT", "UPDATE", "REFERENCES"] {
            let puede = format!(
                "SELECT has_column_privilege('mb_plataforma', '{tabla}', '{columna}',
                                             '{permiso}')::text"
            );
            assert_eq!(
                prueba.texto(&puede).await,
                "false",
                "{tabla}.{columna} {permiso}"
            );
        }
    }
    // Lo que la tienda sí puede: poner y cambiar los dos del producto, y solo poner el del libro.
    let de_la_tienda = "SELECT concat_ws(' ',
        has_column_privilege('mb_tienda', 'productos', 'minimo', 'UPDATE'),
        has_column_privilege('mb_tienda', 'productos', 'vence', 'UPDATE'),
        has_column_privilege('mb_tienda', 'movimientos_stock', 'vence', 'INSERT'),
        has_column_privilege('mb_tienda', 'movimientos_stock', 'vence', 'UPDATE'))";
    assert_eq!(prueba.texto(de_la_tienda).await, "t t t f");

    for bodega in [A, B] {
        let (lista, _) = bajar(&prueba.base, bodega, 0).await;
        assert!(!lista.is_empty());
        for producto in lista {
            assert_eq!(
                (producto.minimo, producto.vence),
                (None, None),
                "{}",
                producto.nombre
            );
        }
    }
}
