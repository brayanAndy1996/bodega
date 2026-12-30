//! Spec 023, CA-14, CA-20 y CA-21: migrar con la 0021 una base que ya compraba. Cada costo que nació de una
//! llegada queda unido a ella, los demás no, y no cambia nada más, la corra un superusuario o no. Después, lo
//! de antes se completa y se anula.
//!
//! Los datos se ponen a mano: así esta prueba no depende de qué escribe hoy el código en `costos`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::compras::{completar, compra_anulada};
use comun::panel::SIN_PODER;
use comun::productos::{LECHE, PAN};
use comun::stock::costo_de_ahora;
use comun::vendedores::MARIA;
use comun::{A, B, COMO_ES, Prueba, preparar};
use comun::{QUIEN_A, QUIEN_B};
use datos::{Completada, MIGRADOR, Quien};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Cada bodega, con los mismos productos, identificadores y versiones, y otros montos:
///
/// | versión | leche | pan |
/// | --- | --- | --- |
/// | 1 | creada con 5 y costo S/ 3.90 | |
/// | 2 | | creado |
/// | 3 | 71: llegan 10 por S/ 38.00 | |
/// | 4 | | 72: llegan 50 por S/ 10.00 |
/// | 5 | 73: llegan 10, la anotó un vendedor | |
/// | 6 | 74: llegan 10, sin monto | |
/// | 7 | se escribe S/ 4.10 | |
/// | 8 | 75: llegan 10 por S/ 42.00 | |
async fn sembrar_como_antes(prueba: &Prueba) {
    prueba.sembrar_con_maria().await;
    prueba
        .sembrar_persona(B, Uuid::from_u128(0xB2), "900000012", "vendedor")
        .await;
    for (
        Quien {
            bodega, usuario, ..
        },
        vendedor,
        mas,
    ) in [(QUIEN_A, MARIA, 0), (QUIEN_B, Uuid::from_u128(0xB2), 1)]
    {
        let [leche, pan] = [LECHE.id, PAN.id].map(Uuid::from_u128);
        let llega = |id: u128, producto: Uuid, version: i64, cuantos: i64, quien: Uuid| {
            format!(
                "INSERT INTO movimientos_stock (bodega_id, id, producto_id, tipo, por_kilo, cambio,
                                                version, usuario_id)
                 VALUES ('{bodega}', '{}', '{producto}', 'llegada', false, {cuantos}, {version},
                         '{quien}');",
                Uuid::from_u128(id)
            )
        };
        let costo = |producto: Uuid, version: i64, pagado: i64, cantidad: i64| {
            format!(
                "INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version,
                                     usuario_id)
                 VALUES ('{bodega}', '{producto}', {pagado} + {mas}, {cantidad}, false, {version},
                         '{usuario}');"
            )
        };
        let compra = |id: u128, pagado: Option<i64>| {
            let pagado = pagado.map_or("NULL".to_owned(), |p| (p + mas).to_string());
            let id = Uuid::from_u128(id);
            format!(
                "INSERT INTO compras (bodega_id, id, pagado) VALUES ('{bodega}', '{id}', {pagado});"
            )
        };
        let productos = format!(
            "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             VALUES ('{bodega}', '{leche}', '7751271021975', 'Leche inventada', 'unidad', 450, 1),
                    ('{bodega}', '{pan}', '2000100000014', 'Pan francés', 'unidad', 30, 2);
             INSERT INTO movimientos_stock (bodega_id, id, producto_id, tipo, motivo, por_kilo, cambio,
                                            version, usuario_id)
             VALUES ('{bodega}', '{leche}', '{leche}', 'correccion', 'al_crear', false, 5, 1, '{usuario}');"
        );
        let ordenes = [
            // Con la bodega fijada, por si quien puso la base no se salta la seguridad por fila.
            format!("SELECT set_config('app.bodega_id', '{bodega}', false);"),
            productos,
            costo(leche, 1, 390, 1),
            llega(0x71, leche, 3, 10, usuario),
            compra(0x71, Some(3800)),
            costo(leche, 3, 3800, 10),
            llega(0x72, pan, 4, 50, usuario),
            compra(0x72, Some(1000)),
            costo(pan, 4, 1000, 50),
            llega(0x73, leche, 5, 10, vendedor),
            llega(0x74, leche, 6, 10, usuario),
            compra(0x74, None),
            costo(leche, 7, 410, 1),
            llega(0x75, leche, 8, 10, usuario),
            compra(0x75, Some(4200)),
            costo(leche, 8, 4200, 10),
            format!("UPDATE bodegas SET version = 8 WHERE id = '{bodega}';"),
        ];
        prueba.sql(&ordenes.concat()).await;
    }
}

/// Lo que agrega la 0021, y nada más.
const LO_NUEVO: [&str; 28] = [
    "columna compras_anuladas bodega_id uuid obligatoria",
    "columna compras_anuladas en timestamp with time zone obligatoria now()",
    "columna compras_anuladas id uuid obligatoria",
    "columna compras_anuladas usuario_id uuid obligatoria",
    "columna compras_anuladas version bigint obligatoria",
    "columna costos llegada_id uuid",
    "condicion compras_anuladas compras_anuladas_bodega_id_fkey \
     FOREIGN KEY (bodega_id) REFERENCES bodegas(id) ON DELETE CASCADE",
    "condicion compras_anuladas compras_anuladas_bodega_id_id_fkey \
     FOREIGN KEY (bodega_id, id) REFERENCES movimientos_stock(bodega_id, id) ON DELETE CASCADE",
    "condicion compras_anuladas compras_anuladas_bodega_id_usuario_id_fkey \
     FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios(bodega_id, id)",
    "condicion compras_anuladas compras_anuladas_pkey PRIMARY KEY (bodega_id, id)",
    "condicion costos costos_llegada_fkey \
     FOREIGN KEY (bodega_id, llegada_id) REFERENCES movimientos_stock(bodega_id, id) ON DELETE CASCADE",
    "indice CREATE UNIQUE INDEX compras_anuladas_pkey ON public.compras_anuladas USING btree (bodega_id, id)",
    "permiso compras pagado mb_tienda UPDATE",
    "permiso compras proveedor mb_tienda UPDATE",
    "permiso compras_anuladas bodega_id mb_tienda INSERT",
    "permiso compras_anuladas bodega_id mb_tienda SELECT",
    "permiso compras_anuladas en mb_tienda SELECT",
    "permiso compras_anuladas id mb_tienda INSERT",
    "permiso compras_anuladas id mb_tienda SELECT",
    "permiso compras_anuladas usuario_id mb_tienda INSERT",
    "permiso compras_anuladas usuario_id mb_tienda SELECT",
    "permiso compras_anuladas version mb_tienda INSERT",
    "permiso compras_anuladas version mb_tienda SELECT",
    "permiso costos llegada_id mb_tienda INSERT",
    "permiso costos llegada_id mb_tienda SELECT",
    // De las tres reglas, qué dicen se mira en `base_compras.rs`, por lo que dejan hacer.
    "regla bodega_fijada compras_anuladas PERMISSIVE ALL",
    "regla se_completa compras RESTRICTIVE UPDATE",
    "regla valen costos RESTRICTIVE SELECT",
];

/// Una regla se nombra; lo demás, entero.
fn corta(fila: &str) -> String {
    let Some(regla) = fila.strip_prefix("regla (public,") else {
        return fila.to_owned();
    };
    let campos: Vec<&str> = regla.split(',').collect();
    let [tabla, nombre, clase, _, orden, ..] = campos[..] else {
        panic!("{fila}");
    };
    format!("regla {nombre} {tabla} {clase} {orden}")
}

/// `bodega|producto|versión|llegada`, con `-` si no es de ninguna.
const DE_QUE_LLEGADA: &str = "
    SELECT concat_ws('|', right(bodega_id::text, 1), right(producto_id::text, 2), version,
                     coalesce(right(llegada_id::text, 2), '-'))
      FROM costos ORDER BY bodega_id, version";

async fn no_cambia_nada(prueba: &Prueba, sin_poder: bool) {
    let hay = "SELECT concat(to_regclass('compras_anuladas'), '')";
    assert_eq!(prueba.texto(hay).await, "", "ya estaba la 0021");
    let filas = prueba.foto_entera().await;
    let era = prueba.textos(COMO_ES).await;

    if sin_poder {
        prueba.seguir_sin_poder(Some(21)).await;
    } else {
        MIGRADOR.run_to(21, &prueba.admin).await.unwrap();
    }

    // Lo único que dice algo nuevo es de qué llegada es cada costo.
    let mut quedo = prueba.foto_entera().await;
    quedo.retain(|fila| !fila.starts_with("de la llegada "));
    assert_eq!(quedo, filas);
    let unidos: Vec<String> = ["a", "b"]
        .iter()
        .flat_map(|bodega| {
            ["11|1|-", "11|3|71", "22|4|72", "11|7|-", "11|8|75"]
                .map(|costo| format!("{bodega}|{costo}"))
        })
        .collect();
    assert_eq!(prueba.textos(DE_QUE_LLEGADA).await, unidos);
    let es = prueba.textos(COMO_ES).await;
    let ya_no: Vec<_> = era.iter().filter(|fila| !es.contains(fila)).collect();
    // Tampoco la seguridad forzada, que la migración apaga un momento.
    assert_eq!(ya_no, Vec::<&String>::new());
    let mut nuevo: Vec<String> = es
        .iter()
        .filter(|fila| !era.contains(fila))
        .map(|fila| corta(fila))
        .collect();
    nuevo.retain(|fila| fila != "tabla compras_anuladas r t t");
    nuevo.sort();
    let mut lo_nuevo = LO_NUEVO.map(str::to_owned);
    lo_nuevo.sort();
    assert_eq!(nuevo, lo_nuevo);
    let forzadas = "SELECT string_agg(relname, ' ' ORDER BY relname) FROM pg_class
                     WHERE relrowsecurity AND relforcerowsecurity
                       AND relname IN ('compras', 'compras_anuladas', 'costos', 'movimientos_stock')";
    assert_eq!(
        prueba.texto(forzadas).await,
        "compras compras_anuladas costos movimientos_stock"
    );
    // Lo de antes sigue valiendo, y cada bodega ve lo suyo.
    assert_eq!(prueba.costos_que_valen(A).await.len(), 5);
    assert_eq!(
        costo_de_ahora(&prueba.base, B, LECHE.id).await,
        Some((4201, 10))
    );
}

#[sqlx::test(migrations = false)]
async fn ca_14_migrar_une_cada_costo_con_su_llegada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(20, &prueba.admin).await.unwrap();
    sembrar_como_antes(&prueba).await;
    no_cambia_nada(&prueba, false).await;
}

/// Si quien migra no es superusuario y no apaga la seguridad forzada, no ve ninguna fila y no une nada, sin
/// avisar: el costo de una compra vieja seguiría valiendo después de anularla.
#[sqlx::test(migrations = false)]
async fn ca_14_migrar_sin_superusuario_une_lo_mismo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.migrar_sin_poder_hasta(Some(20)).await;
    sembrar_como_antes(&prueba).await;
    let de_quien = "SELECT DISTINCT tableowner::text FROM pg_tables WHERE schemaname = 'public'";
    assert_eq!(prueba.textos(de_quien).await, [SIN_PODER]);
    no_cambia_nada(&prueba, true).await;
}

/// Sobre lo de antes, el dueño ya anula y completa: su costo deja de valer igual que el de una compra nueva.
#[sqlx::test(migrations = false)]
async fn ca_20_ca_21_lo_de_antes_se_anula_y_se_completa(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.migrar_sin_poder_hasta(Some(20)).await;
    sembrar_como_antes(&prueba).await;
    prueba.seguir_sin_poder(None).await;
    let base = &prueba.base;
    let cuesta = async || costo_de_ahora(base, A, LECHE.id).await;
    // Había 45: 5 al crearla y cuatro veces 10.
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x75).await;
    assert_eq!((producto.stock, resto), (35, true));
    assert_eq!(cuesta().await, Some((410, 1)));
    let sale = completar(base, QUIEN_A, 0x73, 4000, None).await;
    assert!(matches!(sale, Completada::Ahora(_)), "{sale:?}");
    let sale = completar(base, QUIEN_A, 0x74, 4100, None).await;
    assert!(matches!(sale, Completada::Ahora(_)), "{sale:?}");
    assert_eq!(cuesta().await, Some((410, 1)), "lo escrito es posterior");
    let (producto, _) = compra_anulada(base, QUIEN_A, 0x71).await;
    assert_eq!(producto.stock, 25);
    assert_eq!(prueba.costos_que_valen(A).await.len(), 5);
    let pan = compra_anulada(base, QUIEN_A, 0x72).await;
    assert_eq!((pan.0.stock, pan.1), (0, true));
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, None);
    assert_eq!(costo_de_ahora(base, B, PAN.id).await, Some((1001, 50)));

    // Borrar la bodega se lo lleva todo, también lo anulado.
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    assert_eq!(prueba.compras_anuladas().await, Vec::<String>::new());
    assert_eq!(prueba.costos_que_valen(B).await.len(), 5);
}
