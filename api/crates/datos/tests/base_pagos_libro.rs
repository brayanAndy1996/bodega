//! Spec 011: lo que la base sostiene por sí sola en el libro de las cuentas (CA-13), y que cada
//! descuadre nuevo hace fallar la prueba (CA-14). Los permisos están en `adversarial_permisos.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::clientes::{CARMEN, JULIO, LUCIA};
use comun::hechas::HORA;
use comun::pagos::pago;
use comun::{A, Prueba, QUIEN_A, QUIEN_B, preparar};
use dominio::ventas::Medio::{Efectivo, YapePlin};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use uuid::Uuid;

// --- CA-13: lo que impide la base ---

/// Una fila nueva del libro de A, como la escribiría `mb_tienda` en la versión 20: un pago de Carmen de
/// S/ 5.00 en efectivo, con lo que se cambie.
fn fila(cambios: &[(&str, &str)]) -> String {
    let id = |n: u128| format!("'{}'", Uuid::from_u128(n));
    let mut columnas = vec![
        ("bodega_id", id(0xA)),
        ("id", id(0x79)),
        ("cliente_id", id(CARMEN.id)),
        ("tipo", "'pago'".to_owned()),
        ("medio", "'efectivo'".to_owned()),
        ("cambio", "-500".to_owned()),
        ("hora", "now()".to_owned()),
        ("version", "20".to_owned()),
        ("usuario_id", id(0xA1)),
        ("dispositivo", id(0xD)),
    ];
    for (columna, valor) in cambios {
        columnas.retain(|(de, _)| de != columna);
        columnas.push((columna, (*valor).to_owned()));
    }
    let (nombres, valores): (Vec<_>, Vec<_>) = columnas.into_iter().unzip();
    format!(
        "INSERT INTO movimientos_cuenta ({}) VALUES ({})",
        nombres.join(", "),
        valores.join(", ")
    )
}

/// El identificador de la fila del libro que cumple la condición, entre comillas.
async fn la_fila(prueba: &Prueba, condicion: &str) -> String {
    let consulta = format!(
        "SELECT quote_literal(id) FROM movimientos_cuenta WHERE bodega_id = '{A}' AND {condicion}"
    );
    prueba.texto(&consulta).await
}

/// Cada caso con SQL directo de `mb_tienda` en la bodega A. Los que llevan `None` están bien hechos: así
/// se sabe que los demás no fallan por otra cosa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_la_base_rechaza_lo_que_no_cuadra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    prueba.sembrar_cliente(QUIEN_A, LUCIA).await;
    // Carmen debía 8.57 y pagó 8.50; después anuló un pago de 1.00, y ahora debe 20.03. Lucía debe
    // 0.03.
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let todo = pago(0x71, CARMEN, 850, Efectivo);
    prueba.sembrar_pago(QUIEN_A, todo, 7, HORA).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x92, CARMEN, 2003, HORA)
        .await;
    let anulado = pago(0x72, CARMEN, 100, Efectivo);
    prueba.sembrar_pago(QUIEN_A, anulado, 0, HORA).await;
    prueba.sembrar_vuelta(QUIEN_A, None, &[0x72], &[]).await;
    prueba.sembrar_fiado(QUIEN_A, 0x93, LUCIA, 3, HORA).await;
    let deudas = "SELECT string_agg(deuda::text, ' ' ORDER BY id) FROM clientes";
    assert_eq!(prueba.texto(deudas).await, "2003 3");
    let foto = prueba.foto().await;

    let id = |n: u128| format!("'{}'", Uuid::from_u128(n));
    let lucia = id(LUCIA.id);
    let (nuevo, el_71, el_72, nadie) = (id(0x79), id(0x71), id(0x72), id(0x99));
    let el_92 = la_fila(&prueba, "tipo = 'fiado' AND cambio = 2003").await;
    let el_93 = la_fila(&prueba, "tipo = 'fiado' AND cambio = 3").await;
    let la_vuelta = la_fila(&prueba, "tipo = 'anulacion'").await;
    let la_venta_92 = id(0x92);
    let el_redondeo_71 = la_fila(&prueba, "tipo = 'redondeo'").await;

    let paga = |cambio: &str, medio: &str| fila(&[("cambio", cambio), ("medio", medio)]);
    // Un redondeo del pago `de`, con lo que se cambie.
    let redondea = |de: &str, cambio: &str, mas: &[(&str, &str)]| {
        let propias = [
            ("id", "gen_random_uuid()"),
            ("tipo", "'redondeo'"),
            ("medio", "NULL"),
            ("de_pago", de),
            ("cambio", cambio),
        ];
        fila(&[&propias[..], mas].concat())
    };
    let devuelve = |que: &str, cambio: &str, mas: &[(&str, &str)]| {
        let propias = [
            ("id", "gen_random_uuid()"),
            ("tipo", "'anulacion'"),
            ("medio", "NULL"),
            ("anula", que),
            ("cambio", cambio),
        ];
        fila(&[&propias[..], mas].concat())
    };
    // 23514: no cumple una regla; 23505: ya hay una; 23503: no existe; P0001: lo dice `mover_deuda`.
    let (no_cumple, repite, no_hay, disparador) =
        (Some("23514"), Some("23505"), Some("23503"), Some("P0001"));
    let todo_en_efectivo = || paga("-2000", "'efectivo'");
    for (que, ordenes, codigo) in [
        // El pago.
        ("un pago", vec![fila(&[])], None),
        ("todo con Yape", vec![paga("-2003", "'yape_plin'")], None),
        ("todo con tarjeta", vec![paga("-2003", "'tarjeta'")], None),
        (
            "mayor que la deuda por un céntimo",
            vec![paga("-2004", "'yape_plin'")],
            disparador,
        ),
        (
            "mayor que la deuda en efectivo",
            vec![paga("-2010", "'efectivo'")],
            disparador,
        ),
        (
            "dos que juntos pasan de la deuda",
            vec![
                paga("-1500", "'efectivo'"),
                fila(&[("id", "gen_random_uuid()"), ("cambio", "-1500")]),
            ],
            disparador,
        ),
        ("sin medio", vec![paga("-500", "NULL")], no_cumple),
        ("fiando", vec![paga("-500", "'fiado'")], no_cumple),
        ("positivo", vec![paga("500", "'efectivo'")], no_cumple),
        ("de cero", vec![paga("0", "'efectivo'")], no_cumple),
        (
            "de cero con Yape",
            vec![paga("0", "'yape_plin'")],
            no_cumple,
        ),
        (
            "con céntimos sueltos en efectivo",
            vec![paga("-857", "'efectivo'")],
            no_cumple,
        ),
        (
            "sin decir desde dónde",
            vec![fila(&[("dispositivo", "NULL")])],
            no_cumple,
        ),
        (
            "de una venta",
            vec![fila(&[("venta_id", &la_venta_92)])],
            no_cumple,
        ),
        (
            "que redondea a otro",
            vec![fila(&[("de_pago", &el_71)])],
            no_cumple,
        ),
        (
            "que devuelve algo",
            vec![fila(&[("anula", &el_71)])],
            no_cumple,
        ),
        ("el mismo", vec![fila(&[("id", &el_71)])], repite),
        ("de nadie", vec![fila(&[("cliente_id", &nadie)])], no_hay),
        (
            "de otro tipo",
            vec![fila(&[("tipo", "'regalo'")])],
            no_cumple,
        ),
        // El redondeo.
        (
            "un pago con su redondeo",
            vec![todo_en_efectivo(), redondea(&nuevo, "-3", &[])],
            None,
        ),
        (
            "un redondeo suelto",
            vec![todo_en_efectivo(), redondea("NULL", "-3", &[])],
            no_cumple,
        ),
        (
            "de 10 céntimos",
            vec![paga("-1990", "'efectivo'"), redondea(&nuevo, "-10", &[])],
            no_cumple,
        ),
        (
            "que sube la deuda",
            vec![todo_en_efectivo(), redondea(&nuevo, "3", &[])],
            no_cumple,
        ),
        (
            "de cero céntimos",
            vec![todo_en_efectivo(), redondea(&nuevo, "0", &[])],
            no_cumple,
        ),
        (
            "que no deja la cuenta en cero",
            vec![todo_en_efectivo(), redondea(&nuevo, "-2", &[])],
            disparador,
        ),
        (
            "que la deja a favor",
            vec![todo_en_efectivo(), redondea(&nuevo, "-4", &[])],
            disparador,
        ),
        (
            "de un pago de una parte",
            vec![fila(&[]), redondea(&nuevo, "-9", &[])],
            disparador,
        ),
        (
            "de un pago con Yape",
            vec![paga("-2000", "'yape_plin'"), redondea(&nuevo, "-3", &[])],
            disparador,
        ),
        (
            "de un pago de otra escritura",
            vec![
                todo_en_efectivo(),
                redondea(&nuevo, "-3", &[("version", "21")]),
            ],
            disparador,
        ),
        (
            "de un pago de otra persona",
            vec![fila(&[]), redondea(&nuevo, "-3", &[("cliente_id", &lucia)])],
            disparador,
        ),
        (
            "de un fiado",
            vec![redondea(
                &el_93,
                "-3",
                &[("cliente_id", &lucia), ("version", "9")],
            )],
            disparador,
        ),
        (
            "el segundo del mismo pago",
            vec![redondea(&el_71, "-3", &[])],
            repite,
        ),
        (
            "de un pago que no existe",
            vec![redondea(&nadie, "-3", &[])],
            no_hay,
        ),
        // Lo que se devuelve.
        (
            "devolver un fiado",
            vec![devuelve(&el_92, "-2003", &[])],
            None,
        ),
        (
            "devolver un pago con su redondeo",
            vec![
                devuelve(&el_71, "850", &[]),
                devuelve(&el_redondeo_71, "7", &[]),
            ],
            None,
        ),
        (
            "una anulación suelta",
            vec![devuelve("NULL", "-2003", &[])],
            no_cumple,
        ),
        ("por más", vec![devuelve(&el_92, "-2004", &[])], disparador),
        ("por menos", vec![devuelve(&el_92, "-1", &[])], disparador),
        (
            "que suma en vez de devolver",
            vec![devuelve(&el_92, "2003", &[])],
            disparador,
        ),
        (
            "a otra persona",
            vec![devuelve(&el_92, "-2003", &[("cliente_id", &lucia)])],
            disparador,
        ),
        (
            "de otra anulación",
            vec![devuelve(&la_vuelta, "-100", &[])],
            disparador,
        ),
        (
            "de lo que ya se devolvió",
            vec![devuelve(&el_72, "100", &[])],
            repite,
        ),
        (
            "dos veces lo mismo",
            vec![
                devuelve(&el_92, "-2003", &[]),
                devuelve(&el_92, "-2003", &[]),
            ],
            repite,
        ),
        (
            "de lo que no existe",
            vec![devuelve(&nadie, "-500", &[])],
            no_hay,
        ),
        // Un fiado sigue sin llevar nada de esto.
        (
            "un fiado con medio",
            vec![fila(&[
                ("tipo", "'fiado'"),
                ("venta_id", &la_venta_92),
                ("cambio", "2003"),
                ("dispositivo", "NULL"),
            ])],
            no_cumple,
        ),
        (
            "un fiado con celular",
            vec![fila(&[
                ("tipo", "'fiado'"),
                ("venta_id", &la_venta_92),
                ("cambio", "2003"),
                ("medio", "NULL"),
            ])],
            no_cumple,
        ),
    ] {
        let mut tienda = prueba.directa("mb_tienda").await;
        let mut tx = tienda.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
            .bind(A.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let cuantas = ordenes.len();
        for (n, orden) in (1..).zip(ordenes) {
            let resultado = sqlx::query(AssertSqlSafe(orden)).execute(&mut *tx).await;
            let rechazo = match &resultado {
                Ok(_) => None,
                Err(sqlx::Error::Database(e)) => e.code(),
                otro => panic!("{que}: {otro:?}"),
            };
            // Solo la última es la que se prueba.
            let esperado = if n == cuantas { codigo } else { None };
            assert_eq!(rechazo.as_deref(), esperado, "{que}, {n}: {resultado:?}");
        }
        tx.rollback().await.unwrap();
    }
    assert_eq!(prueba.foto().await, foto);
}

/// Borrar una bodega se lleva sus pagos, sus redondeos y lo anulado, y no toca lo de otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_una_bodega_se_va_con_sus_pagos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_cliente(quien, CARMEN).await;
        prueba.sembrar_fiado(quien, 0x91, CARMEN, 857, HORA).await;
        let todo = pago(0x71, CARMEN, 850, Efectivo);
        prueba.sembrar_pago(quien, todo, 7, HORA).await;
        prueba.sembrar_fiado(quien, 0x92, CARMEN, 503, HORA).await;
        let otro = pago(0x72, CARMEN, 500, Efectivo);
        prueba.sembrar_pago(quien, otro, 3, HORA).await;
        prueba.sembrar_vuelta(quien, None, &[0x72], &[0x72]).await;
        prueba.sembrar_vuelta(quien, Some(0x91), &[], &[0x71]).await;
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
                                        (SELECT count(*) FROM anulaciones))";
    assert_eq!(prueba.texto(quedan).await, "1 10 1");
}

// --- CA-14: siempre cuadra ---

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// Carmen debía 8.57 y pagó todo, con 0.07 de redondeo. Lucía debe 17.00, pagó 5.00 con Yape y se le
/// anuló un pago de 2.00. A Julio se le anuló un fiado de 12.00.
async fn tres_cuentas(prueba: &Prueba) {
    prueba.abrir().await;
    for cliente in [CARMEN, LUCIA, JULIO] {
        prueba.sembrar_cliente(QUIEN_A, cliente).await;
    }
    prueba.sembrar_fiado(QUIEN_A, 0x91, CARMEN, 857, HORA).await;
    let de_carmen = pago(0x71, CARMEN, 850, Efectivo);
    prueba.sembrar_pago(QUIEN_A, de_carmen, 7, HORA).await;
    prueba.sembrar_fiado(QUIEN_A, 0x92, LUCIA, 1700, HORA).await;
    let de_lucia = pago(0x72, LUCIA, 500, YapePlin);
    prueba.sembrar_pago(QUIEN_A, de_lucia, 0, HORA).await;
    let mal_anotado = pago(0x73, LUCIA, 200, Efectivo);
    prueba.sembrar_pago(QUIEN_A, mal_anotado, 0, HORA).await;
    prueba.sembrar_vuelta(QUIEN_A, None, &[0x73], &[]).await;
    prueba.sembrar_fiado(QUIEN_A, 0x93, JULIO, 1200, HORA).await;
    prueba.sembrar_vuelta(QUIEN_A, Some(0x93), &[], &[]).await;
}

/// Cada descuadre nuevo hace fallar la prueba al soltar `Prueba`, y dice de quién es sin nombrarlo. Se
/// siembran a mano: aquí se prueba la comprobación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_cada_descuadre_nuevo_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    tres_cuentas(&prueba).await;
    prueba
        .sembrar_persona(A, Uuid::from_u128(0xA2), "900480319", "vendedor")
        .await;
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);
    prueba
        .sql(
            "CREATE SCHEMA copia;
             CREATE TABLE copia.clientes AS SELECT * FROM clientes;
             CREATE TABLE copia.cuentas AS SELECT * FROM movimientos_cuenta;
             CREATE TABLE copia.anulaciones AS SELECT * FROM anulaciones",
        )
        .await;
    let id = |n: u128| Uuid::from_u128(n);
    // La vuelta del pago de Lucía es la única de 200; la del fiado de Julio, la de -1200.
    let la_del_pago = |cambio: &str| {
        format!("UPDATE movimientos_cuenta SET {cambio} WHERE tipo = 'anulacion' AND cambio = 200")
    };
    let la_del_fiado = |cambio: &str| {
        format!("UPDATE movimientos_cuenta SET {cambio} WHERE tipo = 'anulacion' AND cambio < 0")
    };
    let el_redondeo =
        |cambio: &str| format!("UPDATE movimientos_cuenta SET {cambio} WHERE tipo = 'redondeo'");
    // Devuelve la fila que cumple la condición y mueve la deuda, sin nada de lo que debería ir con ella.
    let devolver = |condicion: &str| {
        format!(
            "INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, anula, cambio, hora, version,
                                             usuario_id, dispositivo)
             SELECT bodega_id, cliente_id, 'anulacion', id, -cambio, hora, 30, usuario_id, '{}'
               FROM movimientos_cuenta WHERE {condicion}",
            QUIEN_A.dispositivo
        )
    };
    let anular_la_venta = |venta: u128| {
        format!(
            "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                      version)
             VALUES ('{A}', '{}', '{}', '{}', now(), 30)",
            id(venta),
            QUIEN_A.usuario,
            QUIEN_A.dispositivo
        )
    };
    for (caso, sembrar, dicen) in [
        (
            "devuelve a otra hora",
            la_del_pago("hora = hora - interval '1 millisecond'"),
            &["a|c2: su anulación en la 9 no devuelve entero un pago: hora"][..],
        ),
        (
            "devuelve otro monto",
            la_del_pago("cambio = 199"),
            &[
                "a|c2: su anulación en la 9 no devuelve entero un pago: cambio",
                "a|c2: debe 1200, ",
            ],
        ),
        (
            "devuelve a otra persona",
            la_del_pago(&format!("cliente_id = '{}'", id(CARMEN.id))),
            &["a|c1: su anulación en la 9 no devuelve entero un pago: cliente"],
        ),
        (
            "devuelve otra anulación",
            la_del_pago(
                "anula = (SELECT id FROM movimientos_cuenta WHERE tipo = 'anulacion' AND cambio < 0)",
            ),
            &["a|c2: su anulación en la 9 no devuelve entero un anulacion: tipo, "],
        ),
        (
            "una venta anulada que se sigue debiendo",
            anular_la_venta(0x92),
            &["a|92: se fió, se anuló en la 30 por a1 y su deuda volvió en la - por -"],
        ),
        (
            "una deuda devuelta sin anular la venta",
            "DELETE FROM anulaciones".to_owned(),
            &["a|93: se fió, se anuló en la - por - y su deuda volvió en la 11 por a1"],
        ),
        (
            "una deuda devuelta en otra escritura",
            la_del_fiado("version = 12"),
            &["a|93: se fió, se anuló en la 11 por a1 y su deuda volvió en la 12 por a1"],
        ),
        (
            "una deuda devuelta por otra persona",
            la_del_fiado(&format!("usuario_id = '{}'", id(0xA2))),
            &["a|93: se fió, se anuló en la 11 por a1 y su deuda volvió en la 11 por a2"],
        ),
        (
            "un redondeo de otra escritura",
            el_redondeo("version = 6"),
            &["a|c1: su redondeo en la 6 no es de un pago suyo: versión"],
        ),
        (
            "un redondeo de otra persona",
            el_redondeo(&format!("cliente_id = '{}'", id(LUCIA.id))),
            &["a|c2: su redondeo en la 5 no es de un pago suyo: cliente"],
        ),
        (
            "un redondeo de un pago con Yape",
            format!(
                "UPDATE movimientos_cuenta SET medio = 'yape_plin' WHERE id = '{}'",
                id(0x71)
            ),
            &["a|c1: su redondeo en la 5 no es de un pago suyo: medio"],
        ),
        (
            "un redondeo de un fiado",
            el_redondeo("de_pago = (SELECT id FROM movimientos_cuenta WHERE cambio = 857)"),
            &["a|c1: su redondeo en la 5 no es de un pago suyo: tipo, medio, versión"],
        ),
        (
            "un pago anulado que deja su redondeo",
            devolver(&format!("id = '{}'", id(0x71))),
            &["a|c1: el pago de la 5 está anulado y su redondeo no"],
        ),
        (
            // RF-097: pagó 8.50 y tendría 8.57 a favor.
            "a favor más de lo que pagó",
            format!("{}; {}", anular_la_venta(0x91), devolver("cambio = 857")),
            &["a|c1: tiene a favor 857 y sus pagos que valen suman 850"],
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
        for de_alguien in ["Carmen", "Lucía", "Julio", "987654321", "912345678"] {
            assert!(!fallo.contains(de_alguien), "{caso}: {fallo}");
        }
        prueba
            .sql(
                "DELETE FROM anulaciones;
                 INSERT INTO anulaciones SELECT * FROM copia.anulaciones;
                 ALTER TABLE movimientos_cuenta DISABLE TRIGGER mover_deuda;
                 DELETE FROM movimientos_cuenta;
                 INSERT INTO movimientos_cuenta SELECT * FROM copia.cuentas;
                 ALTER TABLE movimientos_cuenta ENABLE TRIGGER mover_deuda;
                 UPDATE clientes c SET deuda = k.deuda, ultima_vez = k.ultima_vez,
                                       version = k.version
                   FROM copia.clientes k WHERE k.id = c.id",
            )
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{caso}");
    }
}

/// Lo que responde `cuenta_de` se suma y se compara con la deuda al soltar `Prueba`: si a la tienda se le
/// esconde un pago, un redondeo o una anulación, ya no cuadra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_si_la_cuenta_suma_otra_cosa_la_prueba_falla(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    tres_cuentas(&prueba).await;
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);
    for (tipo, dicen) in [
        (
            "redondeo",
            &["a|c1: responde movimientos que suman 7 y debe 0"][..],
        ),
        (
            "pago",
            &[
                "a|c1: responde movimientos que suman 857 y debe 0",
                "a|c2: responde movimientos que suman 1700 y debe 1200",
            ],
        ),
        (
            "anulacion",
            &[
                "a|c2: responde movimientos que suman 1000 y debe 1200",
                "a|c3: responde movimientos que suman 1200 y debe 0",
            ],
        ),
    ] {
        prueba
            .sql(&format!(
                "CREATE POLICY escondida ON movimientos_cuenta AS RESTRICTIVE
                     USING (tipo <> '{tipo}')"
            ))
            .await;
        let otra = preparar(conexion.clone());
        let fallo = fallo_de(|| drop(otra)).unwrap_or_else(|| panic!("no falló: {tipo}"));
        for dice in dicen {
            assert!(
                fallo.contains(&format!("la cuenta no cuadra: {dice}")),
                "{tipo}: {fallo}"
            );
        }
        prueba
            .sql("DROP POLICY escondida ON movimientos_cuenta")
            .await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{tipo}");
    }
}
