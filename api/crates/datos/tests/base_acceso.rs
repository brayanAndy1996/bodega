//! Cuentas, sesiones y productos contra PostgreSQL (spec 002, CA-1 a CA-10 y CA-12).
//!
//! Lo que se siembra y lo que se comprueba va con `mb_migra`, que ve todo; lo que se
//! prueba va con los dos roles del servidor.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use datos::{Alta, Base, Huella, Producto, Quien, ResultadoAlta, motivo};
use dominio::acceso::{Celular, NombreBodega};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Row};
use tokio::task::JoinSet;
use uuid::Uuid;

const A: Uuid = Uuid::from_u128(0xA);
const B: Uuid = Uuid::from_u128(0xB);
const DUENO_A: Uuid = Uuid::from_u128(0xA1);
const DUENO_B: Uuid = Uuid::from_u128(0xB1);
const DISPOSITIVO: Uuid = Uuid::from_u128(0xD);
const CELULAR_A: &str = "900480317";
const CELULAR_B: &str = "900480318";
const HUELLA_A: Huella = [0xA; 32];
const HUELLA_B: Huella = [0xB; 32];
const PIN_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$inventado";

struct Prueba {
    base: Base,
    tienda: PgPool,
    plataforma: PgPool,
    admin: PgPool,
}

fn preparar(conexion: PgConnectOptions) -> Prueba {
    let grupo = |maximo, opciones| {
        PgPoolOptions::new()
            .max_connections(maximo)
            .connect_lazy_with(opciones)
    };
    let tienda = grupo(2, conexion.clone().username("mb_tienda"));
    let plataforma = grupo(8, conexion.clone().username("mb_plataforma"));
    Prueba {
        base: Base::desde_grupos(tienda.clone(), plataforma.clone()),
        tienda,
        plataforma,
        admin: grupo(1, conexion),
    }
}

impl Prueba {
    async fn sql(&self, orden: &str) {
        sqlx::raw_sql(AssertSqlSafe(orden.to_owned()))
            .execute(&self.admin)
            .await
            .unwrap();
    }

    async fn texto(&self, consulta: &str) -> String {
        sqlx::query(AssertSqlSafe(consulta.to_owned()))
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }

    /// Las bodegas A y B, cada una con su dueño y una sesión.
    async fn sembrar(&self) {
        for (bodega, nombre, dueno, celular, huella) in [
            (A, "Bodega inventada A", DUENO_A, CELULAR_A, HUELLA_A),
            (B, "Bodega inventada B", DUENO_B, CELULAR_B, HUELLA_B),
        ] {
            sqlx::query("INSERT INTO bodegas (id, nombre) VALUES ($1, $2)")
                .bind(bodega)
                .bind(nombre)
                .execute(&self.admin)
                .await
                .unwrap();
            sqlx::query(
                "INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash)
                 VALUES ($1, $2, $3, 'dueno', $4)",
            )
            .bind(bodega)
            .bind(dueno)
            .bind(celular)
            .bind(PIN_HASH)
            .execute(&self.admin)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(bodega)
            .bind(dueno)
            .bind(DISPOSITIVO)
            .bind(&huella[..])
            .execute(&self.admin)
            .await
            .unwrap();
        }
    }

    async fn sembrar_producto(&self, bodega: Uuid, id: u128, nombre: &str, vende: &str) {
        sqlx::query(
            "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio)
             VALUES ($1, $2, $3, $4, 380)",
        )
        .bind(bodega)
        .bind(Uuid::from_u128(id))
        .bind(nombre)
        .bind(vende)
        .execute(&self.admin)
        .await
        .unwrap();
    }

    /// Todo lo guardado, como texto.
    async fn foto(&self) -> Vec<String> {
        sqlx::query(
            "SELECT 'bodegas' || t::text FROM bodegas t
             UNION ALL SELECT 'usuarios' || t::text FROM usuarios t
             UNION ALL SELECT 'sesiones' || t::text FROM sesiones t
             UNION ALL SELECT 'productos' || t::text FROM productos t
             ORDER BY 1",
        )
        .fetch_all(&self.admin)
        .await
        .unwrap()
        .iter()
        .map(|fila| fila.get(0))
        .collect()
    }

    /// Versión física de la fila de una sesión: cambia con cualquier escritura.
    async fn escritura_de(&self, huella: &Huella) -> String {
        sqlx::query("SELECT xmin::text || ' ' || usada_en::text FROM sesiones WHERE huella = $1")
            .bind(&huella[..])
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }
}

async fn alta(
    base: &Base,
    bodega: Uuid,
    nombre: &str,
    celular: &str,
    huella: Huella,
) -> Result<ResultadoAlta, datos::Error> {
    base.dar_de_alta(Alta {
        bodega,
        nombre: &NombreBodega::leer(nombre).unwrap(),
        celular: &Celular::leer(celular).unwrap(),
        pin_hash: PIN_HASH,
        dispositivo: DISPOSITIVO,
        huella: &huella,
    })
    .await
}

/// Lo que se inserta con un rol del servidor sin pasar por el envoltorio.
async fn insertar_producto(tienda: &PgPool, fijada: Uuid, bodega: Uuid) -> Result<(), sqlx::Error> {
    let mut tx = tienda.begin().await?;
    sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
        .bind(fijada.to_string())
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO productos (bodega_id, nombre, se_vende_por, precio)
         VALUES ($1, 'Producto colado', 'unidad', 100)",
    )
    .bind(bodega)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

fn sin_permiso<T>(resultado: Result<T, sqlx::Error>) -> bool {
    matches!(resultado, Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501"))
}

// --- Registro ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_alta_guarda_bodega_dueno_y_sesion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let resultado = alta(&prueba.base, A, "Bodega inventada", CELULAR_A, HUELLA_A).await;
    assert_eq!(resultado.unwrap(), ResultadoAlta::Creada);

    let filas = sqlx::query(
        "SELECT concat_ws('|', b.nombre, b.plan, b.pago_hasta IS NULL, u.celular, u.rol,
                          u.activo, u.pin_hash, s.dispositivo, encode(s.huella, 'hex'),
                          s.cerrada_en IS NULL)
           FROM bodegas b
           JOIN usuarios u ON u.bodega_id = b.id
           JOIN sesiones s ON s.bodega_id = b.id AND s.usuario_id = u.id",
    )
    .fetch_all(&prueba.admin)
    .await
    .unwrap();
    let filas: Vec<String> = filas.iter().map(|f| f.get(0)).collect();
    assert_eq!(
        filas,
        [format!(
            "Bodega inventada|negocio|t|900480317|dueno|t|{PIN_HASH}|\
             00000000-0000-0000-0000-00000000000d|{}|t",
            "0a".repeat(32)
        )]
    );
}

/// La fecha de Lima cambia a las 05:00 UTC. Se evalúa el valor que pone la tabla con dos
/// horas fijas a cada lado del cambio, además en fin de año.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_prueba_termina_a_medianoche_de_lima(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let regla = prueba
        .texto(
            "SELECT pg_get_expr(d.adbin, d.adrelid)
               FROM pg_attrdef d
               JOIN pg_attribute a ON a.attrelid = d.adrelid AND a.attnum = d.adnum
              WHERE d.adrelid = 'bodegas'::regclass AND a.attname = 'prueba_hasta'",
        )
        .await;
    assert!(regla.contains("now()"), "{regla}");
    for (ahora, esperado) in [
        ("2026-12-31 04:59:59+00", "2027-01-15 05:00:00"),
        ("2026-12-31 05:00:00+00", "2027-01-16 05:00:00"),
    ] {
        let fija = regla.replace("now()", &format!("'{ahora}'::timestamptz"));
        let hasta = prueba
            .texto(&format!("SELECT (({fija}) AT TIME ZONE 'UTC')::text"))
            .await;
        assert_eq!(hasta, esperado, "registro a las {ahora}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_si_algo_ya_existe_no_se_guarda_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let antes = prueba.foto().await;
    let nueva = Uuid::from_u128(0xC);
    for (caso, bodega, celular) in [
        ("la misma bodega y el mismo celular", A, CELULAR_A),
        ("la misma bodega con otro celular", A, "900480319"),
        ("otra bodega con el mismo celular", nueva, CELULAR_A),
        ("la bodega de A con el celular de B", A, CELULAR_B),
    ] {
        let resultado = alta(&prueba.base, bodega, "Otra inventada", celular, [0xC; 32]).await;
        assert_eq!(resultado.unwrap(), ResultadoAlta::YaExiste, "{caso}");
        assert_eq!(prueba.foto().await, antes, "{caso}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_ca_04_ocho_altas_a_la_vez_crean_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    // Primero ocho bodegas con un mismo celular; luego una misma bodega, ocho veces.
    for (celular, misma_bodega) in [(CELULAR_A, false), (CELULAR_B, true)] {
        let mut altas = JoinSet::new();
        for n in 0..8_u8 {
            let base = prueba.base.clone();
            let bodega = if misma_bodega {
                B
            } else {
                Uuid::from_u128(0x100 + u128::from(n))
            };
            let huella = [n + if misma_bodega { 100 } else { 1 }; 32];
            altas.spawn(async move { alta(&base, bodega, "Bodega", celular, huella).await });
        }
        let resultados: Vec<_> = altas
            .join_all()
            .await
            .into_iter()
            .map(Result::unwrap)
            .collect();
        let creadas = resultados
            .iter()
            .filter(|r| **r == ResultadoAlta::Creada)
            .count();
        assert_eq!((creadas, resultados.len()), (1, 8), "misma: {misma_bodega}");
    }
    let cuentas = "SELECT concat_ws(' ', (SELECT count(*) FROM bodegas),
                                         (SELECT count(*) FROM usuarios),
                                         (SELECT count(*) FROM sesiones))";
    assert_eq!(prueba.texto(cuentas).await, "2 2 2");
}

// --- Ingreso y sesión ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_la_cuenta_activa_de_un_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let buscar = async |texto: &str| {
        let celular = Celular::leer(texto).unwrap();
        prueba.base.cuenta(&celular).await.unwrap()
    };

    let cuenta = buscar(CELULAR_B).await.unwrap();
    assert_eq!((cuenta.bodega, cuenta.usuario), (B, DUENO_B));
    assert_eq!(cuenta.nombre_bodega, "Bodega inventada B");
    assert_eq!(cuenta.pin_hash, PIN_HASH);
    assert!(buscar("900480319").await.is_none());

    // Al retirar a la persona ya no hay cuenta, y el celular queda libre.
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE celular = '900480318'")
        .await;
    assert!(buscar(CELULAR_B).await.is_none());
    let nueva = Uuid::from_u128(0xC);
    let resultado = alta(&prueba.base, nueva, "Bodega C", CELULAR_B, [0xC; 32]).await;
    assert_eq!(resultado.unwrap(), ResultadoAlta::Creada);
    assert_eq!(buscar(CELULAR_B).await.unwrap().bodega, nueva);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_abrir_otra_sesion_no_cierra_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let quien = Quien {
        bodega: A,
        usuario: DUENO_A,
    };
    let otra = [0xAA; 32];
    // El mismo celular físico, como cuando se perdió la respuesta.
    prueba
        .base
        .abrir_sesion(quien, DISPOSITIVO, &otra)
        .await
        .unwrap();
    for huella in [HUELLA_A, otra] {
        assert_eq!(prueba.base.sesion(&huella).await.unwrap(), Some(quien));
    }
    let de_b = prueba.base.sesion(&HUELLA_B).await.unwrap().unwrap();
    assert_eq!((de_b.bodega, de_b.usuario), (B, DUENO_B));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_noventa_dias_sin_uso_y_un_aviso_de_uso_al_dia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let quien = Quien {
        bodega: A,
        usuario: DUENO_A,
    };
    for (sin_uso, sirve, se_escribe) in [
        ("0 seconds", true, false),
        ("23 hours", true, false),
        ("25 hours", true, true),
        ("89 days", true, true),
        ("90 days", false, false),
        ("400 days", false, false),
    ] {
        prueba
            .sql(&format!(
                "UPDATE sesiones SET creada_en = now() - interval '500 days',
                                     usada_en = now() - interval '{sin_uso}'"
            ))
            .await;
        let antes = prueba.escritura_de(&HUELLA_A).await;
        let de_b = prueba.escritura_de(&HUELLA_B).await;

        let hallada = prueba.base.sesion(&HUELLA_A).await.unwrap();
        assert_eq!(hallada, sirve.then_some(quien), "{sin_uso}");

        let despues = prueba.escritura_de(&HUELLA_A).await;
        assert_eq!(antes != despues, se_escribe, "{sin_uso}");
        assert_eq!(prueba.escritura_de(&HUELLA_B).await, de_b, "{sin_uso}");
        if se_escribe {
            let al_dia = "SELECT (now() - usada_en < interval '1 minute')::text
                            FROM sesiones WHERE bodega_id = '00000000-0000-0000-0000-00000000000a'";
            assert_eq!(prueba.texto(al_dia).await, "true", "{sin_uso}");
        }
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_cerrada_desconocida_o_de_alguien_inactivo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    assert_eq!(prueba.base.sesion(&[0xEE; 32]).await.unwrap(), None);

    prueba.base.cerrar_sesion(&HUELLA_A, "salir").await.unwrap();
    assert_eq!(prueba.base.sesion(&HUELLA_A).await.unwrap(), None);
    let cierre = "SELECT concat_ws('|', motivo_cierre, now() - cerrada_en < interval '1 minute')
                    FROM sesiones WHERE bodega_id = '00000000-0000-0000-0000-00000000000a'";
    assert_eq!(prueba.texto(cierre).await, "salir|t");

    // La de B sigue abierta, y cerrar otra vez la de A no cambia nada.
    assert!(prueba.base.sesion(&HUELLA_B).await.unwrap().is_some());
    let antes = prueba.foto().await;
    prueba.base.cerrar_sesion(&HUELLA_A, "otro").await.unwrap();
    assert_eq!(prueba.foto().await, antes);

    prueba
        .sql("UPDATE usuarios SET activo = false WHERE celular = '900480318'")
        .await;
    assert_eq!(prueba.base.sesion(&HUELLA_B).await.unwrap(), None);
}

// --- Aislamiento ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_mb_tienda_no_lee_ni_agrega_productos_de_otra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_producto(A, 1, "Arroz inventado", "kilo")
        .await;
    prueba
        .sembrar_producto(B, 2, "Yuca inventada", "kilo")
        .await;

    let mut tx = prueba.tienda.begin().await.unwrap();
    let nombres = "SELECT coalesce(string_agg(nombre, ','), 'nada') FROM productos";
    let sin_fijar: String = sqlx::query(nombres)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
        .get(0);
    assert_eq!(sin_fijar, "nada");
    sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
        .bind(A.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let con_a: String = sqlx::query(nombres)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
        .get(0);
    assert_eq!(con_a, "Arroz inventado");
    drop(tx);

    insertar_producto(&prueba.tienda, A, A).await.unwrap();
    assert!(sin_permiso(insertar_producto(&prueba.tienda, A, B).await));
    let de_b = "SELECT string_agg(nombre, ',') FROM productos
                 WHERE bodega_id = '00000000-0000-0000-0000-00000000000b'";
    assert_eq!(prueba.texto(de_b).await, "Yuca inventada");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cada_rol_solo_toca_sus_tablas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (grupo, consulta) in [
        (&prueba.tienda, "SELECT 1 FROM usuarios"),
        (&prueba.tienda, "SELECT 1 FROM sesiones"),
        (&prueba.plataforma, "SELECT 1 FROM productos"),
        (
            &prueba.plataforma,
            "INSERT INTO productos (bodega_id, nombre, se_vende_por, precio)
             VALUES ('00000000-0000-0000-0000-00000000000a', 'Colado', 'unidad', 100)",
        ),
    ] {
        let resultado = sqlx::query(consulta).fetch_all(grupo).await;
        assert!(sin_permiso(resultado), "{consulta}");
    }
    // Control: `mb_plataforma` sí ve las cuentas.
    let cuentas = sqlx::query("SELECT 1 FROM usuarios")
        .fetch_all(&prueba.plataforma)
        .await
        .unwrap();
    assert_eq!(cuentas.len(), 2);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_los_productos_de_una_bodega_van_por_nombre(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (bodega, id, nombre, vende) in [
        (A, 3, "Pan inventado", "unidad"),
        (A, 1, "Arroz inventado", "kilo"),
        (A, 2, "Leche inventada", "unidad"),
        (B, 4, "Yuca inventada", "kilo"),
    ] {
        prueba.sembrar_producto(bodega, id, nombre, vende).await;
    }
    let producto = |id, nombre: &str, por_kilo| Producto {
        id: Uuid::from_u128(id),
        nombre: nombre.to_owned(),
        por_kilo,
        precio: 380,
    };
    let mut lectura = prueba.base.leer(A).await.unwrap();
    assert_eq!(
        lectura.productos().await.unwrap(),
        [
            producto(1, "Arroz inventado", true),
            producto(2, "Leche inventada", false),
            producto(3, "Pan inventado", false),
        ]
    );
}

// --- Fallas ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_motivo_no_trae_el_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    // Con `mb_migra`: a los otros roles la seguridad por fila les quita parte del detalle.
    for (consulta, codigo) in [
        (
            // Un celular repetido: PostgreSQL lo pone en el detalle.
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('00000000-0000-0000-0000-00000000000b', '900480317', 'dueno', 'x')",
            "23505",
        ),
        (
            // Una fila que no cumple: el detalle la trae entera.
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('00000000-0000-0000-0000-00000000000b', '9004803170', 'dueno', 'x')",
            "23514",
        ),
        (
            // Un dato mal formado: va en el mensaje, no en el detalle.
            "SELECT '900480317'::uuid",
            "22P02",
        ),
    ] {
        let error = sqlx::query(consulta)
            .fetch_all(&prueba.admin)
            .await
            .err()
            .unwrap();
        // Si el error no trajera el celular, esta prueba no probaría nada.
        assert!(format!("{error} {error:?}").contains("900480317"));

        let texto = motivo(&error);
        assert!(!texto.contains("900480317"), "{texto}");
        assert!(texto.contains(codigo), "falta {codigo}: {texto}");
    }
    assert!(!motivo(&datos::Error::PoolTimedOut).trim().is_empty());
}

// --- Producto de ejemplo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_producto_de_ejemplo_se_pone_una_vez(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_producto(B, 2, "Yuca inventada", "kilo")
        .await;
    for bodega in [A, A, B] {
        let mut escritura = prueba.base.escribir(bodega).await.unwrap();
        escritura.poner_producto_de_ejemplo().await.unwrap();
        escritura.confirmar().await.unwrap();
    }
    let productos = "SELECT string_agg(concat_ws('|', right(bodega_id::text, 1), nombre,
                                                 se_vende_por, precio), ';' ORDER BY bodega_id)
                       FROM productos";
    assert_eq!(
        prueba.texto(productos).await,
        "a|Leche de ejemplo|unidad|450;b|Yuca inventada|kilo|380"
    );
}
