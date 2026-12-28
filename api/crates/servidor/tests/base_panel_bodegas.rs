//! Spec 020: lo que el administrador ve de las bodegas (`contrato/valores.md`, «Buscar», «Estado» y «Qué se
//! ve de una bodega»; CA-7, CA-9 y CA-10). La hora de la base la pone la prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::panel::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// El administrador con su sesión, y un servidor cuya base cree que es esa hora de Lima.
async fn a_las(prueba: &Prueba, hora: &str) -> (Router, String) {
    let token = prueba.con_administrador().await;
    let app = prueba.servidor_con_reloj().await;
    prueba.son_las(hora).await;
    (app, token)
}

fn pide(filtro: &str, texto: Option<&str>) -> Value {
    json!({ "filtro": filtro, "texto": texto, "siguiente": null })
}

/// Las bodegas que da ese filtro con ese texto, por su número y en su orden.
async fn da(app: &Router, token: &str, filtro: &str, texto: Option<&str>) -> Vec<u32> {
    cuales_bodegas(&buscar(app, token, pide(filtro, texto)).await)
}

// --- CA-7 ---

/// La lista y la bodega dicen plan, estado y último día, y solo los campos del contrato: se comparan
/// enteras, en una bodega que ya vende, fía y compra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_solo_lo_que_dice_el_contrato(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-02-01 12:00:00").await;
    let una = Sembrada {
        nombre: "Bodega Ñandú",
        plan: "basico",
        pagado: Some("2027-02-06"),
        ..inventada(1)
    };
    let otra = Sembrada {
        nombre: "<img src=x onerror=alert(1)>",
        prueba: "2027-02-08",
        registrada: "2027-01-24",
        ..inventada(2)
    };
    prueba.sembrar(&una).await;
    prueba.sembrar(&otra).await;
    let bodega = bodega_id(1);
    prueba.vendedor(&bodega, "900000901").await;
    prueba
        .producto(
            &bodega,
            &id(1),
            "96385074",
            "Producto ajeno",
            "unidad",
            77_777,
        )
        .await;
    prueba
        .mover(&bodega, &id(1), "correccion", "conteo", 55_555)
        .await;
    prueba.costo(&bodega, &id(1), 66_666, 1).await;
    prueba
        .cliente(&bodega, 1, "Clienta ajena", Some("900000902"))
        .await;
    prueba.fiado(&bodega, 1, 1, 44_444, reloj()).await;

    let (una, otra) = (
        una.se_ve("activa", "2027-02-06"),
        otra.se_ve("prueba", "2027-02-08"),
    );
    let lista = buscar(&app, &token, pide("por_vencer", None)).await;
    assert_eq!(
        lista.json(200),
        json!({ "hoy": "2027-02-01", "bodegas": [una, otra], "siguiente": null })
    );
    let vista = ver_bodega(&app, &token, 1).await;
    assert_eq!(
        vista.json(200),
        json!({
            "bodega": una,
            "si_activas": [
                "2027-03-06", "2027-04-06", "2027-05-06", "2027-06-06", "2027-07-06", "2027-08-06",
                "2027-09-06", "2027-10-06", "2027-11-06", "2027-12-06", "2028-01-06", "2028-02-06",
            ],
            "deshacer": null,
            "activaciones": [],
        })
    );
    for ajeno in [
        "77777",
        "55555",
        "66666",
        "44444",
        "ajen",
        "900000901",
        "900000902",
    ] {
        assert!(!lista.texto.contains(ajeno), "{ajeno}: {}", lista.texto);
        assert!(!vista.texto.contains(ajeno), "{ajeno}: {}", vista.texto);
    }
}

/// Una bodega con pagos: del más nuevo al más viejo, con el deshecho a la vista, y cómo quedaría al
/// deshacer. Se ven 24.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_los_pagos_de_una_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2026-12-28 12:00:00").await;
    prueba.administrador(OTRO).await;
    let de_otro = prueba.sesion_del_panel(OTRO, 2).await;
    prueba.son_las("2026-12-28 12:00:00").await;
    prueba.sembrar(&inventada(1)).await;

    let primero = datos_de_activacion("basico", 1, 3_000, "2027-02-06");
    let errado = datos_de_activacion("negocio", 12, 0, "2028-02-06");
    activar(&app, &token, (1, 1), primero).await.json(200);
    activar(&app, &de_otro, (1, 2), errado).await.json(200);
    let quedo = deshacer(&app, &token, (1, 2)).await.json(200);
    let vista = ver_bodega(&app, &token, 1).await.json(200);
    assert_eq!(quedo, vista);
    let dias = [prueba.dia_del_pago(1).await, prueba.dia_del_pago(2).await];
    assert_eq!(
        vista["activaciones"],
        json!([
            {
                "id": activacion_id(2), "dia": dias[1], "administrador": OTRO, "plan": "negocio",
                "meses": 12, "monto": 0, "ultimo_dia": "2028-02-06", "deshecha": true,
            },
            {
                "id": activacion_id(1), "dia": dias[0], "administrador": EJEMPLO, "plan": "basico",
                "meses": 1, "monto": 3_000, "ultimo_dia": "2027-02-06", "deshecha": false,
            },
        ])
    );
    assert_eq!(
        vista["deshacer"],
        json!({
            "activacion_id": activacion_id(1), "plan": "negocio", "estado": "prueba",
            "ultimo_dia": "2027-01-06",
        })
    );

    // Con 25, la más vieja ya no se ve. Se deshace cada una para no llegar al tope de fechas.
    for a in 3..=25 {
        let un_mes = datos_de_activacion("negocio", 1, 3_000, "2027-03-06");
        activar(&app, &token, (1, a), un_mes).await.json(200);
        deshacer(&app, &token, (1, a)).await.json(200);
    }
    let vista = ver_bodega(&app, &token, 1).await.json(200);
    let vistos: Vec<&str> = vista["activaciones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].as_str().unwrap())
        .collect();
    let esperados: Vec<String> = (2..=25).rev().map(activacion_id).collect();
    assert_eq!(vistos, esperados);
    // Sigue pudiendo deshacerse, aunque no se vea.
    assert_eq!(vista["deshacer"]["activacion_id"], activacion_id(1));
    deshacer(&app, &token, (1, 1)).await.json(200);
}

/// Sin dueño activo no hay celular, y el del vendedor no se muestra ni se encuentra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_celular_es_el_del_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-01-02 12:00:00").await;
    prueba.sembrar(&inventada(1)).await;
    prueba.vendedor(&bodega_id(1), "900000901").await;
    let celular = async || {
        let lista = buscar(&app, &token, pide("todas", None)).await.json(200);
        let vista = ver_bodega(&app, &token, 1).await.json(200);
        assert_eq!(lista["bodegas"][0], vista["bodega"]);
        vista["bodega"]["celular"].clone()
    };
    assert_eq!(celular().await, "900000001");
    assert_eq!(da(&app, &token, "todas", Some("900000901")).await, [0; 0]);
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'dueno'")
        .await;
    assert_eq!(celular().await, Value::Null);
    assert_eq!(da(&app, &token, "todas", Some("900000001")).await, [0; 0]);
}

/// Ninguna respuesta del panel, buena o mala, se guarda en el navegador; y ninguna deja que otra página la
/// lea.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_ninguna_respuesta_se_guarda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let token = prueba.con_administrador().await;
    let cuenta = prueba.crea_al_administrador(OTRO).await;
    prueba.sembrar(&inventada(1)).await;
    let vista = ver_bodega(&app, &token, 1).await.json(200);
    let bien = datos_de_activacion("negocio", 1, 0, vista["si_activas"][0].as_str().unwrap());
    let bien = bien.to_string();
    let todas = pide("todas", None).to_string();
    let entra = cuenta.ingreso(&cuenta.codigo()).to_string();
    let nadie = ingreso_del_panel("nadie", CLAVE_ERRADA, "000000").to_string();
    let enorme = "x".repeat(20_000);
    let activa = ruta_activacion(1, 1);
    let otra = ruta_activacion(1, 7);
    let sin_bodega = ruta_bodega(9);
    let una = ruta_bodega(1);
    let token = Some(token.as_str());
    for (metodo, ruta, token, cuerpo, estado) in [
        ("POST", INGRESO, None, Some(&entra), 201),
        ("POST", INGRESO, None, Some(&nadie), 401),
        ("POST", INGRESO, None, Some(&enorme), 400),
        ("POST", INGRESO, None, None, 400),
        ("POST", BUSCAR, token, Some(&todas), 200),
        ("POST", BUSCAR, None, Some(&todas), 401),
        ("POST", BUSCAR, token, Some(&enorme), 400),
        ("GET", &una, token, None, 200),
        ("GET", &sin_bodega, token, None, 404),
        ("PUT", &activa, token, Some(&bien), 200),
        ("PUT", &otra, token, Some(&bien), 409),
        ("DELETE", &otra, token, None, 404),
        ("DELETE", &activa, token, None, 200),
        ("DELETE", SALIDA, token, None, 204),
        ("DELETE", SALIDA, token, None, 401),
    ] {
        let (r, cabeceras) = pedir_con_cabeceras(&app, metodo, ruta, token, cuerpo.cloned()).await;
        let caso = format!("{metodo} {ruta}");
        assert_eq!(r.estado, estado, "{caso}: {}", r.texto);
        let guarda: Vec<_> = cabeceras.get_all("cache-control").iter().collect();
        assert_eq!(guarda, ["no-store"], "{caso}, {estado}");
        let de_otra_pagina = cabeceras
            .keys()
            .any(|nombre| nombre.as_str().starts_with("access-control-"));
        assert!(!de_otra_pagina, "{caso}: {cabeceras:?}");
    }
    // Lo que pregunta un navegador antes de usar la API desde otra página: no se le da permiso.
    for ruta in [INGRESO, BUSCAR, &activa] {
        let (r, cabeceras) = pedir_con_cabeceras(&app, "OPTIONS", ruta, None, None).await;
        assert!(r.estado >= 400, "{ruta}: {}", r.estado);
        assert!(cabeceras.get("access-control-allow-origin").is_none());
    }
}

// --- CA-10 ---

/// «Estado», fila por fila, un segundo antes y al llegar las 00:00 de Lima. Con último día pagado
/// 2027-02-06 y prueba hasta el 2027-01-06.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_estado_cambia_a_las_cero_horas_de_lima(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-01-01 00:00:00").await;
    let en_prueba = inventada(1);
    let pagada = Sembrada {
        pagado: Some("2027-02-06"),
        ..inventada(2)
    };
    // Pagó y todavía le quedaba más prueba: manda la más lejana.
    let con_mas_prueba = Sembrada {
        prueba: "2027-02-10",
        pagado: Some("2027-02-06"),
        ..inventada(3)
    };
    for bodega in [&en_prueba, &pagada, &con_mas_prueba] {
        prueba.sembrar(bodega).await;
    }
    for (hora, hoy, estados) in [
        (
            "2027-01-06 23:59:59",
            "2027-01-06",
            ["prueba", "activa", "activa"],
        ),
        (
            "2027-01-07 00:00:00",
            "2027-01-07",
            ["gracia", "activa", "activa"],
        ),
        (
            "2027-01-11 23:59:59",
            "2027-01-11",
            ["gracia", "activa", "activa"],
        ),
        (
            "2027-01-12 00:00:00",
            "2027-01-12",
            ["solo_ver", "activa", "activa"],
        ),
        (
            "2027-02-06 23:59:59",
            "2027-02-06",
            ["solo_ver", "activa", "activa"],
        ),
        (
            "2027-02-07 00:00:00",
            "2027-02-07",
            ["solo_ver", "gracia", "prueba"],
        ),
        (
            "2027-02-10 23:59:59",
            "2027-02-10",
            ["solo_ver", "gracia", "prueba"],
        ),
        (
            "2027-02-11 00:00:00",
            "2027-02-11",
            ["solo_ver", "gracia", "gracia"],
        ),
        (
            "2027-02-11 23:59:59",
            "2027-02-11",
            ["solo_ver", "gracia", "gracia"],
        ),
        (
            "2027-02-12 00:00:00",
            "2027-02-12",
            ["solo_ver", "solo_ver", "gracia"],
        ),
        (
            "2027-02-15 23:59:59",
            "2027-02-15",
            ["solo_ver", "solo_ver", "gracia"],
        ),
        (
            "2027-02-16 00:00:00",
            "2027-02-16",
            ["solo_ver", "solo_ver", "solo_ver"],
        ),
    ] {
        prueba.son_las(hora).await;
        let lista = buscar(&app, &token, pide("todas", None)).await.json(200);
        assert_eq!(
            lista["hoy"], hoy,
            "a las {hora}: ¿el día de la base sale de now()?"
        );
        let ultimos = ["2027-01-06", "2027-02-06", "2027-02-10"];
        let esperadas: Vec<Value> = [&en_prueba, &pagada, &con_mas_prueba]
            .into_iter()
            .zip(estados)
            .zip(ultimos)
            .map(|((bodega, estado), ultimo)| bodega.se_ve(estado, ultimo))
            .collect();
        assert_eq!(lista["bodegas"], json!(esperadas), "a las {hora}");
        for (n, esperada) in (1..).zip(&esperadas) {
            let vista = ver_bodega(&app, &token, n).await.json(200);
            assert_eq!(vista["bodega"], *esperada, "a las {hora}");
        }
        // El filtro dice lo mismo que el estado.
        let en_solo_ver: Vec<u32> = (1..)
            .zip(estados)
            .filter(|(_, estado)| *estado == "solo_ver")
            .map(|(n, _)| n)
            .collect();
        let mut hallado = da(&app, &token, "solo_ver", None).await;
        hallado.sort_unstable();
        assert_eq!(hallado, en_solo_ver, "a las {hora}");
    }
}

// --- CA-9 ---

/// «Buscar»: qué bodegas da cada filtro y en qué orden. El identificador va al revés que las fechas, para
/// que no salga bien por casualidad.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cada_filtro_da_las_suyas_en_su_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-02-10 12:00:00").await;
    for (n, prueba_hasta, pagado, registrada) in [
        // Vencida hace 6 días, y hace 5: la última en gracia.
        (20, "2027-02-04", None, "2027-01-20"),
        (19, "2027-01-06", Some("2027-02-05"), "2027-01-03"),
        (18, "2027-02-09", None, "2027-01-25"),
        // Vence hoy, dentro de 7 días y dentro de 8.
        (17, "2027-01-06", Some("2027-02-10"), "2027-01-04"),
        (16, "2027-02-17", None, "2027-02-02"),
        (15, "2027-01-06", Some("2027-02-18"), "2027-01-05"),
        // Le queda mucho pagado, aunque su prueba venza pronto; y al revés.
        (14, "2027-02-11", Some("2028-01-06"), "2027-01-06"),
        (13, "2027-02-12", Some("2027-02-01"), "2027-01-07"),
        // Hace mucho.
        (12, "2026-06-01", None, "2026-05-17"),
        // Dos que vencen el mismo día y se registraron a la misma hora.
        (11, "2027-02-13", None, "2027-01-29"),
        (10, "2027-02-13", None, "2027-01-29"),
        (9, "2027-02-03", None, "2027-01-19"),
        (8, "2027-02-03", None, "2027-01-19"),
    ] {
        let bodega = Sembrada {
            prueba: prueba_hasta,
            pagado,
            registrada,
            ..inventada(n)
        };
        prueba.sembrar(&bodega).await;
    }
    assert_eq!(
        da(&app, &token, "por_vencer", None).await,
        [19, 18, 17, 13, 10, 11, 16]
    );
    assert_eq!(da(&app, &token, "solo_ver", None).await, [20, 8, 9, 12]);
    assert_eq!(
        da(&app, &token, "todas", None).await,
        [16, 10, 11, 18, 20, 8, 9, 13, 14, 15, 17, 19, 12]
    );
}

/// «Texto», caso por caso.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_que_encuentra_cada_texto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-01-02 12:00:00").await;
    for (n, nombre) in [
        (1, "Bodega Ñandú"),
        (2, "EL ÁGUILA DE ORO"),
        (3, "Rebaja 50%"),
        (4, "Rebaja 500"),
        (5, "La_Esquina"),
        (6, "La Esquina"),
        (7, "D'Oro \"La Reina\""),
        (8, "Barra\\Invertida"),
        (9, "Güisqui 900"),
        (10, "<img src=x onerror=alert(1)>"),
        (123, "Bodega 24"),
    ] {
        prueba
            .sembrar(&Sembrada {
                nombre,
                ..inventada(n)
            })
            .await;
    }
    let todas = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 123];
    let nadie: [u32; 0] = [];
    for (texto, esperadas) in [
        // Sin mirar mayúsculas ni tildes, en los dos sentidos.
        ("nandu", &[1][..]),
        ("ÑANDÚ", &[1]),
        ("ñandu", &[1]),
        ("aguila", &[2]),
        ("Águila de", &[2]),
        ("oro", &[2, 7]),
        ("guisqui", &[9]),
        ("dega", &[1, 123]),
        ("  nandu  ", &[1]),
        // Letras comunes, no comodines.
        ("%", &[3]),
        ("50%", &[3]),
        ("_", &[5]),
        ("la_e", &[5]),
        ("la e", &[6]),
        ("\\", &[8]),
        ("barra\\i", &[8]),
        ("'", &[7]),
        ("\"la", &[7]),
        ("' OR '1'='1", &nadie),
        ("'; DROP TABLE bodegas; --", &nadie),
        ("<img", &[10]),
        // Menos de 3 cifras, o con alguna letra: en el nombre.
        ("24", &[123]),
        ("50", &[3, 4]),
        ("9", &[9]),
        ("Rebaja 500", &[4]),
        ("guisqui 900", &[9]),
        ("a 900000123", &nadie),
        // 3 cifras o más y ninguna letra: en el celular, en cualquier parte.
        ("900000123", &[123]),
        ("900 000 123", &[123]),
        ("900-000-123", &[123]),
        ("+51 900 000 123", &[123]),
        ("+51900000123", &[123]),
        ("0123", &[123]),
        ("000 010", &[10]),
        ("900", &todas),
        ("500", &nadie),
        ("901", &nadie),
        // Como no enviarlo.
        ("", &todas),
        ("   ", &todas),
        ("nada que ver", &nadie),
    ] {
        let mut hay = da(&app, &token, "todas", Some(texto)).await;
        hay.sort_unstable();
        assert_eq!(hay, esperadas, "{texto:?}");
    }
    // El texto y el filtro valen los dos.
    prueba.son_las("2027-01-20 12:00:00").await;
    prueba
        .sembrar(&Sembrada {
            nombre: "El Ñandú pagado",
            pagado: Some("2027-01-25"),
            ..inventada(200)
        })
        .await;
    assert_eq!(da(&app, &token, "por_vencer", Some("nandu")).await, [200]);
    assert_eq!(da(&app, &token, "solo_ver", Some("nandu")).await, [1]);
    assert_eq!(
        da(&app, &token, "por_vencer", Some("900000001")).await,
        nadie
    );
}

/// El celular se lee como al registrarse, también a medio escribir: `+51` de adelante se quita, y un `51`
/// sin `+` solo si quedan 11 cifras. Con menos es parte del número.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_celular_con_51_a_medio_escribir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-01-02 12:00:00").await;
    for (n, celular) in [
        (1, "951900001"),
        (2, "900000051"),
        (3, "919000002"),
        (4, "900000519"),
    ] {
        prueba.sembrar(&inventada(n)).await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET celular = '{celular}' WHERE bodega_id = '{}'",
                bodega_id(n)
            ))
            .await;
    }
    for (texto, esperadas) in [
        ("+51 951 900", &[1][..]),
        ("+51951900", &[1]),
        ("(+51) 951", &[1]),
        ("(+51) 951-900.001", &[1]),
        ("+51 900", &[1, 2, 3, 4]),
        ("+51 900 000 5", &[4]),
        // Sin `+` y con 11 cifras, también.
        ("51951900001", &[1]),
        ("(51) 900 000 519", &[4]),
        // Con menos, el `51` es parte del número: no se busca 900, ni 9.
        ("51 900", &[1]),
        ("519", &[1, 4]),
        ("51 951 900 00", &[]),
        ("0051", &[2, 4]),
        ("951 900", &[1]),
    ] {
        let mut hay = da(&app, &token, "todas", Some(texto)).await;
        hay.sort_unstable();
        assert_eq!(hay, esperadas, "{texto:?}");
    }
}

/// 40 letras como máximo, contadas en letras y no en bytes, después de quitar los espacios de los extremos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_texto_tiene_40_letras_como_maximo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-01-02 12:00:00").await;
    let nombre = "ñ".repeat(40);
    prueba
        .sembrar(&Sembrada {
            nombre: &nombre,
            ..inventada(1)
        })
        .await;
    assert_eq!(da(&app, &token, "todas", Some(&nombre)).await, [1]);
    let rodeado = format!("{0}{nombre}{0}", " ".repeat(30));
    assert_eq!(da(&app, &token, "todas", Some(&rodeado)).await, [1]);
    // Muchos espacios son como no enviarlo.
    assert_eq!(da(&app, &token, "todas", Some(&" ".repeat(60))).await, [1]);
    for largo in [
        // Los de adentro sí cuentan.
        format!("a{}a", " ".repeat(39)),
        format!("  {}  ", "ñ".repeat(41)),
        "ñ".repeat(41),
        "a".repeat(41),
        "9".repeat(41),
        "a".repeat(9_000),
    ] {
        let r = buscar(&app, &token, pide("todas", Some(&largo))).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{} letras", largo.chars().count());
    }
}

/// `cuantas` bodegas que vencen, y se registraron, de a cuatro por fecha.
async fn muchas(prueba: &Prueba, desde: u32, cuantas: u32) {
    let hasta = desde + cuantas - 1;
    prueba
        .sql(&format!(
            "INSERT INTO bodegas (id, nombre, prueba_hasta, creada_en)
             SELECT ('0b0de6a0-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid, 'Bodega ' || n,
                    timestamptz '2027-02-05 00:00-05' + n / 4 * interval '1 day',
                    timestamptz '2026-12-01 10:00-05' + n / 4 * interval '1 minute'
               FROM generate_series({desde}, {hasta}) n;
             INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             SELECT ('0b0de6a0-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    '900' || lpad(n::text, 6, '0'), 'dueno', 'no se usa'
               FROM generate_series({desde}, {hasta}) n"
        ))
        .await;
}

/// Todas las páginas de ese filtro. Entre la primera y la segunda se registra la 999.
async fn paginas(prueba: &Prueba, app: &Router, token: &str, filtro: &str) -> Vec<Vec<u32>> {
    let mut paginas = Vec::new();
    let mut siguiente = Value::Null;
    loop {
        let cuerpo = con(pide(filtro, None), "siguiente", siguiente);
        let r = buscar(app, token, cuerpo).await;
        paginas.push(cuales_bodegas(&r));
        siguiente = r.json(200)["siguiente"].clone();
        if siguiente.is_null() {
            return paginas;
        }
        let forma = siguiente.as_str().unwrap();
        let (orden, bodega) = forma.split_once('.').expect("otra forma");
        assert!(
            (1..=16).contains(&orden.len()) && orden.bytes().all(|b| b.is_ascii_digit()),
            "{forma}"
        );
        assert_eq!(bodega.len(), 36, "{forma}");
        assert!(paginas.len() < 10, "nunca termina");
        if paginas.len() == 1 {
            prueba
                .sembrar(&Sembrada {
                    prueba: "2027-02-10",
                    registrada: "2027-02-10",
                    ..inventada(999)
                })
                .await;
        }
    }
}

/// Con 120 bodegas, tres páginas traen cada una una vez, aunque en medio se registre otra. Con los tres
/// filtros, y con varias a la misma fecha justo donde se corta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_tres_paginas_traen_cada_una_una_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-02-10 12:00:00").await;
    muchas(&prueba, 1, 120).await;
    for (filtro, plazo) in [
        ("todas", "prueba_hasta"),
        // En gracia o por vencer: 13 días para 30 grupos de cuatro; varios grupos comparten fecha.
        (
            "por_vencer",
            "timestamptz '2027-02-06 00:00-05' + right(id::text, 6)::int / 10 * interval '1 day'",
        ),
        (
            "solo_ver",
            "timestamptz '2027-02-05 00:00-05' - right(id::text, 6)::int / 7 * interval '1 day'",
        ),
    ] {
        prueba
            .sql(&format!(
                "DELETE FROM bodegas WHERE id = '{}'; UPDATE bodegas SET prueba_hasta = {plazo}",
                bodega_id(999)
            ))
            .await;
        let paginas = paginas(&prueba, &app, &token, filtro).await;
        let mut vistas: Vec<u32> = paginas.concat();
        // La nueva sale una vez o ninguna, según dónde le toque.
        let nuevas = vistas.iter().filter(|n| **n == 999).count();
        assert!(nuevas <= 1, "{filtro}: {nuevas} veces la nueva");
        vistas.retain(|n| *n != 999);
        vistas.sort_unstable();
        assert_eq!(vistas, (1..=120).collect::<Vec<_>>(), "{filtro}");
        let largos: Vec<usize> = paginas.iter().map(Vec::len).collect();
        assert_eq!(largos, [50, 50, 20 + nuevas], "{filtro}");
    }
}

/// Si justo se acaban, no se ofrece otra página; y lo que no es un lugar no se entiende.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_final_y_un_lugar_inventado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = a_las(&prueba, "2027-02-10 12:00:00").await;
    let vacia = buscar(&app, &token, pide("todas", None)).await.json(200);
    assert_eq!(
        vacia,
        json!({ "hoy": "2027-02-10", "bodegas": [], "siguiente": null })
    );
    muchas(&prueba, 1, 50).await;
    let justa = buscar(&app, &token, pide("todas", None)).await.json(200);
    assert_eq!(justa["bodegas"].as_array().unwrap().len(), 50);
    assert_eq!(justa["siguiente"], Value::Null);
    muchas(&prueba, 51, 1).await;
    let ya_no = buscar(&app, &token, pide("todas", None)).await.json(200);
    let bueno = ya_no["siguiente"].as_str().unwrap().to_owned();
    let (orden, bodega) = bueno.split_once('.').unwrap();
    for malo in [
        "".to_owned(),
        "0".to_owned(),
        orden.to_owned(),
        bodega.to_owned(),
        format!("{orden}."),
        format!(".{bodega}"),
        format!("-{orden}.{bodega}"),
        format!("{orden}.{}", &bodega[1..]),
        format!("99999999999999999.{bodega}"),
        format!("{orden}.{bodega}.1"),
        format!("{orden} .{bodega}"),
        "1.' OR true --".to_owned(),
    ] {
        let cuerpo = con(pide("todas", None), "siguiente", malo.clone());
        let r = buscar(&app, &token, cuerpo).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{malo:?}");
    }
    let cuerpo = con(pide("todas", None), "siguiente", bueno);
    let ultima = buscar(&app, &token, cuerpo).await;
    assert_eq!(cuales_bodegas(&ultima).len(), 1);
}
