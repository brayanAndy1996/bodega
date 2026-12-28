//! Spec 020: lo que el panel escribe en los registros, con el programa de verdad (CA-16), y que no frene las
//! ventas (CA-15).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use axum::Router;
use comun::panel::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

// --- CA-16 ---

/// Se hace de todo, bien, mal y con la base que falla con un error que trae la fila entera. Ni los registros
/// ni ningún error llevan contraseña, código, token, nombre, celular ni lo buscado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_16_ni_los_errores_ni_el_registro_llevan_datos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    prueba
        .sembrar(&Sembrada {
            nombre: "Bodega Quilcahuaman",
            ..inventada(1)
        })
        .await;
    let archivo = archivo_de_clave("panel.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "panel",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &archivo)],
    );
    programa.esperar_que_escuche();
    let al_arrancar = programa.registro();

    let mut codigos = vec![cuenta.codigo()];
    let entrado = programa.pedir("POST", INGRESO, None, Some(cuenta.ingreso(&codigos[0])));
    let token = entrado.token(201);
    let admin = Some(token.as_str());
    let vista = programa
        .pedir("GET", &ruta_bodega(1), admin, None)
        .json(200);
    let ultimo = vista["si_activas"][0].as_str().unwrap();
    let datos = datos_de_activacion("basico", 1, 7_654_321, ultimo);
    let busca = json!({ "filtro": "todas", "texto": "zzz-buscado-zzz" });
    let por_celular = json!({ "filtro": "todas", "texto": "900000001" });
    let mut errores: Vec<Respuesta> = Vec::new();

    // Lo que una persona escribe mal, también dentro de un JSON roto o con otro tipo.
    codigos.push(cuenta.codigo_malo());
    let (activa, sin_bodega) = (ruta_activacion(1, 1), ruta_activacion(9, 1));
    let roto = format!("{} {}", cuenta.clave, codigos[0]);
    for (metodo, ruta, cuerpo) in [
        ("POST", INGRESO, cuenta.ingreso(&codigos[1])),
        ("POST", INGRESO, cuenta.ingreso(&codigos[0])),
        (
            "POST",
            INGRESO,
            ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, &codigos[0]),
        ),
        (
            "POST",
            INGRESO,
            ingreso_del_panel(&cuenta.clave, "", &codigos[0]),
        ),
        (
            "POST",
            INGRESO,
            json!({ "usuario": [cuenta.clave], "clave": roto, "codigo": 1 }),
        ),
        (
            "POST",
            INGRESO,
            json!({ "usuario": EJEMPLO, &cuenta.clave: "clave" }),
        ),
        ("POST", INGRESO, json!(roto)),
        ("POST", BUSCAR, json!({ "filtro": "zzz-buscado-zzz" })),
        (
            "POST",
            BUSCAR,
            json!({ "filtro": "todas", "siguiente": "zzz-buscado-zzz" }),
        ),
        (
            "POST",
            BUSCAR,
            json!({ "filtro": "todas", "texto": "zzz-buscado-zzz".repeat(4) }),
        ),
        (
            "PUT",
            &activa,
            con(datos.clone(), "ultimo_dia", "2020-01-01"),
        ),
        ("PUT", &sin_bodega, datos.clone()),
    ] {
        let r = programa.pedir(metodo, ruta, admin, Some(cuerpo));
        assert!(
            (400..500).contains(&r.estado),
            "{metodo} {ruta}: {}",
            r.estado
        );
        errores.push(r);
    }
    programa
        .pedir("POST", BUSCAR, admin, Some(busca.clone()))
        .json(200);

    // Y con la base que falla en cada paso.
    romper_cambios(&prueba, "bodegas").await;
    errores.push(programa.pedir("PUT", &activa, admin, Some(datos.clone())));
    reparar(&prueba, "bodegas").await;
    for tabla in ["pagos_suscripcion", "bitacora_admin"] {
        romper(&prueba, tabla).await;
        errores.push(programa.pedir("PUT", &activa, admin, Some(datos.clone())));
        reparar(&prueba, tabla).await;
    }
    romper(&prueba, "sesiones_admin").await;
    codigos.push(cuenta.codigo_que_sigue());
    errores.push(programa.pedir("POST", INGRESO, None, Some(cuenta.ingreso(&codigos[2]))));
    reparar(&prueba, "sesiones_admin").await;
    romper_cambios(&prueba, "administradores").await;
    errores.push(programa.pedir("POST", INGRESO, None, Some(cuenta.ingreso(&codigos[2]))));
    reparar(&prueba, "administradores").await;
    prueba
        .sql("REVOKE SELECT ON usuarios FROM mb_plataforma")
        .await;
    for cuerpo in [busca, por_celular] {
        errores.push(programa.pedir("POST", BUSCAR, admin, Some(cuerpo)));
    }
    errores.push(programa.pedir("GET", &ruta_bodega(1), admin, None));
    for r in &errores[12..] {
        assert_eq!(r.par(), NO_DISPONIBLE);
    }
    assert_eq!(errores.len(), 12 + 8);

    let registro = programa.registro();
    assert!(registro.len() > al_arrancar.len(), "ningún fallo se anotó");
    assert!(!registro.contains("panicked"), "algo reventó: {registro}");
    let sin_guiones = cuenta.clave.replace('-', "");
    let semilla: String = cuenta.semilla.iter().map(|b| format!("{b:02x}")).collect();
    let mut secretos = vec![
        CLAVE,
        &cuenta.clave,
        &sin_guiones,
        &semilla,
        CLAVE_ERRADA,
        &token,
        "Quilcahuaman",
        "900000001",
        "zzz-buscado-zzz",
        "7654321",
        "$argon2",
        "no cabe",
    ];
    secretos.extend(codigos.iter().map(String::as_str));
    let errores = errores.iter().map(|r| ("un error", r.texto.as_str()));
    for (donde, texto) in errores.chain([("el registro", registro.as_str())]) {
        for secreto in &secretos {
            assert!(
                !texto.contains(secreto),
                "{donde} lleva un secreto: {texto}"
            );
        }
    }
}

// --- CA-15 ---

/// Otra bodega, y la que se está activando.
const VECINA: u32 = 900;
const ACTIVADA: u32 = 901;

/// Entra desde su celular y vende. Da cuánto tardó cada cosa.
async fn entra_y_vende(app: &Router, n: u32, pase: &str, v: u32) -> [Duration; 2] {
    let inicio = Instant::now();
    let r = ingresar_con_pase(app, &celular_de(n), PIN, pase).await;
    let entrar = inicio.elapsed();
    let token = r.token(201);
    let una = venta(&[otro_monto(300)], yape(), 300);
    let inicio = Instant::now();
    vender(app, &token, v, una).await.json(201);
    [entrar, inicio.elapsed()]
}

/// Con 200 búsquedas y 200 activaciones a la vez, y 200 ingresos errados desde una conexión, otra bodega
/// entra desde su celular y vende, en menos de 1 segundo cada cosa; la activada también.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_15_el_panel_no_frena_las_ventas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    prueba
        .sql(
            "INSERT INTO bodegas (id, nombre, prueba_hasta)
             SELECT ('0b0de6a0-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid, 'Bodega ' || n,
                    now() + interval '5 days'
               FROM generate_series(1, 100) n",
        )
        .await;
    let mut pases = Vec::new();
    for n in [VECINA, ACTIVADA] {
        prueba.sembrar(&inventada(n)).await;
        pases.push(prueba.sesion(&celular_de(n), &aparato(n), n).await);
    }
    // Lo que se vería al abrir cada formulario. La activada se lleva la mitad.
    let mut activaciones = Vec::new();
    for (a, n) in (1..=200).zip((1..=100).flat_map(|n| [n, ACTIVADA])) {
        let vista = ver_bodega(&app, &admin, n).await.json(200);
        let ultimo = vista["si_activas"][0].as_str().unwrap().to_owned();
        let datos = datos_de_activacion("negocio", 1, 3_000, &ultimo);
        activaciones.push((ruta_activacion(n, a), datos));
    }
    // En caliente: las conexiones ya están abiertas.
    for (v, (n, pase)) in (1..).zip([VECINA, ACTIVADA].into_iter().zip(&pases)) {
        entra_y_vende(&app, n, pase, v).await;
    }

    let atacante = desde(&app, "198.51.100.7");
    let mut avalancha = JoinSet::new();
    let mut manda = |app: &Router, metodo: &'static str, ruta: String, cuerpo: Value| {
        let (app, admin) = (app.clone(), admin.clone());
        avalancha.spawn(async move {
            let token = (ruta != INGRESO).then_some(admin.as_str());
            pedir(&app, metodo, &ruta, token, Some(cuerpo)).await.estado
        });
    };
    for (ruta, datos) in activaciones {
        manda(&app, "PUT", ruta, datos);
        let busca = json!({ "filtro": "todas", "texto": "bodega" });
        manda(&app, "POST", BUSCAR.to_owned(), busca);
        let errado = ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000");
        manda(&atacante, "POST", INGRESO.to_owned(), errado);
    }
    // Las primeras no se miden: salen cuando los 600 recién llegan.
    for (v, (n, pase)) in (3..).zip([VECINA, ACTIVADA].into_iter().zip(&pases)) {
        entra_y_vende(&app, n, pase, v).await;
    }
    let mut tardaron = Vec::new();
    for v in 5..25 {
        let cual = usize::try_from(v % 2).unwrap();
        let n = [VECINA, ACTIVADA][cual];
        tardaron.push(entra_y_vende(&app, n, &pases[cual], v).await);
        if v == 5 {
            // Todavía no respondieron todos: lo medido fue con la avalancha encima.
            let mut quedan = 600;
            while avalancha.try_join_next().is_some_and(|r| {
                r.unwrap();
                true
            }) {
                quedan -= 1;
            }
            assert!(quedan > 0, "la avalancha terminó antes de medir");
        }
    }
    let peor = tardaron.iter().flatten().max().unwrap();
    assert!(*peor < Duration::from_secs(1), "{tardaron:?}");

    // Lo que alcanzó su turno se hizo; lo demás agotó su espera. Ninguno falla de otra forma.
    let mut dieron: BTreeMap<u16, usize> = BTreeMap::new();
    while let Some(estado) = avalancha.join_next().await {
        *dieron.entry(estado.unwrap()).or_default() += 1;
    }
    assert!(
        dieron.keys().all(|e| [200, 401, 409, 429, 503].contains(e)),
        "{dieron:?}"
    );
    assert!(
        !prueba.libro_de_pagos().await.is_empty(),
        "no entró ninguna"
    );
}
