//! Spec 011: anular una venta fiada, y qué redondeo se quita al anular, contra PostgreSQL (CA-9 a CA-11
//! y CA-16). Los montos esperados están escritos a mano, y lo que se compara es lo que quedó guardado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{
    CARMEN, Escrito, JULIO, LUCIA, bajar_clientes, cuenta_de, debe, fiada, fiado, fiar,
};
use comun::hechas::{HORA, anulada, anular, anular_en, del_dia, intentar_anular, ver};
use comun::pagos::{DePago, anular_pago, pagado, pagar, pago, pago_anulado};
use comun::productos::{LECHE, PAN};
use comun::ventas::{
    DIA, DeVenta, GASEOSA, Linea, MINUTO, PAPA, YAPE, ahora, efectivo, monto, movido, otro,
    vendida, venta,
};
use comun::{
    A, DESDE_OTRO, OTRO_DISPOSITIVO, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar,
};
use datos::{
    Anulada, Base, Cliente, LineaVendida, Pagado, Pago, PagoAnulado, Producto, Quien, Vendido,
};
use dominio::Dinero;
use dominio::ventas::Medio::{self, Efectivo, YapePlin};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const VENDEDOR: Quien = Quien {
    usuario: Uuid::from_u128(0xA2),
    dispositivo: OTRO_DISPOSITIVO,
    ..QUIEN_A
};

/// 24 leches, 24 gaseosas, 24 panes y 3 kilos de papa, contados; Carmen, Lucía y Julio sin deuda, y un
/// vendedor. A queda en la versión 11.
async fn con_clientes(prueba: &Prueba) -> ([Producto; 4], [Cliente; 3]) {
    prueba.abrir().await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900480319", "vendedor")
        .await;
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

/// CO-01: S/ 17.00.
fn co_01(id: u128, pago: Pago) -> DeVenta<LineaVendida> {
    let lineas = [
        (LECHE.id, 1, 450).vendida(),
        (GASEOSA.id, 3, 300).vendida(),
        monto(PAPA.id, 200, 350, 571),
        (PAN.id, 5, 30).vendida(),
    ];
    venta(id, &lineas, pago)
}

/// Los cuatro productos con el stock de antes de CO-01, en el orden de sus líneas.
fn como_estaban([leche, gaseosa, pan, papa]: &[Producto; 4], version: i64) -> Vec<Producto> {
    vec![
        movido(leche, 24, version),
        movido(gaseosa, 24, version),
        movido(papa, 3000, version),
        movido(pan, 24, version),
    ]
}

/// `deuda` de cada cliente de A, en el orden de sus identificadores.
async fn deudas(prueba: &Prueba) -> Vec<String> {
    prueba
        .textos(
            "SELECT deuda::text FROM clientes WHERE right(bodega_id::text, 1) = 'a' ORDER BY id",
        )
        .await
}

/// La persona como está ahora.
async fn como_esta(prueba: &Prueba, quien: Escrito) -> Cliente {
    let cuenta = cuenta_de(&prueba.base, A, quien, None).await;
    cuenta.unwrap().cliente
}

// --- CA-9: CO-07 ---

/// Lucía se lleva 17.00, paga 10.00 y se anula la venta: 10.00 a favor, que su próximo fiado gasta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_co_07_lo_pagado_queda_a_favor(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (productos, [_, lucia, _]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    let bitacora = prueba.bitacora().await;
    let pedida = co_01(0x91, fiado(LUCIA));
    let queda = fiada(base, QUIEN_A, &pedida).await;
    assert_eq!(queda.deuda, 1700);
    let diez = pago(0x71, LUCIA, 1000, Efectivo);
    let (de_diez, queda) = pagado(base, QUIEN_A, diez).await;
    assert_eq!(queda, debe(&lucia, 700, de_diez.hora, 13));

    // Lo anula un vendedor, desde otro celular, igual que cualquier venta (CA-16).
    let (hecha, quedan) = anulada(base, VENDEDOR, 0x91).await;
    assert_eq!(quedan, como_estaban(&productos, 14));
    assert_eq!(
        (hecha.pago, hecha.cuenta.total),
        (fiado(LUCIA), Dinero::centimos(1700))
    );
    // Anular no es una visita: la última vez sigue siendo la del pago.
    let queda = debe(&lucia, -1000, de_diez.hora, 14);
    assert_eq!(como_esta(&prueba, LUCIA).await, queda);
    assert_eq!(bajar_clientes(base, A, 13).await, (vec![queda], false));
    assert_eq!(
        prueba.libro_de_cuentas().await,
        [
            "a|c2|fiado|91|-|1700|12|a1|-",
            "a|c2|pago|71|efectivo|-1000|13|a1|d",
            "a|c2|anulacion|91|-|-1700|14|a2|e"
        ]
    );
    // En la cuenta sigue el fiado, con cuándo se anuló la venta.
    let cuenta = cuenta_de(base, A, LUCIA, None).await.unwrap();
    let van: Vec<_> = cuenta
        .movimientos
        .iter()
        .map(|m| (m.cambio, m.venta, m.anulado))
        .collect();
    assert!(hecha.anulada.is_some());
    assert_eq!(
        van,
        [
            (-1000, None, None),
            (1700, Some(Uuid::from_u128(0x91)), hecha.anulada)
        ]
    );
    assert_eq!(prueba.bitacora().await, bitacora);

    let otra = venta(0x92, &[otro(1200)], fiado(LUCIA));
    let queda = fiada(base, QUIEN_A, &otra).await;
    assert_eq!(queda, debe(&lucia, 200, de_diez.hora, 15));
    assert_eq!(deudas(&prueba).await, ["0", "200", "0"]);
}

// --- CA-10: qué redondeo se quita ---

/// Lo que pasó, en orden. Lo que se anula se nombra por su lugar, desde 0.
#[derive(Clone, Copy, Debug)]
enum Paso {
    Fia(i64),
    /// Se vendió hace dos días y llega ahora.
    FiaAtrasada(i64),
    Paga(i64, Medio),
    Anula(usize),
}

/// Da los pasos con una persona nueva y devuelve lo que debe después de cada uno.
async fn dar(prueba: &Prueba, caso: u128, pasos: &[Paso]) -> Vec<i64> {
    let quien_debe = Escrito {
        id: 0xD00 + caso,
        ..CARMEN
    };
    let cliente = prueba.sembrar_cliente(QUIEN_A, quien_debe).await;
    let base = &prueba.base;
    let mut deudas = Vec::new();
    for (lugar, paso) in (0..).zip(pasos) {
        let id = |lugar: u128| caso * 0x100 + lugar;
        let deuda = match *paso {
            Paso::Fia(importe) => {
                prueba
                    .sembrar_fiado(QUIEN_A, id(lugar), quien_debe, importe, HORA)
                    .await;
                como_esta(prueba, quien_debe).await.deuda
            }
            Paso::FiaAtrasada(importe) => {
                prueba
                    .sembrar_fiado(QUIEN_A, id(lugar), quien_debe, importe, HORA - 2 * DIA)
                    .await;
                como_esta(prueba, quien_debe).await.deuda
            }
            Paso::Paga(monto, medio) => {
                let pedido = pago(id(lugar), quien_debe, monto, medio);
                pagado(base, QUIEN_A, pedido).await.1.deuda
            }
            Paso::Anula(cual) => {
                let que = id(u128::try_from(cual).unwrap());
                if matches!(pasos[cual], Paso::Paga(..)) {
                    pago_anulado(base, QUIEN_A, que).await.1.deuda
                } else {
                    anulada(base, QUIEN_A, que).await;
                    como_esta(prueba, quien_debe).await.deuda
                }
            }
        };
        assert_eq!(como_esta(prueba, quien_debe).await.id, cliente.id);
        deudas.push(deuda);
    }
    deudas
}

/// La tabla de «Qué redondeo se quita», fila por fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_la_tabla_de_que_redondeo_se_quita(_: PgPoolOptions, conexion: PgConnectOptions) {
    use Paso::{Anula, Fia, Paga};
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let ochocincuenta = Paga(850, Efectivo);
    let mut caso = 0;
    for (pasos, deudas) in [
        (
            &[Fia(857), ochocincuenta, Anula(0)][..],
            &[857, 0, -850][..],
        ),
        (&[Fia(857), ochocincuenta, Anula(1)], &[857, 0, 857]),
        (
            &[Fia(500), Fia(357), ochocincuenta, Anula(0)],
            &[500, 857, 0, -493],
        ),
        (
            &[Fia(500), Fia(357), ochocincuenta, Anula(0), Anula(1)],
            &[500, 857, 0, -493, -850],
        ),
        // Los dos, en el otro orden: 850 - 500 = 350 a favor.
        (
            &[Fia(500), Fia(357), ochocincuenta, Anula(1), Anula(0)],
            &[500, 857, 0, -350, -850],
        ),
        (
            &[Fia(857), ochocincuenta, Fia(1000), Anula(0)],
            &[857, 0, 1000, 150],
        ),
        (
            &[
                Fia(857),
                Paga(857, YapePlin),
                Fia(503),
                Paga(500, Efectivo),
                Anula(0),
            ],
            &[857, 0, 503, 0, -857],
        ),
        (
            &[Fia(857), Paga(500, YapePlin), Paga(350, Efectivo), Anula(1)],
            &[857, 357, 0, 507],
        ),
        (
            &[Fia(1700), Paga(1000, Efectivo), Anula(0), Fia(1200)],
            &[1700, 700, -1000, 200],
        ),
    ] {
        caso += 1;
        assert_eq!(dar(&prueba, caso, pasos).await, deudas, "{pasos:?}");
    }
}

/// Lo que la regla dice y la tabla no muestra: los redondeos de otras veces no se tocan.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_solo_el_del_pago_que_lo_dejo_en_cero(_: PgPoolOptions, conexion: PgConnectOptions) {
    use Paso::{Anula, Fia, FiaAtrasada, Paga};
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let ochocincuenta = Paga(850, Efectivo);
    // Dos veces que pagó todo: se le perdonó 0.03 y 0.07.
    let dos_veces = [Fia(853), ochocincuenta, Fia(857), ochocincuenta];
    let con = |mas: &[Paso]| [&dos_veces[..], mas].concat();
    let mut caso = 0;
    for (pasos, deudas) in [
        // El primero: vuelve 0.03, y el 0.07 sigue perdonado.
        (con(&[Anula(0)]), &[853, 0, 857, 0, -850][..]),
        (con(&[Anula(2)]), &[853, 0, 857, 0, -850]),
        (con(&[Anula(0), Anula(2)]), &[853, 0, 857, 0, -850, -1700]),
        (con(&[Anula(2), Anula(0)]), &[853, 0, 857, 0, -850, -1700]),
        // Anular un pago quita el suyo, y nada más que el suyo.
        (con(&[Anula(1)]), &[853, 0, 857, 0, 853]),
        (con(&[Anula(3)]), &[853, 0, 857, 0, 857]),
        // Se quita el suyo aunque, sin el primer pago, ya no sea el que cerró: 853 + 857.
        (con(&[Anula(1), Anula(3)]), &[853, 0, 857, 0, 853, 1710]),
        // Todo lo que hubo, al revés: queda en cero.
        (
            con(&[Anula(3), Anula(2), Anula(1), Anula(0)]),
            &[853, 0, 857, 0, 857, 0, 853, 0],
        ),
        // Un fiado que se anula antes de pagar no quita nada: 357 - 350 = 7.
        (
            vec![Fia(500), Fia(357), Anula(0), Paga(350, Efectivo)],
            &[500, 857, 357, 0],
        ),
        // El pago que cerró ya estaba anulado: solo vuelve lo que se anula.
        (
            vec![Fia(500), Fia(357), ochocincuenta, Anula(2), Anula(0)],
            &[500, 857, 0, 857, 357],
        ),
        // Lo atrasado entra en su lugar de llegada: la hora no cambia qué pago cerró la cuenta.
        (
            vec![Fia(857), ochocincuenta, FiaAtrasada(1000), Anula(0)],
            &[857, 0, 1000, 150],
        ),
        (
            vec![Fia(857), FiaAtrasada(3), Paga(860, Efectivo), Anula(1)],
            &[857, 860, 0, -3],
        ),
    ] {
        caso += 1;
        assert_eq!(dar(&prueba, caso, &pasos).await, deudas, "{pasos:?}");
    }
}

/// Lo perdonado nunca pasa de lo fiado (RF-097): lo que sobra se quita desde el último redondeo, y puede
/// ser más de uno. A favor queda justo lo que pagó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_lo_perdonado_nunca_pasa_de_lo_fiado(_: PgPoolOptions, conexion: PgConnectOptions) {
    use Paso::{Anula, Fia, Paga};
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let mut caso = 0;
    for (pasos, deudas) in [
        // La fila de la tabla: vale solo el pago de 5.00, sin sus 0.03.
        (
            &[
                Fia(857),
                Paga(850, Efectivo),
                Fia(503),
                Paga(500, Efectivo),
                Anula(1),
                Anula(2),
                Anula(0),
            ][..],
            &[857, 0, 503, 0, 857, 354, -500][..],
        ),
        // Se quitan dos, 0.03 y 0.05: valen los pagos de 5.00 y 6.00.
        (
            &[
                Fia(1700),
                Paga(1700, YapePlin),
                Fia(503),
                Paga(500, Efectivo),
                Fia(605),
                Paga(600, Efectivo),
                Anula(1),
                Anula(2),
                Anula(4),
                Anula(0),
            ],
            &[1700, 0, 503, 0, 605, 0, 1700, 1197, 592, -1100],
        ),
    ] {
        caso += 1;
        assert_eq!(dar(&prueba, caso, pasos).await, deudas, "{pasos:?}");
        let quien_debe = Escrito {
            id: 0xD00 + caso,
            ..CARMEN
        };
        let cuenta = cuenta_de(&prueba.base, A, quien_debe, None).await.unwrap();
        let redondeos: Vec<i64> = cuenta.movimientos.iter().map(|m| m.redondeo).collect();
        assert_eq!(redondeos, vec![0; redondeos.len()], "{pasos:?}");
    }
}

/// Perdonar justo lo que queda fiado no es pasarse: con 0.03 fiados, los 0.03 del pago de 5.00 siguen y
/// queda a favor ese pago entero.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_lo_perdonado_puede_ser_igual_a_lo_fiado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    use Paso::{Anula, Fia, Paga};
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let pasos = [
        Fia(857),
        Paga(850, Efectivo),
        Fia(503),
        Paga(500, Efectivo),
        Fia(3),
        Anula(1),
        Anula(2),
        Anula(0),
    ];
    assert_eq!(
        dar(&prueba, 1, &pasos).await,
        [857, 0, 503, 0, 3, 860, 357, -500]
    );
    let quien_debe = Escrito {
        id: 0xD01,
        ..CARMEN
    };
    let cuenta = cuenta_de(&prueba.base, A, quien_debe, None).await.unwrap();
    let mut redondeos: Vec<i64> = cuenta.movimientos.iter().map(|m| m.redondeo).collect();
    redondeos.sort_unstable();
    assert_eq!(redondeos, [0, 0, 0, 0, 3]);
}

/// El redondeo que ya se quitó por ser del cierre no cuenta en lo perdonado: al irse los 0.09 del primer
/// pago quedan 0.03 perdonados y 0.05 fiados, y no se quita nada más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_lo_que_ya_se_quito_no_cuenta_como_perdonado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    use Paso::{Anula, Fia, Paga};
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let pasos = [
        Fia(859),
        Paga(850, Efectivo),
        Fia(857),
        Paga(857, YapePlin),
        Fia(503),
        Paga(500, Efectivo),
        Fia(5),
        Anula(3),
        Anula(4),
        Anula(2),
        Anula(0),
    ];
    assert_eq!(
        dar(&prueba, 1, &pasos).await,
        [859, 0, 857, 0, 503, 0, 5, 862, 359, -498, -1348]
    );
}

/// Con dos personas a la vez, el redondeo de una no se quita por lo que se anula de la otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_redondeo_de_otra_persona_no_se_toca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    for (id, cliente) in [(0x91, CARMEN), (0x92, LUCIA)] {
        prueba.sembrar_fiado(QUIEN_A, id, cliente, 857, HORA).await;
    }
    for (id, cliente) in [(0x71, LUCIA), (0x72, CARMEN)] {
        pagado(base, QUIEN_A, pago(id, cliente, 850, Efectivo)).await;
    }
    anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(deudas(&prueba).await, ["-850", "0", "0"]);
    let cuenta = cuenta_de(base, A, LUCIA, None).await.unwrap();
    assert_eq!(cuenta.movimientos[0].redondeo, 7);
    // Y el que se quitó deja de salir en el pago, que sigue valiendo.
    let cuenta = cuenta_de(base, A, CARMEN, None).await.unwrap();
    let el_pago = cuenta.movimientos[0];
    assert_eq!((el_pago.redondeo, el_pago.anulado), (0, None));
}

// --- CA-11: anular un fiado es anular una venta ---

/// Repetirla desde el mismo celular y la misma persona no cambia nada; los demás se enteran de que ya
/// estaba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_repetirla_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba.sembrar_cliente(QUIEN_B, CARMEN).await;
    let base = &prueba.base;
    fiada(base, QUIEN_A, &co_01(0x91, fiado(CARMEN))).await;
    let foto = prueba.foto().await;
    for (quien, id) in [(QUIEN_B, 0x91), (QUIEN_A, 0x99)] {
        assert_eq!(anular(base, quien, id).await, Anulada::NoExiste);
        assert_eq!(prueba.foto().await, foto);
    }
    let (hecha, productos) = anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(deudas(&prueba).await, ["0", "0", "0"]);
    let foto = prueba.foto().await;
    for hora in [HORA, HORA + 30_000] {
        let otra_vez = intentar_anular(base, QUIEN_A, 0x91, hora).await.unwrap();
        let repetida = Anulada::Repetida(hecha.clone(), productos.clone());
        assert_eq!(otra_vez, repetida);
        assert_eq!(prueba.foto().await, foto, "{hora}");
    }
    for quien in [DESDE_OTRO, VENDEDOR] {
        assert_eq!(anular(base, quien, 0x91).await, Anulada::PorOtro);
        assert_eq!(prueba.foto().await, foto, "{quien:?}");
    }
}

/// Diez desde cada celular: una la anula, los del mismo la repiten y los del otro lo saben.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_veinte_a_la_vez_anulan_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, [carmen, _, _]) = con_clientes(&prueba).await;
    let pedida = co_01(0x91, fiado(CARMEN));
    fiada(&prueba.base, QUIEN_A, &pedida).await;
    let pedidos: Vec<Quien> = [QUIEN_A, DESDE_OTRO].repeat(10);
    let hacer = |base: Base, quien| async move { anular(&base, quien, 0x91).await };
    let respuestas = a_la_vez(&prueba, A, pedidos, hacer).await;
    let de = |celular: usize| {
        let suyas = respuestas.iter().skip(celular).step_by(2);
        suyas.fold([0; 3], |mut van, respuesta| {
            match respuesta {
                Anulada::Nueva(..) => van[0] += 1,
                Anulada::Repetida(..) => van[1] += 1,
                Anulada::PorOtro => van[2] += 1,
                Anulada::NoExiste => panic!("{respuesta:?}"),
            }
            van
        })
    };
    let mut dieron = [de(0), de(1)];
    dieron.sort_unstable();
    assert_eq!(dieron, [[0, 0, 10], [1, 9, 0]], "{respuestas:?}");
    let queda = debe(&carmen, 0, pedida.hora, 13);
    assert_eq!(como_esta(&prueba, CARMEN).await, queda);
    assert_eq!(prueba.libro_de_cuentas().await.len(), 2);
    assert_eq!(prueba.anulaciones().await.len(), 1);
    assert_eq!(prueba.devueltas().await.len(), 4);
}

/// Cortada en cualquier parte no queda nada: ni la venta anulada con la deuda igual, ni al revés.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_falla_una_parte_no_queda_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (productos, _) = con_clientes(&prueba).await;
    let base = &prueba.base;
    fiada(base, QUIEN_A, &co_01(0x91, fiado(CARMEN))).await;
    // 1700 + 7 = 1707: paga 17.00 en efectivo y se le perdonan 0.07.
    prueba.sembrar_fiado(QUIEN_A, 0x92, CARMEN, 7, HORA).await;
    let todo = pago(0x71, CARMEN, 1700, Efectivo);
    let ahora = ahora();
    prueba.sembrar_pago(QUIEN_A, todo, 7, ahora).await;
    let foto = prueba.foto().await;
    for (que, tabla, regla) in [
        ("la anulación", "anulaciones", "false"),
        ("lo que vuelve al stock", "movimientos_stock", "cambio <> 5"),
        ("el stock", "productos", "stock <> 24"),
        (
            "lo que vuelve a la cuenta",
            "movimientos_cuenta",
            "cambio <> -1700 OR tipo = 'pago'",
        ),
        (
            "el redondeo",
            "movimientos_cuenta",
            "cambio <> 7 OR tipo = 'fiado'",
        ),
        ("la deuda", "clientes", "deuda >= 0"),
    ] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        let error = intentar_anular(base, QUIEN_A, 0x91, HORA)
            .await
            .expect_err("no avisó");
        assert_eq!(datos::motivo(&error), "PostgreSQL 23514 llena", "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    let mut escritura = base.escribir(A).await.unwrap();
    let respuesta = anular_en(&mut escritura, QUIEN_A, 0x91, HORA).await;
    assert!(matches!(respuesta, Ok(Anulada::Nueva(..))), "{respuesta:?}");
    // La deuda ya bajó en la misma transacción: de ahí la lee el servidor para responder.
    let dentro = escritura.cliente(Uuid::from_u128(CARMEN.id)).await;
    assert_eq!(dentro.unwrap().unwrap().deuda, -1693);
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    let (_, quedan) = anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(quedan, como_estaban(&productos, 15));
    // Pagó 17.00 y solo se llevó 0.07.
    assert_eq!(deudas(&prueba).await, ["-1693", "0", "0"]);
}

/// Una de hace dos días se resta de su día, y el de hoy no cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_se_resta_de_su_dia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    let reloj = ahora();
    let de_antes = |id| DeVenta {
        hora: reloj - 2 * DIA,
        reloj,
        ..co_01(id, fiado(CARMEN))
    };
    fiada(base, QUIEN_A, &de_antes(0x91)).await;
    fiada(base, QUIEN_A, &de_antes(0x92)).await;
    let de_hoy = DeVenta {
        hora: reloj,
        reloj,
        ..venta(0x93, &[otro(450)], fiado(LUCIA))
    };
    fiada(base, QUIEN_A, &de_hoy).await;
    let dias = "to_char(v.hora AT TIME ZONE 'America/Lima', 'YYYY-MM-DD')";
    let dias = prueba.de_las_ventas(A, dias).await;
    let suma = |dia: String| async move {
        let suma = del_dia(base, A, &dia).await.suma;
        let [vendido, anulado] = [suma.vendido, suma.anulado].map(Dinero::en_centimos);
        (suma.ventas, vendido, suma.anuladas, anulado)
    };
    assert_eq!(suma(dias[0].clone()).await, (2, 3400, 0, 0));
    anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(suma(dias[0].clone()).await, (1, 1700, 1, 1700));
    assert_eq!(suma(dias[2].clone()).await, (1, 450, 0, 0));
    assert_eq!(deudas(&prueba).await, ["1700", "450", "0"]);
}

/// El celular envía otra vez la venta ya anulada: sigue anulada, y ni la deuda ni el stock se mueven.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_enviada_otra_vez_sigue_anulada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, [carmen, _, _]) = con_clientes(&prueba).await;
    let base = &prueba.base;
    let pedida = co_01(0x91, fiado(CARMEN));
    fiada(base, QUIEN_A, &pedida).await;
    let (fila, _) = pagado(base, QUIEN_A, pago(0x71, CARMEN, 1000, Efectivo)).await;
    let (_, productos) = anulada(base, DESDE_OTRO, 0x91).await;
    let foto = prueba.foto().await;
    for reloj in [pedida.reloj, pedida.reloj + 30_000] {
        let otra_vez = DeVenta {
            reloj,
            ..pedida.clone()
        };
        let repetida = Vendido::Repetida {
            total: Dinero::centimos(1700),
            productos: productos.clone(),
        };
        let queda = debe(&carmen, -1000, fila.hora, 14);
        let respuesta = fiar(base, QUIEN_A, &otra_vez).await;
        assert_eq!(respuesta, (repetida, Some(queda)));
        assert_eq!(prueba.foto().await, foto);
    }
    // Con otro cliente no es la misma, y tampoco mueve nada.
    let de_otra = DeVenta {
        pago: fiado(LUCIA),
        ..pedida
    };
    let respuesta = fiar(base, QUIEN_A, &de_otra).await;
    assert_eq!(respuesta, (Vendido::YaGuardada, None));
    assert_eq!(prueba.foto().await, foto);
}

/// Una venta que no es fiada se anula igual que antes y no toca ninguna cuenta (CA-16).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_16_anular_una_pagada_no_toca_ninguna_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let (productos, _) = con_clientes(&prueba).await;
    let base = &prueba.base;
    prueba.sembrar_fiado(QUIEN_A, 0x90, CARMEN, 857, HORA).await;
    let (clientes, libro) = (prueba.clientes().await, prueba.libro_de_cuentas().await);
    for (n, pago) in (0..).zip([efectivo(2000), YAPE, Pago::Tarjeta]) {
        let id = 0x91 + n;
        vendida(base, QUIEN_A, &co_01(id, pago)).await;
        let (hecha, quedan) = anulada(base, QUIEN_A, id).await;
        let version = 14 + 2 * i64::try_from(n).unwrap();
        assert_eq!(quedan, como_estaban(&productos, version));
        assert_eq!(hecha.pago, pago);
    }
    assert_eq!(prueba.clientes().await, clientes);
    assert_eq!(prueba.libro_de_cuentas().await, libro);
}

// --- Varios a la vez sobre la misma cuenta ---

#[derive(Clone, Copy, Debug)]
enum Hace {
    AnulaVenta(u128),
    AnulaPago(u128),
    Paga(DePago),
    Fia(u128, i64),
}

#[derive(Debug, PartialEq)]
enum Contesta {
    VentaAnulada,
    /// La deuda que dijo cada una.
    PagoAnulado(i64),
    Pagado(i64),
    DebeMenos(i64),
    Fiado(i64),
}

async fn hacer(base: Base, (quien, que): (Quien, Hace)) -> Contesta {
    match que {
        Hace::AnulaVenta(id) => {
            anulada(&base, quien, id).await;
            Contesta::VentaAnulada
        }
        Hace::AnulaPago(id) => match anular_pago(&base, quien, id).await {
            PagoAnulado::Nuevo(_, cliente) => Contesta::PagoAnulado(cliente.deuda),
            otra => panic!("{otra:?}"),
        },
        Hace::Paga(pedido) => match pagar(&base, quien, pedido).await {
            Pagado::Nuevo(_, cliente) => Contesta::Pagado(cliente.deuda),
            Pagado::MayorQueLaDeuda(cliente) => Contesta::DebeMenos(cliente.deuda),
            otra => panic!("{otra:?}"),
        },
        Hace::Fia(id, importe) => {
            let pedida = venta(id, &[otro(importe)], fiado(CARMEN));
            Contesta::Fiado(fiada(&base, quien, &pedida).await.deuda)
        }
    }
}

/// Se anula a la vez un pago y la venta que pagó, en los dos órdenes: queda en cero, y el redondeo
/// se quita una sola vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_anular_a_la_vez_el_pago_y_su_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    for (n, el_pago_primero) in [(0, true), (0x10, false)] {
        let (venta, el_pago) = (0x91 + n, 0x71 + n);
        prueba
            .sembrar_fiado(QUIEN_A, venta, CARMEN, 857, HORA)
            .await;
        let todo = pago(el_pago, CARMEN, 850, Efectivo);
        prueba.sembrar_pago(QUIEN_A, todo, 7, HORA + MINUTO).await;
        let del_pago = (QUIEN_A, Hace::AnulaPago(el_pago));
        let de_la_venta = (VENDEDOR, Hace::AnulaVenta(venta));
        let (pedidos, esperadas) = if el_pago_primero {
            (
                [del_pago, de_la_venta],
                [Contesta::PagoAnulado(857), Contesta::VentaAnulada],
            )
        } else {
            (
                [de_la_venta, del_pago],
                [Contesta::VentaAnulada, Contesta::PagoAnulado(0)],
            )
        };
        assert_eq!(en_ese_orden(&prueba, A, pedidos, hacer).await, esperadas);
        assert_eq!(deudas(&prueba).await, ["0", "0", "0"]);
    }
    // Cada vez: el fiado, el pago, el redondeo y la vuelta de los tres.
    assert_eq!(prueba.libro_de_cuentas().await.len(), 12);
}

/// Se anula el fiado mientras lo pagan, en los dos órdenes: o el pago no entra, o queda a favor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_anular_un_fiado_mientras_lo_pagan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let paga = |id| (DESDE_OTRO, Hace::Paga(pago(id, CARMEN, 850, Efectivo)));
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let pedidos = [(QUIEN_A, Hace::AnulaVenta(0x91)), paga(0x71)];
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [Contesta::VentaAnulada, Contesta::DebeMenos(0)]
    );
    prueba.sembrar_fiado(QUIEN_A, 0x92, CARMEN, 857, HORA).await;
    let pedidos = [paga(0x72), (QUIEN_A, Hace::AnulaVenta(0x92))];
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [Contesta::Pagado(0), Contesta::VentaAnulada]
    );
    assert_eq!(deudas(&prueba).await, ["-850", "0", "0"]);
}

/// Se anula un fiado mientras le fían otra cosa, en los dos órdenes: queda lo nuevo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_anular_un_fiado_mientras_le_fian(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let anula = |id| (QUIEN_A, Hace::AnulaVenta(id));
    let fia = |id, importe| (DESDE_OTRO, Hace::Fia(id, importe));
    let respuestas = en_ese_orden(&prueba, A, [anula(0x91), fia(0x92, 300)], hacer).await;
    assert_eq!(respuestas, [Contesta::VentaAnulada, Contesta::Fiado(300)]);
    let respuestas = en_ese_orden(&prueba, A, [fia(0x93, 450), anula(0x92)], hacer).await;
    assert_eq!(respuestas, [Contesta::Fiado(750), Contesta::VentaAnulada]);
    assert_eq!(deudas(&prueba).await, ["450", "0", "0"]);
    let hecha = ver(&prueba.base, A, 0x93).await.unwrap();
    assert_eq!(hecha.anulada, None);
}
