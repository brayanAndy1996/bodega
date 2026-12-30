//! La cuarta migración sobre una base con las tres primeras y datos (spec 004, CA-9), la quinta
//! sobre una con las cuatro primeras (spec 005, CA-17), la sexta con las cinco primeras (spec 006,
//! CA-13), la séptima con las seis primeras y ventas guardadas (spec 008, CA-12), la octava con las
//! siete primeras (spec 009, CA-14), la novena con las ocho primeras (spec 010, CA-15), la décima con las
//! nueve primeras y lo fiado (spec 011, CA-18), la undécima con las diez primeras (spec 013, CA-15), la
//! duodécima con las once primeras y ventas marcadas (spec 014, CA-15), y la decimotercera con las doce
//! primeras (spec 015, CA-12).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{CARMEN, LUCIA, crear, cuenta_de, fiada, fiado, sin_deuda};
use comun::hechas::{HORA, anulada, ver};
use comun::pagos::{pagado, pago};
use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar};
use comun::resumen::ver_resumen;
use comun::stock::{Cuenta, Llego, contado, corregir, costo_de_ahora, recibir};
use comun::ventas::{
    DeVenta, Linea, PAPA, YAPE, efectivo, monto, movido, otro, peso, vender, vendida, venta,
};
use comun::{A, B, HUELLA_A, HUELLA_B, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{
    AlAnular, ClienteGuardado, DatosProducto, Guardado, MIGRADOR, Motivo, Movido, Producto, Vendido,
};
use dominio::Dinero;
use dominio::productos::{NombreProducto, precio_de_venta};
use dominio::ventas::Medio;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Todo menos los productos. Las columnas nuevas de `bodegas` y `sesiones` se dejan fuera: antes no
/// estaban.
async fn lo_que_se_conserva(prueba: &Prueba) -> Vec<String> {
    prueba
        .textos(
            "SELECT 'bodegas' || (to_jsonb(t) - 'codigos_propios' - 'revisadas_hasta'
                                            - 'suscripcion_en' - 'solo_ver_desde')::text FROM bodegas t
             UNION ALL SELECT 'usuarios' || (to_jsonb(t) - 'nombre' - 'por_plan')::text FROM usuarios t
             UNION ALL SELECT 'sesiones' || (to_jsonb(t) - 'modelo' - 'apartada_en')::text FROM sesiones t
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
    // El plan se cambiaba así, sin dejar fila en ningún libro.
    prueba.vienen_de_antes_de_la_020();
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
        stock: None,
        minimo: None,
        vence: None,
        costo: None,
        costo_visto: None,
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

/// Todo lo que había con la 004. Las columnas nuevas de `productos` se dejan fuera.
async fn lo_de_la_004(prueba: &Prueba) -> Vec<String> {
    let mut todo = lo_que_se_conserva(prueba).await;
    let productos =
        "SELECT 'productos' || (to_jsonb(t) - 'stock' - 'contado' - 'minimo' - 'vence' - 'foto')::text
                       FROM productos t ORDER BY 1";
    todo.extend(prueba.textos(productos).await);
    todo.extend(
        prueba
            .textos("SELECT id || ' ' || codigos_propios FROM bodegas ORDER BY 1")
            .await,
    );
    todo
}

#[sqlx::test(migrations = false)]
async fn ca_17_migrar_deja_los_productos_igual_sin_contar_y_sin_costo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(4, &prueba.admin).await.unwrap();
    prueba.sembrar().await;
    // Las dos bodegas venían trabajando: productos editados, por unidad y por kilo.
    prueba
        .sql(
            "UPDATE bodegas SET version = 9, codigos_propios = 3;
             INSERT INTO productos
                 (bodega_id, id, nombre, se_vende_por, precio, codigo, version, edicion)
             SELECT b.id, p.id, p.nombre, p.forma, p.precio, p.codigo, p.version, p.edicion
               FROM bodegas b,
                    (VALUES (uuid '00000000-0000-0000-0000-000000000011', 'Leche inventada',
                             'unidad', 450, '7751271021975', 4, 1),
                            (uuid '00000000-0000-0000-0000-000000000012', 'Papa inventada',
                             'kilo', 350, '96385074', 9, 3))
                        AS p (id, nombre, forma, precio, codigo, version, edicion);
             INSERT INTO bitacora (bodega_id, usuario_id, accion, objeto, despues)
             SELECT bodega_id, id, 'producto_creado', gen_random_uuid(), 450 FROM usuarios;
             INSERT INTO intentos_ingreso (clave, fallos) VALUES (sha256('x'), ARRAY[now()])",
        )
        .await;
    let nuevas = "SELECT count(*)::text FROM information_schema.tables
                   WHERE table_name IN ('movimientos_stock', 'costos', 'compras')";
    assert_eq!(prueba.texto(nuevas).await, "0", "ya estaba la quinta");
    let antes = lo_de_la_004(&prueba).await;
    // Las 9 de las otras tablas, 4 productos y las 2 cuentas de códigos.
    assert_eq!(antes.len(), 15);

    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(nuevas).await, "3");
    assert_eq!(lo_de_la_004(&prueba).await, antes);
    let quedan = "SELECT string_agg(DISTINCT stock || ' ' || contado, ',') FROM productos";
    assert_eq!(prueba.texto(quedan).await, "0 false");
    for tabla in ["movimientos_stock", "costos", "compras"] {
        let filas = format!("SELECT count(*)::text FROM {tabla}");
        assert_eq!(prueba.texto(&filas).await, "0", "{tabla}");
    }
    assert_eq!(prueba.base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    let de_b = prueba.base.sesion(&HUELLA_B).await.unwrap().unwrap();
    assert_eq!(de_b.bodega, B);

    // Los de antes se bajan sin contar, y ya se pueden contar y recibir. Crear también sirve.
    let papa = Producto {
        id: Uuid::from_u128(0x12),
        codigo: "96385074".to_owned(),
        nombre: "Papa inventada".to_owned(),
        por_kilo: true,
        precio: 350,
        stock: 0,
        contado: false,
        minimo: None,
        vence: None,
        foto: None,
        version: 9,
        edicion: 3,
    };
    let base = &prueba.base;
    assert_eq!(bajar(base, A, 4).await, (vec![papa.clone()], false));
    creado(base, QUIEN_A, PAN).await;
    assert_eq!(costo_de_ahora(base, A, 0x12).await, None);
    let cuenta = Cuenta {
        id: 0x81,
        producto: 0x12,
        por_kilo: true,
        habia: 0,
        hay: 2500,
        motivo: Motivo::PrimerConteo,
    };
    let papa = |stock, version| {
        let papa = Producto {
            version,
            ..papa.clone()
        };
        contado(papa, stock)
    };
    let respuesta = corregir(base, QUIEN_A, cuenta).await;
    assert_eq!(respuesta, Movido::Nuevo(papa(2500, 11)));
    let llego = Llego {
        id: 0x71,
        producto: 0x12,
        por_kilo: true,
        cantidad: 20_000,
        precio: None,
        compra: Some((Some(4500), None)),
    };
    let respuesta = recibir(base, QUIEN_A, llego).await;
    assert_eq!(respuesta, Movido::Nuevo(papa(22_500, 12)));
    assert_eq!(costo_de_ahora(base, A, 0x12).await, Some((4500, 20_000)));
}

/// Todo lo que había con la 005, fila por fila y con todas sus columnas. La que agrega la octava al
/// libro se deja fuera: antes no estaba.
async fn lo_de_la_005(prueba: &Prueba) -> Vec<String> {
    let mut todo = lo_de_la_004(prueba).await;
    todo.extend(
        prueba
            .textos(
                "SELECT 'productos' || t::text FROM productos t
                 UNION ALL SELECT 'movimientos' || (to_jsonb(t) - 'anula')::text
                             FROM movimientos_stock t
                 UNION ALL SELECT 'costos' || (to_jsonb(t) - 'llegada_id')::text FROM costos t
                 UNION ALL SELECT 'compras' || t::text FROM compras t ORDER BY 1",
            )
            .await,
    );
    todo
}

#[sqlx::test(migrations = false)]
async fn ca_13_migrar_una_base_de_la_005_no_cambia_nada_y_ya_se_vende(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(5, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.sembrar().await;
    let base = &prueba.base;
    // Las dos bodegas venían trabajando: con stock y costo, sin contar y por kilo.
    let llegan = Llego {
        id: 0x71,
        producto: LECHE.id,
        por_kilo: false,
        cantidad: 10,
        precio: Some(460),
        compra: Some((Some(4200), Some("Distribuidora inventada"))),
    };
    let cuentan = Cuenta {
        id: 0x81,
        producto: LECHE.id,
        por_kilo: false,
        habia: 34,
        hay: 30,
        motivo: Motivo::SeMalogro,
    };
    let leche = Pedido {
        stock: Some(24),
        costo: Some(380),
        ..LECHE
    };
    let papa = Pedido {
        id: 0x12,
        por_kilo: true,
        ..PAN
    };
    for quien in [QUIEN_A, QUIEN_B] {
        creado(base, quien, leche).await;
        recibir(base, quien, llegan).await;
        corregir(base, quien, cuentan).await;
        creado(base, quien, PAN).await;
        prueba.con_stock(quien, papa, 2500).await;
        let otro_nombre = Pedido {
            nombre: "Papa inventada",
            edicion: Some(1),
            ..papa
        };
        let editada = guardar(base, quien, otro_nombre).await;
        assert!(matches!(editada, Guardado::Editado(_)), "{editada:?}");
    }
    let nuevas = "SELECT count(*)::text FROM information_schema.tables
                   WHERE table_name IN ('ventas', 'venta_lineas')";
    assert_eq!(prueba.texto(nuevas).await, "0", "ya estaba la sexta");
    let antes = lo_de_la_005(&prueba).await;
    let en_el_celular = bajar(base, A, 0).await;
    let filas = "SELECT concat_ws(' ', (SELECT count(*) FROM productos),
                                       (SELECT count(*) FROM movimientos_stock),
                                       (SELECT count(*) FROM costos),
                                       (SELECT count(*) FROM compras),
                                       (SELECT count(*) FROM bitacora))";
    assert_eq!(prueba.texto(filas).await, "6 8 4 2 14");

    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(nuevas).await, "2");
    assert_eq!(lo_de_la_005(&prueba).await, antes);
    assert_eq!(bajar(base, A, 0).await, en_el_celular);
    assert_eq!(prueba.ventas().await, Vec::<String>::new());
    assert_eq!(prueba.lineas().await, Vec::<String>::new());
    assert_eq!(prueba.base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));

    // Con lo que ya había se puede vender, con su costo de antes; y una llegada vieja se reconoce.
    let hay = |id: u128| {
        let id = Uuid::from_u128(id);
        let producto = en_el_celular.0.iter().find(|p| p.id == id);
        producto.unwrap().clone()
    };
    let lineas = [(LECHE.id, 2, 460), (PAN.id, 3, 30)];
    let respuesta = vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    let quedan = [movido(&hay(LECHE.id), 28, 8), movido(&hay(PAN.id), -3, 8)];
    assert_eq!(respuesta, quedan);
    let costos =
        "SELECT string_agg(coalesce(costo::text, '-'), ' ' ORDER BY numero) FROM venta_lineas";
    assert_eq!(prueba.texto(costos).await, "840 -");
    let otra_vez = recibir(base, QUIEN_A, llegan).await;
    assert_eq!(otra_vez, Movido::Repetido(quedan[0].clone()));
}

/// Las dos bodegas venían vendiendo con la 006: por unidad, en efectivo y con lo que pasó a kilo.
/// Devuelve en qué quedaron la leche, el pan y la papa de A. Deja prestadas las columnas de la 017:
/// quien la llama las quita antes de migrar.
async fn con_ventas_de_la_006(prueba: &Prueba) -> [Producto; 3] {
    MIGRADOR.run_to(6, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, LECHE, 24).await;
        prueba.con_stock(quien, PAN, 46).await;
        prueba.con_stock(quien, PAPA, 3000).await;
        prueba
            .sembrar_costo(quien, PAPA.id, (250, 1000), true, 6)
            .await;
        let lineas = [(LECHE.id, 1, 450), (PAN.id, 5, 30), (PAN.id, 5, 30)];
        prueba.sembrar_venta(quien, Some(0x91), &lineas).await;
        // Ya era por kilo cuando llegó: entró marcada y no movió nada.
        let de_papa = [(PAPA.id, 3, 120), (PAN.id, 1, 30)];
        prueba.sembrar_venta(quien, Some(0x92), &de_papa).await;
    }
    prueba
        .sql(
            "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                 redondeo, total, total_declarado, paga_con, hora_celular,
                                 reloj_celular, hora, marcas, version)
             SELECT bodega_id, '00000000-0000-0000-0000-000000000093', usuario_id, dispositivo,
                    'efectivo', 237, 7, 230, 230, 500, hora_celular, reloj_celular, hora,
                    ARRAY['forma_cambiada'], 9
               FROM ventas WHERE id = '00000000-0000-0000-0000-000000000091';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo,
                                       cantidad, precio, importe, costo)
             SELECT id, '00000000-0000-0000-0000-000000000093', 1,
                    '00000000-0000-0000-0000-000000000066', 'Papa de antes', 'unidad', 1, 237, 237,
                    169 FROM bodegas;
             UPDATE bodegas SET version = 9",
        )
        .await;
    let (productos, _) = bajar(&prueba.base, A, 0).await;
    [LECHE.id, PAN.id, PAPA.id].map(|id| {
        let id = Uuid::from_u128(id);
        productos.iter().find(|p| p.id == id).unwrap().clone()
    })
}

#[sqlx::test(migrations = false)]
async fn ca_12_migrar_una_base_de_la_006_no_cambia_ninguna_venta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [leche, pan, _] = con_ventas_de_la_006(&prueba).await;
    let base = &prueba.base;
    let vacios = "SELECT string_agg(column_name, ' ' ORDER BY column_name)
                    FROM information_schema.columns
                   WHERE table_name = 'venta_lineas' AND is_nullable = 'YES'";
    let permisos = "SELECT concat_ws(' ', table_name, column_name, grantee, privilege_type)
                      FROM information_schema.column_privileges
                     WHERE table_schema = 'public' AND grantee <> 'mb_migra'
                       AND table_name NOT IN ('anulaciones', 'clientes', 'movimientos_cuenta', 'gastos')
                       AND column_name NOT IN ('anula', 'apartada_en', 'cierre', 'cliente_id',
                                               'modelo', 'revisadas_hasta')
                       AND (table_name, column_name, grantee, privilege_type)
                           <> ('bodegas', 'version', 'mb_plataforma', 'UPDATE') ORDER BY 1";
    assert_eq!(
        prueba.texto(vacios).await,
        "costo movimiento_id precio_catalogo",
        "ya estaba la séptima"
    );
    // Estas, antes de mirar los permisos: salen en cada columna, y aquí no se llega a la 0019.
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    let antes = (
        prueba.foto_sin_anular().await,
        prueba.textos(permisos).await,
    );
    let filas = "SELECT concat_ws(' ', (SELECT count(*) FROM ventas),
                                       (SELECT count(*) FROM venta_lineas))";
    assert_eq!(prueba.texto(filas).await, "6 12");

    prueba.quitar_las_columnas_de_la_017().await;
    // Hasta la 0016: la 0017 sí cambia permisos, y los mira `base_panel_migracion.rs`.
    MIGRADOR.run_to(16, &prueba.admin).await.unwrap();

    assert_eq!(
        prueba.texto(vacios).await,
        "cantidad costo movimiento_id precio precio_catalogo producto_id"
    );
    let despues = (
        prueba.foto_sin_anular().await,
        prueba.textos(permisos).await,
    );
    assert_eq!(despues, antes);
    // Las reglas nuevas revisaron también las filas de antes.
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");

    // La app de la 006 repite una venta de antes, y se reconoce; con otro dato, también.
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    let hora = "round(extract(epoch FROM v.hora_celular) * 1000)::bigint";
    let hora = prueba.de_las_ventas(A, hora).await[0].parse().unwrap();
    let lineas = [(LECHE.id, 1, 450), (PAN.id, 5, 30), (PAN.id, 5, 30)];
    let de_antes = DeVenta {
        hora,
        ..venta(0x91, &lineas, YAPE)
    };
    let foto = prueba.foto().await;
    let repetida = Vendido::Repetida {
        total: Dinero::centimos(750),
        productos: vec![leche, pan.clone()],
    };
    assert_eq!(vender(base, QUIEN_A, &de_antes).await, repetida);
    let con_otra = DeVenta {
        lineas: lineas[..2].to_vec(),
        total: Some(750),
        ..de_antes
    };
    assert_eq!(vender(base, QUIEN_A, &con_otra).await, Vendido::YaGuardada);
    assert_eq!(prueba.foto().await, foto);
    // Y sigue vendiendo.
    let respuesta = vendida(base, QUIEN_A, &venta(0x94, &[(PAN.id, 5, 30)], YAPE)).await;
    assert_eq!(respuesta, [movido(&pan, 30, 10)]);
}

/// Con lo que ya había se vende por kilo, con su costo de antes.
#[sqlx::test(migrations = false)]
async fn ca_12_una_base_de_la_006_ya_vende_por_kilo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let [_, _, papa] = con_ventas_de_la_006(&prueba).await;
    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    MIGRADOR.run(&prueba.admin).await.unwrap();
    let lineas = [
        peso(PAPA.id, 677, 350, 237),
        monto(PAPA.id, 200, 350, 571),
        otro(305),
    ];
    let respuesta = vendida(&prueba.base, QUIEN_A, &venta(0x94, &lineas, YAPE)).await;
    assert_eq!(respuesta, [movido(&papa, 1752, 10)]);
    let costos = "SELECT string_agg(coalesce(costo::text, '-'), ' ' ORDER BY numero)
                    FROM venta_lineas WHERE venta_id = '00000000-0000-0000-0000-000000000094'";
    assert_eq!(prueba.texto(costos).await, "169 143 -");
}

/// Las dos bodegas venían vendiendo con la 008, de los cuatro modos: la octava no cambia ninguna fila,
/// la app de la 008 sigue igual y lo vendido antes se puede anular.
#[sqlx::test(migrations = false)]
async fn ca_14_migrar_una_base_de_la_008_no_cambia_nada_y_ya_se_anula(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(7, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    let base = &prueba.base;
    let lineas = [
        (PAN.id, 5, 30).vendida(),
        peso(PAPA.id, 677, 350, 237),
        monto(PAPA.id, 200, 350, 571),
        otro(305),
    ];
    let llegan = Llego {
        id: 0x71,
        producto: PAN.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: Some((Some(200), Some("Panadería inventada"))),
    };
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.con_stock(quien, PAPA, 3000).await;
        recibir(base, quien, llegan).await;
        // Se siembran: `vender` escribe una columna que con la 008 no estaba.
        prueba.sembrar_venta(quien, Some(0x91), &lineas).await;
        // Una marcada, que no movió nada.
        let papas = [(PAPA.id, 3, 120)];
        prueba.sembrar_venta(quien, Some(0x92), &papas).await;
    }
    // La primera, en efectivo: 150 + 237 + 200 + 305 = 892, y se cobran 890.
    prueba
        .sql(
            "UPDATE ventas SET medio = 'efectivo', paga_con = 1000, redondeo = 2, total = 890,
                               total_declarado = 890
              WHERE id = '00000000-0000-0000-0000-000000000091'",
        )
        .await;
    let hora = "round(extract(epoch FROM v.hora_celular) * 1000)::bigint";
    let pedida = DeVenta {
        hora: prueba.de_las_ventas(A, hora).await[0].parse().unwrap(),
        ..venta(0x91, &lineas, efectivo(1000))
    };
    let nueva = "SELECT concat_ws(' ',
                        (SELECT count(*) FROM information_schema.tables
                          WHERE table_name = 'anulaciones'),
                        (SELECT count(*) FROM information_schema.columns
                          WHERE table_name = 'movimientos_stock' AND column_name = 'anula'))";
    assert_eq!(prueba.texto(nueva).await, "0 0", "ya estaba la octava");
    let antes = prueba.foto_sin_anular().await;
    let (productos, _) = bajar(base, A, 0).await;

    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(nueva).await, "1 1");
    // Con la columna nueva vacía y la tabla nueva sin filas, `foto` no agrega nada más que desde cuándo
    // está cada una en «Solo ver», que se mira en `base_solo_ver_migracion.rs`, y de qué llegada es el
    // costo que había en cada una, que la 0021 llena.
    let migrada = prueba.foto().await;
    let mut sin_lo_nuevo = migrada.clone();
    sin_lo_nuevo
        .retain(|fila| !fila.starts_with("solo ver ") && !fila.starts_with("de la llegada "));
    assert_eq!(
        (sin_lo_nuevo, migrada.len()),
        (antes.clone(), antes.len() + 4)
    );
    assert_eq!(bajar(base, A, 0).await.0, productos);
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");

    // La app de la 008 repite una de antes y vende otra.
    let hay = |id: u128| {
        let id = Uuid::from_u128(id);
        productos.iter().find(|p| p.id == id).unwrap().clone()
    };
    let (pan, papa) = (hay(PAN.id), hay(PAPA.id));
    assert_eq!((pan.stock, papa.stock), (51, 1752));
    let repetida = Vendido::Repetida {
        total: Dinero::centimos(890),
        productos: vec![pan.clone(), papa.clone()],
    };
    assert_eq!(vender(base, QUIEN_A, &pedida).await, repetida);
    assert_eq!(prueba.foto().await, migrada);
    let otra = venta(0x93, &[(PAN.id, 1, 30)], YAPE);
    assert_eq!(vendida(base, QUIEN_A, &otra).await, [movido(&pan, 50, 8)]);

    // Y las de antes se ven y se anulan.
    let (hecha, productos) = anulada(base, QUIEN_A, 0x91).await;
    assert_eq!(productos, [movido(&pan, 55, 9), movido(&papa, 3000, 9)]);
    let dice: Vec<AlAnular> = hecha.lineas.iter().map(|l| l.al_anular).collect();
    let vuelve = AlAnular::Vuelve;
    assert_eq!(dice, [vuelve, vuelve, vuelve, AlAnular::NoVuelve]);
    let marcada = ver(base, A, 0x92).await.unwrap();
    assert_eq!(marcada.lineas[0].al_anular, AlAnular::NoVuelve);
    assert_eq!(ver(base, B, 0x91).await.unwrap().anulada, None);
}

/// Las dos bodegas venían vendiendo y anulando con la 009: la novena no cambia ninguna fila, la app de
/// la 009 sigue igual y ya se puede fiar.
#[sqlx::test(migrations = false)]
async fn ca_15_migrar_una_base_de_la_009_no_cambia_ninguna_fila_y_ya_se_fia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(8, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    let base = &prueba.base;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.con_stock(quien, PAPA, 3000).await;
        prueba.sembrar_costo(quien, PAN.id, (20, 1), false, 2).await;
        let lineas = [
            (PAN.id, 5, 30).vendida(),
            peso(PAPA.id, 677, 350, 237),
            otro(305),
        ];
        // La 91 y la 92, en las versiones 5 y 6; la 92 se anula en la 7.
        for id in [0x91, 0x92] {
            prueba.sembrar_venta(quien, Some(id), &lineas).await;
        }
        prueba.sembrar_anulacion(quien, 0x92).await;
    }
    let nueva = "SELECT concat_ws(' ',
                        (SELECT count(*) FROM information_schema.tables
                          WHERE table_name IN ('clientes', 'movimientos_cuenta')),
                        (SELECT count(*) FROM information_schema.columns
                          WHERE table_name = 'ventas' AND column_name = 'cliente_id'))";
    assert_eq!(prueba.texto(nueva).await, "0 0", "ya estaba la novena");
    let anulado = "SELECT t::text FROM anulaciones t
                   UNION ALL SELECT concat_ws(' ', id, anula) FROM movimientos_stock ORDER BY 1";
    let antes = (prueba.foto_sin_anular().await, prueba.textos(anulado).await);
    let (productos, _) = bajar(base, A, 0).await;

    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(nueva).await, "2 1");
    let despues = (prueba.foto_sin_anular().await, prueba.textos(anulado).await);
    assert_eq!(despues, antes);
    let nuevas = "SELECT concat_ws(' ', (SELECT count(*) FROM clientes),
                                        (SELECT count(*) FROM movimientos_cuenta),
                                        (SELECT count(cliente_id) FROM ventas))";
    assert_eq!(prueba.texto(nuevas).await, "0 0 0");
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");
    assert_eq!(bajar(base, A, 0).await.0, productos);

    // Lo de antes se ve, y se anula como siempre.
    assert!(ver(base, A, 0x92).await.unwrap().anulada.is_some());
    anulada(base, QUIEN_A, 0x91).await;

    // Y con lo que ya había se le fía a alguien nuevo.
    let creado = crear(base, QUIEN_A, CARMEN).await;
    assert_eq!(creado, ClienteGuardado::Creado(sin_deuda(CARMEN, 9, 1)));
    let pedida = venta(0x93, &[(PAN.id, 5, 30)], fiado(CARMEN));
    let queda = fiada(base, QUIEN_A, &pedida).await;
    assert_eq!((queda.deuda, queda.version), (150, 10));
}

/// Borrar una bodega se lleva sus ventas y sus líneas, y no toca las de otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_una_bodega_se_va_con_sus_ventas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.con_stock(quien, LECHE, 24).await;
        prueba.sembrar_costo(quien, PAN.id, (20, 1), false, 4).await;
        let lineas = [(PAN.id, 2, 30), (LECHE.id, 1, 450)];
        prueba.sembrar_venta(quien, Some(0x91), &lineas).await;
        let al_peso = Pedido {
            por_kilo: true,
            edicion: Some(1),
            ..LECHE
        };
        guardar(&prueba.base, quien, al_peso).await;
        // Una línea sin movimiento también se va.
        prueba.sembrar_venta(quien, Some(0x92), &lineas).await;
    }
    let mut antes = prueba.foto().await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    let de_a = A.to_string();
    antes.retain(|fila| !fila.contains(&de_a));
    assert_eq!(prueba.foto().await, antes);
    let quedan = "SELECT concat_ws(' ', (SELECT count(*) FROM bodegas),
                                        (SELECT count(*) FROM usuarios),
                                        (SELECT count(*) FROM ventas),
                                        (SELECT count(*) FROM venta_lineas))";
    assert_eq!(prueba.texto(quedan).await, "1 1 2 4");
}

/// Las dos bodegas venían fiando con la 010: la décima no cambia ninguna fila, sus cuatro columnas
/// quedan vacías, y lo fiado antes ya se paga y se anula (spec 011, CA-18).
#[sqlx::test(migrations = false)]
async fn ca_18_migrar_una_base_de_la_010_no_cambia_ninguna_fila_y_ya_se_paga(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(9, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    let base = &prueba.base;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.sembrar_cliente(quien, CARMEN).await;
        prueba.sembrar_cliente(quien, LUCIA).await;
        // Se siembran: ni fiar ni anular de hoy conocen una base sin la décima.
        for (venta, cliente, importe) in [
            (0x91, CARMEN, 857),
            (0x92, CARMEN, 1700),
            (0x93, LUCIA, 230),
        ] {
            prueba
                .sembrar_fiado(quien, venta, cliente, importe, HORA)
                .await;
        }
        prueba
            .sembrar_venta(quien, Some(0x94), &[(PAN.id, 5, 30)])
            .await;
        prueba.sembrar_anulacion(quien, 0x94).await;
    }
    let nuevas = "SELECT string_agg(column_name, ' ' ORDER BY column_name)
                    FROM information_schema.columns
                   WHERE table_schema = 'public' AND table_name = 'movimientos_cuenta'
                     AND column_name IN ('medio', 'de_pago', 'anula', 'dispositivo')";
    let nuevas = format!("SELECT coalesce(({nuevas}), '')");
    assert_eq!(prueba.texto(&nuevas).await, "", "ya estaba la décima");
    let resto = "SELECT 'clientes' || to_jsonb(t)::text FROM clientes t
                 UNION ALL SELECT 'ventas' || (to_jsonb(t) - 'cierre' - 'entrego_id')::text FROM ventas t
                 UNION ALL SELECT 'anulaciones' || to_jsonb(t)::text FROM anulaciones t
                 UNION ALL SELECT 'stock' || to_jsonb(t)::text FROM movimientos_stock t
                 UNION ALL
                 SELECT 'cuentas' || (to_jsonb(t) - 'medio' - 'de_pago' - 'anula' - 'dispositivo')::text
                   FROM movimientos_cuenta t ORDER BY 1";
    let antes = (prueba.foto_sin_anular().await, prueba.textos(resto).await);

    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(
        prueba.texto(&nuevas).await,
        "anula de_pago dispositivo medio"
    );
    let despues = (prueba.foto_sin_anular().await, prueba.textos(resto).await);
    assert_eq!(despues, antes);
    let llenas = "SELECT count(*)::text FROM movimientos_cuenta
                   WHERE num_nonnulls(medio, de_pago, anula, dispositivo) > 0";
    assert_eq!(prueba.texto(llenas).await, "0");
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");
    // Quien migra no siempre es superusuario: `mover_deuda` lee las dos tablas con una regla propia.
    let reglas =
        "SELECT c.relname || ' ' || p.polcmd::text || ' ' || (p.polroles = ARRAY[c.relowner])
                    FROM pg_policy p JOIN pg_class c ON c.oid = p.polrelid
                   WHERE p.polname = 'libro_de_cuenta' ORDER BY 1";
    assert_eq!(
        prueba.textos(reglas).await,
        ["clientes * true", "movimientos_cuenta r true"]
    );

    // Y lo fiado con la 010 se paga y se anula: de 2557 paga 1700, y se anula el de 857.
    let (_, queda) = pagado(base, QUIEN_A, pago(0x71, CARMEN, 1700, Medio::YapePlin)).await;
    assert_eq!(queda.deuda, 857);
    let (hecha, _) = anulada(base, QUIEN_A, 0x91).await;
    assert!(hecha.anulada.is_some());
    let cuenta = cuenta_de(base, A, CARMEN, None).await.unwrap();
    assert_eq!((cuenta.cliente.deuda, cuenta.movimientos.len()), (0, 3));
    // La de B sigue como estaba.
    let cuenta = cuenta_de(base, B, CARMEN, None).await.unwrap();
    assert_eq!((cuenta.cliente.deuda, cuenta.movimientos.len()), (2557, 2));
}

/// Las dos bodegas venían trabajando con la 011: la undécima no cambia ninguna fila, el modelo queda
/// vacío y las sesiones siguen sirviendo (spec 013, CA-15). La 012 no toca la base.
#[sqlx::test(migrations = false)]
async fn ca_15_migrar_una_base_de_la_011_no_cambia_ninguna_fila_y_las_sesiones_sirven(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(10, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.sembrar_cliente(quien, CARMEN).await;
        prueba.sembrar_fiado(quien, 0x91, CARMEN, 857, HORA).await;
        prueba
            .sembrar_venta(quien, Some(0x92), &[(PAN.id, 5, 30)])
            .await;
        prueba.sembrar_anulacion(quien, 0x92).await;
    }
    // En A, además: seis celulares más, que hasta hoy no tenían tope; una cerrada, una vencida, y una
    // que dejó de ser conocida. Se siembran: entrar, con el código de hoy, escribe el modelo.
    prueba
        .sql(&format!(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en, usada_en,
                                   cerrada_en, motivo_cierre, conocido)
             SELECT '{A}', '{}', gen_random_uuid(), decode(repeat(n, 32), 'hex'),
                    now() - interval '200 days', now() - usada, cerrada, motivo, conocido
               FROM (VALUES ('01', interval '1 hour', NULL::timestamptz, NULL, true),
                            ('02', interval '2 hours', NULL, NULL, true),
                            ('03', interval '3 hours', NULL, NULL, true),
                            ('04', interval '4 hours', NULL, NULL, true),
                            ('05', interval '5 hours', NULL, NULL, true),
                            ('06', interval '6 hours', NULL, NULL, true),
                            ('07', interval '7 hours', now(), 'salir', true),
                            ('08', interval '100 days', NULL, NULL, true),
                            ('09', interval '9 hours', now(), 'pin_cambiado', false))
                    AS s (n, usada, cerrada, motivo, conocido);
             UPDATE bodegas SET plan = 'basico' WHERE id = '{B}'",
            QUIEN_A.usuario
        ))
        .await;
    // El plan se cambiaba así, sin dejar fila en ningún libro.
    prueba.vienen_de_antes_de_la_020();
    let nueva = "SELECT concat_ws(' ',
                        (SELECT count(*) FROM information_schema.columns
                          WHERE table_name = 'sesiones' AND column_name = 'modelo'),
                        (SELECT count(*) FROM pg_indexes WHERE indexname = 'sesiones_abiertas'))";
    assert_eq!(prueba.texto(nueva).await, "0 0", "ya estaba la undécima");
    let resto = "SELECT 'clientes' || t::text FROM clientes t
                 UNION ALL SELECT 'cuentas' || t::text FROM movimientos_cuenta t
                 UNION ALL SELECT 'anulaciones' || t::text FROM anulaciones t
                 UNION ALL SELECT 'ventas' || (to_jsonb(t) - 'cierre' - 'entrego_id')::text FROM ventas t
                 UNION ALL SELECT 'stock' || t::text FROM movimientos_stock t ORDER BY 1";
    let antes = (prueba.foto_sin_anular().await, prueba.textos(resto).await);

    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(nueva).await, "1 1");
    let despues = (prueba.foto_sin_anular().await, prueba.textos(resto).await);
    assert_eq!(despues, antes);
    let modelos = "SELECT concat_ws(' ', count(*), count(modelo)) FROM sesiones";
    assert_eq!(prueba.texto(modelos).await, "11 0");
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");

    // Los siete siguen adentro, aunque pasen del tope, y salen sin nombre.
    let base = &prueba.base;
    let lista = base.celulares(QUIEN_A, &HUELLA_A).await.unwrap();
    assert_eq!((lista.celulares.len(), lista.tope), (7, 5));
    assert!(lista.celulares.iter().all(|c| c.modelo.is_none()));
    let lista = base.celulares(QUIEN_B, &HUELLA_B).await.unwrap();
    assert_eq!((lista.celulares.len(), lista.tope), (1, 1));
    for n in 1..=9 {
        let sirve = base.sesion(&[n; 32]).await.unwrap().is_some();
        assert_eq!(sirve, n <= 6, "{n}");
    }
    assert_eq!(base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    assert_eq!(base.sesion(&HUELLA_B).await.unwrap(), Some(QUIEN_B));
}

/// Las dos bodegas venían trabajando con la 013: la duodécima no cambia ninguna fila, sus tres columnas
/// quedan sin nada, y las que ya estaban marcadas salen como nuevas (spec 014, CA-15).
#[sqlx::test(migrations = false)]
async fn ca_15_migrar_una_base_de_la_013_no_cambia_ninguna_fila_y_las_marcadas_salen_nuevas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(11, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.con_stock(quien, PAN, 46).await;
        prueba.sembrar_cliente(quien, CARMEN).await;
        prueba.sembrar_fiado(quien, 0x91, CARMEN, 857, HORA).await;
        for id in [0x92, 0x93, 0x94] {
            prueba
                .sembrar_venta(quien, Some(id), &[(PAN.id, 5, 30)])
                .await;
        }
        prueba.sembrar_anulacion(quien, 0x94).await;
    }
    // Las cuatro marcas de antes: la 92 lleva dos, la 94 está anulada, y la 95 no movió nada.
    prueba
        .sql(
            "UPDATE ventas SET total_declarado = 100, marcas = '{total_distinto,hora_corregida}',
                    hora_celular = hora + interval '730 days'
              WHERE id = '00000000-0000-0000-0000-000000000092';
             UPDATE ventas SET marcas = '{precio_distinto}'
              WHERE id = '00000000-0000-0000-0000-000000000094';
             UPDATE venta_lineas SET precio_catalogo = 40
              WHERE venta_id = '00000000-0000-0000-0000-000000000094'",
        )
        .await;
    prueba
        .sembrar_venta(QUIEN_A, Some(0x95), &[peso(PAN.id, 1000, 30, 30)])
        .await;
    let nuevas = "SELECT coalesce(string_agg(table_name || '.' || column_name, ' ' ORDER BY 1), '')
                    FROM information_schema.columns
                   WHERE table_schema = 'public'
                     AND column_name IN ('cierre', 'revisadas_hasta', 'apartada_en')";
    let nuevas = nuevas.replace("ORDER BY 1", "ORDER BY table_name");
    assert_eq!(prueba.texto(&nuevas).await, "", "ya estaba la duodécima");
    let resto = "SELECT 'clientes' || t::text FROM clientes t
                 UNION ALL SELECT 'cuentas' || t::text FROM movimientos_cuenta t
                 UNION ALL SELECT 'anulaciones' || t::text FROM anulaciones t
                 UNION ALL SELECT 'stock' || t::text FROM movimientos_stock t
                 UNION ALL SELECT 'sesiones' || (to_jsonb(t) - 'apartada_en')::text FROM sesiones t
                 UNION ALL SELECT 'fiadas' || concat_ws(' ', id, cliente_id) FROM ventas ORDER BY 1";
    let antes = (prueba.foto_sin_anular().await, prueba.textos(resto).await);

    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    MIGRADOR.run(&prueba.admin).await.unwrap();

    assert_eq!(
        prueba.texto(&nuevas).await,
        "bodegas.revisadas_hasta sesiones.apartada_en ventas.cierre"
    );
    let despues = (prueba.foto_sin_anular().await, prueba.textos(resto).await);
    assert_eq!(despues, antes);
    let vacias = "SELECT concat_ws(' ', (SELECT count(cierre) FROM ventas),
                                        (SELECT sum(revisadas_hasta) FROM bodegas),
                                        (SELECT count(apartada_en) FROM sesiones))";
    assert_eq!(prueba.texto(vacias).await, "0 0 0");
    let sin_revisar = "SELECT count(*)::text FROM pg_constraint WHERE NOT convalidated";
    assert_eq!(prueba.texto(sin_revisar).await, "0");

    // Y ya se ven y se revisan.
    for (bodega, hay, hasta) in [(A, vec![0x95, 0x94, 0x92], 9), (B, vec![0x94, 0x92], 7)] {
        let mut lectura = prueba.base.leer(bodega).await.unwrap();
        let vistas = lectura.ventas_marcadas(None).await.unwrap().unwrap();
        assert!(vistas.ventas.iter().all(|m| m.nueva), "{vistas:?}");
        let cuales: Vec<_> = vistas.ventas.iter().map(|m| m.venta.id.as_u128()).collect();
        assert_eq!((cuales, vistas.hasta), (hay, hasta));
        drop(lectura);
        let mut escritura = prueba.base.escribir(bodega).await.unwrap();
        assert_eq!(escritura.revisar_marcadas(vistas.hasta).await.unwrap(), 0);
        escritura.confirmar().await.unwrap();
    }
}

/// Las dos bodegas venían trabajando con la 014: la decimotercera solo agrega dos índices. No cambia
/// ninguna fila, ningún permiso ni ninguna regla, y lo de antes ya se ve en el resumen (spec 015, CA-12).
#[sqlx::test(migrations = false)]
async fn ca_12_migrar_una_base_de_la_014_no_cambia_filas_ni_permisos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(12, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
    }
    prueba
        .sql("UPDATE bodegas SET revisadas_hasta = 3; UPDATE sesiones SET apartada_en = now()")
        .await;
    // Aquí no se llega a la 0015: la foto se saca ya sin ellas.
    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    let indices =
        "SELECT coalesce(string_agg(indexname, ' ' ORDER BY indexname), '') FROM pg_indexes
                    WHERE indexname IN ('movimientos_cuenta_cobros', 'anulaciones_en')";
    assert_eq!(
        prueba.texto(indices).await,
        "",
        "ya estaba la decimotercera"
    );
    // De cada tabla: permisos, también por columna, dueño y seguridad por fila; sus reglas; y las
    // funciones con quién las usa.
    let permisos = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relowner::regrole, c.relacl,
                                     c.relrowsecurity, c.relforcerowsecurity)
                      FROM pg_class c
                     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
                    UNION ALL
                    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, a.attacl)
                      FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
                     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND a.attnum > 0
                    UNION ALL SELECT 'regla ' || p::text FROM pg_policies p
                    UNION ALL
                    SELECT concat_ws(' ', 'funcion', proname, proowner::regrole, proacl, prosecdef, prosrc)
                      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
                     ORDER BY 1";
    let antes = (prueba.foto().await, prueba.textos(permisos).await);

    MIGRADOR.run_to(13, &prueba.admin).await.unwrap();

    assert_eq!(
        prueba.texto(indices).await,
        "anulaciones_en movimientos_cuenta_cobros"
    );
    let despues = (prueba.foto().await, prueba.textos(permisos).await);
    assert_eq!(despues, antes);
    let sin_validar = "SELECT count(*)::text FROM pg_index WHERE NOT indisvalid";
    assert_eq!(prueba.texto(sin_validar).await, "0");

    for bodega in [A, B] {
        let vista = ver_resumen(&prueba.base, bodega, "2026-12-22").await;
        let hoy = vista.resumen.de_hoy;
        assert_eq!((hoy.ventas, hoy.vendido), (5, Dinero::centimos(5750)));
        assert_eq!(
            vista.ganancias.del_mes.ganancia,
            Some(Dinero::centimos(27_432))
        );
    }
}
