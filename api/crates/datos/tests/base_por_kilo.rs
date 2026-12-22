//! Spec 008: vender por peso, por monto y «Otro monto», contra PostgreSQL (CA-2 a CA-10 y CA-13).
//! La papa cuesta S/ 3.50 el kilo y el queso, S/ 22.00. Importes, gramos y costos están escritos a
//! mano, y lo que se compara es lo que quedó guardado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar};
use comun::stock::{Cuenta, Llego, contado, corregir, recibir};
use comun::ventas::{
    DIA, DeVenta, GASEOSA, Linea, PAPA, QUESO, YAPE, efectivo, intentar_vender, monto, movido,
    otro, peso, vender, vendida, venta,
};
use comun::{A, B, DESDE_OTRO, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar};
use datos::{Guardado, LineaVendida, Motivo, Movido, Pago, Producto, Quien, Vendido};
use dominio::Dinero;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use uuid::Uuid;

/// Una línea por unidad junto a las de otros modos.
fn unidad(pedido: Pedido, cantidad: i64) -> LineaVendida {
    (pedido.id, cantidad, pedido.precio).vendida()
}

/// 3 kilos de papa y 3 de queso, contados: la bodega A queda en la versión 4.
async fn papa_y_queso(prueba: &Prueba) -> [Producto; 2] {
    prueba.abrir().await;
    [
        prueba.con_stock(QUIEN_A, PAPA, 3000).await,
        prueba.con_stock(QUIEN_A, QUESO, 3000).await,
    ]
}

/// El mismo producto, ahora de la otra forma y sin contar.
async fn cambiar_de_forma(prueba: &Prueba, quien: Quien, pedido: Pedido, edicion: i32) -> Producto {
    let editado = Pedido {
        edicion: Some(edicion),
        ..pedido
    };
    match guardar(&prueba.base, quien, editado).await {
        Guardado::Editado(producto) => producto,
        otro => panic!("no cambió de forma: {otro:?}"),
    }
}

const PAPA_POR_UNIDAD: Pedido = Pedido {
    por_kilo: false,
    ..PAPA
};

fn repetida(total: i64, productos: &[Producto]) -> Vendido {
    Vendido::Repetida {
        total: Dinero::centimos(total),
        productos: productos.to_vec(),
    }
}

/// Las marcas de cada venta de A, por versión.
async fn marcas(prueba: &Prueba) -> Vec<String> {
    let ordenadas = "ARRAY(SELECT unnest(marcas) ORDER BY 1)";
    prueba.de_las_ventas(A, ordenadas).await
}

/// El costo de cada línea, en el orden de [`Prueba::lineas`].
async fn costos(prueba: &Prueba) -> Vec<String> {
    let lineas = prueba.lineas().await;
    let costo = |fila: &String| fila.split('|').nth(10).unwrap().to_owned();
    lineas.iter().map(costo).collect()
}

// --- CA-2 y CA-3: los casos de oro ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_01_completo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let leche = prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let gaseosa = prueba.con_stock(QUIEN_A, GASEOSA, 10).await;
    let papa = prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    let antes = prueba.libro().await;
    let lineas = [
        unidad(LECHE, 1),
        unidad(GASEOSA, 3),
        monto(PAPA.id, 200, 350, 571),
        unidad(PAN, 5),
    ];
    let respuesta = vendida(&prueba.base, QUIEN_A, &venta(0x91, &lineas, efectivo(2000))).await;
    assert_eq!(
        respuesta,
        [
            movido(&leche, 23, 9),
            movido(&gaseosa, 7, 9),
            movido(&papa, 2429, 9),
            movido(&pan, 41, 9)
        ]
    );
    assert_eq!(
        prueba.ventas().await,
        ["a|91|a1|d|efectivo|1700|0|1700|1700|2000|-|9"]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|11|Leche Gloria 400 g|unidad|1|450|450|450|-|-1",
            "a|91|2|44|Gaseosa inventada 1 L|unidad|3|300|300|900|-|-3",
            "a|91|3|66|Papa amarilla|monto|571|350|350|200|-|-571",
            "a|91|4|22|Pan francés|unidad|5|30|30|150|-|-5"
        ]
    );
    assert_eq!(
        prueba.libro().await[antes.len()..],
        [
            "a|66|venta|-|kilo|-571|9|a1",
            "a|22|venta|-|unidad|-5|9|a1",
            "a|44|venta|-|unidad|-3|9|a1",
            "a|11|venta|-|unidad|-1|9|a1"
        ]
    );
    // Una sola escritura.
    assert_eq!(prueba.contadores(A).await, "9 3");
}

/// CO-02, CO-03 y CO-04, y las dos pesadas de 157 g: cada línea se redondea sola y el efectivo,
/// una vez. S/ 5.00 de queso se cobran enteros, aunque por su peso serían S/ 4.99.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_co_02_co_03_y_co_04(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [papa, queso] = papa_y_queso(&prueba).await;
    let de_papa = |gramos, importe| peso(PAPA.id, gramos, 350, importe);
    for (id, lineas, pago, queda) in [
        (
            0x91,
            vec![de_papa(677, 237)],
            efectivo(500),
            movido(&papa, 2323, 5),
        ),
        (0x92, vec![de_papa(677, 237)], YAPE, movido(&papa, 1646, 6)),
        // Dos líneas del mismo producto: en la respuesta va una vez.
        (
            0x93,
            vec![de_papa(150, 53), de_papa(150, 53)],
            efectivo(100),
            movido(&papa, 1346, 7),
        ),
        (
            0x94,
            vec![de_papa(157, 55), de_papa(157, 55)],
            efectivo(200),
            movido(&papa, 1032, 8),
        ),
        (
            0x95,
            vec![monto(QUESO.id, 500, 2200, 227)],
            efectivo(500),
            movido(&queso, 2773, 9),
        ),
    ] {
        let respuesta = vendida(&prueba.base, QUIEN_A, &venta(id, &lineas, pago)).await;
        assert_eq!(respuesta, [queda], "{id:x}");
    }
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|efectivo|237|7|230|230|500|-|5",
            "a|92|a1|d|yape_plin|237|0|237|237|-|-|6",
            "a|93|a1|d|efectivo|106|6|100|100|100|-|7",
            "a|94|a1|d|efectivo|110|0|110|110|200|-|8",
            "a|95|a1|d|efectivo|500|0|500|500|500|-|9"
        ]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|66|Papa amarilla|peso|677|350|350|237|-|-677",
            "a|92|1|66|Papa amarilla|peso|677|350|350|237|-|-677",
            "a|93|1|66|Papa amarilla|peso|150|350|350|53|-|-150",
            "a|93|2|66|Papa amarilla|peso|150|350|350|53|-|-150",
            "a|94|1|66|Papa amarilla|peso|157|350|350|55|-|-157",
            "a|94|2|66|Papa amarilla|peso|157|350|350|55|-|-157",
            "a|95|1|77|Queso inventado|monto|227|2200|2200|500|-|-227"
        ]
    );
}

/// CO-08 por kilo: el stock pasa de cero, y luego llega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_08_por_kilo_se_vende_sin_stock_y_luego_llega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let papa = prueba.con_stock(QUIEN_A, PAPA, 0).await;
    let queso = creado(base, QUIEN_A, QUESO).await;
    let lineas = [
        peso(PAPA.id, 1250, 350, 438),
        monto(QUESO.id, 500, 2200, 227),
    ];
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let quedan = [movido(&papa, -1250, 4), movido(&queso, -227, 4)];
    assert_eq!(respuesta, quedan);
    assert_eq!((respuesta[0].contado, respuesta[1].contado), (true, false));
    assert_eq!(marcas(&prueba).await, ["{}"]);
    // La papa estaba contada y suma; el queso no, y lo que llega es todo lo que hay.
    let llega = |id, producto| Llego {
        id,
        producto,
        por_kilo: true,
        cantidad: 20_000,
        precio: None,
        compra: None,
    };
    assert_eq!(
        recibir(base, QUIEN_A, llega(0x71, PAPA.id)).await,
        Movido::Nuevo(movido(&papa, 18_750, 5))
    );
    assert_eq!(
        recibir(base, QUIEN_A, llega(0x72, QUESO.id)).await,
        Movido::Nuevo(contado(movido(&queso, 0, 6), 20_000))
    );
}

// --- CA-4: la misma venta otra vez ---

/// S/ 11.90 con los cuatro modos.
fn de_cuatro_modos() -> DeVenta<LineaVendida> {
    let lineas = [
        unidad(LECHE, 1),
        peso(PAPA.id, 677, 350, 237),
        otro(305),
        monto(PAPA.id, 200, 350, 571),
    ];
    venta(0x91, &lineas, efectivo(2000))
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_repetirla_no_mueve_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    papa_y_queso(&prueba).await;
    let base = &prueba.base;
    let leche = prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let primera = de_cuatro_modos();
    let quedaron = vendida(base, QUIEN_A, &primera).await;
    assert_eq!(quedaron[0], movido(&leche, 23, 7));
    assert_eq!((quedaron.len(), quedaron[1].stock), (2, 1752));
    let foto = prueba.foto().await;
    for (quien, reloj) in [
        (QUIEN_A, primera.reloj),
        (QUIEN_A, primera.reloj + 30_000),
        (DESDE_OTRO, primera.hora - DIA),
    ] {
        let otra_vez = DeVenta {
            reloj,
            ..primera.clone()
        };
        let respuesta = vender(base, quien, &otra_vez).await;
        assert_eq!(respuesta, repetida(1190, &quedaron), "{reloj}");
        assert_eq!(prueba.foto().await, foto, "{reloj}");
    }

    // Cada modo solo, también el que no tiene producto.
    for (id, linea, total) in [
        (0x92, peso(QUESO.id, 500, 2200, 1100), 1100),
        (0x93, monto(QUESO.id, 500, 2200, 227), 500),
        (0x94, otro(305), 305),
    ] {
        let sola = venta(id, &[linea], YAPE);
        let quedaron = vendida(base, QUIEN_A, &sola).await;
        let foto = prueba.foto().await;
        let respuesta = vender(base, QUIEN_A, &sola).await;
        assert_eq!(respuesta, repetida(total, &quedaron), "{id:x}");
        assert_eq!(prueba.foto().await, foto, "{id:x}");
    }

    // Con la papa ya por unidad, van los productos de ahora.
    let papa = cambiar_de_forma(&prueba, QUIEN_A, PAPA_POR_UNIDAD, 1).await;
    let foto = prueba.foto().await;
    let ahora = [quedaron[0].clone(), papa];
    let respuesta = vender(base, QUIEN_A, &primera).await;
    assert_eq!(respuesta, repetida(1190, &ahora));
    assert_eq!(prueba.foto().await, foto);
}

/// CO-09 con los cuatro modos: 20 veces a la vez guardan una.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_co_09_veinte_a_la_vez_guardan_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [papa, _] = papa_y_queso(&prueba).await;
    let leche = prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let pedidos = vec![de_cuatro_modos(); 20];
    let respuestas = a_la_vez(&prueba, A, pedidos, |base, pedida| async move {
        vender(&base, QUIEN_A, &pedida).await
    })
    .await;
    let quedan = [movido(&leche, 23, 7), movido(&papa, 1752, 7)];
    let cuantas = |esperada: &Vendido| respuestas.iter().filter(|r| *r == esperada).count();
    assert_eq!(
        (
            cuantas(&Vendido::Nueva(quedan.to_vec())),
            cuantas(&repetida(1190, &quedan))
        ),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.lineas().await.len(), 4);
    assert_eq!(prueba.libro().await.len(), 6);
    assert_eq!(prueba.contadores(A).await, "7 2");
}

/// Todas dicen el mismo total que la primera: lo que se reconoce es la línea.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_con_una_linea_distinta_queda_la_primera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    papa_y_queso(&prueba).await;
    let base = &prueba.base;
    let (papa, queso) = (
        peso(PAPA.id, 571, 350, 200),
        monto(QUESO.id, 500, 2200, 227),
    );
    let primera = venta(0x91, &[papa, otro(305), queso], YAPE);
    vendida(base, QUIEN_A, &primera).await;
    let foto = prueba.foto().await;
    let papa_por_monto = monto(PAPA.id, 200, 350, 571);
    for (que, lineas) in [
        (
            "«2 soles» por 571 g",
            vec![papa_por_monto, otro(305), queso],
        ),
        // Con el mismo importe: 570 × 350 = 199 500 y 571 × 351 = 200 421.
        (
            "gramos",
            vec![peso(PAPA.id, 570, 350, 200), otro(305), queso],
        ),
        (
            "precio del kilo",
            vec![peso(PAPA.id, 571, 351, 200), otro(305), queso],
        ),
        (
            "otro producto",
            vec![peso(QUESO.id, 571, 350, 200), otro(305), queso],
        ),
        (
            "una unidad",
            vec![(PAPA.id, 1, 200).vendida(), otro(305), queso],
        ),
        (
            "«Otro monto» por la papa",
            vec![otro(200), otro(305), queso],
        ),
        ("otro monto", vec![papa, otro(306), queso]),
        (
            "papa por «Otro monto»",
            vec![papa, monto(PAPA.id, 305, 350, 871), queso],
        ),
        (
            "monto",
            vec![papa, otro(305), monto(QUESO.id, 501, 2200, 228)],
        ),
        ("orden", vec![otro(305), papa, queso]),
        ("sin «Otro monto»", vec![papa, queso]),
        ("sin la última", vec![papa, otro(305)]),
        ("una pesada más", vec![papa, otro(305), queso, papa]),
        (
            "«Otro monto» dos veces",
            vec![papa, otro(305), otro(305), queso],
        ),
    ] {
        let otra = DeVenta {
            lineas,
            total: Some(1005),
            ..primera.clone()
        };
        let respuesta = vender(base, QUIEN_A, &otra).await;
        assert_eq!(respuesta, Vendido::YaGuardada, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }

    // Y al revés: primero «2 soles» y luego 571 g; primero «Otro monto» y luego con producto.
    for (id, una, otra) in [
        (0x92, papa_por_monto, papa),
        (0x93, otro(200), papa_por_monto),
        (0x94, otro(200), papa),
    ] {
        vendida(base, QUIEN_A, &venta(id, &[una], YAPE)).await;
        let foto = prueba.foto().await;
        let respuesta = vender(base, QUIEN_A, &venta(id, &[otra], YAPE)).await;
        assert_eq!(respuesta, Vendido::YaGuardada, "{id:x}");
        assert_eq!(prueba.foto().await, foto, "{id:x}");
    }
}

// --- CA-5: «Otro monto» ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_otro_monto_solo_no_toca_nada_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    prueba
        .sembrar_costo(QUIEN_A, PAPA.id, (250, 1000), true, 2)
        .await;
    let (libro, bitacora) = (prueba.libro().await, prueba.bitacora().await);
    for (quien, id, pago) in [
        (QUIEN_A, 0x91, efectivo(500)),
        (QUIEN_A, 0x92, Pago::Tarjeta),
        // Una bodega sin ningún producto también cobra.
        (QUIEN_B, 0x91, YAPE),
    ] {
        let respuesta = vendida(base, quien, &venta(id, &[otro(305)], pago)).await;
        assert_eq!(respuesta, [], "{id:x}");
    }
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|efectivo|305|5|300|300|500|-|3",
            "a|92|a1|d|tarjeta|305|0|305|305|-|-|4",
            "b|91|b1|d|yape_plin|305|0|305|305|-|-|1"
        ]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|-|Otro monto|otro|-|-|-|305|-|-",
            "a|92|1|-|Otro monto|otro|-|-|-|305|-|-",
            "b|91|1|-|Otro monto|otro|-|-|-|305|-|-"
        ]
    );
    assert_eq!(prueba.ganancias().await, ["-", "-", "-"]);
    assert_eq!(
        (prueba.libro().await, prueba.bitacora().await),
        (libro, bitacora)
    );
    // A los celulares no les llega ningún cambio de productos.
    assert_eq!(bajar(base, A, 2).await, (Vec::new(), false));
}

/// Entre otras líneas no les cambia el lugar, el costo ni el movimiento, ni marca la venta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_otro_monto_no_cambia_las_demas_lineas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [papa, _] = papa_y_queso(&prueba).await;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba
        .sembrar_costo(QUIEN_A, PAPA.id, (250, 1000), true, 1)
        .await;
    prueba
        .sembrar_costo(QUIEN_A, PAN.id, (20, 1), false, 1)
        .await;
    let lineas = [
        otro(150),
        peso(PAPA.id, 677, 350, 237),
        otro(150),
        unidad(PAN, 2),
        otro(1),
    ];
    let respuesta = vendida(&prueba.base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    assert_eq!(respuesta, [movido(&papa, 2323, 7), movido(&pan, 44, 7)]);
    assert_eq!(
        prueba.ventas().await,
        ["a|91|a1|d|yape_plin|598|0|598|598|-|-|7"]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|-|Otro monto|otro|-|-|-|150|-|-",
            "a|91|2|66|Papa amarilla|peso|677|350|350|237|169|-677",
            "a|91|3|-|Otro monto|otro|-|-|-|150|-|-",
            "a|91|4|22|Pan francés|unidad|2|30|30|60|40|-2",
            "a|91|5|-|Otro monto|otro|-|-|-|1|-|-"
        ]
    );
}

// --- CA-6: el costo ---

/// La tabla «Costo y ganancia», y CO-05 por kilo: una compra posterior no cambia lo vendido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_la_ganancia_de_cada_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let papa = Pedido {
        stock: Some(3000),
        costo: Some(250),
        ..PAPA
    };
    creado(base, QUIEN_A, papa).await;
    creado(base, QUIEN_A, QUESO).await;
    let llegan = |id, producto, cantidad, pagado| Llego {
        id,
        producto,
        por_kilo: true,
        cantidad,
        precio: None,
        compra: Some((Some(pagado), None)),
    };
    recibir(base, QUIEN_A, llegan(0x71, QUESO.id, 3000, 4500)).await;
    let de_papa = peso(PAPA.id, 677, 350, 237);
    for (id, lineas, pago) in [
        (0x91, vec![de_papa], efectivo(500)),
        (0x92, vec![de_papa], YAPE),
        (0x93, vec![monto(QUESO.id, 500, 2200, 227)], efectivo(500)),
        (0x94, vec![de_papa, otro(150)], efectivo(500)),
        (0x95, vec![otro(305)], efectivo(300)),
        // 571 g cuestan 142.75.
        (0x96, vec![monto(PAPA.id, 200, 350, 571)], YAPE),
    ] {
        vendida(base, QUIEN_A, &venta(id, &lineas, pago)).await;
    }
    let ganancias = ["61", "68", "159", "61", "-", "57"];
    assert_eq!(
        costos(&prueba).await,
        ["169", "169", "341", "169", "-", "-", "143"]
    );
    assert_eq!(prueba.ganancias().await, ganancias);

    // La papa sube a S/ 3.00 el kilo: lo vendido queda igual y lo que sigue cuesta más.
    recibir(base, QUIEN_A, llegan(0x72, PAPA.id, 10_000, 3000)).await;
    assert_eq!(prueba.ganancias().await, ganancias);
    vendida(base, QUIEN_A, &venta(0x97, &[de_papa], YAPE)).await;
    assert_eq!(costos(&prueba).await.pop().unwrap(), "203");
    assert_eq!(prueba.ganancias().await[..6], ganancias);
    assert_eq!(prueba.ganancias().await[6], "34");
}

/// Vale la última compra contada por kilo. Vacío no es 0.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_una_compra_por_unidad_no_da_costo_a_una_pesada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    // El primer lugar es de «Otro monto»: ningún costo puede correrse de línea.
    let mut lineas = vec![otro(50)];
    let mut esperados = vec!["-"];
    for (id, compras, (gramos, importe), esperado) in [
        (0x31, &[][..], (677, 237), "-"),
        (0x32, &[((250, 1000), true, 1)], (677, 237), "169"),
        (0x33, &[((10, 1), false, 9)], (677, 237), "-"),
        (
            0x34,
            &[((250, 1000), true, 1), ((900, 1), false, 2)],
            (677, 237),
            "169",
        ),
        // Vale la de mayor versión, no la última que se agregó.
        (
            0x35,
            &[((300, 1000), true, 3), ((250, 1000), true, 2)],
            (677, 237),
            "203",
        ),
        // Costó 4 500 por 3 kilos: 227 g son 340.5.
        (0x36, &[((4500, 3000), true, 1)], (227, 79), "341"),
        // Menos de medio céntimo, pero se sabe cuánto; y la mitad justa sube.
        (0x37, &[((100, 1000), true, 1)], (2, 1), "0"),
        (0x38, &[((1, 1000), true, 1)], (500, 175), "1"),
    ] {
        creado(base, QUIEN_A, Pedido { id, ..PAPA }).await;
        for &(compra, por_kilo, version) in compras {
            prueba
                .sembrar_costo(QUIEN_A, id, compra, por_kilo, version)
                .await;
        }
        lineas.push(peso(id, gramos, 350, importe));
        esperados.push(esperado);
    }
    // El costo de otra bodega para el mismo identificador no se mira.
    creado(base, QUIEN_B, Pedido { id: 0x31, ..PAPA }).await;
    prueba
        .sembrar_costo(QUIEN_B, 0x31, (77, 1000), true, 9)
        .await;
    vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    assert_eq!(costos(&prueba).await, esperados);
}

// --- CA-7: lo que no entra, y lo que entra justo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_un_producto_ajeno_no_se_guarda_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let papa = prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    prueba.con_stock(QUIEN_B, QUESO, 3000).await;
    let foto = prueba.foto().await;
    let bueno = peso(PAPA.id, 677, 350, 237);
    let ajeno = peso(QUESO.id, 500, 2200, 1100);
    let ajeno_por_monto = monto(QUESO.id, 500, 2200, 227);
    let inexistente = peso(0x99, 677, 350, 237);
    for lineas in [
        &[ajeno][..],
        &[ajeno_por_monto],
        &[inexistente],
        &[bueno, ajeno],
        &[otro(305), ajeno_por_monto],
        &[inexistente, otro(305), bueno],
    ] {
        let respuesta = vender(base, QUIEN_A, &venta(0x91, lineas, YAPE)).await;
        assert_eq!(respuesta, Vendido::NoExiste, "{lineas:?}");
        assert_eq!(prueba.foto().await, foto, "{lineas:?}");
    }
    // El identificador sigue libre.
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &[bueno], YAPE)).await;
    assert_eq!(respuesta, [movido(&papa, 2323, 3)]);
}

/// S/ 0.10 de azafrán son 1 g, y el tope de cada modo cabe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_mas_chico_y_lo_mas_grande_entran(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let por_kilo = |id, nombre, precio| Pedido {
        id,
        nombre,
        precio,
        ..PAPA
    };
    let azafran = creado(base, QUIEN_A, por_kilo(0x31, "Azafrán inventado", 900_000)).await;
    let sal = creado(base, QUIEN_A, por_kilo(0x32, "Sal inventada", 100)).await;
    let te = creado(base, QUIEN_A, por_kilo(0x33, "Té inventado", 10_000)).await;
    let azafran_por = |id, pago| venta(id, &[monto(0x31, 10, 900_000, 1)], pago);
    let respuesta = vendida(base, QUIEN_A, &azafran_por(0x91, efectivo(10))).await;
    assert_eq!(respuesta, [movido(&azafran, -1, 4)]);
    let topes = [
        peso(0x32, 999_999, 100, 100_000),
        monto(0x33, 9_999_990, 10_000, 999_999),
        otro(9_999_999),
        otro(1),
        monto(0x31, 1, 900_000, 1),
        peso(0x32, 5, 100, 1),
    ];
    let respuesta = vendida(base, QUIEN_A, &venta(0x92, &topes, YAPE)).await;
    assert_eq!(
        respuesta,
        [
            movido(&sal, -1_000_004, 5),
            movido(&te, -999_999, 5),
            movido(&azafran, -2, 5)
        ]
    );
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|efectivo|10|0|10|10|10|-|4",
            "a|92|a1|d|yape_plin|20099992|0|20099992|20099992|-|-|5"
        ]
    );
}

/// La parte que falla no deja a las demás: ni la venta, ni sus líneas, ni el stock.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_si_falla_una_parte_no_queda_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    papa_y_queso(&prueba).await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let pedida = de_cuatro_modos();
    let foto = prueba.foto().await;
    for (tabla, regla) in [
        ("ventas", "false"),
        ("venta_lineas", "modo <> 'otro'"),
        ("movimientos_stock", "cambio <> -571"),
    ] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        let respuesta = intentar_vender(&prueba.base, QUIEN_A, &pedida).await;
        assert!(respuesta.is_err(), "{tabla} no avisó: {respuesta:?}");
        assert_eq!(prueba.foto().await, foto, "{tabla}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    vendida(&prueba.base, QUIEN_A, &pedida).await;
}

// --- CA-8: la forma y el precio ---

/// Lo pesado de algo que ya va por unidad se cobra, guarda su costo por kilo y no mueve stock.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_pesada_de_algo_que_ya_va_por_unidad(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    papa_y_queso(&prueba).await;
    let base = &prueba.base;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba
        .sembrar_costo(QUIEN_A, PAPA.id, (250, 1000), true, 1)
        .await;
    prueba
        .sembrar_costo(QUIEN_A, PAPA.id, (90, 1), false, 2)
        .await;
    let papa = cambiar_de_forma(&prueba, QUIEN_A, PAPA_POR_UNIDAD, 1).await;
    assert_eq!((papa.stock, papa.contado, papa.version), (0, false, 7));
    let filas = prueba.libro().await.len();

    // A otro precio que el del catálogo, que ahora es de una unidad: no se comparan. 677 × 360 da
    // 243.72.
    let lineas = [
        peso(PAPA.id, 677, 360, 244),
        unidad(PAN, 5),
        monto(PAPA.id, 200, 350, 571),
        otro(305),
    ];
    let mezclada = venta(0x91, &lineas, YAPE);
    let respuesta = vendida(base, QUIEN_A, &mezclada).await;
    let quedan = [papa.clone(), movido(&pan, 41, 8)];
    assert_eq!(respuesta, quedan);
    let foto = prueba.foto().await;
    let respuesta = vender(base, QUIEN_A, &mezclada).await;
    assert_eq!(respuesta, repetida(899, &quedan));
    assert_eq!(prueba.foto().await, foto);
    // Sola, tampoco es motivo para rechazarla.
    let sola = venta(0x92, &[monto(PAPA.id, 200, 350, 571)], efectivo(200));
    assert_eq!(vendida(base, QUIEN_A, &sola).await, [papa]);

    assert_eq!(
        prueba.libro().await[filas..],
        ["a|22|venta|-|unidad|-5|8|a1"]
    );
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|yape_plin|899|0|899|899|-|forma_cambiada|8",
            "a|92|a1|d|efectivo|200|0|200|200|200|forma_cambiada|9"
        ]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|66|Papa amarilla|peso|677|360|-|244|169|-",
            "a|91|2|22|Pan francés|unidad|5|30|30|150|-|-5",
            "a|91|3|66|Papa amarilla|monto|571|350|-|200|143|-",
            "a|91|4|-|Otro monto|otro|-|-|-|305|-|-",
            "a|92|1|66|Papa amarilla|monto|571|350|-|200|143|-"
        ]
    );
}

/// Dos formas del mismo producto en una venta: mueve la que coincide, y cada una lleva el costo de
/// la suya.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_dos_formas_en_una_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [papa, _] = papa_y_queso(&prueba).await;
    let base = &prueba.base;
    prueba
        .sembrar_costo(QUIEN_A, PAPA.id, (250, 1000), true, 1)
        .await;
    prueba
        .sembrar_costo(QUIEN_A, PAPA.id, (90, 1), false, 2)
        .await;
    // La unidad va a S/ 1.20: con el kilo no se compara.
    let lineas = [
        (PAPA.id, 3, 120).vendida(),
        peso(PAPA.id, 677, 350, 237),
        monto(PAPA.id, 200, 350, 571),
    ];
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    assert_eq!(respuesta, [movido(&papa, 1752, 5)]);

    let por_unidad = Pedido {
        precio: 120,
        ..PAPA_POR_UNIDAD
    };
    let papa = cambiar_de_forma(&prueba, QUIEN_A, por_unidad, 1).await;
    let respuesta = vendida(base, QUIEN_A, &venta(0x92, &lineas, YAPE)).await;
    assert_eq!(respuesta, [movido(&papa, -3, 7)]);
    // Y en el otro orden.
    let al_reves = [lineas[2], lineas[1], lineas[0]];
    let respuesta = vendida(base, QUIEN_A, &venta(0x93, &al_reves, YAPE)).await;
    assert_eq!(respuesta, [movido(&papa, -6, 8)]);

    assert_eq!(marcas(&prueba).await, ["{forma_cambiada}"; 3]);
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|66|Papa amarilla|unidad|3|120|-|360|270|-",
            "a|91|2|66|Papa amarilla|peso|677|350|350|237|169|-677",
            "a|91|3|66|Papa amarilla|monto|571|350|350|200|143|-571",
            "a|92|1|66|Papa amarilla|unidad|3|120|120|360|270|-3",
            "a|92|2|66|Papa amarilla|peso|677|350|-|237|169|-",
            "a|92|3|66|Papa amarilla|monto|571|350|-|200|143|-",
            "a|93|1|66|Papa amarilla|monto|571|350|-|200|143|-",
            "a|93|2|66|Papa amarilla|peso|677|350|-|237|169|-",
            "a|93|3|66|Papa amarilla|unidad|3|120|120|360|270|-3"
        ]
    );
}

/// Pasó a la otra forma y volvió mientras la venta venía en camino: mueve y no se marca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_volvio_a_su_forma_mueve_y_no_se_marca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    papa_y_queso(&prueba).await;
    let base = &prueba.base;
    let pesada = venta(0x91, &[peso(PAPA.id, 677, 350, 237)], YAPE);
    let panes = venta(0x92, &[(PAN.id, 5, 30)], YAPE);
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    cambiar_de_forma(&prueba, QUIEN_A, PAPA_POR_UNIDAD, 1).await;
    let papa = cambiar_de_forma(&prueba, QUIEN_A, PAPA, 2).await;
    let al_peso = Pedido {
        por_kilo: true,
        ..PAN
    };
    cambiar_de_forma(&prueba, QUIEN_A, al_peso, 1).await;
    let pan = cambiar_de_forma(&prueba, QUIEN_A, PAN, 2).await;
    assert_eq!((papa.stock, papa.contado), (0, false));
    // Lo contado se perdió al cambiar: bajan de cero, sin contar.
    let respuesta = vendida(base, QUIEN_A, &pesada).await;
    assert_eq!(respuesta, [movido(&papa, -677, 11)]);
    let respuesta = vendida(base, QUIEN_A, &panes).await;
    assert_eq!(respuesta, [movido(&pan, -5, 12)]);
    assert_eq!(marcas(&prueba).await, ["{}", "{}"]);
}

/// El precio del kilo se compara con el del kilo, también en un monto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_con_otro_precio_del_kilo_entra_marcada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    papa_y_queso(&prueba).await;
    let base = &prueba.base;
    let subio = Pedido {
        precio: 400,
        edicion: Some(1),
        ..PAPA
    };
    guardar(base, QUIEN_A, subio).await;
    let bien = peso(PAPA.id, 677, 400, 271);
    for (id, lineas) in [
        // Las dos que venían en camino.
        (0x91, vec![peso(PAPA.id, 677, 350, 237)]),
        (0x92, vec![monto(PAPA.id, 200, 350, 571)]),
        (0x93, vec![bien, monto(PAPA.id, 200, 400, 500), otro(350)]),
        // Una de tres.
        (0x94, vec![bien, otro(5), peso(PAPA.id, 677, 401, 271)]),
    ] {
        vendida(base, QUIEN_A, &venta(id, &lineas, YAPE)).await;
    }
    let distinto = "{precio_distinto}";
    assert_eq!(marcas(&prueba).await, [distinto, distinto, "{}", distinto]);
    assert_eq!(
        prueba.lineas().await[..2],
        [
            "a|91|1|66|Papa amarilla|peso|677|350|400|237|-|-677",
            "a|92|1|66|Papa amarilla|monto|571|350|400|200|-|-571"
        ]
    );
    // Con solo «Otro monto» también se compara el total.
    let otro_total = DeVenta {
        total: Some(300),
        ..venta(0x95, &[otro(305)], YAPE)
    };
    vendida(base, QUIEN_A, &otro_total).await;
    assert_eq!(marcas(&prueba).await[4], "{total_distinto}");
}

// --- CA-9: siempre cuadra ---

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// Cada descuadre nuevo hace fallar la prueba al soltar `Prueba`. Se siembran a mano y no con
/// `vender`: aquí se prueba la comprobación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cada_descuadre_por_kilo_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    prueba.con_stock(QUIEN_B, PAPA, 3000).await;
    prueba.con_stock(QUIEN_B, QUESO, 3000).await;
    let queso = monto(QUESO.id, 500, 2200, 227);
    let tres = [peso(PAPA.id, 571, 350, 200), queso, otro(305)];
    prueba.sembrar_venta(QUIEN_B, Some(0x91), &tres).await;
    prueba
        .sembrar_venta(QUIEN_B, Some(0x92), &[otro(150)])
        .await;
    // El queso pasa a unidad: esa línea ya no mueve nada, y «Otro monto» no tiene la culpa.
    let por_unidad = Pedido {
        por_kilo: false,
        ..QUESO
    };
    cambiar_de_forma(&prueba, QUIEN_B, por_unidad, 1).await;
    prueba
        .sembrar_venta(QUIEN_B, Some(0x93), &[otro(10), queso])
        .await;
    let sembradas = [
        "b|91|b1|d|yape_plin|1005|0|1005|1005|-|-|5",
        "b|92|b1|d|yape_plin|150|0|150|150|-|-|6",
        "b|93|b1|d|yape_plin|510|0|510|510|-|forma_cambiada|8",
    ];
    assert_eq!(prueba.ventas().await, sembradas);
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);

    prueba
        .sql(
            "CREATE SCHEMA copia;
             CREATE TABLE copia.ventas AS SELECT * FROM ventas;
             CREATE TABLE copia.venta_lineas AS SELECT * FROM venta_lineas;
             CREATE TABLE copia.movimientos AS SELECT * FROM movimientos_stock",
        )
        .await;
    let de_linea = |numero: i32, cambio: &str| {
        format!(
            "UPDATE venta_lineas SET {cambio}
              WHERE venta_id = '{}' AND numero = {numero}",
            Uuid::from_u128(0x91)
        )
    };
    let del_libro = |numero: i32, cambio: &str| {
        format!(
            "UPDATE movimientos_stock SET {cambio}
              WHERE id = (SELECT movimiento_id FROM venta_lineas
                           WHERE venta_id = '{}' AND numero = {numero})",
            Uuid::from_u128(0x91)
        )
    };
    let marcar = |venta: u128, marcas: &str| {
        format!(
            "UPDATE ventas SET marcas = '{marcas}' WHERE id = '{}'",
            Uuid::from_u128(venta)
        )
    };
    for (caso, sembrar, dice) in [
        (
            "una pesada que movió unidades",
            del_libro(1, "por_kilo = false"),
            "b|91: la línea 1, de 571 de 66, tiene el movimiento venta de -571 de 66, por kilo f",
        ),
        (
            "un monto que movió unidades",
            del_libro(2, "por_kilo = false"),
            "b|91: la línea 2, de 227 de 77, tiene el movimiento venta de -227 de 77, por kilo f",
        ),
        (
            "una pesada que movió un gramo menos",
            del_libro(1, "cambio = -570"),
            "b|91: la línea 1, de 571 de 66, tiene el movimiento venta de -570 de 66, por kilo t",
        ),
        (
            "un monto que movió sus céntimos",
            del_libro(2, "cambio = -500"),
            "b|91: la línea 2, de 227 de 77, tiene el movimiento venta de -500 de 77, por kilo t",
        ),
        (
            "una pesada con el movimiento de otro producto",
            de_linea(1, &format!("producto_id = '{}'", Uuid::from_u128(QUESO.id))),
            "b|91: la línea 1, de 571 de 77, tiene el movimiento venta de -571 de 66, por kilo t",
        ),
        (
            "una pesada que se guardó como «Otro monto»",
            de_linea(
                1,
                "modo = 'otro', producto_id = NULL, cantidad = NULL, precio = NULL,
                 precio_catalogo = NULL, movimiento_id = NULL",
            ),
            "b|-: el movimiento venta de -571 de 66 no es de ninguna línea",
        ),
        (
            "una pesada que no dice el precio del catálogo",
            de_linea(1, "precio_catalogo = NULL"),
            "b|91: la línea 1 lleva el precio del catálogo o el movimiento, pero no los dos",
        ),
        (
            "un monto a otro precio, sin su marca",
            de_linea(2, "precio_catalogo = 2300"),
            "b|91: lleva las marcas {} y le tocan {precio_distinto}",
        ),
        (
            "«Otro monto» no suma",
            de_linea(3, "importe = 304"),
            "b|91: sus líneas suman 1004 y dice 1005",
        ),
        (
            "«Otro monto» dice que cambió la forma",
            marcar(0x92, "{forma_cambiada}"),
            "b|92: lleva las marcas {forma_cambiada} y le tocan {}",
        ),
        (
            "un monto que no movió nada, sin su marca",
            marcar(0x93, "{}"),
            "b|93: lleva las marcas {} y le tocan {forma_cambiada}",
        ),
    ] {
        prueba.sql(&sembrar).await;
        let otra = preparar(conexion.clone());
        let fallo = fallo_de(|| drop(otra)).unwrap_or_else(|| panic!("no falló: {caso}"));
        assert!(
            fallo.contains(&format!("las ventas no cuadran: {dice}")),
            "{caso}: {fallo}"
        );
        prueba
            .sql(
                "UPDATE ventas v SET marcas = c.marcas FROM copia.ventas c WHERE c.id = v.id;
                 UPDATE movimientos_stock m SET por_kilo = c.por_kilo, cambio = c.cambio
                   FROM copia.movimientos c WHERE c.id = m.id;
                 DELETE FROM venta_lineas;
                 INSERT INTO venta_lineas SELECT * FROM copia.venta_lineas",
            )
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{caso}");
    }
}

// --- CA-10: lo que impide la base ---

/// Un modo, lo que cambia de su línea buena y el código con que la base la rechaza.
type Caso<'a> = (&'static str, Vec<(&'a str, &'a str)>, Option<&'static str>);

/// `mb_tienda` agrega una línea de cada modo con algo cambiado: entra solo la que sale de su regla.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_la_base_rechaza_una_linea_mal_hecha(_: PgPoolOptions, conexion: PgConnectOptions) {
    const NO: Option<&str> = Some("23514");
    const VACIO: &str = "NULL";
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    prueba
        .sembrar_venta(QUIEN_A, Some(0x91), &[otro(305)])
        .await;
    let foto = prueba.foto().await;
    let papa = format!("'{}'", Uuid::from_u128(PAPA.id));
    let igual = |modo: &'static str| -> Vec<(&str, &str)> {
        let (cantidad, precio, importe) = match modo {
            "'unidad'" => ("2", "350", "700"),
            "'peso'" => ("677", "350", "237"),
            "'monto'" => ("571", "350", "200"),
            _ => (VACIO, VACIO, "305"),
        };
        let producto = if modo == "'otro'" { VACIO } else { &papa };
        vec![
            ("modo", modo),
            ("producto_id", producto),
            ("cantidad", cantidad),
            ("precio", precio),
            ("importe", importe),
            ("precio_catalogo", VACIO),
            ("costo", VACIO),
            ("movimiento_id", VACIO),
        ]
    };
    let (unidad, peso, monto, otro) = ("'unidad'", "'peso'", "'monto'", "'otro'");
    let nuestra = |cantidad, precio, importe| {
        vec![
            ("cantidad", cantidad),
            ("precio", precio),
            ("importe", importe),
        ]
    };
    let mut casos: Vec<Caso> = vec![
        // Un importe que no sale de su peso, por un céntimo; la mitad justa sube.
        (peso, nuestra("677", "350", "236"), NO),
        (peso, nuestra("677", "350", "238"), NO),
        (peso, nuestra("1", "500", "1"), None),
        (peso, nuestra("1", "499", "1"), NO),
        (peso, nuestra("2", "350", "1"), None),
        // Los topes, y S/ 0.00.
        (peso, nuestra("1", "350", "0"), NO),
        (peso, nuestra("0", "350", "0"), NO),
        (peso, nuestra("0", "350", "1"), NO),
        (peso, nuestra("-677", "350", "-237"), NO),
        (peso, nuestra("999999", "100", "100000"), None),
        (peso, nuestra("1000000", "100", "100000"), NO),
        // Unos gramos que no salen de su monto, por uno.
        (monto, nuestra("570", "350", "200"), NO),
        (monto, nuestra("572", "350", "200"), NO),
        (monto, nuestra("227", "2200", "500"), None),
        (monto, nuestra("226", "2200", "500"), NO),
        (monto, nuestra("13", "400", "5"), None),
        (monto, nuestra("12", "400", "5"), NO),
        (monto, nuestra("12", "401", "5"), None),
        (monto, nuestra("1", "900000", "10"), None),
        (monto, nuestra("0", "900000", "10"), NO),
        (monto, nuestra("999999", "10000", "9999990"), None),
        (monto, nuestra("1000000", "10000", "9999999"), NO),
        (monto, nuestra("999900", "10001", "9999999"), None),
        (monto, nuestra("999900", "10001", "10000000"), NO),
        (monto, nuestra("1", "350", "0"), NO),
        (monto, nuestra("1", "0", "200"), NO),
        // Lo de la 006 sigue.
        (unidad, nuestra("2", "350", "701"), NO),
        (unidad, nuestra("10000", "1", "10000"), NO),
        // «Otro monto» tiene los topes de un monto.
        (otro, vec![("importe", "1")], None),
        (otro, vec![("importe", "0")], NO),
        (otro, vec![("importe", "-5")], NO),
        (otro, vec![("importe", "9999999")], None),
        (otro, vec![("importe", "10000000")], NO),
        (otro, vec![("importe", VACIO)], Some("23502")),
        // Nada de un producto en «Otro monto».
        (otro, vec![("producto_id", &papa)], NO),
        (otro, vec![("cantidad", "1")], NO),
        (otro, vec![("precio", "305")], NO),
        (otro, vec![("precio_catalogo", "305")], NO),
        (otro, vec![("costo", "0")], NO),
        (otro, vec![("movimiento_id", "gen_random_uuid()")], NO),
        // Un modo por otro.
        (monto, vec![("modo", otro)], NO),
        (otro, vec![("modo", peso)], NO),
        (peso, vec![("modo", unidad)], NO),
        (unidad, vec![("modo", peso)], NO),
        (peso, vec![("modo", "'fiado'")], NO),
        (peso, vec![("modo", VACIO)], Some("23502")),
    ];
    for modo in [unidad, peso, monto, otro] {
        casos.push((modo, vec![], None));
    }
    // En las demás, ningún vacío: ni uno solo ni los tres.
    for modo in [unidad, peso, monto] {
        for falta in ["producto_id", "cantidad", "precio"] {
            casos.push((modo, vec![(falta, VACIO)], NO));
        }
        let ninguno = ["producto_id", "cantidad", "precio"].map(|falta| (falta, VACIO));
        casos.push((modo, ninguno.to_vec(), NO));
        casos.push((modo, vec![("costo", "0"), ("precio_catalogo", "350")], None));
    }

    let mut tienda = prueba.directa("mb_tienda").await;
    for (modo, cambios, codigo) in casos {
        let mut fila = igual(modo);
        for (columna, valor) in &mut fila {
            if let Some((_, nuevo)) = cambios.iter().find(|(de, _)| de == columna) {
                *valor = nuevo;
            }
        }
        let (columnas, valores): (Vec<&str>, Vec<&str>) = fila.into_iter().unzip();
        let orden = format!(
            "INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, {})
             VALUES ('{A}', '{}', 2, 'x', {})",
            columnas.join(", "),
            Uuid::from_u128(0x91),
            valores.join(", ")
        );
        let mut tx = tienda.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(A.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let resultado = sqlx::query(AssertSqlSafe(orden)).execute(&mut *tx).await;
        let rechazo = match &resultado {
            Ok(_) => None,
            Err(sqlx::Error::Database(e)) => e.code(),
            otro => panic!("{modo} {cambios:?}: {otro:?}"),
        };
        assert_eq!(
            rechazo.as_deref(),
            codigo,
            "{modo} {cambios:?}: {resultado:?}"
        );
        tx.rollback().await.unwrap();
    }
    assert_eq!(prueba.foto().await, foto);
}

// --- CA-13: la venta más larga ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_doscientas_pesadas_del_mismo_producto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    // A S/ 10.00 el kilo, el importe en céntimos es igual a los gramos.
    let papa = Pedido {
        precio: 1000,
        ..PAPA
    };
    let papa = prueba.con_stock(QUIEN_A, papa, 100_000).await;
    let lineas: Vec<LineaVendida> = (1..=200).map(|n| peso(PAPA.id, n, 1000, n)).collect();
    // Tres intentos: lo que se mide es la venta, no un tropiezo de la máquina.
    let mut mejor = Duration::MAX;
    for (id, stock, version) in [(0x91, 79_900, 3), (0x92, 59_800, 4), (0x93, 39_700, 5)] {
        let pedida = venta(id, &lineas, YAPE);
        let empieza = Instant::now();
        let respuesta = vendida(&prueba.base, QUIEN_A, &pedida).await;
        mejor = mejor.min(empieza.elapsed());
        assert_eq!(respuesta, [movido(&papa, stock, version)]);
    }
    assert!(mejor <= Duration::from_secs(1), "tardó {mejor:?}");
    let suma = "SELECT concat_ws(' ', count(*), sum(cambio)) FROM movimientos_stock
                 WHERE tipo = 'venta'";
    assert_eq!(prueba.texto(suma).await, "600 -60300");
}

/// Con los cuatro modos y tres productos, cada línea queda en su lugar con su costo y su movimiento.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_doscientas_lineas_de_cuatro_modos_quedan_en_orden(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    creado(
        base,
        QUIEN_A,
        Pedido {
            precio: 1000,
            ..PAPA
        },
    )
    .await;
    creado(
        base,
        QUIEN_A,
        Pedido {
            precio: 2000,
            ..QUESO
        },
    )
    .await;
    creado(base, QUIEN_A, PAN).await;
    prueba
        .sembrar_costo(QUIEN_A, PAPA.id, (500, 1000), true, 1)
        .await;
    prueba
        .sembrar_costo(QUIEN_A, PAN.id, (20, 1), false, 1)
        .await;
    let mut lineas = Vec::new();
    let mut esperadas = Vec::new();
    for n in 1..=200 {
        // A S/ 5.00 el kilo, medio céntimo por gramo.
        let costo = (n + 1) / 2;
        let doble = 2 * n;
        let (linea, dice) = match n % 5 {
            0 => (
                unidad(PAN, n),
                format!("22|Pan francés|unidad|{n}|30|30|{}|{}|-{n}", 30 * n, 20 * n),
            ),
            1 => (
                peso(PAPA.id, n, 1000, n),
                format!("66|Papa amarilla|peso|{n}|1000|1000|{n}|{costo}|-{n}"),
            ),
            2 => (
                monto(QUESO.id, doble, 2000, n),
                format!("77|Queso inventado|monto|{n}|2000|2000|{doble}|-|-{n}"),
            ),
            3 => (otro(n), format!("-|Otro monto|otro|-|-|-|{n}|-|-")),
            _ => (
                monto(PAPA.id, n, 1000, n),
                format!("66|Papa amarilla|monto|{n}|1000|1000|{n}|{costo}|-{n}"),
            ),
        };
        lineas.push(linea);
        esperadas.push(format!("a|91|{n}|{dice}"));
    }
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let quedaron: Vec<(u128, i64)> = respuesta
        .iter()
        .map(|p| (p.id.as_u128(), p.stock))
        .collect();
    // 1 + 6 + … + 196 = 3 940; 4 + 9 + … + 199 = 4 060; 2 + 7 + … + 197 = 3 980; 5 + … + 200 = 4 100.
    assert_eq!(
        quedaron,
        [(PAPA.id, -8000), (QUESO.id, -3980), (PAN.id, -4100)]
    );
    assert_eq!(prueba.lineas().await, esperadas);
}

// --- Varios a la vez ---

/// Un pedido cualquiera sobre un producto, para cruzarlo con una venta.
#[derive(Clone, Debug)]
enum Hace {
    Vende(DeVenta<LineaVendida>),
    Recibe(Llego),
    Corrige(Cuenta),
    Cambia(Pedido),
}

#[derive(Debug, PartialEq)]
enum Contesta {
    Venta(Vendido),
    Stock(Movido),
    Producto(Guardado),
}

async fn hacer(base: datos::Base, (quien, que): (Quien, Hace)) -> Contesta {
    match que {
        Hace::Vende(pedida) => Contesta::Venta(vender(&base, quien, &pedida).await),
        Hace::Recibe(llego) => Contesta::Stock(recibir(&base, quien, llego).await),
        Hace::Corrige(cuenta) => Contesta::Stock(corregir(&base, quien, cuenta).await),
        Hace::Cambia(pedido) => Contesta::Producto(guardar(&base, quien, pedido).await),
    }
}

/// Cruza una pesada de 677 g con `otra`: en la bodega A pasa antes la pesada y en B, `otra`.
async fn cruzar(prueba: &Prueba, otra: Hace) -> ([Contesta; 2], [Contesta; 2]) {
    let pesada = Hace::Vende(venta(0x91, &[peso(PAPA.id, 677, 350, 237)], YAPE));
    let en_a = [pesada.clone(), otra.clone()].map(|que| (QUIEN_A, que));
    let en_b = [otra, pesada].map(|que| (QUIEN_B, que));
    (
        en_ese_orden(prueba, A, en_a, hacer).await,
        en_ese_orden(prueba, B, en_b, hacer).await,
    )
}

fn nueva(producto: Producto) -> Contesta {
    Contesta::Venta(Vendido::Nueva(vec![producto]))
}

/// Llegan 20 kilos por S/ 45.00 a una papa sin contar. El costo es el que había al pasar la venta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_vender_por_kilo_mientras_se_recibe(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let de_a = creado(&prueba.base, QUIEN_A, PAPA).await;
    let de_b = creado(&prueba.base, QUIEN_B, PAPA).await;
    let llegan = Hace::Recibe(Llego {
        id: 0x71,
        producto: PAPA.id,
        por_kilo: true,
        cantidad: 20_000,
        precio: None,
        compra: Some((Some(4500), None)),
    });
    let (en_a, en_b) = cruzar(&prueba, llegan).await;
    // Bajo cero y sin contar: lo que llega es todo lo que hay.
    let llegaron = contado(movido(&de_a, 0, 3), 20_000);
    assert_eq!(
        en_a,
        [
            nueva(movido(&de_a, -677, 2)),
            Contesta::Stock(Movido::Nuevo(llegaron))
        ]
    );
    let llegaron = contado(movido(&de_b, 0, 2), 20_000);
    assert_eq!(
        en_b,
        [
            Contesta::Stock(Movido::Nuevo(llegaron.clone())),
            nueva(movido(&llegaron, 19_323, 3))
        ]
    );
    // 677 × 4 500 ÷ 20 000 = 152.3.
    assert_eq!(costos(&prueba).await, ["-", "152"]);
}

/// Alguien cuenta 2.5 kilos donde había 3 mientras se pesan 677 g.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_vender_por_kilo_mientras_se_corrige(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let de_a = prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let de_b = prueba.con_stock(QUIEN_B, PAPA, 3000).await;
    let cuentan = Hace::Corrige(Cuenta {
        id: 0x81,
        producto: PAPA.id,
        por_kilo: true,
        habia: 3000,
        hay: 2500,
        motivo: Motivo::Conteo,
    });
    let (en_a, en_b) = cruzar(&prueba, cuentan).await;
    let quedan = movido(&de_a, 2323, 3);
    assert_eq!(
        en_a,
        [
            nueva(quedan.clone()),
            Contesta::Stock(Movido::StockCambiado(quedan))
        ]
    );
    assert_eq!(
        en_b,
        [
            Contesta::Stock(Movido::Nuevo(movido(&de_b, 2500, 3))),
            nueva(movido(&de_b, 1823, 4))
        ]
    );
}

/// La papa pasa a venderse por unidad mientras se pesan 677 g.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_vender_por_kilo_mientras_pasa_a_unidad(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let de_a = prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let de_b = prueba.con_stock(QUIEN_B, PAPA, 3000).await;
    let a_unidad = Hace::Cambia(Pedido {
        edicion: Some(1),
        ..PAPA_POR_UNIDAD
    });
    let (en_a, en_b) = cruzar(&prueba, a_unidad).await;
    let cambiada = |papa: &Producto, version| Producto {
        por_kilo: false,
        contado: false,
        edicion: 2,
        ..movido(papa, 0, version)
    };
    assert_eq!(
        en_a,
        [
            nueva(movido(&de_a, 2323, 3)),
            Contesta::Producto(Guardado::Editado(cambiada(&de_a, 4)))
        ]
    );
    assert_eq!(
        en_b,
        [
            Contesta::Producto(Guardado::Editado(cambiada(&de_b, 3))),
            nueva(cambiada(&de_b, 3))
        ]
    );
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|yape_plin|237|0|237|237|-|-|3",
            "b|91|b1|d|yape_plin|237|0|237|237|-|forma_cambiada|4"
        ]
    );
}

/// Y al revés: iba por unidad y vuelve a kilo mientras llega una pesada de antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_vender_por_kilo_mientras_pasa_a_kilo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let de_a = prueba.con_stock(QUIEN_A, PAPA_POR_UNIDAD, 12).await;
    let de_b = prueba.con_stock(QUIEN_B, PAPA_POR_UNIDAD, 12).await;
    let a_kilo = Hace::Cambia(Pedido {
        edicion: Some(1),
        ..PAPA
    });
    let (en_a, en_b) = cruzar(&prueba, a_kilo).await;
    let cambiada = |papa: &Producto, version| Producto {
        por_kilo: true,
        contado: false,
        edicion: 2,
        ..movido(papa, 0, version)
    };
    // La que llegó antes no movió las 12 unidades, y su versión tampoco.
    assert_eq!(
        en_a,
        [
            nueva(de_a.clone()),
            Contesta::Producto(Guardado::Editado(cambiada(&de_a, 4)))
        ]
    );
    assert_eq!(
        en_b,
        [
            Contesta::Producto(Guardado::Editado(cambiada(&de_b, 3))),
            nueva(movido(&cambiada(&de_b, 3), -677, 4))
        ]
    );
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|yape_plin|237|0|237|237|-|forma_cambiada|3",
            "b|91|b1|d|yape_plin|237|0|237|237|-|-|4"
        ]
    );
}

/// Diez ventas a la vez, cada una con dos pesadas idénticas, y cada una enviada dos veces.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_pesadas_identicas_a_la_vez_no_se_pierden(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let papa = prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let pesada = peso(PAPA.id, 150, 350, 53);
    let ventas: Vec<DeVenta<LineaVendida>> = (0x91..=0x9A)
        .map(|id| venta(id, &[pesada, pesada], YAPE))
        .collect();
    let pedidos = [ventas.clone(), ventas].concat();
    let respuestas = a_la_vez(&prueba, A, pedidos, |base, pedida| async move {
        vender(&base, QUIEN_A, &pedida).await
    })
    .await;
    let mut nuevas: Vec<Vec<Producto>> = respuestas
        .into_iter()
        .filter_map(|respuesta| match respuesta {
            Vendido::Nueva(productos) => Some(productos),
            Vendido::Repetida { total, .. } => {
                assert_eq!(total, Dinero::centimos(106));
                None
            }
            otra => panic!("{otra:?}"),
        })
        .collect();
    nuevas.sort_by_key(|productos| productos[0].version);
    // Cada una vio lo que dejó la anterior. Las versiones de las repetidas no se gastan.
    let esperadas: Vec<Vec<Producto>> = (1..=10)
        .map(|n| vec![movido(&papa, 3000 - 300 * n, 2 + n)])
        .collect();
    assert_eq!(nuevas, esperadas);
    assert_eq!(prueba.lineas().await.len(), 20);
}
