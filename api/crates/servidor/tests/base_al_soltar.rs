//! Lo que se comprueba al soltar [`Prueba`] vale también en una bodega donde ya nadie entra, porque se liberó
//! su número (spec 021): cuadra si está bien, y se nota si no.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::panel::*;
use comun::*;
use serde_json::json;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Una bodega con una venta, una anulada, un fiado pagado en parte y un gasto.
async fn con_de_todo(prueba: &Prueba, n: u32) {
    prueba.con_dueno(n).await;
    let app = prueba.servidor(CLAVE);
    let token = prueba.abierta(&celular_de(n), n).await;
    for v in 1..=2 {
        let cuerpo = venta(&[otro_monto(300)], yape(), 300);
        vender(&app, &token, v, cuerpo).await.json(201);
    }
    anular(&app, &token, 2).await.json(201);
    let clienta = datos_de_cliente("Clienta inventada", None);
    crear_cliente(&app, &token, 1, clienta).await.json(201);
    let cuerpo = venta(&[otro_monto(500)], fiado(1), 500);
    vender(&app, &token, 3, cuerpo).await.json(201);
    pagar(&app, &token, 1, 1, 200, "yape_plin").await.json(201);
    let hoy = "SELECT (now() AT TIME ZONE 'America/Lima')::date::text";
    let hoy = prueba.filas(hoy).await.remove(0);
    let gasto = json!({ "concepto": "Luz", "monto": 8_640, "fecha": hoy });
    let ruta = "/v1/dueno/gastos/9a570000-0000-4000-8000-000000000001";
    poner(&app, &token, ruta, gasto).await.json(201);
}

/// La 1 sigue con su dueño y la 2 está liberada; su número ya es de otra. El mismo descuadre, puesto a mano
/// en una y en la otra, se nota: en las tablas, y en lo que contesta cada ruta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_una_liberada_tambien_tiene_que_cuadrar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion.clone());
    con_de_todo(&prueba, 1).await;
    con_de_todo(&prueba, 2).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'numero_liberado'
              WHERE bodega_id = '{vieja}';
             UPDATE usuarios SET activo = false WHERE bodega_id = '{vieja}'",
            vieja = bodega_id(2)
        ))
        .await;
    prueba.cuenta(&bodega_id(3), &celular_de(2)).await;
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    let antes = prueba.foto(None).await;
    assert_eq!(soltar(), None);

    for n in 1..=2 {
        let bodega = bodega_id(n);
        // A la ruta se le esconden filas de esa bodega: responde otra cosa que las tablas.
        let esconder = |tabla: &str| {
            (
                format!(
                    "CREATE POLICY escondida ON {tabla} AS RESTRICTIVE TO mb_tienda
                         USING (bodega_id <> '{bodega}')"
                ),
                format!("DROP POLICY escondida ON {tabla}"),
            )
        };
        let deuda = |cuanto: i64| {
            format!("UPDATE clientes SET deuda = deuda + {cuanto} WHERE bodega_id = '{bodega}'")
        };
        for ((cambio, vuelta), dice) in [
            ((deuda(7), deuda(-7)), "las deudas no cuadran"),
            (
                esconder("anulaciones"),
                "lo vendido de un día no cuadra con la ruta",
            ),
            (
                esconder("movimientos_cuenta"),
                "lo que responde una cuenta no suma su deuda",
            ),
            (esconder("gastos"), "el resumen no cuadra"),
        ] {
            prueba.sql(&cambio).await;
            let fallo = soltar().unwrap_or_else(|| panic!("bodega {n}, no se notó: {cambio}"));
            assert!(fallo.contains(dice), "bodega {n}, {cambio}: {fallo}");
            prueba.sql(&vuelta).await;
            assert_eq!(soltar(), None, "bodega {n}, tras {cambio}");
        }
    }
    // Mirar no deja nada, tampoco la persona con que se miró.
    let sin_uso = |foto: Vec<String>| {
        let no_es = |fila: &String| !fila.starts_with("sesiones ");
        foto.into_iter().filter(no_es).collect::<Vec<_>>()
    };
    let ahora = prueba.foto(None).await;
    assert_eq!(ahora.len(), antes.len());
    assert_eq!(sin_uso(ahora), sin_uso(antes));
}
