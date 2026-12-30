//! Cuántos celulares entran, qué pasa cuando no cabe otro y cómo se llama cada uno (spec 013, CA-1 a
//! CA-5 y CA-9 a CA-11). Los textos y las reglas son los de `contrato/valores.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const ERRADO: &str = "480219";
const DEMASIADOS_INGRESOS: Freno = ("demasiados_ingresos", "Entraste muchas veces hoy.");

async fn poner_plan(prueba: &Prueba, plan: &str) {
    prueba
        .sql(&format!("UPDATE bodegas SET plan = '{plan}'"))
        .await;
}

/// Los de [`la_del_dueno`], como los dice un 409: ninguno es el que pregunta.
fn del_409(ahora: i64, cuales: &[u32]) -> Value {
    let filas = cuales.iter();
    filas
        .map(|&n| la_del_dueno(n, ahora).en_lista(false))
        .collect::<Vec<_>>()
        .into()
}

/// El ingreso del dueño desde el celular `n`, para [`cruzar`].
fn entrando(n: u32, cerrar: Option<String>) -> Mandado {
    let cuerpo = con(ingreso(CELULAR, PIN), "dispositivo", aparato(n));
    let cuerpo = con(cuerpo, "cerrar", cerrar);
    ("POST", "/v1/sesiones".to_owned(), None, Some(cuerpo))
}

fn servidores(prueba: &Prueba, cuantos: usize) -> Vec<Router> {
    (0..cuantos).map(|_| prueba.servidor(CLAVE)).collect()
}

async fn fuera(prueba: &Prueba) -> PgPool {
    PgPool::connect(&prueba.url("mb_migra")).await.unwrap()
}

/// Deja abiertos solo los `cuantos` primeros celulares del dueño, y los topes en cero.
async fn de_nuevo(prueba: &Prueba, cuantos: u32) {
    prueba.sql("DELETE FROM sesiones").await;
    prueba.olvidar_intentos().await;
    let ahora = reloj();
    for n in 1..=cuantos {
        prueba.abrir(&la_del_dueno(n, ahora)).await;
    }
}

// --- CA-1 ---

/// Todo por la ruta: la bodega se registra, entran cuatro más y el sexto no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_entran_cinco_y_el_sexto_no(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let alta = con(registro_ca_01(), "modelo", modelo(1));
    let mut tokens = vec![registrar(&app, BODEGA, alta).await.token(201)];
    for n in 2..=5 {
        let r = entrar(&app, CELULAR, n, json!({ "modelo": modelo(n) })).await;
        tokens.push(r.token(201));
    }
    let antes = prueba.foto_sin_intentos().await;

    let r = entrar(&app, CELULAR, 6, json!({ "modelo": modelo(6) })).await;
    let celulares = tope(&r);
    // El último que entró es el último que se usó.
    let modelos: Vec<_> = celulares
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["modelo"].clone(), c["este"].clone()))
        .collect();
    let esperados = [5, 4, 3, 2, 1].map(|n| (json!(modelo(n)), json!(false)));
    assert_eq!(modelos, esperados);
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    // Desde uno de los cinco se vuelve a entrar, y su sesión de antes sigue.
    let otra_vez = entrar(&app, CELULAR, 3, json!({})).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
    for token in tokens.iter().chain([&otra_vez]) {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }
    tope(&entrar(&app, CELULAR, 6, json!({})).await);
}

/// Acertar el PIN sin que haya lugar no gasta ningún tope: 40 seguidos, más que los 30 ingresos de
/// un día y que los 5 intentos de un número o de un celular conocido, y todos dan lo mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cuarenta_rechazos_no_gastan_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, ahora) = con_abiertos(&prueba, 5).await;
    // El sexto ya había entrado y salió: es conocido.
    let pase = prueba.abrir(&la_del_dueno(6, ahora)).await;
    assert_eq!(salir(&app, &pase).await.estado, 204);
    let antes = prueba.foto_sin_intentos().await;

    for n in 0..40 {
        let extra = if n % 4 == 0 {
            json!({ "pase": pase })
        } else {
            json!({ "cerrar": null, "modelo": modelo(6) })
        };
        let r = entrar(&app, CELULAR, 6 + n % 3, extra).await;
        assert_eq!(tope(&r), del_409(ahora, &[1, 2, 3, 4, 5]), "{n}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    prueba.quedan_contados(0).await;
    entrar(&app, CELULAR, 2, json!({})).await.token(201);
    prueba.quedan_contados(1).await;
}

/// Al repetir un registro con la bodega llena, el 409 no lleva la lista.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_repetir_el_registro_con_la_bodega_llena(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, _) = con_abiertos(&prueba, 5).await;
    let antes = prueba.foto_sin_intentos().await;
    let repetido = |n: u32| con(registro_ca_01(), "dispositivo", aparato(n));

    for _ in 0..3 {
        let r = registrar(&app, BODEGA, repetido(6)).await;
        assert_eq!(r.par(), TOPE_DE_CELULARES);
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    prueba.quedan_contados(0).await;

    registrar(&app, BODEGA, repetido(4)).await.token(200);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
}

/// 400, 422, 429 por errores, 401, 429 por muchos ingresos y, al final, 409.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_tope_es_lo_ultimo_que_se_dice(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, _) = con_abiertos(&prueba, 5).await;
    let mandar = async |campo: &str, valor: Value| {
        let extra = json!({ "cerrar": sesion_id(3), campo: valor });
        entrar(&app, CELULAR, 6, extra).await
    };
    // Ninguno cierra el que se eligió.
    let antes = prueba.foto_sin_intentos().await;
    for (campo, valor, esperado) in [
        ("cerrar", json!("el tercero"), PEDIDO_INVALIDO),
        ("modelo", json!(145), PEDIDO_INVALIDO),
        ("pin", json!("48021"), PIN_INVALIDO),
        ("celular", json!("1"), CELULAR_INVALIDO),
        ("pin", json!(ERRADO), CREDENCIALES_INVALIDAS),
        ("celular", json!(OTRO_CELULAR), CREDENCIALES_INVALIDAS),
    ] {
        assert_eq!(
            mandar(campo, valor.clone()).await.par(),
            esperado,
            "{valor}"
        );
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    // Con los 30 ingresos del día hechos se dice eso, aunque esté llena.
    prueba.olvidar_intentos().await;
    for _ in 0..30 {
        entrar(&app, CELULAR, 1, json!({})).await.token(201);
    }
    mandar("modelo", Value::Null)
        .await
        .espera(DEMASIADOS_INGRESOS);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
    prueba.pasan("24 hours").await;
    tope(&mandar("cerrar", Value::Null).await);
}

/// Copiar el `dispositivo` de otra persona de la bodega no ocupa un lugar más: es el mismo celular,
/// también si entra un vendedor. En uno nuevo, el vendedor no ve la lista ni cierra a nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_ca_05_un_vendedor_no_ve_la_lista_ni_cierra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, _) = con_abiertos(&prueba, 5).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let antes = prueba.foto_sin_intentos().await;
    for extra in [json!({}), json!({ "cerrar": sesion_id(5) })] {
        let r = entrar(&app, VENDEDOR, 6, extra).await;
        assert_eq!(tope(&r), json!([]));
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);

    entrar(&app, VENDEDOR, 5, json!({})).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 3, 4, 5]);
    tope(&entrar(&app, CELULAR, 6, json!({})).await);
    // Habiendo lugar, lo que elija un vendedor se pasa por alto.
    prueba
        .sql(
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'salir'
              WHERE right(dispositivo::text, 1) = '1'",
        )
        .await;
    let extra = json!({ "cerrar": sesion_id(2) });
    entrar(&app, VENDEDOR, 6, extra).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [2, 3, 4, 5, 6]);
}

// --- CA-2 ---

/// Con uno abierto caben cuatro: ocho a la vez, repartidos en cuatro servidores que comparten la
/// base. Quien no entra ve a los cinco que sí están.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_ocho_a_la_vez_y_entran_cuatro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (_, dueno, _) = con_abiertos(&prueba, 1).await;
    let (servidores, fuera) = (servidores(&prueba, 4), fuera(&prueba).await);
    let mut cruzadas = 0;
    for ronda in 0..20 {
        de_nuevo(&prueba, 1).await;
        let nuevos = (2..=9).map(|n| entrando(n, None)).collect();
        let (respuestas, cruzada) = cruzar(&prueba, &fuera, &servidores, nuevos, 4).await;
        cruzadas += usize::from(cruzada);
        assert_eq!(
            estados(&respuestas),
            [201, 201, 201, 201, 409, 409, 409, 409],
            "ronda {ronda}"
        );
        let hay = ver_celulares(&servidores[0], &dueno[0]).await.json(200);
        let mut hay = cuales(&hay["celulares"]);
        assert_eq!(hay.len(), 5);
        hay.sort();
        for respuesta in &respuestas {
            if respuesta.estado == 409 {
                let mut vistos = cuales(&tope(respuesta));
                vistos.sort();
                assert_eq!(vistos, hay, "ronda {ronda}");
            } else {
                let entro = listar(&servidores[1], &respuesta.token(201)).await;
                assert_eq!(entro.par(), SIN_PRODUCTOS);
            }
        }
    }
    assert!(cruzadas >= 10, "solo {cruzadas} rondas se cruzaron");
}

// --- CA-3 y CA-4 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_en_basico_entra_el_nuevo_y_sale_el_anterior(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 1).await;
    poner_plan(&prueba, "basico").await;
    // Dos sesiones de dos personas en el anterior: salen las dos.
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let del_vendedor = Abierta {
        n: 20,
        celular: VENDEDOR,
        ..la_del_dueno(1, ahora)
    };
    let del_vendedor = prueba.abrir(&del_vendedor).await;

    let segundo = entrar(&app, CELULAR, 2, json!({})).await.token(201);
    for token in [&tokens[0], &del_vendedor] {
        let r = listar(&app, token).await;
        assert_eq!(r.par(), CERRADA_POR_OTRO_CELULAR);
    }
    assert_eq!(listar(&app, &segundo).await.par(), SIN_PRODUCTOS);
    assert_eq!(
        prueba.motivos().await,
        ["1|otro_celular", "1|otro_celular", "2|-"]
    );
    // No es el dueño quien lo cerró: solo queda anotado el ingreso.
    assert_eq!(prueba.acciones(0).await, [format!("ingreso|{CELULAR}|-|2")]);

    // Volver a entrar en el mismo no cierra lo suyo, y elegir uno se pasa por alto.
    let extra = json!({ "cerrar": sesion_id(1) });
    let otra_vez = entrar(&app, CELULAR, 2, extra).await.token(201);
    for token in [&segundo, &otra_vez] {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }
    let lista = ver_celulares(&app, &otra_vez).await.json(200);
    assert_eq!(lista["tope"], 1);
    assert_eq!(cuales(&lista["celulares"]).len(), 1);

    // Un vendedor no entra, y no le cierra nada al dueño (spec 023).
    let r = entrar(&app, VENDEDOR, 3, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(prueba.sin_cerrar().await, [2]);

    // Ese motivo es el mismo aunque el dueño haya elegido.
    entrar(&app, CELULAR, 3, json!({})).await.token(201);
    let r = salir(&app, &segundo).await;
    assert_eq!(r.par(), CERRADA_POR_OTRO_CELULAR);
    let el_de_3 = prueba
        .filas("SELECT id::text FROM sesiones WHERE cerrada_en IS NULL")
        .await
        .remove(0);
    let extra = json!({ "cerrar": el_de_3 });
    entrar(&app, CELULAR, 1, extra).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1]);
    let motivos = prueba.motivos().await;
    assert!(
        motivos.contains(&"3|otro_celular".to_owned()),
        "{motivos:?}"
    );
    let cerrados = prueba.acciones(0).await;
    assert!(
        cerrados.iter().all(|fila| fila.starts_with("ingreso|")),
        "{cerrados:?}"
    );

    // Repetir el registro es entrar.
    let de_4 = con(registro_ca_01(), "dispositivo", aparato(4));
    registrar(&app, BODEGA, de_4).await.token(200);
    assert_eq!(prueba.sin_cerrar().await, [4]);
}

/// Dos en el mismo segundo, cien rondas: entran los dos y queda abierto uno, el último.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_en_el_mismo_segundo_en_basico(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    prueba.cuenta(BODEGA, CELULAR).await;
    poner_plan(&prueba, "basico").await;
    let (servidores, fuera) = (servidores(&prueba, 2), fuera(&prueba).await);
    let mut cruzadas = 0;
    for ronda in 0..100 {
        de_nuevo(&prueba, 1).await;
        let dos = vec![entrando(2, None), entrando(3, None)];
        let (respuestas, cruzada) = cruzar(&prueba, &fuera, &servidores, dos, 2).await;
        cruzadas += usize::from(cruzada);
        let mut vistos = Vec::new();
        for respuesta in &respuestas {
            let r = listar(&servidores[0], &respuesta.token(201)).await;
            if r.estado != 200 {
                assert_eq!(r.par(), CERRADA_POR_OTRO_CELULAR);
            }
            vistos.push(r.estado);
        }
        vistos.sort_unstable();
        assert_eq!(vistos, [200, 401], "ronda {ronda}");
        assert_eq!(prueba.sin_cerrar().await.len(), 1, "ronda {ronda}");
    }
    assert!(cruzadas >= 50, "solo {cruzadas} rondas se cruzaron");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_cambiar_el_plan_vale_desde_el_siguiente_ingreso(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let primero = registrar(&app, BODEGA, registro_ca_01()).await.token(201);
    let lista = ver_celulares(&app, &primero).await.json(200);
    assert_eq!(lista["tope"], 5);
    let mut tokens = vec![primero];
    for n in 2..=3 {
        tokens.push(entrar(&app, CELULAR, n, json!({})).await.token(201));
    }

    // Bajar no saca a nadie: siguen los tres, y la lista los dice aunque pasen del tope.
    poner_plan(&prueba, "basico").await;
    for token in &tokens {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }
    let lista = ver_celulares(&app, &tokens[0]).await.json(200);
    assert_eq!(lista["tope"], 1);
    assert_eq!(cuales(&lista["celulares"]).len(), 3);

    // Vuelve a entrar uno de los tres: salen los otros dos.
    entrar(&app, CELULAR, 2, json!({})).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [2]);
    for token in [&tokens[0], &tokens[2]] {
        assert_eq!(listar(&app, token).await.par(), CERRADA_POR_OTRO_CELULAR);
    }

    poner_plan(&prueba, "negocio").await;
    for n in 4..=7 {
        entrar(&app, CELULAR, n, json!({})).await.token(201);
    }
    tope(&entrar(&app, CELULAR, 8, json!({})).await);
    assert_eq!(prueba.sin_cerrar().await, [2, 4, 5, 6, 7]);
}

/// Un plan que no se conoce es una falla, no Negocio: 503 y nada cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_plan_que_no_se_conoce(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 2).await;
    prueba
        .sql("ALTER TABLE bodegas DROP CONSTRAINT bodegas_plan_check")
        .await;
    poner_plan(&prueba, "premium").await;
    let antes = prueba.foto_sin_intentos().await;
    for r in [
        entrar(&app, CELULAR, 3, json!({})).await,
        entrar(&app, CELULAR, 3, json!({ "cerrar": sesion_id(2) })).await,
        ver_celulares(&app, &tokens[0]).await,
        cerrar_celular(&app, &tokens[0], &sesion_id(2)).await,
    ] {
        assert_eq!(r.par(), NO_DISPONIBLE);
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
}

// --- CA-5 ---

/// Entrar cerrando uno. Se pierde la respuesta y se repite igual: entra y no se cierra otro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_el_dueno_entra_cerrando_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 5).await;
    let r = entrar(&app, CELULAR, 6, json!({})).await;
    let elegido = tope(&r)[2]["id"].as_str().unwrap().to_owned();
    assert_eq!(elegido, sesion_id(3));

    let extra = json!({ "cerrar": elegido });
    entrar(&app, CELULAR, 6, extra.clone()).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 4, 5, 6]);
    assert_eq!(listar(&app, &tokens[2]).await.par(), CERRADA_POR_EL_DUENO);
    let cerrado = format!("celular_cerrado|{CELULAR}|{elegido}|6");
    let entro = format!("ingreso|{CELULAR}|-|6");
    assert_eq!(prueba.acciones(0).await, [cerrado.clone(), entro.clone()]);

    let token = entrar(&app, CELULAR, 6, extra.clone()).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [1, 2, 4, 5, 6]);
    assert_eq!(prueba.acciones(0).await, [cerrado, entro.clone(), entro]);
    let lista = ver_celulares(&app, &token).await.json(200);
    assert_eq!(
        cuales(&lista["celulares"])[1..],
        [1, 2, 4, 5].map(sesion_id)
    );
    // Con ese mismo elegido, ya cerrado, otro celular no entra.
    let r = entrar(&app, CELULAR, 7, extra).await;
    assert_eq!(cuales(&tope(&r)).len(), 5);
    for n in [1, 2, 4, 5] {
        let token = &tokens[n - 1];
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS, "{n}");
    }
}

/// Cierra ese celular entero: con cualquiera de sus sesiones, de cualquier persona, y aunque haya
/// lugar de sobra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cierra_el_celular_entero_aunque_haya_lugar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 3).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let mas_nueva = Abierta {
        n: 20,
        celular: VENDEDOR,
        entro: ahora - 1,
        ..la_del_dueno(2, ahora)
    };
    let del_vendedor = prueba.abrir(&mas_nueva).await;

    let extra = json!({ "cerrar": sesion_id(2) });
    entrar(&app, CELULAR, 4, extra).await.token(201);
    for token in [&tokens[1], &del_vendedor] {
        assert_eq!(listar(&app, token).await.par(), CERRADA_POR_EL_DUENO);
    }
    assert_eq!(prueba.sin_cerrar().await, [1, 3, 4]);
    assert_eq!(
        prueba.acciones(0).await,
        [
            format!("celular_cerrado|{CELULAR}|{}|4", sesion_id(2)),
            format!("ingreso|{CELULAR}|-|4"),
        ]
    );
}

/// Elegir el mismo celular desde el que se entra se pasa por alto: ya tenía su lugar, y sus sesiones
/// de antes siguen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_elegir_el_mismo_celular_no_cierra_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 5).await;
    let extra = json!({ "cerrar": sesion_id(3) });
    entrar(&app, CELULAR, 3, extra).await.token(201);
    for token in &tokens {
        assert_eq!(listar(&app, token).await.par(), SIN_PRODUCTOS);
    }
    assert_eq!(prueba.acciones(0).await, [format!("ingreso|{CELULAR}|-|3")]);
}

/// Lo que no es de esta bodega, no existe o ya estaba cerrado se pasa por alto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_con_uno_ajeno_o_que_no_existe_no_entra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, ahora) = con_abiertos(&prueba, 5).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    // El ajeno comparte el `dispositivo` con uno de los cinco: tampoco se cierra ese.
    let ajena = Abierta {
        n: 30,
        celular: OTRO_CELULAR,
        ..la_del_dueno(4, ahora)
    };
    let ajeno = prueba.abrir(&ajena).await;
    let pase = prueba.abrir(&la_del_dueno(6, ahora)).await;
    assert_eq!(salir(&app, &pase).await.estado, 204);
    let antes = prueba.foto_sin_intentos().await;

    for cerrar in [
        sesion_id(30),
        sesion_id(99),
        // Ya cerrado, y el `dispositivo` en lugar del `id`.
        sesion_id(6),
        aparato(4),
        BODEGA.to_owned(),
    ] {
        let r = entrar(&app, CELULAR, 7, json!({ "cerrar": cerrar })).await;
        assert_eq!(tope(&r), del_409(ahora, &[1, 2, 3, 4, 5]), "{cerrar}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    assert_eq!(listar(&app, &ajeno).await.par(), SIN_PRODUCTOS);
}

/// Ocho a la vez con el mismo elegido: su lugar es uno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ocho_a_la_vez_con_el_mismo_elegido(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    prueba.cuenta(BODEGA, CELULAR).await;
    let (servidores, fuera) = (servidores(&prueba, 4), fuera(&prueba).await);
    let mut cruzadas = 0;
    for ronda in 0..10 {
        de_nuevo(&prueba, 5).await;
        let vistas = prueba.acciones(0).await.len();
        let ocho = (6..=13).map(|n| entrando(n, Some(sesion_id(2)))).collect();
        let (respuestas, cruzada) = cruzar(&prueba, &fuera, &servidores, ocho, 4).await;
        cruzadas += usize::from(cruzada);
        assert_eq!(
            estados(&respuestas),
            [201, 409, 409, 409, 409, 409, 409, 409],
            "ronda {ronda}"
        );
        for respuesta in respuestas.iter().filter(|r| r.estado == 409) {
            let vistos = cuales(&tope(respuesta));
            assert_eq!(vistos.len(), 5);
            assert!(!vistos.contains(&sesion_id(2)), "{vistos:?}");
        }
        let abiertos = prueba.sin_cerrar().await;
        assert_eq!((abiertos.len(), &abiertos[..4]), (5, &[1, 3, 4, 5][..]));
        assert_eq!(prueba.acciones(vistas).await.len(), 2, "ronda {ronda}");
    }
    assert!(cruzadas >= 5, "solo {cruzadas} rondas se cruzaron");
}

/// Con seis abiertos, puestos a mano, nunca queda afuera un dueño con su PIN.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_con_seis_abiertos_el_dueno_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, ahora) = con_abiertos(&prueba, 6).await;
    let r = entrar(&app, CELULAR, 7, json!({})).await;
    assert_eq!(tope(&r), del_409(ahora, &[1, 2, 3, 4, 5, 6]));
    entrar(&app, CELULAR, 6, json!({})).await.token(201);
    let extra = json!({ "cerrar": sesion_id(1) });
    entrar(&app, CELULAR, 7, extra).await.token(201);
    assert_eq!(prueba.sin_cerrar().await, [2, 3, 4, 5, 6, 7]);
}

// --- CA-9 ---

/// Quien tiene en la mano un celular abierto cierra los del dueño y bloquea el número con PIN
/// errados. El dueño vuelve igual, porque su celular sigue siendo conocido; y al cambiar el PIN, el
/// del otro deja de serlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_un_celular_cerrado_sigue_siendo_conocido(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, _) = con_abiertos(&prueba, 3).await;
    let [robado, mio, otro] = [&tokens[0], &tokens[1], &tokens[2]];
    for n in [2, 3] {
        cerrar_celular(&app, robado, &sesion_id(n)).await.json(200);
    }
    for _ in 0..5 {
        let r = entrar(&app, CELULAR, 9, json!({ "pin": ERRADO })).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    let sin_pase = entrar(&app, CELULAR, 2, json!({})).await;
    sin_pase.espera(DEMASIADOS_INTENTOS);

    let nuevo = entrar(&app, CELULAR, 2, json!({ "pase": mio })).await;
    let nuevo = nuevo.token(201);
    // Y desde ahí cierra al otro, aunque la pantalla que él mira sea de antes.
    cerrar_celular(&app, &nuevo, &sesion_id(1)).await.json(200);
    assert_eq!(listar(&app, robado).await.par(), CERRADA_POR_EL_DUENO);

    assert_eq!(cambiar_pin(&app, &nuevo, PIN, ERRADO).await.estado, 204);
    for pase in [robado, otro] {
        let extra = json!({ "pin": ERRADO, "pase": pase });
        let r = entrar(&app, CELULAR, 3, extra).await;
        r.espera(DEMASIADOS_INTENTOS);
    }
    let extra = json!({ "pin": ERRADO, "pase": nuevo });
    entrar(&app, CELULAR, 2, extra).await.token(201);
}

// --- CA-10 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_noventa_dias_sin_uso_no_ocupan_lugar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 4).await;
    let usada_hace = |tiempo: &str| {
        format!(
            "UPDATE sesiones SET usada_en = now() - interval '{tiempo}' WHERE id = '{}'",
            sesion_id(4)
        )
    };
    let mut quinta = la_del_dueno(5, ahora);
    quinta.usado = ahora - 2 * MINUTO - 1;
    prueba.abrir(&quinta).await;

    prueba.sql(&usada_hace("89 days 23 hours")).await;
    let lista = ver_celulares(&app, &tokens[0]).await.json(200);
    let en_orden = [1, 2, 5, 3, 4].map(sesion_id);
    assert_eq!(cuales(&lista["celulares"]), en_orden);
    let r = entrar(&app, CELULAR, 6, json!({})).await;
    assert_eq!(cuales(&tope(&r)), en_orden);

    prueba.sql(&usada_hace("90 days")).await;
    let lista = ver_celulares(&app, &tokens[0]).await.json(200);
    assert_eq!(cuales(&lista["celulares"]), [1, 2, 5, 3].map(sesion_id));
    entrar(&app, CELULAR, 6, json!({})).await.token(201);
    // Nadie lo cerró: su mensaje es el de siempre, y volver a entrar en él pide un lugar.
    assert_eq!(listar(&app, &tokens[3]).await.par(), SESION_CERRADA);
    let r = entrar(&app, CELULAR, 4, json!({})).await;
    assert_eq!(cuales(&tope(&r)).len(), 5);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_los_de_una_persona_inactiva_no_ocupan_lugar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 3).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    // El 3 lo usan los dos; el 4 y el 5, solo el vendedor.
    let mut suyos = Vec::new();
    for n in 3..=5 {
        let suya = Abierta {
            n: n + 20,
            celular: VENDEDOR,
            usado: ahora,
            ..la_del_dueno(n, ahora)
        };
        suyos.push(prueba.abrir(&suya).await);
    }
    tope(&entrar(&app, CELULAR, 6, json!({})).await);

    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    let lista = ver_celulares(&app, &tokens[0]).await.json(200);
    let mias = [1, 2, 3].map(|n| la_del_dueno(n, ahora).en_lista(n == 1));
    assert_eq!(lista, json!({ "celulares": mias, "tope": 5 }));
    for n in [6, 7] {
        entrar(&app, CELULAR, n, json!({})).await.token(201);
    }
    tope(&entrar(&app, CELULAR, 8, json!({})).await);
    for token in &suyos {
        assert_eq!(listar(&app, token).await.par(), SESION_CERRADA);
    }
}

/// A los 9 minutos no se escribe nada, a los 11 sí, y la lista lo dice.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_uso_se_anota_cada_diez_minutos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, tokens, ahora) = con_abiertos(&prueba, 2).await;
    let usada_hace = async |minutos: i64| {
        let usado = reloj() - minutos * MINUTO;
        let orden = format!(
            "UPDATE sesiones SET usada_en = timestamptz 'epoch' + {usado} * interval '1 ms'
              WHERE id = '{}'",
            sesion_id(2)
        );
        prueba.sql(&orden).await;
        usado
    };
    let el_otro = async || {
        let lista = ver_celulares(&app, &tokens[0]).await.json(200);
        lista["celulares"][1]["usado"].as_i64().unwrap()
    };
    // `xmin` cambiaría hasta con una escritura igual.
    let versiones = "SELECT xmin::text || t::text FROM sesiones t ORDER BY 1";

    let usado = usada_hace(9).await;
    let antes = prueba.filas(versiones).await;
    assert_eq!(listar(&app, &tokens[1]).await.par(), SIN_PRODUCTOS);
    assert_eq!(el_otro().await, usado);
    assert_eq!(prueba.filas(versiones).await, antes);

    usada_hace(11).await;
    let desde = reloj();
    assert_eq!(listar(&app, &tokens[1]).await.par(), SIN_PRODUCTOS);
    let anotado = prueba.filas(versiones).await;
    let usado = el_otro().await;
    assert!((desde - 1..=reloj() + 1).contains(&usado), "{usado}");
    // Solo una vez, y sin tocar cuándo entró.
    assert_eq!(listar(&app, &tokens[1]).await.par(), SIN_PRODUCTOS);
    assert_eq!(prueba.filas(versiones).await, anotado);
    let lista = ver_celulares(&app, &tokens[0]).await.json(200);
    assert_eq!(lista["celulares"][1]["entro"], ahora - 2 * DIA);
}

// --- CA-11 ---

/// La tabla de «El modelo» y lo que mandaría una app alterada. `None`: no se guarda nada.
fn modelos() -> Vec<(Value, Option<String>)> {
    let igual = |texto: &str| (json!(texto), Some(texto.to_owned()));
    let a = |n: usize| "a".repeat(n);
    vec![
        (
            json!("  Samsung   SM-A145M "),
            Some("Samsung SM-A145M".to_owned()),
        ),
        (json!("Moto\u{202e}rola"), Some("Motorola".to_owned())),
        (json!(a(45)), Some(a(40))),
        (json!(format!("{} bc", a(39))), Some(a(39))),
        (json!(a(10_000)), Some(a(40))),
        // Se corta por letras, no por bytes.
        (json!("ñ".repeat(41)), Some("ñ".repeat(40))),
        (json!(""), None),
        (json!("---"), None),
        (json!("📱📱"), None),
        (json!("Redmi\u{0}A1"), None),
        (Value::Null, None),
        igual("<b>Redmi</b> 'A1'; --"),
        igual("Redmi 23053RN02A"),
    ]
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_los_modelos_al_ingresar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.cuenta(BODEGA, CELULAR).await;
    let app = prueba.servidor(CLAVE);
    let ver = async |r: Respuesta, caso: &str| {
        let lista = ver_celulares(&app, &r.token(201)).await.json(200);
        let celulares = lista["celulares"].as_array().unwrap().clone();
        assert_eq!(celulares.len(), 1, "{caso}");
        celulares[0]["modelo"].clone()
    };
    for (modelo, guardado) in modelos() {
        let caso: String = modelo.to_string().chars().take(60).collect();
        let r = entrar(&app, CELULAR, 1, json!({ "modelo": modelo })).await;
        assert_eq!(ver(r, &caso).await, json!(guardado), "{caso}");
    }
    // Sin el campo, el de la última vez no se queda.
    let r = entrar(&app, CELULAR, 1, json!({})).await;
    assert_eq!(ver(r, "sin el campo").await, Value::Null);

    let antes = prueba.foto(None).await;
    for modelo in [json!(145), json!(true), json!(["Redmi"]), json!({})] {
        let r = entrar(&app, CELULAR, 1, json!({ "modelo": modelo })).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{modelo}");
    }
    assert_eq!(prueba.foto(None).await, antes);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_los_modelos_al_registrarse(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    for (n, (modelo, guardado)) in modelos().into_iter().enumerate() {
        prueba.olvidar_intentos().await;
        let caso: String = modelo.to_string().chars().take(60).collect();
        let bodega = format!("0b0de6a0-0000-4000-8000-{n:012}");
        let alta = registro("Bodega inventada", &format!("9004804{n:02}"), PIN);
        // Repetirlo es entrar otra vez, y también lo dice.
        for estado in [201, 200] {
            let alta = con(alta.clone(), "modelo", modelo.clone());
            let token = registrar(&app, &bodega, alta).await.token(estado);
            let lista = ver_celulares(&app, &token).await.json(200);
            assert_eq!(cuales(&lista["celulares"]).len(), 1, "{caso}");
            assert_eq!(lista["celulares"][0]["modelo"], json!(guardado), "{caso}");
        }
    }
    let alta = con(registro_ca_01(), "modelo", 145);
    assert_eq!(registrar(&app, BODEGA, alta).await.par(), PEDIDO_INVALIDO);
}
