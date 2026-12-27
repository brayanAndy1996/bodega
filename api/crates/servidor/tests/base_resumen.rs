//! El resumen de hoy, 7 días y el mes, por sus dos rutas (spec 015). Las cifras son las de
//! `contrato/valores.md`, escritas a mano.
//!
//! La ruta solo sabe de hoy: cada cosa se vende, se anula y se paga por las rutas, y lo que es de otro
//! día llega atrasado, con su hora. El «22» de las tablas es aquí el día en que corre la prueba. El mes
//! depende de esa fecha, así que se compara con [`segunda_cuenta`].
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Connection, PgConnection};

const VENDEDOR: &str = "900480319";
const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const HORA: i64 = 60 * MINUTO;

/// Los días de Lima alrededor de hoy, según la base.
struct Calendario {
    /// Las 00:00 de hoy, en milisegundos.
    medianoche: i64,
    /// Ahora, al empezar la prueba.
    ya: i64,
    /// `dias[k]` es el de hace `k` días.
    dias: Vec<String>,
    primero_del_mes: String,
}

impl Calendario {
    async fn leer(prueba: &Prueba) -> Self {
        let filas = prueba
            .filas(
                "SELECT (extract(epoch FROM date_trunc('day', now() AT TIME ZONE 'America/Lima')
                                 AT TIME ZONE 'America/Lima') * 1000)::bigint::text
                 UNION ALL
                 SELECT date_trunc('month', now() AT TIME ZONE 'America/Lima')::date::text",
            )
            .await;
        let dias = prueba
            .filas(
                "SELECT ((now() AT TIME ZONE 'America/Lima')::date - k)::text
                   FROM generate_series(0, 30) k ORDER BY k",
            )
            .await;
        Self {
            medianoche: filas[0].parse().unwrap(),
            ya: reloj(),
            dias,
            primero_del_mes: filas[1].clone(),
        }
    }

    /// El mediodía de hace `k` días.
    fn hace(&self, k: i64) -> i64 {
        self.medianoche - k * DIA + 12 * HORA
    }

    /// Hace un momento, sin salir de hoy.
    fn hoy(&self) -> i64 {
        (self.ya - 1_000).max(self.medianoche)
    }

    /// Los siete de `dias`, con lo vendido del más antiguo a hoy.
    fn semana(&self, vendido: [i64; 7]) -> Value {
        let dias = (0..7).rev().zip(vendido);
        dias.map(|(k, vendido)| json!({ "dia": self.dias[k], "vendido": vendido }))
            .collect()
    }
}

/// Una bodega de hace 90 días y la sesión de su dueño desde entonces.
async fn bodega(prueba: &Prueba, bodega: &str, celular: &str, n: u32) -> String {
    prueba.cuenta(bodega, celular).await;
    prueba.desde_hace(bodega, "90 days").await;
    prueba.sesion(celular, &aparato(n), n).await
}

/// Un producto, sin contar, con su costo si tiene: lo pagado y por cuánto, en unidades o en gramos.
async fn producto(
    prueba: &Prueba,
    bodega: &str,
    n: u32,
    nombre: &str,
    se_vende_por: &str,
    precio: i64,
    costo: Option<(i64, i64)>,
) {
    let codigo = format!("77500000{n:05}");
    prueba
        .producto(bodega, &id(n), &codigo, nombre, se_vende_por, precio)
        .await;
    if let Some((pagado, cantidad)) = costo {
        prueba.costo(bodega, &id(n), pagado, cantidad).await;
    }
}

/// Entra la venta `v`, hecha a esa hora.
async fn entra(
    app: &Router,
    token: &str,
    v: u32,
    hora: i64,
    lineas: &[Value],
    pago: Value,
    total: i64,
) {
    let cuerpo = hecha_a_las(venta(lineas, pago, total), hora);
    let r = vender(app, token, v, cuerpo).await.json(201);
    assert_eq!(r["total"], total, "venta {v}");
}

async fn del_dueno(app: &Router, token: &str) -> Value {
    ver_resumen_dueno(app, token).await.json(200)
}

async fn admin(conexion: &PgConnectOptions) -> PgConnection {
    PgConnection::connect_with(conexion).await.unwrap()
}

/// `vendido`, `efectivo`, ganancia, `sin_costo` y `devuelto` de ese periodo en la respuesta del dueño.
fn fila(resumen: &Value, periodo: &str) -> (i64, i64, Option<i64>, i64, i64) {
    let cifras = &resumen["resumen"][periodo];
    let numero = |v: &Value| v.as_i64().unwrap_or_else(|| panic!("{periodo}: {resumen}"));
    assert!(
        resumen[periodo]
            .as_object()
            .is_some_and(|g| g.contains_key("ganancia")),
        "{resumen}"
    );
    (
        numero(&cifras["vendido"]),
        numero(&cifras["efectivo"]),
        resumen[periodo]["ganancia"].as_i64(),
        numero(&resumen[periodo]["sin_costo"]),
        numero(&cifras["devuelto"]),
    )
}

// --- CA-1: El martes de la bodega ---

const LECHE: u32 = 1;
const SALSA: u32 = 2;
const GASEOSA: u32 = 3;
const ARROZ: u32 = 4;
const HUEVO: u32 = 5;
const JABON: u32 = 6;
const PAPA: u32 = 7;
const QUESO: u32 = 8;
const PAN: u32 = 9;
const CARMEN: u32 = 1;
const LUCIA: u32 = 2;

async fn mostrador_del_martes(prueba: &Prueba) {
    for (n, nombre, forma, precio, costo) in [
        (LECHE, "Leche", "unidad", 450, Some((380, 1))),
        (SALSA, "Salsa de tomate", "unidad", 280, Some((4_560, 24))),
        (GASEOSA, "Gaseosa", "unidad", 300, Some((2_400, 12))),
        (ARROZ, "Arroz", "unidad", 560, Some((450, 1))),
        (HUEVO, "Huevo", "unidad", 60, Some((960, 30))),
        (JABON, "Jabón", "unidad", 300, Some((1_000, 12))),
        (PAPA, "Papa amarilla", "kilo", 350, Some((250, 1_000))),
        (QUESO, "Queso fresco", "kilo", 2_200, Some((4_500, 3_000))),
        (PAN, "Pan francés", "unidad", 30, None),
    ] {
        producto(prueba, BODEGA, n, nombre, forma, precio, costo).await;
    }
    prueba.cliente(BODEGA, CARMEN, "Sra. Carmen", None).await;
    prueba.cliente(BODEGA, LUCIA, "Lucía", None).await;
}

/// Lo de antes del 22, lo del 22, el pago de Lucía y las dos anuladas.
async fn el_martes(app: &Router, token: &str, c: &Calendario) {
    // El 3 (hace 19 días): 30 leches con Yape y queso en efectivo.
    let leches = [linea(LECHE, 30, 450)];
    entra(app, token, 101, c.hace(19), &leches, yape(), 13_500).await;
    let queso = [por_monto(QUESO, 39_830, 2_200)];
    entra(
        app,
        token,
        102,
        c.hace(19),
        &queso,
        efectivo(40_000),
        39_830,
    )
    .await;
    // Del 16 al 21: 4 leches con Yape y queso por lo que falta para la cifra del día.
    let tarjeta = json!({ "medio": "tarjeta" });
    for (v, k, monto, pago) in [
        (110, 6, 4_320, efectivo(5_000)),
        (112, 5, 3_240, efectivo(5_000)),
        (114, 4, 6_180, efectivo(7_000)),
        (116, 3, 6_950, efectivo(7_000)),
        (118, 2, 3_600, efectivo(5_000)),
        (120, 1, 4_973, tarjeta.clone()),
    ] {
        let leches = [linea(LECHE, 4, 450)];
        entra(app, token, v, c.hace(k), &leches, yape(), 1_800).await;
        let queso = [por_monto(QUESO, monto, 2_200)];
        entra(app, token, v + 1, c.hace(k), &queso, pago, monto).await;
    }
    // El 21: la papa fiada a Lucía, y la que mañana se anula.
    let papa = [por_peso(PAPA, 2_449, 350)];
    entra(app, token, 130, c.hace(1), &papa, fiado(LUCIA), 857).await;
    let papa = [por_peso(PAPA, 677, 350)];
    entra(app, token, 131, c.hace(1), &papa, efectivo(500), 230).await;
    // El 22.
    let hoy = c.hoy();
    let primera = [linea(LECHE, 2, 450), linea(PAN, 5, 30)];
    entra(app, token, 1, hoy, &primera, efectivo(2_000), 1_050).await;
    let segunda = [linea(SALSA, 3, 280), linea(ARROZ, 1, 560)];
    entra(app, token, 2, hoy, &segunda, yape(), 1_400).await;
    let tercera = [linea(LECHE, 2, 450), linea(GASEOSA, 2, 300)];
    entra(app, token, 3, hoy, &tercera, fiado(CARMEN), 1_500).await;
    // CO-02: 677 g de papa en efectivo, con «Otro monto»: 5.77 baja a 5.70.
    let cuarta = [por_peso(PAPA, 677, 350), otro_monto(340)];
    entra(app, token, 4, hoy, &cuarta, efectivo(1_000), 570).await;
    let quinta = [
        linea(LECHE, 1, 450),
        linea(HUEVO, 8, 60),
        linea(JABON, 1, 300),
    ];
    entra(app, token, 5, hoy, &quinta, tarjeta, 1_230).await;
    let sexta = [linea(LECHE, 2, 450)];
    entra(app, token, 6, hoy, &sexta, efectivo(1_000), 900).await;
    pagar(app, token, LUCIA, 1, 850, "efectivo").await.json(201);
    anular(app, token, 6).await.json(201);
    anular(app, token, 131).await.json(201);
}

fn mas(n: u32, nombre: &str, unidades: i64, gramos: i64, importe: i64) -> Value {
    json!({
        "producto_id": id(n), "nombre": nombre, "unidades": unidades, "gramos": gramos,
        "importe": importe,
    })
}

/// CA-1, CA-4 y CA-7: la tabla de «El martes de la bodega», entera. El mes, contra la segunda cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_martes_de_la_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(2), 2).await;
    mostrador_del_martes(&prueba).await;
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    el_martes(&app, &dueno, &c).await;

    let de_hoy = json!({
        "desde": c.dias[0], "ventas": 5, "vendido": 5_750, "fiado": 1_500, "efectivo": 2_470,
        "de_pagos": 850, "devuelto": 230,
        "mas_vendidos": [
            mas(LECHE, "Leche", 5, 0, 2_250),
            mas(SALSA, "Salsa de tomate", 3, 0, 840),
            mas(GASEOSA, "Gaseosa", 2, 0, 600),
        ],
    });
    let de_7_dias = json!({
        "desde": c.dias[6], "ventas": 18, "vendido": 46_670, "fiado": 2_357, "efectivo": 26_760,
        "de_pagos": 850, "devuelto": 0,
        "mas_vendidos": [
            mas(QUESO, "Queso fresco", 0, 13_301, 29_263),
            mas(LECHE, "Leche", 29, 0, 13_050),
            mas(PAPA, "Papa amarilla", 0, 3_126, 1_094),
        ],
    });
    let dias = c.semana([6_120, 5_040, 7_980, 8_750, 5_400, 7_630, 5_750]);
    // La segunda cuenta da la tabla por su lado: así vale para el mes.
    let mut base = admin(&conexion).await;
    let (cuenta, ganancias) = segunda_cuenta(&mut base, BODEGA, &c.dias[0]).await.unwrap();
    assert_eq!(cuenta["de_hoy"], de_hoy);
    assert_eq!(cuenta["de_7_dias"], de_7_dias);
    assert_eq!(cuenta["dias"], dias);
    let gano_hoy = json!({ "ganancia": 1_425, "sin_costo": 490, "gastos": 0 });
    let gano_7 = json!({ "ganancia": 12_660, "sin_costo": 490, "gastos": 0 });
    assert_eq!(ganancias["de_hoy"], gano_hoy);
    assert_eq!(ganancias["de_7_dias"], gano_7);
    // En el mes entero entran los 22 días solo si hoy es 20 o más.
    assert_eq!(cuenta["del_mes"]["desde"], json!(c.primero_del_mes));
    if c.primero_del_mes <= c.dias[19] {
        assert_eq!(cuenta["del_mes"]["ventas"], 20);
        assert_eq!(cuenta["del_mes"]["vendido"], 100_000);
        assert_eq!(cuenta["del_mes"]["fiado"], 2_357);
        assert_eq!(cuenta["del_mes"]["efectivo"], 66_590);
        assert_eq!(
            cuenta["del_mes"]["mas_vendidos"],
            json!([
                mas(QUESO, "Queso fresco", 0, 31_406, 69_093),
                mas(LECHE, "Leche", 59, 0, 26_550),
                mas(PAPA, "Papa amarilla", 0, 3_126, 1_094),
            ])
        );
        assert_eq!(
            ganancias["del_mes"],
            json!({ "ganancia": 27_432, "sin_costo": 490, "gastos": 0 })
        );
    }

    let esperado = json!({
        "hoy": c.dias[0], "de_hoy": de_hoy, "de_7_dias": de_7_dias, "del_mes": cuenta["del_mes"],
        "dias": dias,
    });
    assert_eq!(ver_resumen(&app, &dueno).await.json(200), esperado);
    // RF-099: el vendedor ve lo mismo.
    assert_eq!(ver_resumen(&app, &vendedor).await.json(200), esperado);
    assert_eq!(
        del_dueno(&app, &dueno).await,
        json!({
            "resumen": esperado, "de_hoy": gano_hoy, "de_7_dias": gano_7,
            "del_mes": ganancias["del_mes"],
        })
    );
    // El de hoy es el de la lista de ventas.
    let lista = ventas_del_dia(&app, &dueno, "").await.json(200);
    assert_eq!(lista["suma"]["vendido"], 5_750);
    assert_eq!(lista["suma"]["ventas"], 5);
}

/// CA-10: cambiar cualquier cifra de una respuesta hace fallar la comprobación de «Siempre cuadra».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_cada_descuadre_se_nota(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    mostrador_del_martes(&prueba).await;
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    el_martes(&app, &dueno, &c).await;
    let dicho = del_dueno(&app, &dueno).await;
    let mut base = admin(&conexion).await;
    let limpio = resumen_descuadrado(&mut base, BODEGA, &dicho)
        .await
        .unwrap();
    assert_eq!(limpio, Vec::<String>::new());

    let mut donde = vec![
        "/resumen/dias/0/vendido".to_owned(),
        "/resumen/dias/6/vendido".to_owned(),
        "/resumen/dias/3/dia".to_owned(),
    ];
    for periodo in ["de_hoy", "de_7_dias", "del_mes"] {
        for campo in [
            "desde",
            "ventas",
            "vendido",
            "fiado",
            "efectivo",
            "de_pagos",
            "devuelto",
            "mas_vendidos/0/nombre",
            "mas_vendidos/0/importe",
            "mas_vendidos/1/unidades",
            "mas_vendidos/2/gramos",
        ] {
            donde.push(format!("/resumen/{periodo}/{campo}"));
        }
        donde.push(format!("/{periodo}/ganancia"));
        donde.push(format!("/{periodo}/sin_costo"));
        donde.push(format!("/{periodo}/gastos"));
    }
    for cual in donde {
        let mut otro = dicho.clone();
        let valor = otro
            .pointer_mut(&cual)
            .unwrap_or_else(|| panic!("no está {cual}"));
        *valor = match valor.as_i64() {
            Some(n) => json!(n + 1),
            None => json!("otro"),
        };
        let dice = resumen_descuadrado(&mut base, BODEGA, &otro).await.unwrap();
        assert!(!dice.is_empty(), "no se notó: {cual}");
    }
}

// --- CA-2: Casos sueltos, los que se pueden contar desde hoy ---

/// Una bodega vacía, la número `n`: da su identificador y la sesión de su dueño.
async fn vacia(prueba: &Prueba, n: u32) -> (String, String) {
    let cual = format!("0b0de6a0-0000-4000-8000-{:012}", 1_500 + n);
    let token = bodega(prueba, &cual, &format!("9004815{n:02}"), n).await;
    (cual, token)
}

/// CA-2 y CA-4: el fiado cuenta el día en que se fió, y el pago, el día en que entró.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_fiados_y_sus_pagos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;

    // 17.00 de «Otro monto» fiado ayer; hoy paga 10.00, en efectivo o con Yape.
    for (n, medio, hoy, semana) in [
        (
            1,
            "efectivo",
            (0, 1_000, Some(0), 0, 0),
            (1_700, 1_000, None, 1_700, 0),
        ),
        (
            2,
            "yape_plin",
            (0, 0, Some(0), 0, 0),
            (1_700, 0, None, 1_700, 0),
        ),
    ] {
        let (cual, token) = vacia(&prueba, n).await;
        prueba.cliente(&cual, 1, "Clienta inventada", None).await;
        entra(
            &app,
            &token,
            1,
            c.hace(1),
            &[otro_monto(1_700)],
            fiado(1),
            1_700,
        )
        .await;
        pagar(&app, &token, 1, 1, 1_000, medio).await.json(201);
        let r = del_dueno(&app, &token).await;
        assert_eq!(fila(&r, "de_hoy"), hoy, "{medio}");
        assert_eq!(fila(&r, "de_7_dias"), semana, "{medio}");
        assert_eq!(r["resumen"]["de_7_dias"]["fiado"], 1_700);
    }

    // 8.57 fiado que costó 5.00; paga 8.50 y se le perdonan 0.07. Después se anula el fiado, o el pago.
    for (n, anula_el_fiado, despues) in [
        (3, true, (0, 850, Some(0), 0, 0)),
        (4, false, (857, 0, Some(357), 0, 0)),
    ] {
        let (cual, token) = vacia(&prueba, n).await;
        producto(&prueba, &cual, 1, "Arroz", "unidad", 857, Some((500, 1))).await;
        prueba.cliente(&cual, 1, "Clienta inventada", None).await;
        entra(
            &app,
            &token,
            1,
            c.hace(1),
            &[linea(1, 1, 857)],
            fiado(1),
            857,
        )
        .await;
        pagar(&app, &token, 1, 1, 850, "efectivo").await.json(201);
        let r = del_dueno(&app, &token).await;
        assert_eq!(fila(&r, "de_hoy"), (0, 850, Some(-7), 0, 0));
        assert_eq!(fila(&r, "de_7_dias"), (857, 850, Some(350), 0, 0));
        assert_eq!(r["resumen"]["de_hoy"]["de_pagos"], 850);
        if anula_el_fiado {
            anular(&app, &token, 1).await.json(201);
        } else {
            anular_pago(&app, &token, 1).await.json(201);
        }
        let r = del_dueno(&app, &token).await;
        assert_eq!(fila(&r, "de_7_dias"), despues, "{n}");
    }
}

/// CA-2, CA-3 y CA-4: anuladas, redondeos, costos que faltan, pérdida y CO-05.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_anuladas_redondeos_y_costos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    let cero = (0, 0, Some(0), 0, 0);

    // 677 g de papa en efectivo ayer; hoy se anula.
    let (cual, token) = vacia(&prueba, 1).await;
    producto(
        &prueba,
        &cual,
        1,
        "Papa amarilla",
        "kilo",
        350,
        Some((250, 1_000)),
    )
    .await;
    entra(
        &app,
        &token,
        1,
        c.hace(1),
        &[por_peso(1, 677, 350)],
        efectivo(500),
        230,
    )
    .await;
    anular(&app, &token, 1).await.json(201);
    let r = del_dueno(&app, &token).await;
    assert_eq!(fila(&r, "de_hoy"), (0, 0, Some(0), 0, 230));
    assert_eq!(fila(&r, "de_7_dias"), cero);

    // «Otro monto» de 3.05 en efectivo: cobra 3.00 y no se sabe cuánto ganó.
    let (_, token) = vacia(&prueba, 2).await;
    entra(
        &app,
        &token,
        1,
        c.hoy(),
        &[otro_monto(305)],
        efectivo(500),
        300,
    )
    .await;
    let r = del_dueno(&app, &token).await;
    assert_eq!(fila(&r, "de_hoy"), (300, 300, None, 305, 0));
    assert_eq!(
        r["de_hoy"],
        json!({ "ganancia": null, "sin_costo": 305, "gastos": 0 })
    );

    // 4.55 con costo 3.80 y 1.02 sin costo: 5.57 baja a 5.50, y gana 0.68.
    let (cual, token) = vacia(&prueba, 3).await;
    producto(&prueba, &cual, 1, "Atún", "unidad", 455, Some((380, 1))).await;
    let lineas = [linea(1, 1, 455), otro_monto(102)];
    entra(&app, &token, 1, c.hoy(), &lineas, efectivo(1_000), 550).await;
    let r = del_dueno(&app, &token).await;
    assert_eq!(fila(&r, "de_hoy"), (550, 550, Some(68), 102, 0));

    // Vendida bajo el costo: la ganancia va negativa. Un costo escrito después no cambia nada.
    let (cual, token) = vacia(&prueba, 4).await;
    producto(&prueba, &cual, 1, "Leche", "unidad", 450, Some((500, 1))).await;
    entra(&app, &token, 1, c.hoy(), &[linea(1, 1, 450)], yape(), 450).await;
    let r = del_dueno(&app, &token).await;
    assert_eq!(fila(&r, "de_hoy"), (450, 0, Some(-50), 0, 0));
    prueba.costo(&cual, &id(1), 100, 1).await;
    assert_eq!(del_dueno(&app, &token).await, r);

    // CO-05: 1 leche que costó 3.80 y 3 después de comprar a 4.20: 0.70 + 0.90.
    let (cual, token) = vacia(&prueba, 5).await;
    producto(&prueba, &cual, 1, "Leche", "unidad", 450, Some((380, 1))).await;
    prueba
        .mover(&cual, &id(1), "correccion", "conteo", 10)
        .await;
    entra(&app, &token, 1, c.hoy(), &[linea(1, 1, 450)], yape(), 450).await;
    let cuerpo = compra(llegada(1, 10), Some(4_200), None);
    comprar(&app, &token, 1, cuerpo).await.json(201);
    entra(&app, &token, 2, c.hoy(), &[linea(1, 3, 450)], yape(), 1_350).await;
    let r = del_dueno(&app, &token).await;
    assert_eq!(fila(&r, "de_hoy"), (1_800, 0, Some(160), 0, 0));

    // 17.00 de «Otro monto» en efectivo ayer, que llega hoy, marcada. Después el dueño la anula.
    let (_, token) = vacia(&prueba, 6).await;
    let cuerpo = venta(&[otro_monto(1_700)], efectivo(2_000), 900);
    vender(&app, &token, 1, hecha_a_las(cuerpo, c.hace(1)))
        .await
        .json(201);
    let r = del_dueno(&app, &token).await;
    assert_eq!(fila(&r, "de_hoy"), cero);
    assert_eq!(fila(&r, "de_7_dias"), (1_700, 1_700, None, 1_700, 0));
    anular(&app, &token, 1).await.json(201);
    let r = del_dueno(&app, &token).await;
    assert_eq!(fila(&r, "de_hoy"), (0, 0, Some(0), 0, 1_700));
    assert_eq!(fila(&r, "de_7_dias"), cero);
}

/// CA-2, «Más vendidos»: por soles, con los gramos de las dos formas sumados y sin «Otro monto».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_mas_vendidos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    for (n, nombre, forma, precio) in [
        (1, "Papa amarilla", "kilo", 350),
        (2, "Pan francés", "unidad", 30),
        (3, "Leche", "unidad", 450),
        (4, "Gaseosa", "unidad", 300),
    ] {
        producto(&prueba, BODEGA, n, nombre, forma, precio, None).await;
    }
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    let lineas = [
        por_peso(1, 571, 350),
        por_monto(1, 200, 350),
        linea(2, 20, 30),
        linea(3, 1, 450),
        linea(4, 1, 300),
        otro_monto(9_000),
    ];
    entra(&app, &dueno, 1, c.hoy(), &lineas, yape(), 10_750).await;
    let r = ver_resumen(&app, &dueno).await.json(200);
    let tres = json!([
        mas(2, "Pan francés", 20, 0, 600),
        mas(3, "Leche", 1, 0, 450),
        mas(1, "Papa amarilla", 0, 1_142, 400),
    ]);
    assert_eq!(r["de_hoy"]["mas_vendidos"], tres);
    assert_eq!(r["de_7_dias"]["mas_vendidos"], tres);
}

// --- CA-5 ---

/// Una atrasada suma en su día, también marcada o entregada con un token cerrado; repetida no suma otra
/// vez, y anular baja el día de la venta (RF-088).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_atrasadas_y_anuladas_en_su_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(2), 2).await;
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    let mira = async |dias: [i64; 7]| {
        let r = ver_resumen(&app, &dueno).await.json(200);
        assert_eq!(r["dias"], c.semana(dias));
        assert_eq!(r["de_7_dias"]["vendido"], dias.iter().sum::<i64>());
        assert_eq!(r["de_hoy"]["vendido"], dias[6]);
    };

    entra(
        &app,
        &dueno,
        1,
        c.hoy(),
        &[otro_monto(1_000)],
        yape(),
        1_000,
    )
    .await;
    mira([0, 0, 0, 0, 0, 0, 1_000]).await;
    // Hecha hace dos días, llega hoy y va marcada: el celular dijo S/ 9.00.
    let rara = venta(&[otro_monto(500)], yape(), 900);
    let rara = hecha_a_las(rara, c.hace(2));
    vender(&app, &dueno, 2, rara).await.json(201);
    assert_eq!(prueba.quedo(2).await.unwrap().marcas, ["total_distinto"]);
    mira([0, 0, 0, 0, 500, 0, 1_000]).await;
    // La entrega un celular con la sesión cerrada, y la repite.
    assert_eq!(salir(&app, &vendedor).await.estado, 204);
    let atrasada = venta(&[otro_monto(300)], yape(), 300);
    let atrasada = hecha_a_las(atrasada, c.hace(2));
    let r = vender(&app, &vendedor, 3, atrasada.clone()).await;
    entregada(&r, 201, 3, 300);
    mira([0, 0, 0, 0, 800, 0, 1_000]).await;
    let r = vender(&app, &vendedor, 3, atrasada).await;
    entregada(&r, 200, 3, 300);
    mira([0, 0, 0, 0, 800, 0, 1_000]).await;

    anular(&app, &dueno, 2).await.json(201);
    mira([0, 0, 0, 0, 300, 0, 1_000]).await;
    anular(&app, &dueno, 1).await.json(201);
    mira([0, 0, 0, 0, 300, 0, 0]).await;
    let r = ver_resumen(&app, &dueno).await.json(200);
    assert_eq!(r["de_hoy"]["ventas"], 0);
    assert_eq!(r["de_7_dias"]["ventas"], 1);
}

// --- CA-6 ---

/// El día es el de Lima: cambia a las 05:00:00 UTC, para las ventas y para los pagos, y «7 días»
/// empieza a las 00:00 de hace seis (RNF-10).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_la_medianoche_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.cliente(BODEGA, 1, "Clienta inventada", None).await;
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    // La medianoche de Lima son las 05:00 UTC.
    assert_eq!(c.medianoche.rem_euclid(DIA), 5 * HORA);

    for (v, hora, total) in [
        (1, c.medianoche, 100),
        (2, c.medianoche - 1_000, 200),
        (3, c.medianoche - 6 * DIA, 400),
        (4, c.medianoche - 6 * DIA - 1_000, 800),
    ] {
        entra(&app, &dueno, v, hora, &[otro_monto(total)], yape(), total).await;
        assert_eq!(prueba.quedo(v).await.unwrap().hora, hora);
    }
    // Fiado hace dos días, y dos pagos puestos a cada lado de la medianoche.
    entra(
        &app,
        &dueno,
        5,
        c.hace(2),
        &[otro_monto(5_000)],
        fiado(1),
        5_000,
    )
    .await;
    for (p, monto, hora) in [(1, 1_000, c.medianoche - 1_000), (2, 2_000, c.medianoche)] {
        pagar(&app, &dueno, 1, p, monto, "efectivo").await.json(201);
        prueba
            .sql(&format!(
                "UPDATE movimientos_cuenta SET hora = timestamptz 'epoch' + {hora} * interval '1 ms'
                  WHERE id = '{}';
                 UPDATE clientes c SET ultima_vez =
                        (SELECT max(hora) FROM movimientos_cuenta m WHERE m.cliente_id = c.id)",
                pago_id(p)
            ))
            .await;
    }

    let r = ver_resumen(&app, &dueno).await.json(200);
    assert_eq!(r["hoy"], json!(c.dias[0]));
    assert_eq!(r["de_hoy"]["desde"], json!(c.dias[0]));
    assert_eq!(r["de_7_dias"]["desde"], json!(c.dias[6]));
    assert_eq!(r["del_mes"]["desde"], json!(c.primero_del_mes));
    assert_eq!(r["dias"], c.semana([400, 0, 0, 0, 5_000, 200, 100]));
    let cifras = |periodo: &str| {
        ["ventas", "vendido", "efectivo", "de_pagos"].map(|campo| r[periodo][campo].clone())
    };
    assert_eq!(
        cifras("de_hoy"),
        [json!(1), json!(100), json!(2_000), json!(2_000)]
    );
    assert_eq!(
        cifras("de_7_dias"),
        [json!(4), json!(5_700), json!(3_000), json!(3_000)]
    );
}

// --- CA-7 y CA-8 ---

/// Cuántos campos de una respuesta, en cualquier parte, se llaman como algo que solo sabe el dueño.
fn de_costos(valor: &Value) -> Vec<String> {
    let mut hallados = Vec::new();
    for (campo, dentro) in valor.as_object().into_iter().flatten() {
        if es_de_costos(campo) {
            hallados.push(campo.clone());
        }
        hallados.extend(de_costos(dentro));
    }
    for dentro in valor.as_array().into_iter().flatten() {
        hallados.extend(de_costos(dentro));
    }
    hallados
}

/// Dos bodegas iguales, una con costos y otra sin ninguno: `GET /v1/resumen` es el mismo, y ni el
/// dueño ni el vendedor ven en él nada de costos (RNF-06).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_sin_ganancia_ni_senal_de_costos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    let mut vistas = Vec::new();
    let mut del_dueno_de_cada_una = Vec::new();
    for (n, cual, celular, vendedor, costo) in [
        (1, BODEGA, CELULAR, VENDEDOR, Some((380, 1))),
        (3, OTRA_BODEGA, OTRO_CELULAR, "900480316", None),
    ] {
        let dueno = bodega(&prueba, cual, celular, n).await;
        prueba.vendedor(cual, vendedor).await;
        let vendedor = prueba.sesion(vendedor, &aparato(n + 1), n + 1).await;
        producto(&prueba, cual, 1, "Leche", "unidad", 450, costo).await;
        prueba.cliente(cual, 1, "Clienta inventada", None).await;
        entra(&app, &dueno, 1, c.hoy(), &[linea(1, 2, 450)], yape(), 900).await;
        let lineas = [linea(1, 1, 450), otro_monto(105)];
        entra(&app, &dueno, 2, c.hoy(), &lineas, efectivo(1_000), 550).await;
        entra(
            &app,
            &dueno,
            3,
            c.hace(1),
            &[linea(1, 1, 450)],
            fiado(1),
            450,
        )
        .await;
        pagar(&app, &dueno, 1, 1, 450, "efectivo").await.json(201);
        for token in [&dueno, &vendedor] {
            let r = ver_resumen(&app, token).await;
            let cuerpo = r.json(200);
            assert_eq!(de_costos(&cuerpo), Vec::<String>::new());
            for palabra in ["costo", "ganancia", "ganó", "pérdida"] {
                assert!(!r.texto.contains(palabra), "{palabra}: {}", r.texto);
            }
            vistas.push(cuerpo);
        }
        assert_eq!(ver_resumen_dueno(&app, &vendedor).await.par(), SOLO_DUENO);
        del_dueno_de_cada_una.push(del_dueno(&app, &dueno).await);
    }
    assert_eq!(vistas[0]["de_hoy"]["vendido"], 1_450);
    assert!(vistas.iter().all(|vista| *vista == vistas[0]), "{vistas:?}");
    // Lo que las hace distintas sí está en la del dueño: 3 leches a 0.70, menos 0.05 de redondeo.
    let [con, sin] = [0, 1].map(|n| del_dueno_de_cada_una[n]["de_hoy"].clone());
    assert_eq!(
        con,
        json!({ "ganancia": 205, "sin_costo": 105, "gastos": 0 })
    );
    assert_eq!(
        sin,
        json!({ "ganancia": null, "sin_costo": 1_455, "gastos": 0 })
    );
}

/// 401, 403 y 200, en ese orden, con el mensaje de la 013; un parámetro no hace nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_quien_puede_mirar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(2), 2).await;
    let cerrado = prueba.sesion(VENDEDOR, &aparato(3), 3).await;
    let salido = prueba.sesion(CELULAR, &aparato(4), 4).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET motivo_cierre = 'cerrado_por_el_dueno', cerrada_en = now()
              WHERE huella = sha256('{cerrado}')"
        ))
        .await;
    let app = prueba.servidor(CLAVE);
    assert_eq!(salir(&app, &salido).await.estado, 204);

    for ruta in ["/v1/resumen", "/v1/dueno/resumen"] {
        let sin_token = pedir(&app, "GET", ruta, None, None).await;
        assert_eq!(sin_token.par(), SESION_CERRADA, "{ruta}");
        let r = pedir(&app, "GET", ruta, Some(&cerrado), None).await;
        assert_eq!(r.par(), CERRADA_POR_EL_DUENO, "{ruta}");
        let r = pedir(&app, "GET", ruta, Some(&salido), None).await;
        assert_eq!(r.estado, 401, "{ruta}: {}", r.texto);
    }
    let r = ver_resumen_dueno(&app, &vendedor).await;
    assert_eq!(r.par(), SOLO_DUENO);

    let consulta = format!("?bodega_id={OTRA_BODEGA}&dia=2000-01-01&hoy=2000-01-01");
    for (ruta, token) in [
        ("/v1/resumen", &vendedor),
        ("/v1/resumen", &dueno),
        ("/v1/dueno/resumen", &dueno),
    ] {
        let sin = pedir(&app, "GET", ruta, Some(token), None).await.json(200);
        let con = format!("{ruta}{consulta}");
        let con = pedir(&app, "GET", &con, Some(token), None).await.json(200);
        assert_eq!(con, sin, "{ruta}");
    }

    // El rol se mira en cada pedido.
    prueba
        .sql(&format!(
            "UPDATE usuarios SET rol = 'vendedor' WHERE celular = '{CELULAR}'"
        ))
        .await;
    assert_eq!(ver_resumen_dueno(&app, &dueno).await.par(), SOLO_DUENO);
    ver_resumen(&app, &dueno).await.json(200);
}

/// Una bodega nueva recibe ceros, 7 días y listas vacías; con los mismos identificadores en la de al
/// lado, cada una ve solo lo suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cada_bodega_solo_lo_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let vecina = bodega(&prueba, OTRA_BODEGA, OTRO_CELULAR, 3).await;
    producto(
        &prueba,
        OTRA_BODEGA,
        1,
        "Yuca ajena",
        "unidad",
        380,
        Some((100, 1)),
    )
    .await;
    let app = prueba.servidor(CLAVE);
    let c = Calendario::leer(&prueba).await;
    entra(
        &app,
        &vecina,
        1,
        c.hoy(),
        &[linea(1, 7, 380)],
        efectivo(3_000),
        2_660,
    )
    .await;

    let registro = registro("Bodega inventada", CELULAR, PIN);
    let nueva = registrar(&app, BODEGA, registro).await.token(201);
    let vacio = |desde: &str| {
        json!({
            "desde": desde, "ventas": 0, "vendido": 0, "fiado": 0, "efectivo": 0, "de_pagos": 0,
            "devuelto": 0, "mas_vendidos": [],
        })
    };
    let ceros = json!({
        "hoy": c.dias[0], "de_hoy": vacio(&c.dias[0]), "de_7_dias": vacio(&c.dias[6]),
        "del_mes": vacio(&c.primero_del_mes), "dias": c.semana([0; 7]),
    });
    assert_eq!(ver_resumen(&app, &nueva).await.json(200), ceros);
    let nada = json!({ "ganancia": 0, "sin_costo": 0, "gastos": 0 });
    assert_eq!(
        del_dueno(&app, &nueva).await,
        json!({ "resumen": ceros, "de_hoy": nada, "de_7_dias": nada, "del_mes": nada })
    );

    // El mismo producto y la misma venta por número, en la nueva.
    producto(&prueba, BODEGA, 1, "Arroz inventado", "unidad", 500, None).await;
    entra(&app, &nueva, 1, c.hoy(), &[linea(1, 1, 500)], yape(), 500).await;
    for (token, nombre, unidades, vendido, efectivo_suyo, ganancia) in [
        (&nueva, "Arroz inventado", 1, 500, 0, json!(null)),
        (&vecina, "Yuca ajena", 7, 2_660, 2_660, json!(1_960)),
    ] {
        let r = del_dueno(&app, token).await;
        let hoy = &r["resumen"]["de_hoy"];
        assert_eq!(hoy["vendido"], vendido, "{nombre}");
        assert_eq!(hoy["efectivo"], efectivo_suyo, "{nombre}");
        assert_eq!(
            hoy["mas_vendidos"],
            json!([mas(1, nombre, unidades, 0, vendido)])
        );
        assert_eq!(r["de_hoy"]["ganancia"], ganancia, "{nombre}");
    }
}

// --- CA-11 ---

/// 200 000 ventas, 15 000 de este mes, con 3 líneas cada una: cada ruta responde en medio segundo, y 30
/// pedidos a la vez de esa bodega no le quitan a otra vender en menos de un segundo (RNF-03).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_11_doscientas_mil_ventas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    prueba.desde_hace(BODEGA, "1100 days").await;
    let otra = bodega(&prueba, OTRA_BODEGA, OTRO_CELULAR, 3).await;
    for (n, nombre) in [(1, "Leche"), (2, "Arroz"), (3, "Gaseosa")] {
        producto(&prueba, BODEGA, n, nombre, "unidad", 100, None).await;
    }
    // Las del mes, repartidas entre el día 1 y ahora; las demás, una cada 5 minutos hacia atrás. Sus
    // líneas no movieron stock: van marcadas como un cambio de forma.
    prueba
        .sql(
            "INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                  total_declarado, hora_celular, reloj_celular, hora, marcas, version)
             SELECT u.bodega_id, ('7e47a000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid, u.id,
                    gen_random_uuid(), 'yape_plin', 300, 0, 300, 300, h.hora, h.hora, h.hora,
                    ARRAY['forma_cambiada'], 100 + n
               FROM usuarios u, generate_series(1, 200000) n,
                    (SELECT date_trunc('month', now() AT TIME ZONE 'America/Lima')
                            AT TIME ZONE 'America/Lima' AS mes) m,
                    LATERAL (SELECT CASE WHEN n <= 15000
                                         THEN m.mes + (now() - m.mes) * (n / 15001.0)
                                         ELSE m.mes - (n - 15000) * interval '5 minutes'
                                    END AS hora) h
              WHERE u.bodega_id = '0b0de6a0-0000-4000-8000-00000000000a';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo,
                                       cantidad, precio, importe, costo)
             SELECT v.bodega_id, v.id, k,
                    ('94094c70-0000-4000-8000-' || lpad(k::text, 12, '0'))::uuid, 'Producto', 'unidad',
                    1, 100, 100, CASE WHEN k < 3 THEN 60 END
               FROM ventas v, generate_series(1, 3) k;
             UPDATE bodegas SET version = 300000 WHERE id = '0b0de6a0-0000-4000-8000-00000000000a'",
        )
        .await;
    // En producción la base saca sus cuentas sola cada tanto.
    prueba.sql("ANALYZE").await;
    let app = prueba.servidor(CLAVE);

    let medio = Duration::from_millis(500);
    for ruta in ["/v1/resumen", "/v1/dueno/resumen"] {
        let mut tiempos = Vec::new();
        for _ in 0..5 {
            let inicio = Instant::now();
            let r = pedir(&app, "GET", ruta, Some(&dueno), None).await;
            tiempos.push(inicio.elapsed());
            let r = r.json(200);
            let resumen = if r["resumen"].is_null() {
                &r
            } else {
                &r["resumen"]
            };
            assert_eq!(resumen["del_mes"]["ventas"], 15_000);
            assert_eq!(resumen["del_mes"]["vendido"], 4_500_000);
        }
        let tardo = mediana(tiempos);
        assert!(tardo <= medio, "{ruta} tardó {tardo:?}");
    }

    let avalancha: Vec<_> = (0..30)
        .map(|n| {
            let (app, token) = (app.clone(), dueno.clone());
            tokio::spawn(async move {
                let inicio = Instant::now();
                let respuesta = if n % 2 == 0 {
                    ver_resumen(&app, &token).await
                } else {
                    ver_resumen_dueno(&app, &token).await
                };
                (respuesta, inicio.elapsed())
            })
        })
        .collect();
    let (mut peor, mut veces) = (Duration::ZERO, 0);
    while avalancha.iter().any(|uno| !uno.is_finished()) {
        let inicio = Instant::now();
        let cuerpo = venta(&[otro_monto(100)], yape(), 100);
        vender(&app, &otra, veces, cuerpo).await.json(201);
        peor = peor.max(inicio.elapsed());
        veces += 1;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(
        peor < Duration::from_secs(1),
        "la otra bodega esperó {peor:?}"
    );
    assert!(veces >= 5, "no se cruzaron: {veces}");
    let mut salieron = 0;
    for uno in avalancha {
        let (respuesta, tardo) = uno.await.unwrap();
        if respuesta.estado == 503 {
            // Quien espera más de 5 segundos en la fila.
            assert_eq!(respuesta.par(), NO_DISPONIBLE);
            assert!(tardo >= Duration::from_secs(5), "se rindió a los {tardo:?}");
        } else {
            assert_eq!(respuesta.estado, 200, "{}", respuesta.texto);
            salieron += 1;
        }
        assert!(tardo <= Duration::from_secs(8), "tardó {tardo:?}");
    }
    assert!(salieron >= 10, "solo salieron {salieron}");
}

/// La base deja de contestar, o la tabla de ventas está tomada: 503 en 3 segundos, y al volver sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_11_con_la_base_congelada(_: PgPoolOptions, conexion: PgConnectOptions) {
    const PLAZO: Duration = Duration::from_secs(3);
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion.clone());
    let dueno = bodega(&prueba, BODEGA, CELULAR, 1).await;
    let (puerto, congelado) = paso_congelable(conexion.get_port());
    let url = |rol| {
        let base = conexion.get_database().unwrap();
        SecretString::from(format!("postgres://{rol}@127.0.0.1:{puerto}/{base}"))
    };
    let base = Base::perezosa(&url("mb_tienda"), &url("mb_plataforma")).unwrap();
    let app = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    ver_resumen(&app, &dueno).await.json(200);

    let medir = async |cuando: &str| {
        for ruta in ["/v1/resumen", "/v1/dueno/resumen"] {
            let inicio = Instant::now();
            let pedido = pedir(&app, "GET", ruta, Some(&dueno), None);
            let r = tokio::time::timeout(Duration::from_secs(12), pedido)
                .await
                .unwrap();
            let tardo = inicio.elapsed();
            assert_eq!(r.par(), NO_DISPONIBLE, "{ruta}, {cuando}");
            assert!(tardo <= PLAZO, "{ruta}, {cuando}: tardó {tardo:?}");
        }
    };
    congelado.store(true, Ordering::SeqCst);
    medir("sin contestar").await;
    congelado.store(false, Ordering::SeqCst);
    let mut tomada = desde_fuera(&prueba).await;
    sqlx::raw_sql("LOCK TABLE ventas IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *tomada)
        .await
        .unwrap();
    medir("con la tabla tomada").await;
    tomada.rollback().await.unwrap();

    // Las conexiones cortadas a medias se cierran, y las nuevas sirven.
    let vuelve = Instant::now();
    while ver_resumen(&app, &dueno).await.estado == 503 {
        assert!(vuelve.elapsed() < Duration::from_secs(10), "no volvió");
    }
    del_dueno(&app, &dueno).await;
}
