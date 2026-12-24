//! Spec 009: anular una venta, contra PostgreSQL (CA-1 a CA-3 y CA-10 a CA-12). Los montos y los
//! gramos están escritos a mano, y lo que se compara es lo que quedó guardado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::hechas::{HORA, anulada, anular, anular_en, intentar_anular, ver};
use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar};
use comun::stock::{Cuenta, Llego, contado, corregir, recibir};
use comun::ventas::{
    DeVenta, GASEOSA, Linea, MINUTO, PAPA, YAPE, ahora, efectivo, monto, movido, otro, peso,
    vender, vendida, venta,
};
use comun::{A, B, DESDE_OTRO, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar};
use datos::AlAnular::{self, NoVuelve, Vuelve, VuelveYSeConto};
use datos::{Anulada, Guardado, Hecha, LineaVendida, Motivo, Movido, Producto, Quien, Vendido};
use dominio::Dinero;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use uuid::Uuid;

const VENDEDOR: Uuid = Uuid::from_u128(0xA2);

/// Un vendedor de A, con el mismo celular que el dueño.
const QUIEN_VENDE: Quien = Quien {
    usuario: VENDEDOR,
    ..QUIEN_A
};

async fn con_vendedor(prueba: &Prueba) {
    prueba
        .sembrar_persona(A, VENDEDOR, "900480319", "vendedor")
        .await;
}

/// 24 leches, 24 gaseosas, 24 panes y 3 kilos de papa, contados: A queda en la versión 8.
async fn cuatro_productos(prueba: &Prueba) -> [Producto; 4] {
    prueba.abrir().await;
    [
        prueba.con_stock(QUIEN_A, LECHE, 24).await,
        prueba.con_stock(QUIEN_A, GASEOSA, 24).await,
        prueba.con_stock(QUIEN_A, PAN, 24).await,
        prueba.con_stock(QUIEN_A, PAPA, 3000).await,
    ]
}

/// CO-01 completo: S/ 17.00, pagando con S/ 20.00.
fn co_01(id: u128) -> DeVenta<LineaVendida> {
    let lineas = [
        (LECHE.id, 1, 450).vendida(),
        (GASEOSA.id, 3, 300).vendida(),
        monto(PAPA.id, 200, 350, 571),
        (PAN.id, 5, 30).vendida(),
    ];
    venta(id, &lineas, efectivo(2000))
}

/// El producto de A como está ahora.
async fn ahora_esta(prueba: &Prueba, producto: u128) -> Producto {
    let (productos, _) = bajar(&prueba.base, A, 0).await;
    let id = Uuid::from_u128(producto);
    productos.into_iter().find(|p| p.id == id).unwrap()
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

const fn por_kilo(pedido: Pedido) -> Pedido {
    Pedido {
        por_kilo: true,
        ..pedido
    }
}

const fn por_unidad(pedido: Pedido) -> Pedido {
    Pedido {
        por_kilo: false,
        ..pedido
    }
}

/// Alguien cuenta `hay` donde había `habia`.
fn cuenta(id: u128, pedido: Pedido, motivo: Motivo, (habia, hay): (i64, i64)) -> Cuenta {
    Cuenta {
        id,
        producto: pedido.id,
        por_kilo: pedido.por_kilo,
        habia,
        hay,
        motivo,
    }
}

async fn se_corrige(prueba: &Prueba, cuenta: Cuenta) {
    let movido = corregir(&prueba.base, QUIEN_A, cuenta).await;
    assert!(matches!(movido, Movido::Nuevo(_)), "{movido:?}");
}

fn llegan(id: u128, pedido: Pedido, cantidad: i64) -> Llego {
    Llego {
        id,
        producto: pedido.id,
        por_kilo: pedido.por_kilo,
        cantidad,
        precio: None,
        compra: None,
    }
}

fn al_anular(hecha: &Hecha) -> Vec<AlAnular> {
    hecha.lineas.iter().map(|l| l.al_anular).collect()
}

/// Lo que anular no toca: ventas, líneas, costos, compras, bitácora, y de los productos todo menos
/// el stock y la versión.
async fn lo_que_no_se_toca(prueba: &Prueba) -> Vec<String> {
    let mut todo = [
        prueba.ventas().await,
        prueba.lineas().await,
        prueba.costos().await,
        prueba.compras().await,
        prueba.bitacora().await,
    ]
    .concat();
    let productos = "SELECT (to_jsonb(p) - 'stock' - 'version')::text FROM productos p ORDER BY 1";
    todo.extend(prueba.textos(productos).await);
    todo
}

/// Anula la venta de A, que dice antes lo mismo que pasa después: `dice` de cada línea. Lo que no
/// es stock ni versión queda igual.
async fn anula_y_dice(prueba: &Prueba, venta: u128, dice: &[AlAnular]) -> Vec<Producto> {
    let base = &prueba.base;
    let antes = ver(base, A, venta).await.unwrap();
    assert_eq!((al_anular(&antes), antes.anulada), (dice.to_vec(), None));
    let intacto = lo_que_no_se_toca(prueba).await;
    let (hecha, productos) = anulada(base, QUIEN_A, venta).await;
    assert!(hecha.anulada.is_some());
    let esperada = Hecha {
        anulada: hecha.anulada,
        ..antes
    };
    assert_eq!(hecha, esperada);
    assert_eq!(ver(base, A, venta).await.unwrap(), hecha);
    assert_eq!(lo_que_no_se_toca(prueba).await, intacto);
    productos
}

// --- CA-1: anular ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_co_01_anulada_vuelve_todo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [leche, gaseosa, pan, papa] = cuatro_productos(&prueba).await;
    let base = &prueba.base;
    // Otra de los mismos productos, que no se anula.
    let otra = venta(0x92, &[(PAN.id, 1, 30)], YAPE);
    vendida(base, QUIEN_A, &otra).await;
    assert_eq!(
        vendida(base, QUIEN_A, &co_01(0x91)).await,
        [
            movido(&leche, 23, 10),
            movido(&gaseosa, 21, 10),
            movido(&papa, 2429, 10),
            movido(&pan, 18, 10)
        ]
    );
    let antes = prueba.libro().await;
    let desde = ahora();
    let productos = anula_y_dice(&prueba, 0x91, &[Vuelve; 4]).await;
    // Una vez cada uno, en el orden de las líneas.
    assert_eq!(
        productos,
        [
            movido(&leche, 24, 11),
            movido(&gaseosa, 24, 11),
            movido(&papa, 3000, 11),
            movido(&pan, 23, 11)
        ]
    );
    // Quién, qué celular y la hora del celular; la que vale es la del servidor.
    assert_eq!(
        prueba.anulaciones().await,
        ["a|91|a1|d|1700000000123|11"],
        "{HORA}"
    );
    let en = "SELECT round(extract(epoch FROM en) * 1000)::text FROM anulaciones";
    let en: i64 = prueba.texto(en).await.parse().unwrap();
    assert!((desde - 5_000..=ahora() + 5_000).contains(&en), "{en}");
    let hecha = ver(base, A, 0x91).await.unwrap();
    // Un milisegundo de margen: `en` guarda microsegundos.
    assert!((hecha.anulada.unwrap() - en).abs() <= 1, "{hecha:?} {en}");
    // Cuatro filas, cada una con la que devuelve, y ninguna más.
    assert_eq!(
        prueba.devueltas().await,
        [
            "a|91|1|11|unidad|1|11|a1",
            "a|91|2|44|unidad|3|11|a1",
            "a|91|3|66|kilo|571|11|a1",
            "a|91|4|22|unidad|5|11|a1"
        ]
    );
    let libro = prueba.libro().await;
    assert_eq!(libro[..antes.len()], antes);
    assert_eq!(libro.len(), antes.len() + 4);
    // Una sola escritura.
    assert_eq!(prueba.contadores(A).await, "11 3");
    assert_eq!(ver(base, A, 0x92).await.unwrap().anulada, None);
}

/// La misma venta existe en las dos bodegas: anular la de A no toca la de B.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_de_otra_bodega_no_se_toca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_B, PAN, 46).await;
    for quien in [QUIEN_A, QUIEN_B] {
        vendida(base, quien, &venta(0x91, &[(PAN.id, 5, 30)], YAPE)).await;
    }
    vendida(base, QUIEN_B, &venta(0x92, &[(PAN.id, 1, 30)], YAPE)).await;
    let de_b = async || {
        let mut foto = prueba.foto().await;
        foto.retain(|fila| fila.contains(&B.to_string()));
        foto
    };
    let antes = de_b().await;
    let (_, productos) = anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(productos, [movido(&pan, 46, 4)]);
    assert_eq!(de_b().await, antes);
    // Una de B, o que no existe, no se anula desde A, y no deja nada.
    let foto = prueba.foto().await;
    for ajena in [0x92, 0x99] {
        assert_eq!(anular(base, QUIEN_A, ajena).await, Anulada::NoExiste);
        assert_eq!(prueba.foto().await, foto, "{ajena:x}");
    }
    // Y la de B se anula aparte.
    anulada(base, QUIEN_B, 0x91).await;
    assert_eq!(
        prueba.anulaciones().await,
        ["a|91|a1|d|1700000000123|4", "b|91|b1|d|1700000000123|5"]
    );
}

/// Doscientas líneas de cien productos: vuelve cada una, y en la respuesta va cada producto una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_doscientas_lineas_vuelven_todas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
             SELECT '{A}', lpad(to_hex(n), 32, '0')::uuid, 'Producto ' || n, 'unidad', n,
                    lpad(n::text, 13, '0'), 0
               FROM generate_series(1001, 1100) AS n"
        ))
        .await;
    // De atrás para adelante, y luego otra vez.
    let lineas: Vec<(u128, i64, i64)> = (0..200)
        .map(|n: i64| {
            let producto = 1100 - n % 100;
            (u128::try_from(producto).unwrap(), n + 1, producto)
        })
        .collect();
    vendida(&prueba.base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let productos = anula_y_dice(&prueba, 0x91, &[Vuelve; 200]).await;
    let quedaron: Vec<(Uuid, i64, i64)> = productos
        .iter()
        .map(|p| (p.id, p.stock, p.version))
        .collect();
    let esperados: Vec<(Uuid, i64, i64)> = (1001..=1100)
        .rev()
        .map(|id| (Uuid::from_u128(id), 0, 2))
        .collect();
    assert_eq!(quedaron, esperados);
    assert_eq!(prueba.devueltas().await.len(), 200);
}

// --- CA-2: otra vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_repetirla_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    let base = &prueba.base;
    vendida(base, QUIEN_A, &co_01(0x91)).await;
    let (hecha, productos) = anulada(base, QUIEN_A, 0x91).await;
    let foto = prueba.foto().await;
    // Aunque la hora del celular sea otra, y aun la más lejana.
    for hora in [HORA, HORA + 1, 0, 253_402_300_799_999] {
        let respuesta = intentar_anular(base, QUIEN_A, 0x91, hora).await.unwrap();
        let repetida = Anulada::Repetida(hecha.clone(), productos.clone());
        assert_eq!(respuesta, repetida, "{hora}");
        assert_eq!(prueba.foto().await, foto, "{hora}");
    }

    // Después de otros cambios, la venta es la misma y los productos van como están ahora.
    vendida(base, QUIEN_A, &venta(0x92, &[(LECHE.id, 2, 450)], YAPE)).await;
    let pan = cambiar_de_forma(&prueba, QUIEN_A, por_kilo(PAN), 1).await;
    let conteo = cuenta(0x81, GASEOSA, Motivo::Conteo, (24, 20));
    se_corrige(&prueba, conteo).await;
    let foto = prueba.foto().await;
    let ahora = vec![
        movido(&productos[0], 22, 11),
        movido(&productos[1], 20, 13),
        productos[2].clone(),
        pan,
    ];
    let repetida = Anulada::Repetida(hecha, ahora);
    assert_eq!(anular(base, QUIEN_A, 0x91).await, repetida);
    assert_eq!(prueba.foto().await, foto);
}

/// Repetir se reconoce por persona y celular: con uno de los dos distinto ya es otro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_desde_otro_celular_o_de_otra_persona(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    con_vendedor(&prueba).await;
    let base = &prueba.base;
    // La vendió el dueño y la anula el vendedor desde otro celular.
    vendida(base, QUIEN_A, &co_01(0x91)).await;
    let vendedor_desde_otro = Quien {
        usuario: VENDEDOR,
        ..DESDE_OTRO
    };
    let (hecha, productos) = anulada(base, vendedor_desde_otro, 0x91).await;
    assert_eq!(prueba.anulaciones().await, ["a|91|a2|e|1700000000123|10"]);
    assert_eq!(prueba.devueltas().await[0], "a|91|1|11|unidad|1|10|a2");
    let foto = prueba.foto().await;
    for quien in [QUIEN_A, DESDE_OTRO, QUIEN_VENDE] {
        assert_eq!(anular(base, quien, 0x91).await, Anulada::PorOtro);
        assert_eq!(prueba.foto().await, foto, "{quien:?}");
    }
    let repetida = Anulada::Repetida(hecha, productos);
    assert_eq!(anular(base, vendedor_desde_otro, 0x91).await, repetida);
    assert_eq!(prueba.foto().await, foto);
}

/// CO-09, con la anulación en lugar de la venta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_co_09_veinte_a_la_vez_anulan_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [leche, gaseosa, pan, papa] = cuatro_productos(&prueba).await;
    vendida(&prueba.base, QUIEN_A, &co_01(0x91)).await;
    let horas: Vec<i64> = (0..20).map(|n| HORA + n).collect();
    let respuestas = a_la_vez(&prueba, A, horas, |base, hora| async move {
        intentar_anular(&base, QUIEN_A, 0x91, hora).await.unwrap()
    })
    .await;
    let quedan = [
        movido(&leche, 24, 10),
        movido(&gaseosa, 24, 10),
        movido(&papa, 3000, 10),
        movido(&pan, 24, 10),
    ];
    let hecha = ver(&prueba.base, A, 0x91).await.unwrap();
    assert!(hecha.anulada.is_some());
    let cuantas = |esperada: &Anulada| respuestas.iter().filter(|r| *r == esperada).count();
    assert_eq!(
        (
            cuantas(&Anulada::Nueva(hecha.clone(), quedan.to_vec())),
            cuantas(&Anulada::Repetida(hecha, quedan.to_vec()))
        ),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.anulaciones().await.len(), 1);
    assert_eq!(prueba.devueltas().await.len(), 4);
    assert_eq!(prueba.contadores(A).await, "10 3");
}

/// Dos celulares, diez veces cada uno: el que llega primero la anula y los del otro lo saben.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_dos_celulares_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    vendida(&prueba.base, QUIEN_A, &co_01(0x91)).await;
    let pedidos: Vec<Quien> = [QUIEN_A, DESDE_OTRO].repeat(10);
    let hacer = |base: datos::Base, quien| async move { anular(&base, quien, 0x91).await };
    let respuestas = a_la_vez(&prueba, A, pedidos, hacer).await;
    // De cada celular: nuevas, repetidas y ya anuladas por otro.
    let de = |celular: usize| {
        respuestas
            .iter()
            .skip(celular)
            .step_by(2)
            .fold([0; 3], |mut van, respuesta| {
                match respuesta {
                    Anulada::Nueva(..) => van[0] += 1,
                    Anulada::Repetida(..) => van[1] += 1,
                    Anulada::PorOtro => van[2] += 1,
                    Anulada::Fiada | Anulada::NoExiste => panic!("{respuesta:?}"),
                }
                van
            })
    };
    let mut dieron = [de(0), de(1)];
    dieron.sort_unstable();
    assert_eq!(dieron, [[0, 0, 10], [1, 9, 0]], "{respuestas:?}");
    assert_eq!(prueba.anulaciones().await.len(), 1);
    assert_eq!(prueba.contadores(A).await, "10 3");
}

/// Cortada en cualquier momento no deja nada, y repetida entra entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_si_falla_una_parte_no_queda_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    let base = &prueba.base;
    vendida(base, QUIEN_A, &co_01(0x91)).await;
    let foto = prueba.foto().await;
    for (tabla, regla) in [
        ("anulaciones", "false"),
        ("movimientos_stock", "cambio <> 5"),
        ("productos", "stock <> 24"),
    ] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        let respuesta = intentar_anular(base, QUIEN_A, 0x91, HORA).await;
        assert!(respuesta.is_err(), "{tabla} no avisó: {respuesta:?}");
        assert_eq!(prueba.foto().await, foto, "{tabla}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    let mut escritura = base.escribir(A).await.unwrap();
    let respuesta = anular_en(&mut escritura, QUIEN_A, 0x91, HORA).await;
    assert!(matches!(respuesta, Ok(Anulada::Nueva(..))), "{respuesta:?}");
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(prueba.devueltas().await.len(), 4);
}

/// La hora del celular solo se guarda: la más chica y la más grande que acepta el contrato.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_la_hora_del_celular_se_guarda_tal_cual(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (id, hora) in [(0x91, 0), (0x92, 253_402_300_799_999)] {
        vendida(&prueba.base, QUIEN_A, &venta(id, &[otro(150)], YAPE)).await;
        let respuesta = intentar_anular(&prueba.base, QUIEN_A, id, hora).await;
        let Ok(Anulada::Nueva(hecha, _)) = respuesta else {
            panic!("{hora}: {respuesta:?}");
        };
        assert!((hecha.anulada.unwrap() - ahora()).abs() < MINUTO, "{hora}");
    }
    assert_eq!(
        prueba.anulaciones().await,
        ["a|91|a1|d|0|2", "a|92|a1|d|253402300799999|4"]
    );
}

// --- CA-3: qué vuelve, fila por fila ---

/// Leche, papa por peso y por monto, velas sin contar y «Otro monto».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_vuelve_lo_que_movio_cada_linea(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let velas = Pedido { id: 0x34, ..PAN };
    let papas = [0x32, 0x33].map(|id| Pedido { id, ..PAPA });
    for (pedido, hay, linea, queda_antes) in [
        (LECHE, Some(24), (LECHE.id, 1, 450).vendida(), 23),
        (papas[0], Some(3000), peso(papas[0].id, 677, 350, 237), 2323),
        (
            papas[1],
            Some(3000),
            monto(papas[1].id, 200, 350, 571),
            2429,
        ),
        (velas, None, (velas.id, 14, 30).vendida(), -14),
    ] {
        let id = pedido.id + 0x60;
        let producto = match hay {
            Some(stock) => prueba.con_stock(QUIEN_A, pedido, stock).await,
            None => creado(base, QUIEN_A, pedido).await,
        };
        vendida(base, QUIEN_A, &venta(id, &[linea], YAPE)).await;
        let antes = ahora_esta(&prueba, pedido.id).await;
        let v = producto.version;
        assert_eq!(antes, movido(&producto, queda_antes, v + 1), "{id:x}");
        let productos = anula_y_dice(&prueba, id, &[Vuelve]).await;
        // Sin contar sigue sin contar.
        let como_estaba = movido(&producto, hay.unwrap_or(0), v + 2);
        assert_eq!(productos, [como_estaba], "{id:x}");
    }
}

/// «Otro monto» no movió nada: solo o con otras líneas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_otro_monto_no_devuelve_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    vendida(base, QUIEN_A, &venta(0x91, &[otro(150)], YAPE)).await;
    let foto = prueba.libro().await;
    assert_eq!(anula_y_dice(&prueba, 0x91, &[NoVuelve]).await, []);
    assert_eq!(prueba.libro().await, foto);
    assert_eq!(prueba.anulaciones().await.len(), 1);
    // La repetida tampoco lleva productos.
    let repetida = anular(base, QUIEN_A, 0x91).await;
    assert!(
        matches!(&repetida, Anulada::Repetida(_, productos) if productos.is_empty()),
        "{repetida:?}"
    );

    let lineas = [otro(150), (PAN.id, 6, 30).vendida(), otro(10)];
    vendida(base, QUIEN_A, &venta(0x92, &lineas, YAPE)).await;
    let productos = anula_y_dice(&prueba, 0x92, &[NoVuelve, Vuelve, NoVuelve]).await;
    assert_eq!(productos, [movido(&pan, 46, 6)]);
}

/// 4 panes, y después el pan pasó a kilo; y la línea que entró con `forma_cambiada`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_lo_que_hoy_se_cuenta_de_otra_forma_no_vuelve(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    let leche = prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let lineas = [(PAN.id, 4, 30), (LECHE.id, 1, 450)];
    vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let al_peso = cambiar_de_forma(&prueba, QUIEN_A, por_kilo(PAN), 1).await;
    assert_eq!((al_peso.stock, al_peso.contado), (0, false));
    // Llega tarde, vendida por unidad: no movió nada. La leche de al lado, sí.
    vendida(base, QUIEN_A, &venta(0x92, &lineas, YAPE)).await;

    let productos = anula_y_dice(&prueba, 0x91, &[NoVuelve, Vuelve]).await;
    assert_eq!(productos, [al_peso.clone(), movido(&leche, 23, 8)]);
    let productos = anula_y_dice(&prueba, 0x92, &[NoVuelve, Vuelve]).await;
    assert_eq!(productos, [al_peso, movido(&leche, 24, 9)]);
    assert_eq!(
        prueba.devueltas().await,
        ["a|91|2|11|unidad|1|8|a1", "a|92|2|11|unidad|1|9|a1"]
    );
}

/// 677 g de papa, que pasó a unidad y volvió a kilo. La que entró mientras iba por unidad no movió
/// nada, y no vuelve aunque hoy vaya otra vez por kilo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_si_volvio_a_su_forma_vuelve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let pesada = [peso(PAPA.id, 677, 350, 237)];
    vendida(base, QUIEN_A, &venta(0x91, &pesada, YAPE)).await;
    cambiar_de_forma(&prueba, QUIEN_A, por_unidad(PAPA), 1).await;
    vendida(base, QUIEN_A, &venta(0x92, &pesada, YAPE)).await;
    let papa = cambiar_de_forma(&prueba, QUIEN_A, PAPA, 2).await;
    assert_eq!((papa.stock, papa.contado), (0, false));
    let productos = anula_y_dice(&prueba, 0x91, &[Vuelve]).await;
    assert_eq!(productos, [movido(&papa, 677, 7)]);
    let productos = anula_y_dice(&prueba, 0x92, &[NoVuelve]).await;
    assert_eq!(productos, [movido(&papa, 677, 7)]);
}

/// Un producto que cambió de forma con el carrito abierto: una línea movió stock y la otra no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_formas_del_mismo_producto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let papa = prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let lineas = [(PAPA.id, 2, 120).vendida(), peso(PAPA.id, 677, 350, 237)];
    vendida(&prueba.base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let productos = anula_y_dice(&prueba, 0x91, &[NoVuelve, Vuelve]).await;
    assert_eq!(productos, [movido(&papa, 3000, 4)]);
}

/// Las 14 velas sin contar, y llegaron 50 después: lo pone el servidor, y no es contar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_lo_que_llego_despues_no_es_contar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let velas = creado(base, QUIEN_A, PAN).await;
    vendida(base, QUIEN_A, &venta(0x91, &[(PAN.id, 14, 30)], YAPE)).await;
    let llegaron = recibir(base, QUIEN_A, llegan(0x71, PAN, 50)).await;
    assert_eq!(llegaron, Movido::Nuevo(contado(movido(&velas, 0, 3), 50)));
    let productos = anula_y_dice(&prueba, 0x91, &[Vuelve]).await;
    assert_eq!(productos, [contado(movido(&velas, 0, 4), 64)]);
}

/// 2 y 1 leche en dos líneas; después se contaron 20.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_si_se_conto_despues_vuelve_y_se_avisa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let leche = prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let pan = prueba.con_stock(QUIEN_A, PAN, 46).await;
    let lineas = [(LECHE.id, 2, 450), (PAN.id, 1, 30), (LECHE.id, 1, 450)];
    vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    se_corrige(&prueba, cuenta(0x81, LECHE, Motivo::Conteo, (21, 20))).await;
    // El pan se contó antes de la venta, y no después.
    let dice = [VuelveYSeConto, Vuelve, VuelveYSeConto];
    let productos = anula_y_dice(&prueba, 0x91, &dice).await;
    assert_eq!(productos, [movido(&leche, 23, 7), movido(&pan, 46, 7)]);
}

/// También si se contó mientras iba de la otra forma: 5 papas, y volvió a kilo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_conteo_en_la_otra_forma_tambien_avisa(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let pesada = [peso(PAPA.id, 677, 350, 237)];
    vendida(base, QUIEN_A, &venta(0x91, &pesada, YAPE)).await;
    let suelta = por_unidad(PAPA);
    cambiar_de_forma(&prueba, QUIEN_A, suelta, 1).await;
    se_corrige(&prueba, cuenta(0x81, suelta, Motivo::PrimerConteo, (0, 5))).await;
    // Mientras va por unidad, la pesada no volvería.
    let hecha = ver(base, A, 0x91).await.unwrap();
    assert_eq!(al_anular(&hecha), [NoVuelve]);
    let papa = cambiar_de_forma(&prueba, QUIEN_A, PAPA, 2).await;
    assert_eq!((papa.stock, papa.contado), (0, false));
    let productos = anula_y_dice(&prueba, 0x91, &[VuelveYSeConto]).await;
    assert_eq!(productos, [movido(&papa, 677, 7)]);
}

/// Cualquier corrección que haga una persona cuenta, aunque deje lo mismo que había. Editar no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_todos_los_motivos_de_una_persona_avisan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for (n, motivo) in [
        Motivo::Conteo,
        Motivo::SeMalogro,
        Motivo::SePerdio,
        Motivo::UsoPropio,
        Motivo::MalAnotado,
        Motivo::PrimerConteo,
    ]
    .into_iter()
    .enumerate()
    {
        let n = u128::try_from(n).unwrap();
        let pedido = Pedido {
            id: 0x31 + n,
            ..PAN
        };
        if motivo == Motivo::PrimerConteo {
            creado(base, QUIEN_A, pedido).await;
        } else {
            prueba.con_stock(QUIEN_A, pedido, 0).await;
        }
        let lineas = [(pedido.id, 2, 30)];
        vendida(base, QUIEN_A, &venta(0x91 + n, &lineas, YAPE)).await;
        se_corrige(&prueba, cuenta(0x81 + n, pedido, motivo, (-2, -2))).await;
        let productos = anula_y_dice(&prueba, 0x91 + n, &[VuelveYSeConto]).await;
        assert_eq!((productos[0].stock, productos[0].contado), (0, true));
    }

    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    vendida(base, QUIEN_A, &venta(0xA1, &[(LECHE.id, 2, 450)], YAPE)).await;
    let editada = Pedido {
        nombre: "Leche de otra marca",
        precio: 500,
        edicion: Some(1),
        ..LECHE
    };
    guardar(base, QUIEN_A, editada).await;
    anula_y_dice(&prueba, 0xA1, &[Vuelve]).await;
}

/// Una venta de antes del conteo que entró después ya se restó de lo contado: se compara la versión
/// y no la hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_una_atrasada_que_entro_despues_del_conteo_vuelve(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let leche = prueba.con_stock(QUIEN_A, LECHE, 24).await;
    se_corrige(&prueba, cuenta(0x81, LECHE, Motivo::Conteo, (24, 20))).await;
    vendida(base, QUIEN_A, &venta(0x91, &[(LECHE.id, 1, 450)], YAPE)).await;
    let productos = anula_y_dice(&prueba, 0x91, &[Vuelve]).await;
    assert_eq!(productos, [movido(&leche, 20, 5)]);
}

/// En una ya anulada dice lo que pasó: ni un conteo ni un cambio de forma posteriores lo cambian.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_lo_de_despues_de_anular_no_cambia_lo_que_paso(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for pedido in [LECHE, PAN, GASEOSA] {
        prueba.con_stock(QUIEN_A, pedido, 24).await;
    }
    let lineas = [(LECHE.id, 1, 450), (PAN.id, 4, 30), (GASEOSA.id, 1, 300)];
    vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    cambiar_de_forma(&prueba, QUIEN_A, por_kilo(PAN), 1).await;
    se_corrige(&prueba, cuenta(0x81, GASEOSA, Motivo::Conteo, (23, 20))).await;
    let dice = [Vuelve, NoVuelve, VuelveYSeConto];
    anula_y_dice(&prueba, 0x91, &dice).await;

    // El pan vuelve a ir por unidad, la leche se cuenta y la gaseosa pasa a kilo.
    let de_antes = ver(base, A, 0x91).await;
    cambiar_de_forma(&prueba, QUIEN_A, por_unidad(PAN), 2).await;
    se_corrige(&prueba, cuenta(0x82, LECHE, Motivo::Conteo, (24, 10))).await;
    cambiar_de_forma(&prueba, QUIEN_A, por_kilo(GASEOSA), 1).await;
    assert_eq!(ver(base, A, 0x91).await, de_antes);
    let repetida = anular(base, QUIEN_A, 0x91).await;
    let Anulada::Repetida(hecha, _) = repetida else {
        panic!("{repetida:?}");
    };
    assert_eq!((al_anular(&hecha), Some(hecha)), (dice.to_vec(), de_antes));
}

// --- Varios a la vez sobre el mismo producto ---

/// Un pedido cualquiera, para cruzarlo con anular la venta 0x91.
#[derive(Clone, Debug)]
enum Hace {
    Anula,
    Vende(DeVenta),
    Recibe(Llego),
    Corrige(Cuenta),
    Cambia(Pedido),
}

#[derive(Debug, PartialEq)]
enum Contesta {
    /// Qué dijo de cada línea y los productos como quedaron.
    Anulada(Vec<AlAnular>, Vec<Producto>),
    Venta(Vendido),
    Stock(Movido),
    Producto(Guardado),
}

async fn hacer(base: datos::Base, (quien, que): (Quien, Hace)) -> Contesta {
    match que {
        Hace::Anula => {
            let (hecha, productos) = anulada(&base, quien, 0x91).await;
            Contesta::Anulada(al_anular(&hecha), productos)
        }
        Hace::Vende(pedida) => Contesta::Venta(vender(&base, quien, &pedida).await),
        Hace::Recibe(llego) => Contesta::Stock(recibir(&base, quien, llego).await),
        Hace::Corrige(cuenta) => Contesta::Stock(corregir(&base, quien, cuenta).await),
        Hace::Cambia(pedido) => Contesta::Producto(guardar(&base, quien, pedido).await),
    }
}

/// Cruza la anulación con `otra`: en la bodega A pasa antes la anulación y en B, `otra`.
async fn cruzar(prueba: &Prueba, otra: Hace) -> ([Contesta; 2], [Contesta; 2]) {
    let en_a = [Hace::Anula, otra.clone()].map(|que| (QUIEN_A, que));
    let en_b = [otra, Hace::Anula].map(|que| (QUIEN_B, que));
    (
        en_ese_orden(prueba, A, en_a, hacer).await,
        en_ese_orden(prueba, B, en_b, hacer).await,
    )
}

/// 46 panes en las dos bodegas y la venta 0x91 de 2: quedan 44, en la versión 3. Devuelve los panes
/// de A y de B como estaban antes de venderlos.
async fn panes_en_las_dos(prueba: &Prueba) -> [Producto; 2] {
    prueba.abrir().await;
    let mut panes = Vec::new();
    for quien in [QUIEN_A, QUIEN_B] {
        panes.push(prueba.con_stock(quien, PAN, 46).await);
        prueba
            .sembrar_venta(quien, Some(0x91), &[(PAN.id, 2, 30)])
            .await;
    }
    panes.try_into().unwrap()
}

fn vuelve(producto: Producto) -> Contesta {
    Contesta::Anulada(vec![Vuelve], vec![producto])
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_anular_mientras_se_vende(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [de_a, de_b] = panes_en_las_dos(&prueba).await;
    let nueva = |producto| Contesta::Venta(Vendido::Nueva(vec![producto]));
    let otra = Hace::Vende(venta(0x92, &[(PAN.id, 5, 30)], YAPE));
    let (en_a, en_b) = cruzar(&prueba, otra).await;
    assert_eq!(
        en_a,
        [vuelve(movido(&de_a, 46, 4)), nueva(movido(&de_a, 41, 5))]
    );
    assert_eq!(
        en_b,
        [nueva(movido(&de_b, 39, 4)), vuelve(movido(&de_b, 41, 5))]
    );
}

/// Sin contar y bajo cero: lo que llega es todo lo que hay, y la anulación suma antes o después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_anular_mientras_se_recibe(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let mut panes = Vec::new();
    for quien in [QUIEN_A, QUIEN_B] {
        panes.push(creado(&prueba.base, quien, PAN).await);
        for (id, cantidad) in [(0x91, 14), (0x92, 3)] {
            let lineas = [(PAN.id, cantidad, 30)];
            prueba.sembrar_venta(quien, Some(id), &lineas).await;
        }
    }
    let nuevo = |producto| Contesta::Stock(Movido::Nuevo(producto));
    let (en_a, en_b) = cruzar(&prueba, Hace::Recibe(llegan(0x71, PAN, 50))).await;
    let con = |de: usize, stock, version| contado(movido(&panes[de], 0, version), stock);
    assert_eq!(
        en_a,
        [vuelve(movido(&panes[0], -3, 4)), nuevo(con(0, 50, 5))]
    );
    assert_eq!(en_b, [nuevo(con(1, 50, 4)), vuelve(con(1, 64, 5))]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_anular_mientras_se_corrige(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [de_a, de_b] = panes_en_las_dos(&prueba).await;
    let cuentan = Hace::Corrige(cuenta(0x81, PAN, Motivo::Conteo, (44, 40)));
    let (en_a, en_b) = cruzar(&prueba, cuentan).await;
    // Quien contaba veía 44 y ya hay 46: se le pregunta.
    let quedan = movido(&de_a, 46, 4);
    assert_eq!(
        en_a,
        [
            vuelve(quedan.clone()),
            Contesta::Stock(Movido::StockCambiado(quedan))
        ]
    );
    // La anulación dice que se contó, aunque al abrirla nadie lo había hecho.
    assert_eq!(
        en_b,
        [
            Contesta::Stock(Movido::Nuevo(movido(&de_b, 40, 4))),
            Contesta::Anulada(vec![VuelveYSeConto], vec![movido(&de_b, 42, 5)])
        ]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_anular_mientras_pasa_a_kilo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [de_a, de_b] = panes_en_las_dos(&prueba).await;
    let kilo = |producto: &Producto, version| Producto {
        por_kilo: true,
        contado: false,
        edicion: 2,
        ..movido(producto, 0, version)
    };
    let al_peso = Hace::Cambia(Pedido {
        edicion: Some(1),
        ..por_kilo(PAN)
    });
    let (en_a, en_b) = cruzar(&prueba, al_peso).await;
    let editado = |producto| Contesta::Producto(Guardado::Editado(producto));
    assert_eq!(
        en_a,
        [vuelve(movido(&de_a, 46, 4)), editado(kilo(&de_a, 5))]
    );
    assert_eq!(
        en_b,
        [
            editado(kilo(&de_b, 4)),
            Contesta::Anulada(vec![NoVuelve], vec![kilo(&de_b, 4)])
        ]
    );
}

// --- CA-12: la venta anulada llega otra vez ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_enviada_otra_vez_sigue_anulada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    let base = &prueba.base;
    let pedida = co_01(0x91);
    vendida(base, QUIEN_A, &pedida).await;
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
        assert_eq!(vender(base, QUIEN_A, &otra_vez).await, repetida);
        assert_eq!(prueba.foto().await, foto);
    }
    // Con otra línea es otra venta, y tampoco mueve nada.
    let mut con_otra = pedida;
    con_otra.lineas.push((PAN.id, 1, 30).vendida());
    let respuesta = vender(base, QUIEN_A, &con_otra).await;
    assert_eq!(respuesta, Vendido::YaGuardada);
    assert_eq!(prueba.foto().await, foto);
}

// --- CA-10: lo que impide la base ---

/// `mb_tienda` con lo que quiera escribir: ni una segunda anulación, ni devolver dos veces, ni una
/// fila suelta, ni cambiar o borrar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_la_base_rechaza_una_anulacion_mal_hecha(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    // La 91 está anulada y la 92 no.
    for id in [0x91, 0x92] {
        let lineas = [(PAN.id, 2, 30)];
        prueba.sembrar_venta(QUIEN_A, Some(id), &lineas).await;
    }
    prueba.sembrar_anulacion(QUIEN_A, 0x91).await;
    let foto = prueba.foto().await;
    let [la_91, la_92, la_99] = [0x91, 0x92, 0x99].map(|id| Uuid::from_u128(id).to_string());
    let anulacion = |columnas: &str, venta: &str, usuario: &str| {
        format!(
            "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                      version{columnas}
             SELECT id, '{venta}', {usuario}, '{}', now(), version
                    {} FROM bodegas",
            QUIEN_A.dispositivo,
            if columnas == ")" { "" } else { ", now()" }
        )
    };
    let dueno = format!("'{}'", QUIEN_A.usuario);
    let de_b = format!("'{}'", QUIEN_B.usuario);
    // Una copia del movimiento `venta` de esa venta, con otro tipo y con lo que devuelve.
    let movimiento = |venta: &str, tipo: &str, motivo: &str, anula: &str, por_kilo: bool| {
        format!(
            "INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, motivo, por_kilo, cambio,
                                            version, usuario_id, anula)
             SELECT m.bodega_id, m.producto_id, '{tipo}', {motivo}, {por_kilo}, 2, m.version + 9,
                    m.usuario_id, {anula}
               FROM movimientos_stock m JOIN venta_lineas l ON l.movimiento_id = m.id
              WHERE l.venta_id = '{venta}'"
        )
    };
    let devuelve = |venta: &str| movimiento(venta, "anulacion", "NULL", "m.id", false);
    // 42501: sin permiso; 23505: ya hay una; 23514: no cumple una regla; 23503: no existe; P0001: el
    // disparador, que no mueve gramos de algo que va por unidad.
    for (que, orden, codigo) in [
        ("bien hecha", anulacion(")", &la_92, &dueno), None),
        ("bien devuelta", devuelve(&la_92), None),
        ("otra vez", anulacion(")", &la_91, &dueno), Some("23505")),
        ("devuelta otra vez", devuelve(&la_91), Some("23505")),
        (
            "de una venta que no existe",
            anulacion(")", &la_99, &dueno),
            Some("23503"),
        ),
        (
            "de alguien de otra bodega",
            anulacion(")", &la_92, &de_b),
            Some("23503"),
        ),
        (
            "sin decir quién",
            anulacion(")", &la_92, "NULL"),
            Some("23502"),
        ),
        (
            "con su hora",
            anulacion(", en)", &la_92, &dueno),
            Some("42501"),
        ),
        (
            "suelta",
            movimiento(&la_92, "anulacion", "NULL", "NULL", false),
            Some("23514"),
        ),
        (
            "de un movimiento que no existe",
            movimiento(&la_92, "anulacion", "NULL", "gen_random_uuid()", false),
            Some("23503"),
        ),
        (
            "una llegada que devuelve",
            movimiento(&la_92, "llegada", "NULL", "m.id", false),
            Some("23514"),
        ),
        (
            "una venta que devuelve",
            movimiento(&la_92, "venta", "NULL", "m.id", false),
            Some("23514"),
        ),
        (
            "una corrección que devuelve",
            movimiento(&la_92, "correccion", "'conteo'", "m.id", false),
            Some("23514"),
        ),
        (
            "con motivo",
            movimiento(&la_92, "anulacion", "'conteo'", "m.id", false),
            Some("23514"),
        ),
        (
            "en gramos",
            movimiento(&la_92, "anulacion", "NULL", "m.id", true),
            Some("P0001"),
        ),
        (
            "cambiarla",
            "UPDATE anulaciones SET dispositivo = dispositivo".to_owned(),
            Some("42501"),
        ),
        (
            "borrarla",
            "DELETE FROM anulaciones".to_owned(),
            Some("42501"),
        ),
        (
            "cambiar lo que devuelve",
            "UPDATE movimientos_stock SET anula = anula".to_owned(),
            Some("42501"),
        ),
        (
            "cambiarla al chocar",
            format!(
                "{} ON CONFLICT (bodega_id, venta_id) DO UPDATE SET version = 0",
                anulacion(")", &la_91, &dueno)
            ),
            Some("42501"),
        ),
        (
            "cambiarla con MERGE",
            "MERGE INTO anulaciones a USING bodegas b ON b.id = a.bodega_id
             WHEN MATCHED THEN DELETE"
                .to_owned(),
            Some("42501"),
        ),
        // Dejarla tomada frenaría a los demás.
        (
            "tomarla",
            "SELECT * FROM anulaciones FOR UPDATE".to_owned(),
            Some("42501"),
        ),
        (
            "tomarlas todas",
            "LOCK TABLE anulaciones IN EXCLUSIVE MODE".to_owned(),
            Some("42501"),
        ),
    ] {
        let mut tienda = prueba.directa("mb_tienda").await;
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

/// Borrar una bodega se lleva sus anulaciones, y no toca las de otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_una_bodega_se_va_con_sus_anulaciones(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.con_stock(quien, PAPA, 3000).await;
        let lineas = [
            (PAN.id, 2, 30).vendida(),
            peso(PAPA.id, 677, 350, 237),
            otro(150),
        ];
        for id in [0x91, 0x92] {
            prueba.sembrar_venta(quien, Some(id), &lineas).await;
        }
        prueba.sembrar_anulacion(quien, 0x91).await;
    }
    let mut antes = prueba.foto().await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    let de_a = A.to_string();
    antes.retain(|fila| !fila.contains(&de_a));
    assert_eq!(prueba.foto().await, antes);
    assert_eq!(prueba.anulaciones().await.len(), 1);
    assert_eq!(prueba.devueltas().await.len(), 2);
}

// --- CA-11: siempre cuadra ---

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// Cada descuadre nuevo hace fallar la prueba al soltar `Prueba`. Se siembran a mano y no con
/// `anular`: aquí se prueba la comprobación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cada_descuadre_de_una_anulacion_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    con_vendedor(&prueba).await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_A, PAPA, 3000).await;
    let lineas = [(PAN.id, 2, 30).vendida(), peso(PAPA.id, 677, 350, 237)];
    // La 91, en la versión 5, se anula en la 7; la 92, en la 6, sigue valiendo.
    for id in [0x91, 0x92] {
        prueba.sembrar_venta(QUIEN_A, Some(id), &lineas).await;
    }
    prueba.sembrar_anulacion(QUIEN_A, 0x91).await;
    assert_eq!(
        prueba.devueltas().await,
        ["a|91|1|22|unidad|2|7|a1", "a|91|2|66|kilo|677|7|a1"]
    );
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);

    prueba
        .sql(
            "CREATE SCHEMA copia;
             CREATE TABLE copia.movimientos AS SELECT * FROM movimientos_stock;
             CREATE TABLE copia.anulaciones AS SELECT * FROM anulaciones;
             CREATE TABLE copia.productos AS SELECT * FROM productos",
        )
        .await;
    let la_fila = |cambio: &str| {
        format!("UPDATE movimientos_stock SET {cambio} WHERE tipo = 'anulacion' AND NOT por_kilo")
    };
    let de_la_92 = "anula = (SELECT movimiento_id FROM venta_lineas WHERE numero = 1
                              AND right(venta_id::text, 2) = '92')";
    let borrada = "DELETE FROM movimientos_stock WHERE tipo = 'anulacion' AND NOT por_kilo;";
    let cambio_en = |version: i64| {
        format!(
            "{borrada} UPDATE movimientos_stock SET tipo = 'correccion', motivo = 'cambio_de_forma',
                              version = {version}
              WHERE motivo = 'primer_conteo' AND NOT por_kilo"
        )
    };
    let bien = "devuelve venta -2 de 22, por kilo f, de una venta anulada en la 7 por a1";
    let no_volvio = "a|91: la línea 1, de 22, no volvió y su producto no cambió de forma";
    for (caso, sembrar, dice) in [
        (
            "devuelve menos",
            la_fila("cambio = 1"),
            Some(format!(
                "a|91: la anulación de 1 de 22, por kilo f, en la 7 y de a1, {bien}"
            )),
        ),
        (
            "resta en vez de sumar",
            la_fila("cambio = -2"),
            Some(format!(
                "a|91: la anulación de -2 de 22, por kilo f, en la 7 y de a1, {bien}"
            )),
        ),
        (
            "es de otro producto",
            la_fila(&format!("producto_id = '{}'", Uuid::from_u128(PAPA.id))),
            Some(format!(
                "a|91: la anulación de 2 de 66, por kilo f, en la 7 y de a1, {bien}"
            )),
        ),
        (
            "va en gramos",
            la_fila("por_kilo = true"),
            Some(format!(
                "a|91: la anulación de 2 de 22, por kilo t, en la 7 y de a1, {bien}"
            )),
        ),
        (
            "es de otra versión",
            la_fila("version = 6"),
            Some(format!(
                "a|91: la anulación de 2 de 22, por kilo f, en la 6 y de a1, {bien}"
            )),
        ),
        (
            "la puso otra persona",
            la_fila(&format!("usuario_id = '{VENDEDOR}'")),
            Some(format!(
                "a|91: la anulación de 2 de 22, por kilo f, en la 7 y de a2, {bien}"
            )),
        ),
        (
            "devuelve una venta que vale",
            la_fila(de_la_92),
            Some(
                "a|92: la anulación de 2 de 22, por kilo f, en la 7 y de a1, \
                 devuelve venta -2 de 22, por kilo f, de una venta anulada en la - por -"
                    .to_owned(),
            ),
        ),
        (
            "devuelve otra anulación",
            la_fila("anula = id"),
            Some(
                "a|-: la anulación de 2 de 22, por kilo f, en la 7 y de a1, \
                 devuelve anulacion 2 de 22, por kilo f, de una venta anulada en la - por -"
                    .to_owned(),
            ),
        ),
        (
            "nadie anuló la venta",
            "DELETE FROM anulaciones".to_owned(),
            Some(
                "a|91: la anulación de 677 de 66, por kilo t, en la 7 y de a1, \
                 devuelve venta -677 de 66, por kilo t, de una venta anulada en la - por -"
                    .to_owned(),
            ),
        ),
        (
            "una línea no volvió",
            borrada.to_owned(),
            Some(no_volvio.to_owned()),
        ),
        (
            "no volvió, y cambió de forma antes de la venta",
            cambio_en(4),
            Some(no_volvio.to_owned()),
        ),
        (
            "no volvió, y cambió de forma después de anular",
            cambio_en(8),
            Some(no_volvio.to_owned()),
        ),
        // Estas dos están bien: la segunda, aunque haya vuelto a su forma.
        (
            "no volvió porque hoy va por kilo",
            format!(
                "{borrada} UPDATE productos SET se_vende_por = 'kilo' WHERE nombre = 'Pan francés'"
            ),
            None,
        ),
        (
            "no volvió porque cambió de forma en medio",
            cambio_en(6),
            None,
        ),
    ] {
        prueba.sql(&sembrar).await;
        let otra = preparar(conexion.clone());
        // Sembrarlo también descuadra el stock: aquí solo se mira lo de las anulaciones.
        let fallo = fallo_de(|| drop(otra)).unwrap_or_default();
        match dice {
            Some(dice) => assert!(
                fallo.contains(&format!("las anulaciones no cuadran: {dice}")),
                "{caso}: {fallo}"
            ),
            None => assert!(!fallo.contains("las anulaciones"), "{caso}: {fallo}"),
        }
        prueba
            .sql(
                "DELETE FROM anulaciones; INSERT INTO anulaciones SELECT * FROM copia.anulaciones;
                 ALTER TABLE movimientos_stock DISABLE TRIGGER mover_stock;
                 INSERT INTO movimientos_stock SELECT * FROM copia.movimientos
                     ON CONFLICT (bodega_id, id) DO UPDATE
                     SET producto_id = excluded.producto_id, tipo = excluded.tipo,
                         motivo = excluded.motivo, por_kilo = excluded.por_kilo,
                         cambio = excluded.cambio, version = excluded.version,
                         usuario_id = excluded.usuario_id, anula = excluded.anula;
                 ALTER TABLE movimientos_stock ENABLE TRIGGER mover_stock;
                 UPDATE productos p SET se_vende_por = c.se_vende_por
                   FROM copia.productos c WHERE c.id = p.id",
            )
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{caso}");
    }
}

/// Lo que responde `ventas_del_dia` se compara con las tablas al soltar `Prueba`: si a la tienda se
/// le esconde una venta o una anulación, la suma ya no es la del día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_si_la_lista_suma_otra_cosa_la_prueba_falla(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    for (id, importe) in [(0x91, 1700), (0x92, 230)] {
        prueba
            .sembrar_venta(QUIEN_A, Some(id), &[otro(importe)])
            .await;
        prueba.fechar(id, "2026-03-22 12:00:00").await;
    }
    prueba.sembrar_anulacion(QUIEN_A, 0x92).await;
    let suma = comun::hechas::del_dia(&prueba.base, A, "2026-03-22")
        .await
        .suma;
    assert_eq!((suma.vendido, suma.anuladas), (Dinero::centimos(1700), 1));
    for (tabla, regla) in [("ventas", "total <> 1700"), ("anulaciones", "false")] {
        let esconder = format!("CREATE POLICY escondida ON {tabla} AS RESTRICTIVE USING ({regla})");
        prueba.sql(&esconder).await;
        let otra = preparar(conexion.clone());
        let fallo = fallo_de(|| drop(otra)).unwrap_or_else(|| panic!("no falló: {tabla}"));
        assert!(
            fallo.contains("lo vendido no cuadra: a|2026-03-22: responde"),
            "{tabla}: {fallo}"
        );
        prueba
            .sql(&format!("DROP POLICY escondida ON {tabla}"))
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{tabla}");
    }
}
