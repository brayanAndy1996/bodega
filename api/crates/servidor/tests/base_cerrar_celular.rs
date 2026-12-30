//! El dueño ve sus celulares y cierra uno, y el cerrado sabe por qué (spec 013, CA-6 a CA-8, CA-12,
//! CA-13, CA-15 y CA-16). Los textos y las reglas son los de `contrato/valores.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use axum::Router;
use comun::panel::{DEL_PANEL, SIN_SESION_DEL_PANEL};
use comun::vendedores::SIN_VENDEDORES_POR_EL_PLAN;
use comun::*;
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_PIN: &str = "480219";
const PLAZO: Duration = Duration::from_secs(3);

/// La lista de esos celulares del dueño, vista desde el 1.
fn lista(ahora: i64, cuales: &[u32]) -> Value {
    let filas = cuales.iter();
    let filas: Vec<_> = filas
        .map(|&n| la_del_dueno(n, ahora).en_lista(n == 1))
        .collect();
    json!({ "celulares": filas, "tope": 5 })
}

fn cerrando(token: &str, n: u32) -> Mandado {
    let ruta = ruta_celular(&sesion_id(n));
    ("DELETE", ruta, Some(token.to_owned()), None)
}

async fn fuera(prueba: &Prueba) -> PgPool {
    PgPool::connect(&prueba.url("mb_migra")).await.unwrap()
}

/// Vuelve a abrir todas las sesiones, como si nadie las hubiera cerrado.
async fn reabrir(prueba: &Prueba) {
    prueba
        .sql("UPDATE sesiones SET cerrada_en = NULL, motivo_cierre = NULL, conocido = true")
        .await;
}

// --- CA-6 ---

/// Seis celulares a la vez, que es lo que queda cuando el plan baja: el 2 lo usan dos personas con
/// tres sesiones, el 3 y el 4 empatan en el uso, y el 5 y el 6, en todo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_la_lista_dice_lo_que_hay_en_su_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba
        .sql("UPDATE usuarios SET nombre = 'María' WHERE rol = 'vendedor'")
        .await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ahora = reloj();
    let abierta =
        |n: u32, celular, aparato, modelo: Option<&str>, dias: i64, minutos: i64| Abierta {
            n,
            celular,
            aparato,
            modelo: modelo.map(str::to_owned),
            entro: ahora - dias * DIA,
            usado: ahora - minutos * MINUTO,
        };
    let mio = abierta(11, CELULAR, 1, Some("Samsung SM-A145M"), 9, 9);
    let mas_nueva = abierta(12, CELULAR, 2, None, 2, 7);
    let del_3 = abierta(13, CELULAR, 3, Some("Redmi 23053RN02A"), 8, 3);
    let del_4 = abierta(14, VENDEDOR, 4, Some("Motorola moto g54"), 7, 3);
    let del_5 = abierta(15, CELULAR, 5, Some("OPPO A17"), 6, 4);
    let del_6 = abierta(16, CELULAR, 6, Some("OPPO A17"), 6, 4);
    let token = prueba.abrir(&mio).await;
    for otra in [
        &del_6,
        &del_5,
        &del_3,
        &del_4,
        &mas_nueva,
        // Las otras dos del 2: la más usada no es la más nueva.
        &abierta(17, CELULAR, 2, Some("Nombre viejo"), 30, 1),
        &abierta(18, VENDEDOR, 2, Some("Nombre del medio"), 3, 5),
        // En la bodega de al lado, con el mismo `dispositivo`.
        &abierta(19, OTRO_CELULAR, 2, Some("Nombre ajeno"), 1, 0),
        &abierta(20, OTRO_CELULAR, 8, Some("Nombre ajeno"), 1, 0),
    ] {
        prueba.abrir(otra).await;
    }
    let del_2 = Abierta {
        usado: ahora - MINUTO,
        ..mas_nueva
    };
    let celulares = [
        mio.en_lista(true),
        del_2.en_lista(false),
        // Dice quién es si entró un vendedor (spec 023). En el 2, la sesión más nueva es del dueño.
        con(del_4.en_lista(false), "persona", "María"),
        del_3.en_lista(false),
        del_5.en_lista(false),
        del_6.en_lista(false),
    ];
    let app = prueba.servidor(CLAVE);
    for (plan, tope) in [("negocio", 5), ("basico", 1)] {
        prueba
            .sql(&format!("UPDATE bodegas SET plan = '{plan}'"))
            .await;
        // Comparar el cuerpo entero dice también que no trae nada más: ni token, ni número, ni
        // `dispositivo`.
        let r = ver_celulares(&app, &token).await;
        assert_eq!(
            r.json(200),
            json!({ "celulares": celulares, "tope": tope }),
            "{plan}"
        );
    }
}

/// El `id`, el modelo y las horas salen solo de las sesiones que sirven, aunque haya otras más nuevas:
/// una de la que se salió, una vencida y una de quien ya no está.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_el_id_es_de_una_sesion_que_sirve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 2).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let mas_nueva = |n: u32, celular| Abierta {
        n,
        celular,
        aparato: 2,
        modelo: Some("Nombre que no sirve".to_owned()),
        entro: ahora - DIA,
        usado: ahora,
    };
    let salio = prueba.abrir(&mas_nueva(20, CELULAR)).await;
    assert_eq!(salir(&app, &salio).await.estado, 204);
    prueba.abrir(&mas_nueva(21, CELULAR)).await;
    prueba.abrir(&mas_nueva(22, VENDEDOR)).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET usada_en = now() - interval '90 days' WHERE id = '{}';
             UPDATE usuarios SET activo = false WHERE rol = 'vendedor'",
            sesion_id(21)
        ))
        .await;
    let r = ver_celulares(&app, &tokens[0]).await;
    assert_eq!(r.json(200), lista(ahora, &[1, 2]));
}

/// 400, 401 y 403, en ese orden, y antes de mirar si ese celular existe. Nada cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_ca_07_un_vendedor_no_ve_ni_cierra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 2).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let suya = Abierta {
        celular: VENDEDOR,
        ..la_del_dueno(3, ahora)
    };
    let suya = prueba.abrir(&suya).await;
    let antes = prueba.foto(None).await;

    assert_eq!(ver_celulares(&app, &suya).await.par(), SOLO_DUENO);
    for n in [1, 3, 99] {
        let r = cerrar_celular(&app, &suya, &sesion_id(n)).await;
        assert_eq!(r.par(), SOLO_DUENO, "{n}");
    }
    let inventado = "f".repeat(64);
    assert_eq!(ver_celulares(&app, &inventado).await.par(), SESION_CERRADA);
    let r = cerrar_celular(&app, &inventado, &sesion_id(1)).await;
    assert_eq!(r.par(), SESION_CERRADA);
    for token in [&suya, &inventado, &tokens[0]] {
        for mal in ["1", "el-de-la-tienda", &sesion_id(1)[..35]] {
            let r = cerrar_celular(&app, token, mal).await;
            assert_eq!(r.par(), PEDIDO_INVALIDO, "{mal}");
        }
    }
    assert_eq!(prueba.foto(None).await, antes);
}

// --- CA-7 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cerrar_saca_a_todos_los_de_ese_celular(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 4).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let mut del_3 = vec![tokens[2].clone()];
    for (n, celular) in [(20, VENDEDOR), (21, CELULAR)] {
        let otra = Abierta {
            n,
            celular,
            entro: ahora - 10 * DIA,
            ..la_del_dueno(3, ahora)
        };
        del_3.push(prueba.abrir(&otra).await);
    }
    let r = ver_celulares(&app, &tokens[0]).await;
    assert_eq!(r.json(200), lista(ahora, &[1, 2, 3, 4]));

    let quedan = lista(ahora, &[1, 2, 4]);
    let r = cerrar_celular(&app, &tokens[0], &sesion_id(3)).await;
    assert_eq!(r.json(200), quedan);
    for token in &del_3 {
        for r in [
            listar(&app, token).await,
            ver_celulares(&app, token).await,
            cerrar_celular(&app, token, &sesion_id(1)).await,
            cambiar_pin(&app, token, PIN, OTRO_PIN).await,
            salir(&app, token).await,
        ] {
            assert_eq!(r.par(), CERRADA_POR_EL_DUENO);
        }
    }
    let anotado = [format!("celular_cerrado|{CELULAR}|{}|1", sesion_id(3))];
    assert_eq!(prueba.acciones(0).await, anotado);
    let foto = prueba.foto(None).await;

    // Repetirlo, también con otra de sus sesiones, contesta lo mismo y no cambia nada.
    for n in [3, 3, 20, 21] {
        let r = cerrar_celular(&app, &tokens[0], &sesion_id(n)).await;
        assert_eq!(r.json(200), quedan, "{n}");
    }
    assert_eq!(prueba.foto(None).await, foto);
    for n in [1, 2, 4] {
        assert_eq!(listar(&app, &tokens[n - 1]).await.par(), SIN_PRODUCTOS);
    }
}

/// Se cierran también la vencida y la de quien ya no está: si no, revivirían al activarlo. De un celular
/// que no estaba abierto no queda anotado nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cierra_hasta_las_vencidas_y_las_de_inactivos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 2).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let mut otras = Vec::new();
    for (n, celular, aparato, usado) in [
        // En el 2, que está abierto: una vencida del dueño y una del vendedor.
        (20, CELULAR, 2, ahora - 100 * DIA),
        (21, VENDEDOR, 2, ahora - MINUTO),
        // Estos ya no están abiertos: solo una vencida, y solo una del vendedor.
        (30, CELULAR, 3, ahora - 100 * DIA),
        (40, VENDEDOR, 4, ahora - MINUTO),
    ] {
        let otra = Abierta {
            n,
            celular,
            aparato,
            modelo: None,
            entro: ahora - 101 * DIA,
            usado,
        };
        otras.push(prueba.abrir(&otra).await);
    }
    let activo = async |activo: bool| {
        let orden = format!("UPDATE usuarios SET activo = {activo} WHERE rol = 'vendedor'");
        prueba.sql(&orden).await;
    };
    activo(false).await;

    // Con el `id` de la vencida: nombra al celular igual que cualquier otra.
    for n in [20, 30, 40] {
        let r = cerrar_celular(&app, &tokens[0], &sesion_id(n)).await;
        assert_eq!(r.json(200), lista(ahora, &[1]), "{n}");
    }
    assert_eq!(
        prueba.motivos().await,
        [
            "1|-",
            "2|cerrado_por_el_dueno",
            "2|cerrado_por_el_dueno",
            "2|cerrado_por_el_dueno",
            "3|cerrado_por_el_dueno",
            "4|cerrado_por_el_dueno",
        ]
    );
    let anotado = [format!("celular_cerrado|{CELULAR}|{}|1", sesion_id(20))];
    assert_eq!(prueba.acciones(0).await, anotado);

    // Quien no está activo no sabe por qué; al volver, su sesión no revive y se lo dice. En la que
    // había vencido manda el motivo guardado.
    for (n, esperado) in [
        (0, CERRADA_POR_EL_DUENO),
        (1, SESION_CERRADA),
        (2, CERRADA_POR_EL_DUENO),
        (3, SESION_CERRADA),
    ] {
        assert_eq!(listar(&app, &otras[n]).await.par(), esperado, "{n}");
    }
    activo(true).await;
    for token in otras.iter().chain([&tokens[1]]) {
        assert_eq!(listar(&app, token).await.par(), CERRADA_POR_EL_DUENO);
    }
    assert_eq!(prueba.sin_cerrar().await, [1]);
}

/// La pantalla del dueño es de antes: el celular volvió a entrar y su `id` es otro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_el_id_de_antes_tambien_se_cierra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    // Una vez con la sesión de antes abierta y otra con esa ya cerrada.
    for ronda in 0..2 {
        let nuevo = entrar(&app, CELULAR, 2, json!({})).await.token(201);
        let vistas = prueba.acciones(0).await.len();
        let r = cerrar_celular(&app, &tokens[0], &sesion_id(2)).await;
        assert_eq!(cuales(&r.json(200)["celulares"]), [sesion_id(1)]);
        for token in [&nuevo, &tokens[1]] {
            assert_eq!(listar(&app, token).await.par(), CERRADA_POR_EL_DUENO);
        }
        assert_eq!(
            prueba.acciones(vistas).await,
            [format!("celular_cerrado|{CELULAR}|{}|1", sesion_id(2))],
            "ronda {ronda}"
        );
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_uno_ajeno_y_uno_que_no_existe_son_iguales(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 2).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    // Hasta con el mismo `dispositivo` que uno de aquí.
    let ajena = Abierta {
        n: 30,
        celular: OTRO_CELULAR,
        ..la_del_dueno(2, ahora)
    };
    let ajeno = prueba.abrir(&ajena).await;
    let antes = prueba.foto(None).await;
    for id in [
        sesion_id(30),
        sesion_id(99),
        aparato(2),
        BODEGA.to_owned(),
        "00000000-0000-0000-0000-000000000000".to_owned(),
    ] {
        let r = cerrar_celular(&app, &tokens[0], &id).await;
        assert_eq!(r.par(), CELULAR_NO_EXISTE, "{id}");
    }
    assert_eq!(prueba.foto(None).await, antes);
    // Y desde la otra bodega, al revés.
    let r = cerrar_celular(&app, &ajeno, &sesion_id(1)).await;
    assert_eq!(r.par(), CELULAR_NO_EXISTE);
    cerrar_celular(&app, &tokens[0], &sesion_id(2))
        .await
        .json(200);
    assert_eq!(listar(&app, &ajeno).await.par(), SIN_PRODUCTOS);
}

/// Uno que salió solo ya no estaba abierto: 200, sin anotar nada y sin cambiar cuándo ni por qué se
/// cerró. Solo queda la hora en que el dueño le quitó el acceso (spec 014).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_uno_que_ya_habia_salido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 3).await;
    assert_eq!(salir(&app, &tokens[1]).await.estado, 204);
    let suya = format!(
        "SELECT concat_ws('|', motivo_cierre, cerrada_en, apartada_en IS NOT NULL)
           FROM sesiones WHERE id = '{}'",
        sesion_id(2)
    );
    let al_salir = prueba.filas(&suya).await.remove(0);
    let (cierre, apartada) = al_salir.rsplit_once('|').unwrap();
    assert!(cierre.starts_with("salir|2"), "{cierre}");
    assert_eq!(apartada, "f");
    let antes = prueba.foto(None).await;
    let r = cerrar_celular(&app, &tokens[0], &sesion_id(2)).await;
    assert_eq!(r.json(200), lista(ahora, &[1, 3]));
    assert_eq!(prueba.filas(&suya).await, [format!("{cierre}|t")]);
    // Sin esa hora, nada más cambió en toda la base.
    let apartadas = "WITH q AS (UPDATE sesiones SET apartada_en = NULL
                                 WHERE apartada_en IS NOT NULL RETURNING id)
                     SELECT id::text FROM q";
    assert_eq!(prueba.filas(apartadas).await, [sesion_id(2)]);
    assert_eq!(prueba.foto(None).await, antes);
    assert_eq!(listar(&app, &tokens[1]).await.par(), SESION_CERRADA);
}

/// El dueño puede cerrar el suyo: contesta los que quedan, y el pedido siguiente ya no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_dueno_cierra_el_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 2).await;
    let r = cerrar_celular(&app, &tokens[0], &sesion_id(1)).await;
    let queda = la_del_dueno(2, ahora).en_lista(false);
    assert_eq!(r.json(200), json!({ "celulares": [queda], "tope": 5 }));
    let r = cerrar_celular(&app, &tokens[0], &sesion_id(2)).await;
    assert_eq!(r.par(), CERRADA_POR_EL_DUENO);
    assert_eq!(prueba.sin_cerrar().await, [2]);
}

// --- CA-8 ---

/// A cierra a B mientras B cierra a A, cien rondas, en dos servidores que comparten la base.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_dos_que_se_cierran_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    let (servidores, fuera) = ([app, prueba.servidor(CLAVE)], fuera(&prueba).await);
    let mut cruzadas = 0;
    for ronda in 0..100 {
        reabrir(&prueba).await;
        let vistas = prueba.acciones(0).await.len();
        let dos = vec![cerrando(&tokens[0], 2), cerrando(&tokens[1], 1)];
        let (respuestas, cruzada) = cruzar(&prueba, &fuera, &servidores, dos, 2).await;
        cruzadas += usize::from(cruzada);
        let gano = respuestas.iter().position(|r| r.estado == 200).unwrap();
        let (gana, pierde) = (&respuestas[gano], &respuestas[1 - gano]);
        assert_eq!(pierde.par(), CERRADA_POR_EL_DUENO, "ronda {ronda}");
        let queda = u32::try_from(gano).unwrap() + 1;
        let celulares = &gana.json(200)["celulares"];
        assert_eq!(cuales(celulares), [sesion_id(queda)], "ronda {ronda}");
        assert_eq!(celulares[0]["este"], true);
        assert_eq!(prueba.sin_cerrar().await, [queda], "ronda {ronda}");
        assert_eq!(prueba.acciones(vistas).await.len(), 1, "ronda {ronda}");
    }
    assert!(cruzadas >= 50, "solo {cruzadas} rondas se cruzaron");
}

/// Lo mismo mientras otro entra y A cambia el PIN: nadie se traba con nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_mezclado_con_ingresos_y_cambios_de_pin(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 4).await;
    let mut servidores = vec![app];
    servidores.extend((1..4).map(|_| prueba.servidor(CLAVE)));
    let fuera = fuera(&prueba).await;
    for ronda in 0..60 {
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}';
                 DELETE FROM sesiones WHERE right(dispositivo::text, 12)::bigint > 4"
            ))
            .await;
        reabrir(&prueba).await;
        let entra = |n: u32, cerrar: Option<String>| -> Mandado {
            let cuerpo = con(ingreso(CELULAR, PIN), "dispositivo", aparato(n));
            let cuerpo = con(cuerpo, "cerrar", cerrar);
            ("POST", "/v1/sesiones".to_owned(), None, Some(cuerpo))
        };
        let mut mezcla = vec![
            cerrando(&tokens[0], 2),
            cerrando(&tokens[1], 1),
            entra(5, None),
            entra(6, Some(sesion_id(3))),
        ];
        if ronda % 2 == 0 {
            let cuerpo = json!({ "actual": PIN, "nuevo": OTRO_PIN });
            let token = Some(tokens[0].clone());
            mezcla.push(("PUT", "/v1/pin".to_owned(), token, Some(cuerpo)));
        }
        // Otra vuelta de lista por servidor: el cambio de PIN no comparte siempre el mismo.
        mezcla.rotate_left(ronda % 4);
        let el_del_pin = mezcla.iter().position(|(metodo, ..)| *metodo == "PUT");
        let (respuestas, _) = cruzar(&prueba, &fuera, &servidores, mezcla, 3).await;
        for r in &respuestas {
            assert!(
                [200, 201, 204, 401, 409].contains(&r.estado),
                "ronda {ronda}: {} {}",
                r.estado,
                r.texto
            );
        }
        // De los dos que se cierran, a uno solo le sale bien.
        let cerraron = respuestas.iter().filter(|r| r.estado == 200).count();
        assert_eq!(cerraron, 1, "ronda {ronda}");
        let abiertos = prueba.sin_cerrar().await;
        let de_los_dos = abiertos.iter().filter(|n| **n <= 2).count();
        assert_eq!(de_los_dos, 1, "ronda {ronda}: {abiertos:?}");
        // Su PIN es el de ahora: si A no pudo cambiarlo es porque B lo cerró, y eso se le dice.
        if let Some(cual) = el_del_pin {
            let esperado = if abiertos.contains(&1) {
                (204, "")
            } else {
                CERRADA_POR_EL_DUENO
            };
            assert_eq!(respuestas[cual].par(), esperado, "ronda {ronda}");
        }
        assert!(abiertos.len() <= 5, "ronda {ronda}: {abiertos:?}");
    }
}

// --- CA-12 ---

/// Cada causa con su mensaje, en todas las rutas con sesión del contrato: una nueva entra sola. Solo
/// vender acepta el token de una cerrada (spec 014): pasa del 401 y contesta por lo que envía.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_motivo_solo_lo_sabe_quien_trae_ese_token(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, ahora) = con_abiertos(&prueba, 0).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.vendedor(BODEGA, OTRO_CELULAR).await;
    let mut casos = vec![("inventado", "f".repeat(64), SESION_CERRADA, false)];
    for (n, celular, motivo, esperado) in [
        (1, CELULAR, "otro_celular", CERRADA_POR_OTRO_CELULAR),
        (2, VENDEDOR, "otro_celular", CERRADA_POR_OTRO_CELULAR),
        (3, CELULAR, "cerrado_por_el_dueno", CERRADA_POR_EL_DUENO),
        (4, VENDEDOR, "cerrado_por_el_dueno", CERRADA_POR_EL_DUENO),
        (5, CELULAR, "salir", SESION_CERRADA),
        (6, CELULAR, "pin_cambiado", SESION_CERRADA),
        (7, CELULAR, "vencida", SESION_CERRADA),
        // Venció y después se cerró: manda lo guardado.
        (11, CELULAR, "otro_celular", CERRADA_POR_OTRO_CELULAR),
        (12, CELULAR, "cerrado_por_el_dueno", CERRADA_POR_EL_DUENO),
        (13, CELULAR, "salir", SESION_CERRADA),
        // La bodega quedó en Básico desde el panel (spec 020).
        (15, CELULAR, "cambio_de_plan", CERRADA_POR_EL_PLAN),
        (16, VENDEDOR, "cambio_de_plan", SIN_VENDEDORES_POR_EL_PLAN),
        // De una persona que ya no está.
        (8, OTRO_CELULAR, "cerrado_por_el_dueno", SESION_CERRADA),
        (9, OTRO_CELULAR, "otro_celular", SESION_CERRADA),
        (10, OTRO_CELULAR, "ninguno: sigue abierta", SESION_CERRADA),
        // Como la deja cambiar el PIN: ya no es conocida.
        (14, CELULAR, "pin_cambiado", SESION_CERRADA),
    ] {
        let abierta = Abierta {
            celular,
            ..la_del_dueno(n, ahora)
        };
        let token = prueba.abrir(&abierta).await;
        let cambio = match n {
            7 => "usada_en = now() - interval '90 days'".to_owned(),
            10 => "conocido = true".to_owned(),
            14 => format!("cerrada_en = now(), motivo_cierre = '{motivo}', conocido = false"),
            11..=13 => format!(
                "usada_en = now() - interval '100 days', cerrada_en = now(), motivo_cierre = '{motivo}'"
            ),
            _ => format!("cerrada_en = now(), motivo_cierre = '{motivo}'"),
        };
        let cual = sesion_id(n);
        prueba
            .sql(&format!("UPDATE sesiones SET {cambio} WHERE id = '{cual}'"))
            .await;
        // Cerrada, usada hace poco y todavía conocida: aunque la persona ya no esté.
        let entrega = matches!(n, 1..=6 | 8 | 9 | 15 | 16);
        casos.push((motivo, token, esperado, entrega));
    }
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{OTRO_CELULAR}'"
        ))
        .await;
    let antes = prueba.foto(None).await;

    let contrato = contrato();
    let mut rutas = 0;
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        if operacion["security"].is_null() {
            continue;
        }
        rutas += 1;
        let camino: Vec<_> = ruta
            .split('/')
            .map(|parte| {
                if parte.starts_with('{') {
                    BODEGA
                } else {
                    parte
                }
            })
            .collect();
        let camino = camino.join("/");
        let esquema = &operacion["requestBody"]["content"]["application/json"]["schema"];
        let cuerpo = (!esquema.is_null()).then(|| ejemplo(&contrato, esquema, BODEGA));
        let vende = operacion["operationId"] == "vender";
        for (caso, token, esperado, entrega) in &casos {
            let r = pedir(&app, &metodo, &camino, Some(token), cuerpo.clone()).await;
            let esperado = if vende && *entrega {
                PRODUCTO_NO_EXISTE
            } else if ruta.starts_with(DEL_PANEL) {
                // El panel tiene su propia sesión: no dice por qué se cerró la de una bodega (spec 020).
                SIN_SESION_DEL_PANEL
            } else {
                *esperado
            };
            assert_eq!(r.par(), esperado, "{metodo} {ruta}, {caso}");
        }
        let r = pedir(&app, &metodo, &camino, None, cuerpo).await;
        let sin_token = if ruta.starts_with(DEL_PANEL) {
            SIN_SESION_DEL_PANEL
        } else {
            SESION_CERRADA
        };
        assert_eq!(r.par(), sin_token, "{metodo} {ruta}, sin token");
    }
    assert!(rutas >= 21, "{rutas}");
    assert_eq!(prueba.foto(None).await, antes);
}

/// El motivo no es una puerta: ni la huella ni un token casi igual lo cuentan, y al ingresar con ese
/// token como pase no sale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_casi_ese_token_no_dice_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 1).await;
    // Con letras, para poder pasarlo a mayúsculas.
    let cerrado = prueba
        .abrir(&la_del_dueno(0xabc, ahora - 80 * DIA + 0xabc * DIA))
        .await;
    cerrar_celular(&app, &tokens[0], &sesion_id(0xabc))
        .await
        .json(200);
    assert_eq!(listar(&app, &cerrado).await.par(), CERRADA_POR_EL_DUENO);
    let huella = prueba
        .filas(&format!(
            "SELECT encode(huella, 'hex') FROM sesiones WHERE id = '{}'",
            sesion_id(0xabc)
        ))
        .await
        .remove(0);
    for casi in [
        huella,
        cerrado.to_uppercase(),
        cerrado[..63].to_owned(),
        format!("{cerrado}0"),
        format!("{}d", &cerrado[..63]),
    ] {
        assert_eq!(listar(&app, &casi).await.par(), SESION_CERRADA, "{casi}");
    }
    let r = ingresar_con_pase(&app, CELULAR, OTRO_PIN, &cerrado).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
}

// --- CA-13 ---

const LECHE: u32 = 1;

/// Dos celulares, el del dueño y el de un vendedor, y 1000 leches. Da el servidor y sus tokens.
async fn con_leche(prueba: &Prueba) -> (Router, String, String) {
    let (app, tokens, ahora) = con_abiertos(prueba, 1).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let suya = Abierta {
        celular: VENDEDOR,
        ..la_del_dueno(2, ahora)
    };
    let suya = prueba.abrir(&suya).await;
    prueba
        .producto(BODEGA, &id(LECHE), "96385074", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(BODEGA, &id(LECHE), "correccion", "conteo", 1000)
        .await;
    (app, tokens[0].clone(), suya)
}

fn una_leche() -> Value {
    venta(&[linea(LECHE, 1, 450)], yape(), 450)
}

async fn leches(prueba: &Prueba) -> i64 {
    let stock = prueba.filas("SELECT stock::text FROM productos").await;
    stock[0].parse().unwrap()
}

/// De quién es esa venta: `celular de la persona|número del celular`. Vacío si no está.
async fn de_quien(prueba: &Prueba, tabla: &str, columna: &str, v: u32) -> Vec<String> {
    prueba
        .filas(&format!(
            "SELECT u.celular || '|' || right(t.dispositivo::text, 12)::bigint
               FROM {tabla} t JOIN usuarios u ON u.bodega_id = t.bodega_id AND u.id = t.usuario_id
              WHERE t.{columna} = '{}'",
            venta_id(v)
        ))
        .await
}

/// Lo que mandó el cerrado, menos vender: entró entero a su nombre, o no entró nada.
#[track_caller]
fn entro_o_no(r: &Respuesta, guardado: &[String], caso: &str) -> bool {
    if r.estado == 401 {
        assert_eq!(r.par(), CERRADA_POR_EL_DUENO, "{caso}");
        assert_eq!(guardado, [""; 0], "{caso}");
        return false;
    }
    assert_eq!(r.estado, 201, "{caso}: {}", r.texto);
    assert_eq!(guardado, [format!("{VENDEDOR}|2")], "{caso}");
    true
}

/// Cincuenta rondas sin ordenarlas: una venta y una anulación del celular que el dueño está cerrando.
/// La venta entra siempre, llegue antes o después del cierre (spec 014); la anulación, solo si llegó
/// antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_cerrar_un_celular_que_esta_enviando(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_leche(&prueba).await;
    let otro = prueba.servidor(CLAVE);
    for ronda in 0..50_u32 {
        reabrir(&prueba).await;
        let (de_antes, nueva, tarde) = (ronda * 3 + 1, ronda * 3 + 2, ronda * 3 + 3);
        vender(&app, &vendedor, de_antes, una_leche())
            .await
            .json(201);
        let habia = leches(&prueba).await;
        // El cierre sale antes, a la vez o después, unos milisegundos.
        let espera = |ms: u32| tokio::time::sleep(Duration::from_millis(ms.into()));
        let (cierre, venta, anulacion) = tokio::join!(
            async {
                espera(ronda % 8).await;
                cerrar_celular(&otro, &dueno, &sesion_id(2)).await
            },
            async {
                espera(ronda % 3 * 2).await;
                vender(&app, &vendedor, nueva, una_leche()).await
            },
            async {
                espera(ronda % 5).await;
                anular(&app, &vendedor, de_antes).await
            }
        );
        assert_eq!(cuales(&cierre.json(200)["celulares"]), [sesion_id(1)]);
        let caso = format!("ronda {ronda}");
        let guardada = de_quien(&prueba, "ventas", "id", nueva).await;
        assert_eq!(venta.json(201)["total"], 450, "{caso}");
        assert_eq!(guardada, [format!("{VENDEDOR}|2")], "{caso}");
        let guardada = de_quien(&prueba, "anulaciones", "venta_id", de_antes).await;
        let anulo = entro_o_no(&anulacion, &guardada, &caso);
        let hay = habia - 1 + i64::from(anulo);
        assert_eq!(leches(&prueba).await, hay, "{caso}");

        // Después solo entrega lo que vendió, sin recibir nada. Lo demás, 401.
        let r = vender(&app, &vendedor, tarde, una_leche()).await;
        entregada(&r, 201, tarde, 450);
        let guardada = de_quien(&prueba, "ventas", "id", tarde).await;
        assert_eq!(guardada, [format!("{VENDEDOR}|2")], "{caso}");
        // Con el mismo identificador y otra hora: otra venta, que no entra.
        let r = vender(&otro, &vendedor, nueva, una_leche()).await;
        assert_eq!(r.par(), VENTA_YA_GUARDADA, "{caso}");
        for r in [
            anular(&app, &vendedor, de_antes).await,
            listar(&otro, &vendedor).await,
            ver_venta(&app, &vendedor, de_antes).await,
            listar_clientes(&app, &vendedor, 0).await,
        ] {
            assert_eq!(r.par(), CERRADA_POR_EL_DUENO, "{caso}");
        }
        assert_eq!(leches(&prueba).await, hay - 1, "{caso}");
    }
}

/// La venta ya estaba esperando su turno en la base cuando el dueño cerró ese celular: es una venta
/// que ocurrió. Entra a su nombre y sin marca (spec 014), y cerrar no se queda esperando.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_la_venta_ya_estaba_en_la_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_leche(&prueba).await;
    let candado = con_candado(&prueba).await;
    let venta = {
        let (app, vendedor) = (app.clone(), vendedor.clone());
        tokio::spawn(async move { vender(&app, &vendedor, 1, una_leche()).await })
    };
    let en_la_fila = esperan(&prueba, "mb_tienda", 1, std::slice::from_ref(&venta)).await;
    let cierre = {
        // Por otro servidor: en uno solo, el cierre hace fila detrás de la venta antes de ir a la base.
        let app = prueba.servidor(CLAVE);
        tokio::spawn(async move { cerrar_celular(&app, &dueno, &sesion_id(2)).await })
    };
    let detenido = esperan(&prueba, "mb_plataforma", 1, std::slice::from_ref(&cierre)).await;
    candado.rollback().await.unwrap();
    let (venta, cierre) = (venta.await.unwrap(), cierre.await.unwrap());
    assert!(en_la_fila && detenido, "no llegaron a cruzarse");
    assert_eq!(cuales(&cierre.json(200)["celulares"]), [sesion_id(1)]);
    let guardada = de_quien(&prueba, "ventas", "id", 1).await;
    assert_eq!(venta.json(201)["total"], 450);
    assert_eq!(guardada, [format!("{VENDEDOR}|2")]);
    assert_eq!(leches(&prueba).await, 999);
    let r = vender(&app, &vendedor, 2, una_leche()).await;
    entregada(&r, 201, 2, 450);
    let marcas = "SELECT marcas::text FROM ventas ORDER BY id";
    assert_eq!(prueba.filas(marcas).await, ["{}", "{tras_un_cierre}"]);
    assert_eq!(leches(&prueba).await, 998);
    assert_eq!(listar(&app, &vendedor).await.par(), CERRADA_POR_EL_DUENO);
}

// --- CA-15 ---

/// Una bodega con 100 000 sesiones cerradas, unas de los mismos celulares y otras de mil distintos.
/// Ver, cerrar y entrar toman medio segundo o menos: al entrar, el PIN va incluido y también cabe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_15_cien_mil_sesiones_cerradas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 5).await;
    prueba
        .sql(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en, usada_en,
                                   cerrada_en, motivo_cierre)
             SELECT bodega_id, id, ('d1590517-0000-4000-8000-' || lpad((n % 1000 + 1)::text, 12, '0'))::uuid,
                    sha256(('vieja ' || n)::bytea), now() - interval '1 hour', now(), now(), 'salir'
               FROM usuarios, generate_series(1, 100000) n",
        )
        .await;
    let medio = Duration::from_millis(500);
    let r = ver_celulares(&app, &tokens[0]).await;
    assert_eq!(r.json(200), lista(ahora, &[1, 2, 3, 4, 5]));

    let mut tiempos = [const { Vec::new() }; 4];
    for n in 0..5_u32 {
        let inicio = Instant::now();
        ver_celulares(&app, &tokens[0]).await.json(200);
        tiempos[0].push(inicio.elapsed());
        // El que entra cierra al que entró antes, y después se vuelve a dejar el lugar lleno.
        let (este, elegido) = (6 + n, if n == 0 { 5 } else { 5 + n });
        let elegido = prueba
            .filas(&format!(
                "SELECT id::text FROM sesiones WHERE cerrada_en IS NULL AND dispositivo = '{}'",
                aparato(elegido)
            ))
            .await
            .remove(0);
        let inicio = Instant::now();
        tope(&entrar(&app, CELULAR, este, json!({})).await);
        tiempos[1].push(inicio.elapsed());
        let inicio = Instant::now();
        let r = entrar(&app, CELULAR, este, json!({ "cerrar": elegido })).await;
        tiempos[2].push(inicio.elapsed());
        r.token(201);
    }
    for n in 2..=4 {
        let inicio = Instant::now();
        cerrar_celular(&app, &tokens[0], &sesion_id(n))
            .await
            .json(200);
        tiempos[3].push(inicio.elapsed());
    }
    let [ver, llena, entrar, cerrar] = tiempos.map(mediana);
    assert!(
        [ver, llena, entrar, cerrar].iter().all(|t| *t <= medio),
        "ver {ver:?}, el 409 {llena:?}, entrar {entrar:?}, cerrar {cerrar:?}"
    );
}

/// La base deja de contestar, y otro tiene el candado de la bodega: 503 en 3 segundos, nada cambia,
/// y al volver sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_con_la_base_congelada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let (_, tokens, ahora) = con_abiertos(&prueba, 4).await;
    let (puerto, congelado) = paso_congelable(conexion.get_port());
    let url = |rol| {
        let base = conexion.get_database().unwrap();
        SecretString::from(format!("postgres://{rol}@127.0.0.1:{puerto}/{base}"))
    };
    let base = Base::perezosa(&url("mb_tienda"), &url("mb_plataforma")).unwrap();
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    let r = ver_celulares(&app, &tokens[0]).await;
    assert_eq!(r.json(200), lista(ahora, &[1, 2, 3, 4]));
    let antes = prueba.foto_sin_intentos().await;
    let todos = async |cuando: &str, con_ver: bool| {
        let medir = async |caso: &str, pedido| {
            let inicio = Instant::now();
            let r: Respuesta = tokio::time::timeout(Duration::from_secs(12), pedido)
                .await
                .unwrap();
            let tardo = inicio.elapsed();
            assert_eq!(r.par(), NO_DISPONIBLE, "{cuando}: {caso}");
            assert!(tardo <= PLAZO, "{cuando}: {caso} tardó {tardo:?}");
        };
        if con_ver {
            medir(
                "ver",
                pedir(&app, "GET", "/v1/dueno/celulares", Some(&tokens[0]), None),
            )
            .await;
        }
        let ruta = ruta_celular(&sesion_id(2));
        medir(
            "cerrar",
            pedir(&app, "DELETE", &ruta, Some(&tokens[0]), None),
        )
        .await;
        let cuerpo = con(ingreso(CELULAR, PIN), "dispositivo", aparato(5));
        let cuerpo = con(cuerpo, "cerrar", sesion_id(3));
        medir(
            "entrar",
            pedir(&app, "POST", "/v1/sesiones", None, Some(cuerpo)),
        )
        .await;
        // Con un token que no sirve hay una consulta más: la del motivo.
        let inventado = "f".repeat(64);
        if con_ver {
            medir(
                "un inventado",
                pedir(&app, "GET", "/v1/productos", Some(&inventado), None),
            )
            .await;
        }
    };
    congelado.store(true, Ordering::SeqCst);
    todos("sin contestar", true).await;
    congelado.store(false, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(300)).await;
    let candado = con_candado(&prueba).await;
    todos("con el candado tomado", false).await;
    candado.rollback().await.unwrap();
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    prueba.olvidar_intentos().await;
    let r = cerrar_celular(&app, &tokens[0], &sesion_id(2)).await;
    assert_eq!(r.json(200), lista(ahora, &[1, 3, 4]));
    let extra = json!({ "cerrar": sesion_id(3) });
    entrar(&app, CELULAR, 5, extra).await.token(201);
}

/// Una base de la 011 con sesiones abiertas, vencidas y cerradas de las dos formas de entonces:
/// migrarla no cambia nada, sus tokens sirven igual, y en la lista salen sin modelo (CA-25). La
/// siembra es a mano: el servidor de ahora ya no escribe en esa base.
#[sqlx::test(migrations = false)]
async fn ca_15_ca_25_migrar_una_base_de_la_011(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(10, &prueba.admin).await.unwrap();
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    // Siete abiertos: antes no había tope.
    let mut tokens = Vec::new();
    for n in 1..=9 {
        let celular = if n == 3 { VENDEDOR } else { CELULAR };
        tokens.push(prueba.sesion(celular, &aparato(n), n).await);
    }
    prueba
        .sql(
            "UPDATE sesiones SET usada_en = now() - right(dispositivo::text, 1)::int * interval '1 minute';
             UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'salir'
              WHERE right(dispositivo::text, 1) = '8';
             UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'pin_cambiado', conocido = false
              WHERE right(dispositivo::text, 1) = '9';
             INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
             SELECT bodega_id, usuario_id, dispositivo, 'ingreso' FROM sesiones",
        )
        .await;
    let antes = prueba.foto(None).await;
    assert_eq!(antes.len(), 1 + 2 + 9 + 9);

    datos::MIGRADOR.run(&prueba.admin).await.unwrap();

    let antes = con_las_columnas_de_la_014(con_la_columna_de_la_013(antes));
    assert_eq!(
        sin_las_columnas_de_la_022(sin_las_columnas_de_la_023(prueba.foto(None).await)),
        antes
    );
    let app = prueba.servidor(CLAVE);
    for (n, token) in (1..).zip(&tokens) {
        let esperado = if n <= 7 {
            SIN_PRODUCTOS
        } else {
            SESION_CERRADA
        };
        assert_eq!(listar(&app, token).await.par(), esperado, "{n}");
    }
    let lista = ver_celulares(&app, &tokens[0]).await.json(200);
    let celulares = lista["celulares"].as_array().unwrap();
    assert_eq!((celulares.len(), &lista["tope"]), (7, &json!(5)));
    for (n, celular) in celulares.iter().enumerate() {
        assert_eq!(celular["modelo"], Value::Null);
        assert_eq!(celular["este"], n == 0);
    }
    // Entra uno de los que ya estaba, y otro eligiendo a cuál cerrar.
    let ultimo = celulares[6]["id"].clone();
    entrar(&app, CELULAR, 4, json!({})).await.token(201);
    tope(&entrar(&app, CELULAR, 10, json!({})).await);
    let extra = json!({ "cerrar": ultimo });
    entrar(&app, CELULAR, 10, extra).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5, 6, 10]);
}

// --- CA-16 ---

/// El programa de verdad, con todo lo que contesta: lo que escribe no dice de quién es nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_16_ni_el_modelo_ni_los_tokens_salen_en_lo_que_escribe(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const MODELO: &str = "Celular Reconocible 77";
    let prueba = Prueba::nueva(conexion);
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let clave = archivo_de_clave("celulares.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "celulares",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave)],
    );
    programa.esperar_que_escuche();
    let al_arrancar = programa.registro();
    let entrar = |celular: &str, n: u32, extra: Value| {
        let mut cuerpo = con(ingreso(celular, PIN), "dispositivo", aparato(n));
        cuerpo["modelo"] = json!(MODELO);
        for (campo, valor) in extra.as_object().unwrap() {
            cuerpo[campo] = valor.clone();
        }
        programa.pedir("POST", "/v1/sesiones", None, Some(cuerpo))
    };
    let ver = |token: &str| programa.pedir("GET", "/v1/dueno/celulares", Some(token), None);
    let cerrar =
        |token: &str, id: &str| programa.pedir("DELETE", &ruta_celular(id), Some(token), None);

    let alta = con(registro_ca_01(), "modelo", MODELO);
    let r = programa.pedir("PUT", &format!("/v1/bodegas/{BODEGA}"), None, Some(alta));
    let mut tokens = vec![r.token(201)];
    prueba.vendedor(BODEGA, VENDEDOR).await;
    for n in 2..=4 {
        tokens.push(entrar(CELULAR, n, json!({})).token(201));
    }
    tokens.push(entrar(VENDEDOR, 5, json!({})).token(201));
    let lista = ver(&tokens[0]).json(200);
    assert_eq!(lista["celulares"][4]["modelo"], MODELO);
    let ids = cuales(&lista["celulares"]);

    // 400, 401, 403, 404 y 409, y el 401 de un cerrado con su mensaje.
    let r = entrar(CELULAR, 6, json!({ "cerrar": MODELO }));
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    let r = entrar(CELULAR, 6, json!({ "modelo": [MODELO] }));
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    assert_eq!(cerrar(&tokens[0], &tokens[1]).par(), PEDIDO_INVALIDO);
    let r = entrar(CELULAR, 6, json!({ "pin": OTRO_PIN }));
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(ver(&tokens[4]).par(), SOLO_DUENO);
    assert_eq!(cerrar(&tokens[0], BODEGA).par(), CELULAR_NO_EXISTE);
    tope(&entrar(CELULAR, 6, json!({})));
    // El orden de la lista: el 1 es este; después, del último que entró al primero.
    cerrar(&tokens[0], &ids[4]).json(200);
    assert_eq!(ver(&tokens[1]).par(), CERRADA_POR_EL_DUENO);
    tokens.push(entrar(CELULAR, 6, json!({ "cerrar": ids[3] })).token(201));

    // 503, con la base contando la fila entera en su error.
    romper(&prueba, "sesiones").await;
    assert_eq!(entrar(CELULAR, 7, json!({})).par(), NO_DISPONIBLE);
    reparar(&prueba, "sesiones").await;
    romper_cambios(&prueba, "sesiones").await;
    assert_eq!(cerrar(&tokens[0], &ids[1]).par(), NO_DISPONIBLE);
    reparar(&prueba, "sesiones").await;
    romper(&prueba, "bitacora").await;
    assert_eq!(cerrar(&tokens[0], &ids[1]).par(), NO_DISPONIBLE);
    reparar(&prueba, "bitacora").await;
    // Ninguna de las tres dejó algo a medias.
    let abiertos = ver(&tokens[0]).json(200);
    assert!(cuales(&abiertos["celulares"]).contains(&ids[1]));

    let escrito = programa.registro();
    assert_ne!(escrito, al_arrancar, "los 503 no quedaron registrados");
    let bitacora = prueba.filas("SELECT t::text FROM bitacora t").await;
    let bitacora = bitacora.join("\n");
    assert!(bitacora.contains("celular_cerrado"));
    let mut secretos = vec![MODELO, "Reconocible", PIN, CELULAR, VENDEDOR];
    secretos.extend(tokens.iter().map(String::as_str));
    for secreto in secretos {
        assert!(!escrito.contains(secreto), "{secreto}: {escrito}");
        assert!(!bitacora.contains(secreto), "{secreto}: {bitacora}");
    }
}
