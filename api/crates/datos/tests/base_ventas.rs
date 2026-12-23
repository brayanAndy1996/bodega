//! Spec 006: vender, contra PostgreSQL (CA-2 a CA-10, CA-12 y CA-31). Los montos esperados están
//! escritos a mano, y lo que se compara es lo que quedó guardado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar, queda};
use comun::stock::{Cuenta, Llego, contado, corregir, recibir, recibir_en};
use comun::ventas::{
    ARROZ, DIA, DeVenta, GASEOSA, Linea, MINUTO, YAPE, ahora, efectivo, intentar_vender, movido,
    peso, vender, vender_en, vendida, venta,
};
use comun::{
    A, B, DESDE_OTRO, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar, sin_permiso,
};
use datos::{Guardado, Motivo, Movido, Pago, Producto, Quien, Vendido};
use dominio::Dinero;
use dominio::ventas::Medio;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use uuid::Uuid;

/// CO-01 por unidad: S/ 15.00, pagando con S/ 20.00.
fn co_01() -> DeVenta {
    let lineas = [(LECHE.id, 1, 450), (GASEOSA.id, 3, 300), (PAN.id, 5, 30)];
    venta(0x91, &lineas, efectivo(2000))
}

/// 24 leches, 10 gaseosas y 46 panes, contados: la bodega A queda en la versión 6.
async fn tres_productos(prueba: &Prueba) -> [Producto; 3] {
    prueba.abrir().await;
    [
        prueba.con_stock(QUIEN_A, LECHE, 24).await,
        prueba.con_stock(QUIEN_A, GASEOSA, 10).await,
        prueba.con_stock(QUIEN_A, PAN, 46).await,
    ]
}

/// El mismo producto, ahora por kilo y sin contar.
async fn pasar_a_kilo(prueba: &Prueba, quien: Quien, pedido: Pedido) -> Producto {
    let al_peso = Pedido {
        por_kilo: true,
        edicion: Some(1),
        ..pedido
    };
    match guardar(&prueba.base, quien, al_peso).await {
        Guardado::Editado(producto) => producto,
        otro => panic!("no pasó a kilo: {otro:?}"),
    }
}

fn dinero(centimos: i64) -> Dinero {
    Dinero::centimos(centimos)
}

/// Las marcas de cada venta de A, por versión.
async fn marcas(prueba: &Prueba) -> Vec<String> {
    let ordenadas = "ARRAY(SELECT unnest(marcas) ORDER BY 1)";
    prueba.de_las_ventas(A, ordenadas).await
}

// --- CA-2: una venta ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_01_una_venta_con_sus_tres_lineas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [leche, gaseosa, pan] = tres_productos(&prueba).await;
    let antes = prueba.libro().await;
    let ahora = vec![
        movido(&leche, 23, 7),
        movido(&gaseosa, 7, 7),
        movido(&pan, 41, 7),
    ];
    let respuesta = vender(&prueba.base, QUIEN_A, &co_01()).await;
    assert_eq!(respuesta, Vendido::Nueva(ahora));
    assert_eq!(
        prueba.ventas().await,
        ["a|91|a1|d|efectivo|1500|0|1500|1500|2000|-|7"]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|11|Leche Gloria 400 g|unidad|1|450|450|450|-|-1",
            "a|91|2|44|Gaseosa inventada 1 L|unidad|3|300|300|900|-|-3",
            "a|91|3|22|Pan francés|unidad|5|30|30|150|-|-5"
        ]
    );
    assert_eq!(
        prueba.libro().await[antes.len()..],
        [
            "a|22|venta|-|unidad|-5|7|a1",
            "a|44|venta|-|unidad|-3|7|a1",
            "a|11|venta|-|unidad|-1|7|a1"
        ]
    );
    // Una sola escritura.
    assert_eq!(prueba.contadores(A).await, "7 2");
    assert_eq!(prueba.contadores(B).await, "0 0");
}

/// El redondeo de CO-02 y los tres medios.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_02_cada_medio_guarda_su_total(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let suelto = Pedido { precio: 237, ..PAN };
    creado(&prueba.base, QUIEN_A, suelto).await;
    for (id, pago) in [
        (0x91, efectivo(500)),
        (0x92, YAPE),
        (0x93, Pago::Tarjeta),
        // Pagar con menos del total se guarda como llegó.
        (0x94, efectivo(1)),
    ] {
        vendida(&prueba.base, QUIEN_A, &venta(id, &[(PAN.id, 1, 237)], pago)).await;
    }
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|efectivo|237|7|230|230|500|-|2",
            "a|92|a1|d|yape_plin|237|0|237|237|-|-|3",
            "a|93|a1|d|tarjeta|237|0|237|237|-|-|4",
            "a|94|a1|d|efectivo|237|7|230|230|1|-|5"
        ]
    );
}

#[test]
fn ca_02_cada_pago_tiene_su_medio() {
    assert_eq!(efectivo(2000).medio(), Medio::Efectivo);
    assert_eq!(Pago::YapePlin.medio(), Medio::YapePlin);
    assert_eq!(Pago::Tarjeta.medio(), Medio::Tarjeta);
}

/// Dos líneas del mismo producto valen y cada una mueve lo suyo; en la respuesta va una vez, en el
/// orden de las líneas y no en el de creación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_mismo_producto_en_dos_lineas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [leche, _, pan] = tres_productos(&prueba).await;
    let lineas = [(PAN.id, 2, 30), (LECHE.id, 4, 450), (PAN.id, 3, 30)];
    let respuesta = vendida(&prueba.base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    assert_eq!(respuesta, [movido(&pan, 41, 7), movido(&leche, 20, 7)]);
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|22|Pan francés|unidad|2|30|30|60|-|-2",
            "a|91|2|11|Leche Gloria 400 g|unidad|4|450|450|1800|-|-4",
            "a|91|3|22|Pan francés|unidad|3|30|30|90|-|-3"
        ]
    );
}

/// La venta más larga: cada línea queda en su lugar, con su precio, su costo y su movimiento.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_doscientas_lineas_quedan_en_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
             SELECT '{A}', lpad(to_hex(n), 32, '0')::uuid, 'Producto ' || n, 'unidad', n,
                    lpad(n::text, 13, '0'), 0
               FROM generate_series(1001, 1100) AS n;
             INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version,
                                 usuario_id)
             SELECT bodega_id, id, precio, 1, false, 0, '{}' FROM productos",
            QUIEN_A.usuario
        ))
        .await;
    // De atrás para adelante, y luego otra vez: así el orden no sale de los identificadores.
    let lineas: Vec<(u128, i64, i64)> = (0..200)
        .map(|n: i64| {
            let producto = 1100 - n % 100;
            (u128::try_from(producto).unwrap(), n + 1, producto)
        })
        .collect();
    let respuesta = vendida(&prueba.base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let quedaron: Vec<(Uuid, i64, i64)> = respuesta
        .iter()
        .map(|p| (p.id, p.stock, p.version))
        .collect();
    // El producto de la línea n también está en la n + 100.
    let esperados: Vec<(Uuid, i64, i64)> = (1..=100)
        .map(|n: i64| (lineas[usize::try_from(n - 1).unwrap()].0, -(n + n + 100)))
        .map(|(id, stock)| (Uuid::from_u128(id), stock, 1))
        .collect();
    assert_eq!(quedaron, esperados);
    let esperadas: Vec<String> = (1..)
        .zip(&lineas)
        .map(|(n, (id, cantidad, precio))| {
            let importe = cantidad * precio;
            format!(
                "a|91|{n}|{}|Producto {id}|unidad|{cantidad}|{precio}|{precio}|{importe}|{importe}|-{cantidad}",
                &format!("{id:x}")[1..]
            )
        })
        .collect();
    assert_eq!(prueba.lineas().await, esperadas);
}

// --- CA-3: la misma venta otra vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_repetirla_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    tres_productos(&prueba).await;
    let base = &prueba.base;
    let primera = co_01();
    let quedaron = vendida(base, QUIEN_A, &primera).await;
    let foto = prueba.foto().await;
    // Con otro `reloj`, antes o después, y desde otro celular.
    for (quien, reloj) in [
        (QUIEN_A, primera.reloj),
        (QUIEN_A, primera.reloj + 30_000),
        (DESDE_OTRO, primera.hora - DIA),
        (DESDE_OTRO, 0),
    ] {
        let otra_vez = DeVenta {
            reloj,
            ..primera.clone()
        };
        let respuesta = vender(base, quien, &otra_vez).await;
        let esperada = Vendido::Repetida {
            total: dinero(1500),
            productos: quedaron.clone(),
        };
        assert_eq!(respuesta, esperada, "{reloj}");
        assert_eq!(prueba.foto().await, foto, "{reloj}");
    }

    // Después de otra venta, y con un producto ya por kilo, van los productos de ahora.
    vendida(base, QUIEN_A, &venta(0x92, &[(PAN.id, 1, 30)], YAPE)).await;
    let leche = pasar_a_kilo(&prueba, QUIEN_A, LECHE).await;
    let foto = prueba.foto().await;
    let esperada = Vendido::Repetida {
        total: dinero(1500),
        productos: vec![leche, quedaron[1].clone(), movido(&quedaron[2], 40, 8)],
    };
    assert_eq!(vender(base, QUIEN_A, &primera).await, esperada);
    assert_eq!(prueba.foto().await, foto);
}

/// CO-09.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_co_09_veinte_a_la_vez_guardan_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [leche, gaseosa, pan] = tres_productos(&prueba).await;
    let primera = co_01();
    let pedidos: Vec<DeVenta> = (0..20)
        .map(|n| DeVenta {
            reloj: primera.reloj + n,
            ..primera.clone()
        })
        .collect();
    let respuestas = a_la_vez(&prueba, A, pedidos, |base, pedida| async move {
        vender(&base, QUIEN_A, &pedida).await
    })
    .await;
    let productos = vec![
        movido(&leche, 23, 7),
        movido(&gaseosa, 7, 7),
        movido(&pan, 41, 7),
    ];
    let cuantas = |esperada: &Vendido| respuestas.iter().filter(|r| *r == esperada).count();
    let repetida = Vendido::Repetida {
        total: dinero(1500),
        productos: productos.clone(),
    };
    assert_eq!(
        (cuantas(&Vendido::Nueva(productos)), cuantas(&repetida)),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.ventas().await.len(), 1);
    assert_eq!(prueba.lineas().await.len(), 3);
    assert_eq!(prueba.libro().await.len(), 6);
    assert_eq!(prueba.contadores(A).await, "7 2");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_con_un_dato_distinto_queda_la_primera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    tres_productos(&prueba).await;
    let base = &prueba.base;
    let primera = co_01();
    vendida(base, QUIEN_A, &primera).await;
    let foto = prueba.foto().await;
    let (leche, gaseosa, pan) = ((LECHE.id, 1, 450), (GASEOSA.id, 3, 300), (PAN.id, 5, 30));
    let con_lineas = |lineas: &[(u128, i64, i64)]| DeVenta {
        lineas: lineas.to_vec(),
        ..primera.clone()
    };
    let con_pago = |pago| DeVenta {
        pago,
        ..primera.clone()
    };
    for (que, otra) in [
        // El arroz no es de la bodega: el identificador se mira primero.
        (
            "otro producto",
            con_lineas(&[leche, gaseosa, (ARROZ.id, 5, 30)]),
        ),
        (
            "cantidad y precio",
            con_lineas(&[leche, gaseosa, (PAN.id, 6, 25)]),
        ),
        ("cantidad", con_lineas(&[leche, gaseosa, (PAN.id, 6, 30)])),
        ("precio", con_lineas(&[leche, (GASEOSA.id, 3, 301), pan])),
        // Con el mismo importe.
        ("los dos", con_lineas(&[leche, (GASEOSA.id, 2, 450), pan])),
        ("orden", con_lineas(&[leche, pan, gaseosa])),
        ("una menos", con_lineas(&[leche, gaseosa])),
        (
            "la última partida",
            con_lineas(&[leche, gaseosa, (PAN.id, 2, 30), (PAN.id, 3, 30)]),
        ),
        ("una más", con_lineas(&[leche, gaseosa, pan, pan])),
        ("paga con otro billete", con_pago(efectivo(5000))),
        ("medio", con_pago(YAPE)),
        ("medio y nada más", con_pago(Pago::Tarjeta)),
        (
            "total",
            DeVenta {
                total: Some(1490),
                ..primera.clone()
            },
        ),
        (
            "hora, por un milisegundo",
            DeVenta {
                hora: primera.hora + 1,
                ..primera.clone()
            },
        ),
        (
            // Aunque salga la misma hora para el servidor.
            "hora y reloj",
            DeVenta {
                hora: primera.hora + MINUTO,
                reloj: primera.reloj + MINUTO,
                ..primera.clone()
            },
        ),
    ] {
        let respuesta = vender(base, QUIEN_A, &otra).await;
        assert_eq!(respuesta, Vendido::YaGuardada, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }

    // Yape y tarjeta tampoco son lo mismo.
    let con_yape = venta(0x92, &[leche], YAPE);
    vendida(base, QUIEN_A, &con_yape).await;
    let con_tarjeta = DeVenta {
        pago: Pago::Tarjeta,
        ..con_yape
    };
    let respuesta = vender(base, QUIEN_A, &con_tarjeta).await;
    assert_eq!(respuesta, Vendido::YaGuardada);
}

/// Lo que se compara es el total que dijo el celular; el que se responde es el que vale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_de_una_marcada_se_compara_lo_que_dijo_el_celular(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    tres_productos(&prueba).await;
    let base = &prueba.base;
    let marcada = DeVenta {
        total: Some(1400),
        ..co_01()
    };
    let productos = vendida(base, QUIEN_A, &marcada).await;
    let foto = prueba.foto().await;
    let repetida = Vendido::Repetida {
        total: dinero(1500),
        productos,
    };
    assert_eq!(vender(base, QUIEN_A, &marcada).await, repetida);
    let con_el_bueno = DeVenta {
        total: Some(1500),
        ..marcada
    };
    let respuesta = vender(base, QUIEN_A, &con_el_bueno).await;
    assert_eq!(respuesta, Vendido::YaGuardada);
    assert_eq!(prueba.foto().await, foto);
}

/// Un identificador es de una bodega, y dos ventas iguales con dos identificadores son dos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_ventas_iguales_y_dos_bodegas_no_se_estorban(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let de_a = prueba.con_stock(QUIEN_A, PAN, 46).await;
    let de_b = prueba.con_stock(QUIEN_B, PAN, 9).await;
    let primera = venta(0x91, &[(PAN.id, 5, 30)], YAPE);
    let segunda = DeVenta {
        id: 0x92,
        ..primera.clone()
    };
    let de = |producto: &Producto, stock, version| [movido(producto, stock, version)];
    assert_eq!(vendida(base, QUIEN_A, &primera).await, de(&de_a, 41, 3));
    assert_eq!(vendida(base, QUIEN_B, &primera).await, de(&de_b, 4, 3));
    assert_eq!(vendida(base, QUIEN_A, &segunda).await, de(&de_a, 36, 4));
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|yape_plin|150|0|150|150|-|-|3",
            "a|92|a1|d|yape_plin|150|0|150|150|-|-|4",
            "b|91|b1|d|yape_plin|150|0|150|150|-|-|3"
        ]
    );
}

// --- CA-4: el costo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_co_05_cada_venta_guarda_el_costo_de_ese_dia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let con_costo = Pedido {
        stock: Some(10),
        costo: Some(380),
        ..LECHE
    };
    let leche = creado(base, QUIEN_A, con_costo).await;
    vendida(base, QUIEN_A, &venta(0x91, &[(LECHE.id, 1, 450)], YAPE)).await;
    let diez = Llego {
        id: 0x71,
        producto: LECHE.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: Some((Some(4200), None)),
    };
    recibir(base, QUIEN_A, diez).await;
    let quedan = vendida(base, QUIEN_A, &venta(0x92, &[(LECHE.id, 3, 450)], YAPE)).await;
    assert_eq!(quedan, [movido(&leche, 16, 4)]);
    let lineas = [
        "a|91|1|11|Leche Gloria 400 g|unidad|1|450|450|450|380|-1",
        "a|92|1|11|Leche Gloria 400 g|unidad|3|450|450|1350|1260|-3",
    ];
    assert_eq!(prueba.lineas().await, lineas);
    assert_eq!(prueba.ganancias().await, ["70", "90"]);

    // Ni una compra ni un costo posterior cambian lo vendido.
    let mas_caras = Llego {
        id: 0x72,
        compra: Some((Some(9000), None)),
        ..diez
    };
    recibir(base, QUIEN_A, mas_caras).await;
    let a_mano = Pedido {
        costo: Some(500),
        costo_visto: Some((9000, 10)),
        edicion: Some(1),
        ..LECHE
    };
    let editado = guardar(base, QUIEN_A, a_mano).await;
    assert!(matches!(editado, Guardado::Editado(_)), "{editado:?}");
    assert_eq!(prueba.lineas().await, lineas);
}

/// Vacío no es 0, y el costo es el de la línea entera: 3 de «3 por S/ 10.00» cuestan S/ 10.00.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_costo_sale_de_la_ultima_fila_por_unidad(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let mut lineas = Vec::new();
    let mut esperados = Vec::new();
    for (id, costos, cantidad, esperado) in [
        (0x31, &[][..], 1, "-"),
        (0x32, &[((1000, 3), false, 1)], 3, "1000"),
        (0x33, &[((1000, 3), false, 1)], 1, "333"),
        // 5 × 1000 ÷ 12 = 416.67.
        (0x34, &[((1000, 12), false, 1)], 5, "417"),
        // Cuesta menos de medio céntimo, pero se sabe cuánto.
        (0x35, &[((30, 100), false, 1)], 1, "0"),
        // Vale la de mayor versión, no la última que se agregó.
        (
            0x36,
            &[((700, 1), false, 3), ((600, 1), false, 2)],
            2,
            "1400",
        ),
        // Por kilo no sirve, aunque sea posterior.
        (0x37, &[((900, 1000), true, 1)], 1, "-"),
        (
            0x38,
            &[((250, 1), false, 1), ((900, 1000), true, 2)],
            1,
            "250",
        ),
    ] {
        let pedido = Pedido { id, ..PAN };
        creado(base, QUIEN_A, pedido).await;
        for &(pagado, por_kilo, version) in costos {
            prueba
                .sembrar_costo(QUIEN_A, id, pagado, por_kilo, version)
                .await;
        }
        lineas.push((id, cantidad, 30));
        esperados.push(esperado);
    }
    // El costo de otra bodega para el mismo identificador no se mira.
    creado(base, QUIEN_B, Pedido { id: 0x31, ..PAN }).await;
    prueba.sembrar_costo(QUIEN_B, 0x31, (77, 1), false, 9).await;
    vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let costos: Vec<String> = prueba
        .lineas()
        .await
        .iter()
        .map(|fila| fila.split('|').nth(10).unwrap().to_owned())
        .collect();
    assert_eq!(costos, esperados);
}

/// La tercera fila de «Costo y ganancia»: algo sin costo, y el redondeo se resta una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_con_lo_guardado_sale_la_ganancia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let con_costo = Pedido {
        precio: 455,
        costo: Some(380),
        ..LECHE
    };
    let sin_costo = Pedido { precio: 102, ..PAN };
    creado(base, QUIEN_A, con_costo).await;
    creado(base, QUIEN_A, sin_costo).await;
    let lineas = [(LECHE.id, 1, 455), (PAN.id, 1, 102)];
    vendida(base, QUIEN_A, &venta(0x91, &lineas, efectivo(550))).await;
    vendida(base, QUIEN_A, &venta(0x92, &lineas[1..], efectivo(100))).await;
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|efectivo|557|7|550|550|550|-|3",
            "a|92|a1|d|efectivo|102|2|100|100|100|-|4"
        ]
    );
    assert_eq!(prueba.ganancias().await, ["68", "-"]);
}

// --- CA-5: entra marcada ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_con_otro_total_o_precio_entra_marcada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    tres_productos(&prueba).await;
    let base = &prueba.base;
    // Cualquier entero vale como total declarado: solo se guarda.
    for (id, declarado) in [
        (0x91, 100),
        (0x92, 0),
        (0x93, -450),
        (0x94, i64::MIN),
        (0x95, i64::MAX),
    ] {
        let otro_total = DeVenta {
            total: Some(declarado),
            ..venta(id, &[(LECHE.id, 1, 450)], efectivo(500))
        };
        vendida(base, QUIEN_A, &otro_total).await;
        let fila = prueba.ventas().await.pop().unwrap();
        let version = id - 0x91 + 7;
        let esperada =
            format!("a|{id:x}|a1|d|efectivo|450|0|450|{declarado}|500|total_distinto|{version}");
        assert_eq!(fila, esperada);
    }

    // Más barato y más caro que en el catálogo; la otra línea va bien.
    let lineas = [(LECHE.id, 1, 50), (PAN.id, 2, 30)];
    vendida(base, QUIEN_A, &venta(0x96, &lineas, YAPE)).await;
    let mas_caro = [(PAN.id, 2, 31)];
    vendida(base, QUIEN_A, &venta(0x97, &mas_caro, YAPE)).await;
    assert_eq!(
        prueba.ventas().await[5..],
        [
            "a|96|a1|d|yape_plin|110|0|110|110|-|precio_distinto|12",
            "a|97|a1|d|yape_plin|62|0|62|62|-|precio_distinto|13"
        ]
    );
    assert_eq!(
        prueba.lineas().await[5..],
        [
            "a|96|1|11|Leche Gloria 400 g|unidad|1|50|450|50|-|-1",
            "a|96|2|22|Pan francés|unidad|2|30|30|60|-|-2",
            "a|97|1|22|Pan francés|unidad|2|31|30|62|-|-2"
        ]
    );

    // Subir después el precio no marca ni cambia lo que ya entró.
    let filas = (prueba.ventas().await, prueba.lineas().await);
    let subio = Pedido {
        precio: 500,
        edicion: Some(1),
        ..LECHE
    };
    guardar(base, QUIEN_A, subio).await;
    assert_eq!((prueba.ventas().await, prueba.lineas().await), filas);
    // La que venía en camino con el precio de antes, sí.
    vendida(base, QUIEN_A, &venta(0x98, &[(LECHE.id, 1, 450)], YAPE)).await;
    assert_eq!(marcas(&prueba).await.pop().unwrap(), "{precio_distinto}");
    let ultima = prueba.lineas().await.pop().unwrap();
    assert_eq!(
        ultima,
        "a|98|1|11|Leche Gloria 400 g|unidad|1|450|500|450|-|-1"
    );
}

/// Lo que pasó a kilo se cobra, guarda su costo por unidad y no mueve stock.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_lo_que_paso_a_kilo_se_cobra_y_no_mueve_stock(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    let con_costo = Pedido {
        stock: Some(24),
        costo: Some(380),
        ..LECHE
    };
    creado(base, QUIEN_A, con_costo).await;
    let leche = pasar_a_kilo(&prueba, QUIEN_A, LECHE).await;
    assert_eq!((leche.stock, leche.contado, leche.version), (0, false, 4));
    let filas = prueba.libro().await.len();

    // Con otro precio que el del catálogo, que ahora es de un kilo: no se comparan.
    let lineas = [(LECHE.id, 2, 460), (PAN.id, 5, 30)];
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &lineas, efectivo(1100))).await;
    assert_eq!(respuesta, [leche.clone(), movido(&pan, 41, 5)]);
    assert_eq!(
        prueba.libro().await[filas..],
        ["a|22|venta|-|unidad|-5|5|a1"]
    );
    // Sola, tampoco es motivo para rechazarla.
    let sola = venta(0x92, &[(LECHE.id, 1, 450)], YAPE);
    let respuesta = vendida(base, QUIEN_A, &sola).await;
    assert_eq!(respuesta, std::slice::from_ref(&leche));
    assert_eq!(prueba.libro().await.len(), filas + 1);
    let productos = vec![leche];
    let total = dinero(450);
    let repetida = Vendido::Repetida { total, productos };
    assert_eq!(vender(base, QUIEN_A, &sola).await, repetida);
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|efectivo|1070|0|1070|1070|1100|forma_cambiada|5",
            "a|92|a1|d|yape_plin|450|0|450|450|-|forma_cambiada|6"
        ]
    );
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|11|Leche Gloria 400 g|unidad|2|460|-|920|760|-",
            "a|91|2|22|Pan francés|unidad|5|30|30|150|-|-5",
            "a|92|1|11|Leche Gloria 400 g|unidad|1|450|-|450|380|-"
        ]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_una_venta_puede_llevar_las_cuatro_marcas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    tres_productos(&prueba).await;
    pasar_a_kilo(&prueba, QUIEN_A, LECHE).await;
    let lineas = [(LECHE.id, 1, 450), (PAN.id, 1, 25), (PAN.id, 1, 26)];
    let reloj = ahora() + 730 * DIA;
    let pedida = DeVenta {
        total: Some(1),
        hora: reloj - MINUTO,
        reloj,
        ..venta(0x91, &lineas, efectivo(1000))
    };
    vendida(&prueba.base, QUIEN_A, &pedida).await;
    // Cada una va una sola vez.
    assert_eq!(
        prueba.ventas().await,
        ["a|91|a1|d|efectivo|501|1|500|1|1000|\
          forma_cambiada,hora_corregida,precio_distinto,total_distinto|8"]
    );
}

// --- CA-6: no entra ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_con_un_producto_ajeno_o_inexistente_no_se_guarda_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_B, LECHE, 24).await;
    let foto = prueba.foto().await;
    let (bueno, ajeno, inexistente) = ((PAN.id, 1, 30), (LECHE.id, 1, 450), (0x99, 1, 30));
    for lineas in [
        &[ajeno][..],
        &[inexistente],
        &[bueno, ajeno],
        &[inexistente, bueno],
        &[bueno, bueno, ajeno, bueno],
    ] {
        let respuesta = vender(base, QUIEN_A, &venta(0x91, lineas, YAPE)).await;
        assert_eq!(respuesta, Vendido::NoExiste, "{lineas:?}");
        assert_eq!(prueba.foto().await, foto, "{lineas:?}");
    }
    // El identificador sigue libre.
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &[bueno], YAPE)).await;
    assert_eq!(respuesta, [movido(&pan, 45, 3)]);
}

/// La parte que falla no deja a las demás: ni la venta, ni sus líneas, ni el stock.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_si_falla_una_parte_no_queda_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    tres_productos(&prueba).await;
    let base = &prueba.base;
    let pedida = co_01();
    let foto = prueba.foto().await;
    for (tabla, regla) in [
        ("ventas", "false"),
        ("venta_lineas", "numero < 3"),
        ("movimientos_stock", "cambio <> -5"),
    ] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        let respuesta = intentar_vender(base, QUIEN_A, &pedida).await;
        assert!(respuesta.is_err(), "{tabla} no avisó: {respuesta:?}");
        assert_eq!(prueba.foto().await, foto, "{tabla}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    // Sin confirmar tampoco queda nada, y después entra entera.
    let mut escritura = base.escribir(A).await.unwrap();
    let respuesta = vender_en(&mut escritura, QUIEN_A, &pedida).await.unwrap();
    assert!(matches!(respuesta, Vendido::Nueva(_)), "{respuesta:?}");
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    vendida(base, QUIEN_A, &pedida).await;
}

// --- CA-7: sin stock, y varios a la vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_co_08_se_vende_sin_stock_y_luego_llega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let arroz = prueba.con_stock(QUIEN_A, ARROZ, 0).await;
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &[(ARROZ.id, 2, 560)], YAPE)).await;
    assert_eq!(respuesta, [movido(&arroz, -2, 3)]);
    assert!(respuesta[0].contado);
    // No se marca.
    assert_eq!(
        prueba.ventas().await,
        ["a|91|a1|d|yape_plin|1120|0|1120|1120|-|-|3"]
    );
    let diez = Llego {
        id: 0x71,
        producto: ARROZ.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: None,
    };
    let respuesta = recibir(base, QUIEN_A, diez).await;
    assert_eq!(respuesta, Movido::Nuevo(movido(&arroz, 8, 4)));
}

/// Dos celulares venden la última gaseosa, y la acaban de cobrar: mientras una espera a la otra
/// pasa el tiempo, y ninguna puede quedar en el futuro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_dos_celulares_venden_la_ultima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let gaseosa = prueba.con_stock(QUIEN_A, GASEOSA, 1).await;
    let pedidos = [(QUIEN_A, 0x91), (DESDE_OTRO, 0x92)].map(|(quien, id)| {
        let recien = venta(id, &[(GASEOSA.id, 1, 300)], YAPE);
        let hora = recien.reloj;
        (quien, DeVenta { hora, ..recien })
    });
    let respuestas = en_ese_orden(&prueba, A, pedidos, |base, (quien, pedida)| async move {
        vender(&base, quien, &pedida).await
    })
    .await;
    assert_eq!(
        respuestas,
        [
            Vendido::Nueva(vec![movido(&gaseosa, 0, 3)]),
            Vendido::Nueva(vec![movido(&gaseosa, -1, 4)])
        ]
    );
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|yape_plin|300|0|300|300|-|-|3",
            "a|92|a1|e|yape_plin|300|0|300|300|-|-|4"
        ]
    );
}

/// Un pedido cualquiera sobre el pan, para cruzarlo con una venta.
#[derive(Clone, Debug)]
enum Hace {
    Vende(DeVenta),
    Recibe(Llego),
    Corrige(Cuenta),
    PasaAKilo,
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
        Hace::PasaAKilo => {
            let al_peso = Pedido {
                por_kilo: true,
                edicion: Some(1),
                ..PAN
            };
            Contesta::Producto(guardar(&base, quien, al_peso).await)
        }
    }
}

/// Se venden 2 panes.
fn dos_panes() -> Hace {
    Hace::Vende(venta(0x91, &[(PAN.id, 2, 30)], YAPE))
}

/// Corregir de 46 a 40 mientras se venden 2. En la bodega A gana la venta y en B la corrección.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_corregir_mientras_se_vende_no_pierde_la_venta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let de_a = prueba.con_stock(QUIEN_A, PAN, 46).await;
    let de_b = prueba.con_stock(QUIEN_B, PAN, 46).await;
    let corrige = Hace::Corrige(Cuenta {
        id: 0x81,
        producto: PAN.id,
        por_kilo: false,
        habia: 46,
        hay: 40,
        motivo: Motivo::Conteo,
    });
    let pedidos = [dos_panes(), corrige.clone()].map(|que| (QUIEN_A, que));
    let respuestas = en_ese_orden(&prueba, A, pedidos, hacer).await;
    let quedan = movido(&de_a, 44, 3);
    assert_eq!(
        respuestas,
        [
            Contesta::Venta(Vendido::Nueva(vec![quedan.clone()])),
            Contesta::Stock(Movido::StockCambiado(quedan))
        ]
    );
    let pedidos = [corrige, dos_panes()].map(|que| (QUIEN_B, que));
    let respuestas = en_ese_orden(&prueba, B, pedidos, hacer).await;
    assert_eq!(
        respuestas,
        [
            Contesta::Stock(Movido::Nuevo(movido(&de_b, 40, 3))),
            Contesta::Venta(Vendido::Nueva(vec![movido(&de_b, 38, 4)]))
        ]
    );
}

/// Pasar a kilo mientras se venden 2: en A gana la venta y en B el cambio.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_pasar_a_kilo_mientras_se_vende(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let de_a = prueba.con_stock(QUIEN_A, PAN, 46).await;
    let de_b = prueba.con_stock(QUIEN_B, PAN, 46).await;
    let kilo = |producto: &Producto, version| Producto {
        por_kilo: true,
        contado: false,
        edicion: 2,
        ..movido(producto, 0, version)
    };
    let pedidos = [dos_panes(), Hace::PasaAKilo].map(|que| (QUIEN_A, que));
    let respuestas = en_ese_orden(&prueba, A, pedidos, hacer).await;
    assert_eq!(
        respuestas,
        [
            Contesta::Venta(Vendido::Nueva(vec![movido(&de_a, 44, 3)])),
            Contesta::Producto(Guardado::Editado(kilo(&de_a, 4)))
        ]
    );
    let pedidos = [Hace::PasaAKilo, dos_panes()].map(|que| (QUIEN_B, que));
    let respuestas = en_ese_orden(&prueba, B, pedidos, hacer).await;
    assert_eq!(
        respuestas,
        [
            Contesta::Producto(Guardado::Editado(kilo(&de_b, 3))),
            Contesta::Venta(Vendido::Nueva(vec![kilo(&de_b, 3)]))
        ]
    );
    assert_eq!(
        prueba.ventas().await,
        [
            "a|91|a1|d|yape_plin|60|0|60|60|-|-|3",
            "b|91|b1|d|yape_plin|60|0|60|60|-|forma_cambiada|4"
        ]
    );
}

// --- CA-8: la hora ---

/// La tabla «Hora», y el límite de 5 minutos por los dos lados.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_la_hora_sale_de_lo_que_paso_y_no_del_reloj_del_celular(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    let medio = MINUTO / 2;
    // Cuánto va adelantado el celular al vender y al enviar, cuánto hace que se vendió, y cuánto
    // hace para el servidor.
    let casos = [
        ("bien", 0, 0, 10 * MINUTO, 10 * MINUTO, false),
        ("recién", 0, 0, 0, 0, false),
        (
            "dos años",
            730 * DIA,
            730 * DIA,
            10 * MINUTO,
            10 * MINUTO,
            true,
        ),
        (
            "atrasado",
            -730 * DIA,
            -730 * DIA,
            10 * MINUTO,
            10 * MINUTO,
            true,
        ),
        ("corregido", 730 * DIA, 0, 10 * MINUTO, 0, true),
        ("dos días sin internet", 0, 0, 2 * DIA, 2 * DIA, false),
        // Hasta 5 minutos vale la hora del celular, tal cual.
        (
            "4:30 adelantado",
            9 * medio,
            9 * medio,
            DIA,
            DIA - 9 * medio,
            false,
        ),
        ("5:30 adelantado", 11 * medio, 11 * medio, DIA, DIA, true),
        (
            "4:30 atrasado",
            -9 * medio,
            -9 * medio,
            DIA,
            DIA + 9 * medio,
            false,
        ),
        ("5:30 atrasado", -11 * medio, -11 * medio, DIA, DIA, true),
        ("29 días", 0, 0, 29 * DIA, 29 * DIA, false),
        // La bodega se creó hace 30.
        ("40 días", 0, 0, 40 * DIA, 30 * DIA, true),
    ];
    let mut enviadas = Vec::new();
    for (id, (que, al_vender, al_enviar, hace, _, _)) in (0x91..).zip(casos) {
        let ahora = ahora();
        let pedida = DeVenta {
            hora: ahora + al_vender - hace,
            reloj: ahora + al_enviar,
            ..venta(id, &[(PAN.id, 1, 30)], YAPE)
        };
        let vendido = intentar_vender(base, QUIEN_A, &pedida).await;
        assert!(
            matches!(vendido, Ok(Vendido::Nueva(_))),
            "{que}: {vendido:?}"
        );
        enviadas.push(format!("{} {}", pedida.hora, pedida.reloj));
    }
    let hace = "round(extract(epoch FROM v.recibida_en - v.hora) * 1000)::bigint";
    let quedaron = prueba.de_las_ventas(A, hace).await;
    let marcas = marcas(&prueba).await;
    assert_eq!(quedaron.len(), casos.len());
    for (n, (que, _, _, _, esperado, marcada)) in casos.into_iter().enumerate() {
        let hace: i64 = quedaron[n].parse().unwrap();
        // Unos segundos de margen: lo que tarde el servidor entre una cosa y otra.
        assert!((hace - esperado).abs() <= 5_000, "{que}: {hace}");
        assert!(hace >= 0, "{que}: quedó en el futuro");
        let esperada = if marcada { "{hora_corregida}" } else { "{}" };
        assert_eq!(marcas[n], esperada, "{que}");
    }
    // Sin marca, es la del celular: la persona ve la misma en todos lados.
    let igual = "(v.hora = v.hora_celular) = (v.marcas = '{}')";
    assert_eq!(
        prueba.de_las_ventas(A, igual).await,
        ["true"; 12],
        "{enviadas:?}"
    );
    // Las dos del celular quedan tal como llegaron.
    let del_celular = "round(extract(epoch FROM v.hora_celular) * 1000)::bigint || ' ' ||
                       round(extract(epoch FROM v.reloj_celular) * 1000)::bigint";
    assert_eq!(prueba.de_las_ventas(A, del_celular).await, enviadas);
    // Y nunca antes de que se creara la bodega.
    let antes = "v.hora = b.creada_en";
    assert_eq!(prueba.de_las_ventas(A, antes).await.pop().unwrap(), "true");
}

/// Los números más lejanos que acepta el contrato: se guardan, y repetirlos es repetir.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_las_horas_imposibles_no_rompen_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    const ULTIMA: i64 = 253_402_300_799_999;
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let pan = creado(base, QUIEN_A, PAN).await;
    let casos = [
        (0, 0, "ahora"),
        (ULTIMA, ULTIMA, "ahora"),
        (ULTIMA, 0, "ahora"),
        (0, ULTIMA, "al crearse"),
    ];
    for (n, (hora, reloj, queda)) in (1..).zip(casos) {
        let pedida = DeVenta {
            hora,
            reloj,
            ..venta(0x90 + n, &[(PAN.id, 1, 30)], YAPE)
        };
        let vendidos = i64::try_from(n).unwrap();
        let productos = vec![movido(&pan, -vendidos, vendidos + 1)];
        let respuesta = intentar_vender(base, QUIEN_A, &pedida).await.unwrap();
        assert_eq!(respuesta, Vendido::Nueva(productos.clone()));
        let total = dinero(30);
        let repetida = Vendido::Repetida { total, productos };
        assert_eq!(vender(base, QUIEN_A, &pedida).await, repetida);
        let guardada = "concat_ws(' ', round(extract(epoch FROM v.hora_celular) * 1000)::bigint,
                                  round(extract(epoch FROM v.reloj_celular) * 1000)::bigint,
                                  CASE WHEN v.hora = b.creada_en THEN 'al crearse'
                                       WHEN v.recibida_en - v.hora < interval '5 seconds'
                                       THEN 'ahora' END,
                                  v.marcas)";
        assert_eq!(
            prueba.de_las_ventas(A, guardada).await.pop().unwrap(),
            format!("{hora} {reloj} {queda} {{hora_corregida}}")
        );
    }
}

/// El día es el de Lima: cambia a las 05:00 UTC.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_dia_es_el_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    // La última medianoche de Lima, y un minuto antes.
    let ahora = ahora();
    let medianoche = (ahora - 5 * 60 * MINUTO) / DIA * DIA + 5 * 60 * MINUTO;
    for (id, hora) in [(0x91, medianoche - MINUTO), (0x92, medianoche)] {
        let pedida = DeVenta {
            hora,
            reloj: ahora,
            ..venta(id, &[(PAN.id, 1, 30)], YAPE)
        };
        vendida(base, QUIEN_A, &pedida).await;
    }
    // A esa hora, en UTC ya es el mismo día que en Lima.
    let hoy = format!("SELECT (to_timestamp({medianoche} / 1000) AT TIME ZONE 'UTC')::date::text");
    let ayer = format!("SELECT (({hoy})::date - 1)::text");
    let dias = [prueba.texto(&ayer).await, prueba.texto(&hoy).await];
    assert_eq!(prueba.de_las_ventas(A, "v.dia").await, dias);

    // Y al microsegundo, sin depender de cuándo corre la prueba.
    for (hora, dia) in [
        ("2026-11-23 04:59:59+00", "2026-11-22"),
        ("2026-11-23 04:59:59.999999+00", "2026-11-22"),
        ("2026-11-23 05:00:00+00", "2026-11-23"),
    ] {
        prueba
            .sql(&format!(
                "UPDATE ventas SET hora = '{hora}', hora_celular = '{hora}'"
            ))
            .await;
        assert_eq!(prueba.de_las_ventas(A, "v.dia").await, [dia, dia], "{hora}");
    }
}

// --- CA-9: siempre cuadra ---

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// Cada descuadre hace fallar la prueba al soltar `Prueba`, y dice de qué venta es.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cada_descuadre_de_una_venta_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    prueba.con_stock(QUIEN_B, LECHE, 24).await;
    prueba.con_stock(QUIEN_B, PAN, 46).await;
    let leche = pasar_a_kilo(&prueba, QUIEN_B, LECHE).await;
    assert_eq!((leche.stock, leche.contado), (0, false));
    // La 91 lleva dos líneas de 2 panes; la 92, una leche que ya es por kilo y no movió nada. Se
    // siembran a mano y no con `vender`: aquí se prueba la comprobación.
    let panes = (PAN.id, 2, 30);
    prueba
        .sembrar_venta(QUIEN_B, Some(0x91), &[panes, panes])
        .await;
    prueba
        .sembrar_venta(QUIEN_B, Some(0x92), &[(LECHE.id, 1, 450)])
        .await;
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);

    let guardar = "CREATE SCHEMA copia;
         CREATE TABLE copia.ventas AS SELECT * FROM ventas;
         CREATE TABLE copia.venta_lineas AS SELECT * FROM venta_lineas;
         CREATE TABLE copia.movimientos AS SELECT * FROM movimientos_stock";
    prueba.sql(guardar).await;
    let la_91 = "id = '00000000-0000-0000-0000-000000000091'";
    let la_92 = "id = '00000000-0000-0000-0000-000000000092'";
    let marcar =
        |cual: &str, marcas: &str| format!("UPDATE ventas SET marcas = '{marcas}' WHERE {cual}");
    let de_linea = |cambio: &str| format!("UPDATE venta_lineas SET {cambio} WHERE numero = 2");
    let del_libro = |cambio: &str| {
        format!(
            "UPDATE movimientos_stock SET {cambio}
              WHERE id = (SELECT movimiento_id FROM venta_lineas WHERE numero = 2)"
        )
    };
    for (caso, sembrar, dice) in [
        (
            "sin líneas",
            format!("DELETE FROM venta_lineas WHERE venta_{la_92}"),
            "b|92: no tiene líneas",
        ),
        (
            "falta la 2",
            de_linea("numero = 3"),
            "b|91: sus líneas son {1,3}",
        ),
        (
            "empieza en 2",
            format!("UPDATE venta_lineas SET numero = 2 WHERE venta_{la_92}"),
            "b|92: sus líneas son {2}",
        ),
        (
            "no suman el monto",
            format!(
                "UPDATE ventas SET monto_exacto = 130, total = 130, total_declarado = 130 WHERE {la_91}"
            ),
            "b|91: sus líneas suman 120 y dice 130",
        ),
        (
            "el movimiento es de otro tipo",
            del_libro(
                "tipo = 'anulacion', anula = (SELECT movimiento_id FROM venta_lineas
                                               WHERE numero = 1 AND movimiento_id IS NOT NULL)",
            ),
            "b|91: la línea 2, de 2 de 22, tiene el movimiento anulacion de -2 de 22, por kilo f",
        ),
        (
            "la línea es de otro producto",
            de_linea("producto_id = '00000000-0000-0000-0000-000000000011'"),
            "b|91: la línea 2, de 2 de 11, tiene el movimiento venta de -2 de 22, por kilo f",
        ),
        (
            "la línea dice menos de lo que salió",
            de_linea("cantidad = 1, precio = 60, precio_catalogo = 60"),
            "b|91: la línea 2, de 1 de 22, tiene el movimiento venta de -2 de 22, por kilo f",
        ),
        (
            "el movimiento suma en vez de restar",
            del_libro("cambio = 2"),
            "b|91: la línea 2, de 2 de 22, tiene el movimiento venta de 2 de 22, por kilo f",
        ),
        (
            "el movimiento va en gramos",
            del_libro("por_kilo = true"),
            "b|91: la línea 2, de 2 de 22, tiene el movimiento venta de -2 de 22, por kilo t",
        ),
        (
            "un movimiento sin línea",
            de_linea("movimiento_id = NULL"),
            "b|-: el movimiento venta de -2 de 22 no es de ninguna línea",
        ),
        (
            "una línea que no movió nada, sin su marca",
            marcar(la_92, "{}"),
            "b|92: lleva las marcas {} y le tocan {forma_cambiada}",
        ),
        (
            "dice que cambió la forma y todas movieron",
            marcar(la_91, "{forma_cambiada}"),
            "b|91: lleva las marcas {forma_cambiada} y le tocan {}",
        ),
        (
            "la misma marca dos veces",
            marcar(la_92, "{forma_cambiada,forma_cambiada}"),
            "b|92: lleva las marcas {forma_cambiada,forma_cambiada} y le tocan {forma_cambiada}",
        ),
        (
            "otro total, sin su marca",
            format!("UPDATE ventas SET total_declarado = 100 WHERE {la_91}"),
            "b|91: lleva las marcas {} y le tocan {total_distinto}",
        ),
        (
            "otro total que no hay",
            marcar(la_91, "{total_distinto}"),
            "b|91: lleva las marcas {total_distinto} y le tocan {}",
        ),
        (
            "otro precio, sin su marca",
            de_linea("precio_catalogo = 31"),
            "b|91: lleva las marcas {} y le tocan {precio_distinto}",
        ),
        (
            "otro precio que no hay",
            marcar(la_91, "{precio_distinto}"),
            "b|91: lleva las marcas {precio_distinto} y le tocan {}",
        ),
        (
            "otra hora, sin su marca",
            format!(
                "UPDATE ventas SET hora_celular = hora + interval '5 minutes 1 second' WHERE {la_91}"
            ),
            "b|91: lleva las marcas {} y le tocan {hora_corregida}",
        ),
        (
            "otra hora que no hay",
            format!(
                "UPDATE ventas SET hora_celular = hora - interval '5 minutes',
                        marcas = '{{hora_corregida}}' WHERE {la_91}"
            ),
            "b|91: lleva las marcas {hora_corregida} y le tocan {}",
        ),
        (
            "movió el stock y no dice el precio del catálogo",
            de_linea("precio_catalogo = NULL"),
            "b|91: la línea 2 lleva el precio del catálogo o el movimiento, pero no los dos",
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
                "UPDATE ventas v SET marcas = c.marcas, monto_exacto = c.monto_exacto,
                        total = c.total, total_declarado = c.total_declarado,
                        hora_celular = c.hora_celular
                   FROM copia.ventas c WHERE c.id = v.id;
                 UPDATE movimientos_stock m SET tipo = c.tipo, por_kilo = c.por_kilo,
                        cambio = c.cambio, anula = c.anula
                   FROM copia.movimientos c WHERE c.id = m.id;
                 DELETE FROM venta_lineas;
                 INSERT INTO venta_lineas SELECT * FROM copia.venta_lineas",
            )
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{caso}");
    }

    // Una prueba que ya venía fallando dice por qué, y no que además hay un descuadre.
    prueba.sql(&marcar(la_91, "{total_distinto}")).await;
    let otra = preparar(conexion);
    let fallo = fallo_de(|| {
        let _prueba = otra;
        panic!("el fallo de verdad");
    });
    assert_eq!(fallo.as_deref(), Some("el fallo de verdad"));
    prueba.sql(&marcar(la_91, "{}")).await;
}

/// «Lo demás lo impide la base»: ni `mb_tienda` puede guardar una venta que no cierra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_la_base_rechaza_una_venta_que_no_cierra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const VENTAS: &[&str] = &[
        "bodega_id",
        "id",
        "usuario_id",
        "dispositivo",
        "medio",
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
    const LINEAS: &[&str] = &[
        "bodega_id",
        "venta_id",
        "numero",
        "producto_id",
        "nombre",
        "modo",
        "cantidad",
        "precio",
        "precio_catalogo",
        "importe",
        "costo",
        "movimiento_id",
    ];
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.vender(QUIEN_A, PAN, 2).await;
    let foto = prueba.foto().await;
    let mut tienda = prueba.directa("mb_tienda").await;
    // Una copia de la venta de 60 céntimos con Yape, o de su línea, con algo cambiado. Sin cambiar
    // nada más que la clave, entra: lo que se rechaza es el cambio.
    let clave = ("id", "gen_random_uuid()");
    let numero = ("numero", "2");
    let suelta = ("movimiento_id", "NULL");
    for (que, tabla, cambios, codigo) in [
        ("igual", "ventas", &[clave][..], None),
        ("la misma", "ventas", &[], Some("23505")),
        ("total", "ventas", &[clave, ("total", "61")], Some("23514")),
        (
            "redondeo con Yape",
            "ventas",
            &[clave, ("redondeo", "1"), ("total", "59")],
            Some("23514"),
        ),
        (
            "efectivo que no baja a la decena",
            "ventas",
            &[
                clave,
                ("medio", "'efectivo'"),
                ("paga_con", "67"),
                ("monto_exacto", "67"),
                ("total", "67"),
            ],
            Some("23514"),
        ),
        (
            "efectivo bien redondeado",
            "ventas",
            &[
                clave,
                ("medio", "'efectivo'"),
                ("paga_con", "67"),
                ("monto_exacto", "67"),
                ("redondeo", "7"),
            ],
            None,
        ),
        (
            "efectivo sin con cuánto",
            "ventas",
            &[clave, ("medio", "'efectivo'")],
            Some("23514"),
        ),
        (
            "Yape con cuánto",
            "ventas",
            &[clave, ("paga_con", "60")],
            Some("23514"),
        ),
        (
            "paga con 0",
            "ventas",
            &[clave, ("medio", "'efectivo'"), ("paga_con", "0")],
            Some("23514"),
        ),
        (
            "fiado",
            "ventas",
            &[clave, ("medio", "'fiado'")],
            Some("23514"),
        ),
        (
            "en cero",
            "ventas",
            &[clave, ("monto_exacto", "0"), ("total", "0")],
            Some("23514"),
        ),
        (
            "sobre el tope",
            "ventas",
            &[clave, ("monto_exacto", "100000000"), ("total", "100000000")],
            Some("23514"),
        ),
        (
            "del futuro",
            "ventas",
            &[clave, ("hora", "now() + interval '1 second'")],
            Some("23514"),
        ),
        (
            "marca inventada",
            "ventas",
            &[clave, ("marcas", "ARRAY['regalo']")],
            Some("23514"),
        ),
        ("línea igual", "venta_lineas", &[numero, suelta], None),
        ("la misma línea", "venta_lineas", &[suelta], Some("23505")),
        // El movimiento ya es de otra línea.
        ("mismo movimiento", "venta_lineas", &[numero], Some("23505")),
        (
            "línea 0",
            "venta_lineas",
            &[("numero", "0"), suelta],
            Some("23514"),
        ),
        (
            "línea 200",
            "venta_lineas",
            &[("numero", "200"), suelta],
            None,
        ),
        (
            "línea 201",
            "venta_lineas",
            &[("numero", "201"), suelta],
            Some("23514"),
        ),
        (
            "importe",
            "venta_lineas",
            &[numero, suelta, ("importe", "61")],
            Some("23514"),
        ),
        (
            "cantidad 0",
            "venta_lineas",
            &[numero, suelta, ("cantidad", "0"), ("importe", "0")],
            Some("23514"),
        ),
        (
            "cantidad 10 000",
            "venta_lineas",
            &[numero, suelta, ("cantidad", "10000"), ("importe", "300000")],
            Some("23514"),
        ),
        (
            "precio 0",
            "venta_lineas",
            &[numero, suelta, ("precio", "0"), ("importe", "0")],
            Some("23514"),
        ),
        (
            "costo negativo",
            "venta_lineas",
            &[numero, suelta, ("costo", "-1")],
            Some("23514"),
        ),
        (
            "por peso",
            "venta_lineas",
            &[numero, suelta, ("modo", "'peso'")],
            Some("23514"),
        ),
    ] {
        let columnas = if tabla == "ventas" { VENTAS } else { LINEAS };
        let valores: Vec<&str> = columnas
            .iter()
            .map(|c| {
                cambios
                    .iter()
                    .find(|(de, _)| de == c)
                    .map_or(*c, |(_, v)| *v)
            })
            .collect();
        let orden = format!(
            "INSERT INTO {tabla} ({}) SELECT {} FROM {tabla}",
            columnas.join(", "),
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
    assert_eq!(prueba.foto().await, foto);
}

// --- CA-10 y CA-12: quién vende, y lo que vender no toca ---

/// Un vendedor vende como el dueño, y después nadie puede cambiar lo que hizo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_un_vendedor_vende_y_queda_su_nombre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let vendedor = Uuid::from_u128(0xA2);
    prueba
        .sembrar_persona(A, vendedor, "900480319", "vendedor")
        .await;
    let quien = Quien {
        usuario: vendedor,
        ..DESDE_OTRO
    };
    let con_costo = Pedido {
        stock: Some(46),
        costo: Some(20),
        ..PAN
    };
    let pan = creado(&prueba.base, QUIEN_A, con_costo).await;
    // A S/ 0.10 un pan de S/ 0.30: entra, con su autor y su marca.
    let pedida = venta(0x91, &[(PAN.id, 5, 10)], YAPE);
    let respuesta = vendida(&prueba.base, quien, &pedida).await;
    assert_eq!(respuesta, [movido(&pan, 41, 2)]);
    assert_eq!(
        prueba.ventas().await,
        ["a|91|a2|e|yape_plin|50|0|50|50|-|precio_distinto|2"]
    );
    assert_eq!(
        prueba.lineas().await,
        ["a|91|1|22|Pan francés|unidad|5|10|30|50|100|-5"]
    );
    assert_eq!(
        prueba.libro().await.pop().unwrap(),
        "a|22|venta|-|unidad|-5|2|a2"
    );
    for orden in [
        "UPDATE ventas SET usuario_id = usuario_id",
        "UPDATE venta_lineas SET precio = 30",
        "DELETE FROM venta_lineas",
        "DELETE FROM ventas",
    ] {
        let resultado = sqlx::query(orden).execute(&prueba.tienda).await;
        assert!(sin_permiso(resultado), "{orden}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_vender_solo_mueve_el_stock_y_llega_a_los_demas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    // La gaseosa, editada y sin contar.
    creado(base, QUIEN_A, GASEOSA).await;
    let editada = Pedido {
        precio: 320,
        edicion: Some(1),
        ..GASEOSA
    };
    let Guardado::Editado(gaseosa) = guardar(base, QUIEN_A, editada).await else {
        panic!("no se editó");
    };
    assert_eq!((gaseosa.version, gaseosa.edicion), (4, 2));
    creado(base, QUIEN_A, ARROZ).await;
    let bitacora = prueba.bitacora().await;
    let lineas = [(GASEOSA.id, 2, 300), (PAN.id, 1, 30)];
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let quedan = [movido(&gaseosa, -2, 6), movido(&pan, 45, 6)];
    assert_eq!(respuesta, quedan);
    assert!(!quedan[0].contado);
    // Quien tenía todo hasta la 5 recibe los dos, y nada más.
    let (mut bajados, hay_mas) = bajar(base, A, 5).await;
    bajados.sort_by_key(|p| std::cmp::Reverse(p.id));
    assert_eq!((bajados, hay_mas), (quedan.to_vec(), false));
    assert_eq!(prueba.bitacora().await, bitacora);
}

// --- CA-31: lo que llega a uno sin contar y bajo cero ---

/// 50 panes por S/ 10.00.
const CINCUENTA: Llego = Llego {
    id: 0x71,
    producto: PAN.id,
    por_kilo: false,
    cantidad: 50,
    precio: None,
    compra: Some((Some(1000), None)),
};

/// El pan de A, sin contar y con `stock`.
async fn sin_contar_con(prueba: &Prueba, stock: i64) -> Producto {
    let pan = creado(&prueba.base, QUIEN_A, PAN).await;
    let vendidos = venta(0x90, &[(PAN.id, -stock, 30)], YAPE);
    let respuesta = vendida(&prueba.base, QUIEN_A, &vendidos).await;
    assert_eq!(respuesta, [movido(&pan, stock, pan.version + 1)]);
    respuesta.into_iter().next().unwrap()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_31_sin_contar_y_bajo_cero_parte_de_0(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let pan = sin_contar_con(&prueba, -14).await;
    // Sin confirmar no queda ni la corrección.
    let foto = prueba.foto().await;
    let mut escritura = base.escribir(A).await.unwrap();
    let ahora = contado(movido(&pan, 0, 3), 50);
    let respuesta = recibir_en(&mut escritura, QUIEN_A, CINCUENTA).await;
    assert_eq!(respuesta.unwrap(), Movido::Nuevo(ahora.clone()));
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);

    let respuesta = recibir(base, QUIEN_A, CINCUENTA).await;
    assert_eq!(respuesta, Movido::Nuevo(ahora.clone()));
    assert_eq!(
        prueba.libro().await,
        [
            "a|22|venta|-|unidad|-14|2|a1",
            "a|22|correccion|al_recibir|unidad|14|3|a1",
            "a|22|llegada|-|unidad|50|3|a1"
        ]
    );
    // En la bitácora, una sola fila; el costo sale de los 50 que llegaron.
    assert_eq!(
        prueba.anotado().await,
        ["a|a1|d|mercaderia_recibida|22|-|50"]
    );
    assert_eq!(prueba.compras().await, ["a|71|-|1000"]);
    assert_eq!(prueba.costos().await, ["a|22|1000|50|unidad|3|a1"]);
    assert_eq!(prueba.contadores(A).await, "3 1");

    // Otra vez no agrega ninguna de las dos, y con otra cantidad tampoco.
    let foto = prueba.foto().await;
    let respuesta = recibir(base, DESDE_OTRO, CINCUENTA).await;
    assert_eq!(respuesta, Movido::Repetido(ahora.clone()));
    let otra = Llego {
        cantidad: 64,
        ..CINCUENTA
    };
    let respuesta = recibir(base, QUIEN_A, otra).await;
    assert_eq!(respuesta, Movido::YaGuardado(ahora.clone()));
    assert_eq!(prueba.foto().await, foto);

    // Ya está contado: una venta de antes que llega después resta como cualquiera.
    vendida(base, QUIEN_A, &venta(0x92, &[(PAN.id, 52, 30)], YAPE)).await;
    let segunda = Llego {
        id: 0x72,
        cantidad: 10,
        ..CINCUENTA
    };
    let respuesta = recibir(base, QUIEN_A, segunda).await;
    assert_eq!(respuesta, Movido::Nuevo(movido(&ahora, 8, 5)));
}

/// Una venta de `cantidad` a S/ 0.30, por unidad o por kilo: 500 g son S/ 0.15.
async fn vende_sin_contar(prueba: &Prueba, pedido: Pedido, cantidad: i64) {
    let linea = if pedido.por_kilo {
        assert_eq!((cantidad, pedido.precio), (500, 30));
        peso(pedido.id, 500, 30, 15)
    } else {
        (pedido.id, cantidad, pedido.precio).vendida()
    };
    prueba.sembrar_venta(QUIEN_A, None, &[linea]).await;
}

/// La tabla «Al recibir», sus límites y lo que se vende por kilo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_31_solo_se_corrige_sin_contar_y_bajo_cero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for (id, por_kilo, se_conto, antes, cantidad, correccion, queda_en) in [
        (0x31, false, false, -14, 50, Some(14), 50),
        (0x32, false, false, -1, 1, Some(1), 1),
        (0x33, false, false, 0, 50, None, 50),
        (0x34, false, false, 3, 50, None, 53),
        (0x35, false, true, -2, 10, None, 8),
        (0x36, true, false, -500, 2000, Some(500), 2000),
        (0x37, true, true, -500, 2000, None, 1500),
    ] {
        let pedido = Pedido {
            id,
            por_kilo,
            ..PAN
        };
        let producto = if se_conto {
            prueba.con_stock(QUIEN_A, pedido, 0).await
        } else {
            creado(base, QUIEN_A, pedido).await
        };
        // Lo de antes viene de una venta o, hacia arriba, de un cambio de forma: ninguno lo cuenta.
        if antes < 0 {
            vende_sin_contar(&prueba, pedido, -antes).await;
        } else if antes > 0 {
            let sin_decir = ("correccion", Some("cambio_de_forma"));
            let movida = prueba.mover(QUIEN_A, id, sin_decir, por_kilo, antes).await;
            movida.unwrap();
        }
        let filas = prueba.libro().await.len();
        let llego = Llego {
            id: id + 0x40,
            producto: id,
            por_kilo,
            cantidad,
            precio: Some(35),
            compra: None,
        };
        let respuesta = recibir(base, QUIEN_A, llego).await;
        let Movido::Nuevo(ahora) = respuesta else {
            panic!("{id:x}: {respuesta:?}");
        };
        let version = producto.version + 1 + i64::from(antes != 0);
        let esperado = Producto {
            precio: 35,
            edicion: 2,
            ..contado(movido(&producto, 0, version), queda_en)
        };
        assert_eq!(ahora, esperado, "{id:x}");
        let forma = if por_kilo { "kilo" } else { "unidad" };
        let mut esperadas: Vec<String> = correccion
            .iter()
            .map(|c| format!("a|{id:x}|correccion|al_recibir|{forma}|{c}|{version}|a1"))
            .collect();
        esperadas.push(format!(
            "a|{id:x}|llegada|-|{forma}|{cantidad}|{version}|a1"
        ));
        let mut nuevas = prueba.libro().await[filas..].to_vec();
        nuevas.sort();
        assert_eq!(nuevas, esperadas, "{id:x}");
        let mut anotadas = prueba.anotado().await;
        anotadas.retain(|fila| fila.contains(&format!("|{id:x}|")));
        let habia = if se_conto {
            antes.to_string()
        } else {
            "-".to_owned()
        };
        assert_eq!(
            anotadas,
            [
                format!("a|a1|d|mercaderia_recibida|{id:x}|{habia}|{queda_en}"),
                format!("a|a1|d|precio_cambiado|{id:x}|30|35")
            ],
            "{id:x}"
        );
    }

    // Con la forma vieja no se mueve nada, tampoco la corrección.
    let papa = Pedido {
        id: 0x38,
        por_kilo: true,
        ..PAN
    };
    let creada = creado(base, QUIEN_A, papa).await;
    vende_sin_contar(&prueba, papa, 500).await;
    let foto = prueba.foto().await;
    let en_unidades = Llego {
        id: 0x79,
        producto: papa.id,
        ..CINCUENTA
    };
    let respuesta = recibir(base, QUIEN_A, en_unidades).await;
    let igual = Producto {
        stock: -500,
        ..queda(papa, &creada.codigo, creada.version + 1, 1)
    };
    assert_eq!(respuesta, Movido::FormaCambiada(igual));
    assert_eq!(prueba.foto().await, foto);
}

/// Una venta de 2 a la vez: si pasa primero la venta quedan 50, y si no, 48.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_31_vender_mientras_se_recibe(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let mut panes = Vec::new();
    for quien in [QUIEN_A, QUIEN_B] {
        let pan = creado(&prueba.base, quien, PAN).await;
        prueba.vender(quien, PAN, 14).await;
        panes.push(pan);
    }
    let recibe = || Hace::Recibe(CINCUENTA);
    let pedidos = [dos_panes(), recibe()].map(|que| (QUIEN_A, que));
    let respuestas = en_ese_orden(&prueba, A, pedidos, hacer).await;
    assert_eq!(
        respuestas,
        [
            Contesta::Venta(Vendido::Nueva(vec![movido(&panes[0], -16, 3)])),
            Contesta::Stock(Movido::Nuevo(contado(movido(&panes[0], 0, 4), 50)))
        ]
    );
    let pedidos = [recibe(), dos_panes()].map(|que| (QUIEN_B, que));
    let respuestas = en_ese_orden(&prueba, B, pedidos, hacer).await;
    assert_eq!(
        respuestas,
        [
            Contesta::Stock(Movido::Nuevo(contado(movido(&panes[1], 0, 3), 50))),
            Contesta::Venta(Vendido::Nueva(vec![contado(movido(&panes[1], 0, 4), 48)]))
        ]
    );
    let correcciones: Vec<String> = prueba
        .libro()
        .await
        .into_iter()
        .filter(|fila| fila.contains("|al_recibir|"))
        .collect();
    assert_eq!(
        correcciones,
        [
            "a|22|correccion|al_recibir|unidad|16|4|a1",
            "b|22|correccion|al_recibir|unidad|14|3|b1"
        ]
    );
}

/// Recibir, vender y repetir todo a la vez: pase quien pase primero, cada cosa ocurre una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_31_recibir_vender_y_repetir_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    prueba.vender(QUIEN_A, PAN, 14).await;
    let vende = dos_panes();
    let mut pedidos = Vec::new();
    for quien in [QUIEN_A, DESDE_OTRO, QUIEN_A] {
        pedidos.push((quien, Hace::Recibe(CINCUENTA)));
        pedidos.push((quien, vende.clone()));
    }
    let respuestas = a_la_vez(&prueba, A, pedidos, hacer).await;
    let cuantas = |cual: fn(&Contesta) -> bool| respuestas.iter().filter(|r| cual(r)).count();
    assert_eq!(
        [
            cuantas(|r| matches!(r, Contesta::Stock(Movido::Nuevo(_)))),
            cuantas(|r| matches!(r, Contesta::Stock(Movido::Repetido(_)))),
            cuantas(|r| matches!(r, Contesta::Venta(Vendido::Nueva(_)))),
            cuantas(|r| matches!(r, Contesta::Venta(Vendido::Repetida { .. }))),
        ],
        [1, 2, 1, 2],
        "{respuestas:?}"
    );
    let (productos, _) = bajar(&prueba.base, A, 0).await;
    let libro = prueba.libro().await;
    let correccion = |cambio: i64, version: i64| {
        format!("a|22|correccion|al_recibir|unidad|{cambio}|{version}|a1")
    };
    // Con la venta antes que la llegada, o después.
    let esperado = match productos[0].stock {
        50 => correccion(16, 4),
        48 => correccion(14, 3),
        otro => panic!("quedaron {otro}: {libro:?}"),
    };
    let correcciones: Vec<&String> = libro.iter().filter(|f| f.contains("al_recibir")).collect();
    // Quién recibió es lo de menos: los dos celulares son del mismo dueño.
    assert_eq!(correcciones, [&esperado]);
    assert_eq!(libro.len(), 4);
    assert_eq!(prueba.contadores(A).await, "4 1");
}
