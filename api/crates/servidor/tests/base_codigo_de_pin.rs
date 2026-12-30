//! Spec 021: el código que crea el administrador y con el que el dueño hace un PIN nuevo, por sus rutas
//! (`contrato/valores.md`, «El código», «Usar el código» y «Topes y bitácoras»; CA-1, CA-3, CA-4, CA-12 y
//! CA-13). Las 24 horas se mueven en la base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const DUENO: &str = "900000001";
const VENDEDOR: &str = "900000005";

/// Son 12 cifras y nada más.
#[track_caller]
fn son_doce(codigo: &str) {
    let bien = codigo.len() == 12 && codigo.bytes().all(|b| b.is_ascii_digit());
    assert!(bien, "no son 12 cifras: {codigo:?}");
}

/// La foto sin los códigos, lo anotado del panel ni cuándo se usó su sesión.
async fn lo_demas(prueba: &Prueba) -> Vec<String> {
    let mut foto = prueba.foto(None).await;
    foto.retain(|fila| {
        !["codigos_de_pin ", "bitacora_admin ", "sesiones_admin "]
            .iter()
            .any(|tabla| fila.starts_with(tabla))
    });
    foto
}

/// La bodega 1, con su dueño, y el administrador adentro. Da el servidor y el token del panel.
async fn montar(prueba: &Prueba) -> (Router, String) {
    prueba.con_dueno(1).await;
    (prueba.servidor(CLAVE), prueba.con_administrador().await)
}

// --- CA-1 ---

/// 201 con el código y cuándo vence, 24 horas después de creado. Solo se guarda la huella y se anota: el
/// PIN, las sesiones y los topes siguen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_crearlo_no_cambia_nada_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    prueba.con_dueno(2).await;
    let tokens = [
        prueba.abierta(DUENO, 1).await,
        prueba.abierta(DUENO, 2).await,
        prueba.abierta(VENDEDOR, 3).await,
    ];
    // Lleva 4 errores: con uno más se bloquea. Y ya entró una vez.
    ingresar(&app, DUENO, PIN).await.token(201);
    for _ in 0..4 {
        let r = ingresar(&app, DUENO, OTRO_PIN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    // 1 en «Ingresos», y 4 en «Número largo», «Número corto» y «Conexión».
    prueba.quedan_contados(1 + 3 * 4).await;
    let antes = lo_demas(&prueba).await;

    let r = crear_codigo(&app, &admin, 1).await;
    let creado = r.json(201);
    let codigo = las_cifras(&r);
    son_doce(&codigo);
    let vence = creado["vence"].as_i64().unwrap();
    assert_eq!(creado, json!({ "codigo": codigo, "vence": vence }));
    let guardado = format!("{DUENO}|{}", vence - UN_DIA_EN_MS);
    assert_eq!(prueba.codigos().await, [guardado]);

    // En los topes hay algo nuevo, los códigos de hoy, y lo de antes sigue como estaba.
    let mut ahora = lo_demas(&prueba).await;
    ahora.retain(|fila| antes.contains(fila) || !fila.starts_with("intentos_ingreso "));
    assert_eq!(ahora, antes);
    for token in &tokens {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    ingresar(&app, DUENO, PIN).await.token(201);
    let r = ingresar(&app, DUENO, OTRO_PIN).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    ingresar(&app, DUENO, PIN).await.espera(DEMASIADOS_INTENTOS);
}

/// Sin dueño activo, 409, aunque quede un vendedor. Una que no existe, 404. Ninguna deja nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_sin_dueno_es_409(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'dueno'")
        .await;
    let r = crear_codigo(&app, &admin, 1).await;
    assert_eq!(r.par(), BODEGA_SIN_DUENO);
    let r = crear_codigo(&app, &admin, 9).await;
    assert_eq!(r.par(), BODEGA_NO_EXISTE);
    assert_eq!(prueba.codigos().await, [""; 0]);
    assert_eq!(prueba.bitacora_del_panel().await, [""; 0]);
}

/// Al azar y todas igual de probables: en 200 códigos, cada lugar pasa por las diez cifras, también el
/// primero por el 0, y ninguna sale mucho más que otra. Por azar fallaría 1 vez en 10 millones.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_las_doce_cifras_son_al_azar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor(CLAVE);
    let mut vistos = BTreeSet::new();
    // Veinte por administrador: no llegan al tope.
    for a in 1..=10 {
        let usuario = format!("ejemplo{a}");
        prueba.administrador(&usuario).await;
        let admin = prueba.sesion_del_panel(&usuario, a).await;
        for _ in 0..20 {
            let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
            son_doce(&codigo);
            vistos.insert(codigo);
        }
    }
    assert_eq!(vistos.len(), 200, "uno se repitió");
    let mut veces = [0; 10];
    for lugar in 0..12 {
        let cifras: Vec<u8> = vistos.iter().map(|c| c.as_bytes()[lugar] - b'0').collect();
        let distintas: BTreeSet<u8> = cifras.iter().copied().collect();
        assert_eq!(distintas.len(), 10, "lugar {lugar}: {distintas:?}");
        for cifra in cifras {
            veces[usize::from(cifra)] += 1;
        }
    }
    // De 2 400, 240 de cada una; el margen son 6 desvíos.
    assert!(
        veces.iter().all(|v| (150..=330).contains(v)),
        "no son parejas: {veces:?}"
    );
}

// --- CA-3 ---

/// A las 23:59:59 sirve y a las 24:00:00 no, según el reloj de la base. Aquí lo tiene la prueba: pregunta
/// la hora con `now()`, como todo `datos` ([`Prueba::servidor_con_reloj`]).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_vale_24_horas_exactas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor_con_reloj().await;
    prueba.son_las("2026-12-28 10:40:00").await;
    for (creado, sirve) in [
        ("2026-12-28 10:40:00", true),
        ("2026-12-27 10:40:01", true),
        ("2026-12-27 10:40:00.000001", true),
        ("2026-12-27 10:40:00", false),
        ("2026-12-27 10:39:59", false),
        ("2026-11-28 10:40:00", false),
    ] {
        prueba.codigo_puesto(DUENO, CODIGO).await;
        prueba
            .sql(&format!(
                "UPDATE codigos_de_pin SET creado_en = '{creado}-05'"
            ))
            .await;
        let r = usar(&app, del_dueno(1, CODIGO, 1)).await;
        if sirve {
            assert_eq!(r.estado, 201, "creado a las {creado}: {}", r.texto);
            assert_eq!(prueba.codigos().await, [""; 0], "usarlo lo borra");
        } else {
            assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "creado a las {creado}");
        }
    }
}

/// Lo mismo con el reloj de verdad y el código que da el panel: un minuto antes sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_el_del_panel_sirve_hasta_que_vence(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    for (hace, sirve) in [("23:59:00", true), ("24:00:00", false), ("3 days", false)] {
        let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
        prueba.creado_hace(hace).await;
        let r = usar(&app, del_dueno(1, &codigo, 1)).await;
        if sirve {
            r.token(201);
        } else {
            assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "hace {hace}");
        }
    }
    // Uno vencido no estorba al siguiente.
    let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
    usar(&app, del_dueno(1, &codigo, 1)).await.token(201);
}

/// Crear otro anula el anterior. Cambiar el PIN no lo anula: quien robó el celular y sabe el PIN lo haría.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_otro_lo_anula_y_cambiar_el_pin_no(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let abierta = prueba.abierta(DUENO, 1).await;
    let primero = las_cifras(&crear_codigo(&app, &admin, 1).await);
    let segundo = las_cifras(&crear_codigo(&app, &admin, 1).await);
    assert_ne!(primero, segundo);
    assert_eq!(prueba.codigos().await.len(), 1);
    let r = usar(&app, del_dueno(1, &primero, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);

    let r = cambiar_pin(&app, &abierta, PIN, OTRO_PIN).await;
    assert_eq!(r.par(), (204, ""));
    usar(&app, del_dueno(1, &segundo, 2)).await.token(201);
    // El PIN que valía ya no entra, y el código tampoco.
    let r = entrar_con(&app, (DUENO, OTRO_PIN), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let r = usar(&app, del_dueno(1, &segundo, 2)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
}

/// Se puede poner el mismo PIN de antes: sirve igual, y no se dice que era ese.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_puede_ser_el_mismo_pin_de_antes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _) = montar(&prueba).await;
    let abierta = prueba.abierta(DUENO, 1).await;
    prueba.codigo_puesto(DUENO, CODIGO).await;
    let r = usar(&app, con_otro_pin(del_dueno(1, CODIGO, 2), PIN)).await;
    let nueva = r.token(201);
    let campos: Vec<String> = r.json(201).as_object().unwrap().keys().cloned().collect();
    assert_eq!(campos, ["bodega", "restablecido", "rol", "token"]);
    // Es un PIN nuevo en todo lo demás: el código se gasta y las otras sesiones se cierran.
    assert_eq!(prueba.codigos().await, [""; 0]);
    let r = listar(&app, &abierta).await;
    assert_eq!(r.par(), CERRADA_POR_PIN_RESTABLECIDO);
    assert_eq!(listar(&app, &nueva).await.estado, 200);
    entrar_con(&app, (DUENO, PIN), 3, json!({}))
        .await
        .token(201);
}

/// Veinte usos a la vez, desde veinte conexiones y en diez servidores: un 201 y 19 veces 401. Vale el PIN
/// de quien ganó, y queda una sola sesión. En cada ronda se cruzan siempre: con el candado tomado a mano, uno
/// de cada servidor llega a él, y ya vio el código y le falta gastarlo. El reloj está detenido, así que nadie
/// agota su espera por lenta que sea la máquina.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_veinte_a_la_vez_y_sirve_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let servidores: Vec<Router> = (0..10).map(|_| prueba.servidor(CLAVE)).collect();
    let candados = fuera(&prueba).await;
    for ronda in 0..5 {
        prueba.sql("DELETE FROM sesiones").await;
        let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
        // Cada uno con su PIN: 702910 a 702929.
        let pin = |n: usize| format!("7029{}", 10 + n);
        let mut reloj = RelojDetenido::nuevo();
        let mut candado = candados.begin().await.unwrap();
        sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
            .execute(&mut *candado)
            .await
            .unwrap();
        let juntos: Vec<_> = (0..20)
            .map(|n| {
                let app = desde_otra(&servidores[n % 10], n);
                let cuerpo = con_otro_pin(del_dueno(1, &codigo, 1 + n as u32), &pin(n));
                tokio::spawn(async move { usar(&app, cuerpo).await })
            })
            .collect();
        let cruzados = reloj.se_detienen(&prueba, 10, &juntos).await;
        candado.rollback().await.unwrap();
        let respuestas = reloj.hasta_el_ultimo(&prueba, juntos).await;
        assert!(
            cruzados,
            "ronda {ronda}: alguno terminó sin llegar al candado"
        );
        let mut ganadores = Vec::new();
        for (n, r) in respuestas.iter().enumerate() {
            if r.estado == 201 {
                ganadores.push(n);
            } else {
                assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "ronda {ronda}, pedido {n}");
            }
        }
        let [gana] = ganadores[..] else {
            panic!("ronda {ronda}: sirvió a {ganadores:?}");
        };
        let abiertas = prueba.sin_cerrar().await;
        assert_eq!(abiertas, [1 + gana as u32], "ronda {ronda}");
        let token = respuestas[gana].token(201);
        assert_eq!(listar(&app, &token).await.estado, 200, "ronda {ronda}");
        // Uno que perdió dejaría su PIN.
        let pierde = pin((gana + 1) % 20);
        let r = entrar_con(&app, (DUENO, &pierde), 1, json!({})).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "ronda {ronda}");
        let suyo = pin(gana);
        entrar_con(&app, (DUENO, &suyo), 1, json!({}))
            .await
            .token(201);
    }
}

/// Todo o nada: si la base falla a mitad, el código sigue sirviendo, el PIN es el de antes y nadie quedó
/// afuera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_si_la_base_falla_no_se_gasta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let abierta = prueba.abierta(DUENO, 1).await;
    let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
    let antes = prueba.foto_sin_intentos().await;
    for (tabla, al_cambiar) in [
        ("usuarios", true),
        ("sesiones", true),
        ("sesiones", false),
        ("bitacora", false),
    ] {
        if al_cambiar {
            romper_cambios(&prueba, tabla).await;
        } else {
            romper(&prueba, tabla).await;
        }
        let r = usar(&app, del_dueno(1, &codigo, 2)).await;
        assert_eq!(r.par(), NO_DISPONIBLE, "{tabla}, {al_cambiar}");
        reparar(&prueba, tabla).await;
        assert_eq!(prueba.foto_sin_intentos().await, antes, "{tabla}");
    }
    assert_eq!(listar(&app, &abierta).await.estado, 200);
    usar(&app, del_dueno(1, &codigo, 2)).await.token(201);
}

// --- CA-4 ---

/// Sin cuenta, sin código, errado, de otra persona, de un vendedor, vencido, usado o que no son 12 cifras:
/// el mismo 401, letra por letra. Nada cambia, y cada uno cuenta una vez, solo en la conexión.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_todo_lo_que_no_sirve_es_el_mismo_401(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    for n in 2..=4 {
        prueba.con_dueno(n).await;
    }
    // La 1 tiene el suyo; la 2, ninguno; la 3 ya usó el suyo; el de la 4 venció; el dueño de la 6 no está.
    prueba.codigo_puesto(&celular_de(4), CODIGO).await;
    prueba.creado_hace("24 hours").await;
    prueba.con_dueno(6).await;
    prueba.codigo_puesto(&celular_de(6), CODIGO).await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE celular = '900000006'")
        .await;
    let usado = las_cifras(&crear_codigo(&app, &admin, 3).await);
    usar(&app, del_dueno(3, &usado, 3)).await.token(201);
    let bueno = las_cifras(&crear_codigo(&app, &admin, 1).await);
    let otro = format!(
        "{}{}",
        &bueno[..11],
        if bueno.ends_with('1') { 2 } else { 1 }
    );
    let con_espacios = format!("{} {} {}", &bueno[..4], &bueno[4..8], &bueno[8..]);
    // En cifras de ancho completo y en las del árabe: no son 0 a 9.
    let anchas: String = bueno
        .chars()
        .map(|c| char::from_u32(c as u32 - 0x30 + 0xFF10).unwrap())
        .collect();
    let arabes: String = bueno
        .chars()
        .map(|c| char::from_u32(c as u32 - 0x30 + 0x0660).unwrap())
        .collect();
    let casos = [
        ("sin cuenta", "900000099", CODIGO),
        ("sin cuenta, con el de otro", "900000099", &*bueno),
        ("sin código", "900000002", CODIGO),
        ("con el de otra bodega", "900000002", &bueno),
        ("errado en la última", DUENO, &otro),
        ("el del dueño, desde un vendedor", VENDEDOR, &bueno),
        ("usado", "900000003", &usado),
        ("vencido", "900000004", CODIGO),
        ("de quien ya no está", "900000006", CODIGO),
        ("vacío", DUENO, ""),
        ("once cifras", DUENO, &bueno[..11]),
        ("trece", DUENO, &format!("{bueno}0")),
        ("con espacios", DUENO, &con_espacios),
        ("un espacio al final", DUENO, &format!("{bueno} ")),
        ("con guiones", DUENO, &con_espacios.replace(' ', "-")),
        ("de ancho completo", DUENO, &anchas),
        ("en cifras del árabe", DUENO, &arabes),
        ("letras", DUENO, "abcdefghijkl"),
        ("muy largo", DUENO, &"1".repeat(5_000)),
        ("con un carácter nulo", DUENO, "12345678901\0"),
    ];
    prueba.olvidar_intentos().await;
    let antes = prueba.foto_sin_intentos().await;
    for (van, (caso, celular, codigo)) in (1..).zip(casos) {
        let r = usar(&app, con_codigo(celular, codigo, PIN_NUEVO, 1)).await;
        assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "{caso}");
        prueba.quedan_contados(van).await;
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    // Todos en la misma cuenta: la de la conexión.
    let cuentas = "SELECT count(*)::text FROM intentos_ingreso WHERE cardinality(fallos) > 0";
    assert_eq!(prueba.filas(cuentas).await, ["1"]);
    // El bueno sigue sirviendo.
    usar(&app, del_dueno(1, &bueno, 1)).await.token(201);
}

/// Primero lo que no se entiende, y después celular, forma del PIN y PIN fácil. No llegan a mirar el código:
/// ni cuentan ni lo gastan, y con el código errado dicen lo mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_lo_que_no_sirve_va_antes_y_no_cuenta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let bueno = las_cifras(&crear_codigo(&app, &admin, 1).await);
    prueba.olvidar_intentos().await;
    let antes = prueba.foto(None).await;
    for codigo in [&*bueno, CODIGO] {
        let bien = del_dueno(1, codigo, 1);
        let sin = |campo: &str| {
            let mut cuerpo = bien.clone();
            cuerpo.as_object_mut().unwrap().remove(campo);
            cuerpo
        };
        let mut casos = vec![
            (
                con(bien.clone(), "codigo", 123_456_789_012_i64),
                PEDIDO_INVALIDO,
            ),
            (con(bien.clone(), "codigo", Value::Null), PEDIDO_INVALIDO),
            (con(bien.clone(), "nuevo", 702_945), PEDIDO_INVALIDO),
            (con(bien.clone(), "dispositivo", "uno"), PEDIDO_INVALIDO),
        ];
        for campo in ["celular", "codigo", "nuevo", "dispositivo"] {
            casos.push((sin(campo), PEDIDO_INVALIDO));
        }
        for (celular, nuevo, esperado) in [
            // En orden: el celular va antes que el PIN, y la forma, antes que lo fácil.
            ("12345", "12345", CELULAR_INVALIDO),
            ("800000001", PIN_NUEVO, CELULAR_INVALIDO),
            ("", PIN_NUEVO, CELULAR_INVALIDO),
            (DUENO, "12345", PIN_INVALIDO),
            (DUENO, "7029456", PIN_INVALIDO),
            (DUENO, "70294a", PIN_INVALIDO),
            (DUENO, "", PIN_INVALIDO),
            (DUENO, "123456", PIN_FACIL),
            (DUENO, "777777", PIN_FACIL),
            // Las últimas 6 cifras de su celular.
            (DUENO, "000001", PIN_FACIL),
        ] {
            casos.push((con_codigo(celular, codigo, nuevo, 1), esperado));
        }
        for (cuerpo, esperado) in casos {
            let r = usar(&app, cuerpo.clone()).await;
            assert_eq!(r.par(), esperado, "{cuerpo}");
        }
    }
    assert_eq!(prueba.foto(None).await, antes);
    // El celular, escrito como sea.
    let cuerpo = con(del_dueno(1, &bueno, 1), "celular", " +51 900-000-001 ");
    usar(&app, cuerpo).await.token(201);
}

/// Si la base no contesta: 503, y no un 401 que haría creer que el código no sirve.
#[tokio::test]
async fn ca_04_sin_base_es_503() {
    let app = sin_base();
    let r = usar(&app, del_dueno(1, CODIGO, 1)).await;
    assert_eq!(r.par(), NO_DISPONIBLE);
    let admin = "a".repeat(64);
    let r = crear_codigo(&app, &admin, 1).await;
    assert_eq!(r.par(), NO_DISPONIBLE);
    let r = liberar(&app, &admin, 1).await;
    assert_eq!(r.par(), NO_DISPONIBLE);
}

// --- CA-12 ---

/// Cada código queda anotado una vez, con su bodega y su persona. En la bitácora de la bodega, nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_crear_deja_su_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    prueba.con_dueno(2).await;
    for n in [1, 2, 1] {
        crear_codigo(&app, &admin, n).await.json(201);
    }
    let filas = "SELECT concat_ws('|', a.usuario, b.accion, right(b.bodega_id::text, 4), u.celular,
                                  coalesce(b.antes::text, '-'), coalesce(b.despues::text, '-'))
                   FROM bitacora_admin b JOIN administradores a ON a.id = b.administrador_id
                   LEFT JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.objeto
                  ORDER BY b.ctid";
    assert_eq!(
        prueba.filas(filas).await,
        [
            "ejemplo|codigo_de_pin_creado|0001|900000001|-|-",
            "ejemplo|codigo_de_pin_creado|0002|900000002|-|-",
            "ejemplo|codigo_de_pin_creado|0001|900000001|-|-",
        ]
    );
    let de_las_bodegas = "SELECT accion FROM bitacora";
    assert_eq!(prueba.filas(de_las_bodegas).await, [""; 0]);
}

/// El 21 en 24 horas da 429, sean de la bodega que sean, y no toca el último. El tope es de cada
/// administrador, y no frena lo demás del panel. Pasado el día, otra vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_codigo_21_del_dia_es_429(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    for n in 2..=3 {
        prueba.con_dueno(n).await;
    }
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE celular = '900000003'")
        .await;
    prueba.administrador(OTRO).await;
    let otro = prueba.sesion_del_panel(OTRO, 2).await;
    // Un 404 o un 409 se devuelve: van más de 20 de cada uno.
    for _ in 0..21 {
        let r = crear_codigo(&app, &admin, 9).await;
        assert_eq!(r.par(), BODEGA_NO_EXISTE);
        let r = crear_codigo(&app, &admin, 3).await;
        assert_eq!(r.par(), BODEGA_SIN_DUENO);
    }
    crear_codigo(&app, &admin, 1).await.json(201);
    prueba.pasan("1 hour").await;
    let mut ultimo = String::new();
    for n in 1..20 {
        ultimo = las_cifras(&crear_codigo(&app, &admin, 1 + n % 2).await);
    }
    let antes = prueba.foto_sin_intentos().await;
    for _ in 0..2 {
        let espera = crear_codigo(&app, &admin, 2)
            .await
            .espera(DEMASIADOS_CODIGOS);
        // Lo que falta para que el primero cumpla su día. El minuto de menos es para máquinas lentas.
        let falta = 23 * 60 * 60;
        assert!((falta - 60..=falta).contains(&espera), "{espera}");
    }
    // Rechazar no cambia nada, salvo cuándo se usó la sesión.
    let sin_uso = |foto: Vec<String>| {
        let no_es = |fila: &String| !fila.starts_with("sesiones_admin ");
        foto.into_iter().filter(no_es).collect::<Vec<_>>()
    };
    let ahora = prueba.foto_sin_intentos().await;
    assert_eq!(sin_uso(ahora), sin_uso(antes));
    // El 429 va al final: lo que no existe y lo que no tiene dueño lo siguen diciendo.
    let r = crear_codigo(&app, &admin, 9).await;
    assert_eq!(r.par(), BODEGA_NO_EXISTE);
    let r = crear_codigo(&app, &admin, 3).await;
    assert_eq!(r.par(), BODEGA_SIN_DUENO);
    // Lo demás del panel sigue, y otro administrador también. El último código sirve.
    ver_bodega(&app, &admin, 1).await.json(200);
    usar(&app, del_dueno(2, &ultimo, 2)).await.token(201);
    crear_codigo(&app, &otro, 1).await.json(201);
    liberar(&app, &admin, 1).await.json(200);

    prueba.pasan("23 hours").await;
    crear_codigo(&app, &admin, 2).await.json(201);
    crear_codigo(&app, &admin, 2)
        .await
        .espera(DEMASIADOS_CODIGOS);
}

/// Treinta a la vez, en seis servidores: salen 20.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_treinta_a_la_vez_y_salen_veinte(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, admin) = montar(&prueba).await;
    let servidores: Vec<Router> = (0..6).map(|_| prueba.servidor(CLAVE)).collect();
    let mut juntos = JoinSet::new();
    for n in 0..30 {
        let (app, admin) = (servidores[n % 6].clone(), admin.clone());
        juntos.spawn(async move {
            loop {
                let r = crear_codigo(&app, &admin, 1).await;
                // En una máquina muy cargada, alguno puede agotar su turno: 503 dice que pruebe de nuevo.
                if r.par() != NO_DISPONIBLE {
                    return r;
                }
            }
        });
    }
    let mut creados = 0;
    for r in juntos.join_all().await {
        if r.estado == 201 {
            creados += 1;
        } else {
            r.espera(DEMASIADOS_CODIGOS);
        }
    }
    assert_eq!(creados, 20);
    let anotados = "SELECT accion || '|' || count(*) FROM bitacora_admin GROUP BY accion";
    assert_eq!(prueba.filas(anotados).await, ["codigo_de_pin_creado|20"]);
}

// --- CA-13 ---

/// El orden de las dos rutas del panel: que se entienda, la sesión, y después la bodega. Todo sale con
/// `no-store`, también los errores.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_el_orden_en_el_panel(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let dueno = prueba.abierta(DUENO, 1).await;
    let antes = prueba.foto_sin_intentos().await;
    for (metodo, ruta) in [("POST", "codigos-de-pin"), ("PUT", "liberacion")] {
        let mal_escrita = format!("{DEL_PANEL}bodegas/uno/{ruta}");
        let no_existe = format!("{}/{ruta}", ruta_bodega(9));
        let esta = format!("{}/{ruta}", ruta_bodega(1));
        let (admin, dueno) = (Some(&*admin), Some(&*dueno));
        for (ruta, token, esperado) in [
            (&mal_escrita, None, PEDIDO_INVALIDO),
            (&mal_escrita, admin, PEDIDO_INVALIDO),
            (&no_existe, None, SIN_SESION_DEL_PANEL),
            (&esta, None, SIN_SESION_DEL_PANEL),
            (&esta, dueno, SIN_SESION_DEL_PANEL),
            (&no_existe, admin, BODEGA_NO_EXISTE),
        ] {
            let (r, cabeceras) = pedir_con_cabeceras(&app, metodo, ruta, token, None).await;
            assert_eq!(r.par(), esperado, "{metodo} {ruta}, con sesión: {token:?}");
            assert_eq!(cabeceras["cache-control"], "no-store", "{metodo} {ruta}");
        }
    }
    // El 404 anota cuándo se usó la sesión.
    let sin_uso = |mut foto: Vec<String>| {
        foto.retain(|fila| !fila.starts_with("sesiones_admin "));
        foto
    };
    assert_eq!(sin_uso(prueba.foto_sin_intentos().await), sin_uso(antes));
    for (metodo, ruta, estado) in [
        ("POST", ruta_codigos(1), 201),
        ("PUT", ruta_liberacion(1), 200),
    ] {
        let (r, cabeceras) = pedir_con_cabeceras(&app, metodo, &ruta, Some(&admin), None).await;
        assert_eq!(r.estado, estado, "{metodo} {ruta}: {}", r.texto);
        assert_eq!(cabeceras["cache-control"], "no-store", "{metodo} {ruta}");
        // Ninguna otra página los puede leer.
        assert!(!cabeceras.contains_key("access-control-allow-origin"));
    }
}

/// No llevan cuerpo: sin él o con `{}` valen, y cualquier otra cosa da 400, con sesión o sin ella, sin
/// cambiar nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_el_cuerpo_en_el_panel(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let rutas = [
        ("POST", ruta_codigos(1), 201),
        ("PUT", ruta_liberacion(1), 200),
    ];
    let pedir = async |metodo: &str, ruta: &str, token: Option<&str>, cuerpo: Option<&str>| {
        let cuerpo = cuerpo.map(str::to_owned);
        pedir_con_cabeceras(&app, metodo, ruta, token, cuerpo)
            .await
            .0
    };
    for (metodo, ruta, _) in &rutas {
        for malo in [
            r#"{"bodega_id":"0b0de6a0-0000-4000-8000-000000000002"}"#,
            r#"{"celular":"900000002"}"#,
            "[]",
            "null",
            "7",
            "\"\"",
            "{",
            "{}{}",
            "hola",
        ] {
            for token in [None, Some(&*admin)] {
                let r = pedir(metodo, ruta, token, Some(malo)).await;
                assert_eq!(r.par(), PEDIDO_INVALIDO, "{metodo} {ruta} {malo}");
            }
        }
    }
    assert_eq!(prueba.codigos().await, [""; 0]);
    assert_eq!(prueba.personas(1).await, ["900000001|dueno|t"]);
    assert_eq!(prueba.bitacora_del_panel().await, [""; 0]);
    for (metodo, ruta, estado) in &rutas {
        for bueno in [None, Some("{}"), Some(" { } ")] {
            let r = pedir(metodo, ruta, None, bueno).await;
            assert_eq!(r.par(), SIN_SESION_DEL_PANEL, "{metodo} {ruta} {bueno:?}");
            let r = pedir(metodo, ruta, Some(&admin), bueno).await;
            assert_eq!(r.estado, *estado, "{metodo} {ruta} {bueno:?}: {}", r.texto);
        }
    }
}

/// Con la sesión cerrada mientras esperaba su turno, ni se crea un código ni se libera nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_cerrada_mientras_esperaba_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, primera) = montar(&prueba).await;
    prueba.con_dueno(2).await;
    let candados = fuera(&prueba).await;
    let sola =
        "SELECT id FROM bodegas WHERE id = '0b0de6a0-0000-4000-8000-000000000001' FOR UPDATE";
    for (n, (metodo, ruta)) in (2..).zip([("POST", ruta_codigos(2)), ("PUT", ruta_liberacion(2))]) {
        let segunda = prueba.sesion_del_panel(EJEMPLO, n).await;
        prueba.sin_mirar(&segunda).await;
        // El primer pedido ocupa el turno del administrador, detenido en la base.
        let mut candado = candados.begin().await.unwrap();
        sqlx::raw_sql(sola).execute(&mut *candado).await.unwrap();
        let ocupa = {
            let (app, token) = (app.clone(), primera.clone());
            // Un día que no será: al soltarlo no cambia nada.
            let datos = datos_de_activacion("negocio", 1, 0, "2020-01-01");
            [tokio::spawn(async move {
                activar(&app, &token, (1, n), datos).await
            })]
        };
        let mut llego = false;
        // Cada vuelta espera un segundo: en una máquina cargada puede no alcanzar.
        while !llego && !ocupa[0].is_finished() {
            llego = esperan(&prueba, "mb_plataforma", 1, &ocupa).await;
        }
        assert!(llego, "{ruta}: nadie ocupó el turno");
        let espera = {
            let (app, token, ruta) = (app.clone(), segunda.clone(), ruta.clone());
            tokio::spawn(async move { pedir(&app, metodo, &ruta, Some(&token), None).await })
        };
        prueba.la_miraron(&segunda).await;
        assert!(!espera.is_finished(), "{ruta}: no esperó su turno");
        prueba.sesion_con(&segunda, "cerrada_en = now()").await;
        candado.rollback().await.unwrap();

        assert_eq!(espera.await.unwrap().par(), SIN_SESION_DEL_PANEL, "{ruta}");
        let [ocupa] = ocupa;
        assert_eq!(ocupa.await.unwrap().par(), BODEGA_CAMBIADA, "{ruta}");
    }
    assert_eq!(prueba.codigos().await, [""; 0]);
    assert_eq!(prueba.personas(2).await, ["900000002|dueno|t"]);
    assert_eq!(prueba.bitacora_del_panel().await, [""; 0]);
}
