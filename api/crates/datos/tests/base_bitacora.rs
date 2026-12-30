//! Registro de acciones contra PostgreSQL (spec 003, CA-14 y CA-15).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::celulares::entrar;
use comun::{
    A, B, CELULAR_A, CELULAR_B, DESDE_OTRO, DISPOSITIVO, DUENO_A, DUENO_B, HUELLA_A, HUELLA_B,
    OTRO_DISPOSITIVO, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, alta, celular, preparar, sin_permiso,
};
use datos::{
    Accion, DatosProducto, Detalle, Escritura, Guardado, NuevoPin, Quien, ResultadoAlta, Tope,
};
use dominio::productos::{NombreProducto, precio_de_venta};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Row};
use tokio::task::JoinSet;
use uuid::Uuid;

const NUEVA: Uuid = Uuid::from_u128(0xC);
const CELULAR_NUEVO: &str = "900480319";
const HUELLA_NUEVA: [u8; 32] = [0xC; 32];

const CAMBIO: NuevoPin<'static> = NuevoPin {
    quien: QUIEN_A,
    sesion: &HUELLA_A,
    anterior: PIN_HASH,
    nuevo: PIN_NUEVO,
};

impl Prueba {
    /// Una fila de hace `hace`, puesta con `mb_migra`. Su `antes` sirve para reconocerla.
    async fn sembrar_accion(&self, bodega: Uuid, usuario: Uuid, hace: &str, antes: i64) {
        sqlx::query(
            "INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion, antes, en)
             VALUES ($1, $2, $3, 'ingreso', $4, now() - $5::text::interval)",
        )
        .bind(bodega)
        .bind(usuario)
        .bind(DISPOSITIVO)
        .bind(antes)
        .bind(hace)
        .execute(&self.admin)
        .await
        .unwrap();
    }

    /// Desde ahora, nada se puede anotar.
    async fn llenar_bitacora(&self) {
        self.sql("ALTER TABLE bitacora ADD CONSTRAINT llena CHECK (false) NOT VALID")
            .await;
    }
}

/// Un cambio de tienda, para que la transacción haga algo más que anotar. Deja su propia fila:
/// `producto_creado`.
async fn poner_producto(escritura: &mut Escritura) {
    let datos = DatosProducto {
        id: Uuid::from_u128(0x99),
        codigo: None,
        nombre: &NombreProducto::leer("Leche inventada").unwrap(),
        por_kilo: false,
        precio: precio_de_venta(450).unwrap(),
        edicion: None,
        stock: None,
        minimo: None,
        vence: None,
        costo: None,
        costo_visto: None,
    };
    let guardado = escritura.guardar_producto(QUIEN_A, datos).await.unwrap();
    assert!(matches!(guardado, Guardado::Creado(_)), "{guardado:?}");
}

/// Corre una orden con un rol del servidor y una bodega fijada, y la deshace.
async fn probar(
    grupo: &PgPool,
    fijada: Option<Uuid>,
    orden: &str,
) -> Result<Vec<String>, sqlx::Error> {
    let mut tx = grupo.begin().await?;
    if let Some(bodega) = fijada {
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(bodega.to_string())
            .execute(&mut *tx)
            .await?;
    }
    let filas = sqlx::query(AssertSqlSafe(orden.to_owned()))
        .fetch_all(&mut *tx)
        .await?;
    tx.rollback().await?;
    Ok(filas.iter().map(|fila| fila.get(0)).collect())
}

// --- Una fila por acción ---

#[test]
fn ca_14_cada_accion_tiene_su_nombre() {
    for (accion, nombre) in [
        (Accion::BodegaRegistrada, "bodega_registrada"),
        (Accion::Ingreso, "ingreso"),
        (Accion::IngresoBloqueado, "ingreso_bloqueado"),
        (Accion::PinCambiado, "pin_cambiado"),
        (Accion::Salida, "salida"),
        (Accion::ProductoCreado, "producto_creado"),
        (Accion::PrecioCambiado, "precio_cambiado"),
        (Accion::CodigoCambiado, "codigo_cambiado"),
        (Accion::CelularCerrado, "celular_cerrado"),
        (Accion::NombreCambiado, "nombre_cambiado"),
        (Accion::FormaDeVentaCambiada, "forma_de_venta_cambiada"),
        (Accion::MercaderiaRecibida, "mercaderia_recibida"),
        (Accion::StockCorregido, "stock_corregido"),
        (Accion::CostoCambiado, "costo_cambiado"),
        (Accion::ClienteCreado, "cliente_creado"),
        (Accion::ClienteCorregido, "cliente_corregido"),
        (Accion::CompraCompletada, "compra_completada"),
        (Accion::CompraAnulada, "compra_anulada"),
    ] {
        assert_eq!(accion.nombre(), nombre);
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_alta_deja_una_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    // Ocho veces el mismo registro: solo uno crea, y solo ese se anota.
    let mut altas = JoinSet::new();
    for n in 1..=8_u8 {
        let base = prueba.base.clone();
        altas.spawn(async move { alta(&base, A, "Bodega inventada", CELULAR_A, [n; 32]).await });
    }
    let creadas = altas
        .join_all()
        .await
        .into_iter()
        .filter(|r| matches!(r, Ok(ResultadoAlta::Creada)))
        .count();
    assert_eq!(creadas, 1);
    let filas = prueba
        .textos(
            "SELECT concat_ws('|', b.accion, b.bodega_id = u.bodega_id, b.dispositivo,
                              num_nonnulls(b.objeto, b.antes, b.despues),
                              now() - b.en < interval '1 minute')
               FROM bitacora b LEFT JOIN usuarios u ON u.id = b.usuario_id",
        )
        .await;
    assert_eq!(
        filas,
        ["bodega_registrada|t|00000000-0000-0000-0000-00000000000d|0|t"]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_ingreso_deja_una_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let desde_otro = Quien {
        dispositivo: OTRO_DISPOSITIVO,
        ..QUIEN_A
    };
    let abierta = entrar(&prueba.base, desde_otro, PIN_HASH, &HUELLA_NUEVA);
    assert!(abierta.await.unwrap());
    assert_eq!(prueba.bitacora().await, ["a|a1|e|ingreso|-|-|-"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_cambio_de_pin_deja_una_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    // Cerrar las otras sesiones no se anota aparte.
    for n in [0xA2, 0xA3] {
        prueba
            .sembrar_sesion(A, DUENO_A, OTRO_DISPOSITIVO, &[n; 32])
            .await;
    }
    assert!(prueba.base.cambiar_pin(CAMBIO).await.unwrap());
    assert_eq!(prueba.bitacora().await, ["a|a1|d|pin_cambiado|-|-|-"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_salir_deja_una_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let mut salidas = JoinSet::new();
    for _ in 0..8 {
        let base = prueba.base.clone();
        salidas.spawn(async move { base.cerrar_sesion(&HUELLA_A, "salir").await });
    }
    for salida in salidas.join_all().await {
        salida.unwrap();
    }
    // Ni cerrarla otra vez ni un token inventado agregan otra.
    for huella in [HUELLA_A, [0xEE; 32]] {
        prueba.base.cerrar_sesion(&huella, "salir").await.unwrap();
    }
    assert_eq!(prueba.bitacora().await, ["a|a1|d|salida|-|-|-"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_bloqueo_se_anota_en_la_cuenta_del_numero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_persona(A, Uuid::from_u128(0xA2), CELULAR_NUEVO, "vendedor")
        .await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE celular = '900480319'")
        .await;
    for (numero, desde) in [
        (CELULAR_A, Some(OTRO_DISPOSITIVO)),
        (CELULAR_B, None),
        // Alguien retirado y un número sin cuenta: no hay a quién anotarlo.
        (CELULAR_NUEVO, None),
        ("900480320", Some(DISPOSITIVO)),
    ] {
        let numero = celular(numero);
        prueba.base.anotar_bloqueo(&numero, desde).await.unwrap();
    }
    assert_eq!(
        prueba.bitacora().await,
        [
            "a|a1|e|ingreso_bloqueado|-|-|-",
            "b|b1|-|ingreso_bloqueado|-|-|-"
        ]
    );
}

// --- La acción y su fila, o ninguna ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_sin_su_fila_no_hay_alta_ni_salida(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.llenar_bitacora().await;
    let antes = prueba.foto().await;
    let creada = alta(&prueba.base, NUEVA, "Bodega C", CELULAR_NUEVO, HUELLA_NUEVA);
    assert!(creada.await.is_err(), "el alta no avisó");
    assert_eq!(prueba.foto().await, antes);
    let salida = prueba.base.cerrar_sesion(&HUELLA_A, "salir").await;
    assert!(salida.is_err(), "la salida no avisó");
    assert_eq!(prueba.foto().await, antes);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_sin_su_fila_no_hay_ingreso_ni_cambio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_sesion(A, DUENO_A, OTRO_DISPOSITIVO, &[0xA2; 32])
        .await;
    prueba.llenar_bitacora().await;
    let antes = prueba.foto().await;
    let ingreso = entrar(&prueba.base, QUIEN_A, PIN_HASH, &HUELLA_NUEVA);
    assert!(ingreso.await.is_err(), "el ingreso no avisó");
    assert_eq!(prueba.foto().await, antes);
    let cambio = prueba.base.cambiar_pin(CAMBIO).await;
    assert!(cambio.is_err(), "el cambio no avisó");
    assert_eq!(prueba.foto().await, antes);
}

/// Spec 013, CA-7: cerrar un celular y su fila, o ninguna de las dos cosas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_sin_su_fila_no_se_cierra_un_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let otro = prueba.abrir_a_mano(DESDE_OTRO, 0xA2, None, 0, 0).await;
    prueba.llenar_bitacora().await;
    let antes = prueba.foto().await;
    let cierre = prueba.base.cerrar_celular(QUIEN_A, &HUELLA_A, otro).await;
    assert!(cierre.is_err(), "el cierre no avisó");
    assert_eq!(prueba.foto().await, antes);
}

// --- Escritura::anotar ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_anotar_guarda_objeto_antes_y_despues(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let detalles = [
        Detalle {
            objeto: Some(Uuid::from_u128(0x77)),
            antes: Some(380),
            despues: Some(450),
        },
        // Lo que está vacío no es cero, y un stock puede quedar en negativo.
        Detalle {
            objeto: None,
            antes: Some(0),
            despues: Some(-3),
        },
        Detalle {
            objeto: Some(Uuid::from_u128(0x78)),
            antes: None,
            despues: Some(i64::MAX),
        },
        Detalle::default(),
    ];
    // Lo que no se confirma no queda; lo que sí, queda junto con el producto.
    for confirma in [false, true] {
        let mut escritura = prueba.base.escribir(A).await.unwrap();
        poner_producto(&mut escritura).await;
        for detalle in detalles {
            let anotada = escritura.anotar(QUIEN_A, Accion::Salida, detalle).await;
            anotada.unwrap();
        }
        if confirma {
            escritura.confirmar().await.unwrap();
        } else {
            drop(escritura);
            assert_eq!(prueba.bitacora().await, Vec::<String>::new());
        }
    }
    assert_eq!(
        prueba.bitacora().await,
        [
            "a|a1|d|producto_creado|99|-|450",
            "a|a1|d|salida|-|-|-",
            "a|a1|d|salida|-|0|-3",
            "a|a1|d|salida|77|380|450",
            "a|a1|d|salida|78|-|9223372036854775807",
        ]
    );
    let productos = "SELECT count(*)::text FROM productos";
    assert_eq!(prueba.texto(productos).await, "1");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_anotar_rechaza_otra_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let quien = |bodega, usuario| Quien {
        bodega,
        usuario,
        dispositivo: DISPOSITIVO,
    };
    for (caso, quien) in [
        ("alguien de B", quien(B, DUENO_B)),
        ("el dueño de A, como si fuera de B", quien(B, DUENO_A)),
        ("el dueño de B, como si fuera de A", quien(A, DUENO_B)),
    ] {
        let mut escritura = prueba.base.escribir(A).await.unwrap();
        poner_producto(&mut escritura).await;
        let anotada = escritura
            .anotar(quien, Accion::PinCambiado, Detalle::default())
            .await;
        assert!(anotada.is_err(), "{caso}");
        drop(escritura);
        assert_eq!(prueba.bitacora().await, Vec::<String>::new(), "{caso}");
        let productos = "SELECT count(*)::text FROM productos";
        assert_eq!(prueba.texto(productos).await, "0", "{caso}");
    }
    // Y la de A sí se acepta: el rechazo no es por otra cosa.
    let mut escritura = prueba.base.escribir(A).await.unwrap();
    let anotada = escritura
        .anotar(QUIEN_A, Accion::PinCambiado, Detalle::default())
        .await;
    anotada.unwrap();
    escritura.confirmar().await.unwrap();
    assert_eq!(prueba.bitacora().await, ["a|a1|d|pin_cambiado|-|-|-"]);
}

// --- Quién la lee y quién la cambia ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_ningun_rol_la_cambia_ni_le_pone_la_hora(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_accion(A, DUENO_A, "1 hour", 1).await;
    prueba.sembrar_accion(A, DUENO_A, "3 years", 2).await;
    let antes = prueba.foto().await;

    let agregar = |columna: &str, valor: &str| {
        format!(
            "INSERT INTO bitacora (bodega_id, usuario_id, accion{columna})
             VALUES ('{A}', '{DUENO_A}', 'ingreso'{valor})"
        )
    };
    let mut ordenes: Vec<String> = [
        "UPDATE bitacora SET accion = 'salida'",
        "UPDATE bitacora SET en = now()",
        "UPDATE bitacora SET usuario_id = usuario_id",
        "UPDATE bitacora SET antes = 9, despues = 9",
        "DELETE FROM bitacora",
        "DELETE FROM bitacora WHERE en < now() - interval '2 years'",
        "TRUNCATE bitacora",
        "ALTER TABLE bitacora DISABLE TRIGGER ALL",
        "DROP TRIGGER bitacora_intacta ON bitacora",
        "DROP FUNCTION bitacora_intacta CASCADE",
    ]
    .map(str::to_owned)
    .to_vec();
    ordenes.push(agregar(", en", ", now() - interval '1 day'"));
    ordenes.push(agregar(", en", ", now()"));
    ordenes.push(agregar(", id", ", gen_random_uuid()"));
    for (rol, grupo) in [
        ("mb_tienda", &prueba.tienda),
        ("mb_plataforma", &prueba.plataforma),
    ] {
        for orden in &ordenes {
            let resultado = probar(grupo, Some(A), orden).await;
            assert!(sin_permiso(resultado), "{rol}: {orden}");
        }
        // Agregar sin decir la hora sí puede: lo de arriba falla por la columna.
        probar(grupo, Some(A), &agregar("", "")).await.unwrap();
    }
    assert_eq!(prueba.foto().await, antes);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_cada_bodega_lee_y_agrega_solo_en_la_suya(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_accion(A, DUENO_A, "1 hour", 1).await;
    prueba.sembrar_accion(B, DUENO_B, "1 hour", 2).await;

    let leer = "SELECT antes::text FROM bitacora ORDER BY 1";
    let vacia: [&str; 0] = [];
    let tienda = &prueba.tienda;
    assert_eq!(probar(tienda, Some(A), leer).await.unwrap(), ["1"]);
    assert_eq!(probar(tienda, Some(B), leer).await.unwrap(), ["2"]);
    assert_eq!(probar(tienda, Some(NUEVA), leer).await.unwrap(), vacia);
    assert_eq!(probar(tienda, None, leer).await.unwrap(), vacia);

    let en_b = format!(
        "INSERT INTO bitacora (bodega_id, usuario_id, accion) VALUES ('{B}', '{DUENO_B}', 'salida')"
    );
    for fijada in [Some(A), None] {
        assert!(sin_permiso(probar(tienda, fijada, &en_b).await));
    }
    probar(tienda, Some(B), &en_b).await.unwrap();

    // `mb_plataforma` agrega en cualquiera, pero no lee ni lo que acaba de agregar.
    let plataforma = &prueba.plataforma;
    probar(plataforma, None, &en_b).await.unwrap();
    for orden in [
        leer.to_owned(),
        "SELECT count(*)::text FROM bitacora".to_owned(),
        format!("{en_b} RETURNING accion"),
    ] {
        let resultado = probar(plataforma, Some(B), &orden).await;
        assert!(sin_permiso(resultado), "{orden}");
    }
    // Los intentos son solo de `mb_plataforma`.
    for orden in [
        "SELECT clave::text FROM intentos_ingreso",
        "UPDATE intentos_ingreso SET bloqueado_hasta = NULL",
        "INSERT INTO intentos_ingreso (clave, fallos) VALUES (sha256('x'), '{}')",
        "DELETE FROM intentos_ingreso",
    ] {
        assert!(sin_permiso(probar(tienda, Some(A), orden).await), "{orden}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_el_dueno_de_las_tablas_solo_borra_lo_viejo_o_la_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (hace, antes) in [
        ("1 hour", 1),
        ("2 years -1 days", 2),
        ("2 years 1 day", 3),
        ("5 years", 4),
    ] {
        prueba.sembrar_accion(A, DUENO_A, hace, antes).await;
    }
    prueba.sembrar_accion(B, DUENO_B, "1 hour", 5).await;
    let antes = prueba.foto().await;
    for orden in [
        "UPDATE bitacora SET antes = 9",
        "UPDATE bitacora SET antes = 9 WHERE antes = 4",
        "UPDATE bitacora SET en = now() - interval '3 years' WHERE antes = 1",
        "DELETE FROM bitacora WHERE antes = 1",
        "DELETE FROM bitacora WHERE antes = 2",
        // Con una sola fila reciente, no se borra ninguna.
        "DELETE FROM bitacora",
        "TRUNCATE bitacora",
        "TRUNCATE bodegas CASCADE",
        "TRUNCATE usuarios CASCADE",
    ] {
        let resultado = sqlx::raw_sql(orden).execute(&prueba.admin).await;
        let error = resultado.err().unwrap_or_else(|| panic!("pasó: {orden}"));
        let mensaje = error.to_string();
        assert!(
            mensaje.contains("la bitácora no se cambia ni se borra"),
            "{orden}: {mensaje}"
        );
        assert_eq!(prueba.foto().await, antes, "{orden}");
    }
    // Tampoco se borra a alguien para borrar lo que hizo.
    let persona = sqlx::raw_sql("DELETE FROM usuarios WHERE celular = '900480317'")
        .execute(&prueba.admin)
        .await;
    assert!(persona.is_err());
    assert_eq!(prueba.foto().await, antes);

    let quedan = "SELECT string_agg(antes::text, ',' ORDER BY antes) FROM bitacora";
    prueba
        .sql("DELETE FROM bitacora WHERE en < now() - interval '2 years'")
        .await;
    assert_eq!(prueba.texto(quedan).await, "1,2,5");
    // Una bodega entera se va con su bitácora, y no toca la de otra.
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    assert_eq!(prueba.texto(quedan).await, "5");
}

// --- Qué no se guarda ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_no_hay_donde_escribir_un_nombre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let columnas = prueba
        .textos(
            "SELECT table_name || '.' || column_name || ' ' || udt_name
               FROM information_schema.columns
              WHERE table_name IN ('bitacora', 'intentos_ingreso') ORDER BY 1",
        )
        .await;
    assert_eq!(
        columnas,
        [
            "bitacora.accion text",
            "bitacora.antes int8",
            "bitacora.bodega_id uuid",
            "bitacora.despues int8",
            "bitacora.dispositivo uuid",
            "bitacora.en timestamptz",
            "bitacora.id uuid",
            "bitacora.objeto uuid",
            "bitacora.usuario_id uuid",
            "intentos_ingreso.bloqueado_hasta timestamptz",
            "intentos_ingreso.clave bytea",
            "intentos_ingreso.fallos _timestamptz",
        ]
    );
    // La única columna de texto no admite cifras ni espacios.
    for accion in ["entra 900480317", "900480317", "Rosa Inventada", "", "ab"] {
        let puesta =
            sqlx::query("INSERT INTO bitacora (bodega_id, usuario_id, accion) VALUES ($1, $2, $3)")
                .bind(A)
                .bind(DUENO_A)
                .bind(accion)
                .execute(&prueba.admin)
                .await;
        let codigo = puesta.err().and_then(|e| {
            let base = e.into_database_error()?;
            base.code().map(|c| c.into_owned())
        });
        assert_eq!(codigo.as_deref(), Some("23514"), "{accion:?}");
    }
}

/// Todas las acciones, una tras otra, y luego se busca en las dos tablas lo que no debe estar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_no_queda_pin_token_celular_ni_nombre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    alta(
        &prueba.base,
        NUEVA,
        "Doña Inventada",
        CELULAR_NUEVO,
        HUELLA_NUEVA,
    )
    .await
    .unwrap();
    let tope = Tope {
        clave: [0x10; 32],
        maximo: 5,
        ventana: Duration::from_secs(86_400),
        bloqueo: Some(Duration::from_secs(900)),
    };
    prueba.base.contar_intento(&[tope]).await.unwrap();
    let numero = celular(CELULAR_A);
    prueba.base.anotar_bloqueo(&numero, None).await.unwrap();
    let ingreso = entrar(&prueba.base, QUIEN_A, PIN_HASH, &[0xAA; 32]);
    assert!(ingreso.await.unwrap());
    assert!(prueba.base.cambiar_pin(CAMBIO).await.unwrap());
    prueba.base.cerrar_sesion(&HUELLA_A, "salir").await.unwrap();

    let filas = prueba
        .textos("SELECT t::text FROM bitacora t UNION ALL SELECT t::text FROM intentos_ingreso t")
        .await;
    // Bodega registrada, bloqueo, ingreso, cambio, salida y una cuenta de intentos.
    assert_eq!(filas.len(), 6);
    let todo = filas.join("\n");
    for (que, huella) in [
        ("token de A", HUELLA_A),
        ("token de B", HUELLA_B),
        ("token nuevo", [0xAA; 32]),
        ("token del alta", HUELLA_NUEVA),
    ] {
        let hexadecimal = format!("{:02x}", huella[0]).repeat(32);
        assert!(!todo.contains(&hexadecimal), "{que}");
    }
    for texto in [
        "90048031",
        "argon2",
        "inventado",
        "Inventada",
        "Bodega",
        "salir",
    ] {
        assert!(!todo.contains(texto), "{texto}: {todo}");
    }
}
