//! Celular conocido, ingreso atado al PIN comparado y cambio de PIN contra PostgreSQL
//! (spec 003, CA-3, CA-4, CA-11 y CA-13).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{
    A, B, CELULAR_A, CELULAR_B, DISPOSITIVO, DUENO_A, DUENO_B, HUELLA_A, HUELLA_B,
    OTRO_DISPOSITIVO, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, alta, celular, preparar,
};
use datos::{Base, Huella, NuevoPin, Quien};
use sqlx::Connection;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;
use uuid::Uuid;

const VENDEDOR: Uuid = Uuid::from_u128(0xA2);
const CELULAR_VENDEDOR: &str = "900480319";

/// `QUIEN_A` cambia su PIN de `PIN_HASH` a `PIN_NUEVO` con la sesión `sesion`.
async fn cambiar(base: &Base, sesion: &Huella) -> bool {
    let cambio = NuevoPin {
        quien: QUIEN_A,
        sesion,
        anterior: PIN_HASH,
        nuevo: PIN_NUEVO,
    };
    base.cambiar_pin(cambio).await.unwrap()
}

impl Prueba {
    async fn pin_de(&self, usuario: Uuid) -> String {
        self.texto(&format!(
            "SELECT pin_hash FROM usuarios WHERE id = '{usuario}'"
        ))
        .await
    }

    async fn conocido(&self, texto: &str, pase: &Huella) -> Option<Uuid> {
        let numero = celular(texto);
        self.base.celular_conocido(&numero, pase).await.unwrap()
    }
}

// --- Celular conocido ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_conoce_un_celular_por_el_token_de_su_sesion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let otra = [0xA2; 32];
    prueba
        .sembrar_sesion(A, DUENO_A, OTRO_DISPOSITIVO, &otra)
        .await;

    // Cada token dice su celular, no el último ni el primero.
    assert_eq!(
        prueba.conocido(CELULAR_A, &HUELLA_A).await,
        Some(DISPOSITIVO)
    );
    assert_eq!(
        prueba.conocido(CELULAR_A, &otra).await,
        Some(OTRO_DISPOSITIVO)
    );
    // Cerrada con «Salir», o sin usar hace más de 90 días, sigue sirviendo.
    prueba
        .sql(
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'salir',
                                 usada_en = now() - interval '200 days'",
        )
        .await;
    assert_eq!(
        prueba.conocido(CELULAR_A, &HUELLA_A).await,
        Some(DISPOSITIVO)
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_el_token_del_registro_hace_conocido_al_celular(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    alta(&prueba.base, A, "Bodega inventada", CELULAR_A, HUELLA_A)
        .await
        .unwrap();
    assert_eq!(
        prueba.conocido(CELULAR_A, &HUELLA_A).await,
        Some(DISPOSITIVO)
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_token_que_no_sirve_es_de_un_desconocido(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_persona(A, VENDEDOR, CELULAR_VENDEDOR, "vendedor")
        .await;
    let olvidada = [0xA2; 32];
    prueba
        .sembrar_sesion(A, DUENO_A, DISPOSITIVO, &olvidada)
        .await;
    prueba
        .sql("UPDATE sesiones SET conocido = false WHERE get_byte(huella, 0) = 162")
        .await;

    for (caso, numero, pase) in [
        ("de otra cuenta", CELULAR_A, HUELLA_B),
        ("de otra cuenta, al revés", CELULAR_B, HUELLA_A),
        (
            "de otra persona de la misma bodega",
            CELULAR_VENDEDOR,
            HUELLA_A,
        ),
        ("inventado", CELULAR_A, [0xEE; 32]),
        ("que dejó de ser conocido", CELULAR_A, olvidada),
        ("de un número sin cuenta", "900480320", HUELLA_A),
    ] {
        assert_eq!(prueba.conocido(numero, &pase).await, None, "{caso}");
    }

    // Retirada la persona, su token no sirve; tampoco si el número pasa a otra bodega.
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE celular = '900480318'")
        .await;
    assert_eq!(prueba.conocido(CELULAR_B, &HUELLA_B).await, None);
    let nueva = Uuid::from_u128(0xC);
    alta(&prueba.base, nueva, "Bodega C", CELULAR_B, [0xC; 32])
        .await
        .unwrap();
    assert_eq!(prueba.conocido(CELULAR_B, &HUELLA_B).await, None);
    assert_eq!(
        prueba.conocido(CELULAR_B, &[0xC; 32]).await,
        Some(DISPOSITIVO)
    );
}

// --- Persona ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_la_persona_que_hace_el_pedido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sql("UPDATE usuarios SET pin_hash = 'hash-de-b' WHERE celular = '900480318'")
        .await;
    let persona = prueba.base.persona(QUIEN_A).await.unwrap().unwrap();
    assert_eq!(persona.celular, CELULAR_A);
    assert_eq!(persona.pin_hash, PIN_HASH);
    let de_b = Quien {
        bodega: B,
        usuario: DUENO_B,
        dispositivo: DISPOSITIVO,
    };
    let persona = prueba.base.persona(de_b).await.unwrap().unwrap();
    assert_eq!(persona.celular, CELULAR_B);
    assert_eq!(persona.pin_hash, "hash-de-b");

    // El dueño de B no es nadie en A.
    let cruzado = Quien { bodega: A, ..de_b };
    assert!(prueba.base.persona(cruzado).await.unwrap().is_none());
    prueba.sql("UPDATE usuarios SET activo = false").await;
    assert!(prueba.base.persona(QUIEN_A).await.unwrap().is_none());
}

// --- Abrir sesión ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_solo_se_entra_con_el_pin_que_se_comparo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let nueva = [0xAA; 32];
    let antes = prueba.foto().await;
    let cruzado = Quien {
        usuario: DUENO_B,
        ..QUIEN_A
    };
    for (caso, quien, pin_hash) in [
        ("el PIN ya es otro", QUIEN_A, PIN_NUEVO),
        ("la persona es de otra bodega", cruzado, PIN_HASH),
    ] {
        let abierta = prueba.base.abrir_sesion(quien, pin_hash, &nueva).await;
        assert!(!abierta.unwrap(), "{caso}");
        assert_eq!(prueba.foto().await, antes, "{caso}");
    }

    let desde_otro = Quien {
        dispositivo: OTRO_DISPOSITIVO,
        ..QUIEN_A
    };
    let abierta = prueba.base.abrir_sesion(desde_otro, PIN_HASH, &nueva).await;
    assert!(abierta.unwrap());
    assert_eq!(prueba.base.sesion(&nueva).await.unwrap(), Some(desde_otro));
    assert_eq!(
        prueba.conocido(CELULAR_A, &nueva).await,
        Some(OTRO_DISPOSITIVO)
    );

    prueba.sql("UPDATE usuarios SET activo = false").await;
    let antes = prueba.foto().await;
    let abierta = prueba.base.abrir_sesion(QUIEN_A, PIN_HASH, &[0xAB; 32]);
    assert!(!abierta.await.unwrap(), "la persona ya no está activa");
    assert_eq!(prueba.foto().await, antes);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_ocho_ingresos_a_la_vez_abren_ocho(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let mut ingresos = JoinSet::new();
    for n in 1..=8_u8 {
        let base = prueba.base.clone();
        ingresos.spawn(async move { base.abrir_sesion(QUIEN_A, PIN_HASH, &[n; 32]).await });
    }
    for abierta in ingresos.join_all().await {
        assert!(abierta.unwrap());
    }
    assert_eq!(
        prueba.sesiones("cerrada_en IS NULL").await,
        ["01", "02", "03", "04", "05", "06", "07", "08", "0a", "0b"]
    );
    assert_eq!(prueba.bitacora().await, ["a|a1|d|ingreso|-|-|-"; 8]);
}

// --- Cambio de PIN ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cambiar_el_pin_cierra_las_demas_y_las_desconoce(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_persona(A, VENDEDOR, CELULAR_VENDEDOR, "vendedor")
        .await;
    for (usuario, dispositivo, n) in [
        (DUENO_A, OTRO_DISPOSITIVO, 0xA2),
        // Otra sesión del mismo celular que lo cambia: también se cierra.
        (DUENO_A, DISPOSITIVO, 0xA3),
        (DUENO_A, OTRO_DISPOSITIVO, 0xA4),
        (VENDEDOR, OTRO_DISPOSITIVO, 0xA5),
    ] {
        prueba
            .sembrar_sesion(A, usuario, dispositivo, &[n; 32])
            .await;
    }
    // Una ya cerrada: solo deja de ser conocida.
    prueba
        .sql(
            "UPDATE sesiones SET cerrada_en = '2026-12-01 10:00:00+00', motivo_cierre = 'salir'
              WHERE get_byte(huella, 0) = 164",
        )
        .await;

    assert!(cambiar(&prueba.base, &HUELLA_A).await);

    let sesiones = prueba
        .textos(
            "SELECT concat_ws('|', encode(substr(huella, 1, 1), 'hex'), conocido,
                              coalesce(motivo_cierre, '-'),
                              CASE WHEN cerrada_en IS NULL THEN '-'
                                   WHEN now() - cerrada_en < interval '1 minute' THEN 'ahora'
                                   ELSE 'antes' END)
               FROM sesiones ORDER BY 1",
        )
        .await;
    assert_eq!(
        sesiones,
        [
            "0a|t|-|-",
            "0b|t|-|-",
            "a2|f|pin_cambiado|ahora",
            "a3|f|pin_cambiado|ahora",
            "a4|f|salir|antes",
            "a5|t|-|-",
        ]
    );
    assert_eq!(prueba.pin_de(DUENO_A).await, PIN_NUEVO);
    assert_eq!(prueba.pin_de(VENDEDOR).await, PIN_HASH);
    assert_eq!(prueba.pin_de(DUENO_B).await, PIN_HASH);

    // Lo que ve el servidor después.
    assert_eq!(prueba.base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    assert_eq!(prueba.base.sesion(&[0xA2; 32]).await.unwrap(), None);
    assert_eq!(
        prueba.conocido(CELULAR_A, &HUELLA_A).await,
        Some(DISPOSITIVO)
    );
    for n in [0xA2, 0xA3, 0xA4] {
        assert_eq!(prueba.conocido(CELULAR_A, &[n; 32]).await, None, "{n:x}");
    }
    let persona = prueba.base.persona(QUIEN_A).await.unwrap().unwrap();
    assert_eq!(persona.pin_hash, PIN_NUEVO);
    for (pin_hash, entra) in [(PIN_HASH, false), (PIN_NUEVO, true)] {
        let abierta = prueba.base.abrir_sesion(QUIEN_A, pin_hash, &[0xAA; 32]);
        assert_eq!(abierta.await.unwrap(), entra, "{pin_hash}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_no_se_puede_cambiar_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let cerrada = [0xA2; 32];
    prueba
        .sembrar_sesion(A, DUENO_A, DISPOSITIVO, &cerrada)
        .await;
    prueba
        .sembrar_sesion(A, DUENO_A, OTRO_DISPOSITIVO, &[0xA3; 32])
        .await;
    prueba
        .sql(
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'salir'
              WHERE get_byte(huella, 0) = 162",
        )
        .await;
    let antes = prueba.foto().await;
    for (caso, sesion, anterior) in [
        ("el PIN ya es otro", HUELLA_A, "otro-hash"),
        ("la sesión ya se cerró", cerrada, PIN_HASH),
        ("la sesión no existe", [0xEE; 32], PIN_HASH),
        ("la sesión es de otra bodega", HUELLA_B, PIN_HASH),
    ] {
        let cambio = NuevoPin {
            quien: QUIEN_A,
            sesion: &sesion,
            anterior,
            nuevo: PIN_NUEVO,
        };
        assert!(!prueba.base.cambiar_pin(cambio).await.unwrap(), "{caso}");
        assert_eq!(prueba.foto().await, antes, "{caso}");
    }
}

// --- Carreras con el cambio de PIN ---

/// El cambio queda a medias, con el PIN ya cambiado, mientras llega un ingreso con el viejo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_un_ingreso_a_mitad_del_cambio_no_entra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_sesion(A, DUENO_A, OTRO_DISPOSITIVO, &[0xA2; 32])
        .await;
    // Con esa sesión tomada, el cambio espera al ir a cerrarla.
    let mut freno = prueba.directa("mb_migra").await;
    let mut tomada = freno.begin().await.unwrap();
    sqlx::query("SELECT id FROM sesiones WHERE get_byte(huella, 0) = 162 FOR UPDATE")
        .execute(&mut *tomada)
        .await
        .unwrap();
    let base = prueba.base.clone();
    let cambio = tokio::spawn(async move { cambiar(&base, &HUELLA_A).await });
    prueba.hasta_que_espere(&cambio, 1).await;
    if cambio.is_finished() {
        let cambiado = cambio.await.unwrap();
        panic!("no cerró la otra sesión (respondió {cambiado})");
    }
    let base = prueba.base.clone();
    let ingreso =
        tokio::spawn(async move { base.abrir_sesion(QUIEN_A, PIN_HASH, &[0xAA; 32]).await });
    prueba.hasta_que_espere(&ingreso, 2).await;
    tomada.rollback().await.unwrap();

    assert!(cambio.await.unwrap());
    assert!(!ingreso.await.unwrap().unwrap(), "entró con el PIN viejo");
    let abiertas = "cerrada_en IS NULL AND bodega_id = '00000000-0000-0000-0000-00000000000a'";
    assert_eq!(prueba.sesiones(abiertas).await, ["0a"]);
}

/// Al revés: el ingreso llegó primero y se guarda a mitad del cambio, que igual lo cierra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_un_cambio_a_mitad_del_ingreso_lo_cierra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    // Sin poder anotar, ninguno de los dos termina.
    let mut freno = prueba.directa("mb_migra").await;
    let mut tomada = freno.begin().await.unwrap();
    sqlx::query("LOCK TABLE bitacora IN SHARE MODE")
        .execute(&mut *tomada)
        .await
        .unwrap();
    let base = prueba.base.clone();
    let ingreso =
        tokio::spawn(async move { base.abrir_sesion(QUIEN_A, PIN_HASH, &[0xAA; 32]).await });
    prueba.hasta_que_espere(&ingreso, 1).await;
    if ingreso.is_finished() {
        let abierta = ingreso.await.unwrap();
        panic!("no anotó el ingreso (respondió {abierta:?})");
    }
    let base = prueba.base.clone();
    let cambio = tokio::spawn(async move { cambiar(&base, &HUELLA_A).await });
    prueba.hasta_que_espere(&cambio, 2).await;
    tomada.rollback().await.unwrap();

    // Si el ingreso gana o pierde depende de cómo esté escrito; que quede abierto, no.
    ingreso.await.unwrap().unwrap();
    assert!(cambio.await.unwrap());
    let abiertas = "(cerrada_en IS NULL OR conocido)
                    AND bodega_id = '00000000-0000-0000-0000-00000000000a'";
    assert_eq!(prueba.sesiones(abiertas).await, ["0a"]);
}

/// En cada ronda, un cambio entre cuatro ingresos con el PIN viejo y un «Salir».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_veinte_rondas_de_ingresos_durante_el_cambio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let de_a = "bodega_id = '00000000-0000-0000-0000-00000000000a'";
    let mut pin = PIN_HASH.to_owned();
    for ronda in 0..20_u8 {
        let extra = [100 + ronda; 32];
        let abierta = prueba.base.abrir_sesion(QUIEN_A, &pin, &extra).await;
        assert!(abierta.unwrap(), "ronda {ronda}: no entró con el PIN bueno");

        let nuevo = format!("hash-inventado-{ronda}");
        let mut tareas = JoinSet::new();
        for puesto in 0..6_u8 {
            let (base, pin, nuevo) = (prueba.base.clone(), pin.clone(), nuevo.clone());
            tareas.spawn(async move {
                if puesto == ronda % 6 {
                    let cambio = NuevoPin {
                        quien: QUIEN_A,
                        sesion: &HUELLA_A,
                        anterior: &pin,
                        nuevo: &nuevo,
                    };
                    assert!(base.cambiar_pin(cambio).await.unwrap());
                } else if puesto == (ronda + 3) % 6 {
                    base.cerrar_sesion(&extra, "salir").await.unwrap();
                } else {
                    let mut huella = [ronda; 32];
                    huella[1] = puesto;
                    base.abrir_sesion(QUIEN_A, &pin, &huella).await.unwrap();
                }
            });
        }
        tareas.join_all().await;
        let vivas = format!("{de_a} AND (cerrada_en IS NULL OR conocido)");
        assert_eq!(prueba.sesiones(&vivas).await, ["0a"], "ronda {ronda}");
        assert_eq!(prueba.pin_de(DUENO_A).await, nuevo, "ronda {ronda}");
        pin = nuevo;
    }
    // Una fila por cada cambio, por cada sesión que se abrió y por cada «Salir» que la cerró.
    let anotado = "SELECT concat_ws(' ', count(*) FILTER (WHERE accion = 'pin_cambiado'),
        count(*) FILTER (WHERE accion = 'ingreso')
            = (SELECT count(*) - 2 FROM sesiones),
        count(*) FILTER (WHERE accion = 'salida')
            = (SELECT count(*) FROM sesiones WHERE motivo_cierre = 'salir')) FROM bitacora";
    assert_eq!(prueba.texto(anotado).await, "20 t t");
}

/// Dos cambios con el mismo PIN de ahora: desde dos celulares, y el mismo pedido dos veces.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_dos_cambios_a_la_vez_dejan_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let de_a = "bodega_id = '00000000-0000-0000-0000-00000000000a'";
    let mut pin = PIN_HASH.to_owned();
    let mut abierta = HUELLA_A;
    for ronda in 0..20_u8 {
        let otra = if ronda % 4 == 3 {
            abierta
        } else {
            let otra = [100 + ronda; 32];
            let entro = prueba.base.abrir_sesion(QUIEN_A, &pin, &otra).await;
            assert!(entro.unwrap(), "ronda {ronda}");
            otra
        };
        let cambios = [(abierta, "uno"), (otra, "dos")].map(|(sesion, cual)| {
            let (base, pin) = (prueba.base.clone(), pin.clone());
            tokio::spawn(async move {
                let nuevo = format!("hash-{ronda}-{cual}");
                let cambio = NuevoPin {
                    quien: QUIEN_A,
                    sesion: &sesion,
                    anterior: &pin,
                    nuevo: &nuevo,
                };
                let cambiado = base.cambiar_pin(cambio).await.unwrap();
                (cambiado, sesion, nuevo)
            })
        });
        let mut ganadores = Vec::new();
        for cambio in cambios {
            let (cambiado, sesion, nuevo) = cambio.await.unwrap();
            if cambiado {
                ganadores.push((sesion, nuevo));
            }
        }
        assert_eq!(ganadores.len(), 1, "ronda {ronda}");
        (abierta, pin) = ganadores.remove(0);
        assert_eq!(prueba.pin_de(DUENO_A).await, pin, "ronda {ronda}");
        let vivas = format!("{de_a} AND (cerrada_en IS NULL OR conocido)");
        let esperada = format!("{:02x}", abierta[0]);
        assert_eq!(prueba.sesiones(&vivas).await, [esperada], "ronda {ronda}");
    }
    let cambios = "SELECT count(*)::text FROM bitacora WHERE accion = 'pin_cambiado'";
    assert_eq!(prueba.texto(cambios).await, "20");
}
