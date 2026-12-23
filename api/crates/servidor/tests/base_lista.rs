//! La lista de ventas de un día por la ruta, con la base en marcha (spec 009: CA-5 a CA-9 y CA-13;
//! `contrato/valores.md`, «La lista»). Anular está en `base_anulacion.rs`, y lo que no llega a la base,
//! en `hechas.rs`. Los montos esperados están sacados a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_VENDEDOR: &str = "900480320";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";

/// Los del mostrador, del 1 al 4: código, nombre, cómo se vende, precio y lo que hay.
const MOSTRADOR: [(&str, &str, &str, i64, i64); 4] = [
    ("7751271021975", "Leche Gloria 400 g", "unidad", 450, 24),
    ("96385074", "Gaseosa 500 ml", "unidad", 300, 24),
    ("7750000000014", "Pan francés", "unidad", 30, 24),
    ("2413860000017", "Papa amarilla", "kilo", 350, 3_000),
];
const LECHE: u32 = 1;
const PAPA: u32 = 4;

/// Pone los cuatro en la base de esa bodega, que existe desde hace 90 días.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for (n, (codigo, nombre, forma, precio, hay)) in (1..).zip(MOSTRADOR) {
        prueba
            .producto(bodega, &id(n), codigo, nombre, forma, precio)
            .await;
        prueba
            .mover(bodega, &id(n), "correccion", "conteo", hay)
            .await;
    }
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '90 days' WHERE id = '{bodega}'"
        ))
        .await;
}

async fn con_mostrador(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    sembrar(prueba, BODEGA).await;
    (app, token)
}

/// El día de hace `hace` días en Lima, según la base. Con un número negativo, uno que no llega.
async fn dia(prueba: &Prueba, hace: i64) -> String {
    let consulta =
        format!("SELECT ((now() AT TIME ZONE 'America/Lima')::date - ({hace})::int)::text");
    prueba.filas(&consulta).await.remove(0)
}

/// Esa hora de ese día en Lima, en milisegundos desde 1970.
async fn momento(prueba: &Prueba, dia: &str, hora: &str) -> i64 {
    let consulta = format!(
        "SELECT (extract(epoch FROM (timestamp '{dia} {hora}') AT TIME ZONE 'America/Lima')
                 * 1000)::bigint::text"
    );
    prueba.filas(&consulta).await[0].parse().unwrap()
}

/// CO-01: 1 leche, 3 gaseosas, «2 soles de papa» y 5 panes, y paga con S/ 20.
fn co_01() -> Value {
    let lineas = [
        linea(LECHE, 1, 450),
        linea(2, 3, 300),
        por_monto(PAPA, 200, 350),
        linea(3, 5, 30),
    ];
    venta(&lineas, efectivo(2_000), 1_700)
}

/// S/ 1.00 sin producto: una venta que no mueve nada.
fn un_sol() -> Value {
    venta(&[otro_monto(100)], yape(), 100)
}

/// La guarda como hecha a esa hora.
async fn vender_a_las(app: &Router, token: &str, v: u32, cuerpo: Value, hora: i64) {
    let cuerpo = con(cuerpo, "hora", hora);
    vender(app, token, v, cuerpo).await.json(201);
}

async fn lista(app: &Router, token: &str, consulta: &str) -> Value {
    ventas_del_dia(app, token, consulta).await.json(200)
}

/// Los números de las ventas de una página, en su orden.
fn numeros(pagina: &Value) -> Vec<u32> {
    let ventas = pagina["ventas"].as_array().unwrap();
    ventas
        .iter()
        .map(|venta| venta["id"].as_str().unwrap()[24..].parse().unwrap())
        .collect()
}

/// Las páginas de un día, pidiendo cada una con la última recibida, hasta que no falta ninguna.
async fn paginas(app: &Router, token: &str, dia: &str) -> Vec<Value> {
    let mut paginas = vec![lista(app, token, &format!("dia={dia}")).await];
    while paginas.last().unwrap()["hay_mas"] == true {
        let ultima = numeros(paginas.last().unwrap()).pop().unwrap();
        let consulta = format!("dia={dia}&despues_de={}", venta_id(ultima));
        paginas.push(lista(app, token, &consulta).await);
        assert!(paginas.len() <= 100, "no termina");
    }
    paginas
}

fn suma(ventas: i64, vendido: i64, anuladas: i64, anulado: i64) -> Value {
    json!({ "ventas": ventas, "vendido": vendido, "anuladas": anuladas, "anulado": anulado })
}

// --- CA-5 ---

/// CO-01, 677 g de papa y «Otro monto»: S/ 17.00, S/ 2.30 y S/ 1.50. Anulada la segunda, sigue en su
/// lugar y sale de la suma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_tres_ventas_y_una_anulada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let ayer = dia(&prueba, 1).await;
    let hora = momento(&prueba, &ayer, "10:40:00.123").await;
    let papa = venta(&[por_peso(PAPA, 677, 350)], efectivo(500), 230);
    let suelto = venta(&[otro_monto(150)], yape(), 150);
    // Llegan en otro orden: vale la hora en que se vendió.
    vender_a_las(&app, &token, 3, suelto, hora + 120_000).await;
    vender_a_las(&app, &token, 1, co_01(), hora - 60_000).await;
    vender_a_las(&app, &token, 2, papa, hora).await;

    let vista = lista(&app, &token, &format!("dia={ayer}")).await;
    let mut ventas = json!([
        {
            "id": venta_id(3), "hora": hora + 120_000, "primero": "Otro monto", "lineas": 1,
            "medio": "yape_plin", "total": 150, "anulada": false,
        },
        {
            "id": venta_id(2), "hora": hora, "primero": "Papa amarilla", "lineas": 1,
            "medio": "efectivo", "total": 230, "anulada": false,
        },
        {
            "id": venta_id(1), "hora": hora - 60_000, "primero": "Leche Gloria 400 g",
            "lineas": 4, "medio": "efectivo", "total": 1_700, "anulada": false,
        },
    ]);
    let entera = |suma: Value, ventas: &Value| {
        json!({
            "dia": ayer, "hoy": vista["hoy"], "anterior": null, "siguiente": vista["hoy"],
            "suma": suma, "ventas": ventas, "hay_mas": false,
        })
    };
    assert_eq!(vista, entera(suma(3, 2_080, 0, 0), &ventas));

    anular(&app, &token, 2).await.json(201);
    ventas[1]["anulada"] = json!(true);
    let vista = lista(&app, &token, &format!("dia={ayer}")).await;
    assert_eq!(vista, entera(suma(2, 1_850, 1, 230), &ventas));

    // Con tarjeta, y el nombre es el de la primera línea aunque después cambie el del catálogo.
    let tarjeta = json!({ "medio": "tarjeta" });
    let otra = venta(&[linea(3, 2, 30), linea(LECHE, 1, 450)], tarjeta, 510);
    vender_a_las(&app, &token, 4, otra, hora + 180_000).await;
    prueba
        .sql("UPDATE productos SET nombre = 'Pan de yema' WHERE precio = 30")
        .await;
    let vista = lista(&app, &token, &format!("dia={ayer}")).await;
    assert_eq!(
        vista["ventas"][0],
        json!({
            "id": venta_id(4), "hora": hora + 180_000, "primero": "Pan francés", "lineas": 2,
            "medio": "tarjeta", "total": 510, "anulada": false,
        })
    );
    assert_eq!(vista["suma"], suma(3, 2_360, 1, 230));

    // Con todas anuladas no queda nada vendido, y las cuatro siguen ahí.
    for v in [1, 3, 4] {
        anular(&app, &token, v).await.json(201);
    }
    let vista = lista(&app, &token, &format!("dia={ayer}")).await;
    assert_eq!(vista["suma"], suma(0, 0, 4, 2_590));
    assert_eq!(numeros(&vista), [4, 3, 2, 1]);
}

// --- CA-6 ---

/// 120 ventas de un día, y las 10 que caen a los dos lados del borde de la primera página, en el mismo
/// instante: 50, 50 y 20, cada una una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_ciento_veinte_en_tres_paginas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let ayer = dia(&prueba, 1).await;
    let nueve = momento(&prueba, &ayer, "09:00:00").await;
    // La `v` va un minuto después de la `v - 1`, menos de la 66 a la 75, que van juntas: en la lista
    // son de la 46 a la 55, y entre ellas manda el identificador.
    let hora = |v: u32| nueve + 60_000 * i64::from(if (66..=75).contains(&v) { 66 } else { v });
    // Llegan salteadas: 7 no divide a 121, así que pasa una vez por cada una.
    for k in 1..=120 {
        let v = k * 7 % 121;
        vender_a_las(&app, &token, v, un_sol(), hora(v)).await;
    }
    // Una anulada en cada página, y la suma lo dice en las tres.
    for v in [100, 50, 5] {
        anular(&app, &token, v).await.json(201);
    }
    let vistas = paginas(&app, &token, &ayer).await;
    let cuantas: Vec<usize> = vistas.iter().map(|p| numeros(p).len()).collect();
    assert_eq!(cuantas, [50, 50, 20]);
    let vistos: Vec<u32> = vistas.iter().flat_map(numeros).collect();
    assert_eq!(vistos, (1..=120).rev().collect::<Vec<_>>());
    for (pagina, hay_mas) in vistas.iter().zip([true, true, false]) {
        assert_eq!(pagina["suma"], suma(117, 11_700, 3, 300));
        assert_eq!(pagina["hay_mas"], hay_mas);
        assert_eq!(pagina["dia"], ayer.as_str());
        assert_eq!(pagina["anterior"], vistas[0]["anterior"]);
        assert_eq!(pagina["siguiente"], vistas[0]["siguiente"]);
    }

    // Con la primera página en la mano entran tres atrasadas: una más nueva que todas, otra en el
    // mismo instante que la última recibida y ya pasada, y otra que toca más abajo.
    vender_a_las(&app, &token, 500, un_sol(), hora(120) + 1_000).await;
    vender_a_las(&app, &token, 501, un_sol(), hora(71)).await;
    vender_a_las(&app, &token, 502, un_sol(), hora(30) + 1_000).await;
    let mut siguen = Vec::new();
    let mut ultima = 71;
    loop {
        let consulta = format!("dia={ayer}&despues_de={}", venta_id(ultima));
        let pagina = lista(&app, &token, &consulta).await;
        assert_eq!(pagina["suma"], suma(120, 12_000, 3, 300));
        siguen.extend(numeros(&pagina));
        ultima = *siguen.last().unwrap();
        if pagina["hay_mas"] == false {
            break;
        }
    }
    // De la 70 a la 1, como si nada, y la que tocaba, en su sitio.
    let mut esperadas: Vec<u32> = (1..=70).rev().collect();
    esperadas.insert(40, 502);
    assert_eq!(siguen, esperadas);
    // Al pedir la primera otra vez, están las tres.
    let vistos: Vec<u32> = paginas(&app, &token, &ayer)
        .await
        .iter()
        .flat_map(numeros)
        .collect();
    assert_eq!(vistos.len(), 123);
    assert_eq!(vistos[0], 500);
    assert_eq!(vistos[46], 501);
}

/// Con 50 justas no falta otra página; con 51, sí. Después de la última no hay nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_el_borde_de_una_pagina(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let ayer = dia(&prueba, 1).await;
    // Todas en el mismo instante: solo manda el identificador.
    let nueve = momento(&prueba, &ayer, "09:00:00").await;
    for v in 1..=50 {
        vender_a_las(&app, &token, v, un_sol(), nueve).await;
    }
    let vistas = paginas(&app, &token, &ayer).await;
    assert_eq!(vistas.len(), 1);
    assert_eq!(numeros(&vistas[0]), (1..=50).rev().collect::<Vec<_>>());
    let consulta = format!("dia={ayer}&despues_de={}", venta_id(1));
    let despues = lista(&app, &token, &consulta).await;
    assert_eq!(numeros(&despues), [0_u32; 0]);
    assert_eq!(despues["hay_mas"], false);
    assert_eq!(despues["suma"], suma(50, 5_000, 0, 0));

    vender_a_las(&app, &token, 51, un_sol(), nueve).await;
    let vistas = paginas(&app, &token, &ayer).await;
    assert_eq!(vistas.len(), 2);
    assert_eq!(numeros(&vistas[1]), [1]);
}

/// `despues_de` de otro día, anulada o no: siguen las menores que ella, y solo las de `dia`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_despues_de_una_de_otro_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // La 1 y la 2, hace 3 días; la 3 y la 4, hace 2; y la 5 y la 6, ayer.
    for (hace, primera) in [(3, 1), (2, 3), (1, 5)] {
        let dia = dia(&prueba, hace).await;
        for v in [primera, primera + 1] {
            let hora = momento(&prueba, &dia, "09:00:00").await + i64::from(v);
            vender_a_las(&app, &token, v, un_sol(), hora).await;
        }
    }
    for v in [2, 4, 6] {
        anular(&app, &token, v).await.json(201);
    }
    let en_medio = dia(&prueba, 2).await;
    for (despues_de, siguen) in [
        (6, vec![4, 3]),
        (5, vec![4, 3]),
        (4, vec![3]),
        (3, vec![]),
        (2, vec![]),
        (1, vec![]),
    ] {
        let consulta = format!("despues_de={}&dia={en_medio}", venta_id(despues_de));
        let vista = lista(&app, &token, &consulta).await;
        assert_eq!(numeros(&vista), siguen, "después de la {despues_de}");
        assert_eq!(vista["suma"], suma(1, 100, 1, 100));
        assert_eq!(vista["dia"], en_medio.as_str());
        assert_eq!(vista["hay_mas"], false);
    }
}

// --- CA-7 ---

/// El día es el de Lima, que cambia a las 05:00:00 UTC.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_dia_cambia_a_las_cinco_utc(_: PgPoolOptions, conexion: PgConnectOptions) {
    const DIA: i64 = 86_400_000;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // El 23 de la spec es aquí el día UTC de hace 5: la bodega tiene que existir y ya haber pasado.
    let medianoche = (reloj() / DIA - 5) * DIA;
    let consulta = format!(
        "SELECT ((to_timestamp({medianoche} / 1000) AT TIME ZONE 'UTC')::date - n)::text
           FROM generate_series(0, 1) n ORDER BY 1"
    );
    let dias = prueba.filas(&consulta).await;
    let [el_22, el_23] = [&dias[0], &dias[1]];
    let cinco = medianoche + 5 * 3_600_000;
    for (v, hora) in [
        (1, cinco - DIA),
        (2, cinco - 1_000),
        (3, cinco - 1),
        (4, cinco),
        (5, cinco + 1),
        (6, cinco + DIA - 1),
        (7, cinco + DIA),
        (8, cinco - DIA - 1),
    ] {
        vender_a_las(&app, &token, v, un_sol(), hora).await;
    }
    for (dia, suyas) in [(el_22, [3, 2, 1]), (el_23, [6, 5, 4])] {
        let vista = lista(&app, &token, &format!("dia={dia}")).await;
        assert_eq!(vista["dia"], dia.as_str());
        assert_eq!(numeros(&vista), suyas, "{dia}");
        assert_eq!(vista["suma"], suma(3, 300, 0, 0));
    }
}

/// Las horas se cortan al milisegundo: una de las 23:59:59.9999 no puede verse a las 00:00 del otro día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_las_horas_se_cortan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let ayer = dia(&prueba, 1).await;
    let casi = momento(&prueba, &ayer, "23:59:59.999").await;
    vender_a_las(&app, &token, 1, un_sol(), casi).await;
    anular(&app, &token, 1).await.json(201);
    let nueve_diezmilesimas = "+ interval '900 microseconds'";
    prueba
        .sql(&format!(
            "UPDATE ventas SET hora = hora {nueve_diezmilesimas};
             UPDATE anulaciones SET en = to_timestamp({casi} / 1000) + interval '999900 microseconds'"
        ))
        .await;
    let vista = lista(&app, &token, &format!("dia={ayer}")).await;
    assert_eq!(numeros(&vista), [1]);
    assert_eq!(vista["ventas"][0]["hora"], casi);
    let detalle = ver_venta(&app, &token, 1).await.json(200);
    assert_eq!(
        (&detalle["hora"], &detalle["anulada"]),
        (&json!(casi), &json!(casi))
    );
}

/// `anterior` y `siguiente` saltan los días sin ventas. Uno con solo anuladas también tiene ventas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_los_dias_vecinos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // Los de otra bodega no cuentan: vendió hace 12 días, hace 1 y hoy.
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    let ajena = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 2).await;

    // Sin ninguna venta: hoy no tiene vecinos, y desde un día de antes se vuelve a hoy.
    let vacia = |dia: &Value, hoy: &Value, anterior: Value, siguiente: Value| {
        json!({
            "dia": dia, "hoy": hoy, "anterior": anterior, "siguiente": siguiente,
            "suma": suma(0, 0, 0, 0), "ventas": [], "hay_mas": false,
        })
    };
    let hoy = lista(&app, &token, "").await;
    assert_eq!(
        hoy,
        vacia(&hoy["hoy"], &hoy["hoy"], Value::Null, Value::Null)
    );
    let vista = lista(&app, &token, "dia=1970-01-01").await;
    let de_1970 = json!("1970-01-01");
    let esperada = vacia(&de_1970, &vista["hoy"], Value::Null, vista["hoy"].clone());
    assert_eq!(vista, esperada);

    // Los días de esta prueba se cuentan una sola vez, por si a medianoche cambia «hoy».
    let desde = dia(&prueba, 0).await;
    let hace = async |n: i64| {
        let consulta = format!("SELECT (date '{desde}' - ({n})::int)::text");
        prueba.filas(&consulta).await.remove(0)
    };
    let (veinte, diez, nueve) = (hace(20).await, hace(10).await, hace(9).await);
    for (v, dia) in (1..).zip([&veinte, &diez, &nueve]) {
        let hora = momento(&prueba, dia, "12:00:00").await;
        vender_a_las(&app, &token, v, un_sol(), hora).await;
    }
    for (v, n) in (1..).zip([12, 1]) {
        let hora = momento(&prueba, &hace(n).await, "12:00:00").await;
        vender_a_las(&app, &ajena, v, un_sol(), hora).await;
    }
    vender(&app, &ajena, 3, un_sol()).await.json(201);
    anular(&app, &token, 3).await.json(201);
    let hay = |dia: &str| json!(dia);
    let hoy = || json!("hoy");
    for (dia, anterior, siguiente) in [
        ("1970-01-01".to_owned(), Value::Null, hay(&veinte)),
        (hace(25).await, Value::Null, hay(&veinte)),
        (veinte.clone(), Value::Null, hay(&diez)),
        (hace(19).await, hay(&veinte), hay(&diez)),
        (hace(11).await, hay(&veinte), hay(&diez)),
        (diez.clone(), hay(&veinte), hay(&nueve)),
        // Adelante ya no hay ninguno: sigue hoy.
        (nueve.clone(), hay(&diez), hoy()),
        (hace(3).await, hay(&nueve), hoy()),
        // Hoy no tiene nada después, y uno que no llega tampoco. Están vacíos.
        ("".to_owned(), hay(&nueve), Value::Null),
        (hace(-2).await, hay(&nueve), Value::Null),
        ("9999-12-31".to_owned(), hay(&nueve), Value::Null),
    ] {
        let consulta = if dia.is_empty() {
            dia.clone()
        } else {
            format!("dia={dia}")
        };
        let vista = lista(&app, &token, &consulta).await;
        let siguiente = if siguiente == "hoy" {
            vista["hoy"].clone()
        } else {
            siguiente
        };
        assert_eq!(vista["anterior"], anterior, "«{dia}», hacia atrás");
        assert_eq!(vista["siguiente"], siguiente, "«{dia}», hacia adelante");
        let suyas = usize::from([&veinte, &diez, &nueve].contains(&&dia));
        assert_eq!(numeros(&vista).len(), suyas, "«{dia}»");
    }
    // Con una de hoy, hoy es el siguiente porque tiene ventas, y sigue sin nada después.
    vender(&app, &token, 4, un_sol()).await.json(201);
    let vista = lista(&app, &token, "").await;
    if vista["dia"] == dia(&prueba, 0).await.as_str() {
        assert_eq!(vista["anterior"], hay(&nueve));
        assert_eq!(vista["siguiente"], Value::Null);
    }
}

/// «Hoy» es el del servidor: ni el reloj del celular ni nada de lo que se pide lo mueve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_hoy_es_el_del_servidor(_: PgPoolOptions, conexion: PgConnectOptions) {
    const DOS_ANIOS: i64 = 730 * 86_400_000;
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // Un celular adelantado dos años y otro atrasado.
    for (v, corrido) in [(1, DOS_ANIOS), (2, -DOS_ANIOS)] {
        let ya = reloj() + corrido;
        let cuerpo = con(con(un_sol(), "hora", ya), "reloj", ya);
        vender(&app, &token, v, cuerpo).await.json(201);
    }
    let antes = dia(&prueba, 0).await;
    let vista = lista(&app, &token, "").await;
    let otro_dia = lista(&app, &token, "dia=2020-02-29").await;
    let despues = dia(&prueba, 0).await;
    for vista in [&vista, &otro_dia] {
        let hoy = vista["hoy"].as_str().unwrap();
        // Los dos, por si la medianoche cayó en medio.
        assert!([&antes, &despues].contains(&&hoy.to_owned()), "{hoy}");
    }
    assert_eq!(vista["dia"], vista["hoy"]);
    assert_eq!(otro_dia["dia"], "2020-02-29");
    if antes == despues && dia_de_la_primera(&prueba).await == antes {
        assert_eq!(vista["suma"], suma(2, 200, 0, 0));
        let pedido = lista(&app, &token, &format!("dia={antes}")).await;
        assert_eq!(pedido, vista);
    }
}

async fn dia_de_la_primera(prueba: &Prueba) -> String {
    prueba
        .filas("SELECT min(dia)::text FROM ventas")
        .await
        .remove(0)
}

// --- CA-9 ---

/// Sin la hora en que se anuló, que es la única que pone el servidor.
fn sin_cuando(texto: &str) -> String {
    let mut limpio = String::new();
    for (n, parte) in texto.split(r#""anulada":"#).enumerate() {
        if n > 0 {
            limpio.push_str(r#""anulada":"#);
        }
        limpio.push_str(parte.trim_start_matches(|c: char| n > 0 && c.is_ascii_digit()));
    }
    limpio
}

/// Dos bodegas iguales, salvo que en una hay costos. El vendedor y el dueño de cada una piden lo mismo
/// y leen lo mismo, letra por letra, también en los errores y al querer ordenar por costo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_nada_delata_que_hay_costos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut tokens = Vec::new();
    for (n, bodega, celular, del_vendedor) in [
        (1, BODEGA, CELULAR, VENDEDOR),
        (2, OTRA_BODEGA, OTRO_CELULAR, OTRO_VENDEDOR),
    ] {
        prueba.cuenta(bodega, celular).await;
        prueba.vendedor(bodega, del_vendedor).await;
        sembrar(&prueba, bodega).await;
        tokens.push([
            prueba.sesion(del_vendedor, OTRO_DISPOSITIVO, n).await,
            prueba.sesion(celular, DISPOSITIVO, n + 10).await,
        ]);
    }
    // La leche se vende perdiendo dinero, la gaseosa casi no cuesta y la papa va por kilo.
    prueba.costo(BODEGA, &id(LECHE), 7_319, 1).await;
    prueba.costo(BODEGA, &id(2), 1, 100).await;
    prueba.costo(BODEGA, &id(PAPA), 250, 1_000).await;
    let ayer = dia(&prueba, 1).await;
    let hora = momento(&prueba, &ayer, "09:00:00").await;
    // Las mismas ventas en las dos, con los mismos números: la que más se gana, la que menos y una
    // marcada por todo lo que marca.
    let rara = venta(
        &[linea(LECHE, 1, 50), por_peso(3, 500, 900)],
        efectivo(1_000),
        5,
    );
    for (v, cuerpo) in (1..).zip([co_01(), un_sol(), rara]) {
        for [vendedor, _] in &tokens {
            let cuerpo = cuerpo.clone();
            vender_a_las(&app, vendedor, v, cuerpo, hora + i64::from(v)).await;
        }
    }
    let lee = |consulta: String| ("GET", format!("/v1/ventas?{consulta}"), None);
    let anula = |v: u32| {
        let cuerpo = json!({ "hora": hora });
        ("PUT", ruta_anulacion(v), Some(cuerpo))
    };
    let mira = |v: u32| ("GET", ruta_venta(v), None);
    let mut vistos = Vec::new();
    for (n, (metodo, ruta, cuerpo)) in [
        lee(format!("dia={ayer}")),
        lee(format!("dia={ayer}&orden=costo")),
        lee(format!(
            "dia={ayer}&orden=ganancia&despues_de={}",
            venta_id(3)
        )),
        lee(format!("dia={ayer}&costo=7319&marcas=total_distinto")),
        lee(String::new()),
        mira(1),
        mira(2),
        mira(3),
        anula(1),
        anula(1),
        anula(3),
        mira(1),
        mira(3),
        lee(format!("dia={ayer}")),
        lee(format!("dia={ayer}&orden=costo")),
        // Los errores.
        lee("dia=costo".to_owned()),
        lee(format!("despues_de={}", venta_id(9))),
        mira(9),
        anula(9),
        (
            "PUT",
            ruta_anulacion(2),
            Some(json!({ "hora": 0, "costo": 1 })),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut textos = Vec::new();
        for [vendedor, dueno] in &tokens {
            let mut suyos = Vec::new();
            for token in [vendedor, dueno] {
                let respuesta = pedir(&app, metodo, &ruta, Some(token), cuerpo.clone()).await;
                vistos.push(respuesta.estado);
                suyos.push(sin_cuando(&respuesta.texto));
            }
            // Al anular, el segundo es otra persona: 409. Todo lo demás les sale igual.
            if respuesta_igual(metodo, &ruta) {
                assert_eq!(suyos[0], suyos[1], "{n}: {metodo} {ruta}");
            }
            textos.push(suyos);
        }
        assert_eq!(textos[0], textos[1], "{n}: {metodo} {ruta}");
        for texto in textos.iter().flatten() {
            for palabra in [
                "costo",
                "7319",
                "7329",
                "ganancia",
                "marcas",
                "distint",
                "cambiada",
                "catalogo",
                "declarado",
            ] {
                assert!(!texto.contains(palabra), "{palabra}: {texto}");
            }
        }
    }
    vistos.sort_unstable();
    vistos.dedup();
    assert_eq!(vistos, [200, 201, 400, 404, 409]);
    // Otro parámetro no hace nada: el orden es el de siempre.
    let normal = lista(&app, &tokens[0][0], &format!("dia={ayer}")).await;
    let por_costo = lista(&app, &tokens[0][0], &format!("dia={ayer}&orden=costo")).await;
    assert_eq!(normal, por_costo);
    assert_eq!(numeros(&normal), [3, 2, 1]);
    // Y los costos sí se guardaron: 7 319 y 0, y 143 de 571 g; y otra vez la leche.
    let costos = "SELECT concat_ws('|', count(costo), sum(costo)) FROM venta_lineas
                   GROUP BY bodega_id ORDER BY bodega_id";
    assert_eq!(prueba.filas(costos).await, ["4|14781", "0"]);
}

/// Si el vendedor y el dueño deben leer lo mismo.
fn respuesta_igual(metodo: &str, ruta: &str) -> bool {
    metodo == "GET" || ruta == ruta_anulacion(9) || ruta == ruta_anulacion(2)
}

// --- CA-13 ---

/// 200 000 ventas en la bodega y 2 000 en un día: cualquier página, de ese día, de uno vacío o de hoy,
/// llega en medio segundo o menos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_13_cualquier_pagina_en_medio_segundo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const MEDIO_SEGUNDO: Duration = Duration::from_millis(500);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    // 1 000 días, de hace 1 000 a ayer. Cada uno tiene 198 ventas, menos el de hace 500, que tiene
    // 2 000 y el de hace 10, ninguna. Son 200 000 justas con las 594 de hace 20.
    let de_un_dia = "CASE n WHEN 500 THEN 2000 WHEN 10 THEN 0 WHEN 20 THEN 594 ELSE 198 END";
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '1100 days';
             INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                  total_declarado, hora_celular, reloj_celular, hora, marcas, version)
             SELECT u.bodega_id,
                    ('7e47a000-0000-4000-8000-' || lpad((n * 10000 + k)::text, 12, '0'))::uuid,
                    u.id, gen_random_uuid(), 'yape_plin', 100, 0, 100, 100, h.hora, h.hora, h.hora,
                    '{{}}', 100
               FROM usuarios u, generate_series(1, 1000) n, generate_series(1, {de_un_dia}) k,
                    LATERAL (SELECT ((now() AT TIME ZONE 'America/Lima')::date - n
                                     + interval '8 hours' + k * interval '20 seconds')
                                    AT TIME ZONE 'America/Lima' AS hora) h;
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', 100 FROM ventas;"
        ))
        .await;
    let cuantas = prueba.filas("SELECT count(*)::text FROM ventas").await;
    assert_eq!(cuantas, ["200000"]);
    // En producción la base saca sus cuentas sola cada tanto.
    prueba.sql("ANALYZE").await;
    // Tres anuladas del día grande, por la ruta.
    for k in [1, 1_000, 2_000] {
        anular(&app, &token, 5_000_000 + k).await.json(201);
    }

    let mut peor = (Duration::ZERO, String::new());
    let mut medida = async |consulta: String| {
        let inicio = Instant::now();
        let respuesta = ventas_del_dia(&app, &token, &consulta).await;
        let tardo = inicio.elapsed();
        if tardo > peor.0 {
            peor = (tardo, consulta);
        }
        respuesta.json(200)
    };
    let grande = dia(&prueba, 500).await;
    let (mut vistas, mut paginas) = (Vec::new(), 0);
    let mut consulta = format!("dia={grande}");
    loop {
        let pagina = medida(consulta).await;
        assert_eq!(pagina["suma"], suma(1_997, 199_700, 3, 300));
        vistas.extend(numeros(&pagina));
        paginas += 1;
        if pagina["hay_mas"] == false {
            break;
        }
        let ultima = *vistas.last().unwrap();
        consulta = format!("dia={grande}&despues_de={}", venta_id(ultima));
    }
    assert_eq!(paginas, 40);
    let esperadas: Vec<u32> = (5_000_001..=5_002_000).rev().collect();
    assert_eq!(vistas, esperadas);
    // Donde los vecinos están lejos, no hay ninguno, o hay que saber qué día es hoy.
    let vacio = dia(&prueba, 10).await;
    for (consulta, ventas) in [
        (String::new(), 0),
        (format!("dia={vacio}"), 0),
        (format!("dia={}", dia(&prueba, 1).await), 50),
        (format!("dia={}", dia(&prueba, 1_000).await), 50),
        ("dia=1970-01-01".to_owned(), 0),
        ("dia=9999-12-31".to_owned(), 0),
        // La última de otro día, en los dos sentidos.
        (format!("dia={grande}&despues_de={}", venta_id(10_001)), 50),
        (
            format!("dia={grande}&despues_de={}", venta_id(10_000_001)),
            0,
        ),
    ] {
        let vista = medida(consulta.clone()).await;
        assert_eq!(numeros(&vista).len(), ventas, "{consulta}");
    }
    let (tardo, consulta) = peor;
    assert!(tardo <= MEDIO_SEGUNDO, "«{consulta}» tardó {tardo:?}");
}
