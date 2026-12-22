//! Spec 004, CA-9: la cuarta migración sobre una base con las tres primeras y datos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{A, B, HUELLA_A, HUELLA_B, Prueba, QUIEN_A, preparar};
use datos::{DatosProducto, Guardado, MIGRADOR};
use dominio::productos::{NombreProducto, precio_de_venta};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Todo menos los productos. La columna nueva de `bodegas` se deja fuera: antes no estaba.
async fn lo_que_se_conserva(prueba: &Prueba) -> Vec<String> {
    prueba
        .textos(
            "SELECT 'bodegas' || (to_jsonb(t) - 'codigos_propios')::text FROM bodegas t
             UNION ALL SELECT 'usuarios' || t::text FROM usuarios t
             UNION ALL SELECT 'sesiones' || t::text FROM sesiones t
             UNION ALL SELECT 'bitacora' || t::text FROM bitacora t
             UNION ALL SELECT 'intentos' || t::text FROM intentos_ingreso t
             ORDER BY 1",
        )
        .await
}

#[sqlx::test(migrations = false)]
async fn ca_09_migrar_conserva_todo_menos_la_leche_y_la_sesion_sigue_sirviendo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(3, &prueba.admin).await.unwrap();
    prueba.sembrar().await;
    prueba
        .sql(
            "UPDATE bodegas SET version = 7, plan = 'basico';
             INSERT INTO productos (bodega_id, nombre, se_vende_por, precio)
             SELECT id, 'Leche de ejemplo', 'unidad', 450 FROM bodegas;
             INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
             SELECT bodega_id, id, gen_random_uuid(), 'bodega_registrada' FROM usuarios;
             INSERT INTO intentos_ingreso (clave, fallos) VALUES (sha256('x'), ARRAY[now()])",
        )
        .await;
    let columnas = "SELECT count(*)::text FROM information_schema.columns
                     WHERE table_name = 'productos' AND column_name = 'codigo'";
    assert_eq!(prueba.texto(columnas).await, "0", "ya estaba la cuarta");
    let antes = lo_que_se_conserva(&prueba).await;
    // Dos bodegas, dos personas, dos sesiones, dos filas de bitácora y una de intentos.
    assert_eq!(antes.len(), 9);

    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(columnas).await, "1");
    assert_eq!(lo_que_se_conserva(&prueba).await, antes);
    let quedan = "SELECT concat_ws(' ', (SELECT count(*) FROM productos),
                                        (SELECT sum(codigos_propios) FROM bodegas))";
    assert_eq!(prueba.texto(quedan).await, "0 0");
    assert_eq!(prueba.base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    let de_b = prueba.base.sesion(&HUELLA_B).await.unwrap().unwrap();
    assert_eq!(de_b.bodega, B);

    // Con esa misma bodega ya se puede guardar y bajar, con los permisos nuevos.
    let mut escritura = prueba.base.escribir(A).await.unwrap();
    let datos = DatosProducto {
        id: Uuid::from_u128(1),
        codigo: None,
        nombre: &NombreProducto::leer("Leche inventada").unwrap(),
        por_kilo: false,
        precio: precio_de_venta(450).unwrap(),
        edicion: None,
    };
    let guardado = escritura.guardar_producto(QUIEN_A, datos).await.unwrap();
    escritura.confirmar().await.unwrap();
    let Guardado::Creado(producto) = guardado else {
        panic!("no se creó: {guardado:?}");
    };
    assert_eq!(
        (producto.codigo.as_str(), producto.version),
        ("2000100000014", 8)
    );
    let mut lectura = prueba.base.leer(A).await.unwrap();
    assert_eq!(
        lectura.productos_desde(0).await.unwrap(),
        (vec![producto], false)
    );
}
