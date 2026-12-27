//! Spec 015: el resumen y las ganancias, contra PostgreSQL (CA-1 a CA-6, CA-9 y CA-10). Los montos y
//! las cantidades están escritos a mano, de `valores.md`. Cada vista se compara dos veces: la segunda
//! cuenta con lo escrito, para saber que lo sembrado está bien, y lo que se responde con los dos.
//! «Siempre cuadra» al azar está en `base_resumen_azar.rs`; migrar, en `base_migracion.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::cell::Cell;
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::clientes::{CARMEN, LUCIA, fiado};
use comun::hechas::{anulada, dia};
use comun::pagos::pago;
use comun::productos::{LECHE, PAN, Pedido, guardar};
use comun::resumen::{EnSuHora, Vista, unidades, ver_resumen};
use comun::ventas::{GASEOSA, PAPA, QUESO, YAPE, efectivo, monto, otro, peso, vender};
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{
    Base, DiaVendido, Ganancia, Ganancias, Guardado, LineaVendida, MasVendido, Pago, Periodo,
    Quien, Resumen, Vendido,
};
use dominio::Dinero;
use dominio::ventas::Medio::{Efectivo, Tarjeta, YapePlin};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

fn dinero(centimos: i64) -> Dinero {
    Dinero::centimos(centimos)
}

const BILLETE: Pago = efectivo(50_000);
/// Lo que costó la leche: 3.80 cada una.
const A_380: Option<(i64, i64)> = Some((380, 1));

fn leches(cantidad: i64) -> LineaVendida {
    unidades(LECHE, cantidad, 450)
}

/// CO-02: 677 g de papa a 3.50 son 2.37, y en efectivo, 2.30.
fn papa() -> LineaVendida {
    peso(PAPA.id, 677, 350, 237)
}

/// Un renglón de «Casos sueltos», con sus columnas en el mismo orden: vendido, efectivo, ganancia, sin
/// costo y devuelto.
type Renglon = (i64, i64, Option<i64>, i64, i64);

const NADA: Renglon = (0, 0, Some(0), 0, 0);

/// `periodo` como en la tabla: «hoy», «7 días» o «mes».
fn renglon(vista: &Vista, periodo: &str) -> Renglon {
    let (r, g) = (&vista.resumen, &vista.ganancias);
    let (p, g) = match periodo {
        "hoy" => (&r.de_hoy, g.de_hoy),
        "7 días" => (&r.de_7_dias, g.de_7_dias),
        "mes" => (&r.del_mes, g.del_mes),
        otro => panic!("no es un periodo: {otro}"),
    };
    (
        p.vendido.en_centimos(),
        p.efectivo.en_centimos(),
        g.ganancia.map(Dinero::en_centimos),
        g.sin_costo.en_centimos(),
        p.devuelto.en_centimos(),
    )
}

/// Los renglones de esa bodega si hoy fuera `hoy`. Primero en la segunda cuenta: si falla ahí, lo que
/// está mal es la prueba. Da lo que se respondió, que es igual entero.
async fn se_ve(prueba: &Prueba, quien: Quien, hoy: &str, esperados: &[(&str, Renglon)]) -> Vista {
    let cuenta = prueba.segunda_cuenta(quien.bodega, hoy).await;
    for (periodo, esperado) in esperados {
        let sale = renglon(&cuenta, periodo);
        assert_eq!(sale, *esperado, "la segunda cuenta: {hoy}, {periodo}");
    }
    let vista = ver_resumen(&prueba.base, quien.bodega, hoy).await;
    for (periodo, esperado) in esperados {
        assert_eq!(renglon(&vista, periodo), *esperado, "{hoy}, {periodo}");
    }
    assert_eq!(vista, cuenta, "{hoy}");
    vista
}

/// La bodega A con leche a 3.80 de costo y papa a 2.50 el kilo, y las dos clientas.
async fn con_leche_y_papa(prueba: &Prueba) {
    prueba.abrir().await;
    prueba.con_costo(QUIEN_A, LECHE, A_380).await;
    prueba.con_costo(QUIEN_A, PAPA, Some((250, 1000))).await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba.sembrar_cliente(QUIEN_A, LUCIA).await;
}

fn mas(pedido: Pedido, unidades: i64, gramos: i64, importe: i64) -> MasVendido {
    MasVendido {
        producto: Uuid::from_u128(pedido.id),
        nombre: pedido.nombre.to_owned(),
        unidades,
        gramos,
        importe: dinero(importe),
    }
}

// --- CA-1: el martes ---

/// La tabla entera, escrita a mano.
fn el_martes() -> Vista {
    let salsa = comun::resumen::SALSA;
    let dias = [
        ("2026-12-16", 6120),
        ("2026-12-17", 5040),
        ("2026-12-18", 7980),
        ("2026-12-19", 8750),
        ("2026-12-20", 5400),
        ("2026-12-21", 7630),
        ("2026-12-22", 5750),
    ];
    let gano = |ganancia| Ganancia {
        ganancia: Some(dinero(ganancia)),
        sin_costo: dinero(490),
    };
    Vista {
        resumen: Resumen {
            hoy: "2026-12-22".to_owned(),
            de_hoy: Periodo {
                desde: "2026-12-22".to_owned(),
                ventas: 5,
                vendido: dinero(5750),
                fiado: dinero(1500),
                efectivo: dinero(2470),
                de_pagos: dinero(850),
                devuelto: dinero(230),
                mas_vendidos: vec![
                    mas(LECHE, 5, 0, 2250),
                    mas(salsa, 3, 0, 840),
                    mas(GASEOSA, 2, 0, 600),
                ],
            },
            de_7_dias: Periodo {
                desde: "2026-12-16".to_owned(),
                ventas: 18,
                vendido: dinero(46_670),
                fiado: dinero(2357),
                efectivo: dinero(26_760),
                de_pagos: dinero(850),
                devuelto: dinero(0),
                mas_vendidos: vec![
                    mas(QUESO, 0, 13_301, 29_263),
                    mas(LECHE, 29, 0, 13_050),
                    mas(PAPA, 0, 3126, 1094),
                ],
            },
            del_mes: Periodo {
                desde: "2026-12-01".to_owned(),
                ventas: 20,
                vendido: dinero(100_000),
                fiado: dinero(2357),
                efectivo: dinero(66_590),
                de_pagos: dinero(850),
                devuelto: dinero(0),
                mas_vendidos: vec![
                    mas(QUESO, 0, 31_406, 69_093),
                    mas(LECHE, 59, 0, 26_550),
                    mas(PAPA, 0, 3126, 1094),
                ],
            },
            dias: dias
                .map(|(dia, vendido)| DiaVendido {
                    dia: dia.to_owned(),
                    vendido: dinero(vendido),
                })
                .into(),
        },
        ganancias: Ganancias {
            de_hoy: gano(1425),
            de_7_dias: gano(12_660),
            del_mes: gano(27_432),
        },
    }
}

/// CA-1: el martes de la bodega da su tabla entera, y la bodega de al lado no ve nada de eso.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_martes_de_la_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_el_martes(QUIEN_A).await;
    // Lo que ganó cada venta que vale ese día, en el orden en que llegaron.
    let ganancias = "SELECT (sum(l.importe - l.costo) - max(v.redondeo))::text
                       FROM ventas v JOIN venta_lineas l
                            ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
                      WHERE v.dia = '2026-12-22'
                        AND NOT EXISTS (SELECT FROM anulaciones WHERE venta_id = v.id)
                      GROUP BY v.id, v.version ORDER BY v.version";
    assert_eq!(
        prueba.textos(ganancias).await,
        ["140", "380", "340", "61", "511"]
    );
    let hoy = "2026-12-22";
    assert_eq!(prueba.segunda_cuenta(A, hoy).await, el_martes());
    assert_eq!(ver_resumen(&prueba.base, A, hoy).await, el_martes());

    let vacia = se_ve(
        &prueba,
        QUIEN_B,
        hoy,
        &[("hoy", NADA), ("7 días", NADA), ("mes", NADA)],
    )
    .await;
    assert_eq!(vacia.resumen.dias.len(), 7);
    assert!(vacia.resumen.del_mes.mas_vendidos.is_empty());
}

// --- CA-2: los casos sueltos ---

const OTRO_17: [LineaVendida; 1] = [LineaVendida {
    de: None,
    importe: Dinero::centimos(1700),
}];

/// Fiar S/ 17.00 el 21 y cobrar S/ 10.00 el 22, en efectivo o con Yape.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_un_pago_no_es_una_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    let con_yape = prueba.otra_bodega(1).await;
    prueba.sembrar_cliente(con_yape, CARMEN).await;
    for (quien, medio, entra) in [(QUIEN_A, Efectivo, 1000), (con_yape, YapePlin, 0)] {
        prueba
            .vendida_el(quien, 0x91, "2026-12-21 10:00:00", &OTRO_17, fiado(CARMEN))
            .await;
        prueba
            .pagado_el(
                quien,
                pago(0x71, CARMEN, 1000, medio),
                0,
                "2026-12-22 10:00:00",
            )
            .await;
        se_ve(
            &prueba,
            quien,
            "2026-12-21",
            &[("hoy", (1700, 0, None, 1700, 0))],
        )
        .await;
        let visto = se_ve(
            &prueba,
            quien,
            "2026-12-22",
            &[
                ("hoy", (0, entra, Some(0), 0, 0)),
                ("7 días", (1700, entra, None, 1700, 0)),
            ],
        )
        .await;
        let hoy = visto.resumen.de_hoy;
        assert_eq!((hoy.ventas, hoy.de_pagos), (0, dinero(entra)));
        assert_eq!(visto.resumen.de_7_dias.fiado, dinero(1700));
    }
}

/// Fiar S/ 8.57 que costó S/ 5.00, pagarlo con 7 céntimos de redondeo, y al día siguiente anular el
/// fiado, o el pago. Con el fiado se va el redondeo y el pago sigue valiendo (CA-4).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_un_fiado_pagado_con_redondeo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let con_pago_anulado = prueba.otra_bodega(1).await;
    let con_fiado_anulado = prueba.otra_bodega(2).await;
    // Un solo «paquete» de 8.57.
    let paquete = Pedido {
        precio: 857,
        ..GASEOSA
    };
    for quien in [con_fiado_anulado, con_pago_anulado] {
        prueba.con_costo(quien, paquete, Some((500, 1))).await;
        prueba.sembrar_cliente(quien, LUCIA).await;
        prueba
            .vendida_el(
                quien,
                0x91,
                "2026-12-21 10:00:00",
                &[unidades(paquete, 1, 857)],
                fiado(LUCIA),
            )
            .await;
        prueba
            .pagado_el(
                quien,
                pago(0x71, LUCIA, 850, Efectivo),
                7,
                "2026-12-22 10:00:00",
            )
            .await;
        se_ve(
            &prueba,
            quien,
            "2026-12-21",
            &[("hoy", (857, 0, Some(357), 0, 0))],
        )
        .await;
        se_ve(
            &prueba,
            quien,
            "2026-12-22",
            &[
                ("hoy", (0, 850, Some(-7), 0, 0)),
                ("7 días", (857, 850, Some(350), 0, 0)),
            ],
        )
        .await;
    }
    prueba
        .anulada_el(con_fiado_anulado, 0x91, "2026-12-23 09:00:00")
        .await;
    let siete = [("hoy", NADA), ("7 días", (0, 850, Some(0), 0, 0))];
    se_ve(&prueba, con_fiado_anulado, "2026-12-23", &siete).await;
    prueba
        .pago_anulado_el(con_pago_anulado, 0x71, "2026-12-23 09:00:00")
        .await;
    let siete = [("hoy", NADA), ("7 días", (857, 0, Some(357), 0, 0))];
    se_ve(&prueba, con_pago_anulado, "2026-12-23", &siete).await;
}

/// Lo devuelto: una venta en efectivo de antes del periodo que se anuló dentro de él.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_lo_devuelto_es_de_ventas_de_antes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    prueba
        .vendida_el(QUIEN_A, 0x91, "2026-12-21 10:00:00", &[papa()], BILLETE)
        .await;
    prueba
        .anulada_el(QUIEN_A, 0x91, "2026-12-22 10:00:00")
        .await;
    let devuelto = [("hoy", (0, 0, Some(0), 0, 230)), ("7 días", NADA)];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &devuelto).await;

    let otra = prueba.otra_bodega(1).await;
    prueba
        .vendida_el(otra, 0x91, "2026-11-30 10:00:00", &OTRO_17, BILLETE)
        .await;
    prueba.anulada_el(otra, 0x91, "2026-12-01 10:00:00").await;
    let los_17 = (0, 0, Some(0), 0, 1700);
    let el_1 = [("hoy", los_17), ("mes", los_17), ("7 días", NADA)];
    se_ve(&prueba, otra, "2026-12-01", &el_1).await;
    let el_7 = [("7 días", los_17), ("mes", los_17), ("hoy", NADA)];
    se_ve(&prueba, otra, "2026-12-07", &el_7).await;
}

/// Las ventas de un solo día: «Otro monto» con redondeo, una línea con costo y otra sin él, bajo el
/// costo, y CO-02 en efectivo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_ventas_de_un_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let sin_costo = Pedido {
        precio: 102,
        ..GASEOSA
    };
    let de_455 = Pedido {
        precio: 455,
        ..LECHE
    };
    for (n, lineas, pago, esperado) in [
        (1, vec![otro(305)], BILLETE, (300, 300, None, 305, 0)),
        (
            2,
            vec![unidades(de_455, 1, 455), unidades(sin_costo, 1, 102)],
            BILLETE,
            (550, 550, Some(68), 102, 0),
        ),
        (3, vec![papa()], BILLETE, (230, 230, Some(61), 0, 0)),
        (4, vec![papa()], YAPE, (237, 0, Some(68), 0, 0)),
    ] {
        let quien = prueba.otra_bodega(n).await;
        prueba.con_costo(quien, de_455, A_380).await;
        prueba.con_costo(quien, sin_costo, None).await;
        prueba.con_costo(quien, PAPA, Some((250, 1000))).await;
        prueba
            .vendida_el(quien, 0x91, "2026-12-22 10:00:00", &lineas, pago)
            .await;
        se_ve(&prueba, quien, "2026-12-22", &[("hoy", esperado)]).await;
    }
    let bajo_el_costo = prueba.otra_bodega(5).await;
    prueba.con_costo(bajo_el_costo, LECHE, Some((500, 1))).await;
    prueba
        .vendida_el(
            bajo_el_costo,
            0x91,
            "2026-12-22 10:00:00",
            &[leches(1)],
            YAPE,
        )
        .await;
    let pierde = [("hoy", (450, 0, Some(-50), 0, 0))];
    se_ve(&prueba, bajo_el_costo, "2026-12-22", &pierde).await;
}

/// CO-05, con Yape: 1 leche que costó 3.80, y 3 que costaron 4.20.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_05_el_ultimo_costo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    prueba
        .vendida_el(QUIEN_A, 0x91, "2026-12-22 08:00:00", &[leches(1)], YAPE)
        .await;
    prueba
        .sembrar_costo(QUIEN_A, LECHE.id, (4200, 10), false, 2)
        .await;
    prueba
        .vendida_el(QUIEN_A, 0x92, "2026-12-22 18:00:00", &[leches(3)], YAPE)
        .await;
    let esperado = [("hoy", (1800, 0, Some(160), 0, 0))];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &esperado).await;
}

/// Las tres que más soles hacen, sin «Otro monto»: lo de por peso y por monto se suma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_los_mas_vendidos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for pedido in [PAPA, PAN, LECHE, GASEOSA] {
        prueba.con_costo(QUIEN_A, pedido, None).await;
    }
    for (id, linea) in (0x91..).zip([
        peso(PAPA.id, 571, 350, 200),
        monto(PAPA.id, 200, 350, 571),
        unidades(PAN, 20, 30),
        leches(1),
        unidades(GASEOSA, 1, 300),
        otro(9000),
    ]) {
        prueba
            .vendida_el(QUIEN_A, id, "2026-12-22 10:00:00", &[linea], YAPE)
            .await;
    }
    let vista = se_ve(
        &prueba,
        QUIEN_A,
        "2026-12-22",
        &[("hoy", (10_750, 0, None, 10_750, 0))],
    )
    .await;
    let esperados = [
        mas(PAN, 20, 0, 600),
        mas(LECHE, 1, 0, 450),
        mas(PAPA, 0, 1142, 400),
    ];
    for periodo in [
        vista.resumen.de_hoy,
        vista.resumen.de_7_dias,
        vista.resumen.del_mes,
    ] {
        assert_eq!(periodo.mas_vendidos, esperados);
    }

    // Solo «Otro monto»: ninguno.
    let otra = prueba.otra_bodega(1).await;
    prueba
        .vendida_el(otra, 0x91, "2026-12-22 10:00:00", &OTRO_17, YAPE)
        .await;
    let solo = [("hoy", (1700, 0, None, 1700, 0))];
    let vista = se_ve(&prueba, otra, "2026-12-22", &solo).await;
    assert_eq!(vista.resumen.de_hoy.mas_vendidos, []);
}

/// Empatados, por nombre y luego por `id`, byte por byte: la «Z» va antes que la «a», y la «a» antes
/// que la «ñ». Una línea antes del redondeo pesa lo que dice, y lo anulado no cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_los_empatados_van_en_orden_de_bytes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let llamado = |id, nombre| Pedido {
        id,
        nombre,
        precio: 105,
        ..PAN
    };
    let [ene, arroz, zapallo_2, zapallo_1] = [
        llamado(0x101, "ñoqui inventado"),
        llamado(0x102, "arroz inventado"),
        llamado(0x104, "Zapallo inventado"),
        llamado(0x103, "Zapallo inventado"),
    ];
    for pedido in [ene, arroz, zapallo_2, zapallo_1, LECHE] {
        prueba.con_costo(QUIEN_A, pedido, None).await;
    }
    // En efectivo se cobran 4.20 por las cuatro: cada una sigue siendo de 1.05.
    let cuatro = [ene, arroz, zapallo_2, zapallo_1].map(|p| unidades(p, 1, 105));
    prueba
        .vendida_el(QUIEN_A, 0x91, "2026-12-22 10:00:00", &cuatro, BILLETE)
        .await;
    prueba
        .vendida_el(QUIEN_A, 0x92, "2026-12-22 11:00:00", &[leches(9)], YAPE)
        .await;
    prueba
        .anulada_el(QUIEN_A, 0x92, "2026-12-22 11:01:00")
        .await;
    let esperado = [("hoy", (420, 420, None, 420, 0))];
    let vista = se_ve(&prueba, QUIEN_A, "2026-12-22", &esperado).await;
    let esperados = [zapallo_1, zapallo_2, arroz].map(|p| mas(p, 1, 0, 105));
    assert_eq!(vista.resumen.de_hoy.mas_vendidos, esperados);
}

/// El nombre es el de ahora, y lo que cambió de forma en medio es una sola fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_que_cambio_de_nombre_y_de_forma(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_costo(QUIEN_A, PAN, None).await;
    prueba
        .vendida_el(
            QUIEN_A,
            0x91,
            "2026-12-22 08:00:00",
            &[unidades(PAN, 3, 30)],
            YAPE,
        )
        .await;
    let al_peso = Pedido {
        nombre: "Pan al peso",
        por_kilo: true,
        precio: 900,
        edicion: Some(1),
        ..PAN
    };
    let guardado = guardar(&prueba.base, QUIEN_A, al_peso).await;
    assert!(matches!(guardado, Guardado::Editado(_)), "{guardado:?}");
    prueba
        .vendida_el(
            QUIEN_A,
            0x92,
            "2026-12-22 09:00:00",
            &[peso(PAN.id, 1500, 900, 1350)],
            YAPE,
        )
        .await;
    let esperado = [("hoy", (1440, 0, None, 1440, 0))];
    let vista = se_ve(&prueba, QUIEN_A, "2026-12-22", &esperado).await;
    assert_eq!(
        vista.resumen.de_hoy.mas_vendidos,
        [mas(al_peso, 3, 1500, 1440)]
    );
}

// --- CA-3: no saber no es cero ---

/// Sin ninguna línea con costo, vacía. Un costo escrito después no cambia lo ya vendido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_sin_costo_no_se_sabe_y_escribirlo_despues_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_costo(QUIEN_A, LECHE, None).await;
    let hoy = "2026-12-22";
    prueba
        .vendida_el(QUIEN_A, 0x91, "2026-12-21 10:00:00", &[leches(2)], YAPE)
        .await;
    let sin_saber = [
        ("hoy", NADA),
        ("7 días", (900, 0, None, 900, 0)),
        ("mes", (900, 0, None, 900, 0)),
    ];
    se_ve(&prueba, QUIEN_A, hoy, &sin_saber).await;

    prueba
        .sembrar_costo(QUIEN_A, LECHE.id, (380, 1), false, 2)
        .await;
    se_ve(&prueba, QUIEN_A, hoy, &sin_saber).await;

    // La siguiente sí: 0.70. Lo de antes sigue sin costo.
    prueba
        .vendida_el(QUIEN_A, 0x92, "2026-12-22 10:00:00", &[leches(1)], YAPE)
        .await;
    let ya_se_sabe = [
        ("hoy", (450, 0, Some(70), 0, 0)),
        ("7 días", (1350, 0, Some(70), 900, 0)),
        ("mes", (1350, 0, Some(70), 900, 0)),
    ];
    se_ve(&prueba, QUIEN_A, hoy, &ya_se_sabe).await;
    // Y otro costo, más caro, tampoco la cambia.
    prueba
        .sembrar_costo(QUIEN_A, LECHE.id, (500, 1), false, 3)
        .await;
    se_ve(&prueba, QUIEN_A, hoy, &ya_se_sabe).await;

    // Anulada la única con costo, vuelve a no saberse.
    prueba
        .anulada_el(QUIEN_A, 0x92, "2026-12-22 11:00:00")
        .await;
    se_ve(&prueba, QUIEN_A, hoy, &sin_saber).await;
}

/// Un costo que redondea a 0 sí se sabe, y vender justo al costo es ganar 0.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_costar_cero_o_ganar_cero_no_es_no_saber(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    // 999 por un céntimo: uno cuesta 0.
    prueba.con_costo(QUIEN_A, PAN, Some((1, 999))).await;
    prueba.con_costo(QUIEN_A, LECHE, Some((450, 1))).await;
    for (id, hora, linea) in [
        (0x91, "2026-12-21 10:00:00", unidades(PAN, 1, 30)),
        (0x92, "2026-12-22 10:00:00", leches(1)),
    ] {
        prueba.vendida_el(QUIEN_A, id, hora, &[linea], YAPE).await;
    }
    let costos = "SELECT costo::text FROM venta_lineas ORDER BY venta_id";
    assert_eq!(prueba.textos(costos).await, ["0", "450"]);
    let ayer = [("hoy", (30, 0, Some(30), 0, 0))];
    se_ve(&prueba, QUIEN_A, "2026-12-21", &ayer).await;
    let hoy = [("hoy", (450, 0, Some(0), 0, 0))];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &hoy).await;
}

// --- CA-4: el redondeo ---

/// Una vez por venta, aunque tenga tres líneas con costo. El de una venta sin ningún costo no se resta
/// de lo que ganaron las otras.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_redondeo_se_resta_una_vez_por_venta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    prueba.con_costo(QUIEN_A, GASEOSA, Some((2400, 12))).await;
    // 4.50 + 2.37 + 3.00 = 9.87, y se cobran 9.80. Ganan 0.70 + 0.68 + 1.00 − 0.07.
    let tres = [leches(1), papa(), unidades(GASEOSA, 1, 300)];
    prueba
        .vendida_el(QUIEN_A, 0x91, "2026-12-22 10:00:00", &tres, BILLETE)
        .await;
    let una = [("hoy", (980, 980, Some(231), 0, 0))];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &una).await;
    prueba
        .vendida_el(QUIEN_A, 0x92, "2026-12-22 11:00:00", &[otro(309)], BILLETE)
        .await;
    let las_dos = [("hoy", (1280, 1280, Some(231), 309, 0))];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &las_dos).await;
}

/// El redondeo de un pago va en el día del pago, y también se resta de lo ganado con otras ventas. Si
/// ese día hubo ventas y ninguna tiene costo, sigue sin saberse.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_redondeo_de_un_pago_va_en_su_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    // 677 g de papa, fiados: 2.37. Paga 2.30.
    prueba
        .vendida_el(
            QUIEN_A,
            0x91,
            "2026-12-20 10:00:00",
            &[papa()],
            fiado(LUCIA),
        )
        .await;
    prueba
        .pagado_el(
            QUIEN_A,
            pago(0x71, LUCIA, 230, Efectivo),
            7,
            "2026-12-22 10:00:00",
        )
        .await;
    prueba
        .vendida_el(QUIEN_A, 0x92, "2026-12-22 11:00:00", &OTRO_17, YAPE)
        .await;
    let sin_saber = [
        ("hoy", (1700, 230, None, 1700, 0)),
        ("7 días", (1937, 230, Some(61), 1700, 0)),
    ];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &sin_saber).await;
    prueba
        .vendida_el(QUIEN_A, 0x93, "2026-12-22 12:00:00", &[leches(1)], YAPE)
        .await;
    let ya_se_sabe = [
        ("hoy", (2150, 230, Some(63), 1700, 0)),
        ("7 días", (2387, 230, Some(131), 1700, 0)),
    ];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &ya_se_sabe).await;
    // El 21 todavía no había pagado.
    let antes = [("hoy", NADA), ("7 días", (237, 0, Some(68), 0, 0))];
    se_ve(&prueba, QUIEN_A, "2026-12-21", &antes).await;
}

// --- CA-5: anuladas y atrasadas ---

/// Una del 20 que llega el 22 suma en el 20: sin marca, marcada, o con un token cerrado. Repetida no
/// suma otra vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_la_que_llega_tarde_suma_en_su_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    for (n, total, cierre, marcas) in [
        (1, None, None, "{}"),
        (2, Some(100), None, "{total_distinto}"),
        (3, None, Some("2026-12-20 09:00:00"), "{tras_un_cierre}"),
    ] {
        let quien = prueba.otra_bodega(n).await;
        prueba.con_costo(quien, LECHE, A_380).await;
        let atrasada = EnSuHora {
            id: 0x91,
            hecha: "2026-12-20 10:00:00",
            llego: "2026-12-22 08:00:00",
            cierre,
            total,
            lineas: &[leches(2)],
            pago: BILLETE,
        };
        prueba.vendida_en_su_hora(quien, &atrasada).await;
        assert_eq!(
            prueba.de_las_ventas(quien.bodega, "v.marcas").await,
            [marcas]
        );
        let las_dos = (900, 900, Some(140), 0, 0);
        let el_22 = [("hoy", NADA), ("7 días", las_dos), ("mes", las_dos)];
        let vista = se_ve(&prueba, quien, "2026-12-22", &el_22).await;
        let dias = vista.resumen.dias.iter().map(|d| d.vendido.en_centimos());
        assert_eq!(dias.collect::<Vec<_>>(), [0, 0, 0, 0, 900, 0, 0]);
        se_ve(&prueba, quien, "2026-12-20", &[("hoy", las_dos)]).await;

        let repetida = vender(&prueba.base, quien, &atrasada.pedida()).await;
        assert!(matches!(repetida, Vendido::Repetida { .. }), "{repetida:?}");
        se_ve(&prueba, quien, "2026-12-22", &el_22).await;
    }
}

/// Los tres renglones de las que llegan marcadas: una de otro mes, y una en efectivo que el dueño anula.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_las_marcadas_de_otro_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let de_noviembre = prueba.otra_bodega(1).await;
    prueba.con_costo(de_noviembre, LECHE, A_380).await;
    let una_leche = EnSuHora {
        id: 0x91,
        hecha: "2026-11-30 18:00:00",
        llego: "2026-12-02 08:00:00",
        cierre: Some("2026-11-30 17:00:00"),
        total: None,
        lineas: &[leches(1)],
        pago: YAPE,
    };
    prueba.vendida_en_su_hora(de_noviembre, &una_leche).await;
    let el_2 = [
        ("hoy", NADA),
        ("mes", NADA),
        ("7 días", (450, 0, Some(70), 0, 0)),
    ];
    se_ve(&prueba, de_noviembre, "2026-12-02", &el_2).await;

    let desconocida = prueba.otra_bodega(2).await;
    let de_17 = EnSuHora {
        id: 0x91,
        hecha: "2026-12-21 18:00:00",
        llego: "2026-12-22 08:00:00",
        cierre: Some("2026-12-21 17:00:00"),
        total: None,
        lineas: &OTRO_17,
        pago: BILLETE,
    };
    prueba.vendida_en_su_hora(desconocida, &de_17).await;
    let llego = [("hoy", NADA), ("7 días", (1700, 1700, None, 1700, 0))];
    se_ve(&prueba, desconocida, "2026-12-22", &llego).await;
    prueba
        .anulada_el(desconocida, 0x91, "2026-12-22 09:00:00")
        .await;
    let anulada = [("hoy", (0, 0, Some(0), 0, 1700)), ("7 días", NADA)];
    se_ve(&prueba, desconocida, "2026-12-22", &anulada).await;
}

/// Anular baja el día de la venta. Solo lo cobrado en efectivo es devuelto: ni Yape, ni tarjeta, ni lo
/// fiado, ni un pago que se anotó mal.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_anular_baja_el_dia_de_la_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    for (id, pago) in [
        (0x91, BILLETE),
        (0x92, YAPE),
        (0x93, Pago::Tarjeta),
        (0x94, fiado(CARMEN)),
        (0x95, BILLETE),
        (0x96, fiado(LUCIA)),
    ] {
        prueba
            .vendida_el(QUIEN_A, id, "2026-12-20 10:00:00", &[leches(1)], pago)
            .await;
    }
    let paga = pago(0x71, LUCIA, 450, Efectivo);
    prueba
        .pagado_el(QUIEN_A, paga, 0, "2026-12-20 11:00:00")
        .await;
    let las_seis = [("hoy", (2700, 1350, Some(420), 0, 0))];
    se_ve(&prueba, QUIEN_A, "2026-12-20", &las_seis).await;

    for id in [0x91, 0x92, 0x93, 0x94] {
        prueba.anulada_el(QUIEN_A, id, "2026-12-22 10:00:00").await;
    }
    prueba
        .pago_anulado_el(QUIEN_A, 0x71, "2026-12-22 11:00:00")
        .await;
    let quedan_dos = (900, 450, Some(140), 0, 0);
    let el_20 = se_ve(&prueba, QUIEN_A, "2026-12-20", &[("hoy", quedan_dos)]).await;
    assert_eq!(el_20.resumen.de_hoy.ventas, 2);
    assert_eq!(el_20.resumen.de_hoy.fiado, dinero(450));
    let el_22 = [
        ("hoy", (0, 0, Some(0), 0, 450)),
        ("7 días", quedan_dos),
        ("mes", quedan_dos),
    ];
    let vista = se_ve(&prueba, QUIEN_A, "2026-12-22", &el_22).await;
    assert_eq!(vista.resumen.dias[4].vendido, dinero(900));
}

// --- CA-6: el día de Lima y los periodos ---

/// Las 04:59:59 UTC son las 23:59:59 de Lima, del día anterior; las 05:00:00 ya no. Lo de después de
/// hoy no cuenta en ningún periodo: ni una venta, ni un pago, ni una anulación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_la_medianoche_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    let (antes, despues) = ("2026-12-22 23:59:59", "2026-12-23 00:00:00");
    prueba
        .vendida_el(QUIEN_A, 0x91, antes, &[leches(1)], YAPE)
        .await;
    prueba
        .vendida_el(QUIEN_A, 0x92, despues, &[leches(2)], YAPE)
        .await;
    let horas = "SELECT to_char(hora AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS') FROM ventas
                  ORDER BY id";
    assert_eq!(
        prueba.textos(horas).await,
        ["2026-12-23 04:59:59", "2026-12-23 05:00:00"]
    );
    let una = (450, 0, Some(70), 0, 0);
    let el_22 = [("hoy", una), ("7 días", una), ("mes", una)];
    se_ve(&prueba, QUIEN_A, "2026-12-22", &el_22).await;
    let el_23 = [
        ("hoy", (900, 0, Some(140), 0, 0)),
        ("7 días", (1350, 0, Some(210), 0, 0)),
    ];
    se_ve(&prueba, QUIEN_A, "2026-12-23", &el_23).await;

    // Los pagos, cada uno con su redondeo.
    let otra = prueba.otra_bodega(1).await;
    prueba.con_costo(otra, PAPA, Some((250, 1000))).await;
    for (cliente, venta, id, hora) in [(CARMEN, 0x91, 0x71, antes), (LUCIA, 0x92, 0x72, despues)] {
        prueba.sembrar_cliente(otra, cliente).await;
        prueba
            .vendida_el(
                otra,
                venta,
                "2026-12-10 10:00:00",
                &[papa()],
                fiado(cliente),
            )
            .await;
        prueba
            .pagado_el(otra, pago(id, cliente, 230, Efectivo), 7, hora)
            .await;
    }
    let uno = (0, 230, Some(-7), 0, 0);
    let el_22 = [
        ("hoy", uno),
        ("7 días", uno),
        ("mes", (474, 230, Some(129), 0, 0)),
    ];
    se_ve(&prueba, otra, "2026-12-22", &el_22).await;
    let el_23 = [("hoy", uno), ("7 días", (0, 460, Some(-14), 0, 0))];
    se_ve(&prueba, otra, "2026-12-23", &el_23).await;

    // Las anulaciones de ventas del 10, en efectivo.
    let anulando = prueba.otra_bodega(2).await;
    for (id, importe, hora) in [(0x91, 1000, antes), (0x92, 500, despues)] {
        prueba
            .vendida_el(
                anulando,
                id,
                "2026-12-10 10:00:00",
                &[otro(importe)],
                BILLETE,
            )
            .await;
        prueba.anulada_el(anulando, id, hora).await;
    }
    let devuelto = |centimos| (0, 0, Some(0), 0, centimos);
    let el_22 = [("hoy", devuelto(1000)), ("7 días", devuelto(1000))];
    se_ve(&prueba, anulando, "2026-12-22", &el_22).await;
    let el_23 = [("hoy", devuelto(500)), ("7 días", devuelto(1500))];
    se_ve(&prueba, anulando, "2026-12-23", &el_23).await;
}

/// Desde cuándo va cada periodo, con una venta el día antes de empezar y otra el primero. La base no
/// admite ventas del futuro: el año nuevo es el de 2026.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_los_periodos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    for (n, (hoy, desde_7, desde_mes, ventas, en_7, en_el_mes)) in (1..).zip([
        (
            "2026-12-22",
            "2026-12-16",
            "2026-12-01",
            &["2026-11-30", "2026-12-01", "2026-12-15", "2026-12-16"][..],
            8,
            2 + 4 + 8,
        ),
        // El mes es más corto que la semana.
        (
            "2026-01-03",
            "2025-12-28",
            "2026-01-01",
            &[
                "2025-12-27",
                "2025-12-28",
                "2025-12-31",
                "2026-01-01",
                "2026-01-03",
            ],
            2 + 4 + 8 + 16,
            8 + 16,
        ),
        (
            "2026-01-01",
            "2025-12-26",
            "2026-01-01",
            &["2025-12-25", "2025-12-26", "2025-12-31", "2026-01-01"],
            2 + 4 + 8,
            8,
        ),
        (
            "2026-03-01",
            "2026-02-23",
            "2026-03-01",
            &["2026-02-22", "2026-02-23", "2026-02-28", "2026-03-01"],
            2 + 4 + 8,
            8,
        ),
        // Con 29 de febrero, la semana empieza un día después.
        (
            "2024-03-01",
            "2024-02-24",
            "2024-03-01",
            &["2024-02-23", "2024-02-24", "2024-02-29", "2024-03-01"],
            2 + 4 + 8,
            8,
        ),
        // Un mes de 31 entero.
        (
            "2026-07-31",
            "2026-07-25",
            "2026-07-01",
            &["2026-06-30", "2026-07-01", "2026-07-24", "2026-07-25"],
            8,
            2 + 4 + 8,
        ),
    ]) {
        let quien = prueba.otra_bodega(n).await;
        // De 1, 2, 4, 8 y 16 soles: la suma dice cuáles entraron.
        let mut soles = 1;
        for (id, dia) in (0x91..).zip(ventas) {
            let linea = [otro(soles * 100)];
            prueba
                .vendida_el(quien, id, &format!("{dia} 12:00:00"), &linea, YAPE)
                .await;
            soles *= 2;
        }
        let sin_costo = |soles: i64| (soles * 100, 0, None, soles * 100, 0);
        let esperados = [("7 días", sin_costo(en_7)), ("mes", sin_costo(en_el_mes))];
        let Resumen {
            hoy: dice,
            de_hoy,
            de_7_dias,
            del_mes,
            dias,
        } = se_ve(&prueba, quien, hoy, &esperados).await.resumen;
        assert_eq!(dice, hoy);
        assert_eq!(
            [de_hoy.desde, de_7_dias.desde, del_mes.desde],
            [hoy, desde_7, desde_mes]
        );
        let ends = [&dias[0].dia, &dias[6].dia];
        assert_eq!(
            (dias.len(), ends),
            (7, [desde_7, hoy].map(str::to_owned).each_ref())
        );
    }
}

/// El renglón de enero: 1 leche el 28 de diciembre y 2 el 2 de enero, vistas el 3.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_los_primeros_dias_de_enero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    for (id, hora, cuantas) in [
        (0x91, "2025-12-28 10:00:00", 1),
        (0x92, "2026-01-02 10:00:00", 2),
    ] {
        prueba
            .vendida_el(QUIEN_A, id, hora, &[leches(cuantas)], YAPE)
            .await;
    }
    let el_3 = [
        ("hoy", NADA),
        ("7 días", (1350, 0, Some(210), 0, 0)),
        ("mes", (900, 0, Some(140), 0, 0)),
    ];
    se_ve(&prueba, QUIEN_A, "2026-01-03", &el_3).await;
}

/// «Hoy» es el día de Lima según la base, el mismo de la lista de ventas. El reloj se cambia aquí solo
/// para la tienda: antes que el `now()` de PostgreSQL encuentra el de la prueba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_hoy_es_el_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    prueba
        .sql("CREATE SCHEMA reloj; GRANT USAGE ON SCHEMA reloj TO mb_tienda")
        .await;
    let tienda = PgPoolOptions::new().max_connections(1).connect_lazy_with(
        conexion
            .username("mb_tienda")
            .options([("search_path", "reloj,pg_catalog,public")]),
    );
    let base = Base::desde_grupos(tienda.clone(), tienda);
    for (en_utc, hoy) in [
        ("2026-12-23 04:59:59.999", "2026-12-22"),
        ("2026-12-23 05:00:00", "2026-12-23"),
        ("2027-01-01 04:59:59", "2026-12-31"),
        ("2027-01-01 05:00:00", "2027-01-01"),
        ("2028-03-01 04:00:00", "2028-02-29"),
    ] {
        prueba
            .sql(&format!(
                "CREATE OR REPLACE FUNCTION reloj.now() RETURNS timestamptz LANGUAGE sql STABLE
                     AS $$ SELECT timestamptz '{en_utc}+00' $$"
            ))
            .await;
        let mut lectura = base.leer(A).await.unwrap();
        let lista = lectura.ventas_del_dia(None, None).await.unwrap().unwrap();
        assert_eq!(lista.hoy, hoy, "el reloj de la prueba no sirve");
        assert_eq!(lectura.hoy().await.unwrap(), dia(hoy), "{en_utc}");
    }
}

// --- CA-9: un solo instante ---

/// Lo que se vende, se anula y se cobra con la lectura ya abierta no entra ni a medias: el resumen, las
/// ganancias y «hoy» son de cuando se abrió.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_lo_que_pasa_en_medio_no_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    let hoy = "2026-12-22";
    for (id, pago) in [(0x91, BILLETE), (0x92, fiado(CARMEN))] {
        prueba
            .vendida_el(QUIEN_A, id, "2026-12-22 10:00:00", &[leches(1)], pago)
            .await;
    }
    let antes = prueba.segunda_cuenta(A, hoy).await;
    assert_eq!(renglon(&antes, "hoy"), (900, 450, Some(140), 0, 0));

    let mut lectura = prueba.base.leer(A).await.unwrap();
    let resumen = lectura.resumen(dia(hoy)).await.unwrap();
    assert_eq!(resumen, antes.resumen);
    prueba
        .vendida_el(
            QUIEN_A,
            0x93,
            "2026-12-22 11:00:00",
            &[leches(3), papa()],
            BILLETE,
        )
        .await;
    prueba
        .anulada_el(QUIEN_A, 0x91, "2026-12-22 11:30:00")
        .await;
    prueba
        .pagado_el(
            QUIEN_A,
            pago(0x71, CARMEN, 450, Efectivo),
            0,
            "2026-12-22 12:00:00",
        )
        .await;
    let ganancias = lectura.ganancias(dia(hoy)).await.unwrap();
    assert_eq!(ganancias, antes.ganancias);
    assert_eq!(lectura.resumen(dia(hoy)).await.unwrap(), antes.resumen);
    drop(lectura);

    // 13.50 + 2.37 son 15.80 en efectivo, y 4.50 de la fiada. Gana 2.10 + 0.68 − 0.07 + 0.70.
    let despues = [("hoy", (2030, 2030, Some(341), 0, 0))];
    se_ve(&prueba, QUIEN_A, hoy, &despues).await;
}

/// Con alguien vendiendo, fiando, cobrando y anulando sin parar, cada respuesta cuadra por dentro: toda
/// venta es de una leche, que deja 0.70.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_mientras_otro_vende_cada_respuesta_es_de_un_instante(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_leche_y_papa(&prueba).await;
    let base = prueba.base_ancha(1);
    let hoy = "2026-12-22";
    let termino = Cell::new(false);
    let trabajar = async {
        for n in 0..40_u128 {
            let (en_efectivo, fiada) = (0x1000 + n, 0x2000 + n);
            for (id, pago) in [(en_efectivo, BILLETE), (fiada, fiado(CARMEN))] {
                let hora = "2026-12-22 10:00:00";
                prueba
                    .vendida_el(QUIEN_A, id, hora, &[leches(1)], pago)
                    .await;
            }
            let paga = pago(0x3000 + n, CARMEN, 450, Efectivo);
            prueba
                .pagado_el(QUIEN_A, paga, 0, "2026-12-22 11:00:00")
                .await;
            if n % 2 == 0 {
                anulada(&prueba.base, QUIEN_A, en_efectivo).await;
            }
        }
        termino.set(true);
    };
    let mirar = async {
        let mut vistas = BTreeSet::new();
        loop {
            let ultima = termino.get();
            let mut lectura = base.leer(A).await.unwrap();
            let p = lectura.resumen(dia(hoy)).await.unwrap().de_hoy;
            let gano = lectura.ganancias(dia(hoy)).await.unwrap().de_hoy;
            let lista = lectura.ventas_del_dia(Some(dia(hoy)), None).await;
            let suma = lista.unwrap().unwrap().suma;
            drop(lectura);
            let unidades: i64 = p.mas_vendidos.iter().map(|m| m.unidades).sum();
            assert_eq!((suma.ventas, suma.vendido), (p.ventas, p.vendido));
            assert_eq!(p.vendido, dinero(450 * p.ventas));
            assert_eq!(unidades, p.ventas);
            assert_eq!(gano.ganancia, Some(dinero(70 * p.ventas)));
            let [vendido, fiado, efectivo, de_pagos] =
                [p.vendido, p.fiado, p.efectivo, p.de_pagos].map(Dinero::en_centimos);
            assert_eq!(efectivo, vendido - fiado + de_pagos);
            // Se cobra después de fiar, de a uno.
            assert!([0, 450].contains(&(fiado - de_pagos)), "{p:?}");
            vistas.insert((p.ventas, efectivo));
            if ultima {
                return (vistas.len(), p.ventas);
            }
        }
    };
    let ((), (distintas, al_final)) = tokio::join!(trabajar, mirar);
    // 80 vendidas y 20 anuladas.
    assert_eq!(al_final, 60);
    assert!(distintas > 5, "casi no se cruzaron: {distintas}");
}

// --- CA-10: siempre cuadra ---

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// El resumen se compara con la segunda cuenta al soltar `Prueba`: si a la tienda se le esconde algo, ya
/// no cuadra, y se dice qué. Aquí las cifras son las del martes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_si_el_resumen_dice_otra_cosa_la_prueba_falla(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    prueba.sembrar_el_martes(QUIEN_A).await;
    // Un pago que se anotó mal: no cambia nada.
    let mal = pago(0x72, CARMEN, 500, Efectivo);
    prueba
        .pagado_el(QUIEN_A, mal, 0, "2026-12-22 13:00:00")
        .await;
    prueba
        .pago_anulado_el(QUIEN_A, 0x72, "2026-12-22 13:01:00")
        .await;
    assert_eq!(
        prueba.segunda_cuenta(A, "2026-12-22").await,
        el_martes(),
        "lo sembrado"
    );
    // Lo que falla es el resumen y nada más.
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);
    for (tabla, regla, dicen) in [
        (
            "ventas",
            "medio <> 'fiado'",
            &[
                "de_hoy.ventas responde 4 y es 5",
                "de_hoy.vendido responde 4250 y es 5750",
                "de_hoy.fiado responde 0 y es 1500",
            ][..],
        ),
        (
            "anulaciones",
            "false",
            &[
                "de_hoy.ventas responde 6 y es 5",
                "de_hoy.devuelto responde 0 y es 230",
            ],
        ),
        (
            "venta_lineas",
            "modo <> 'otro'",
            &["de_hoy.sin_costo responde 150 y es 490"],
        ),
        (
            "venta_lineas",
            "costo IS NULL",
            &["de_hoy.ganancia responde - y es 1425"],
        ),
        (
            "movimientos_cuenta",
            "tipo <> 'pago'",
            &[
                "de_hoy.efectivo responde 1620 y es 2470",
                "del_mes.de_pagos responde 0 y es 850",
            ],
        ),
        (
            "movimientos_cuenta",
            "tipo <> 'redondeo'",
            &[
                "de_hoy.ganancia responde 1432 y es 1425",
                "de_7_dias.ganancia responde 12667 y es 12660",
            ],
        ),
        (
            "movimientos_cuenta",
            "tipo <> 'anulacion'",
            &["de_hoy.efectivo responde 2970 y es 2470"],
        ),
        // Aquí puede fallar la consulta entera: basta con que se diga.
        ("productos", "nombre <> 'Leche Gloria 400 g'", &[""]),
    ] {
        prueba
            .sql(&format!(
                "CREATE POLICY escondida ON {tabla} AS RESTRICTIVE USING ({regla})"
            ))
            .await;
        let otra = preparar(conexion.clone());
        let fallo = fallo_de(|| drop(otra)).unwrap_or_else(|| panic!("no falló: {tabla} {regla}"));
        for dice in dicen {
            assert!(
                fallo.contains(&format!("el resumen no cuadra: a|2026-12-22: {dice}")),
                "{tabla} {regla}: {fallo}"
            );
        }
        prueba
            .sql(&format!("DROP POLICY escondida ON {tabla}"))
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{tabla} {regla}");
    }
}

/// Lo que no se puede sembrar en la base se le cambia a la respuesta: cada dato que no es, `dias` que no
/// suma los 7 días, y una lista de hoy que dice otra cosa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_cada_descuadre_del_resumen_se_dice(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_el_martes(QUIEN_A).await;
    let es = el_martes();
    let responde = ver_resumen(&prueba.base, A, "2026-12-22").await;
    let lista = (5, dinero(5750));
    assert_eq!(responde.descuadres(&es, lista), Vec::<String>::new());

    let con = |cambio: fn(&mut Vista)| {
        let mut otra = responde.clone();
        cambio(&mut otra);
        otra.descuadres(&es, lista)
    };
    assert_eq!(
        con(|v| v.resumen.hoy = "2026-12-23".to_owned()),
        ["hoy responde 2026-12-23 y es 2026-12-22"]
    );
    assert_eq!(
        con(|v| v.resumen.del_mes.desde = "2026-11-22".to_owned()),
        ["del_mes.desde responde 2026-11-22 y es 2026-12-01"]
    );
    assert_eq!(
        con(|v| v.ganancias.del_mes.ganancia = None),
        ["del_mes.ganancia responde - y es 27432"]
    );
    assert_eq!(con(|v| v.resumen.de_7_dias.mas_vendidos.clear()).len(), 1);
    let dicen = con(|v| v.resumen.dias[0].vendido = Dinero::centimos(6121));
    assert_eq!(dicen.len(), 2, "{dicen:?}");
    assert_eq!(dicen[1], "dias suma 46671 y de_7_dias dice 46670");
    for otra_lista in [(6, dinero(5750)), (5, dinero(5751))] {
        let dicen = responde.descuadres(&es, otra_lista);
        assert_eq!(dicen.len(), 1, "{dicen:?}");
        assert!(dicen[0].contains("la lista de hoy dice"), "{dicen:?}");
    }
}

/// B no aparece en lo de A, con los mismos identificadores: cada una, su martes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_dos_bodegas_con_los_mismos_identificadores(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_el_martes(QUIEN_A).await;
    // La misma venta, el mismo producto y el mismo cliente, con otras cifras.
    prueba.con_costo(QUIEN_B, LECHE, Some((400, 1))).await;
    prueba.sembrar_cliente(QUIEN_B, LUCIA).await;
    prueba
        .vendida_el(
            QUIEN_B,
            0x2201,
            "2026-12-22 08:10:00",
            &[leches(2)],
            fiado(LUCIA),
        )
        .await;
    let paga = pago(0x71, LUCIA, 100, Tarjeta);
    prueba
        .pagado_el(QUIEN_B, paga, 0, "2026-12-22 12:30:00")
        .await;
    assert_eq!(
        ver_resumen(&prueba.base, A, "2026-12-22").await,
        el_martes()
    );
    let de_b = [("hoy", (900, 0, Some(100), 0, 0))];
    let vista = se_ve(&prueba, QUIEN_B, "2026-12-22", &de_b).await;
    assert_eq!(vista.resumen.del_mes.mas_vendidos, [mas(LECHE, 2, 0, 900)]);
    assert_eq!(prueba.segunda_cuenta(B, "2026-12-22").await, vista);
}
