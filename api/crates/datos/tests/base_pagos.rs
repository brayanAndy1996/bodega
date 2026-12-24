//! Spec 011: anotar y anular el pago de un fiado, y verlo en la cuenta, contra PostgreSQL (CA-2 a CA-8
//! y CA-12). Los montos esperados están escritos a mano, y lo que se compara es lo que quedó guardado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{
    CARMEN, Escrito, JULIO, LUCIA, bajar_clientes, cuenta_de, debe, fiada, fiado, fiar,
};
use comun::hechas::HORA;
use comun::pagos::{
    DePago, anular_pago, cuenta_entera, fila_de, intentar_anular_pago, intentar_pagar, pagado,
    pagar, pagar_en, pago, pago_anulado,
};
use comun::ventas::{DIA, MINUTO, ahora, otro, venta};
use comun::{
    A, DESDE_OTRO, OTRO_DISPOSITIVO, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar,
};
use datos::{Base, Cliente, DeCuenta, Pagado, PagoAnulado, Quien, TipoDeCuenta, Vendido};
use dominio::ventas::Medio::{Efectivo, Tarjeta, YapePlin};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const VENDEDOR: Quien = Quien {
    usuario: Uuid::from_u128(0xA2),
    dispositivo: OTRO_DISPOSITIVO,
    ..QUIEN_A
};

/// Carmen, Lucía y Julio sin deuda, y un vendedor: A queda en la versión 3.
async fn con_clientes(prueba: &Prueba) -> [Cliente; 3] {
    prueba.abrir().await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900480319", "vendedor")
        .await;
    [
        prueba.sembrar_cliente(QUIEN_A, CARMEN).await,
        prueba.sembrar_cliente(QUIEN_A, LUCIA).await,
        prueba.sembrar_cliente(QUIEN_A, JULIO).await,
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

/// La hora la pone el servidor: es de ahora.
fn es_de_ahora(hora: i64) {
    let pasaron = ahora() - hora;
    assert!((-1000..MINUTO).contains(&pasaron), "{pasaron} ms");
}

/// El identificador de la fila del libro de A que cumple la condición.
async fn fila_del_libro(prueba: &Prueba, condicion: &str) -> u128 {
    let consulta =
        format!("SELECT id::text FROM movimientos_cuenta WHERE bodega_id = '{A}' AND {condicion}");
    Uuid::parse_str(&prueba.texto(&consulta).await)
        .unwrap()
        .as_u128()
}

// --- CA-2 y CA-3: pagar ---

/// Debe 22.50, paga 10.00 y se lleva 17.00: 22.50, 12.50 y 29.50.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_06_carmen_paga_una_parte(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [carmen, _, _] = con_clientes(&prueba).await;
    let base = &prueba.base;
    let bitacora = prueba.bitacora().await;
    let primera = venta(0x91, &[otro(2250)], fiado(CARMEN));
    let queda = fiada(base, QUIEN_A, &primera).await;
    assert_eq!(queda, debe(&carmen, 2250, primera.hora, 4));

    let diez = pago(0x71, CARMEN, 1000, Efectivo);
    let (fila, queda) = pagado(base, QUIEN_A, diez).await;
    es_de_ahora(fila.hora);
    assert_eq!(fila, fila_de(diez, 0, fila.hora));
    // Pagar es la última vez, y sube la versión para que la deuda llegue a los demás celulares.
    assert_eq!(queda, debe(&carmen, 1250, fila.hora, 5));
    assert_eq!(bajar_clientes(base, A, 4).await, (vec![queda], false));

    // De hace 10 minutos: la última vez sigue siendo la del pago.
    let segunda = venta(0x92, &[otro(1700)], fiado(CARMEN));
    let queda = fiada(base, QUIEN_A, &segunda).await;
    assert_eq!(queda, debe(&carmen, 2950, fila.hora, 6));

    assert_eq!(
        prueba.libro_de_cuentas().await,
        [
            "a|c1|fiado|91|-|2250|4|a1|-",
            "a|c1|pago|71|efectivo|-1000|5|a1|d",
            "a|c1|fiado|92|-|1700|6|a1|-"
        ]
    );
    assert_eq!(deudas(&prueba).await, ["2950", "0", "0"]);
    // Quién, cuándo y desde dónde lo dice esa fila, no la bitácora.
    assert_eq!(prueba.bitacora().await, bitacora);
    let cuenta = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!(cuenta.movimientos[0], fila);
}

/// La tabla de «Pagar», fila por fila, cada una con su persona. En lo que no entra, nada cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_la_tabla_de_pagar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    for (n, (debia, monto, medio, da)) in (0..).zip([
        (2250, 1000, Efectivo, Some((0, 1250))),
        (857, 850, Efectivo, Some((7, 0))),
        (857, 850, YapePlin, Some((0, 7))),
        (857, 850, Tarjeta, Some((0, 7))),
        (857, 857, YapePlin, Some((0, 0))),
        (857, 857, Tarjeta, Some((0, 0))),
        (857, 840, Efectivo, Some((0, 17))),
        (850, 850, Efectivo, Some((0, 0))),
        (859, 850, Efectivo, Some((9, 0))),
        (860, 850, Efectivo, Some((0, 10))),
        (857, 860, Efectivo, None),
        (857, 858, YapePlin, None),
        (7, 10, Efectivo, None),
        (0, 10, Efectivo, None),
        (0, 1, YapePlin, None),
    ]) {
        let quien_debe = Escrito {
            id: 0xD00 + n,
            ..JULIO
        };
        let cliente = prueba.sembrar_cliente(QUIEN_A, quien_debe).await;
        if debia > 0 {
            prueba
                .sembrar_fiado(QUIEN_A, 0x900 + n, quien_debe, debia, HORA)
                .await;
        }
        let pedido = pago(0x700 + n, quien_debe, monto, medio);
        let foto = prueba.foto().await;
        let filas = prueba.libro_de_cuentas().await.len();
        match da {
            Some((redondeo, falta)) => {
                let (fila, queda) = pagado(base, QUIEN_A, pedido).await;
                assert_eq!(fila, fila_de(pedido, redondeo, fila.hora), "{pedido:?}");
                let version = cliente.version + 2;
                assert_eq!(queda, debe(&cliente, falta, fila.hora, version));
                let libro = prueba.libro_de_cuentas().await;
                let nuevas = if redondeo > 0 { 2 } else { 1 };
                assert_eq!(libro.len(), filas + nuevas, "{pedido:?}");
                let cambios: Vec<_> = libro[filas..]
                    .iter()
                    .map(|fila| fila.split('|').nth(5).unwrap().parse::<i64>().unwrap())
                    .collect();
                assert_eq!(cambios[0], -monto);
                assert_eq!(cambios.get(1).copied().unwrap_or(0), -redondeo);
                let cuenta = cuenta_de(base, A, quien_debe, None).await.unwrap();
                assert_eq!(cuenta.movimientos[0], fila);
            }
            None => {
                let respuesta = pagar(base, QUIEN_A, pedido).await;
                let Pagado::MayorQueLaDeuda(ahora_esta) = respuesta else {
                    panic!("{pedido:?}: {respuesta:?}");
                };
                assert_eq!(ahora_esta.id, cliente.id);
                assert_eq!(ahora_esta.deuda, debia, "{pedido:?}");
                assert_eq!(prueba.foto().await, foto, "{pedido:?}");
            }
        }
    }
}

/// CA-3: el redondeo es una fila aparte, de la misma escritura, persona y celular. Un vendedor cobra
/// igual que el dueño (CA-16).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_el_redondeo_es_una_fila_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    for (cliente, id) in [(CARMEN, 0x91), (LUCIA, 0x92)] {
        prueba.sembrar_fiado(QUIEN_A, id, cliente, 857, HORA).await;
    }
    let base = &prueba.base;
    pagado(base, VENDEDOR, pago(0x71, CARMEN, 850, Efectivo)).await;
    pagado(base, QUIEN_A, pago(0x72, LUCIA, 850, YapePlin)).await;
    assert_eq!(
        prueba.libro_de_cuentas().await[2..],
        [
            "a|c1|pago|71|efectivo|-850|6|a2|e",
            "a|c1|redondeo|71|-|-7|6|a2|e",
            "a|c2|pago|72|yape_plin|-850|7|a1|d"
        ]
    );
    assert_eq!(deudas(&prueba).await, ["0", "7", "0"]);
    assert_eq!(prueba.contadores(A).await, "7 0");
}

/// Quien tiene a favor no paga más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_con_saldo_a_favor_no_se_paga(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [_, lucia, _] = con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, LUCIA, 1700, HORA).await;
    let diez = pago(0x71, LUCIA, 1000, Efectivo);
    prueba.sembrar_pago(QUIEN_A, diez, 0, HORA + MINUTO).await;
    prueba.sembrar_vuelta(QUIEN_A, Some(0x91), &[], &[]).await;
    let foto = prueba.foto().await;
    for (monto, medio) in [(10, Efectivo), (1, YapePlin), (1000, Tarjeta)] {
        let respuesta = pagar(&prueba.base, QUIEN_A, pago(0x72, LUCIA, monto, medio)).await;
        let a_favor = debe(&lucia, -1000, HORA + MINUTO, 6);
        assert_eq!(respuesta, Pagado::MayorQueLaDeuda(a_favor));
        assert_eq!(prueba.foto().await, foto);
    }
}

// --- CA-4: el mismo pago otra vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_repetirlo_no_resta_otra_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [carmen, _, _] = con_clientes(&prueba).await;
    let base = &prueba.base;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let todo = pago(0x71, CARMEN, 850, Efectivo);
    let (fila, queda) = pagado(base, QUIEN_A, todo).await;
    let foto = prueba.foto().await;
    // Ya no debe nada: se mira que es el mismo antes que cuánto debe.
    for quien in [QUIEN_A, DESDE_OTRO, VENDEDOR] {
        let respuesta = pagar(base, quien, todo).await;
        assert_eq!(respuesta, Pagado::Repetido(fila, queda.clone()));
        assert_eq!(prueba.foto().await, foto, "{quien:?}");
    }
    // Después de otro fiado, trae la deuda de ahora.
    prueba
        .sembrar_fiado(DESDE_OTRO, 0x92, CARMEN, 1700, HORA)
        .await;
    let foto = prueba.foto().await;
    let queda = debe(&carmen, 1700, fila.hora, 6);
    let respuesta = pagar(base, QUIEN_A, todo).await;
    assert_eq!(respuesta, Pagado::Repetido(fila, queda));
    assert_eq!(prueba.foto().await, foto);
}

/// Un identificador que ya es de otra cosa: ninguna deuda cambia, y va el cliente del pedido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_mismo_identificador_con_otros_datos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [carmen, lucia, _] = con_clientes(&prueba).await;
    for (cliente, id, importe) in [(CARMEN, 0x91, 2250), (LUCIA, 0x92, 857)] {
        prueba
            .sembrar_fiado(QUIEN_A, id, cliente, importe, HORA)
            .await;
    }
    // Se siembran: aquí se prueba con qué se compara, y no cómo se guarda.
    let diez = pago(0x71, CARMEN, 1000, Efectivo);
    prueba.sembrar_pago(QUIEN_A, diez, 0, HORA + 1).await;
    let todo = pago(0x72, LUCIA, 850, Efectivo);
    prueba.sembrar_pago(QUIEN_A, todo, 7, HORA + 2).await;
    let anulado = pago(0x73, CARMEN, 100, Efectivo);
    prueba.sembrar_pago(QUIEN_A, anulado, 0, HORA + 3).await;
    prueba.sembrar_vuelta(QUIEN_A, None, &[0x73], &[]).await;
    let de_carmen = Pagado::YaGuardado(debe(&carmen, 1250, HORA + 3, 9));
    let de_lucia = Pagado::YaGuardado(debe(&lucia, 0, HORA + 2, 7));
    let [el_fiado, el_redondeo, la_anulacion] = [
        fila_del_libro(&prueba, "tipo = 'fiado' AND cambio = 2250").await,
        fila_del_libro(&prueba, "tipo = 'redondeo'").await,
        fila_del_libro(&prueba, "tipo = 'anulacion'").await,
    ];
    let base = &prueba.base;
    let foto = prueba.foto().await;
    for (que, pedido, esperada) in [
        ("otro monto", DePago { monto: 900, ..diez }, &de_carmen),
        (
            "más de lo que debe: se mira antes",
            DePago {
                monto: 5000,
                ..diez
            },
            &de_carmen,
        ),
        (
            "otro medio",
            DePago {
                medio: YapePlin,
                ..diez
            },
            &de_carmen,
        ),
        (
            "otro cliente",
            DePago {
                cliente: LUCIA,
                ..diez
            },
            &de_lucia,
        ),
        (
            "un fiado suyo",
            pago(el_fiado, CARMEN, 1000, Efectivo),
            &de_carmen,
        ),
        (
            "un fiado de otra persona",
            pago(el_fiado, LUCIA, 1000, Efectivo),
            &de_lucia,
        ),
        (
            "un redondeo",
            pago(el_redondeo, LUCIA, 7, YapePlin),
            &de_lucia,
        ),
        (
            "una anulación",
            pago(la_anulacion, CARMEN, 100, Efectivo),
            &de_carmen,
        ),
    ] {
        assert_eq!(pagar(base, QUIEN_A, pedido).await, *esperada, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    // El cliente se mira antes que el identificador.
    let de_nadie = Escrito { id: 0xC9, ..CARMEN };
    let pedido = DePago {
        cliente: de_nadie,
        ..diez
    };
    assert_eq!(pagar(base, QUIEN_A, pedido).await, Pagado::NoExiste);
    assert_eq!(prueba.foto().await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_veinte_a_la_vez_anotan_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [carmen, _, _] = con_clientes(&prueba).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 2250, HORA)
        .await;
    let diez = pago(0x71, CARMEN, 1000, Efectivo);
    let respuestas = a_la_vez(&prueba, A, vec![diez; 20], |base, pedido| async move {
        pagar(&base, QUIEN_A, pedido).await
    })
    .await;
    let cuenta = cuenta_de(&prueba.base, A, CARMEN, None).await.unwrap();
    let fila = cuenta.movimientos[0];
    assert_eq!(fila, fila_de(diez, 0, fila.hora));
    let queda = debe(&carmen, 1250, fila.hora, 5);
    let cuantas = |esperada: Pagado| respuestas.iter().filter(|r| **r == esperada).count();
    assert_eq!(
        (
            cuantas(Pagado::Nuevo(fila, queda.clone())),
            cuantas(Pagado::Repetido(fila, queda))
        ),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.libro_de_cuentas().await.len(), 2);
    assert_eq!(prueba.contadores(A).await, "5 0");
}

/// El mismo identificador a la vez para dos personas: vale el primero que llegó. Y en otra bodega no
/// estorba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_mismo_a_la_vez_para_dos_personas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [_, lucia, _] = con_clientes(&prueba).await;
    prueba.sembrar_cliente(QUIEN_B, CARMEN).await;
    for (quien, cliente, id) in [
        (QUIEN_A, CARMEN, 0x91),
        (QUIEN_A, LUCIA, 0x92),
        (QUIEN_B, CARMEN, 0x91),
    ] {
        prueba.sembrar_fiado(quien, id, cliente, 1700, HORA).await;
    }
    let de_carmen = pago(0x71, CARMEN, 1000, Efectivo);
    let de_lucia = DePago {
        cliente: LUCIA,
        ..de_carmen
    };
    let hacer = |base: Base, pedido| async move { pagar(&base, QUIEN_A, pedido).await };
    let [primero, segundo] = en_ese_orden(&prueba, A, [de_carmen, de_lucia], hacer).await;
    assert!(matches!(primero, Pagado::Nuevo(..)), "{primero:?}");
    assert_eq!(segundo, Pagado::YaGuardado(debe(&lucia, 1700, HORA, 5)));
    assert_eq!(deudas(&prueba).await, ["700", "1700", "0"]);
    let (_, queda) = pagado(&prueba.base, QUIEN_B, de_carmen).await;
    assert_eq!(queda.deuda, 700);
    assert_eq!(deudas(&prueba).await, ["700", "1700", "0"]);
}

/// Cortado en cualquier momento no deja nada, y repetido entra entero, con su redondeo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_si_falla_una_parte_no_queda_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [carmen, _, _] = con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let base = &prueba.base;
    let todo = pago(0x71, CARMEN, 850, Efectivo);
    let foto = prueba.foto().await;
    for (que, tabla, regla) in [
        ("el pago", "movimientos_cuenta", "tipo <> 'pago'"),
        ("el redondeo", "movimientos_cuenta", "tipo <> 'redondeo'"),
        ("la deuda sin redondeo", "clientes", "deuda <> 7"),
        ("la deuda", "clientes", "deuda <> 0 OR version < 5"),
    ] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        let error = intentar_pagar(base, QUIEN_A, todo)
            .await
            .expect_err("no avisó");
        // Y falló por eso, sin decir de quién era la cuenta (CA-17).
        assert_eq!(datos::motivo(&error), "PostgreSQL 23514 llena", "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    // Cortado antes de confirmar tampoco queda nada.
    let mut escritura = base.escribir(A).await.unwrap();
    let respuesta = pagar_en(&mut escritura, QUIEN_A, todo).await.unwrap();
    assert!(matches!(respuesta, Pagado::Nuevo(..)), "{respuesta:?}");
    let dentro = escritura.cliente(carmen.id).await.unwrap().unwrap();
    assert_eq!(dentro.deuda, 0);
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    let (fila, queda) = pagado(base, QUIEN_A, todo).await;
    assert_eq!((fila.redondeo, queda.deuda, queda.version), (7, 0, 5));
}

// --- CA-5: dos celulares cobran ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_dos_pagos_de_quince_contra_veinte(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [carmen, _, _] = con_clientes(&prueba).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 2000, HORA)
        .await;
    let pedidos = [(QUIEN_A, 0x71), (VENDEDOR, 0x72)];
    let hacer = |base: Base, (quien, id)| async move {
        pagar(&base, quien, pago(id, CARMEN, 1500, Efectivo)).await
    };
    let [primero, segundo] = en_ese_orden(&prueba, A, pedidos, hacer).await;
    let Pagado::Nuevo(fila, queda) = primero else {
        panic!("{primero:?}");
    };
    assert_eq!(queda, debe(&carmen, 500, fila.hora, 5));
    // El que llegó tarde se entera de cuánto debe ahora.
    assert_eq!(segundo, Pagado::MayorQueLaDeuda(queda));
    assert_eq!(deudas(&prueba).await, ["500", "0", "0"]);
    assert_eq!(prueba.libro_de_cuentas().await.len(), 2);
}

/// 20 de S/ 1.00 desde cada celular contra S/ 30.00: entran 30 y ninguno se pisa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cuarenta_de_un_sol_contra_treinta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 3000, HORA)
        .await;
    let hacer = |base: Base, (quien, desde): (Quien, u128)| async move {
        let mut dijeron = Vec::new();
        for id in desde..desde + 20 {
            dijeron.push(
                match pagar(&base, quien, pago(id, CARMEN, 100, Efectivo)).await {
                    Pagado::Nuevo(_, queda) => (true, queda.deuda),
                    Pagado::MayorQueLaDeuda(queda) => (false, queda.deuda),
                    otra => panic!("{otra:?}"),
                },
            );
        }
        dijeron
    };
    let pedidos = vec![(QUIEN_A, 0xA00), (DESDE_OTRO, 0xB00)];
    let mut dijeron = a_la_vez(&prueba, A, pedidos, hacer).await.concat();
    dijeron.sort_unstable();
    let mut esperadas = vec![(false, 0); 10];
    esperadas.extend((0..30).map(|n| (true, 100 * n)));
    assert_eq!(dijeron, esperadas);
    assert_eq!(deudas(&prueba).await, ["0", "0", "0"]);
    assert_eq!(prueba.libro_de_cuentas().await.len(), 31);
}

// --- CA-6: pagar mientras le fían ---

#[derive(Clone, Copy, Debug)]
enum Hace {
    Fia(u128, i64),
    Paga(DePago),
    AnulaPago(u128),
}

#[derive(Debug, PartialEq)]
enum Contesta {
    /// La deuda que dijo.
    Fiada(i64),
    /// El redondeo y la deuda que dijo.
    Pagada(i64, i64),
    DebeMenos(i64),
    Anulado(i64),
}

async fn hacer(base: Base, (quien, que): (Quien, Hace)) -> Contesta {
    match que {
        Hace::Fia(id, importe) => {
            let pedida = venta(id, &[otro(importe)], fiado(CARMEN));
            match fiar(&base, quien, &pedida).await {
                (Vendido::Nueva(_), Some(cliente)) => Contesta::Fiada(cliente.deuda),
                otra => panic!("{otra:?}"),
            }
        }
        Hace::Paga(pedido) => match pagar(&base, quien, pedido).await {
            Pagado::Nuevo(fila, cliente) => Contesta::Pagada(fila.redondeo, cliente.deuda),
            Pagado::MayorQueLaDeuda(cliente) => Contesta::DebeMenos(cliente.deuda),
            otra => panic!("{otra:?}"),
        },
        Hace::AnulaPago(id) => {
            let (_, cliente) = pago_anulado(&base, quien, id).await;
            Contesta::Anulado(cliente.deuda)
        }
    }
}

/// En los dos órdenes entran los dos y la deuda es la suma. Quien iba a pagar todo ya no lo paga si
/// antes entró otro fiado: entonces no se perdona nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_pagar_mientras_le_fian(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let paga = |id| Hace::Paga(pago(id, CARMEN, 850, Efectivo));
    let pedidos = [(QUIEN_A, Hace::Fia(0x92, 300)), (DESDE_OTRO, paga(0x71))];
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [Contesta::Fiada(1157), Contesta::Pagada(0, 307)]
    );
    // 307 + 550 = 857. Ahora el pago llega antes: era todo, y lo de después se debe entero.
    prueba.sembrar_fiado(QUIEN_A, 0x93, CARMEN, 550, HORA).await;
    let pedidos = [(DESDE_OTRO, paga(0x72)), (QUIEN_A, Hace::Fia(0x94, 300))];
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [Contesta::Pagada(7, 0), Contesta::Fiada(300)]
    );
    assert_eq!(deudas(&prueba).await, ["300", "0", "0"]);
}

/// Un fiado de hace dos días que llega tarde también cuenta: decide la deuda de ese momento, no la
/// hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_fiado_atrasado_tambien_cuenta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    prueba
        .sembrar_fiado(DESDE_OTRO, 0x92, CARMEN, 4, HORA - 2 * DIA)
        .await;
    let (fila, queda) = pagado(base, QUIEN_A, pago(0x71, CARMEN, 850, Efectivo)).await;
    assert_eq!((fila.redondeo, queda.deuda), (0, 11));
    let (fila, queda) = pagado(base, QUIEN_A, pago(0x72, CARMEN, 10, Efectivo)).await;
    assert_eq!((fila.redondeo, queda.deuda), (1, 0));
}

/// Pagar mientras el dueño anula otro pago, en los dos órdenes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_pagar_mientras_se_anula_otro_pago(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 2000, HORA)
        .await;
    let mal_anotado = pago(0x71, CARMEN, 1500, Efectivo);
    prueba.sembrar_pago(QUIEN_A, mal_anotado, 0, HORA + 1).await;
    let paga = |id| Hace::Paga(pago(id, CARMEN, 1000, Efectivo));
    let pedidos = [(DESDE_OTRO, paga(0x72)), (QUIEN_A, Hace::AnulaPago(0x71))];
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [Contesta::DebeMenos(500), Contesta::Anulado(2000)]
    );
    let otro_mal = pago(0x73, CARMEN, 1500, YapePlin);
    prueba.sembrar_pago(QUIEN_A, otro_mal, 0, HORA + 2).await;
    let pedidos = [(QUIEN_A, Hace::AnulaPago(0x73)), (DESDE_OTRO, paga(0x74))];
    assert_eq!(
        en_ese_orden(&prueba, A, pedidos, hacer).await,
        [Contesta::Anulado(2000), Contesta::Pagada(0, 1000)]
    );
}

// --- CA-7: lo que no es de aquí ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_ajeno_es_como_lo_que_no_existe(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba.sembrar_cliente(QUIEN_B, JULIO).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    prueba.sembrar_fiado(QUIEN_B, 0x92, JULIO, 2000, HORA).await;
    let de_a = pago(0x71, CARMEN, 850, Efectivo);
    prueba.sembrar_pago(QUIEN_A, de_a, 7, HORA + 1).await;
    let de_b = pago(0x72, JULIO, 500, Efectivo);
    prueba.sembrar_pago(QUIEN_B, de_b, 0, HORA + 1).await;
    let ya_anulado = pago(0x73, JULIO, 500, Efectivo);
    prueba.sembrar_pago(QUIEN_B, ya_anulado, 0, HORA + 2).await;
    prueba.sembrar_vuelta(QUIEN_B, None, &[0x73], &[]).await;
    let base = &prueba.base;
    let foto = prueba.foto().await;
    let de_nadie = Escrito { id: 0xC9, ..CARMEN };
    for pedido in [
        pago(0x79, JULIO, 100, Efectivo),
        pago(0x79, de_nadie, 100, Efectivo),
        // Ni con el pago que esa bodega sí tiene.
        de_b,
        // Un cliente no es su fiado.
        pago(0x79, Escrito { id: 0x91, ..CARMEN }, 100, Efectivo),
    ] {
        assert_eq!(pagar(base, QUIEN_A, pedido).await, Pagado::NoExiste);
        assert_eq!(prueba.foto().await, foto, "{pedido:?}");
    }
    let el_fiado = fila_del_libro(&prueba, "tipo = 'fiado'").await;
    let el_redondeo = fila_del_libro(&prueba, "tipo = 'redondeo'").await;
    for (que, id) in [
        ("de otra bodega", 0x72),
        ("de otra bodega, ya anulado", 0x73),
        ("inexistente", 0x79),
        ("un fiado", el_fiado),
        ("una venta", 0x91),
        ("un redondeo", el_redondeo),
        ("un cliente", CARMEN.id),
    ] {
        let respuesta = anular_pago(base, QUIEN_A, id).await;
        assert_eq!(respuesta, PagoAnulado::NoExiste, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
}

// --- CA-8: anular un pago ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_la_deuda_vuelve_con_su_redondeo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [carmen, _, _] = con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let todo = pago(0x71, CARMEN, 850, Efectivo);
    prueba.sembrar_pago(VENDEDOR, todo, 7, HORA + MINUTO).await;
    let base = &prueba.base;
    let bitacora = prueba.bitacora().await;
    let de_antes = cuenta_de(base, A, CARMEN, None).await.unwrap().movimientos;
    assert_eq!(de_antes[0], fila_de(todo, 7, HORA + MINUTO));

    let (fila, queda) = pago_anulado(base, DESDE_OTRO, 0x71).await;
    es_de_ahora(fila.anulado.unwrap());
    let esperada = DeCuenta {
        anulado: fila.anulado,
        ..fila_de(todo, 0, HORA + MINUTO)
    };
    assert_eq!(fila, esperada);
    // Corregir un error no es una visita: la última vez no sube a ahora.
    assert_eq!(queda, debe(&carmen, 857, HORA + MINUTO, 6));
    assert_eq!(
        prueba.libro_de_cuentas().await,
        [
            "a|c1|fiado|91|-|857|4|a1|-",
            "a|c1|pago|71|efectivo|-850|5|a2|e",
            "a|c1|redondeo|71|-|-7|5|a2|e",
            "a|c1|anulacion|71|-|850|6|a1|e",
            "a|c1|anulacion|r71|-|7|6|a1|e"
        ]
    );
    // Sigue en su lugar de la cuenta, y nada más cambió.
    let cuenta = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!(cuenta.movimientos, [fila, de_antes[1]]);
    assert_eq!(cuenta.cliente, queda);
    assert_eq!(prueba.bitacora().await, bitacora);
    assert_eq!(bajar_clientes(base, A, 5).await, (vec![queda], false));
}

/// Otra vez da lo mismo, desde cualquier celular, y no cambia nada. Y enviar otra vez el pago ya
/// anulado no lo revive.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_ca_04_repetir_despues_de_anulado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let base = &prueba.base;
    let todo = pago(0x71, CARMEN, 850, Efectivo);
    pagado(base, QUIEN_A, todo).await;
    let (fila, queda) = pago_anulado(base, QUIEN_A, 0x71).await;
    let foto = prueba.foto().await;
    for quien in [QUIEN_A, DESDE_OTRO, VENDEDOR] {
        let otra_vez = anular_pago(base, quien, 0x71).await;
        assert_eq!(otra_vez, PagoAnulado::Repetido(fila, queda.clone()));
        let pagado_otra_vez = pagar(base, quien, todo).await;
        assert_eq!(pagado_otra_vez, Pagado::Repetido(fila, queda.clone()));
        assert_eq!(prueba.foto().await, foto, "{quien:?}");
    }
    let con_otro_monto = DePago { monto: 800, ..todo };
    let respuesta = pagar(base, QUIEN_A, con_otro_monto).await;
    assert_eq!(respuesta, Pagado::YaGuardado(queda));
    // Anular lo que lo anula tampoco se puede.
    let la_anulacion = fila_del_libro(&prueba, "tipo = 'anulacion' AND cambio = 850").await;
    let respuesta = anular_pago(base, QUIEN_A, la_anulacion).await;
    assert_eq!(respuesta, PagoAnulado::NoExiste);
    assert_eq!(prueba.foto().await, foto);
    // Con otro identificador se paga de nuevo, con su redondeo.
    let (fila, queda) = pagado(base, QUIEN_A, pago(0x72, CARMEN, 850, Efectivo)).await;
    assert_eq!((fila.redondeo, queda.deuda), (7, 0));
}

/// Diez desde cada celular: una sola anula, y a todas les responde lo mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_veinte_a_la_vez_anulan_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let todo = pago(0x71, CARMEN, 850, Efectivo);
    prueba.sembrar_pago(QUIEN_A, todo, 7, HORA + 1).await;
    let pedidos: Vec<Quien> = [QUIEN_A, DESDE_OTRO].repeat(10);
    let respuestas = a_la_vez(&prueba, A, pedidos, |base, quien| async move {
        anular_pago(&base, quien, 0x71).await
    })
    .await;
    let cuenta = cuenta_de(&prueba.base, A, CARMEN, None).await.unwrap();
    let (fila, queda) = (cuenta.movimientos[0], cuenta.cliente);
    assert_eq!((fila.redondeo, queda.deuda, queda.version), (0, 857, 6));
    assert!(fila.anulado.is_some());
    let cuantas = |esperada: PagoAnulado| respuestas.iter().filter(|r| **r == esperada).count();
    assert_eq!(
        (
            cuantas(PagoAnulado::Nuevo(fila, queda.clone())),
            cuantas(PagoAnulado::Repetido(fila, queda))
        ),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.libro_de_cuentas().await.len(), 5);
    assert_eq!(prueba.contadores(A).await, "6 0");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_falla_una_parte_no_queda_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let todo = pago(0x71, CARMEN, 850, Efectivo);
    prueba.sembrar_pago(QUIEN_A, todo, 7, HORA + 1).await;
    let base = &prueba.base;
    let foto = prueba.foto().await;
    for (tabla, regla) in [
        ("movimientos_cuenta", "cambio <> 850"),
        ("movimientos_cuenta", "cambio <> 7"),
        ("clientes", "deuda <> 857"),
    ] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        let error = intentar_anular_pago(base, QUIEN_A, 0x71)
            .await
            .expect_err("no avisó");
        assert_eq!(datos::motivo(&error), "PostgreSQL 23514 llena", "{regla}");
        assert_eq!(prueba.foto().await, foto, "{regla}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    let mut escritura = base.escribir(A).await.unwrap();
    let respuesta = escritura.anular_pago(QUIEN_A, Uuid::from_u128(0x71)).await;
    assert!(
        matches!(respuesta, Ok(PagoAnulado::Nuevo(..))),
        "{respuesta:?}"
    );
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    let (_, queda) = pago_anulado(base, QUIEN_A, 0x71).await;
    assert_eq!(queda.deuda, 857);
}

// --- CA-12: la cuenta ---

/// 60 veces: se lleva 8.57 y paga 8.50 en efectivo, los primeros diez en el mismo instante. Se anulan
/// tres pagos y dos fiados. Los redondeos y las anulaciones no salen ni ocupan lugar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_fiados_y_pagos_llegan_en_tres_paginas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [carmen, _, _] = con_clientes(&prueba).await;
    let base = &prueba.base;
    let hora_de = |n: u128| {
        let minutos = i64::try_from(n).unwrap();
        let fio = HORA + minutos * 10 * MINUTO;
        (fio, if n < 10 { fio } else { fio + MINUTO })
    };
    for n in 0..60 {
        let (fio, pago_a_las) = hora_de(n);
        prueba
            .sembrar_fiado(QUIEN_A, 0x900 + n, CARMEN, 857, fio)
            .await;
        let todo = pago(0x700 + n, CARMEN, 850, Efectivo);
        prueba.sembrar_pago(QUIEN_A, todo, 7, pago_a_las).await;
    }
    // De otra persona y de otra bodega, con el mismo identificador: no se mezclan.
    prueba.sembrar_fiado(QUIEN_A, 0x91, LUCIA, 5000, HORA).await;
    prueba.sembrar_cliente(QUIEN_B, CARMEN).await;
    prueba
        .sembrar_fiado(QUIEN_B, 0x900, CARMEN, 5000, HORA)
        .await;
    let (pagos, fiados) = ([0x705, 0x714, 0x73B], [0x906, 0x928]);
    for id in pagos {
        prueba.sembrar_vuelta(QUIEN_A, None, &[id], &[id]).await;
    }
    for id in fiados {
        let su_redondeo = id - 0x900 + 0x700;
        prueba
            .sembrar_vuelta(QUIEN_A, Some(id), &[], &[su_redondeo])
            .await;
    }
    // Tres pagos de 8.57 que vuelven, y dos fiados que dejan lo que ya pagó: 2571 - 1700.
    let deuda = 871;
    assert_eq!(deudas(&prueba).await, [871, 5000, 0].map(|d| d.to_string()));

    let mut esperadas = Vec::new();
    for n in 0..60 {
        let (fio, pago_a_las) = hora_de(n);
        let del_fiado = format!("venta_id = '{}'", Uuid::from_u128(0x900 + n));
        esperadas.push(DeCuenta {
            id: Uuid::from_u128(fila_del_libro(&prueba, &del_fiado).await),
            tipo: TipoDeCuenta::Fiado,
            hora: fio,
            cambio: 857,
            venta: Some(Uuid::from_u128(0x900 + n)),
            medio: None,
            redondeo: 0,
            // Cuándo, se compara aparte.
            anulado: fiados.contains(&(0x900 + n)).then_some(0),
        });
        let anulado = pagos.contains(&(0x700 + n));
        // Al que pagó el fiado anulado también se le quitó.
        let quitado = anulado || fiados.contains(&(0x900 + n));
        esperadas.push(DeCuenta {
            anulado: anulado.then_some(0),
            ..fila_de(
                pago(0x700 + n, CARMEN, 850, Efectivo),
                if quitado { 0 } else { 7 },
                pago_a_las,
            )
        });
    }
    esperadas.sort_by_key(|fila| std::cmp::Reverse((fila.hora, fila.id)));

    let (mut van, mut cuantos, mut despues_de) = (Vec::new(), Vec::new(), None);
    loop {
        let cuenta = cuenta_de(base, A, CARMEN, despues_de).await.unwrap();
        assert_eq!(cuenta.cliente, debe(&carmen, deuda, hora_de(59).1, 129));
        cuantos.push((cuenta.movimientos.len(), cuenta.hay_mas));
        despues_de = cuenta.movimientos.last().map(|fila| fila.id);
        van.extend(cuenta.movimientos);
        if !cuenta.hay_mas {
            break;
        }
        assert!(cuantos.len() < 5, "no termina");
    }
    assert_eq!(cuantos, [(50, true), (50, true), (20, false)]);
    for fila in &mut van {
        if let Some(cuando) = fila.anulado {
            es_de_ahora(cuando);
            fila.anulado = Some(0);
        }
    }
    assert_eq!(van, esperadas);
    let valen = van.iter().filter(|fila| fila.anulado.is_none());
    let suma: i64 = valen.map(|fila| fila.cambio - fila.redondeo).sum();
    assert_eq!(suma, deuda);
}

/// Los límites de la página con filas que no salen, y desde dónde se puede seguir.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_redondeo_o_una_anulacion_no_cuentan_ni_se_sigue_desde_ellos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_clientes(&prueba).await;
    let base = &prueba.base;
    // 25 fiados y 25 pagos con redondeo: 50 justos, aunque son 75 filas.
    for n in 0..25 {
        prueba
            .sembrar_fiado(QUIEN_A, 0x900 + n, CARMEN, 857, HORA)
            .await;
        let todo = pago(0x700 + n, CARMEN, 850, Efectivo);
        prueba.sembrar_pago(QUIEN_A, todo, 7, HORA + 1).await;
    }
    prueba
        .sembrar_vuelta(QUIEN_A, None, &[0x700], &[0x700])
        .await;
    let justa = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!((justa.movimientos.len(), justa.hay_mas), (50, false));
    let ultimo = justa.movimientos[49].id;
    let despues = cuenta_de(base, A, CARMEN, Some(ultimo)).await.unwrap();
    assert_eq!((despues.movimientos.len(), despues.hay_mas), (0, false));
    for (que, condicion) in [
        ("un redondeo", "tipo = 'redondeo' AND version = 7"),
        ("una anulación", "tipo = 'anulacion' AND cambio = 850"),
        (
            "la anulación de un redondeo",
            "tipo = 'anulacion' AND cambio = 7",
        ),
    ] {
        let id = Uuid::from_u128(fila_del_libro(&prueba, condicion).await);
        assert_eq!(cuenta_de(base, A, CARMEN, Some(id)).await, None, "{que}");
    }
    // Desde un pago, también anulado, sí.
    let desde = Some(Uuid::from_u128(0x700));
    assert!(cuenta_de(base, A, CARMEN, desde).await.is_some());
    // Con uno más hay otra página.
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 100, HORA + 2)
        .await;
    let llena = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!((llena.movimientos.len(), llena.hay_mas), (50, true));
    let mut lectura = base.leer(A).await.unwrap();
    let todas = cuenta_entera(&mut lectura, Uuid::from_u128(CARMEN.id));
    assert_eq!(todas.await.unwrap().len(), 51);
}
