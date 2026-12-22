//! Cambio de PIN (spec 003, CA-11 a CA-13).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::*;
use sqlx::PgConnection;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const TERCER_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000003";
const NUEVO: &str = "480219";
const ERRADO: &str = "480217";
const HECHO: (u16, &str) = (204, "");

/// Deja en cinco los errores del número: desde ahí solo entra un celular conocido.
async fn bloquear_a_los_desconocidos(app: &axum::Router) {
    for _ in 0..5 {
        let r = ingresar(app, CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    ingresar(app, CELULAR, NUEVO)
        .await
        .espera(DEMASIADOS_INTENTOS);
}

// --- CA-11 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cambiar_el_pin_deja_solo_la_sesion_que_lo_cambio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mia = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let mia_de_antes = prueba.sesion(CELULAR, DISPOSITIVO, 2).await;
    let otra = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 3).await;
    let ya_cerrada = prueba.sesion(CELULAR, TERCER_DISPOSITIVO, 4).await;
    assert_eq!(salir(&app, &ya_cerrada).await.estado, 204);
    // Un vendedor de la misma bodega: su PIN y su sesión no son de quien cambia el suyo.
    prueba
        .sql(&format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('{BODEGA}', '900480318', 'vendedor', '{HASH_DE_PIN}')"
        ))
        .await;
    let del_vendedor = prueba.sesion("900480318", OTRO_DISPOSITIVO, 5).await;

    assert_eq!(cambiar_pin(&app, &mia, PIN, NUEVO).await.par(), HECHO);

    for token in [&mia, &del_vendedor] {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    for token in [&mia_de_antes, &otra, &ya_cerrada] {
        assert_eq!(listar(&app, token).await.par(), SESION_CERRADA);
        assert_eq!(salir(&app, token).await.par(), SESION_CERRADA);
        let r = cambiar_pin(&app, token, NUEVO, PIN).await;
        assert_eq!(r.par(), SESION_CERRADA);
    }
    let sesiones = "SELECT concat_ws('|', right(u.celular, 1), right(s.dispositivo::text, 1),
                                     coalesce(motivo_cierre, 'abierta'), conocido)
                      FROM sesiones s JOIN usuarios u ON u.id = s.usuario_id
                     ORDER BY 1";
    assert_eq!(
        prueba.filas(sesiones).await,
        [
            "7|1|abierta|t",
            "7|1|pin_cambiado|f",
            "7|2|pin_cambiado|f",
            "7|3|salir|f",
            "8|2|abierta|t",
        ]
    );

    // El PIN viejo no entra; el nuevo, sí. Al vendedor le sirve el de siempre.
    let r = ingresar(&app, CELULAR, PIN).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    ingresar(&app, CELULAR, NUEVO).await.token(201);
    ingresar(&app, "900480318", PIN).await.token(201);

    // Con el número bloqueado se ve quién sigue siendo conocido: solo el que lo cambió.
    prueba.olvidar_intentos().await;
    bloquear_a_los_desconocidos(&app).await;
    for (caso, pase) in [
        ("otro", &otra),
        ("cerrada antes", &ya_cerrada),
        ("vieja", &mia_de_antes),
    ] {
        let r = ingresar_con_pase(&app, CELULAR, NUEVO, pase).await;
        assert_eq!(r.estado, 429, "{caso}: {}", r.texto);
        r.espera(DEMASIADOS_INTENTOS);
    }
    ingresar_con_pase(&app, CELULAR, NUEVO, &mia)
        .await
        .token(201);

    // El PIN nuevo se guarda como el primero: cifrado, y en ningún otro lugar.
    let hash = format!("SELECT pin_hash FROM usuarios WHERE celular = '{CELULAR}'");
    let hash = prueba.filas(&hash).await.remove(0);
    assert!(
        hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "{hash}"
    );
    let foto = prueba.foto(None).await.join("\n");
    for secreto in [PIN, NUEVO, ERRADO, &mia] {
        assert!(!foto.contains(secreto), "{secreto} está en la base");
    }
}

// --- CA-12 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_pin_nuevo_que_no_sirve_da_422_sin_gastar_intentos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let token = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let casos = [
        // En orden: forma de los dos, igual, fácil. Lo demás también está mal.
        ("12345", "12345", PIN_INVALIDO),
        ("12345", "123456", PIN_INVALIDO),
        (PIN, "48021", PIN_INVALIDO),
        (PIN, "4802199", PIN_INVALIDO),
        (PIN, "48021a", PIN_INVALIDO),
        (PIN, "48021\u{ff19}", PIN_INVALIDO),
        (PIN, "", PIN_INVALIDO),
        ("", NUEVO, PIN_INVALIDO),
        (PIN, PIN, PIN_IGUAL),
        (ERRADO, ERRADO, PIN_IGUAL),
        ("123456", "123456", PIN_IGUAL),
        (PIN, "123456", PIN_FACIL),
        (ERRADO, "480480", PIN_FACIL),
        // Las últimas 6 cifras de su celular; las de otro sirven.
        (PIN, "480317", PIN_FACIL),
    ];
    let antes = prueba.foto_sin_intentos().await;
    for (actual, nuevo, esperado) in casos {
        let r = cambiar_pin(&app, &token, actual, nuevo).await;
        assert_eq!(r.par(), esperado, "{actual} → {nuevo}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    // Caben los cinco errores enteros. Con el tope lleno, los 422 siguen yendo antes.
    for _ in 0..5 {
        let r = cambiar_pin(&app, &token, ERRADO, NUEVO).await;
        assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
    }
    for (actual, nuevo, esperado) in casos {
        let r = cambiar_pin(&app, &token, actual, nuevo).await;
        assert_eq!(r.par(), esperado, "bloqueado, {actual} → {nuevo}");
    }
    cambiar_pin(&app, &token, PIN, NUEVO)
        .await
        .espera(DEMASIADOS_INTENTOS);
    // Solo se agregó la fila del bloqueo en la bitácora.
    assert_eq!(prueba.foto_sin_intentos().await.len(), antes.len() + 1);
    prueba.pasan("15 minutes").await;
    let r = cambiar_pin(&app, &token, PIN, "480318").await;
    assert_eq!(r.par(), HECHO);
}

/// El PIN de ahora se prueba igual que al ingresar, y con la misma cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_pin_actual_errado_suma_con_los_ingresos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mia = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let otra = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;

    for _ in 0..2 {
        let r = ingresar_con_pase(&app, CELULAR, ERRADO, &mia).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    // Que el nuevo sea el de verdad no dice nada: el que se prueba es el actual.
    for nuevo in [NUEVO, PIN, NUEVO] {
        let r = cambiar_pin(&app, &mia, ERRADO, nuevo).await;
        assert_eq!(r.par(), PIN_ACTUAL_ERRADO, "{nuevo}");
        assert_eq!(listar(&app, &mia).await.estado, 200);
    }
    let r = cambiar_pin(&app, &mia, PIN, NUEVO).await;
    let espera = r.espera(DEMASIADOS_INTENTOS);
    assert!((840..=900).contains(&espera), "{espera}");
    ingresar_con_pase(&app, CELULAR, PIN, &mia)
        .await
        .espera(DEMASIADOS_INTENTOS);

    // Nada cambió: la sesión sigue, los demás celulares también, y con el PIN de siempre.
    assert_eq!(listar(&app, &mia).await.estado, 200);
    ingresar_con_pase(&app, CELULAR, PIN, &otra)
        .await
        .token(201);
    ingresar(&app, CELULAR, PIN).await.token(201);

    // Acertar deja la cuenta en cero, también al cambiarlo.
    prueba.pasan("15 minutes").await;
    for (actual, nuevo) in [(PIN, NUEVO), (NUEVO, PIN)] {
        for _ in 0..4 {
            let r = cambiar_pin(&app, &mia, ERRADO, "480220").await;
            assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
        }
        assert_eq!(cambiar_pin(&app, &mia, actual, nuevo).await.par(), HECHO);
    }
    let r = ingresar_con_pase(&app, CELULAR, PIN, &mia).await;
    r.token(201);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_ca_04_veinte_cambios_errados_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mia = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let mut pedidos = JoinSet::new();
    for n in 0..20 {
        let (app, mia) = (app.clone(), mia.clone());
        pedidos.spawn(async move {
            if n % 2 == 0 {
                cambiar_pin(&app, &mia, ERRADO, NUEVO).await
            } else {
                ingresar_con_pase(&app, CELULAR, ERRADO, &mia).await
            }
        });
    }
    let mut comprobados = 0;
    for r in pedidos.join_all().await {
        match r.estado {
            401 => assert_eq!(r.par(), CREDENCIALES_INVALIDAS),
            403 => assert_eq!(r.par(), PIN_ACTUAL_ERRADO),
            _ => {
                r.espera(DEMASIADOS_INTENTOS);
                continue;
            }
        }
        comprobados += 1;
    }
    assert_eq!(comprobados, 5);
}

// --- CA-13 ---

/// Espera a que haya `cuantas` consultas detenidas por el candado que tiene `candado`.
async fn detenidas(candado: &mut PgConnection, cuantas: i64) {
    let mut hay = 0;
    for _ in 0..400 {
        // Sin esto, dentro de una transacción se vería siempre lo mismo.
        sqlx::query("SELECT pg_stat_clear_snapshot()")
            .execute(&mut *candado)
            .await
            .unwrap();
        hay = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(&mut *candado)
        .await
        .unwrap();
        if hay == cuantas {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("hay {hay} consultas detenidas y no {cuantas}");
}

/// Con la fila de la persona retenida, un ingreso y el cambio de PIN llegan los dos hasta el
/// último paso: ya compararon el PIN viejo y solo les falta guardar. Al soltarla pasan en el
/// orden en que llegaron, que se alterna. Detrás van otros seis pedidos, sin orden.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_un_ingreso_con_el_pin_viejo_no_sobrevive_al_cambio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mia = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let otra = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    const CAMBIO: usize = 7;
    for ronda in 0..20 {
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}';
                 UPDATE sesiones SET conocido = true, cerrada_en = NULL, motivo_cierre = NULL
                  WHERE huella IN (sha256('{mia}'), sha256('{otra}'));"
            ))
            .await;
        // Pocos de cada tipo, para no llegar a ningún tope con los que lleguen tarde.
        let mut pedidos = JoinSet::new();
        let mut enviar = |n: usize| {
            let app = desde(&app, &format!("198.51.100.{n}"));
            let (mia, otra) = (mia.clone(), otra.clone());
            pedidos.spawn(async move {
                let r = match n {
                    0 | 1 => ingresar(&app, CELULAR, PIN).await,
                    2 | 3 => registrar(&app, BODEGA, registro_ca_01()).await,
                    4 | 5 => ingresar_con_pase(&app, CELULAR, PIN, &otra).await,
                    6 => ingresar_con_pase(&app, CELULAR, PIN, &mia).await,
                    _ => cambiar_pin(&app, &mia, PIN, NUEVO).await,
                };
                (n, r)
            });
        };
        // Un ingreso o un registro repetido, antes o después del cambio.
        let cruzado = if ronda % 4 < 2 { 0 } else { 2 };
        let entra_antes = ronda % 2 == 0;
        let orden = if entra_antes {
            [cruzado, CAMBIO]
        } else {
            [CAMBIO, cruzado]
        };
        let mut candado = prueba.admin.begin().await.unwrap();
        sqlx::query("SELECT id FROM usuarios FOR UPDATE")
            .execute(&mut *candado)
            .await
            .unwrap();
        for (n, cuantas) in orden.into_iter().zip(1..) {
            enviar(n);
            detenidas(&mut candado, cuantas).await;
        }
        for n in (0..CAMBIO).filter(|n| *n != cruzado) {
            enviar(n);
        }
        candado.rollback().await.unwrap();

        for (n, r) in pedidos.join_all().await {
            let sirve = match n {
                0 if n == cruzado => r.estado == if entra_antes { 201 } else { 401 },
                2 if n == cruzado => r.estado == if entra_antes { 200 } else { 409 },
                0 | 1 | 4..=6 => matches!(r.estado, 201 | 401),
                2 | 3 => matches!(r.estado, 200 | 409),
                _ => r.estado == 204,
            };
            assert!(sirve, "ronda {ronda}, pedido {n}: {} {}", r.estado, r.texto);
            if n != CAMBIO && r.estado < 300 {
                let token = r.token(r.estado);
                assert_eq!(listar(&app, &token).await.par(), SESION_CERRADA);
            }
        }
        let abiertas = prueba
            .filas("SELECT encode(huella, 'hex') FROM sesiones WHERE cerrada_en IS NULL")
            .await;
        let la_mia = prueba
            .filas(&format!("SELECT encode(sha256('{mia}'), 'hex')"))
            .await;
        assert_eq!(abiertas, la_mia, "ronda {ronda}");
        let conocidas = "SELECT count(*)::text FROM sesiones WHERE conocido";
        assert_eq!(prueba.filas(conocidas).await, ["1"], "ronda {ronda}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_dos_cambios_a_la_vez_desde_dos_celulares(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let sesiones = [
        (prueba.sesion(CELULAR, DISPOSITIVO, 1).await, "480221"),
        (prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await, "480222"),
    ];
    for ronda in 0..10 {
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}';
                 UPDATE sesiones SET conocido = true, cerrada_en = NULL, motivo_cierre = NULL;"
            ))
            .await;
        let [(a, pin_a), (b, pin_b)] = &sesiones;
        let (de_a, de_b) = tokio::join!(
            cambiar_pin(&app, a, PIN, pin_a),
            cambiar_pin(&app, b, PIN, pin_b)
        );
        let (gana, pierde, token, pin, otro_pin) = if de_a.estado == 204 {
            (de_a, de_b, a, pin_a, pin_b)
        } else {
            (de_b, de_a, b, pin_b, pin_a)
        };
        assert_eq!(gana.par(), HECHO, "ronda {ronda}");
        assert!(
            pierde.par() == SESION_CERRADA || pierde.par() == PIN_ACTUAL_ERRADO,
            "ronda {ronda}: {} {}",
            pierde.estado,
            pierde.texto
        );
        let abiertas = prueba
            .filas("SELECT encode(huella, 'hex') FROM sesiones WHERE cerrada_en IS NULL")
            .await;
        assert_eq!(abiertas.len(), 1, "ronda {ronda}");
        // Queda el PIN de quien recibió el 204.
        assert_eq!(cambiar_pin(&app, token, pin, PIN).await.par(), HECHO);
        let r = cambiar_pin(&app, token, otro_pin, "480223").await;
        assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
    }
}
