//! Escenario de la spec 002 sobre la capa de datos: junta varios criterios, como en un día real.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::entrar;
use comun::{A as ROSA, B as OTRA, DISPOSITIVO, PIN_HASH, alta, celular, preparar};
use datos::{Base, DatosProducto, Guardado, Quien, ResultadoAlta, motivo};
use dominio::productos::{Codigo, NombreProducto, precio_de_venta};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// El dueño de una bodega recién registrada.
async fn dueno(base: &Base, numero: &str) -> R<Quien> {
    let cuenta = base.cuenta(&celular(numero)).await?.ok_or("sin cuenta")?;
    Ok(Quien {
        bodega: cuenta.bodega,
        usuario: cuenta.usuario,
        dispositivo: DISPOSITIVO,
    })
}

/// Guarda un producto nuevo en su propia transacción. Solo confirma si cambió algo.
async fn guardar(
    base: &Base,
    quien: Quien,
    id: Uuid,
    (codigo, nombre, por_kilo, precio): (&str, &str, bool, i64),
) -> Result<Guardado, datos::Error> {
    let mut escritura = base.escribir(quien.bodega).await?;
    let datos = DatosProducto {
        id,
        codigo: Some(&Codigo::leer(codigo).unwrap()),
        nombre: &NombreProducto::leer(nombre).unwrap(),
        por_kilo,
        precio: precio_de_venta(precio).unwrap(),
        edicion: None,
        stock: None,
        minimo: None,
        vence: None,
        costo: None,
        costo_visto: None,
    };
    let guardado = escritura.guardar_producto(quien, datos).await?;
    if matches!(guardado, Guardado::Creado(_) | Guardado::Editado(_)) {
        escritura.confirmar().await?;
    }
    Ok(guardado)
}

async fn catalogo(base: &Base, bodega: Uuid) -> R<Vec<(String, bool, i64)>> {
    let (productos, hay_mas) = base.leer(bodega).await?.productos_desde(0).await?;
    assert!(!hay_mas);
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

    // Un producto: nada si no se confirma, uno si el pedido llega tres veces, ninguno más si
    // la bodega ya lo tiene.
    let (rosa_dueno, otro_dueno) = (
        dueno(base, "900480317").await?,
        dueno(base, "987654321").await?,
    );
    let leche = ("7751271021975", "Leche inventada", false, 450);
    let id = Uuid::from_u128(0x1);
    let mut soltada = base.escribir(ROSA).await?;
    let datos = DatosProducto {
        id,
        codigo: Some(&Codigo::leer(leche.0).ok_or("código")?),
        nombre: &NombreProducto::leer(leche.1).ok_or("nombre")?,
        por_kilo: leche.2,
        precio: precio_de_venta(leche.3).ok_or("precio")?,
        edicion: None,
        stock: None,
        minimo: None,
        vence: None,
        costo: None,
        costo_visto: None,
    };
    let sin_confirmar = soltada.guardar_producto(rosa_dueno, datos).await?;
    assert!(matches!(sin_confirmar, Guardado::Creado(_)));
    drop(soltada);
    assert_eq!(catalogo(base, ROSA).await?, []);
    let tres = tokio::try_join!(
        guardar(base, rosa_dueno, id, leche),
        guardar(base, rosa_dueno, id, leche),
        guardar(base, rosa_dueno, id, leche)
    )?;
    let tres = [tres.0, tres.1, tres.2];
    let creados = tres
        .iter()
        .filter(|g| matches!(g, Guardado::Creado(_)))
        .count();
    let iguales = tres
        .iter()
        .filter(|g| matches!(g, Guardado::Igual(_)))
        .count();
    assert_eq!((creados, iguales), (1, 2), "{tres:?}");
    let en_rosa = ("Leche inventada".to_owned(), false, 450);
    assert_eq!(catalogo(base, ROSA).await?, [en_rosa]);
    sqlx::query(
        "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
         VALUES ($1, $2, 'Arroz', 'unidad', 9999999, '96385074', 2),
                ($1, $3, 'Papa', 'kilo', 350, '4006381333931', 1)",
    )
    .bind(OTRA)
    .bind(Uuid::from_u128(0x2))
    .bind(Uuid::from_u128(0x3))
    .execute(admin)
    .await?;
    let papa = ("4006381333931", "Papa", true, 350);
    let ya_estaba = guardar(base, otro_dueno, Uuid::from_u128(0x3), papa).await?;
    assert!(matches!(ya_estaba, Guardado::Igual(_)), "{ya_estaba:?}");
    assert_eq!(
        catalogo(base, OTRA).await?,
        [
            ("Papa".to_owned(), true, 350),
            ("Arroz".to_owned(), false, 9_999_999)
        ]
    );

    // Una persona de una bodega no puede abrir sesión en otra.
    let numero = celular("900480317");
    let rosa = base.cuenta(&numero).await?.ok_or("Rosa no tiene cuenta")?;
    assert_eq!(
        (
            rosa.bodega,
            rosa.nombre_bodega.as_str(),
            rosa.pin_hash.as_deref()
        ),
        (ROSA, "Bodega de Rosa", Some(PIN_HASH))
    );
    let cruzada = Quien {
        bodega: OTRA,
        usuario: rosa.usuario,
        dispositivo: DISPOSITIVO,
    };
    assert!(!entrar(base, cruzada, PIN_HASH, &[3; 32]).await?);
    assert_eq!(base.sesion(&[3; 32]).await?, None);

    // Cerrar dos veces conserva el primer motivo y la primera hora, y solo toca esa sesión.
    let quien = Quien {
        bodega: ROSA,
        usuario: rosa.usuario,
        dispositivo: DISPOSITIVO,
    };
    assert!(entrar(base, quien, PIN_HASH, &[4; 32]).await?);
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
