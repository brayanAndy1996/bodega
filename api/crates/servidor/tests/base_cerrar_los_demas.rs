//! Spec 021: entrar cerrando los demás celulares (`contrato/valores.md`, «Entrar cerrando los demás»; ADR
//! 0015; CA-8 y CA-9).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const DUENO: &str = "900000001";
const VENDEDOR: &str = "900000005";
const DEMASIADOS_INGRESOS: Freno = ("demasiados_ingresos", "Entraste muchas veces hoy.");

/// Lo que responde a quien entra en la bodega 1, con cuántos cerró o sin decirlo.
#[track_caller]
fn entro(r: &Respuesta, cerrados: Option<u32>) -> String {
    entro_como(r, "dueno", cerrados)
}

/// Lo mismo, con ese rol.
#[track_caller]
fn entro_como(r: &Respuesta, rol: &str, cerrados: Option<u32>) -> String {
    let token = r.token(201);
    let mut esperado = json!({
        "token": token, "bodega": { "id": bodega_id(1), "nombre": "Bodega inventada" },
        "rol": rol,
    });
    if let Some(cerrados) = cerrados {
        esperado["celulares_cerrados"] = json!(cerrados);
    }
    assert_eq!(r.json(201), esperado);
    token
}

// --- CA-8 ---

/// El robado, con la sesión del dueño y una app alterada: mira la lista y cierra a todos los demás, sin
/// parar, hasta que lo sacan. Da lo que recibió.
async fn cierra_sin_parar(app: Router, token: String) -> Respuesta {
    loop {
        let lista = ver_celulares(&app, &token).await;
        if lista.estado != 200 {
            return lista;
        }
        for celular in lista.json(200)["celulares"].as_array().unwrap() {
            if celular["este"] == false {
                let cual = celular["id"].as_str().unwrap();
                let r = cerrar_celular(&app, &token, cual).await;
                if r.estado != 200 {
                    return r;
                }
            }
        }
    }
}

/// Espera a que esa sesión se cierre.
async fn la_sacan(app: &Router, token: &str) {
    let inicio = Instant::now();
    while listar(app, token).await.estado == 200 {
        assert!(inicio.elapsed() < Duration::from_secs(20), "nadie la cerró");
    }
    assert_eq!(listar(app, token).await.par(), CERRADA_POR_EL_DUENO);
}

/// Cien rondas: el robado cierra sin parar, de a tres pedidos. El dueño entra una vez cerrando los demás,
/// sigue adentro y cambia su PIN. Entrando como hoy, lo sacan.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_08_el_robado_que_cierra_sin_parar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor(CLAVE);
    for ronda in 0..=100 {
        prueba.olvidar_intentos().await;
        prueba
            .sql(&format!(
                "DELETE FROM sesiones; UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}'"
            ))
            .await;
        let robado = prueba.abierta(DUENO, 66).await;
        let otro = prueba.abierta(DUENO, 2).await;
        let mut juntos = JoinSet::new();
        for _ in 0..3 {
            juntos.spawn(cierra_sin_parar(app.clone(), robado.clone()));
        }
        // Ya está cerrando.
        la_sacan(&app, &otro).await;
        if ronda == 0 {
            let r = entrar_con(&app, (DUENO, PIN), 1, json!({})).await;
            la_sacan(&app, &entro(&r, None)).await;
        }

        let r = entrar_cerrando(&app, DUENO, 1).await;
        let token = entro(&r, Some(1));
        for r in juntos.join_all().await {
            assert_eq!(r.par(), CERRADA_POR_EL_DUENO, "ronda {ronda}");
        }
        let r = listar(&app, &token).await;
        assert_eq!(r.estado, 200, "ronda {ronda}: {}", r.texto);
        let r = cambiar_pin(&app, &token, PIN, PIN_NUEVO).await;
        assert_eq!(r.par(), (204, ""), "ronda {ronda}");
        assert_eq!(listar(&app, &token).await.estado, 200, "ronda {ronda}");
        assert_eq!(prueba.sin_cerrar().await, [1], "ronda {ronda}");
    }
}

// --- CA-9 ---

/// Cierra los de toda la bodega, de cualquier persona, y dice cuántos estaban abiertos: un celular con dos
/// sesiones es uno, y los vencidos o de quien ya no está se cierran sin contarse. Cada uno queda como si el
/// dueño lo hubiera cerrado desde la lista.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cierra_los_de_toda_la_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    const RETIRADO: &str = "900000006";
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    prueba.con_dueno(2).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    prueba.vendedor(&bodega_id(1), RETIRADO).await;
    prueba.codigo_puesto(DUENO, CODIGO).await;
    let app = prueba.servidor(CLAVE);
    // Una de antes, en el mismo celular con que entra.
    let de_antes = prueba.abierta(DUENO, 1).await;
    let abiertas = [
        prueba.abierta(DUENO, 2).await,
        prueba.abierta(VENDEDOR, 3).await,
        prueba.sesion(DUENO, &aparato(3), 13).await,
        prueba.abierta(VENDEDOR, 4).await,
    ];
    let vencida = prueba.abierta(DUENO, 5).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET usada_en = now() - interval '90 days' WHERE huella = sha256('{vencida}')"
        ))
        .await;
    let salio = prueba.abierta(DUENO, 6).await;
    prueba.cerrar_token(&salio, "salir").await;
    let retirado = prueba.abierta(RETIRADO, 7).await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{RETIRADO}'"
        ))
        .await;
    let vecina = prueba.abierta(&celular_de(2), 9).await;

    let nueva = entro(&entrar_cerrando(&app, DUENO, 1).await, Some(3));
    for token in [&nueva, &de_antes, &vecina] {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    for token in &abiertas {
        assert_eq!(listar(&app, token).await.par(), CERRADA_POR_EL_DUENO);
    }
    assert_eq!(listar(&app, &salio).await.par(), SESION_CERRADA);
    assert_eq!(listar(&app, &retirado).await.par(), SESION_CERRADA);
    // `celular|motivo|se le quitó el acceso|conocida`.
    let como =
        "SELECT concat_ws('|', right(dispositivo::text, 12)::bigint, coalesce(motivo_cierre, '-'),
                                 apartada_en IS NOT NULL, conocido)
                  FROM sesiones ORDER BY right(dispositivo::text, 12)::bigint, creada_en, id";
    assert_eq!(
        prueba.filas(como).await,
        [
            "1|-|f|t",
            "1|-|f|t",
            "2|cerrado_por_el_dueno|t|t",
            "3|cerrado_por_el_dueno|t|t",
            "3|cerrado_por_el_dueno|t|t",
            "4|cerrado_por_el_dueno|t|t",
            "5|cerrado_por_el_dueno|t|t",
            "6|salir|f|t",
            "7|cerrado_por_el_dueno|t|t",
            "9|-|f|t",
        ]
    );
    // Una fila por cada uno que estaba abierto, con una sesión suya, y un solo ingreso.
    let cuales = "SELECT concat_ws('|', u.celular, right(b.dispositivo::text, 2)::int,
                                   right(s.dispositivo::text, 2)::int)
                    FROM bitacora b
                    JOIN usuarios u ON u.id = b.usuario_id
                    LEFT JOIN sesiones s ON s.id = b.objeto
                   WHERE b.accion = 'celular_cerrado' ORDER BY s.dispositivo";
    assert_eq!(
        prueba.filas(cuales).await,
        ["900000001|1|2", "900000001|1|3", "900000001|1|4"]
    );
    assert_eq!(prueba.anotaron("ingreso").await, ["900000001|1"]);

    // Lo que el vendedor tenía por enviar sale solo, marcado. Su PIN y el código pendiente siguen.
    let una = venta(&[otro_monto(300)], yape(), 300);
    let hora = reloj() - 60 * MINUTO;
    let r = vender(&app, &abiertas[1], 1, hecha_a_las(una, hora)).await;
    entregada(&r, 201, 1, 300);
    let quedo = prueba.quedo(1).await.unwrap();
    assert_eq!((quedo.hora, &*quedo.persona), (hora, VENDEDOR));
    assert_eq!(quedo.marcas, ["tras_un_cierre"]);
    ingresar_con_pase(&app, VENDEDOR, PIN, &abiertas[1])
        .await
        .token(201);
    usar(&app, del_dueno(1, CODIGO, 1)).await.token(201);
}

/// Con el PIN errado no cierra ninguno. Si entra un vendedor, tampoco: entra como siempre, y dice 0.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_con_pin_errado_o_un_vendedor_ninguno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    let app = prueba.servidor(CLAVE);
    prueba.abierta(DUENO, 1).await;
    prueba.abierta(VENDEDOR, 2).await;
    let antes = prueba.foto_sin_intentos().await;
    let extra = json!({ "cerrar_los_demas": true });
    let r = entrar_con(&app, (DUENO, PIN_NUEVO), 3, extra.clone()).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    entro_como(
        &entrar_cerrando(&app, VENDEDOR, 3).await,
        "vendedor",
        Some(0),
    );
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3]);
    assert_eq!(prueba.anotaron("celular_cerrado").await, [""; 0]);
    // Con la bodega llena, él recibe el 409 de siempre.
    prueba.abierta(DUENO, 4).await;
    prueba.abierta(DUENO, 5).await;
    let r = entrar_cerrando(&app, VENDEDOR, 6).await;
    assert_eq!(tope(&r), json!([]));
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
    // En Básico un vendedor no entra, y no cierra a nadie (spec 023). El dueño, como siempre: no es porque lo haya
    // pedido.
    prueba.sql("UPDATE bodegas SET plan = 'basico'").await;
    let r = entrar_cerrando(&app, VENDEDOR, 2).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
    entro(&entrar_con(&app, (DUENO, PIN), 2, json!({})).await, None);
    assert_eq!(prueba.sin_cerrar().await, [2]);
    let otro = "SELECT DISTINCT motivo_cierre FROM sesiones WHERE cerrada_en IS NOT NULL";
    assert_eq!(prueba.filas(otro).await, ["otro_celular"]);
}

/// Con la bodega llena, el dueño entra sin 409, traiga lo que traiga en `cerrar`: también uno que no existe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_con_la_bodega_llena_no_hay_409(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, ahora) = con_abiertos(&prueba, 0).await;
    let cuerpo = |cerrar: Value| json!({ "cerrar_los_demas": true, "cerrar": cerrar });
    let ajeno = "94094c70-0000-4000-8000-000000000001";
    for (ronda, cerrar) in [json!(null), json!(sesion_id(3)), json!(ajeno)]
        .into_iter()
        .enumerate()
    {
        prueba.sql("DELETE FROM sesiones").await;
        for n in 1..=5 {
            prueba.abrir(&la_del_dueno(n, ahora)).await;
        }
        tope(&entrar(&app, CELULAR, 6, json!({})).await);
        let r = entrar(&app, CELULAR, 6, cuerpo(cerrar)).await;
        assert_eq!(r.json(201)["celulares_cerrados"], 5, "ronda {ronda}");
        assert_eq!(prueba.sin_cerrar().await, [6], "ronda {ronda}");
    }
    // Sin nadie más abierto dice 0, y su celular sigue.
    let r = entrar(&app, CELULAR, 6, cuerpo(Value::Null)).await;
    assert_eq!(r.json(201)["celulares_cerrados"], 0);
    assert_eq!(prueba.sin_cerrar().await, [6]);
}

/// Sin el campo, vacío o en `false`, todo sigue como en la 013: no cierra a nadie, no dice cuántos, y con la
/// bodega llena da 409. Una app de antes no nota nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_sin_el_campo_todo_sigue_igual(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor(CLAVE);
    prueba.abierta(DUENO, 1).await;
    prueba.abierta(DUENO, 2).await;
    let formas = [
        json!({}),
        json!({ "cerrar_los_demas": null }),
        json!({ "cerrar_los_demas": false }),
    ];
    for extra in &formas {
        entro(
            &entrar_con(&app, (DUENO, PIN), 3, extra.clone()).await,
            None,
        );
        assert_eq!(prueba.sin_cerrar().await, [1, 2, 3], "{extra}");
    }
    for otro in [json!("si"), json!(1), json!([true])] {
        let extra = json!({ "cerrar_los_demas": otro });
        let r = entrar_con(&app, (DUENO, PIN), 3, extra).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{otro}");
    }
    prueba.abierta(DUENO, 4).await;
    prueba.abierta(DUENO, 5).await;
    for extra in &formas {
        let r = entrar_con(&app, (DUENO, PIN), 6, extra.clone()).await;
        assert_eq!(tope(&r).as_array().unwrap().len(), 5, "{extra}");
    }
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
}

/// En Básico se cierran antes de mirar el plan: el otro celular recibe que el dueño lo cerró, y se cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_en_basico_tambien_dice_cuantos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno_en_basico(1).await;
    let app = prueba.servidor(CLAVE);
    let otro = prueba.abierta(DUENO, 1).await;
    entro(&entrar_cerrando(&app, DUENO, 2).await, Some(1));
    assert_eq!(listar(&app, &otro).await.par(), CERRADA_POR_EL_DUENO);
    assert_eq!(prueba.sin_cerrar().await, [2]);
}

/// Cuenta en «Ingresos» como cualquiera: el 31 del día da 429, y no cierra a nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cuenta_como_un_ingreso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor(CLAVE);
    for n in 0..30 {
        let r = entrar_cerrando(&app, DUENO, 1).await;
        assert_eq!(r.estado, 201, "{n}: {}", r.texto);
    }
    prueba.quedan_contados(30).await;
    prueba.abierta(DUENO, 2).await;
    entrar_cerrando(&app, DUENO, 1)
        .await
        .espera(DEMASIADOS_INGRESOS);
    assert_eq!(prueba.sin_cerrar().await, [1, 2]);
}

/// Cuatro celulares del dueño a la vez, cada uno cerrando los demás, en cuatro servidores: todos entran, y al
/// final queda uno, el último.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cuatro_a_la_vez_y_queda_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let servidores: Vec<Router> = (0..4).map(|_| prueba.servidor(CLAVE)).collect();
    let candados = fuera(&prueba).await;
    for ronda in 0..5 {
        prueba.sql("DELETE FROM sesiones").await;
        prueba.olvidar_intentos().await;
        let pedidos = (1..=4).map(|n| {
            let cuerpo = con(ingreso(DUENO, PIN), "dispositivo", aparato(n));
            let cuerpo = con(cuerpo, "cerrar_los_demas", true);
            ("POST", "/v1/sesiones".to_owned(), None, Some(cuerpo))
        });
        let (respuestas, _) = cruzar(&prueba, &candados, &servidores, pedidos.collect(), 2).await;
        // Cada uno cerró al anterior, salvo el primero, que no tenía a quién.
        let mut cerraron: Vec<_> = respuestas
            .iter()
            .map(|r| r.json(201)["celulares_cerrados"].as_u64().unwrap())
            .collect();
        cerraron.sort_unstable();
        assert_eq!(cerraron, [0, 1, 1, 1], "ronda {ronda}");
        assert_eq!(prueba.sin_cerrar().await.len(), 1, "ronda {ronda}");
        let mut adentro = 0;
        for r in &respuestas {
            let r = listar(&servidores[0], &r.token(201)).await;
            adentro += usize::from(r.estado == 200);
        }
        assert_eq!(adentro, 1, "ronda {ronda}");
    }
}

/// Todo o nada: si la base falla a mitad, nadie salió ni entró.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_si_la_base_falla_nadie_sale(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.con_dueno(1).await;
    let app = prueba.servidor(CLAVE);
    let otra = prueba.abierta(DUENO, 1).await;
    let antes = prueba.foto_sin_intentos().await;
    for tabla in ["sesiones", "bitacora"] {
        romper(&prueba, tabla).await;
        let r = entrar_cerrando(&app, DUENO, 2).await;
        assert_eq!(r.par(), NO_DISPONIBLE, "{tabla}");
        reparar(&prueba, tabla).await;
        assert_eq!(prueba.foto_sin_intentos().await, antes, "{tabla}");
    }
    assert_eq!(listar(&app, &otra).await.estado, 200);
    entro(&entrar_cerrando(&app, DUENO, 2).await, Some(1));
}
