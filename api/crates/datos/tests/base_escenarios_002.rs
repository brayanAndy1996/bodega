//! Escenario de la spec 002 sobre la capa de datos: junta varios criterios, como en un día real.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{A as ROSA, B as OTRA, DISPOSITIVO, PIN_HASH, alta, celular, preparar};
use datos::{Base, Quien, ResultadoAlta, motivo};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// Agrega el ejemplo en su propia transacción.
async fn ejemplo(base: &Base, bodega: Uuid) -> Result<(), datos::Error> {
    let mut escritura = base.escribir(bodega).await?;
    escritura.poner_producto_de_ejemplo().await?;
    escritura.confirmar().await
}

async fn catalogo(base: &Base, bodega: Uuid) -> R<Vec<(String, bool, i64)>> {
    let productos = base.leer(bodega).await?.productos().await?;
    Ok(productos
        .into_iter()
        .map(|p| (p.nombre, p.por_kilo, p.precio))
        .collect())
}

/// CA-3, CA-4, CA-6, CA-9, CA-10 y CA-12: lo que falla a medias no deja rastro ni habla de nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn fallas_a_medias(_: PgPoolOptions, conexion: PgConnectOptions) -> R {
    let p = preparar(conexion);
    let (base, admin) = (&p.base, &p.admin);

    assert_eq!(
        alta(base, ROSA, " Bodega  de Rosa ", "+51 900 480 317", [1; 32]).await?,
        ResultadoAlta::Creada
    );

    // Falla en el último paso, al abrir la sesión: no quedan ni la bodega ni la cuenta.
    let repetida = alta(base, OTRA, "Bodega a medias", "987654321", [1; 32]).await;
    assert!(!matches!(repetida, Ok(ResultadoAlta::Creada)));
    let libre = celular("987654321");
    assert!(
        base.cuenta(&libre).await?.is_none(),
        "la cuenta quedó a medias"
    );
    let bodegas: i64 = sqlx::query_scalar("SELECT count(*) FROM bodegas")
        .fetch_one(admin)
        .await?;
    assert_eq!(bodegas, 1, "la bodega quedó a medias");
    assert_eq!(
        alta(base, OTRA, "Bodega a medias", "987654321", [2; 32]).await?,
        ResultadoAlta::Creada,
        "se puede repetir"
    );

    // El producto de ejemplo: nada si no se confirma, uno si llegan dos, ninguno si ya hay otros.
    let mut soltada = base.escribir(ROSA).await?;
    soltada.poner_producto_de_ejemplo().await?;
    drop(soltada);
    assert_eq!(catalogo(base, ROSA).await?, []);
    tokio::try_join!(
        ejemplo(base, ROSA),
        ejemplo(base, ROSA),
        ejemplo(base, ROSA)
    )?;
    let leche = ("Leche de ejemplo".to_owned(), false, 450);
    assert_eq!(catalogo(base, ROSA).await?, [leche]);
    sqlx::query(
        "INSERT INTO productos (bodega_id, nombre, se_vende_por, precio) VALUES
         ($1, 'Papa', 'kilo', 350), ($1, 'Arroz', 'unidad', 9999999)",
    )
    .bind(OTRA)
    .execute(admin)
    .await?;
    ejemplo(base, OTRA).await?;
    assert_eq!(
        catalogo(base, OTRA).await?,
        [
            ("Arroz".to_owned(), false, 9_999_999),
            ("Papa".to_owned(), true, 350)
        ]
    );

    // Una persona de una bodega no puede abrir sesión en otra.
    let numero = celular("900480317");
    let rosa = base.cuenta(&numero).await?.ok_or("Rosa no tiene cuenta")?;
    assert_eq!(
        (
            rosa.bodega,
            rosa.nombre_bodega.as_str(),
            rosa.pin_hash.as_str()
        ),
        (ROSA, "Bodega de Rosa", PIN_HASH)
    );
    let cruzada = Quien {
        bodega: OTRA,
        usuario: rosa.usuario,
        dispositivo: DISPOSITIVO,
    };
    assert!(!base.abrir_sesion(cruzada, PIN_HASH, &[3; 32]).await?);
    assert_eq!(base.sesion(&[3; 32]).await?, None);

    // Cerrar dos veces conserva el primer motivo y la primera hora, y solo toca esa sesión.
    let quien = Quien {
        bodega: ROSA,
        usuario: rosa.usuario,
        dispositivo: DISPOSITIVO,
    };
    assert!(base.abrir_sesion(quien, PIN_HASH, &[4; 32]).await?);
    base.cerrar_sesion(&[1; 32], "primero").await?;
    let fila = "SELECT s::text FROM sesiones s WHERE huella = $1";
    let cerrada: String = sqlx::query_scalar(fila)
        .bind(vec![1_u8; 32])
        .fetch_one(admin)
        .await?;
    assert!(cerrada.contains("primero"), "{cerrada}");
    base.cerrar_sesion(&[1; 32], "segundo").await?;
    let otra_vez: String = sqlx::query_scalar(fila)
        .bind(vec![1_u8; 32])
        .fetch_one(admin)
        .await?;
    assert_eq!(otra_vez, cerrada);
    assert_eq!(base.sesion(&[1; 32]).await?, None);
    assert_eq!(base.sesion(&[4; 32]).await?, Some(quien));

    // Lo que irá al registro no dice de quién se trata, venga en el detalle o en el mensaje.
    let fallas = [
        (
            "celular repetido",
            sqlx::query("INSERT INTO usuarios (bodega_id, celular, rol, pin_hash) VALUES ($1, $2, 'dueno', $3)")
                .bind(OTRA)
                .bind("900480317")
                .bind(PIN_HASH)
                .execute(admin)
                .await,
        ),
        (
            "fila que no cumple una regla",
            sqlx::query("INSERT INTO usuarios (bodega_id, celular, rol, pin_hash) VALUES ($1, $2, 'cajero', $3)")
                .bind(OTRA)
                .bind("900480317")
                .bind(PIN_HASH)
                .execute(admin)
                .await,
        ),
        (
            "texto que no es un identificador",
            sqlx::query("SELECT $1::text::uuid")
                .bind("900480317")
                .execute(admin)
                .await,
        ),
        (
            "texto que no es una fecha",
            sqlx::query("SELECT $1::text::timestamptz")
                .bind("PIN 480216 de Bodega de Rosa, 900480317")
                .execute(admin)
                .await,
        ),
    ];
    for (caso, resultado) in fallas {
        let error = resultado.err().ok_or("debía fallar")?;
        let texto = motivo(&error);
        assert!(!texto.trim().is_empty(), "{caso}: no dice qué falló");
        for dato in ["900480317", "480216", "Bodega de Rosa", "$argon2"] {
            assert!(!texto.contains(dato), "{caso}: {texto}");
        }
    }

    Ok(())
}
