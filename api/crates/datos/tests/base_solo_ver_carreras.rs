//! Spec 022, CA-9 y CA-12: activar con ventas en la fila, contra PostgreSQL. Un error de la base, como un
//! interbloqueo, hace fallar la prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::clientes::{Escrito, intentar_crear};
use comun::panel::{EJEMPLO, activacion, desde, deshecha};
use comun::productos::PAN;
use comun::ventas::{DIA, DeVenta, MINUTO, YAPE, ahora, vender, venta};
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, en_ese_orden, en_fila, preparar};
use datos::{Activacion, Activada, Base, Quien, Vendido, es_solo_ver, motivo};
use dominio::celulares::Plan::Negocio;
use sqlx::Connection;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const HORA: i64 = 60 * MINUTO;

/// Lo que se hace a la vez en la bodega A.
#[derive(Clone, Debug)]
enum Pedido {
    Activa(Activacion),
    Vende(DeVenta),
    /// Algo que en «Solo ver» no se guarda.
    CreaCliente(u128),
}

/// Lo que contestó: `guardado`, o por qué no. El error de la base dice su código: `40P01` es un
/// interbloqueo.
async fn hacer(base: Base, pedido: Pedido) -> String {
    let falla = |error: datos::Error| {
        if es_solo_ver(&error) {
            "solo ver".to_owned()
        } else {
            motivo(&error)
        }
    };
    match pedido {
        Pedido::Activa(activacion) => match base.activar(desde(EJEMPLO), A, activacion).await {
            Ok(Activada::Lista(_)) => "guardado".to_owned(),
            Ok(otra) => comun::panel::que_paso(&otra).to_owned(),
            Err(error) => falla(error),
        },
        Pedido::Vende(pedida) => {
            match comun::ventas::intentar_vender(&base, QUIEN_A, &pedida).await {
                Ok(Vendido::Nueva(_)) => "guardado".to_owned(),
                Ok(otro) => format!("{otro:?}"),
                Err(error) => falla(error),
            }
        }
        Pedido::CreaCliente(id) => {
            let cliente = Escrito {
                id,
                nombre: "Cliente inventado",
                celular: Some("900000004"),
            };
            match intentar_crear(&base, QUIEN_A, cliente).await {
                Ok(_) => "guardado".to_owned(),
                Err(error) => falla(error),
            }
        }
    }
}

/// Un pan de hace 4 minutos: con la bodega en «Solo ver» desde hace una hora, lleva la marca.
fn un_pan(id: u128) -> DeVenta {
    venta(id, &[(PAN.id, 1, 30)], YAPE)
}

/// Las dos bodegas con 5000 panes. A está en «Solo ver» desde hace una hora.
async fn sembrar(prueba: &Prueba) {
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 5000).await;
    }
    prueba.movido_en(ahora() - DIA).await;
    prueba.vencer(A, ahora() - HORA).await;
}

/// La activación de A por un mes, contado desde hoy.
async fn un_mes(prueba: &Prueba, id: u128) -> Pedido {
    let queda = prueba.mas_meses(prueba.hoy_en_lima().await, 1).await;
    Pedido::Activa(activacion(id, Negocio, 1, 5000, queda))
}

async fn panes(prueba: &Prueba, bodega: Uuid) -> String {
    let stock = format!("SELECT stock::text FROM productos WHERE bodega_id = '{bodega}'");
    prueba.texto(&stock).await
}

/// Veinte ventas en la fila mientras se activa: entran todas una vez, y solo llevan la marca las que
/// tomaron su turno antes. De los que esperan, la base solo asegura cuál pasa primero: si es la activación,
/// ninguna se marca; si es una venta, esa sí, y tras la primera sin marca no hay otra marcada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_veinte_ventas_en_la_fila_mientras_se_activa(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    for (vez, lugar) in (1_u32..).zip([0_usize, 1, 10, 20]) {
        let primera = u128::from(vez) * 0x20;
        let pedidas: Vec<DeVenta> = (primera..primera + 20).map(un_pan).collect();
        let mut pedidos: Vec<Pedido> = pedidas.iter().cloned().map(Pedido::Vende).collect();
        let pago = 0xC0 + u128::from(vez);
        pedidos.insert(lugar, un_mes(&prueba, pago).await);
        let salen = en_fila(&prueba, A, pedidos, hacer).await;
        assert_eq!(salen, vec!["guardado"; 21], "activar en el lugar {lugar}");
        let quedan = (5000 - 20 * vez).to_string();
        assert_eq!(panes(&prueba, A).await, quedan);

        // Por versión: como tomaron su turno.
        let mut hay = prueba.marcas_de(A).await.split_off(20 * (vez as usize - 1));
        let marcadas = hay.iter().filter(|v| v.ends_with(" {en_solo_ver}")).count();
        let primeras = hay.iter().take_while(|v| v.ends_with(" {en_solo_ver}"));
        assert_eq!(primeras.count(), marcadas, "se marcó tras activar: {hay:?}");
        assert_eq!(marcadas == 0, lugar == 0, "{lugar}: {hay:?}");
        hay.sort_unstable();
        let ids: Vec<&str> = hay.iter().map(|v| &v[..2]).collect();
        let esperados: Vec<String> = pedidas.iter().map(|p| format!("{:02x}", p.id)).collect();
        assert_eq!(ids, esperados);

        // Repetirlas todas no guarda otra.
        for pedida in &pedidas {
            let sale = vender(&prueba.base, QUIEN_A, pedida).await;
            assert!(matches!(sale, Vendido::Repetida { .. }), "{sale:?}");
        }
        assert_eq!(panes(&prueba, A).await, quedan);

        deshecha(&prueba.base, A, pago).await;
        prueba.ventas_de_hace(3).await;
        prueba.vencer(A, ahora() - HORA).await;
    }
}

/// Cien rondas: se activa mientras llegan una venta y algo que en «Solo ver» no se guarda. En la mitad se
/// fija quién espera primero; en la otra mitad salen los tres sin orden. La venta entra siempre, y una vez;
/// su marca, y lo otro, dependen de quién tomó antes su turno, y nunca se contradicen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cien_rondas_de_activar_mientras_se_vende(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let ancha = prueba.base_ancha(3);
    for ronda in 0..100_u128 {
        let [id, pago, cliente] = [0x1000, 0x2000, 0x3000].map(|desde| desde + ronda);
        let activa = un_mes(&prueba, pago).await;
        let vende = Pedido::Vende(un_pan(id));
        let crea = Pedido::CreaCliente(cliente);
        let marcas = format!(
            "SELECT marcas::text FROM ventas WHERE id = '{}'",
            Uuid::from_u128(id)
        );
        match ronda % 4 {
            // Se activó antes: la que esperaba ya no se marca, aunque su pedido llegó en «Solo ver».
            0 => {
                let salen = en_ese_orden(&prueba, A, [activa, vende], hacer).await;
                assert_eq!(salen, ["guardado"; 2], "{ronda}");
                assert_eq!(prueba.texto(&marcas).await, "{}", "{ronda}");
                assert_eq!(hacer(ancha.clone(), crea).await, "guardado", "{ronda}");
            }
            1 => {
                let salen = en_ese_orden(&prueba, A, [vende, activa], hacer).await;
                assert_eq!(salen, ["guardado"; 2], "{ronda}");
                assert_eq!(prueba.texto(&marcas).await, "{en_solo_ver}", "{ronda}");
                assert_eq!(hacer(ancha.clone(), crea).await, "guardado", "{ronda}");
            }
            _ => {
                let [activa, vende, crea] =
                    [activa, vende, crea].map(|p| tokio::spawn(hacer(ancha.clone(), p)));
                assert_eq!(activa.await.unwrap(), "guardado", "{ronda}");
                assert_eq!(vende.await.unwrap(), "guardado", "{ronda}");
                let creado = crea.await.unwrap();
                let turno = |tabla: &str, id: u128| {
                    let id = Uuid::from_u128(id);
                    format!("SELECT version::text FROM {tabla} WHERE id = '{id}'")
                };
                let marcada = prueba.texto(&marcas).await == "{en_solo_ver}";
                if creado == "guardado" {
                    // Con el cliente ya guardado estaba activa: si la venta vino después, no se marca.
                    let venta: i64 = prueba.texto(&turno("ventas", id)).await.parse().unwrap();
                    let creado: i64 = prueba
                        .texto(&turno("clientes", cliente))
                        .await
                        .parse()
                        .unwrap();
                    assert!(venta < creado || !marcada, "{ronda}: {venta}, {creado}");
                } else {
                    assert_eq!(creado, "solo ver", "{ronda}");
                }
            }
        }
        let cuantas = format!(
            "SELECT count(*)::text FROM ventas WHERE id = '{}'",
            Uuid::from_u128(id)
        );
        assert_eq!(prueba.texto(&cuantas).await, "1", "{ronda}");
        assert_eq!(panes(&prueba, A).await, (4999 - ronda).to_string());

        deshecha(&prueba.base, A, pago).await;
        prueba.ventas_de_hace(3).await;
        prueba.vencer(A, ahora() - HORA).await;
    }
}

/// Lo que empezó a guardarse antes de «Solo ver» entra, aunque tome su turno después; lo que empieza
/// después, no. El límite se pone cuando el pedido ya espera el candado, con la hora de ese momento: así
/// queda siempre entre que empezó y que le toca, sin depender de cuánto tarde la máquina.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_lo_que_empezo_antes_de_solo_ver_entra_aunque_espere_su_turno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let mut directa = prueba.directa("mb_migra").await;
    let mut tx = directa.begin().await.unwrap();
    sqlx::query("SELECT FROM bodegas WHERE id = $1 FOR UPDATE")
        .bind(A)
        .execute(&mut *tx)
        .await
        .unwrap();
    let espera = tokio::spawn(hacer(prueba.base.clone(), Pedido::CreaCliente(0xC1)));
    prueba.hasta_que_espere(&espera, 1).await;
    sqlx::query(
        "UPDATE bodegas SET prueba_hasta = h - interval '40 days', suscripcion_en = h
           FROM (SELECT clock_timestamp() AS h) AS en WHERE id = $1",
    )
    .bind(A)
    .execute(&mut *tx)
    .await
    .unwrap();
    // Empezó antes del límite, sigue esperando, y la hora de la base ya lo pasó.
    let a_medias: Vec<(bool, bool)> = sqlx::query_as(
        "SELECT s.xact_start < b.solo_ver_desde, clock_timestamp() > b.solo_ver_desde
           FROM pg_stat_activity s, bodegas b
          WHERE b.id = $1 AND s.datname = current_database() AND s.wait_event_type = 'Lock'
            AND pg_backend_pid() = ANY (pg_blocking_pids(s.pid))",
    )
    .bind(A)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    assert_eq!(a_medias, [(true, true)]);
    tx.commit().await.unwrap();

    assert_eq!(espera.await.unwrap(), "guardado");
    let tarde = hacer(prueba.base.clone(), Pedido::CreaCliente(0xC2)).await;
    assert_eq!(tarde, "solo ver");
    let clientes = "SELECT string_agg(right(id::text, 2), ' ') FROM clientes";
    assert_eq!(prueba.texto(clientes).await, "c1");
}

/// CA-12: con A en «Solo ver», B vende y anota igual: con A quieta, con A trabada por otro, y con las dos
/// vendiendo a la vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_con_una_bodega_en_solo_ver_otra_vende_igual(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let base = prueba.base_ancha(20);
    let desde_b = prueba.solo_ver_desde(B).await;
    let vende = |quien: Quien, id: u128| {
        let base = base.clone();
        async move { vender(&base, quien, &un_pan(id)).await }
    };

    assert!(matches!(vende(QUIEN_B, 0x91).await, Vendido::Nueva(_)));

    // Alguien tiene tomada A y no la suelta. El plazo solo evita que la prueba se quede colgada.
    let mut directa = prueba.directa("mb_migra").await;
    let mut tx = directa.begin().await.unwrap();
    sqlx::query("SELECT FROM bodegas WHERE id = $1 FOR UPDATE")
        .bind(A)
        .execute(&mut *tx)
        .await
        .unwrap();
    let sin_esperar = tokio::time::timeout(Duration::from_secs(60), vende(QUIEN_B, 0x92)).await;
    assert!(matches!(sin_esperar.unwrap(), Vendido::Nueva(_)));
    tx.rollback().await.unwrap();

    let ids = 0xA1..=0xAA;
    let mut tareas = Vec::new();
    for id in ids {
        for quien in [QUIEN_A, QUIEN_B] {
            tareas.push(tokio::spawn(vende(quien, id)));
        }
    }
    for tarea in tareas {
        let sale = tarea.await.unwrap();
        assert!(matches!(sale, Vendido::Nueva(_)), "{sale:?}");
    }
    let de = async |bodega| {
        prueba
            .texto(&format!(
                "SELECT string_agg(DISTINCT marcas::text, ' ') || ' ' || count(*) FROM ventas
                  WHERE bodega_id = '{bodega}'"
            ))
            .await
    };
    assert_eq!(de(A).await, "{en_solo_ver} 10");
    assert_eq!(de(B).await, "{} 12");
    assert_eq!(
        (panes(&prueba, A).await, panes(&prueba, B).await),
        ("4990".to_owned(), "4988".to_owned())
    );

    // B anota lo que A no puede, y no se le movió nada del plan.
    let cliente = Escrito {
        id: 0xC1,
        nombre: "Cliente inventado",
        celular: None,
    };
    intentar_crear(&base, QUIEN_B, cliente).await.unwrap();
    let error = intentar_crear(&base, QUIEN_A, cliente).await.unwrap_err();
    assert!(es_solo_ver(&error), "{error:?}");
    assert_eq!(prueba.solo_ver_desde(B).await, desde_b);
}
