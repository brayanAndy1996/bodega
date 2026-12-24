//! Spec 010: fiar y la cuenta de cada cliente, contra PostgreSQL (CA-2 a CA-6 y CA-9 a CA-12). Los
//! montos esperados están escritos a mano, y lo que se compara es lo que quedó guardado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::clientes::{
    CARMEN, Escrito, JULIO, LUCIA, bajar_clientes, corregir_cliente, cuenta_de, debe, fiada, fiado,
    fiar, intentar_fiar, sin_deuda,
};
use comun::hechas::{anulada, anular, del_dia, ver};
use comun::productos::{LECHE, PAN, bajar};
use comun::ventas::{
    DIA, DeVenta, GASEOSA, Linea, MINUTO, PAPA, YAPE, ahora, efectivo, monto, movido, otro, peso,
    vender, vender_en, vendida, venta,
};
use comun::{
    A, B, DESDE_OTRO, OTRO_DISPOSITIVO, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar,
};
use datos::{
    Anulada, Cliente, ClienteGuardado, DeCuenta, LineaVendida, MOVIMIENTOS_POR_PAGINA, Pago,
    Producto, Quien, TipoDeCuenta, Vendido,
};
use dominio::Dinero;
use dominio::ventas::Medio;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use uuid::Uuid;

const VENDEDOR: Quien = Quien {
    usuario: Uuid::from_u128(0xA2),
    dispositivo: OTRO_DISPOSITIVO,
    ..QUIEN_A
};

/// Una hora cualquiera para lo que se siembra: noviembre de 2023.
const HORA: i64 = 1_700_000_000_123;

/// 24 leches, 24 gaseosas, 24 panes y 3 kilos de papa, contados, y Carmen, Lucía y Julio sin deuda:
/// A queda en la versión 11.
async fn con_clientes(prueba: &Prueba) -> ([Producto; 4], [Cliente; 3]) {
    prueba.abrir().await;
    let productos = [
        prueba.con_stock(QUIEN_A, LECHE, 24).await,
        prueba.con_stock(QUIEN_A, GASEOSA, 24).await,
        prueba.con_stock(QUIEN_A, PAN, 24).await,
        prueba.con_stock(QUIEN_A, PAPA, 3000).await,
    ];
    let clientes = [
        prueba.sembrar_cliente(QUIEN_A, CARMEN).await,
        prueba.sembrar_cliente(QUIEN_A, LUCIA).await,
        prueba.sembrar_cliente(QUIEN_A, JULIO).await,
    ];
    (productos, clientes)
}

/// 5 leches a 4.50: S/ 22.50.
fn cinco_leches(id: u128, cliente: Escrito) -> DeVenta<LineaVendida> {
    venta(id, &[(LECHE.id, 5, 450).vendida()], fiado(cliente))
}

/// CO-01, fiado: S/ 17.00.
fn co_01(id: u128, pago: Pago) -> DeVenta<LineaVendida> {
    let lineas = [
        (LECHE.id, 1, 450).vendida(),
        (GASEOSA.id, 3, 300).vendida(),
        monto(PAPA.id, 200, 350, 571),
        (PAN.id, 5, 30).vendida(),
    ];
    venta(id, &lineas, pago)
}

fn dinero(centimos: i64) -> Dinero {
    Dinero::centimos(centimos)
}

/// `deuda` de cada cliente de A, en el orden de sus identificadores.
async fn deudas(prueba: &Prueba) -> Vec<String> {
    prueba
        .textos(
            "SELECT deuda::text FROM clientes WHERE right(bodega_id::text, 1) = 'a' ORDER BY id",
        )
        .await
}

// --- CA-2: fiar ---

/// CO-06 sin su pago: 22.50 y luego 39.50, con su stock.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_06_dos_fiados_suman_la_deuda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let ([leche, gaseosa, pan, papa], [carmen, _, _]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    let bitacora = prueba.bitacora().await;

    let primera = cinco_leches(0x91, CARMEN);
    let (vendido, queda) = fiar(base, QUIEN_A, &primera).await;
    assert_eq!(vendido, Vendido::Nueva(vec![movido(&leche, 19, 12)]));
    assert_eq!(queda, Some(debe(&carmen, 2250, primera.hora, 12)));

    let segunda = co_01(0x92, fiado(CARMEN));
    let (vendido, queda) = fiar(base, QUIEN_A, &segunda).await;
    assert_eq!(
        vendido,
        Vendido::Nueva(vec![
            movido(&leche, 18, 13),
            movido(&gaseosa, 21, 13),
            movido(&papa, 2429, 13),
            movido(&pan, 19, 13),
        ])
    );
    assert_eq!(queda, Some(debe(&carmen, 3950, segunda.hora, 13)));

    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|fiado|2250|0|2250|2250|-|-|12",
            "a|92|a1|d|fiado|1700|0|1700|1700|-|-|13"
        ]
    );
    assert_eq!(
        prueba.cuentas().await,
        ["a|c1|fiado|91|2250|12|a1", "a|c1|fiado|92|1700|13|a1"]
    );
    // Los demás siguen sin deber, y fiar no se anota en la bitácora: lo dice la venta.
    assert_eq!(deudas(&prueba).await, ["3950", "0", "0"]);
    assert_eq!(prueba.bitacora().await, bitacora);
    let hecha = ver(base, A, 0x91).await.unwrap();
    assert_eq!(hecha.pago, fiado(CARMEN));
}

/// La tabla de Lucía de `valores.md`: el peso no se redondea, el total que vale es el del servidor, y
/// una de hace dos días entra en su día (CA-5).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_ca_05_la_tabla_de_lucia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, [_, lucia, _]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    let reloj = ahora();
    let papa = |id, hace, total| DeVenta {
        hora: reloj - hace,
        reloj,
        total,
        ..venta(id, &[peso(PAPA.id, 677, 350, 237)], fiado(LUCIA))
    };
    let primera = papa(0x91, 20 * MINUTO, None);
    let marcada = papa(0x92, 10 * MINUTO, Some(230));
    let atrasada = DeVenta {
        hora: reloj - 2 * DIA,
        reloj,
        ..venta(0x93, &[(LECHE.id, 1, 450)], fiado(LUCIA))
    };
    let queda = fiada(base, QUIEN_A, &primera).await;
    assert_eq!(queda, debe(&lucia, 237, primera.hora, 12));
    let queda = fiada(base, QUIEN_A, &marcada).await;
    assert_eq!(queda, debe(&lucia, 474, marcada.hora, 13));
    // La última vez sigue siendo la de hace 10 minutos.
    let queda = fiada(base, QUIEN_A, &atrasada).await;
    assert_eq!(queda, debe(&lucia, 924, marcada.hora, 14));

    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|fiado|237|0|237|237|-|-|12",
            "a|92|a1|d|fiado|237|0|237|230|-|total_distinto|13",
            "a|93|a1|d|fiado|450|0|450|450|-|-|14"
        ]
    );
    // En su lugar de la cuenta, de la más nueva a la más antigua, con la hora de la venta.
    let cuenta = cuenta_de(base, A, LUCIA, None).await.unwrap();
    let van: Vec<_> = cuenta
        .movimientos
        .iter()
        .map(|m| (m.venta.unwrap().as_u128(), m.cambio, m.hora))
        .collect();
    assert_eq!(
        van,
        [
            (0x92, 237, marcada.hora),
            (0x91, 237, primera.hora),
            (0x93, 450, atrasada.hora)
        ]
    );
    assert_eq!((cuenta.cliente, cuenta.hay_mas), (queda, false));
    // Y en su día: el de la hora de Lima en que se vendió.
    let dia = "to_char(v.hora_celular AT TIME ZONE 'America/Lima', 'YYYY-MM-DD')";
    let dia = prueba.de_las_ventas(A, dia).await.pop().unwrap();
    let ese_dia = del_dia(base, A, &dia).await;
    let van: Vec<_> = ese_dia.ventas.iter().map(|v| (v.medio, v.total)).collect();
    assert_eq!(van, [(Medio::Fiado, dinero(450))]);
}

/// Con el reloj del celular dos años adelantado, la cuenta lleva la hora corregida y no la del
/// celular: la última vez nunca queda en el futuro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_la_cuenta_lleva_la_hora_que_vale(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    let reloj = ahora() + 730 * DIA;
    let adelantada = DeVenta {
        hora: reloj - 10 * MINUTO,
        reloj,
        ..cinco_leches(0x91, CARMEN)
    };
    let queda = fiada(base, QUIEN_A, &adelantada).await;
    let hecha = ver(base, A, 0x91).await.unwrap();
    assert_eq!(
        prueba.ventas().await[0].split('|').nth(10),
        Some("hora_corregida")
    );
    assert_eq!(queda.ultima_vez, Some(hecha.hora));
    assert!(hecha.hora <= ahora() - 9 * MINUTO, "{}", hecha.hora);
    let cuenta = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!(cuenta.movimientos[0].hora, hecha.hora);
}

/// Un vendedor fía igual que el dueño (CA-14), y queda quién fue. Por la suma más grande que se puede
/// vender, a quien no debía nada: entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_un_vendedor_fia_cualquier_suma_y_queda_su_nombre(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let (_, [carmen, _, _]) = con_clientes(&prueba).await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900480319", "vendedor")
        .await;
    let lineas = [otro(9_999_999); 10];
    let enorme = venta(0x91, &[&lineas[..], &[otro(9)]].concat(), fiado(CARMEN));
    let queda = fiada(&prueba.base, VENDEDOR, &enorme).await;
    assert_eq!(queda, debe(&carmen, 99_999_999, enorme.hora, 12));
    assert_eq!(prueba.cuentas().await, ["a|c1|fiado|91|99999999|12|a2"]);
}

/// Las ventas pagadas no tocan ninguna cuenta: responden y guardan lo de antes (CA-14).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_una_venta_pagada_no_toca_ninguna_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let clientes = prueba.clientes().await;
    for (id, pago) in [(0x91, efectivo(2000)), (0x92, YAPE), (0x93, Pago::Tarjeta)] {
        vendida(&prueba.base, QUIEN_A, &co_01(id, pago)).await;
    }
    assert_eq!(prueba.clientes().await, clientes);
    assert_eq!(prueba.cuentas().await, Vec::<String>::new());
    let de_quien = prueba.de_las_ventas(A, "coalesce(cliente_id::text, '-')");
    assert_eq!(de_quien.await, ["-", "-", "-"]);
}

// --- CA-3: el mismo fiado otra vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_repetirlo_no_suma(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let ([leche, ..], [carmen, _, _]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    let primera = cinco_leches(0x91, CARMEN);
    fiada(base, QUIEN_A, &primera).await;
    let foto = prueba.foto().await;
    let repetida = |leche| Vendido::Repetida {
        total: dinero(2250),
        productos: vec![leche],
    };
    for (quien, reloj) in [
        (QUIEN_A, primera.reloj),
        (QUIEN_A, primera.reloj + 30_000),
        (DESDE_OTRO, 0),
    ] {
        let otra_vez = DeVenta {
            reloj,
            ..primera.clone()
        };
        let respuesta = fiar(base, quien, &otra_vez).await;
        let queda = debe(&carmen, 2250, primera.hora, 12);
        assert_eq!(respuesta, (repetida(movido(&leche, 19, 12)), Some(queda)));
        assert_eq!(prueba.foto().await, foto, "{reloj}");
    }

    // Después de otro fiado y de corregirla, repetir el primero trae la deuda y el nombre de ahora.
    prueba
        .sembrar_fiado(DESDE_OTRO, 0x92, CARMEN, 1700, HORA)
        .await;
    prueba
        .sql(
            "UPDATE clientes SET nombre = 'Sra. Carmen del 302', edicion = 2
              WHERE nombre = 'Sra. Carmen'",
        )
        .await;
    let foto = prueba.foto().await;
    let queda = Cliente {
        nombre: "Sra. Carmen del 302".to_owned(),
        edicion: 2,
        ..debe(&carmen, 3950, primera.hora, 13)
    };
    let respuesta = fiar(base, QUIEN_A, &primera).await;
    assert_eq!(respuesta, (repetida(movido(&leche, 19, 12)), Some(queda)));
    assert_eq!(prueba.foto().await, foto);
}

/// CO-09, con un fiado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_co_09_veinte_a_la_vez_suman_una_deuda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let ([leche, ..], [carmen, _, _]) = con_clientes(&prueba).await;
    let primera = cinco_leches(0x91, CARMEN);
    let respuestas = a_la_vez(
        &prueba,
        A,
        vec![primera.clone(); 20],
        |base, pedida| async move { fiar(&base, QUIEN_A, &pedida).await },
    )
    .await;
    let queda = Some(debe(&carmen, 2250, primera.hora, 12));
    let productos = vec![movido(&leche, 19, 12)];
    let nueva = (Vendido::Nueva(productos.clone()), queda.clone());
    let repetida = Vendido::Repetida {
        total: dinero(2250),
        productos,
    };
    let repetida = (repetida, queda);
    let cuantas = |esperada: &(Vendido, Option<Cliente>)| {
        respuestas.iter().filter(|r| *r == esperada).count()
    };
    assert_eq!(
        (cuantas(&nueva), cuantas(&repetida)),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.cuentas().await, ["a|c1|fiado|91|2250|12|a1"]);
    assert_eq!(prueba.contadores(A).await, "12 3");
}

/// El mismo identificador a nombre de otro, o con otro medio, no es la misma venta: ninguna deuda
/// cambia. La primera se siembra: aquí se prueba con qué se compara, y no cómo se guarda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_con_otro_cliente_u_otro_medio_no_es_la_misma(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 1700, HORA)
        .await;
    let primera = DeVenta {
        hora: HORA,
        ..venta(0x91, &[otro(1700)], fiado(CARMEN))
    };
    let inventado = Escrito { id: 0xC9, ..CARMEN };
    let foto = prueba.foto().await;
    for (que, pago) in [
        ("otro cliente", fiado(LUCIA)),
        (
            "el identificador se mira antes que el cliente",
            fiado(inventado),
        ),
        ("Yape", YAPE),
        ("tarjeta", Pago::Tarjeta),
        ("efectivo", efectivo(1700)),
    ] {
        let otra = DeVenta {
            pago,
            ..primera.clone()
        };
        let respuesta = vender(base, QUIEN_A, &otra).await;
        assert_eq!(respuesta, Vendido::YaGuardada, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    let repetida = Vendido::Repetida {
        total: dinero(1700),
        productos: Vec::new(),
    };
    assert_eq!(vender(base, QUIEN_A, &primera).await, repetida);
    assert_eq!(prueba.foto().await, foto);

    // Al revés, una pagada con Yape no pasa a ser un fiado.
    let pagada = venta(0x92, &[otro(1700)], YAPE);
    vendida(base, QUIEN_A, &pagada).await;
    let foto = prueba.foto().await;
    let ahora_fiada = DeVenta {
        pago: fiado(CARMEN),
        ..pagada
    };
    let respuesta = vender(base, QUIEN_A, &ahora_fiada).await;
    assert_eq!(respuesta, Vendido::YaGuardada);
    assert_eq!(prueba.foto().await, foto);
}

/// La misma venta llega a la vez a nombre de dos personas: vale la primera que llegó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_la_misma_a_la_vez_para_dos_clientes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let ([leche, ..], [carmen, _, _]) = con_clientes(&prueba).await;
    let de_carmen = cinco_leches(0x91, CARMEN);
    let de_lucia = DeVenta {
        pago: fiado(LUCIA),
        ..de_carmen.clone()
    };
    let hacer = |base: datos::Base, pedida| async move { fiar(&base, QUIEN_A, &pedida).await };
    let hora = de_carmen.hora;
    let respuestas = en_ese_orden(&prueba, A, [de_carmen, de_lucia], hacer).await;
    let nueva = Vendido::Nueva(vec![movido(&leche, 19, 12)]);
    assert_eq!(
        respuestas,
        [
            (nueva, Some(debe(&carmen, 2250, hora, 12))),
            (Vendido::YaGuardada, None)
        ]
    );
    assert_eq!(deudas(&prueba).await, ["2250", "0", "0"]);
}

/// Dos bodegas con un cliente del mismo identificador y una venta igual no se estorban.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_bodegas_no_se_estorban(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_cliente(quien, CARMEN).await;
    }
    let pedida = venta(0x91, &[otro(1700)], fiado(CARMEN));
    let queda = debe(&sin_deuda(CARMEN, 1, 1), 1700, pedida.hora, 2);
    assert_eq!(fiada(base, QUIEN_A, &pedida).await, queda);
    assert_eq!(
        prueba.clientes().await,
        [
            "a|c1|Sra. Carmen|987654321|1700|2|1",
            "b|c1|Sra. Carmen|987654321|0|1|1"
        ]
    );
    assert_eq!(fiada(base, QUIEN_B, &pedida).await, queda);
}

// --- CA-4: varios a la vez, y cortes ---

/// Dos celulares le fían 20 ventas de S/ 1.00 cada uno, cruzadas: debe S/ 40.00 más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_dos_celulares_fian_cuarenta_a_la_misma_persona(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x90, CARMEN, 1250, HORA)
        .await;
    let hacer = |base: datos::Base, (quien, primera): (Quien, u128)| async move {
        let mut deudas = Vec::new();
        for id in primera..primera + 20 {
            let pedida = venta(id, &[otro(100)], fiado(CARMEN));
            deudas.push(fiada(&base, quien, &pedida).await.deuda);
        }
        deudas
    };
    let pedidos = vec![(QUIEN_A, 0xA00), (DESDE_OTRO, 0xB00)];
    let respuestas = a_la_vez(&prueba, A, pedidos, hacer).await;
    // Cada respuesta dijo una deuda distinta: ninguna se pisó con otra.
    let mut dijeron = respuestas.concat();
    dijeron.sort_unstable();
    let esperadas: Vec<i64> = (1..=40).map(|n| 1250 + 100 * n).collect();
    assert_eq!(dijeron, esperadas);
    assert_eq!(deudas(&prueba).await, ["5250", "0", "0"]);
    assert_eq!(prueba.cuentas().await.len(), 41);
}

/// La parte que falla no deja a las demás: ni la venta, ni el stock, ni su fila, ni la deuda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_si_falla_una_parte_no_queda_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, [carmen, _, _]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    let pedida = cinco_leches(0x91, CARMEN);
    let foto = prueba.foto().await;
    for (tabla, regla) in [
        ("ventas", "false"),
        ("venta_lineas", "false"),
        ("movimientos_stock", "cambio <> -5"),
        ("productos", "stock <> 19"),
        ("movimientos_cuenta", "false"),
        ("clientes", "deuda <> 2250"),
    ] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        let error = intentar_fiar(base, QUIEN_A, &pedida)
            .await
            .expect_err("no avisó");
        // Y falló por eso, sin decir de quién era la cuenta (CA-13).
        assert_eq!(datos::motivo(&error), "PostgreSQL 23514 llena", "{tabla}");
        assert_eq!(prueba.foto().await, foto, "{tabla}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    // Cortada antes de confirmar tampoco queda nada, y repetida entra entera.
    let mut escritura = base.escribir(A).await.unwrap();
    let respuesta = vender_en(&mut escritura, QUIEN_A, &pedida).await.unwrap();
    assert!(matches!(respuesta, Vendido::Nueva(_)), "{respuesta:?}");
    let dentro = escritura.cliente(carmen.id).await.unwrap().unwrap();
    assert_eq!(dentro.deuda, 2250);
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    let queda = fiada(base, QUIEN_A, &pedida).await;
    assert_eq!(queda, debe(&carmen, 2250, pedida.hora, 12));
}

/// Lo que se cruza con fiar.
#[derive(Clone, Debug)]
enum Hace {
    Fia(DeVenta),
    Paga(DeVenta),
    Corrige(Escrito),
}

#[derive(Debug, PartialEq)]
enum Contesta {
    Venta(Vendido, Option<Cliente>),
    Cliente(ClienteGuardado),
}

async fn hacer(base: datos::Base, (quien, que): (Quien, Hace)) -> Contesta {
    match que {
        Hace::Fia(pedida) => {
            let (vendido, cliente) = fiar(&base, quien, &pedida).await;
            Contesta::Venta(vendido, cliente)
        }
        Hace::Paga(pedida) => Contesta::Venta(vender(&base, quien, &pedida).await, None),
        Hace::Corrige(escrito) => {
            Contesta::Cliente(corregir_cliente(&base, quien, escrito, 1).await)
        }
    }
}

/// Fiar mientras el dueño corrige a esa persona, en los dos órdenes: ni se pierde la deuda ni el
/// nombre nuevo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_fiar_mientras_se_corrige_al_cliente(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let del_302 = Escrito {
        nombre: "Sra. Carmen del 302",
        celular: None,
        ..CARMEN
    };
    let pedida = venta(0x91, &[(PAN.id, 1, 30)], fiado(CARMEN));
    let hora = pedida.hora;
    for (bodega, quien) in [(A, QUIEN_A), (B, QUIEN_B)] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.sembrar_cliente(quien, CARMEN).await;
        let fia = (quien, Hace::Fia(pedida.clone()));
        let corrige = (quien, Hace::Corrige(del_302));
        let corregida = |version| sin_deuda(del_302, version, 2);
        if bodega == A {
            let respuestas = en_ese_orden(&prueba, bodega, [fia, corrige], hacer).await;
            let [Contesta::Venta(Vendido::Nueva(quedan), cliente), corregido] = &respuestas else {
                panic!("{respuestas:?}");
            };
            assert_eq!((quedan[0].stock, quedan[0].version), (45, 4));
            let queda = debe(&sin_deuda(CARMEN, 3, 1), 30, hora, 4);
            assert_eq!(*cliente, Some(queda));
            let queda = debe(&corregida(5), 30, hora, 5);
            let esperada = Contesta::Cliente(ClienteGuardado::Corregido(queda));
            assert_eq!(*corregido, esperada);
        } else {
            let respuestas = en_ese_orden(&prueba, bodega, [corrige, fia], hacer).await;
            let [corregido, Contesta::Venta(Vendido::Nueva(quedan), cliente)] = &respuestas else {
                panic!("{respuestas:?}");
            };
            let esperada = Contesta::Cliente(ClienteGuardado::Corregido(corregida(4)));
            assert_eq!(*corregido, esperada);
            assert_eq!((quedan[0].stock, quedan[0].version), (45, 5));
            assert_eq!(*cliente, Some(debe(&corregida(4), 30, hora, 5)));
        }
    }
    assert_eq!(
        prueba.clientes().await,
        [
            "a|c1|Sra. Carmen del 302|-|30|5|2",
            "b|c1|Sra. Carmen del 302|-|30|5|2"
        ]
    );
}

/// Un celular fía y otro cobra lo mismo a la vez, en los dos órdenes: el stock baja por las dos y la
/// deuda sube solo por la fiada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_fiar_mientras_se_vende(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let ([_, _, pan, _], [carmen, _, _]) = con_clientes(&prueba).await;
    let pago = |id| venta(id, &[(PAN.id, 5, 30)], YAPE);
    let fio = |id| venta(id, &[(PAN.id, 2, 30)], fiado(CARMEN));
    let (primera, segunda) = (fio(0x91), fio(0x94));
    let (hora, otra_hora) = (primera.hora, segunda.hora);
    let pedidos = [
        (QUIEN_A, Hace::Fia(primera)),
        (DESDE_OTRO, Hace::Paga(pago(0x92))),
    ];
    let nueva = |stock, version| Vendido::Nueva(vec![movido(&pan, stock, version)]);
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [
            Contesta::Venta(nueva(22, 12), Some(debe(&carmen, 60, hora, 12))),
            Contesta::Venta(nueva(17, 13), None)
        ]
    );
    let pedidos = [
        (DESDE_OTRO, Hace::Paga(pago(0x93))),
        (QUIEN_A, Hace::Fia(segunda)),
    ];
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [
            Contesta::Venta(nueva(12, 14), None),
            Contesta::Venta(nueva(10, 15), Some(debe(&carmen, 120, otra_hora, 15)))
        ]
    );
    assert_eq!(deudas(&prueba).await, ["120", "0", "0"]);
}

// --- CA-6: clientes que no son de aquí ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_a_un_cliente_ajeno_o_inexistente_no_se_le_fia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_B, LECHE, 24).await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba.sembrar_cliente(QUIEN_B, JULIO).await;
    let base = &prueba.base;
    let foto = prueba.foto().await;
    let inventado = Escrito { id: 0xC9, ..CARMEN };
    let (bueno, ajeno) = ((PAN.id, 1, 30), (LECHE.id, 1, 450));
    for (que, linea, cliente, esperada) in [
        ("ajeno", bueno, JULIO, Vendido::ClienteNoExiste),
        ("inexistente", bueno, inventado, Vendido::ClienteNoExiste),
        // El producto se mira antes.
        ("los dos ajenos", ajeno, JULIO, Vendido::NoExiste),
        ("producto ajeno", ajeno, CARMEN, Vendido::NoExiste),
    ] {
        let respuesta = vender(base, QUIEN_A, &venta(0x91, &[linea], fiado(cliente))).await;
        assert_eq!(respuesta, esperada, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    // El identificador sigue libre.
    let queda = fiada(base, QUIEN_A, &venta(0x91, &[bueno], fiado(CARMEN))).await;
    assert_eq!((queda.deuda, queda.version), (30, 4));
}

/// Lo corrigieron después de vender y antes de que llegara: entra, con el nombre de ahora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_si_lo_corrigieron_despues_de_vender_entra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let (_, [_, _, julio]) = con_clientes(&prueba).await;
    let pedida = venta(0x91, &[otro(850)], fiado(JULIO));
    prueba
        .sql(
            "UPDATE bodegas SET version = version + 1;
             UPDATE clientes SET nombre = 'Julio del mercado', celular = NULL, edicion = 2,
                                 version = 12 WHERE nombre = 'Don Julio'",
        )
        .await;
    let queda = Cliente {
        nombre: "Julio del mercado".to_owned(),
        celular: None,
        edicion: 2,
        ..debe(&julio, 850, pedida.hora, 13)
    };
    // `mb_migra` subió la versión de las dos bodegas; la de A queda en 13.
    assert_eq!(fiada(&prueba.base, QUIEN_A, &pedida).await, queda);
}

// --- CA-9: la cuenta ---

impl Prueba {
    /// 120 fiados a Carmen, puestos por `mb_migra`: 1 céntimo el primero, 120 el último. Del 41 al 50
    /// son del mismo instante, y del 91 al 99 los separa un microsegundo: en milisegundos son la
    /// misma hora. El identificador de cada fila no sigue el orden de las horas.
    async fn ciento_veinte(&self) {
        self.sql(&format!(
            "CREATE TEMP TABLE pasos AS
                 SELECT n, lpad(to_hex(4096 + n), 32, '0')::uuid AS venta,
                        timestamptz '2026-03-22 12:00:00-05'
                        + CASE WHEN n BETWEEN 41 AND 50 THEN interval '41 minutes'
                               WHEN n BETWEEN 91 AND 99
                               THEN interval '91 minutes' + n * interval '1 microsecond'
                               ELSE n * interval '1 minute' END AS hora
                   FROM generate_series(1, 120) AS n;
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, cliente_id,
                                 monto_exacto, redondeo, total, total_declarado, hora_celular,
                                 reloj_celular, hora, marcas, version)
             SELECT '{A}', venta, '{}', '{}', 'fiado', '{}', n, 0, n, n, hora, hora, hora, '{{}}',
                    100 + n
               FROM pasos;
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT '{A}', venta, 1, 'Otro monto', 'otro', n FROM pasos;
             INSERT INTO movimientos_cuenta (bodega_id, id, cliente_id, tipo, venta_id, cambio, hora,
                                             version, usuario_id)
             SELECT bodega_id, md5(id::text)::uuid, cliente_id, 'fiado', id, total, hora, version,
                    usuario_id
               FROM ventas WHERE cliente_id = '{}' AND version > 100 ORDER BY version;
             UPDATE bodegas SET version = 220 WHERE id = '{A}';
             DROP TABLE pasos",
            QUIEN_A.usuario,
            QUIEN_A.dispositivo,
            Uuid::from_u128(CARMEN.id),
            Uuid::from_u128(CARMEN.id),
        ))
        .await;
    }
}

/// Los identificadores de la cuenta de Carmen, de A, del más nuevo al más antiguo.
async fn en_orden(prueba: &Prueba) -> Vec<String> {
    prueba
        .textos(&format!(
            "SELECT id::text FROM movimientos_cuenta
              WHERE bodega_id = '{A}' AND cliente_id = '{}' ORDER BY hora DESC, id DESC",
            Uuid::from_u128(CARMEN.id)
        ))
        .await
}

fn ids(movimientos: &[DeCuenta]) -> Vec<String> {
    movimientos.iter().map(|m| m.id.to_string()).collect()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_ciento_veinte_llegan_en_tres_paginas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, [carmen, ..]) = con_clientes(&prueba).await;
    prueba.ciento_veinte().await;
    // Lo de otra persona, y lo de otra bodega con el mismo cliente, no se mezcla.
    prueba.sembrar_fiado(QUIEN_A, 0x91, LUCIA, 5000, HORA).await;
    prueba.sembrar_cliente(QUIEN_B, CARMEN).await;
    prueba
        .sembrar_fiado(QUIEN_B, 0x92, CARMEN, 5000, HORA)
        .await;
    let base = &prueba.base;
    assert_eq!(MOVIMIENTOS_POR_PAGINA, 50);
    let esperados = en_orden(&prueba).await;
    assert_eq!(esperados.len(), 120);

    let (mut van, mut cuantos, mut despues_de) = (Vec::new(), Vec::new(), None);
    loop {
        let cuenta = cuenta_de(base, A, CARMEN, despues_de).await.unwrap();
        // El cliente va en todas: 1 + 2 + … + 120 = 7260.
        assert_eq!(cuenta.cliente.deuda, 7260);
        assert_eq!(
            (cuenta.cliente.id, cuenta.cliente.version),
            (carmen.id, 220)
        );
        cuantos.push(cuenta.movimientos.len());
        despues_de = cuenta.movimientos.last().map(|m| m.id);
        van.extend(cuenta.movimientos);
        if !cuenta.hay_mas {
            break;
        }
        assert!(cuantos.len() < 5, "no termina");
    }
    assert_eq!(cuantos, [50, 50, 20]);
    assert_eq!(ids(&van), esperados);

    // Cada uno con lo suyo: el más nuevo es el 120, y el más antiguo, el 1.
    let vendida = |n: u128| Some(Uuid::from_u128(4096 + n));
    // 2026-03-22 12:00:00 en Lima.
    let mediodia = 1_774_198_800_000;
    for (movimiento, n) in [(van[0], 120), (van[119], 1)] {
        let esperado = DeCuenta {
            id: movimiento.id,
            tipo: TipoDeCuenta::Fiado,
            hora: mediodia + n * MINUTO,
            cambio: n,
            venta: vendida(u128::try_from(n).unwrap()),
        };
        assert_eq!(movimiento, esperado);
    }
}

/// Entre una página y otra entra una atrasada. Si va después de lo que ya se vio, sale en su lugar; si
/// va antes, no se cuela. De lo que ya estaba no falta ni se repite nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_una_atrasada_en_medio_no_corre_las_paginas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba.ciento_veinte().await;
    let base = &prueba.base;
    let mut esperados = en_orden(&prueba).await;
    let primera = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert!(primera.hay_mas);

    let mediodia = 1_774_198_800_000;
    // Entre la del minuto 110 y la del 111, que ya se vieron; y entre la del 10 y la del 11.
    let medio = MINUTO / 2;
    for (id, minuto) in [(0x91, 110), (0x92, 10)] {
        let hora = mediodia + minuto * MINUTO + medio;
        prueba
            .sembrar_fiado(DESDE_OTRO, id, CARMEN, 100, hora)
            .await;
    }
    let mut van = primera.movimientos;
    let mut cuantos = vec![van.len()];
    loop {
        let ultimo = van.last().map(|m| m.id);
        let cuenta = cuenta_de(base, A, CARMEN, ultimo).await.unwrap();
        assert_eq!(cuenta.cliente.deuda, 7460);
        cuantos.push(cuenta.movimientos.len());
        van.extend(cuenta.movimientos);
        if !cuenta.hay_mas {
            break;
        }
        assert!(cuantos.len() < 5, "no termina");
    }
    assert_eq!(cuantos, [50, 50, 21]);
    // Del 120 al 11 son 110: la atrasada va en el lugar 110, contando desde 0.
    let atrasada = van[110];
    assert_eq!(atrasada.venta, Some(Uuid::from_u128(0x92)));
    esperados.insert(110, atrasada.id.to_string());
    assert_eq!(ids(&van), esperados);
}

/// Los límites de la página, y desde dónde se puede seguir.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_solo_se_sigue_desde_un_movimiento_de_esa_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let (_, [carmen, ..]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    // Sin movimientos.
    let vacia = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!(vacia.cliente, carmen);
    assert_eq!((vacia.movimientos.len(), vacia.hay_mas), (0, false));

    prueba.sembrar_cliente(QUIEN_B, CARMEN).await;
    // 50 justos caben en una; con uno más hay otra.
    for n in 0..50 {
        prueba
            .sembrar_fiado(QUIEN_A, 0x100 + n, CARMEN, 100, HORA)
            .await;
    }
    let justa = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!((justa.movimientos.len(), justa.hay_mas), (50, false));
    let ultimo = justa.movimientos[49].id;
    let despues = cuenta_de(base, A, CARMEN, Some(ultimo)).await.unwrap();
    assert_eq!((despues.movimientos.len(), despues.hay_mas), (0, false));
    assert_eq!(despues.cliente, justa.cliente);
    // Más nuevo que los demás: el último de antes pasa a la segunda página.
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 100, HORA + 1)
        .await;
    let llena = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!((llena.movimientos.len(), llena.hay_mas), (50, true));
    let desde = llena.movimientos[49].id;
    let resto = cuenta_de(base, A, CARMEN, Some(desde)).await.unwrap();
    let resto = (ids(&resto.movimientos), resto.hay_mas);
    assert_eq!(resto, (vec![ultimo.to_string()], false));

    // Uno de otra persona, de otra bodega, una venta o cualquier cosa: como si no existiera.
    prueba.sembrar_fiado(QUIEN_A, 0x92, LUCIA, 100, HORA).await;
    prueba.sembrar_fiado(QUIEN_B, 0x93, CARMEN, 100, HORA).await;
    for (que, venta) in [("de Lucía", 0x92), ("de otra bodega", 0x93)] {
        let id = format!(
            "SELECT id::text FROM movimientos_cuenta WHERE venta_id = '{}'",
            Uuid::from_u128(venta)
        );
        let id = Uuid::parse_str(&prueba.texto(&id).await).unwrap();
        let cuenta = cuenta_de(base, A, CARMEN, Some(id)).await;
        assert_eq!(cuenta, None, "{que}");
    }
    for id in [0x91, CARMEN.id, 0xFFFF] {
        let cuenta = cuenta_de(base, A, CARMEN, Some(Uuid::from_u128(id))).await;
        assert_eq!(cuenta, None, "{id:x}");
    }
}

// --- CA-12: un fiado todavía no se anula ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_fiado_no_se_anula_y_nada_cambia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900480319", "vendedor")
        .await;
    let base = &prueba.base;
    // Se siembra: aquí se prueba anular y no fiar.
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 1700, HORA)
        .await;
    let foto = prueba.foto().await;
    // Quien la hizo, dos veces, y los demás: siempre lo mismo.
    for quien in [QUIEN_A, QUIEN_A, DESDE_OTRO, VENDEDOR] {
        assert_eq!(anular(base, quien, 0x91).await, Anulada::Fiada);
        assert_eq!(prueba.foto().await, foto);
    }
    // En otra bodega, o si no existe, no se dice que es un fiado.
    assert_eq!(anular(base, QUIEN_B, 0x91).await, Anulada::NoExiste);
    assert_eq!(anular(base, QUIEN_A, 0x99).await, Anulada::NoExiste);
    let hecha = ver(base, A, 0x91).await.unwrap();
    assert_eq!((hecha.anulada, hecha.pago), (None, fiado(CARMEN)));

    // Una pagada se sigue anulando igual, y no toca la cuenta.
    vendida(base, QUIEN_A, &co_01(0x92, efectivo(2000))).await;
    let clientes = prueba.clientes().await;
    let (hecha, _) = anulada(base, QUIEN_A, 0x92).await;
    assert!(hecha.anulada.is_some());
    assert_eq!(prueba.clientes().await, clientes);
    let mut stocks: Vec<i64> = bajar(base, A, 0).await.0.iter().map(|p| p.stock).collect();
    stocks.sort_unstable();
    assert_eq!(stocks, [24, 24, 24, 3000]);
}

/// El mismo fiado hecho con `vender`, que sí movió stock: tampoco vuelve nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_fiado_con_productos_no_devuelve_stock(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    fiada(base, QUIEN_A, &co_01(0x91, fiado(CARMEN))).await;
    let foto = prueba.foto().await;
    assert_eq!(anular(base, QUIEN_A, 0x91).await, Anulada::Fiada);
    assert_eq!(prueba.foto().await, foto);
}

// --- CA-10: lo que impide la base ---

/// Como `mb_tienda`: una copia de un fiado de 17.00, de su fila o de su cliente, con algo cambiado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_la_base_rechaza_un_fiado_mal_hecho(_: PgPoolOptions, conexion: PgConnectOptions) {
    const VENTAS: &[&str] = &[
        "bodega_id",
        "id",
        "usuario_id",
        "dispositivo",
        "medio",
        "cliente_id",
        "monto_exacto",
        "redondeo",
        "total",
        "total_declarado",
        "paga_con",
        "hora_celular",
        "reloj_celular",
        "hora",
        "marcas",
        "version",
    ];
    const CUENTAS: &[&str] = &[
        "bodega_id",
        "cliente_id",
        "tipo",
        "venta_id",
        "cambio",
        "hora",
        "version",
        "usuario_id",
    ];
    const CLIENTES: &[&str] = &["bodega_id", "id", "nombre", "celular", "version"];
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba.sembrar_cliente(QUIEN_B, JULIO).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 1700, HORA)
        .await;
    let foto = prueba.foto().await;
    let mut tienda = prueba.directa("mb_tienda").await;
    // Una venta más, fiada y todavía sin su fila: a esa se le anota lo que se prueba.
    let otra = "'00000000-0000-0000-0000-000000000092'";
    let julio = "'00000000-0000-0000-0000-0000000000c3'";
    let nadie = "'00000000-0000-0000-0000-0000000000c9'";
    let (id, de_otra) = (("id", "gen_random_uuid()"), ("venta_id", otra));
    let (no_cumple, no_hay, repite) = (Some("23514"), Some("23503"), Some("23505"));
    for (que, tabla, cambios, codigo) in [
        ("igual", "ventas", &[id][..], None),
        (
            "sin cliente",
            "ventas",
            &[id, ("cliente_id", "NULL")],
            no_cumple,
        ),
        (
            "con cliente y Yape",
            "ventas",
            &[id, ("medio", "'yape_plin'")],
            no_cumple,
        ),
        (
            "con cliente y tarjeta",
            "ventas",
            &[id, ("medio", "'tarjeta'")],
            no_cumple,
        ),
        (
            "con cliente y en efectivo",
            "ventas",
            &[id, ("medio", "'efectivo'"), ("paga_con", "2000")],
            no_cumple,
        ),
        (
            "con cuánto pagó",
            "ventas",
            &[id, ("paga_con", "2000")],
            no_cumple,
        ),
        (
            "redondeado",
            "ventas",
            &[id, ("monto_exacto", "1705"), ("redondeo", "5")],
            no_cumple,
        ),
        (
            "a uno de otra bodega",
            "ventas",
            &[id, ("cliente_id", julio)],
            no_hay,
        ),
        (
            "a uno que no existe",
            "ventas",
            &[id, ("cliente_id", nadie)],
            no_hay,
        ),
        ("su fila", "movimientos_cuenta", &[de_otra], None),
        ("la misma venta", "movimientos_cuenta", &[], repite),
        (
            "en cero",
            "movimientos_cuenta",
            &[de_otra, ("cambio", "0")],
            no_cumple,
        ),
        (
            "bajo cero",
            "movimientos_cuenta",
            &[de_otra, ("cambio", "-1")],
            no_cumple,
        ),
        (
            "sin venta",
            "movimientos_cuenta",
            &[("venta_id", "NULL")],
            no_cumple,
        ),
        (
            "un pago",
            "movimientos_cuenta",
            &[("tipo", "'pago'"), ("venta_id", "NULL"), ("cambio", "-500")],
            no_cumple,
        ),
        (
            "una anulación",
            "movimientos_cuenta",
            &[("tipo", "'anulacion'"), ("venta_id", "NULL")],
            no_cumple,
        ),
        (
            "de una venta que no existe",
            "movimientos_cuenta",
            &[("venta_id", nadie)],
            no_hay,
        ),
        ("cliente igual", "clientes", &[id], None),
        ("el mismo cliente", "clientes", &[], repite),
        ("sin celular", "clientes", &[id, ("celular", "NULL")], None),
        (
            "celular corto",
            "clientes",
            &[id, ("celular", "'98765432'")],
            no_cumple,
        ),
        (
            "celular vacío",
            "clientes",
            &[id, ("celular", "''")],
            no_cumple,
        ),
        (
            "celular sin 9",
            "clientes",
            &[id, ("celular", "'887654321'")],
            no_cumple,
        ),
        (
            "sin nombre",
            "clientes",
            &[id, ("nombre", "NULL")],
            Some("23502"),
        ),
    ] {
        let columnas = match tabla {
            "ventas" => VENTAS,
            "clientes" => CLIENTES,
            _ => CUENTAS,
        };
        let copiar = |tabla: &str, columnas: &[&str], cambios: &[(&str, &str)]| {
            let valores: Vec<&str> = columnas
                .iter()
                .map(|c| {
                    let cambio = cambios.iter().find(|(de, _)| de == c);
                    cambio.map_or(*c, |(_, valor)| *valor)
                })
                .collect();
            format!(
                "INSERT INTO {tabla} ({}) SELECT {} FROM {tabla} LIMIT 1",
                columnas.join(", "),
                valores.join(", ")
            )
        };
        let mut tx = tienda.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(A.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        if tabla == "movimientos_cuenta" {
            let otra = copiar("ventas", VENTAS, &[("id", otra)]);
            sqlx::query(AssertSqlSafe(otra))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        let orden = copiar(tabla, columnas, cambios);
        let resultado = sqlx::query(AssertSqlSafe(orden)).execute(&mut *tx).await;
        let rechazo = match &resultado {
            Ok(hecho) => {
                assert_eq!(hecho.rows_affected(), 1, "{que}");
                None
            }
            Err(sqlx::Error::Database(e)) => e.code(),
            otro => panic!("{que}: {otro:?}"),
        };
        assert_eq!(rechazo.as_deref(), codigo, "{que}: {resultado:?}");
        tx.rollback().await.unwrap();
    }
    // Ni el dueño de las tablas borra a alguien con ventas; a alguien sin ellas, sí.
    let borrar = |cliente: Escrito| {
        let orden = format!(
            "DELETE FROM clientes WHERE id = '{}'",
            Uuid::from_u128(cliente.id)
        );
        sqlx::query(AssertSqlSafe(orden)).execute(&prueba.admin)
    };
    let resultado = borrar(CARMEN).await;
    let codigo = resultado.err().and_then(|e| {
        let e = e.into_database_error()?;
        e.code().map(|c| c.into_owned())
    });
    assert_eq!(codigo.as_deref(), Some("23503"));
    assert_eq!(prueba.foto().await, foto);
    assert_eq!(borrar(JULIO).await.unwrap().rows_affected(), 1);
}

/// `mb_tienda` anota en la cuenta y la base mueve la deuda: la hora más alta queda, aunque llegue
/// antes, y la versión es la de la última escritura.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_la_deuda_la_mueve_su_libro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba.sembrar_cliente(QUIEN_A, LUCIA).await;
    let ultima = "SELECT string_agg(coalesce((extract(epoch FROM ultima_vez) * 1000)::bigint::text,
                                             '-'), ' ' ORDER BY id) FROM clientes";
    for (id, hora, deuda, la_ultima) in [
        (0x91, HORA, 1700, HORA),
        (0x92, HORA - DIA, 3400, HORA),
        (0x93, HORA + DIA, 5100, HORA + DIA),
    ] {
        prueba.sembrar_fiado(QUIEN_A, id, CARMEN, 1700, hora).await;
        assert_eq!(deudas(&prueba).await, [deuda.to_string(), "0".to_owned()]);
        assert_eq!(prueba.texto(ultima).await, format!("{la_ultima} -"));
    }
    assert_eq!(
        prueba.clientes().await,
        [
            "a|c1|Sra. Carmen|987654321|5100|5|1",
            "a|c2|Lucía del 302|-|0|2|1"
        ]
    );
}

/// Borrar una bodega se lleva a sus clientes y sus cuentas, y no toca las de otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_una_bodega_se_va_con_sus_clientes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_cliente(quien, CARMEN).await;
        prueba.sembrar_cliente(quien, LUCIA).await;
        for (id, cliente) in [(0x91, CARMEN), (0x92, CARMEN), (0x93, LUCIA)] {
            prueba.sembrar_fiado(quien, id, cliente, 1700, HORA).await;
        }
        prueba.sembrar_venta(quien, Some(0x94), &[otro(300)]).await;
        prueba.sembrar_anulacion(quien, 0x94).await;
    }
    let mut antes = prueba.foto().await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    let de_a = A.to_string();
    antes.retain(|fila| !fila.contains(&de_a));
    assert_eq!(prueba.foto().await, antes);
    let quedan = "SELECT concat_ws(' ', (SELECT count(*) FROM clientes),
                                        (SELECT count(*) FROM movimientos_cuenta),
                                        (SELECT count(*) FROM ventas))";
    assert_eq!(prueba.texto(quedan).await, "2 3 4");
}

// --- CA-11: siempre cuadra ---

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// Cada descuadre nuevo hace fallar la prueba al soltar `Prueba`, y dice de quién es sin nombrarlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cada_descuadre_de_una_deuda_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900480319", "vendedor")
        .await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba.sembrar_cliente(QUIEN_A, LUCIA).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 1700, HORA)
        .await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x92, CARMEN, 2250, HORA + DIA)
        .await;
    prueba
        .sembrar_venta(QUIEN_A, Some(0x93), &[otro(450)])
        .await;
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);

    prueba
        .sql(
            "CREATE SCHEMA copia;
             CREATE TABLE copia.clientes AS SELECT * FROM clientes;
             CREATE TABLE copia.cuentas AS SELECT * FROM movimientos_cuenta",
        )
        .await;
    let de_carmen =
        |cambio: &str| format!("UPDATE clientes SET {cambio} WHERE right(id::text, 2) = 'c1'");
    let la_fila = |cambio: &str| {
        format!("UPDATE movimientos_cuenta SET {cambio} WHERE right(venta_id::text, 2) = '91'")
    };
    let de_lucia = format!("cliente_id = '{}'", Uuid::from_u128(LUCIA.id));
    let de_otro = format!("usuario_id = '{}'", VENDEDOR.usuario);
    let la_93 = format!("venta_id = '{}'", Uuid::from_u128(0x93));
    for (caso, sembrar, dicen) in [
        (
            "la deuda no es la suma",
            de_carmen("deuda = 3951"),
            &["a|c1: debe 3951, "][..],
        ),
        (
            "la última vez es más nueva",
            de_carmen("ultima_vez = ultima_vez + interval '1 millisecond'"),
            &["a|c1: debe 3950, "],
        ),
        (
            "la última vez se borró",
            de_carmen("ultima_vez = NULL"),
            &["a|c1: debe 3950, última vez -;"],
        ),
        (
            "debe sin que se le haya fiado",
            "UPDATE clientes SET deuda = 1 WHERE right(id::text, 2) = 'c2'".to_owned(),
            &["a|c2: debe 1, última vez -; su cuenta suma 0, última vez -"],
        ),
        (
            "tiene última vez sin que se le haya fiado",
            "UPDATE clientes SET ultima_vez = now() WHERE right(id::text, 2) = 'c2'".to_owned(),
            &["a|c2: debe 0, "],
        ),
        (
            "un fiado sin su fila",
            "DELETE FROM movimientos_cuenta WHERE right(venta_id::text, 2) = '91'".to_owned(),
            &[
                "a|91: se fió y no está en ninguna cuenta",
                "a|c1: debe 3950, ",
            ],
        ),
        (
            "en la cuenta de otra",
            la_fila(&de_lucia),
            &["a|91: su fila en la cuenta dice otra cosa: cliente"],
        ),
        (
            "por otro monto",
            la_fila("cambio = 1690"),
            &["a|91: su fila en la cuenta dice otra cosa: cambio"],
        ),
        (
            "a otra hora",
            la_fila("hora = hora + interval '1 millisecond'"),
            &["a|91: su fila en la cuenta dice otra cosa: hora"],
        ),
        (
            "de otra escritura",
            la_fila("version = version + 1"),
            &["a|91: su fila en la cuenta dice otra cosa: versión"],
        ),
        (
            "de otra persona",
            la_fila(&de_otro),
            &["a|91: su fila en la cuenta dice otra cosa: persona"],
        ),
        (
            "de una venta que no se fió",
            la_fila(&la_93),
            &[
                "a|93: su fila en la cuenta dice otra cosa: tipo, cliente",
                "a|91: se fió y no está en ninguna cuenta",
            ],
        ),
        (
            "un fiado anulado",
            format!(
                "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo,
                                          hora_celular, version)
                 VALUES ('{A}', '{}', '{}', '{}', now(), 6)",
                Uuid::from_u128(0x91),
                QUIEN_A.usuario,
                QUIEN_A.dispositivo
            ),
            &["a|91: es un fiado y está anulado"],
        ),
    ] {
        prueba.sql(&sembrar).await;
        let otra = preparar(conexion.clone());
        let fallo = fallo_de(|| drop(otra)).unwrap_or_else(|| panic!("no falló: {caso}"));
        for dice in dicen {
            assert!(
                fallo.contains(&format!("las deudas no cuadran: {dice}")),
                "{caso}: {fallo}"
            );
        }
        for de_carmen in ["Carmen", "987654321"] {
            assert!(!fallo.contains(de_carmen), "{caso}: {fallo}");
        }
        prueba
            .sql(
                "DELETE FROM anulaciones;
                 ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda;
                 DELETE FROM movimientos_cuenta;
                 INSERT INTO movimientos_cuenta SELECT * FROM copia.cuentas;
                 ALTER TABLE movimientos_cuenta ENABLE TRIGGER mover_deuda;
                 UPDATE clientes c SET deuda = k.deuda, ultima_vez = k.ultima_vez
                   FROM copia.clientes k WHERE k.id = c.id",
            )
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{caso}");
    }
}

// --- CA-8: lo que baja después de fiar ---

/// Lo que responde fiar es lo mismo que baja otro celular, también para quien ya la tenía.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_otro_celular_baja_la_deuda_nueva(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, [_, _, julio]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    let queda = fiada(base, QUIEN_A, &cinco_leches(0x91, CARMEN)).await;
    // El otro celular ya tenía todo hasta la versión 11.
    assert_eq!(
        bajar_clientes(base, A, 11).await,
        (vec![queda.clone()], false)
    );
    let desde_julio = (vec![julio, queda], false);
    assert_eq!(bajar_clientes(base, A, 10).await, desde_julio);
}
