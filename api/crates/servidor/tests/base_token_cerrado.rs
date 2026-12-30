//! Un celular al que se le cerró la sesión entrega lo que vendió, y no recibe ni hace nada más
//! (spec 014, CA-3 a CA-6 y CA-8; CO-09 con el token cerrado).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::panel::{DEL_PANEL, SIN_SESION_DEL_PANEL};
use comun::vendedores::{RETIRADO, SIN_VENDEDORES_POR_EL_PLAN, vendedor_id};
use comun::*;
use datos::Base;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480319";
const PIN_NUEVO: &str = "702945";
const HORA: i64 = 60 * MINUTO;

const LECHE: u32 = 1;
const GASEOSA: u32 = 2;
const PAN: u32 = 3;
const PAPA: u32 = 4;
const CLIENTA: u32 = 1;

/// Una bodega de hace 90 días con un vendedor, una clienta y lo de CO-01, contado hace mucho. Da el
/// servidor y la hora de la que parte la prueba.
async fn bodega(prueba: &Prueba) -> (Router, i64) {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.desde_hace(BODEGA, "90 days").await;
    for (n, codigo, nombre, forma, precio, hay) in [
        (LECHE, "7751271021975", "Leche", "unidad", 450, 24),
        (GASEOSA, "96385074", "Gaseosa", "unidad", 300, 10),
        (PAN, "2413860000017", "Pan", "unidad", 30, 50),
        (PAPA, "2413860000024", "Papa", "kilo", 350, 3_000),
    ] {
        prueba
            .producto(BODEGA, &id(n), codigo, nombre, forma, precio)
            .await;
        prueba
            .mover(BODEGA, &id(n), "correccion", "conteo", hay)
            .await;
    }
    prueba
        .cliente(BODEGA, CLIENTA, "Clienta inventada", None)
        .await;
    let ya = reloj();
    prueba.anotado_a_las(ya - 89 * DIA).await;
    (prueba.servidor(CLAVE), ya)
}

/// La sesión de esa persona en el celular `n`, desde hace 10 días.
async fn sesion(prueba: &Prueba, n: u32, celular: &str, ya: i64) -> String {
    let abierta = Abierta {
        n,
        celular,
        aparato: n,
        modelo: Some(modelo(n)),
        entro: ya - 10 * DIA,
        usado: ya - HORA,
    };
    prueba.abrir(&abierta).await
}

/// CO-01, S/ 17.00: 1 leche, 3 gaseosas, «2 soles de papa» (571 g) y 5 panes.
fn co_01(pago: Value) -> Value {
    let lineas = [
        linea(LECHE, 1, 450),
        linea(GASEOSA, 3, 300),
        por_monto(PAPA, 200, 350),
        linea(PAN, 5, 30),
    ];
    venta(&lineas, pago, 1_700)
}

/// Lo que hay de cada producto, por su número.
async fn hay(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas("SELECT stock::text FROM productos ORDER BY id")
        .await
}

/// Las sesiones cerradas, enteras.
async fn cerradas(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas("SELECT t::text FROM sesiones t WHERE cerrada_en IS NOT NULL ORDER BY id")
        .await
}

// --- CA-3 ---

/// En Básico entran en otro celular y el primero queda cerrado con 6 ventas sin enviar, una de ellas
/// CO-01. Entrega las seis, y repetidas dan 200: el stock baja una vez (CO-09).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_en_basico_el_cerrado_entrega_sus_seis(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    prueba.sql("UPDATE bodegas SET plan = 'basico'").await;
    let cerrado = sesion(&prueba, 1, CELULAR, ya).await;
    let gaseosa = |cuantas: i64| venta(&[linea(GASEOSA, cuantas, 300)], yape(), cuantas * 300);
    let seis: Vec<(u32, Value, i64)> = [
        (co_01(efectivo(2_000)), 1_700),
        (gaseosa(1), 300),
        (gaseosa(2), 600),
        // S/ 2.37: 677 g a S/ 3.50 el kilo.
        (venta(&[por_peso(PAPA, 677, 350)], yape(), 237), 237),
        (
            venta(&[otro_monto(150)], json!({ "medio": "tarjeta" }), 150),
            150,
        ),
        (venta(&[linea(PAN, 10, 30)], efectivo(300), 300), 300),
    ]
    .into_iter()
    .zip(1..)
    .map(|((cuerpo, total), v)| {
        let hora = ya - 7 * HORA + i64::from(v) * HORA;
        (v, hecha_a_las(cuerpo, hora), total)
    })
    .collect();

    let otro = entrar(&app, CELULAR, 2, json!({})).await.token(201);
    assert_eq!(listar(&app, &cerrado).await.par(), CERRADA_POR_OTRO_CELULAR);
    for (v, cuerpo, total) in &seis {
        let r = vender(&app, &cerrado, *v, cuerpo.clone()).await;
        entregada(&r, 201, *v, *total);
    }
    // 24 − 1, 10 − 6, 50 − 15 y 3 000 − 571 − 677.
    let quedan = ["23", "4", "35", "1752"];
    assert_eq!(hay(&prueba).await, quedan);
    let antes = prueba.foto(None).await;
    for (v, cuerpo, total) in seis.iter().rev() {
        let otra_vez = con(cuerpo.clone(), "reloj", reloj());
        let r = vender(&app, &cerrado, *v, otra_vez).await;
        entregada(&r, 200, *v, *total);
    }
    assert_eq!(prueba.foto(None).await, antes);
    assert_eq!(hay(&prueba).await, quedan);

    // Se hicieron antes de cerrarse: cada una conserva su hora, y ninguna es rara.
    for (v, cuerpo, _) in &seis {
        let quedo = prueba.quedo(*v).await.unwrap();
        assert_eq!(quedo.hora, cuerpo["hora"].as_i64().unwrap(), "{v}");
        assert_eq!((quedo.marcas.len(), quedo.cierre), (0, None), "{v}");
        assert_eq!(quedo.persona, CELULAR, "{v}");
    }
    let suman = "SELECT count(*) || '|' || sum(total) FROM ventas";
    assert_eq!(prueba.filas(suman).await, ["6|3287"]);
    // El otro celular sigue adentro, y las ve.
    let leche = &listar(&app, &otro).await.json(200)["productos"];
    assert_eq!(leche.as_array().unwrap().len(), 4);
}

/// La misma entrega cuatro veces a la vez, por dos servidores: una 201 y tres 200, y el stock baja una
/// vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_la_misma_a_la_vez_entra_una_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let cerrado = sesion(&prueba, 1, CELULAR, ya).await;
    prueba.cerrada(1, "otro_celular", ya).await;
    let cuerpo = hecha_a_las(co_01(fiado(CLIENTA)), ya - HORA);
    let servidores = [app, prueba.servidor(CLAVE)];
    let cuatro = vec![(&*cerrado, 1, cuerpo); 4];
    let respuestas = vender_a_la_vez(&prueba, &servidores, cuatro).await;
    assert_eq!(estados(&respuestas), [200, 200, 200, 201]);
    for r in &respuestas {
        entregada(r, r.estado, 1, 1_700);
    }
    assert_eq!(hay(&prueba).await, ["23", "7", "45", "2429"]);
    assert_eq!(prueba.deudas().await[0].split('|').nth(1), Some("1700"));
}

// --- CA-4 ---

/// Un vendedor retirado con 8 ventas sin enviar: entran las 8, marcadas y a su nombre, y el dueño las ve
/// todas. La mitad se hicieron antes de retirarlo y la mitad después. Retirar llega con la 023: aquí se
/// pone a mano lo que dejará.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_retirado_con_ocho_ventas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let dueno = sesion(&prueba, 1, CELULAR, ya).await;
    let retirado = sesion(&prueba, 2, VENDEDOR, ya).await;
    let cierre = ya - DIA;
    prueba.cerrada(2, "retirado", cierre).await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    for v in 1..=8 {
        // De 4 horas antes a 4 horas después, sin pasar por la hora del cierre.
        let hora = cierre + (i64::from(v) - 4) * HORA - HORA / 2;
        let una = venta(&[linea(LECHE, 1, 450)], fiado(CLIENTA), 450);
        let armada = reloj();
        let r = vender(&app, &retirado, v, hecha_a_las(una, hora)).await;
        entregada(&r, 201, v, 450);
        let quedo = prueba.quedo(v).await.unwrap();
        // Las de después del cierre, con la hora que cuenta el servidor.
        if v > 4 {
            cerca(quedo.hora, hora, armada, &v.to_string());
        } else {
            assert_eq!(quedo.hora, hora, "{v}");
        }
        assert_eq!(quedo.persona, VENDEDOR, "{v}");
        assert_eq!(quedo.marcas, ["tras_un_cierre"], "{v}");
        assert_eq!(quedo.cierre, Some(cierre), "{v}");
    }
    assert_eq!(hay(&prueba).await[0], "16");
    assert_eq!(prueba.deudas().await[0].split('|').nth(1), Some("3600"));
    let suyos = prueba.cuentas_de_clientes().await;
    assert_eq!(suyos.len(), 8);
    assert!(suyos.iter().all(|fila| fila.ends_with(VENDEDOR)));

    let vistas = ver_marcadas(&app, &dueno, None).await.json(200);
    assert_eq!(vistas["nuevas"], 8);
    let vistas = vistas["ventas"].as_array().unwrap();
    for (marcada, v) in vistas.iter().zip((1..=8).rev()) {
        assert_eq!(marcada["venta"]["id"], venta_id(v));
        let motivo = json!({ "motivo": "tras_un_cierre", "cierre": cierre, "despues": v > 4 });
        assert_eq!(marcada["motivos"], json!([motivo]), "{v}");
    }
}

/// Por las rutas: el dueño le cierra el celular, la persona vuelve a entrar en él y después sale. Lo que
/// envía con la nueva va sin marca, abierta o cerrada; con la de antes, marcado con la hora en que se le
/// quitó el acceso, que no cambia al cerrarlo otra vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_volver_a_entrar_no_marca_y_la_primera_hora_queda(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let dueno = sesion(&prueba, 1, CELULAR, ya).await;
    let viejo = sesion(&prueba, 2, VENDEDOR, ya).await;
    let una = |dias: i64| hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 450), ya - dias * DIA);
    let antes = reloj();
    let cierra = async || {
        cerrar_celular(&app, &dueno, &sesion_id(2)).await.json(200);
        let apartada = format!(
            "SELECT floor(extract(epoch FROM apartada_en) * 1000)::bigint::text FROM sesiones
              WHERE id = '{}'",
            sesion_id(2)
        );
        prueba.filas(&apartada).await[0].parse::<i64>().unwrap()
    };
    let primera = cierra().await;
    assert!((antes..=reloj()).contains(&primera));

    let nuevo = entrar(&app, VENDEDOR, 2, json!({})).await.token(201);
    vender(&app, &nuevo, 1, una(1)).await.json(201);
    assert_eq!(salir(&app, &nuevo).await.estado, 204);
    entregada(&vender(&app, &nuevo, 2, una(2)).await, 201, 2, 450);
    entregada(&vender(&app, &viejo, 3, una(3)).await, 201, 3, 450);
    // Otra vez, ahora que ninguna sigue abierta.
    assert_eq!(cierra().await, primera);
    entregada(&vender(&app, &viejo, 4, una(4)).await, 201, 4, 450);
    for (v, cierre) in [(1, None), (2, None), (3, Some(primera)), (4, Some(primera))] {
        let quedo = prueba.quedo(v).await.unwrap();
        assert_eq!((quedo.cierre, &*quedo.persona), (cierre, VENDEDOR), "{v}");
        let hora = ya - i64::from(v) * DIA;
        assert_eq!(quedo.hora, hora, "{v}");
        assert_eq!(quedo.marcas.len(), usize::from(cierre.is_some()), "{v}");
    }
    let vistas = ver_marcadas(&app, &dueno, None).await.json(200);
    assert_eq!(vistas["nuevas"], 2);
    let motivo = json!([{ "motivo": "tras_un_cierre", "cierre": primera, "despues": false }]);
    for marcada in vistas["ventas"].as_array().unwrap() {
        assert_eq!(marcada["motivos"], motivo);
    }
}

/// Básico, alternando dos celulares por la ruta: cada uno entrega lo suyo con el token que perdió, y
/// nada llega marcado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_alternar_dos_en_basico_no_marca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _) = bodega(&prueba).await;
    prueba.sql("UPDATE bodegas SET plan = 'basico'").await;
    let mut tokens = Vec::new();
    for n in [1, 2, 1, 2] {
        tokens.push(entrar(&app, CELULAR, n, json!({})).await.token(201));
    }
    let una = venta(&[linea(LECHE, 1, 450)], yape(), 450);
    for (v, token) in (1..).zip(&tokens[..3]) {
        assert_eq!(
            listar(&app, token).await.par(),
            CERRADA_POR_OTRO_CELULAR,
            "{v}"
        );
        let r = vender(&app, token, v, hecha_a_las(una.clone(), reloj())).await;
        entregada(&r, 201, v, 450);
        assert_eq!(prueba.quedo(v).await.unwrap().marcas.len(), 0, "{v}");
    }
    assert_eq!(hay(&prueba).await[0], "21");
}

// --- CA-5 ---

/// Fía y vende con cada token cerrado: la respuesta no trae productos ni cliente, y la deuda sube igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_entrega_sin_recibir_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let abierto = sesion(&prueba, 1, CELULAR, ya).await;
    let (mut v, mut deuda) = (0, 0);
    for (n, motivo) in (2..).zip(["salir", "otro_celular", "cerrado_por_el_dueno", "retirado"]) {
        let cerrado = sesion(&prueba, n, VENDEDOR, ya).await;
        prueba.cerrada(n, motivo, ya - HORA).await;
        let antes = cerradas(&prueba).await;
        for pago in [fiado(CLIENTA), yape()] {
            v += 1;
            deuda += if v % 2 == 1 { 1_700 } else { 0 };
            let cuerpo = hecha_a_las(co_01(pago), ya - 2 * HORA);
            for estado in [201, 200] {
                let r = vender(&app, &cerrado, v, cuerpo.clone()).await;
                entregada(&r, estado, v, 1_700);
            }
        }
        let clienta = &listar_clientes(&app, &abierto, 0).await.json(200)["clientes"][0];
        assert_eq!(clienta["deuda"], deuda, "{motivo}");
        // No anota que se usó, no la abre, ni ocupa un lugar del tope.
        assert_eq!(cerradas(&prueba).await, antes, "{motivo}");
        let celulares = ver_celulares(&app, &abierto).await.json(200);
        assert_eq!(cuales(&celulares["celulares"]), [sesion_id(1)]);
    }
    assert_eq!((v, deuda), (8, 6_800));
    // 24 − 8, 10 − 24, 50 − 40 y 3 000 − 8 × 571.
    assert_eq!(hay(&prueba).await, ["16", "-14", "10", "-1568"]);

    // Lo mismo desde una sesión abierta sí trae las dos cosas.
    let r = vender(&app, &abierto, 9, co_01(fiado(CLIENTA))).await;
    let r = r.json(201);
    assert_eq!(r["productos"].as_array().unwrap().len(), 4);
    assert_eq!(r["cliente"]["deuda"], 8_500);
}

/// Con un token cerrado, por el motivo que sea, todas las demás rutas del contrato dan 401 con su mensaje
/// y nada cambia. Recorre `openapi.json`, con identificadores que existen: una ruta nueva entra sola.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_las_demas_rutas_dan_401(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let abierto = sesion(&prueba, 1, CELULAR, ya).await;
    let mut cerrados = Vec::new();
    for (n, motivo, mensaje) in [
        (2, "salir", SESION_CERRADA),
        (3, "otro_celular", CERRADA_POR_OTRO_CELULAR),
        (4, "pin_cambiado", SESION_CERRADA),
        (5, "cerrado_por_el_dueno", CERRADA_POR_EL_DUENO),
        (6, "retirado", RETIRADO),
        (7, "cambio_de_plan", CERRADA_POR_EL_PLAN),
    ] {
        // El dueño y un vendedor: ninguno llega a que le digan qué puede ver.
        for (n, celular) in [(n, CELULAR), (n + 10, VENDEDOR)] {
            let token = sesion(&prueba, n, celular, ya).await;
            prueba.cerrada(n, motivo, ya - HORA).await;
            // El plan le dice otra cosa a un vendedor (spec 023).
            let mensaje = match (motivo, celular) {
                ("cambio_de_plan", VENDEDOR) => SIN_VENDEDORES_POR_EL_PLAN,
                _ => mensaje,
            };
            cerrados.push((format!("{motivo}, {celular}"), token, mensaje));
        }
    }
    // Hay de todo: una venta fiada por el mismo celular cerrado, un pago y una llegada.
    let cuerpo = hecha_a_las(co_01(fiado(CLIENTA)), ya - 2 * HORA);
    vender(&app, &cerrados[0].1, 1, cuerpo.clone())
        .await
        .json(201);
    pagar(&app, &abierto, CLIENTA, 1, 200, "yape_plin")
        .await
        .json(201);
    recibir(&app, &abierto, 1, llegada(LECHE, 5))
        .await
        .json(201);
    // Y la leche tiene foto.
    prueba
        .foto_puesta(BODEGA, &id(LECHE), &comun::fotos::foto_id(1))
        .await;
    let antes = prueba.foto(None).await;

    let contrato = contrato();
    let que_existe = |parametro: &str| match parametro {
        "{bodega_id}" => BODEGA.to_owned(),
        "{producto_id}" => id(LECHE),
        // Una compra es su llegada.
        "{llegada_id}" | "{compra_id}" => llegada_id(1),
        "{vendedor_id}" => vendedor_id(1),
        "{correccion_id}" => correccion_id(1),
        "{venta_id}" => venta_id(1),
        "{cliente_id}" => cliente_id(CLIENTA),
        "{pago_id}" => pago_id(1),
        "{celular_id}" => sesion_id(1),
        "{foto_id}" => comun::fotos::foto_id(1),
        // 018: la Leche de CO-01.
        "{codigo}" => "7751271021975".to_owned(),
        // Todavía no hay ninguno: con la sesión cerrada no se llega a buscarlo.
        "{gasto_id}" => "9a57a000-0000-4000-8000-000000000001".to_owned(),
        // 020: con la sesión de una bodega tampoco se llega.
        "{activacion_id}" => comun::panel::activacion_id(1),
        otro => panic!("{otro}: di aquí cuál existe"),
    };
    let mut rutas = 0;
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        if operacion["security"].is_null() || operacion["operationId"] == "vender" {
            continue;
        }
        rutas += 1;
        let camino: Vec<String> = ruta
            .split('/')
            .map(|parte| {
                if parte.starts_with('{') {
                    que_existe(parte)
                } else {
                    parte.to_owned()
                }
            })
            .collect();
        let camino = camino.join("/");
        let esquema = &operacion["requestBody"]["content"]["application/json"]["schema"];
        let cuerpo = (!esquema.is_null()).then(|| ejemplo(&contrato, esquema, &id(LECHE)));
        for (caso, token, mensaje) in &cerrados {
            let r = pedir(&app, &metodo, &camino, Some(token), cuerpo.clone()).await;
            // En el panel ninguna sesión de bodega sirve, y no se dice por qué se cerró (spec 020).
            let esperado = if ruta.starts_with(DEL_PANEL) {
                SIN_SESION_DEL_PANEL
            } else {
                *mensaje
            };
            assert_eq!(r.par(), esperado, "{metodo} {ruta}, {caso}");
        }
    }
    // Las 26 del contrato, sin las 3 abiertas ni vender.
    assert!(rutas >= 22, "{rutas}");
    assert_eq!(prueba.foto(None).await, antes);
    // Entre una y otra no se abrió nada: sigue entregando, sin recibir.
    entregada(
        &vender(&app, &cerrados[0].1, 1, cuerpo).await,
        200,
        1,
        1_700,
    );
}

// --- CA-6 ---

/// Cambiar el PIN corta también la entrega: la del celular que el dueño ya había cerrado, la del que
/// cierra ese cambio, y la de uno del que había salido. La de otra persona, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_cambiar_el_pin_corta_la_entrega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let mut tokens = Vec::new();
    for (n, celular) in [
        (1, CELULAR),
        (2, CELULAR),
        (3, CELULAR),
        (4, CELULAR),
        (5, VENDEDOR),
    ] {
        tokens.push(sesion(&prueba, n, celular, ya).await);
    }
    cerrar_celular(&app, &tokens[0], &sesion_id(2))
        .await
        .json(200);
    assert_eq!(salir(&app, &tokens[2]).await.estado, 204);
    cerrar_celular(&app, &tokens[0], &sesion_id(5))
        .await
        .json(200);
    let una = |hace: i64| hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 450), ya - hace);
    // Hasta aquí, los tres cerrados entregan.
    for (v, t) in [(1, 1), (2, 2), (3, 4)] {
        entregada(&vender(&app, &tokens[t], v, una(HORA)).await, 201, v, 450);
    }

    let r = cambiar_pin(&app, &tokens[0], PIN, PIN_NUEVO).await;
    assert_eq!(r.estado, 204, "{}", r.texto);
    let antes = prueba.foto(None).await;
    for (t, v, mensaje) in [
        // Ni una nueva ni repetir la que ya entró.
        (1, 11, CERRADA_POR_EL_DUENO),
        (1, 1, CERRADA_POR_EL_DUENO),
        (2, 12, SESION_CERRADA),
        (2, 2, SESION_CERRADA),
        // Estaba abierta: la cerró este cambio.
        (3, 13, SESION_CERRADA),
    ] {
        let r = vender(&app, &tokens[t], v, una(HORA)).await;
        assert_eq!(r.par(), mensaje, "{t} {v}");
    }
    assert_eq!(prueba.foto(None).await, antes);
    entregada(&vender(&app, &tokens[4], 14, una(HORA)).await, 201, 14, 450);

    // Vuelve a entrar en su celular con el PIN nuevo, y sale lo que faltaba: ya probó quién es.
    let extra = json!({ "pin": PIN_NUEVO });
    let nuevo = entrar(&app, CELULAR, 2, extra).await.token(201);
    let faltaba = una(3 * HORA);
    let r = vender(&app, &nuevo, 15, faltaba.clone()).await.json(201);
    assert_eq!(r["productos"][0]["stock"], 24 - 5);
    let quedo = prueba.quedo(15).await.unwrap();
    assert_eq!(quedo.hora, faltaba["hora"].as_i64().unwrap());
    assert_eq!((quedo.marcas.len(), quedo.cierre), (0, None));
}

/// Tampoco entrega un token sin uso en 90 días, uno inventado, ni el de una persona inactiva con la
/// sesión sin cerrar. Con 89 días, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_cuales_no_entregan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let usada_hace = async |n: u32, dias: u32| {
        let cual = sesion_id(n);
        prueba
            .sql(&format!(
                "UPDATE sesiones SET creada_en = now() - interval '100 days',
                        usada_en = now() - interval '{dias} days' WHERE id = '{cual}'"
            ))
            .await;
    };
    let mut tokens = vec!["f".repeat(64)];
    for (n, celular) in [
        (1, CELULAR),
        (2, CELULAR),
        (3, CELULAR),
        (4, VENDEDOR),
        (5, CELULAR),
    ] {
        tokens.push(sesion(&prueba, n, celular, ya).await);
    }
    for (n, motivo) in [
        (1, "salir"),
        (2, "cerrado_por_el_dueno"),
        (5, "otro_celular"),
    ] {
        prueba.cerrada(n, motivo, ya - HORA).await;
    }
    for (n, dias) in [(1, 90), (2, 90), (3, 90), (5, 89)] {
        usada_hace(n, dias).await;
    }
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    let antes = prueba.foto(None).await;
    let una = hecha_a_las(venta(&[otro_monto(100)], yape(), 100), ya - 2 * HORA);
    for (t, mensaje) in [
        (0, SESION_CERRADA),
        (1, SESION_CERRADA),
        (2, CERRADA_POR_EL_DUENO),
        // Vencida y sin cerrar.
        (3, SESION_CERRADA),
        // De quien ya no está, sin cerrar.
        (4, SESION_CERRADA),
    ] {
        let r = vender(&app, &tokens[t], 1, una.clone()).await;
        assert_eq!(r.par(), mensaje, "{t}");
    }
    let r = poner(&app, "", &ruta_venta(1), una.clone()).await;
    assert_eq!(r.par(), SESION_CERRADA);
    assert_eq!(prueba.foto(None).await, antes);
    entregada(&vender(&app, &tokens[5], 1, una).await, 201, 1, 100);
}

// --- CA-8 ---

/// Veinte ventas que ya esperan en la base cuando el dueño cierra ese celular por otro servidor: se
/// hicieron antes del cierre, así que entran las 20, una vez cada una y sin marca. Cerrar no espera de
/// más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_veinte_en_la_fila_y_otro_servidor_lo_cierra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let (_, ya) = bodega(&prueba).await;
    let dueno = sesion(&prueba, 1, CELULAR, ya).await;
    let vende = sesion(&prueba, 2, VENDEDOR, ya).await;
    let una = venta(&[linea(LECHE, 1, 450)], yape(), 450);
    // De cada servidor solo una llega a esperar en la base: para verlas a las 20, van por veinte, que
    // comparten sus conexiones.
    let grupo = |rol, maximo| {
        PgPoolOptions::new()
            .max_connections(maximo)
            .connect_lazy_with(conexion.clone().username(rol))
    };
    let base = Base::desde_grupos(grupo("mb_tienda", 20), grupo("mb_plataforma", 2));
    let candado = con_candado(&prueba).await;
    let ventas: Vec<_> = (1..=20)
        .map(|v| {
            let app = servidor::rutas(base.clone(), ajustes(CLAVE)).unwrap();
            let (vende, una) = (vende.clone(), una.clone());
            tokio::spawn(async move { vender(&app, &vende, v, una).await })
        })
        .collect();
    let en_la_fila = esperan(&prueba, "mb_tienda", 20, &ventas).await;
    let cierre = {
        let app = prueba.servidor(CLAVE);
        tokio::spawn(async move { cerrar_celular(&app, &dueno, &sesion_id(2)).await })
    };
    let detras = esperan(&prueba, "mb_plataforma", 1, std::slice::from_ref(&cierre)).await;
    candado.rollback().await.unwrap();
    let cierre = cierre.await.unwrap();
    for (v, venta) in (1..).zip(ventas) {
        assert_eq!(venta.await.unwrap().json(201)["total"], 450, "{v}");
    }
    assert!(en_la_fila && detras, "no llegaron a cruzarse");
    assert_eq!(cuales(&cierre.json(200)["celulares"]), [sesion_id(1)]);
    let quedaron = "SELECT count(*) || '|' || count(DISTINCT id) || '|' || count(cierre)
                           || '|' || sum(cardinality(marcas)) FROM ventas";
    assert_eq!(prueba.filas(quedaron).await, ["20|20|0|0"]);
    assert_eq!(hay(&prueba).await[0], "4");
    // Ninguna respuesta se perdió, pero el celular no lo sabe: las repite ya cerrado.
    let app = prueba.servidor(CLAVE);
    for v in 1..=20 {
        let r = vender(&app, &vende, v, una.clone()).await;
        entregada(&r, 200, v, 450);
    }
    assert_eq!(hay(&prueba).await[0], "4");
}

/// Lo mismo con todo en un solo servidor: las ventas hacen fila en su memoria, y el cierre, detrás o en
/// medio. Entran las 20, una vez cada una; las que llegaron tras el cierre, marcadas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_veinte_en_la_fila_del_mismo_servidor(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let dueno = sesion(&prueba, 1, CELULAR, ya).await;
    let vende = sesion(&prueba, 2, VENDEDOR, ya).await;
    let una = venta(&[linea(LECHE, 1, 450)], yape(), 450);
    let candado = con_candado(&prueba).await;
    let mandar = |v: u32| {
        let (app, vende, una) = (app.clone(), vende.clone(), una.clone());
        tokio::spawn(async move { vender(&app, &vende, v, una).await })
    };
    let mut ventas = vec![mandar(1)];
    let la_primera = esperan(&prueba, "mb_tienda", 1, &ventas).await;
    ventas.extend((2..=10).map(mandar));
    let cierre = {
        let (app, dueno) = (app.clone(), dueno.clone());
        tokio::spawn(async move { cerrar_celular(&app, &dueno, &sesion_id(2)).await })
    };
    ventas.extend((11..=20).map(mandar));
    // Ver los celulares no hace fila: cuando contesta, el servidor ya atendió a otros de por medio.
    ver_celulares(&app, &dueno).await.json(200);
    candado.rollback().await.unwrap();
    for (v, venta) in (1..).zip(ventas) {
        assert_eq!(venta.await.unwrap().json(201)["total"], 450, "{v}");
    }
    assert!(la_primera, "la primera no llegó a esperar");
    let cierre = cierre.await.unwrap().json(200);
    assert_eq!(cuales(&cierre["celulares"]), [sesion_id(1)]);
    assert_eq!(hay(&prueba).await[0], "4");
    let quedaron = "SELECT count(*) || '|' || count(DISTINCT id) FROM ventas";
    assert_eq!(prueba.filas(quedaron).await, ["20|20"]);
    let raras = "SELECT count(*)::text FROM ventas
                  WHERE marcas NOT IN ('{}', '{tras_un_cierre}')";
    assert_eq!(prueba.filas(raras).await, ["0"]);
    // La primera ya esperaba en la base antes de que se pidiera el cierre.
    assert_eq!(prueba.quedo(1).await.unwrap().cierre, None);
    assert_eq!(listar(&app, &vende).await.par(), CERRADA_POR_EL_DUENO);
}

/// El dueño cierra desde dos celulares uno que está entregando con el pase de antes, vendiendo con el
/// abierto, mirando la lista y saliendo, por tres servidores. Cerrar toca todas las sesiones de ese
/// celular: nadie se traba, entran todas las ventas, y desde ahí las de antes van marcadas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cerrar_mientras_entrega_no_se_traba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    let fuera = PgPool::connect(&prueba.url("mb_migra")).await.unwrap();
    let servidores = [app.clone(), prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let duenos = [
        sesion(&prueba, 1, CELULAR, ya).await,
        sesion(&prueba, 2, CELULAR, ya).await,
    ];
    let una = |v: u32, token: &str| {
        let cuerpo = hecha_a_las(venta(&[linea(PAN, 1, 30)], yape(), 30), ya - 9 * DIA);
        ("PUT", ruta_venta(v), Some(token.to_owned()), Some(cuerpo))
    };
    let mut cruces = 0;
    for ronda in 1..=8_u32 {
        // Tres sesiones de un mismo celular: dos ya cerradas y una abierta.
        let celular = 10 * ronda;
        let mut suyos = Vec::new();
        for n in celular..celular + 3 {
            let abierta = Abierta {
                n,
                celular: VENDEDOR,
                aparato: celular,
                modelo: None,
                entro: ya - 10 * DIA + i64::from(n) * MINUTO,
                usado: ya - HORA,
            };
            suyos.push(prueba.abrir(&abierta).await);
        }
        for n in [celular, celular + 1] {
            prueba.cerrada(n, "salir", ya - HORA).await;
        }
        let cerrar = |dueno: &String, n| {
            let ruta = ruta_celular(&sesion_id(n));
            ("DELETE", ruta, Some(dueno.clone()), None)
        };
        let abierto = Some(suyos[2].clone());
        let v = 100 * ronda;
        let mandados = vec![
            una(v, &suyos[0]),
            cerrar(&duenos[0], celular + 2),
            una(v + 1, &suyos[2]),
            una(v + 2, &suyos[1]),
            ("GET", "/v1/productos".to_owned(), abierto.clone(), None),
            cerrar(&duenos[1], celular),
            una(v + 3, &suyos[0]),
            ("DELETE", "/v1/sesiones/actual".to_owned(), abierto, None),
            una(v + 4, &suyos[2]),
        ];
        let (r, cruzados) = cruzar(&prueba, &fuera, &servidores, mandados, 3).await;
        cruces += u32::from(cruzados);
        let caso = format!("ronda {ronda}");
        for (cual, permitidos) in [
            (0, &[201][..]),
            (1, &[200]),
            (2, &[201]),
            (3, &[201]),
            // Según si llegó antes o después de cerrarse.
            (4, &[200, 401]),
            (5, &[200]),
            (6, &[201]),
            (7, &[204, 401]),
            (8, &[201]),
        ] {
            let (estado, texto) = (r[cual].estado, &r[cual].texto);
            assert!(
                permitidos.contains(&estado),
                "{caso}, {cual}: {estado} {texto}"
            );
        }
        let distintas = format!(
            "SELECT count(*) || '|' || count(cerrada_en) || '|' || count(apartada_en)
                    || '|' || count(DISTINCT apartada_en)
               FROM sesiones WHERE dispositivo = '{}'",
            aparato(celular)
        );
        assert_eq!(prueba.filas(&distintas).await, ["3|3|3|1"], "{caso}");
        for (n, token) in (10..).zip(&suyos) {
            let cuerpo = una(v + n, token).3.unwrap();
            let r = vender(&app, token, v + n, cuerpo).await;
            entregada(&r, 201, v + n, 30);
            let marcas = prueba.quedo(v + n).await.unwrap().marcas;
            assert_eq!(marcas, ["tras_un_cierre"], "{caso}, {n}");
        }
    }
    assert!(cruces >= 4, "solo se cruzaron {cruces} de 8");
    // Ocho por ronda, y ninguna dos veces.
    assert_eq!(hay(&prueba).await[2], "-14");
    let quedaron = "SELECT count(*)::text FROM ventas";
    assert_eq!(prueba.filas(quedaron).await, ["64"]);
}

/// Lo que llega de un celular al que le quitaron el acceso va marcado también si se hizo en una sesión
/// suya anterior, de la que había salido solo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_apartado_marca_hasta_lo_de_otra_sesion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, ya) = bodega(&prueba).await;
    sesion(&prueba, 2, VENDEDOR, ya).await;
    prueba.cerrada(2, "salir", ya - 5 * DIA).await;
    let ultima = Abierta {
        n: 3,
        celular: CELULAR,
        aparato: 2,
        modelo: None,
        entro: ya - 4 * DIA,
        usado: ya - 2 * DIA,
    };
    let robado = prueba.abrir(&ultima).await;
    prueba.cerrada(3, "cerrado_por_el_dueno", ya - DIA).await;
    let una = venta(&[linea(LECHE, 1, 450)], yape(), 450);
    let r = vender(&app, &robado, 1, hecha_a_las(una, ya - 6 * DIA)).await;
    entregada(&r, 201, 1, 450);
    let quedo = prueba.quedo(1).await.unwrap();
    assert_eq!((quedo.hora, &*quedo.persona), (ya - 6 * DIA, VENDEDOR));
    assert_eq!(quedo.marcas, ["tras_un_cierre"]);
}
