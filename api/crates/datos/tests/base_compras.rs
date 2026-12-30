//! Spec 023, CA-19 a CA-23: completar lo pagado de una llegada, anular una compra y la lista, contra
//! PostgreSQL. Las cifras son las de `contrato/valores.md` («Completar», «Anular» y «La lista de compras»),
//! escritas a mano. Lo que cuesta un producto se lee siempre con `mb_tienda`: `mb_migra` ve también los costos
//! de las compras anuladas.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::compras::{
    anular_compra, completar, completar_en, compra_anulada, ids, intentar_anular_compra,
    intentar_completar,
};
use comun::hechas::dia;
use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar};
use comun::stock::{Cuenta, Llego, corregir, costo_de_ahora, recibir};
use comun::vendedores::{COMO_MARIA, MARIA, PIDE_A, quitado, quitar};
use comun::ventas::{ARROZ, YAPE, vendida, venta};
use comun::{A, B, DESDE_OTRO, Prueba, QUIEN_A, QUIEN_B, preparar, sin_permiso};
use datos::{
    Base, Completada, CompraAnulada, CompraHecha, ComprasDelMes, DeCompra, Guardado, Llegada,
    Motivo, Movido, Producto, Quien, SumaDeCompras, es_solo_ver,
};
use dominio::dia::Mes;
use dominio::productos::precio_de_venta;
use dominio::{Costo, Dinero};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const DISTRIBUIDORA: &str = "Distribuidora inventada";
const MOLINO: &str = "Molino inventado";

const JABON: Pedido = Pedido {
    id: 0xAA,
    nombre: "Jabón inventado",
    precio: 300,
    ..PAN
};

const DICIEMBRE: Mes = Mes {
    anio: 2026,
    mes: 12,
};

/// Lo que dice el dueño de una llegada, aunque no diga nada.
type DelDueno = Option<(Option<i64>, Option<&'static str>)>;

/// El dueño no dijo ni cuánto pagó ni a quién.
const SIN_DECIR: DelDueno = Some((None, None));

const fn pagada(pagado: i64) -> DelDueno {
    Some((Some(pagado), None))
}

/// Las dos bodegas, desde hace 30 días, y María en A.
async fn sembrada(conexion: PgConnectOptions) -> Prueba {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    prueba
        .sql("UPDATE bodegas SET creada_en = now() - interval '30 days'")
        .await;
    prueba
}

fn uid(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

const fn llego(id: u128, producto: Pedido, cantidad: i64, compra: DelDueno) -> Llego {
    Llego {
        id,
        producto: producto.id,
        por_kilo: producto.por_kilo,
        cantidad,
        precio: None,
        compra,
    }
}

/// El día en que se anota todo lo que no dice otra cosa: así nada depende de cuándo corre la prueba.
const EL_DIA: &str = "2026-12-22";

/// Recibe a las 9 de la mañana de [`EL_DIA`], y da el producto como quedó. Falla si no es una llegada nueva.
async fn llega(
    prueba: &Prueba,
    quien: Quien,
    id: u128,
    producto: Pedido,
    cantidad: i64,
    compra: DelDueno,
) -> Producto {
    let llegada = llego(id, producto, cantidad, compra);
    let movido = recibir(&prueba.base, quien, llegada).await;
    llego_el(prueba, quien.bodega, id, &format!("{EL_DIA} 09:00:00")).await;
    match movido {
        Movido::Nuevo(producto) => producto,
        otro => panic!("no se anotó {id:x}: {otro:?}"),
    }
}

/// Pone la hora de una llegada, en Lima.
async fn llego_el(prueba: &Prueba, bodega: Uuid, id: u128, en_lima: &str) {
    let orden = format!(
        "UPDATE movimientos_stock SET en = timestamp '{en_lima}' AT TIME ZONE 'America/Lima'
          WHERE bodega_id = '{bodega}' AND id = '{}'",
        uid(id)
    );
    prueba.sql(&orden).await;
}

/// Lo cuenta después: había `habia` y hay `hay`.
async fn cuenta(
    prueba: &Prueba,
    id: u128,
    producto: Pedido,
    [habia, hay]: [i64; 2],
    motivo: Motivo,
) {
    let cuenta = Cuenta {
        id,
        producto: producto.id,
        por_kilo: producto.por_kilo,
        habia,
        hay,
        motivo,
    };
    let movido = corregir(&prueba.base, QUIEN_A, cuenta).await;
    assert!(matches!(movido, Movido::Nuevo(_)), "{movido:?}");
}

/// Con cuántos quedó, según lo que baja la app, y lo que cuesta ahora, según el dueño.
async fn como_esta(prueba: &Prueba, producto: Pedido) -> (i64, Option<(i64, i64)>) {
    let (productos, _) = bajar(&prueba.base, A, 0).await;
    let el = productos.iter().find(|p| p.id == uid(producto.id));
    let costo = costo_de_ahora(&prueba.base, A, producto.id).await;
    (el.unwrap().stock, costo)
}

/// Una compra, como la dice la lista.
fn hecha(
    id: u128,
    producto: Pedido,
    cantidad: i64,
    (pagado, proveedor): (Option<i64>, Option<&str>),
    (dia, anoto): (&str, Option<&str>),
) -> CompraHecha {
    CompraHecha {
        id: uid(id),
        producto: uid(producto.id),
        nombre: producto.nombre.to_owned(),
        por_kilo: producto.por_kilo,
        cantidad,
        pagado: pagado.map(Dinero::centimos),
        proveedor: proveedor.map(str::to_owned),
        dia: dia.to_owned(),
        anoto: anoto.map(str::to_owned),
    }
}

/// Pasa a venderse de la otra forma, a ese precio.
async fn cambia_de_forma(
    prueba: &Prueba,
    producto: Pedido,
    edicion: i32,
    costo: Option<i64>,
) -> Producto {
    let otra = Pedido {
        edicion: Some(edicion),
        costo,
        ..producto
    };
    match guardar(&prueba.base, QUIEN_A, otra).await {
        Guardado::Editado(producto) => producto,
        otro => panic!("no cambió de forma: {otro:?}"),
    }
}

// --- CA-19: completar ---

/// La primera fila, con todo lo que deja: el costo lleva la `version` de esa llegada y dice de cuál es; el
/// stock, el producto y lo que baja la app no cambian; y en la bitácora, solo quién y cuál.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_completar_la_de_maria(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    llega(&prueba, QUIEN_A, 0x71, LECHE, 10, pagada(3800)).await;
    let de_maria = llega(&prueba, COMO_MARIA, 0x72, LECHE, 10, None).await;
    assert_eq!((de_maria.stock, de_maria.version), (20, 3));
    assert_eq!(como_esta(&prueba, LECHE).await, (20, Some((3800, 10))));
    let (libro, bitacora) = (prueba.libro().await, prueba.anotado().await.len());

    let completa = hecha(
        0x72,
        LECHE,
        10,
        (Some(4200), Some(DISTRIBUIDORA)),
        (EL_DIA, Some("María")),
    );
    let sale = completar(base, QUIEN_A, 0x72, 4200, Some(DISTRIBUIDORA)).await;
    assert_eq!(sale, Completada::Ahora(completa.clone()));
    // Lo que no enseña `Debug` se mira aparte: aquí se notaría si fallara lo de arriba.
    assert_eq!(completa.anoto.as_deref(), Some("María"));

    assert_eq!(como_esta(&prueba, LECHE).await, (20, Some((4200, 10))));
    assert_eq!(
        prueba.costos_que_valen(A).await,
        ["11|3800|10|unidad|2|71", "11|4200|10|unidad|3|72"]
    );
    // Quién lo escribió es el dueño, aunque la llegada es de María.
    assert_eq!(
        prueba.costos().await,
        ["a|11|3800|10|unidad|2|a1", "a|11|4200|10|unidad|3|a1"]
    );
    assert_eq!(
        prueba.compras().await,
        ["a|71|-|3800", "a|72|Distribuidora inventada|4200"]
    );
    assert_eq!(prueba.libro().await, libro);
    assert_eq!(bajar(base, A, 3).await, (vec![], false), "nada que bajar");
    // Pasó por el candado: subió la versión de la bodega.
    assert_eq!(prueba.contadores(A).await, "4 0");
    let anotado = prueba.anotado().await;
    assert_eq!(anotado.len(), bitacora + 1);
    assert!(
        anotado.contains(&"a|a1|d|compra_completada|72|-|-".to_owned()),
        "{anotado:?}"
    );
}

/// `anoto` sale del rol y no del nombre: el dueño va vacío aunque tenga uno, y un vendedor puesto a mano antes
/// de la 023, que no tiene, sale «Vendedor». Lo mismo al completar que en la lista.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_23_quien_la_anoto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    prueba.con_nombre(QUIEN_A.usuario, "Juan").await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET nombre = NULL WHERE id = '{MARIA}'"
        ))
        .await;
    for (id, quien, esperado) in [(0x71, QUIEN_A, None), (0x72, COMO_MARIA, Some("Vendedor"))] {
        llega(&prueba, quien, id, LECHE, 10, None).await;
        for vuelta in 0..2 {
            let sale = completar(base, QUIEN_A, id, 4200, None).await;
            let (Completada::Ahora(hecha) | Completada::Antes(hecha)) = sale else {
                panic!("{sale:?}");
            };
            assert_eq!(hecha.anoto.as_deref(), esperado, "{id:x}, {vuelta}");
        }
    }
    let vista = lista(base, A, DICIEMBRE, None).await.unwrap();
    let anotaron: Vec<_> = vista.compras.iter().map(|c| c.anoto.as_deref()).collect();
    assert_eq!(anotaron, [Some("Vendedor"), None]);
}

/// Las demás filas de «Completar» que cambian un costo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_no_pisa_lo_que_vino_despues(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    // Después llegan 10 por S/ 40.00: manda la última.
    creado(base, QUIEN_A, LECHE).await;
    llega(&prueba, COMO_MARIA, 0x71, LECHE, 10, None).await;
    llega(&prueba, QUIEN_A, 0x72, LECHE, 10, pagada(4000)).await;
    let sale = completar(base, QUIEN_A, 0x71, 4200, None).await;
    assert!(matches!(sale, Completada::Ahora(_)), "{sale:?}");
    assert_eq!(como_esta(&prueba, LECHE).await, (20, Some((4000, 10))));

    // Después el dueño escribe S/ 3.90 en «Editar».
    creado(base, QUIEN_A, ARROZ).await;
    llega(&prueba, COMO_MARIA, 0x73, ARROZ, 10, None).await;
    let escrito = Pedido {
        costo: Some(390),
        edicion: Some(1),
        ..ARROZ
    };
    guardar(base, QUIEN_A, escrito).await;
    assert_eq!(como_esta(&prueba, ARROZ).await, (10, Some((390, 1))));
    let sale = completar(base, QUIEN_A, 0x73, 4200, None).await;
    assert!(matches!(sale, Completada::Ahora(_)), "{sale:?}");
    assert_eq!(como_esta(&prueba, ARROZ).await, (10, Some((390, 1))));

    // Y de dos por completar, vale la que llegó última, se complete en el orden que se complete.
    creado(base, QUIEN_A, PAN).await;
    llega(&prueba, COMO_MARIA, 0x74, PAN, 50, None).await;
    llega(&prueba, COMO_MARIA, 0x75, PAN, 40, None).await;
    completar(base, QUIEN_A, 0x75, 900, None).await;
    completar(base, QUIEN_A, 0x74, 1000, None).await;
    assert_eq!(como_esta(&prueba, PAN).await, (90, Some((900, 40))));
}

/// 12 jabones del dueño, sin monto, por S/ 10.00: cada uno sale a S/ 0.83. Sin decir a quién, queda
/// sin proveedor, aunque antes tuviera uno; diciéndolo, ese.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_doce_jabones_a_83_centimos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, JABON).await;
    let con_proveedor = Some((None, Some(DISTRIBUIDORA)));
    for id in [0x71, 0x72] {
        llega(&prueba, QUIEN_A, id, JABON, 12, con_proveedor).await;
    }
    llega(&prueba, QUIEN_A, 0x73, JABON, 12, SIN_DECIR).await;
    // Lo vendido antes de completar no tenía costo, y sigue sin él.
    vendida(base, COMO_MARIA, &venta(0x91, &[(JABON.id, 1, 300)], YAPE)).await;
    for (id, dice, queda) in [
        (0x71, None, None),
        (0x72, Some(MOLINO), Some(MOLINO)),
        (0x73, None, None),
    ] {
        let sale = completar(base, QUIEN_A, id, 1000, dice).await;
        let esperada = hecha(id, JABON, 12, (Some(1000), queda), (EL_DIA, None));
        assert_eq!(sale, Completada::Ahora(esperada.clone()), "{id:x}");
        let sale = completar(base, QUIEN_A, id, 1000, dice).await;
        assert_eq!(sale, Completada::Antes(esperada.clone()), "{id:x}");
        // No decirlo es «sin proveedor»: si quedó con uno, es otra cosa.
        let sale = completar(base, QUIEN_A, id, 1000, None).await;
        let sin_el = match queda {
            None => Completada::Antes(esperada),
            Some(_) => Completada::ConOtrosDatos,
        };
        assert_eq!(sale, sin_el, "{id:x}");
    }
    assert_eq!(
        prueba.compras().await,
        ["a|71|-|1000", "a|72|Molino inventado|1000", "a|73|-|1000"]
    );
    // El que se borró al completar ya no es el suyo.
    let sale = completar(base, QUIEN_A, 0x71, 1000, Some(DISTRIBUIDORA)).await;
    assert_eq!(sale, Completada::ConOtrosDatos);
    assert_eq!(como_esta(&prueba, JABON).await, (35, Some((1000, 12))));
    vendida(base, COMO_MARIA, &venta(0x92, &[(JABON.id, 1, 300)], YAPE)).await;
    assert_eq!(
        prueba.lineas().await,
        [
            "a|91|1|aa|Jabón inventado|unidad|1|300|300|300|-|-1",
            "a|92|1|aa|Jabón inventado|unidad|1|300|300|300|83|-1"
        ]
    );
    assert_eq!(prueba.ganancias().await, ["-", "217"]);
    let hoy = prueba.hoy().await;
    // El resumen avisa de los S/ 3.00 que no se sabe cuánto dejaron.
    let de_hoy = prueba.segunda_cuenta(A, &hoy).await;
    let visto = comun::resumen::ver_resumen(base, A, &hoy).await;
    assert_eq!(visto, de_hoy);
}

/// Panes que llegaron por unidad y hoy van por kilo: el costo del kilo no cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_el_costo_del_kilo_no_cambia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    llega(&prueba, COMO_MARIA, 0x71, PAN, 50, None).await;
    let al_peso = Pedido {
        por_kilo: true,
        precio: 900,
        ..PAN
    };
    cambia_de_forma(&prueba, al_peso, 1, Some(600)).await;
    let de_antes = como_esta(&prueba, PAN).await;
    assert_eq!(de_antes, (0, Some((600, 1000))));
    let sale = completar(base, QUIEN_A, 0x71, 1000, None).await;
    let Completada::Ahora(hecha) = sale else {
        panic!("{sale:?}");
    };
    // La lista la cuenta como llegó.
    assert!(!hecha.por_kilo);
    assert_eq!(como_esta(&prueba, PAN).await, de_antes);
    let valen = prueba.costos_que_valen(A).await;
    assert!(
        valen.contains(&"22|1000|50|unidad|2|71".to_owned()),
        "{valen:?}"
    );
}

/// Las tres últimas filas: repetir, decir otra cosa y una anulada. Ninguna cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_repetir_y_decir_otra_cosa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    llega(&prueba, COMO_MARIA, 0x71, LECHE, 10, None).await;
    llega(&prueba, QUIEN_A, 0x72, LECHE, 10, pagada(3800)).await;
    llega(&prueba, COMO_MARIA, 0x73, LECHE, 10, None).await;
    completar(base, QUIEN_A, 0x71, 4200, Some(DISTRIBUIDORA)).await;
    prueba.sembrar_compra_anulada(QUIEN_A, 0x73, true).await;
    let foto = prueba.foto().await;
    let de_maria = hecha(
        0x71,
        LECHE,
        10,
        (Some(4200), Some(DISTRIBUIDORA)),
        (EL_DIA, Some("María")),
    );
    let del_dueno = hecha(0x72, LECHE, 10, (Some(3800), None), (EL_DIA, None));
    for (id, pagado, proveedor, esperado) in [
        (0x71, 4200, Some(DISTRIBUIDORA), Completada::Antes(de_maria)),
        (0x71, 4200, None, Completada::ConOtrosDatos),
        // Una que ya nació con su monto está completa.
        (0x72, 3800, None, Completada::Antes(del_dueno)),
        (0x71, 4201, Some(DISTRIBUIDORA), Completada::ConOtrosDatos),
        (0x71, 4201, None, Completada::ConOtrosDatos),
        (0x71, 4200, Some(MOLINO), Completada::ConOtrosDatos),
        (0x72, 3801, None, Completada::ConOtrosDatos),
        // Anulada, aunque nadie la completó.
        (0x73, 4200, None, Completada::Anulada),
        (0x99, 4200, None, Completada::NoExiste),
    ] {
        for quien in [QUIEN_A, DESDE_OTRO] {
            let sale = completar(base, quien, id, pagado, proveedor).await;
            assert_eq!(sale, esperado, "{id:x} {pagado} {proveedor:?}");
            assert_eq!(prueba.foto().await, foto, "{id:x} {pagado} {proveedor:?}");
        }
    }
    // Una completada que después se anuló también dice que está anulada, con los datos que sean.
    prueba.sembrar_compra_anulada(QUIEN_A, 0x71, true).await;
    for pagado in [4200, 4300] {
        let sale = completar(base, QUIEN_A, 0x71, pagado, None).await;
        assert_eq!(sale, Completada::Anulada);
    }
}

/// Lo que no es una llegada de esa bodega no existe, ni para completar ni para anular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_lo_que_no_es_una_llegada_tuya(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    for quien in [QUIEN_A, QUIEN_B] {
        creado(base, quien, LECHE).await;
    }
    llega(&prueba, QUIEN_A, 0x71, LECHE, 10, SIN_DECIR).await;
    llega(&prueba, QUIEN_B, 0x72, LECHE, 10, SIN_DECIR).await;
    cuenta(&prueba, 0x81, LECHE, [10, 12], Motivo::Conteo).await;
    vendida(base, QUIEN_A, &venta(0x91, &[(LECHE.id, 1, 450)], YAPE)).await;
    let vendido = prueba
        .texto("SELECT id::text FROM movimientos_stock WHERE tipo = 'venta'")
        .await;
    let foto = prueba.foto().await;
    for (que, id) in [
        ("la de B", uid(0x72)),
        ("una corrección", uid(0x81)),
        ("la venta", uid(0x91)),
        ("lo que movió la venta", vendido.parse().unwrap()),
        ("el producto", uid(LECHE.id)),
        ("ninguna", uid(0x99)),
    ] {
        let id = id.as_u128();
        let sale = completar(base, QUIEN_A, id, 4200, None).await;
        assert_eq!(sale, Completada::NoExiste, "completar {que}");
        let sale = anular_compra(base, QUIEN_A, id).await;
        assert_eq!(sale, CompraAnulada::NoExiste, "anular {que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
}

/// Dos bodegas con los mismos identificadores: lo de una no toca la otra, ni esconde su costo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_cada_bodega_lo_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    for quien in [QUIEN_A, QUIEN_B] {
        creado(base, quien, LECHE).await;
        llega(&prueba, quien, 0x71, LECHE, 10, pagada(3800)).await;
        llega(&prueba, quien, 0x72, LECHE, 10, SIN_DECIR).await;
    }
    completar(base, QUIEN_A, 0x72, 4200, None).await;
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((4200, 10)));
    assert_eq!(costo_de_ahora(base, B, LECHE.id).await, Some((3800, 10)));
    compra_anulada(base, QUIEN_A, 0x72).await;
    compra_anulada(base, QUIEN_A, 0x71).await;
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, None);
    assert_eq!(costo_de_ahora(base, B, LECHE.id).await, Some((3800, 10)));
    let (de_b, _) = bajar(base, B, 0).await;
    assert_eq!(de_b[0].stock, 20);
    assert_eq!(prueba.compras_anuladas().await, ["a|72|a1|5", "a|71|a1|6"]);
    let sale = completar(base, QUIEN_B, 0x72, 4000, None).await;
    assert!(matches!(sale, Completada::Ahora(_)), "{sale:?}");
    assert_eq!(costo_de_ahora(base, B, LECHE.id).await, Some((4000, 10)));
}

// --- CA-20: anular ---

/// 46 panes; llegan 50 por S/ 10.00 y se anula: 96 → 46, y queda sin costo, porque no había. Con todo lo que
/// deja: una fila en cada libro, de la misma versión y de quien la anuló, y nada se borra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_anular_deja_todo_como_estaba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    let antes = llega(&prueba, QUIEN_A, 0x71, PAN, 50, pagada(1000)).await;
    assert_eq!(como_esta(&prueba, PAN).await, (96, Some((1000, 50))));
    let bitacora = prueba.anotado().await.len();

    let (producto, resto) = compra_anulada(base, DESDE_OTRO, 0x71).await;
    let quedo = Producto {
        stock: 46,
        version: 4,
        ..antes
    };
    assert_eq!((&producto, resto), (&quedo, true));
    assert_eq!(como_esta(&prueba, PAN).await, (46, None));
    assert_eq!(prueba.compras_anuladas().await, ["a|71|a1|4"]);
    assert_eq!(
        prueba.libro().await,
        [
            "a|22|correccion|primer_conteo|unidad|46|2|a1",
            "a|22|llegada|-|unidad|50|3|a1",
            "a|22|anulacion|-|unidad|-50|4|a1",
        ]
    );
    // Ni la llegada ni su costo se tocan: el que migra los sigue viendo.
    assert_eq!(prueba.compras().await, ["a|71|-|1000"]);
    assert_eq!(prueba.costos().await, ["a|22|1000|50|unidad|3|a1"]);
    assert_eq!(prueba.costos_que_valen(A).await, Vec::<String>::new());
    // Los demás celulares se enteran del stock.
    assert_eq!(bajar(base, A, 3).await, (vec![quedo], false));
    let anotado = prueba.anotado().await;
    let de_anular = "a|a1|e|compra_anulada|71|-|-";
    let suyas = anotado.iter().filter(|f| *f == de_anular).count();
    assert_eq!((anotado.len(), suyas), (bitacora + 1, 1), "{anotado:?}");
}

/// De tres compras de leche, la del medio y la última: vale el costo de la última que queda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_vuelve_el_costo_de_la_ultima_que_vale(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    // 10 por S/ 38.00 y 10 por S/ 42.00: se anula la segunda.
    creado(base, QUIEN_A, LECHE).await;
    llega(&prueba, QUIEN_A, 0x71, LECHE, 10, pagada(3800)).await;
    llega(&prueba, QUIEN_A, 0x72, LECHE, 10, pagada(4200)).await;
    assert_eq!(como_esta(&prueba, LECHE).await, (20, Some((4200, 10))));
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x72).await;
    assert_eq!((producto.stock, resto), (10, true));
    assert_eq!(como_esta(&prueba, LECHE).await, (10, Some((3800, 10))));

    // Después de esas, otras 10 por S/ 40.00: se anula la de S/ 42.00.
    creado(base, QUIEN_A, ARROZ).await;
    for (id, pagado) in [(0x73, 3800), (0x74, 4200), (0x75, 4000)] {
        llega(&prueba, QUIEN_A, id, ARROZ, 10, pagada(pagado)).await;
    }
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x74).await;
    assert_eq!((producto.stock, resto), (20, true));
    assert_eq!(como_esta(&prueba, ARROZ).await, (20, Some((4000, 10))));
    // Y si después se anula la última, el de la primera: la del medio ya no vale.
    compra_anulada(base, QUIEN_A, 0x75).await;
    assert_eq!(como_esta(&prueba, ARROZ).await, (10, Some((3800, 10))));

    // El que se escribió en «Editar» no es de ninguna compra: anular la de antes no lo cambia.
    let escrito = Pedido {
        costo: Some(390),
        costo_visto: Some((3800, 10)),
        edicion: Some(1),
        ..ARROZ
    };
    guardar(base, QUIEN_A, escrito).await;
    compra_anulada(base, QUIEN_A, 0x73).await;
    assert_eq!(como_esta(&prueba, ARROZ).await, (0, Some((390, 1))));
}

/// 46; se anotan 50 dos veces y luego se cuentan 96: anular la repetida no toca el stock, y lo dice.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_si_alguien_conto_despues_el_stock_no_se_toca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    for id in [0x71, 0x72] {
        llega(&prueba, QUIEN_A, id, PAN, 50, pagada(1000)).await;
    }
    cuenta(&prueba, 0x81, PAN, [146, 96], Motivo::Conteo).await;
    let libro = prueba.libro().await;
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x72).await;
    assert_eq!((producto.stock, producto.contado, resto), (96, true, false));
    assert_eq!(como_esta(&prueba, PAN).await, (96, Some((1000, 50))));
    assert_eq!(prueba.costos_que_valen(A).await, ["22|1000|50|unidad|3|71"]);
    assert_eq!(prueba.libro().await, libro);
    assert_eq!(prueba.compras_anuladas().await, ["a|72|a1|6"]);

    // Cualquier motivo cuenta. Lo que se cuenta de otro producto, no.
    let motivos = [
        Motivo::Conteo,
        Motivo::SeMalogro,
        Motivo::SePerdio,
        Motivo::UsoPropio,
        Motivo::MalAnotado,
    ];
    creado(base, QUIEN_A, LECHE).await;
    creado(base, QUIEN_A, ARROZ).await;
    llega(&prueba, QUIEN_A, 0xA0, ARROZ, 10, pagada(3800)).await;
    let mut hay = 0;
    for (n, motivo) in (0..).zip(motivos) {
        llega(&prueba, QUIEN_A, 0xB0 + n, LECHE, 10, pagada(3800)).await;
        cuenta(&prueba, 0xC0 + n, LECHE, [hay + 10, hay + 9], motivo).await;
        hay += 9;
        let (producto, resto) = compra_anulada(base, QUIEN_A, 0xB0 + n).await;
        assert_eq!((producto.stock, resto), (hay, false), "{motivo:?}");
    }
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0xA0).await;
    assert_eq!((producto.stock, resto), (0, true));
}

/// 24; llegan 10; se venden 30: anular lo deja en −6. Vender, y anular una venta, no es contar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_lo_ya_vendido_deja_el_stock_bajo_cero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    prueba
        .sembrar_costo(QUIEN_A, LECHE.id, (390, 1), false, 2)
        .await;
    llega(&prueba, QUIEN_A, 0x71, LECHE, 10, pagada(4200)).await;
    let treinta = venta(0x91, &[(LECHE.id, 30, 450)], YAPE);
    let vendidas = vendida(base, COMO_MARIA, &treinta).await;
    assert_eq!(vendidas[0].stock, 4);
    prueba.vender(QUIEN_A, LECHE, 1).await;
    let otra = prueba.de_las_ventas(A, "v.id").await[1]
        .parse::<Uuid>()
        .unwrap();
    prueba.sembrar_anulacion(QUIEN_A, otra.as_u128()).await;
    let lineas = prueba.lineas().await;
    assert!(lineas[0].ends_with("|13500|12600|-30"), "{lineas:?}");

    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x71).await;
    assert_eq!((producto.stock, resto), (-6, true));
    assert_eq!(como_esta(&prueba, LECHE).await, (-6, Some((390, 1))));
    // El costo de lo ya vendido queda como estaba: S/ 126.00 por las 30.
    assert_eq!(prueba.lineas().await, lineas);
}

/// CO-08: hay 0, vende 2, llegan 10 y quedan 8. Anular la llegada lo deja otra vez en −2. Si nadie lo había
/// contado, los 10 que llegaron eran todo lo que había: queda en 0.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn co_08_ca_20_al_anular_la_llegada_vuelve_a_menos_2(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 0).await;
    prueba
        .sembrar_costo(QUIEN_A, LECHE.id, (380, 1), false, 2)
        .await;
    creado(base, QUIEN_A, ARROZ).await;
    for (producto, llegada, queda, al_final) in [(LECHE, 0x71, 8, -2), (ARROZ, 0x72, 10, 0)] {
        prueba.vender(QUIEN_A, producto, 2).await;
        assert_eq!(como_esta(&prueba, producto).await.0, -2);
        let recibido = llega(&prueba, COMO_MARIA, llegada, producto, 10, None).await;
        assert_eq!((recibido.stock, recibido.contado), (queda, true));
        let (producto, resto) = compra_anulada(base, QUIEN_A, llegada).await;
        assert_eq!(
            (producto.stock, producto.contado, resto),
            (al_final, true, true)
        );
    }
    assert_eq!(como_esta(&prueba, LECHE).await, (-2, Some((380, 1))));
}

/// Llegó por unidad y hoy va por kilo: ni el stock ni el costo del kilo cambian.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_lo_que_cambio_de_forma_no_se_resta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    llega(&prueba, QUIEN_A, 0x71, PAN, 50, pagada(1000)).await;
    let al_peso = Pedido {
        por_kilo: true,
        precio: 900,
        ..PAN
    };
    let kilos = cambia_de_forma(&prueba, al_peso, 1, Some(600)).await;
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x71).await;
    assert_eq!((producto, resto), (kilos, false));
    assert_eq!(como_esta(&prueba, PAN).await, (0, Some((600, 1000))));
}

/// Fue a kilo y volvió, y nadie contó: el cambio ya lo dejó en 0, así que anular no resta. Tampoco si después
/// llegó más: esa sí se resta, porque entre ella y su anulación no cambió nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_ir_a_kilo_y_volver_tampoco_resta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    llega(&prueba, QUIEN_A, 0x71, PAN, 50, pagada(1000)).await;
    let al_peso = Pedido {
        por_kilo: true,
        ..PAN
    };
    cambia_de_forma(&prueba, al_peso, 1, None).await;
    let vuelve = cambia_de_forma(&prueba, PAN, 2, None).await;
    assert_eq!((vuelve.stock, vuelve.contado), (0, false));
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x71).await;
    assert_eq!((producto.stock, producto.contado, resto), (0, false, false));
    let libro = prueba.libro().await;
    assert!(
        !libro.iter().any(|f| f.contains("|anulacion|")),
        "{libro:?}"
    );
    assert!(matches!(
        anular_compra(base, QUIEN_A, 0x71).await,
        CompraAnulada::Antes { resto: false, .. }
    ));

    llega(&prueba, QUIEN_A, 0x72, PAN, 20, pagada(400)).await;
    llega(&prueba, QUIEN_A, 0x73, PAN, 30, pagada(600)).await;
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x72).await;
    assert_eq!((producto.stock, resto), (30, true));
}

/// Anular no devuelve el precio, el vencimiento ni `contado`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_no_vuelven_el_precio_ni_el_vencimiento(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    let mut escritura = base.escribir(A).await.unwrap();
    let llegada = Llegada {
        id: uid(0x71),
        producto: uid(LECHE.id),
        por_kilo: false,
        cantidad: 10,
        precio: precio_de_venta(500),
        vence: Some(dia("2031-03-05")),
        compra: Some(DeCompra {
            pagado: Some(Costo::centimos(4200)),
            proveedor: None,
        }),
    };
    let recibido = escritura.recibir(QUIEN_A, llegada).await.unwrap();
    escritura.confirmar().await.unwrap();
    let Movido::Nuevo(recibido) = recibido else {
        panic!("{recibido:?}");
    };
    let (producto, resto) = compra_anulada(base, QUIEN_A, 0x71).await;
    let queda = Producto {
        stock: 0,
        version: 3,
        ..recibido
    };
    assert_eq!((&producto, resto), (&queda, true));
    assert_eq!(
        (
            queda.precio,
            queda.vence.as_deref(),
            queda.contado,
            queda.edicion
        ),
        (500, Some("2031-03-05"), true, 2)
    );
}

/// Anular otra vez, también desde otro celular: 200 con el producto de hoy, y `resto` dice qué pasó entonces.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_anular_otra_vez_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    llega(&prueba, QUIEN_A, 0x71, LECHE, 10, pagada(4200)).await;
    llega(&prueba, QUIEN_A, 0x72, PAN, 50, pagada(1000)).await;
    cuenta(&prueba, 0x81, PAN, [96, 40], Motivo::Conteo).await;
    assert!(compra_anulada(base, QUIEN_A, 0x71).await.1);
    assert!(!compra_anulada(base, QUIEN_A, 0x72).await.1);
    // Después se cuenta la leche y se vende pan: `resto` no cambia, y el producto va como está.
    cuenta(&prueba, 0x82, LECHE, [24, 20], Motivo::Conteo).await;
    prueba.vender(QUIEN_A, PAN, 1).await;
    let foto = prueba.foto().await;
    for (id, stock, restaba) in [(0x71, 20, true), (0x72, 39, false)] {
        for quien in [QUIEN_A, DESDE_OTRO] {
            let sale = anular_compra(base, quien, id).await;
            let CompraAnulada::Antes { producto, resto } = sale else {
                panic!("{id:x}: {sale:?}");
            };
            assert_eq!((producto.stock, resto), (stock, restaba), "{id:x}");
            assert_eq!(prueba.foto().await, foto);
        }
    }
}

/// Las dos cosas, a la misma: se completa y se anula, y el costo que duró ese rato ya no vale para nadie. Lo
/// que se vendió con él lo conserva.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_completar_y_despues_anular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    llega(&prueba, QUIEN_A, 0x71, LECHE, 10, pagada(3800)).await;
    llega(&prueba, COMO_MARIA, 0x72, LECHE, 10, None).await;
    let vende = |id| venta(id, &[(LECHE.id, 1, 450)], YAPE);
    vendida(base, COMO_MARIA, &vende(0x91)).await;
    completar(base, QUIEN_A, 0x72, 4200, None).await;
    vendida(base, COMO_MARIA, &vende(0x92)).await;
    compra_anulada(base, QUIEN_A, 0x72).await;
    vendida(base, COMO_MARIA, &vende(0x93)).await;
    // S/ 3.80, S/ 4.20 y otra vez S/ 3.80.
    assert_eq!(prueba.ganancias().await, ["70", "30", "70"]);
    assert_eq!(como_esta(&prueba, LECHE).await, (7, Some((3800, 10))));
}

/// «Solo ver»: ni completar ni anular guardan nada. Lo repetido se contesta igual, y lo que daría 404 o 409
/// se dice antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_en_solo_ver_no_se_guarda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    for id in [0x71, 0x72, 0x73] {
        llega(&prueba, COMO_MARIA, id, LECHE, 10, None).await;
    }
    completar(base, QUIEN_A, 0x71, 4200, None).await;
    compra_anulada(base, QUIEN_A, 0x72).await;
    let ayer = comun::ventas::ahora() - comun::ventas::DIA;
    prueba.vencer(A, ayer).await;
    let foto = prueba.foto().await;
    let sale = intentar_completar(base, QUIEN_A, 0x73, 4200, None).await;
    assert!(es_solo_ver(&sale.unwrap_err()));
    let sale = intentar_anular_compra(base, QUIEN_A, 0x73).await;
    assert!(es_solo_ver(&sale.unwrap_err()));
    let sale = completar(base, QUIEN_A, 0x71, 4200, None).await;
    assert!(matches!(sale, Completada::Antes(_)), "{sale:?}");
    let sale = completar(base, QUIEN_A, 0x72, 4200, None).await;
    assert_eq!(sale, Completada::Anulada);
    let sale = anular_compra(base, QUIEN_A, 0x72).await;
    assert!(matches!(sale, CompraAnulada::Antes { .. }), "{sale:?}");
    assert_eq!(prueba.foto().await, foto);
}

/// Todo o nada: sin su fila en la bitácora, o sin confirmar, no queda nada de ninguna de las dos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_todo_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    llega(&prueba, COMO_MARIA, 0x71, LECHE, 10, None).await;
    let foto = prueba.foto().await;
    let mut escritura = base.escribir(A).await.unwrap();
    let sale = completar_en(&mut escritura, QUIEN_A, 0x71, 4200, None).await;
    assert!(matches!(sale, Ok(Completada::Ahora(_))), "{sale:?}");
    let sale = escritura.anular_compra(QUIEN_A, uid(0x71)).await;
    assert!(matches!(sale, Ok(CompraAnulada::Ahora { .. })), "{sale:?}");
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);

    prueba
        .sql("ALTER TABLE bitacora ADD CONSTRAINT llena CHECK (false) NOT VALID")
        .await;
    let sale = intentar_completar(base, QUIEN_A, 0x71, 4200, None).await;
    assert!(sale.is_err(), "no avisó: {sale:?}");
    let sale = intentar_anular_compra(base, QUIEN_A, 0x71).await;
    assert!(sale.is_err(), "no avisó: {sale:?}");
    assert_eq!(prueba.foto().await, foto);
}

// --- CA-21: lo impide la base ---

/// Ninguna consulta de `mb_tienda` ve el costo de una compra anulada, tampoco una escrita a propósito para
/// eso, y los demás los ve todos. La compra se anula a mano: esto lo hace la base, y pasa desde la 0021.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_21_ninguna_consulta_ve_un_costo_anulado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    for quien in [QUIEN_A, QUIEN_B] {
        creado(base, quien, LECHE).await;
        for (id, pagado) in [(0x71, 3800), (0x72, 7319)] {
            llega(&prueba, quien, id, LECHE, 10, pagada(pagado)).await;
        }
    }
    // De qué llegada es cada uno: lo pone B2c, y aquí no hace falta.
    prueba
        .sql(
            "UPDATE costos k SET llegada_id = m.id FROM movimientos_stock m
              WHERE m.bodega_id = k.bodega_id AND m.version = k.version AND m.tipo = 'llegada'",
        )
        .await;
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((7319, 10)));
    prueba.sembrar_compra_anulada(QUIEN_A, 0x72, true).await;
    let llegada = uid(0x72);
    let consultas = [
        "SELECT pagado FROM costos ORDER BY version DESC".to_owned(),
        "SELECT max(pagado) FROM costos".to_owned(),
        format!("SELECT pagado FROM costos WHERE llegada_id = '{llegada}'"),
        "SELECT pagado FROM costos WHERE pagado = 7319".to_owned(),
        "SELECT k.pagado FROM compras c LEFT JOIN costos k
             ON k.bodega_id = c.bodega_id AND k.llegada_id = c.id WHERE k.pagado IS NOT NULL"
            .to_owned(),
        "SELECT (SELECT pagado FROM costos ORDER BY version DESC LIMIT 1) FROM bodegas".to_owned(),
        "SELECT pagado FROM costos UNION SELECT pagado FROM costos".to_owned(),
        "WITH k AS MATERIALIZED (SELECT * FROM costos) SELECT pagado FROM k".to_owned(),
        "SELECT c.pagado FROM productos p, LATERAL (SELECT pagado FROM costos
              WHERE producto_id = p.id ORDER BY version DESC LIMIT 1) c"
            .to_owned(),
        "SELECT sum(pagado)::bigint FROM costos GROUP BY producto_id".to_owned(),
    ];
    for (bodega, vistos) in [(A, false), (B, true)] {
        for consulta in &consultas {
            let mut tx = prueba.tienda.begin().await.unwrap();
            sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
                .bind(bodega.to_string())
                .execute(&mut *tx)
                .await
                .unwrap();
            let filas: Vec<Option<i64>> = sqlx::query_scalar(AssertSqlSafe(consulta.clone()))
                .fetch_all(&mut *tx)
                .await
                .unwrap();
            let secreto = filas.iter().flatten().any(|n| *n == 7319 || *n == 11_119);
            assert_eq!(secreto, vistos, "{bodega} {consulta}: {filas:?}");
        }
    }
    assert_eq!(como_esta(&prueba, LECHE).await, (10, Some((3800, 10))));
    assert_eq!(prueba.costos_que_valen(A).await, ["11|3800|10|unidad|2|71"]);
    assert_eq!(prueba.costos_que_valen(B).await.len(), 2);
    // Un costo que llegara después para esa misma compra tampoco se vería.
    let mut tx = prueba.tienda.begin().await.unwrap();
    let agrega = format!(
        "SELECT set_config('app.bodega_id', '{A}', true);
         INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id,
                             llegada_id)
         VALUES ('{A}', '{}', 7319, 10, false, 3, '{}', '{llegada}')",
        uid(LECHE.id),
        QUIEN_A.usuario
    );
    sqlx::raw_sql(AssertSqlSafe(agrega))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((3800, 10)));
}

/// «Permisos»: lo pagado se escribe una sola vez, donde estaba vacío, y el proveedor solo junto con él. Una
/// anulación no se cambia, no se borra y no elige su hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_21_lo_pagado_se_escribe_una_sola_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    creado(&prueba.base, QUIEN_A, LECHE).await;
    let con_proveedor = Some((None, Some(DISTRIBUIDORA)));
    llega(&prueba, QUIEN_A, 0x71, LECHE, 10, pagada(3800)).await;
    llega(&prueba, QUIEN_A, 0x72, LECHE, 10, con_proveedor).await;
    llega(&prueba, QUIEN_A, 0x73, LECHE, 10, pagada(3900)).await;
    prueba.sembrar_compra_anulada(QUIEN_A, 0x73, true).await;
    let foto = prueba.foto().await;
    let intentar = async |orden: &str| {
        let mut tx = prueba.tienda.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(A.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let hecho = sqlx::query(AssertSqlSafe(orden.to_owned()))
            .execute(&mut *tx)
            .await;
        tx.rollback().await.unwrap();
        hecho.map(|hecho| hecho.rows_affected())
    };
    // Donde ya dice cuánto, no toca ninguna fila; donde no, sin decirlo no se puede.
    let id = uid(0x71);
    for (orden, filas) in [
        (
            format!("UPDATE compras SET pagado = 1 WHERE id = '{id}'"),
            0,
        ),
        (
            format!("UPDATE compras SET proveedor = 'x' WHERE id = '{id}'"),
            0,
        ),
        (
            format!("UPDATE compras SET pagado = NULL WHERE id = '{id}'"),
            0,
        ),
        ("UPDATE compras SET pagado = 1".to_owned(), 1),
        (
            "UPDATE compras SET pagado = 1, proveedor = 'x'".to_owned(),
            1,
        ),
    ] {
        assert_eq!(intentar(&orden).await.unwrap(), filas, "{orden}");
    }
    for orden in [
        "UPDATE compras SET proveedor = 'x'",
        "UPDATE compras SET proveedor = NULL",
        "UPDATE compras SET id = id, pagado = 1",
        "UPDATE compras_anuladas SET en = en",
        "UPDATE compras_anuladas SET usuario_id = usuario_id",
        "UPDATE compras_anuladas SET version = version",
        "DELETE FROM compras_anuladas",
        "INSERT INTO compras_anuladas (en) VALUES (now())",
        "UPDATE costos SET llegada_id = NULL",
        "DELETE FROM compras",
    ] {
        assert!(sin_permiso(intentar(orden).await), "{orden}");
    }
    assert_eq!(prueba.foto().await, foto);
}

/// «Siempre cuadra» nota cada cosa que no puede pasar con una compra anulada, y no se queja de lo que está bien.
/// Se siembran a mano y no con `anular_compra`: aquí se prueba la comprobación. Pasa desde ya.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_21_cada_descuadre_de_una_compra_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion.clone()).await;
    creado(&prueba.base, QUIEN_A, LECHE).await;
    for id in [0x71, 0x72] {
        llega(&prueba, QUIEN_A, id, LECHE, 10, pagada(3800)).await;
    }
    prueba
        .sql(
            "UPDATE costos k SET llegada_id = m.id FROM movimientos_stock m
              WHERE m.version = k.version AND m.tipo = 'llegada'",
        )
        .await;
    cuenta(&prueba, 0x81, LECHE, [20, 20], Motivo::Conteo).await;
    llega(&prueba, QUIEN_A, 0x73, LECHE, 10, SIN_DECIR).await;
    // La 72, en la versión 3, no se resta porque contaron en la 4; la 73, en la 5, sí.
    prueba.sembrar_compra_anulada(QUIEN_A, 0x72, false).await;
    prueba.sembrar_compra_anulada(QUIEN_A, 0x73, true).await;
    let que_dice = || {
        let otra = preparar(conexion.clone());
        let fallo = catch_unwind(AssertUnwindSafe(|| drop(otra))).err();
        fallo.map(|f| f.downcast_ref::<String>().unwrap().clone())
    };
    assert_eq!(que_dice(), None);
    let restada = "UPDATE movimientos_stock SET";
    let la_resta = "WHERE tipo = 'anulacion'";
    let bien = "resta una llegada de 10 de 11, por kilo f, de una compra anulada en la 7 por a1";
    for (sembrar, deshacer, dice) in [
        (
            format!("{restada} cambio = -9 {la_resta}"),
            format!("{restada} cambio = -10 {la_resta}"),
            format!("a|73: la anulación de -9 de 11, por kilo f, en la 7 y de a1, {bien}"),
        ),
        (
            format!("{restada} version = 6 {la_resta}"),
            format!("{restada} version = 7 {la_resta}"),
            format!("a|73: la anulación de -10 de 11, por kilo f, en la 6 y de a1, {bien}"),
        ),
        (
            format!("{restada} usuario_id = '{MARIA}' {la_resta}"),
            format!("{restada} usuario_id = '{}' {la_resta}", QUIEN_A.usuario),
            format!("a|73: la anulación de -10 de 11, por kilo f, en la 7 y de a2, {bien}"),
        ),
        // El libro devuelve una llegada que nadie anuló.
        (
            format!("{restada} anula = '{}' {la_resta}", uid(0x71)),
            format!("{restada} anula = '{}' {la_resta}", uid(0x73)),
            "resta una llegada de 10 de 11, por kilo f, de una compra anulada en la - por -".to_owned(),
        ),
        (
            format!("{restada} motivo = 'cambio_de_forma' WHERE motivo = 'conteo'"),
            format!("{restada} motivo = 'conteo' WHERE motivo = 'cambio_de_forma'"),
            // Cambiar de forma en medio vale lo mismo que contar.
            String::new(),
        ),
        (
            format!(
                "{restada} motivo = 'cambio_de_forma', version = 6 WHERE motivo = 'conteo'"
            ),
            format!("{restada} motivo = 'conteo', version = 4 WHERE motivo = 'cambio_de_forma'"),
            "a|73: se restó, y lo contaron o cambió de forma después de llegar".to_owned(),
        ),
        (
            format!("{restada} version = 2 WHERE motivo = 'conteo'"),
            format!("{restada} version = 4 WHERE motivo = 'conteo'"),
            "a|72: no se restó, y ni lo contaron ni cambió de forma después de llegar".to_owned(),
        ),
        (
            format!("{restada} version = 6 WHERE motivo = 'conteo'"),
            format!("{restada} version = 4 WHERE motivo = 'conteo'"),
            "a|73: se restó, y lo contaron o cambió de forma después de llegar".to_owned(),
        ),
        (
            format!("UPDATE compras_anuladas SET id = '{}' WHERE version = 6", uid(0x81)),
            format!("UPDATE compras_anuladas SET id = '{}' WHERE version = 6", uid(0x72)),
            "a|81: se anuló como compra y es una correccion".to_owned(),
        ),
        (
            "UPDATE costos SET cantidad = 11 WHERE version = 2".to_owned(),
            "UPDATE costos SET cantidad = 10 WHERE version = 2".to_owned(),
            "a|71: su costo es 11 de 11, por kilo f, en la 2, y llegaron 10 de 11, por kilo f, en la 2"
                .to_owned(),
        ),
        // La base deja de esconder lo anulado, o esconde de más.
        (
            "ALTER POLICY valen ON costos USING (true)".to_owned(),
            format!("ALTER POLICY valen ON costos USING ({COMO_VALEN})"),
            "los costos no cuadran: a: la tienda ve 1 de una compra anulada".to_owned(),
        ),
        (
            "ALTER POLICY valen ON costos USING (llegada_id IS NULL)".to_owned(),
            format!("ALTER POLICY valen ON costos USING ({COMO_VALEN})"),
            "los costos no cuadran: a: la tienda no ve 1 que valen".to_owned(),
        ),
    ] {
        prueba.sql(&sembrar).await;
        let fallo = que_dice().unwrap_or_default();
        prueba.sql(&deshacer).await;
        assert_eq!(fallo.is_empty(), dice.is_empty(), "{sembrar}: {fallo}");
        assert!(fallo.contains(&dice), "{sembrar}: {fallo}");
        assert_eq!(que_dice(), None, "{deshacer}");
    }
}

/// La regla de la 0021.
const COMO_VALEN: &str = "llegada_id IS NULL
    OR NOT EXISTS (SELECT FROM compras_anuladas a
                    WHERE a.bodega_id = costos.bodega_id AND a.id = costos.llegada_id)";

// --- CA-22: repetir la llegada ---

/// María repite la suya después de que el dueño la completó, y después de que la anuló: es la misma, y no
/// nota nada. No suma otra vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_22_maria_repite_su_llegada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    let suya = llego(0x71, LECHE, 10, None);
    let recibido = recibir(base, COMO_MARIA, suya).await;
    let Movido::Nuevo(diez) = recibido else {
        panic!("{recibido:?}");
    };
    let repite = async || recibir(base, COMO_MARIA, suya).await;
    completar(base, QUIEN_A, 0x71, 4200, Some(DISTRIBUIDORA)).await;
    assert_eq!(repite().await, Movido::Repetido(diez.clone()));
    let (cero, _) = compra_anulada(base, QUIEN_A, 0x71).await;
    let foto = prueba.foto().await;
    assert_eq!(repite().await, Movido::Repetido(cero.clone()));
    assert_eq!(
        cero,
        Producto {
            stock: 0,
            version: 4,
            ..diez
        }
    );
    assert_eq!(prueba.foto().await, foto);
    // Con otra cantidad sigue siendo otro pedido.
    let otra = Llego {
        cantidad: 11,
        ..suya
    };
    let sale = recibir(base, COMO_MARIA, otra).await;
    assert_eq!(sale, Movido::YaGuardado(cero));
}

/// Por la ruta del dueño, lo que el pedido no dice no se compara; lo que dice, sí. Igual después de anularla.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_22_el_dueno_repite_una_llegada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    llega(&prueba, COMO_MARIA, 0x71, LECHE, 10, None).await;
    // El dueño dijo a quién y no cuánto; al completarla corrige el proveedor.
    let con_molino = Some((None, Some(MOLINO)));
    llega(&prueba, QUIEN_A, 0x72, LECHE, 10, con_molino).await;
    // Mientras no dice cuánto, otro proveedor es otro pedido.
    for (compra, es_la_misma) in [
        (con_molino, true),
        (SIN_DECIR, true),
        (Some((None, Some(DISTRIBUIDORA))), false),
        (pagada(4200), false),
    ] {
        let sale = recibir(base, QUIEN_A, llego(0x72, LECHE, 10, compra)).await;
        assert_eq!(
            matches!(sale, Movido::Repetido(_)),
            es_la_misma,
            "{compra:?}: {sale:?}"
        );
    }
    for id in [0x71, 0x72] {
        completar(base, QUIEN_A, id, 4200, Some(DISTRIBUIDORA)).await;
    }
    for anulada in [false, true] {
        for id in [0x71, 0x72] {
            if anulada {
                compra_anulada(base, QUIEN_A, id).await;
            }
            let foto = prueba.foto().await;
            for (compra, es_la_misma) in [
                (None, true),
                (SIN_DECIR, true),
                (pagada(4200), true),
                (Some((None, Some(DISTRIBUIDORA))), true),
                (Some((Some(4200), Some(DISTRIBUIDORA))), true),
                (pagada(4201), false),
                // Sin monto no se mira a quién: pudo corregirse al completar.
                (con_molino, true),
                (Some((Some(4200), Some(MOLINO))), false),
                (Some((Some(4201), Some(DISTRIBUIDORA))), false),
            ] {
                let sale = recibir(base, QUIEN_A, llego(id, LECHE, 10, compra)).await;
                let caso = format!("{id:x}, anulada: {anulada}, {compra:?}: {sale:?}");
                assert_eq!(matches!(sale, Movido::Repetido(_)), es_la_misma, "{caso}");
                assert_eq!(
                    matches!(sale, Movido::YaGuardado(_)),
                    !es_la_misma,
                    "{caso}"
                );
                assert_eq!(prueba.foto().await, foto, "{caso}");
            }
        }
    }
}

// --- CA-23: la lista ---

async fn lista(
    base: &Base,
    bodega: Uuid,
    mes: Mes,
    despues_de: Option<u128>,
) -> Option<ComprasDelMes> {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura
        .compras_del_mes(dia("2026-12-22"), mes, despues_de.map(uid))
        .await
        .unwrap()
}

const fn suma(compras: i64, pagado: i64, sin_monto: i64) -> SumaDeCompras {
    SumaDeCompras {
        compras,
        pagado: Dinero::centimos(pagado),
        sin_monto,
    }
}

/// La tabla de «La lista de compras», cifra por cifra, con las de diciembre de la 016.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_23_la_lista_cifra_por_cifra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let papa = comun::ventas::PAPA;
    let gaseosa = comun::ventas::GASEOSA;
    for producto in [PAN, LECHE, papa, JABON, gaseosa] {
        creado(base, QUIEN_A, producto).await;
    }
    let sin_monto = Some((None, Some(DISTRIBUIDORA)));
    let leches = Some((Some(4200), Some(DISTRIBUIDORA)));
    for (id, quien, producto, cantidad, compra, en_lima) in [
        (4, QUIEN_A, JABON, 12, sin_monto, "2026-12-18 09:00:00"),
        (
            3,
            QUIEN_A,
            papa,
            20_000,
            pagada(4500),
            "2026-12-19 09:00:00",
        ),
        (5, COMO_MARIA, gaseosa, 6, None, "2026-12-20 09:00:00"),
        (2, QUIEN_A, LECHE, 10, leches, "2026-12-22 09:00:00"),
        (1, QUIEN_A, PAN, 50, pagada(1000), "2026-12-22 11:00:00"),
    ] {
        llega(&prueba, quien, id, producto, cantidad, compra).await;
        llego_el(&prueba, A, id, en_lima).await;
    }
    let maria = Some("María");
    let pan = hecha(1, PAN, 50, (Some(1000), None), ("2026-12-22", None));
    let leche = hecha(
        2,
        LECHE,
        10,
        (Some(4200), Some(DISTRIBUIDORA)),
        ("2026-12-22", None),
    );
    let sin_completar = hecha(5, gaseosa, 6, (None, None), ("2026-12-20", maria));
    let papas = hecha(3, papa, 20_000, (Some(4500), None), ("2026-12-19", None));
    let jabon = hecha(
        4,
        JABON,
        12,
        (None, Some(DISTRIBUIDORA)),
        ("2026-12-18", None),
    );
    let mira = async || lista(base, A, DICIEMBRE, None).await.unwrap();

    let vista = mira().await;
    assert_eq!(vista.suma, suma(5, 9700, 2));
    assert_eq!(
        vista.compras,
        [
            pan.clone(),
            leche,
            sin_completar.clone(),
            papas.clone(),
            jabon.clone()
        ]
    );

    let completa = CompraHecha {
        pagado: Some(Dinero::centimos(1500)),
        ..sin_completar
    };
    let sale = completar(base, QUIEN_A, 5, 1500, None).await;
    assert_eq!(sale, Completada::Ahora(completa.clone()));
    let vista = mira().await;
    assert_eq!(vista.suma, suma(5, 11_200, 1));
    assert_eq!(vista.compras[2], completa);

    compra_anulada(base, QUIEN_A, 2).await;
    let vista = mira().await;
    assert_eq!(vista.suma, suma(4, 7000, 1));
    assert_eq!(vista.compras, [pan, completa.clone(), papas, jabon]);
    assert!(!vista.hay_mas);

    // A María le quitan el acceso: lo que anotó sigue diciendo su nombre.
    quitado(quitar(base, PIDE_A, MARIA).await);
    assert_eq!(mira().await.compras[1], completa);
    // Uno puesto a mano antes de la 023 no tiene nombre.
    prueba
        .sql("UPDATE usuarios SET nombre = NULL WHERE rol = 'vendedor'")
        .await;
    assert_eq!(mira().await.compras[1].anoto.as_deref(), Some("Vendedor"));
}

/// Los meses vecinos: cuenta el que solo tiene algo de un vendedor, y no el que solo tiene algo anulado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_23_los_meses_vecinos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    for (id, quien, compra, en_lima) in [
        // Los bordes son los de Lima: el último segundo de octubre y el primero de diciembre.
        (1, COMO_MARIA, None, "2026-09-30 23:59:59.999"),
        (2, QUIEN_A, pagada(100), "2026-10-31 23:59:59.999"),
        (3, QUIEN_A, pagada(100), "2026-11-15 12:00:00"),
        (4, COMO_MARIA, None, "2026-12-01 00:00:00"),
        (5, QUIEN_A, pagada(100), "2026-12-31 23:59:59.999"),
    ] {
        llega(&prueba, quien, id, PAN, 1, compra).await;
        llego_el(&prueba, A, id, en_lima).await;
    }
    let base = &prueba.base;
    let mira = async |mes: i32, esperados: [Option<&str>; 2], hay: &[u128]| {
        let mes = Mes { anio: 2026, mes };
        let vista = lista(base, A, mes, None).await.unwrap();
        assert_eq!(
            [vista.anterior.as_deref(), vista.siguiente.as_deref()],
            esperados,
            "{mes:?}"
        );
        assert_eq!(ids(&vista.compras), hay, "{mes:?}");
        assert_eq!(vista.suma.compras, i64::try_from(hay.len()).unwrap());
    };
    mira(12, [Some("2026-11"), None], &[5, 4]).await;
    mira(11, [Some("2026-10"), Some("2026-12")], &[3]).await;
    mira(9, [None, Some("2026-10")], &[1]).await;
    compra_anulada(base, QUIEN_A, 3).await;
    compra_anulada(base, QUIEN_A, 2).await;
    mira(12, [Some("2026-09"), None], &[5, 4]).await;
    mira(11, [Some("2026-09"), Some("2026-12")], &[]).await;
    mira(9, [None, Some("2026-12")], &[1]).await;
}

/// 52 en el mes, dos de ellas anuladas: caben justas en una página. Se sigue desde cualquiera, también desde
/// una de María o una que se anuló mientras tanto; desde lo que no es una llegada, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_23_las_paginas_sin_lo_anulado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    creado(base, QUIEN_B, PAN).await;
    for id in 1..=52 {
        let (quien, compra) = if id % 5 == 0 {
            (COMO_MARIA, None)
        } else {
            (QUIEN_A, pagada(100))
        };
        llega(&prueba, quien, id, PAN, 1, compra).await;
    }
    llega(&prueba, QUIEN_B, 0x99, PAN, 1, SIN_DECIR).await;
    cuenta(&prueba, 0x81, PAN, [52, 52], Motivo::Conteo).await;
    // Todas a la misma hora: manda el `id`.
    prueba
        .sql("UPDATE movimientos_stock SET en = timestamptz '2026-12-22 10:00:00+00'")
        .await;
    let mira = async |despues_de| {
        let vista = lista(base, A, DICIEMBRE, despues_de).await.unwrap();
        (ids(&vista.compras), vista.suma, vista.hay_mas)
    };
    let (vistas, todas, hay_mas) = mira(None).await;
    assert_eq!((vistas.len(), hay_mas), (50, true));
    // 42 a S/ 1.00 y las 10 de María.
    assert_eq!(todas, suma(52, 4200, 10));
    for id in [51, 30] {
        compra_anulada(base, QUIEN_A, id).await;
    }
    let quedan: Vec<u128> = (1..=52).rev().filter(|id| ![51, 30].contains(id)).collect();
    let de_todas = suma(50, 4100, 9);
    assert_eq!(mira(None).await, (quedan.clone(), de_todas, false));
    // Desde la 45, que es de María, y desde la 30, que ya no está en la lista.
    for (desde, hay) in [(45, 43), (30, 29)] {
        let (vistas, suma, hay_mas) = mira(Some(desde)).await;
        assert_eq!(vistas, quedan[quedan.len() - hay..], "desde {desde}");
        assert_eq!((suma, hay_mas), (de_todas, false));
    }
    for ajena in [0x99, 0x81, 0xFFFF] {
        assert_eq!(
            lista(base, A, DICIEMBRE, Some(ajena)).await,
            None,
            "{ajena:x}"
        );
    }
}

/// El día que responde completar es el de Lima, sea cual sea la zona de la conexión.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_23_el_dia_al_completar_es_el_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion.clone()).await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    for (id, zona, en_lima, el_dia) in [
        (1, "UTC", "2026-12-01 23:59:59.999", "2026-12-01"),
        (2, "Asia/Tokyo", "2026-12-31 20:00:00", "2026-12-31"),
        (3, "America/Lima", "2026-12-02 00:00:00", "2026-12-02"),
    ] {
        llega(&prueba, COMO_MARIA, id, PAN, 1, None).await;
        llego_el(&prueba, A, id, en_lima).await;
        let tienda = PgPoolOptions::new().max_connections(1).connect_lazy_with(
            conexion
                .clone()
                .username("mb_tienda")
                .options([("TimeZone", zona)]),
        );
        let base = Base::desde_grupos(tienda.clone(), tienda);
        for vuelta in 0..2 {
            let sale = completar(&base, QUIEN_A, id, 100, None).await;
            let (Completada::Ahora(hecha) | Completada::Antes(hecha)) = sale else {
                panic!("{sale:?}");
            };
            assert_eq!(hecha.dia, el_dia, "{zona}, {vuelta}");
        }
    }
}
