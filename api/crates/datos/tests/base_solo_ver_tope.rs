//! Spec 022, CA-8 y CA-13: cuántas ventas marcadas entran en «Solo ver», qué pasa con las demás, y que
//! contarlas no hace lenta la siguiente.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use comun::clientes::{CARMEN, fiado};
use comun::panel::deshecha;
use comun::productos::{PAN, bajar};
use comun::ventas::{DIA, DeVenta, MINUTO, YAPE, ahora, otro, vender, vendida, venta};
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, a_la_vez, preparar};
use datos::{LineaVendida, Quien, Vendido};
use sqlx::Executor;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const HORA: i64 = 60 * MINUTO;
/// Lo que dice `valores.md`: cinco celulares con la cola llena.
const TOPE: i64 = 2_500;
const MARCADA: &str = "{en_solo_ver}";

/// Una de 1.50 por «Otro monto», hecha a esa hora en un celular bien puesto, y que llega a esa otra.
fn hecha(id: u128, llega: i64, hora: i64) -> DeVenta<LineaVendida> {
    DeVenta {
        hora,
        reloj: llega,
        llega,
        ..venta(id, &[otro(150)], YAPE)
    }
}

/// Las dos bodegas, en «Solo ver» desde hace 10 horas. A tiene `cuantas` marcadas, que llegaron hace una.
/// Da la hora de ahora.
async fn con_marcadas(prueba: &Prueba, cuantas: i64) -> i64 {
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    let llega = ahora();
    for bodega in [A, B] {
        prueba.vencer(bodega, llega - 10 * HORA).await;
    }
    let horas = [llega - 2 * HORA, llega - HORA];
    prueba
        .sembrar_ventas_a_mano(QUIEN_A, 1, cuantas, MARCADA, horas)
        .await;
    llega
}

/// Cuántas tiene esa bodega, y cuántas llevan la marca.
async fn cuantas(prueba: &Prueba, bodega: Uuid) -> String {
    prueba
        .texto(&format!(
            "SELECT count(*) || ' ' || count(*) FILTER (WHERE 'en_solo_ver' = ANY (marcas))
               FROM ventas WHERE bodega_id = '{bodega}'"
        ))
        .await
}

/// La 2 500 entra y la 2 501 espera sin cambiar nada. Al activar entra sola, y tras deshacer la cuenta
/// empieza otra vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_la_2501_espera_y_al_activar_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let llega = con_marcadas(&prueba, TOPE - 1).await;
    let base = &prueba.base;
    // No cuentan: las de antes de «Solo ver», aunque lleven la marca de otra vez, ni las que no la llevan.
    let de_antes = [llega - 12 * HORA, llega - 11 * HORA];
    prueba
        .sembrar_ventas_a_mano(QUIEN_A, 2, 30, MARCADA, de_antes)
        .await;
    let sin_marca = [llega - 11 * HORA, llega - HORA];
    prueba
        .sembrar_ventas_a_mano(QUIEN_A, 3, 30, "{}", sin_marca)
        .await;

    let hace_un_rato = llega - 4 * MINUTO;
    let la_2500 = hecha(0x91, llega, hace_un_rato);
    let sale = vender(base, QUIEN_A, &la_2500).await;
    assert_eq!(sale, Vendido::Nueva(vec![]), "la 2 500");
    assert_eq!(cuantas(&prueba, A).await, "2560 2530");

    let la_2501 = hecha(0x92, llega, hace_un_rato);
    let foto = prueba.foto().await;
    for _ in 0..2 {
        assert_eq!(vender(base, QUIEN_A, &la_2501).await, Vendido::EnEspera);
    }
    // Es lo último que se mira: lo que igual no iba a entrar lo dice, y no espera.
    let tarde = llega - 8 * DIA;
    for (caso, pedida, espera) in [
        (
            "de otra venta",
            hecha(0x91, llega, hace_un_rato - 1),
            Vendido::YaGuardada,
        ),
        (
            "a quien no es cliente",
            DeVenta {
                pago: fiado(CARMEN),
                ..la_2501.clone()
            },
            Vendido::ClienteNoExiste,
        ),
    ] {
        assert_eq!(vender(base, QUIEN_A, &pedida).await, espera, "{caso}");
    }
    let sin_producto = DeVenta {
        lineas: vec![(PAN.id, 1, 30)],
        ..venta(0x92, &[(PAN.id, 1, 30)], YAPE)
    };
    let sale = vender(base, QUIEN_A, &sin_producto).await;
    assert_eq!(sale, Vendido::NoExiste);
    let repetida = vender(base, QUIEN_A, &la_2500).await;
    assert!(matches!(repetida, Vendido::Repetida { .. }), "{repetida:?}");
    assert_eq!(prueba.foto().await, foto);

    // Una hecha antes entra siempre, y la otra bodega tiene su propia cuenta.
    vendida(base, QUIEN_A, &hecha(0x93, llega, tarde)).await;
    vendida(base, QUIEN_B, &la_2501).await;
    assert_eq!(cuantas(&prueba, A).await, "2561 2530");
    assert_eq!(cuantas(&prueba, B).await, "1 1");

    prueba.reactivar(A, 0xC1).await;
    vendida(base, QUIEN_A, &la_2501).await;
    assert_eq!(cuantas(&prueba, A).await, "2562 2530");

    // Deshecho el pago, «Solo ver» empieza hoy. Un día después, otra marcada vuelve a entrar.
    deshecha(base, A, 0xC1).await;
    prueba.ventas_de_hace(1).await;
    prueba.vencer(A, llega - 10 * HORA).await;
    vendida(base, QUIEN_A, &hecha(0x94, llega, hace_un_rato)).await;
    assert_eq!(cuantas(&prueba, A).await, "2563 2531");
}

/// Las que llegaron desde que empezó «Solo ver» marcadas por otra cosa no llenan el tope: con 2 499 de las
/// suyas y 30 de otras, entra una más, y la siguiente espera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_las_marcadas_por_otra_cosa_no_llenan_el_tope(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let llega = con_marcadas(&prueba, TOPE - 1).await;
    // Se hicieron antes de «Solo ver» y llegaron después. Su celular dijo otro total.
    let horas = [llega - 11 * HORA, llega - HORA];
    prueba
        .sembrar_ventas_a_mano(QUIEN_A, 2, 30, "{}", horas)
        .await;
    prueba
        .sql("UPDATE ventas SET total_declarado = 90, marcas = '{total_distinto}' WHERE marcas = '{}'")
        .await;
    let de_otra_cosa = "SELECT count(*)::text FROM ventas v JOIN bodegas b ON b.id = v.bodega_id
                         WHERE marcas = '{total_distinto}' AND recibida_en >= solo_ver_desde";
    assert_eq!(prueba.texto(de_otra_cosa).await, "30");

    let [la_2500, la_2501] = [0x91, 0x92].map(|id| hecha(id, llega, llega - 4 * MINUTO));
    let sale = vender(&prueba.base, QUIEN_A, &la_2500).await;
    assert_eq!(sale, Vendido::Nueva(vec![]), "la 2 500");
    let sale = vender(&prueba.base, QUIEN_A, &la_2501).await;
    assert_eq!(sale, Vendido::EnEspera, "la 2 501");
    assert_eq!(cuantas(&prueba, A).await, "2530 2500");
}

/// Con las que llegan a la vez tampoco pasa del tope: de diez que hacen fila, entra una.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_de_diez_a_la_vez_entra_solo_la_2500(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let llega = con_marcadas(&prueba, TOPE - 1).await;
    let pedidas = (0x91..0x9B)
        .map(|id| hecha(id, llega, llega - 4 * MINUTO))
        .collect();
    let salen = a_la_vez(&prueba, A, pedidas, |base, pedida| async move {
        vender(&base, QUIEN_A, &pedida).await
    })
    .await;
    let nuevas = salen.iter().filter(|s| matches!(s, Vendido::Nueva(_)));
    assert_eq!(nuevas.count(), 1, "{salen:?}");
    let esperan = salen.iter().filter(|s| **s == Vendido::EnEspera);
    assert_eq!(esperan.count(), 9, "{salen:?}");
    assert_eq!(cuantas(&prueba, A).await, "2500 2500");
}

/// Lo que tarda en guardarse una venta, como la guarda el servidor.
async fn tarda_vender(prueba: &Prueba, quien: Quien, id: u128, llega: i64) -> Duration {
    let pedida = hecha(id, llega, llega - 4 * MINUTO);
    let inicio = Instant::now();
    let sale = vender(&prueba.base, quien, &pedida).await;
    let tardo = inicio.elapsed();
    assert!(matches!(sale, Vendido::Nueva(_)), "{sale:?}");
    tardo
}

/// Lo que tarda en bajar la lista y saber si está en «Solo ver».
async fn tarda_bajar(prueba: &Prueba, bodega: Uuid) -> Duration {
    let inicio = Instant::now();
    bajar(&prueba.base, bodega, 0).await;
    let mut lectura = prueba.base.leer(bodega).await.unwrap();
    assert!(lectura.esta_en_solo_ver().await.unwrap());
    inicio.elapsed()
}

/// Con 200 000 ventas, y casi todas las marcadas que caben, vender y bajar la lista tardan como en una
/// bodega vacía. No se mide contra un número fijo, que depende de la máquina: lo que se le acepta de más es
/// la mitad de lo que tarda, ahí mismo, recorrer todas sus ventas. Quien las recorra para contar las
/// marcadas no pasa. Vale lo mejor de hasta veinte.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_con_200_000_ventas_el_tope_no_hace_lenta_la_siguiente(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    // Sin ayudantes: lo que tardan en arrancar no deja comparar. Vale para quien se conecte desde aquí.
    prueba
        .sql(
            "DO $$ BEGIN
                 EXECUTE format('ALTER DATABASE %I SET max_parallel_workers_per_gather = 0',
                                current_database());
             END $$",
        )
        .await;
    let llega = con_marcadas(&prueba, TOPE - 50).await;
    let viejas = [llega - 20 * DIA; 2];
    prueba
        .sembrar_ventas_a_mano(QUIEN_A, 2, 200_000, "{}", viejas)
        .await;
    prueba.sql("ANALYZE ventas; ANALYZE venta_lineas").await;
    let mut directa = prueba.directa("mb_migra").await;
    directa
        .execute(
            "SET enable_indexscan = off; SET enable_bitmapscan = off; SET enable_indexonlyscan = off",
        )
        .await
        .unwrap();
    let recorrerlas = "SELECT count(*) FROM ventas WHERE 'en_solo_ver' = ANY (marcas)";

    let [
        mut con_muchas,
        mut vacia,
        mut lista,
        mut lista_vacia,
        mut todas,
    ] = [Duration::MAX; 5];
    let mut bien = false;
    for id in 0x100..0x114 {
        let inicio = Instant::now();
        directa.execute(recorrerlas).await.unwrap();
        todas = todas.min(inicio.elapsed());
        vacia = vacia.min(tarda_vender(&prueba, QUIEN_B, id, llega).await);
        con_muchas = con_muchas.min(tarda_vender(&prueba, QUIEN_A, id, llega).await);
        lista_vacia = lista_vacia.min(tarda_bajar(&prueba, B).await);
        lista = lista.min(tarda_bajar(&prueba, A).await);
        bien = con_muchas <= vacia + todas / 2 && lista <= lista_vacia + todas / 2;
        // Unas cuantas igual, para que cada una tenga su mejor.
        if bien && id >= 0x104 {
            break;
        }
    }
    assert!(
        bien,
        "vender {con_muchas:?}, y en una vacía {vacia:?}; bajar la lista {lista:?}, y en una vacía \
         {lista_vacia:?}; recorrer todas {todas:?}"
    );
    // Todo es «Otro monto»: no movió stock ni cuentas. Con tantas, comprobar si cuadran tarda demasiado.
    prueba.sql("TRUNCATE ventas CASCADE").await;
}
