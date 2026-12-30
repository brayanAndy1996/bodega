//! Spec 023, CA-19, CA-20 y CA-22: anular y completar una compra mientras se vende, se cuenta, llega más o se
//! repite lo mismo desde otro celular, contra PostgreSQL. Los dos esperan el candado de la bodega y se los ve en
//! `pg_stat_activity`: cada orden se prueba aparte y nada depende de lo rápida que sea la máquina. Un error de
//! la base, como un interbloqueo, hace fallar la prueba.
//!
//! En cada una hay 24 leches a S/ 3.90; llegan 10 por S/ 42.00, y entonces se cruzan los dos pedidos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::compras::{intentar_anular_compra, intentar_completar};
use comun::productos::{LECHE, Pedido, bajar, intentar};
use comun::stock::{Cuenta, Llego, costo_de_ahora, intentar_corregir, intentar_recibir, recibir};
use comun::ventas::{YAPE, intentar_vender, venta};
use comun::{Prueba, a_la_vez, en_ese_orden, preparar};
use datos::{Base, Completada, CompraAnulada, Guardado, Motivo, Movido, Quien, Vendido, motivo};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// La llegada que se completa o se anula, y otra.
const LLEGADA: u128 = 0x71;
const OTRA: u128 = 0x72;

const DIEZ: Llego = Llego {
    id: LLEGADA,
    producto: LECHE.id,
    por_kilo: false,
    cantidad: 10,
    precio: None,
    compra: Some((Some(4200), None)),
};

#[derive(Clone, Copy, Debug)]
enum Hace {
    Anula,
    Completa(i64),
    Vende(i64),
    /// Dice que había tantas y que hay tantas.
    Cuenta(i64, i64),
    /// Otras 10 por S/ 40.00.
    Llega,
    /// La misma llegada, como la repite un vendedor.
    Repite,
    PasaAKilo,
}

/// Qué respondió: una palabra y el stock que dijo.
async fn hacer(base: Base, quien: Quien, hace: Hace) -> String {
    let sale: Result<String, datos::Error> = match hace {
        Hace::Anula => {
            let sale = intentar_anular_compra(&base, quien, LLEGADA).await;
            sale.map(|sale| match sale {
                CompraAnulada::Ahora { producto, resto } => {
                    format!("anulada, {}, {resto}", producto.stock)
                }
                CompraAnulada::Antes { producto, resto } => {
                    format!("ya anulada, {}, {resto}", producto.stock)
                }
                CompraAnulada::NoExiste => "no existe".to_owned(),
            })
        }
        Hace::Completa(pagado) => {
            let sale = intentar_completar(&base, quien, LLEGADA, pagado, None).await;
            sale.map(|sale| match sale {
                Completada::Ahora(hecha) | Completada::Antes(hecha)
                    if hecha.pagado.map(dominio::Dinero::en_centimos) != Some(pagado) =>
                {
                    format!("dice otro monto: {hecha:?}")
                }
                Completada::Ahora(_) => "completada".to_owned(),
                Completada::Antes(_) => "ya completada".to_owned(),
                Completada::ConOtrosDatos => "con otros datos".to_owned(),
                Completada::Anulada => "está anulada".to_owned(),
                Completada::NoExiste => "no existe".to_owned(),
            })
        }
        Hace::Vende(cantidad) => {
            let pedida = venta(0x91, &[(LECHE.id, cantidad, 450)], YAPE);
            let sale = intentar_vender(&base, quien, &pedida).await;
            sale.map(|sale| match sale {
                Vendido::Nueva(productos) => format!("vendida, {}", productos[0].stock),
                otro => format!("{otro:?}"),
            })
        }
        Hace::Cuenta(habia, hay) => {
            let cuenta = Cuenta {
                id: 0x81,
                producto: LECHE.id,
                por_kilo: false,
                habia,
                hay,
                motivo: Motivo::Conteo,
            };
            intentar_corregir(&base, quien, cuenta).await.map(movido)
        }
        Hace::Llega => {
            let otra = Llego {
                id: OTRA,
                compra: Some((Some(4000), None)),
                ..DIEZ
            };
            intentar_recibir(&base, quien, otra).await.map(movido)
        }
        Hace::Repite => {
            let suya = Llego {
                compra: None,
                ..DIEZ
            };
            intentar_recibir(&base, quien, suya).await.map(movido)
        }
        Hace::PasaAKilo => {
            let al_peso = Pedido {
                por_kilo: true,
                edicion: Some(1),
                ..LECHE
            };
            let sale = intentar(&base, quien, al_peso).await;
            sale.map(|sale| match sale {
                Guardado::Editado(producto) => format!("a kilo, {}", producto.stock),
                otro => format!("{otro:?}"),
            })
        }
    };
    sale.unwrap_or_else(|error| motivo(&error))
}

fn movido(sale: Movido) -> String {
    match sale {
        Movido::Nuevo(producto) => format!("movido, {}", producto.stock),
        Movido::Repetido(producto) => format!("repetido, {}", producto.stock),
        Movido::StockCambiado(producto) => format!("había otra cosa, {}", producto.stock),
        otro => format!("{otro:?}"),
    }
}

/// Otra bodega con sus 24 leches a S/ 3.90 y las 10 que llegaron: sin lo pagado, si las anotó un vendedor.
async fn bodega(prueba: &Prueba, n: u16, pagado: Option<i64>) -> Quien {
    let quien = prueba.otra_bodega(n).await;
    prueba.con_stock(quien, LECHE, 24).await;
    prueba
        .sembrar_costo(quien, LECHE.id, (390, 1), false, 2)
        .await;
    let llegada = Llego {
        compra: pagado.map(|pagado| (Some(pagado), None)),
        ..DIEZ
    };
    let sale = recibir(&prueba.base, quien, llegada).await;
    assert_eq!(movido(sale), "movido, 34");
    quien
}

/// El stock, lo que cuesta ahora y lo que costaron las que se vendieron.
async fn como_quedo(prueba: &Prueba, bodega: Uuid) -> (i64, Option<(i64, i64)>, Vec<String>) {
    let (productos, _) = bajar(&prueba.base, bodega, 0).await;
    let costo = costo_de_ahora(&prueba.base, bodega, LECHE.id).await;
    let vendido =
        format!("SELECT coalesce(costo::text, '-') FROM venta_lineas WHERE bodega_id = '{bodega}'");
    (productos[0].stock, costo, prueba.textos(&vendido).await)
}

/// Dos pedidos en orden, qué responde cada uno, y cómo queda.
type Caso = (
    [Hace; 2],
    [&'static str; 2],
    (i64, Option<(i64, i64)>, &'static [&'static str]),
);

async fn se_cruzan(prueba: &Prueba, quien: Quien, caso: &Caso) {
    let (pedidos, responden, (stock, costo, vendido)) = caso;
    let salen = en_ese_orden(prueba, quien.bodega, *pedidos, |base, hace| {
        hacer(base, quien, hace)
    })
    .await;
    assert_eq!(salen, *responden, "{pedidos:?}");
    let quedo = como_quedo(prueba, quien.bodega).await;
    let vendido = vendido.iter().map(|c| (*c).to_owned()).collect();
    assert_eq!(quedo, (*stock, *costo, vendido), "{pedidos:?}");
}

/// Cien rondas de anular contra vender, contar y otra llegada, cada una en los dos órdenes. El stock es
/// siempre la suma de su libro: lo mira [`Prueba`] al soltarse.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_cien_rondas_de_anular_mientras_pasa_algo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const VALE: Option<(i64, i64)> = Some((390, 1));
    let prueba = preparar(conexion);
    // 30 leches cuestan S/ 117.00 antes de esa compra, y S/ 126.00 con ella.
    let casos: [Caso; 10] = [
        (
            [Hace::Anula, Hace::Vende(30)],
            ["anulada, 24, true", "vendida, -6"],
            (-6, VALE, &["11700"]),
        ),
        (
            [Hace::Vende(30), Hace::Anula],
            ["vendida, 4", "anulada, -6, true"],
            (-6, VALE, &["12600"]),
        ),
        // Contó 30 viendo 34: si la anulación entró antes, ya no hay lo que veía.
        (
            [Hace::Anula, Hace::Cuenta(34, 30)],
            ["anulada, 24, true", "había otra cosa, 24"],
            (24, VALE, &[]),
        ),
        (
            [Hace::Cuenta(34, 30), Hace::Anula],
            ["movido, 30", "anulada, 30, false"],
            (30, VALE, &[]),
        ),
        (
            [Hace::Anula, Hace::Llega],
            ["anulada, 24, true", "movido, 34"],
            (34, Some((4000, 10)), &[]),
        ),
        (
            [Hace::Llega, Hace::Anula],
            ["movido, 44", "anulada, 34, true"],
            (34, Some((4000, 10)), &[]),
        ),
        // Además de lo que pide el criterio: repetir la llegada (CA-22) y cambiar de forma.
        (
            [Hace::Anula, Hace::Repite],
            ["anulada, 24, true", "repetido, 24"],
            (24, VALE, &[]),
        ),
        (
            [Hace::Repite, Hace::Anula],
            ["repetido, 34", "anulada, 24, true"],
            (24, VALE, &[]),
        ),
        (
            [Hace::Anula, Hace::PasaAKilo],
            ["anulada, 24, true", "a kilo, 0"],
            (0, None, &[]),
        ),
        (
            [Hace::PasaAKilo, Hace::Anula],
            ["a kilo, 0", "anulada, 0, false"],
            (0, None, &[]),
        ),
    ];
    for n in 0..100_u16 {
        let quien = bodega(&prueba, n, Some(4200)).await;
        se_cruzan(&prueba, quien, &casos[usize::from(n) % casos.len()]).await;
    }
}

/// Completar contra anular, vender, otra llegada y otra que completa, en los dos órdenes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_completar_mientras_pasa_algo(_: PgPoolOptions, conexion: PgConnectOptions) {
    const DE_ANTES: Option<(i64, i64)> = Some((390, 1));
    const COMPLETA: Option<(i64, i64)> = Some((4200, 10));
    let prueba = preparar(conexion);
    let casos: [Caso; 9] = [
        (
            [Hace::Completa(4200), Hace::Anula],
            ["completada", "anulada, 24, true"],
            (24, DE_ANTES, &[]),
        ),
        (
            [Hace::Anula, Hace::Completa(4200)],
            ["anulada, 24, true", "está anulada"],
            (24, DE_ANTES, &[]),
        ),
        (
            [Hace::Completa(4200), Hace::Vende(1)],
            ["completada", "vendida, 33"],
            (33, COMPLETA, &["420"]),
        ),
        (
            [Hace::Vende(1), Hace::Completa(4200)],
            ["vendida, 33", "completada"],
            (33, COMPLETA, &["390"]),
        ),
        (
            [Hace::Completa(4200), Hace::Completa(4300)],
            ["completada", "con otros datos"],
            (34, COMPLETA, &[]),
        ),
        (
            [Hace::Completa(4300), Hace::Completa(4200)],
            ["completada", "con otros datos"],
            (34, Some((4300, 10)), &[]),
        ),
        // La otra llegada tiene su costo, y es la última en los dos órdenes.
        (
            [Hace::Completa(4200), Hace::Llega],
            ["completada", "movido, 44"],
            (44, Some((4000, 10)), &[]),
        ),
        (
            [Hace::Llega, Hace::Completa(4200)],
            ["movido, 44", "completada"],
            (44, Some((4000, 10)), &[]),
        ),
        (
            [Hace::Completa(4200), Hace::Repite],
            ["completada", "repetido, 34"],
            (34, COMPLETA, &[]),
        ),
    ];
    for (n, caso) in (0..).zip(&casos) {
        let quien = bodega(&prueba, n, None).await;
        se_cruzan(&prueba, quien, caso).await;
    }
}

/// Diez a la vez: una lo hace y nueve dicen que ya estaba, con lo mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_diez_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let quien = bodega(&prueba, 0, None).await;
    for (hace, ahora, antes) in [
        (Hace::Completa(4200), "completada", "ya completada"),
        (Hace::Anula, "anulada, 24, true", "ya anulada, 24, true"),
    ] {
        let mut salen = a_la_vez(&prueba, quien.bodega, vec![hace; 10], |base, hace| {
            hacer(base, quien, hace)
        })
        .await;
        salen.sort_by_key(|sale| sale != ahora);
        assert_eq!(salen[0], ahora);
        assert_eq!(salen[1..], [antes; 9]);
    }
    assert_eq!(prueba.compras_anuladas().await.len(), 1);
    assert_eq!(prueba.costos().await.len(), 2);
    let libro = prueba.libro().await;
    let restan = libro.iter().filter(|f| f.contains("|anulacion|")).count();
    assert_eq!((libro.len(), restan), (3, 1), "{libro:?}");
    let anotado = prueba.anotado().await;
    for accion in ["compra_completada", "compra_anulada"] {
        let suyas = anotado.iter().filter(|f| f.contains(accion)).count();
        assert_eq!(suyas, 1, "{accion}: {anotado:?}");
    }
}
