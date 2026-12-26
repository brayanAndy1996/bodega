//! Spec 009: la lista de ventas de un día y una venta con sus líneas, contra PostgreSQL (CA-4 a
//! CA-7 y CA-9). Los montos están escritos a mano. Los días son de marzo: no dependen de cuándo
//! corre la prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::HashSet;

use comun::hechas::{anulada, del_dia, dia, pagina, ver};
use comun::productos::{LECHE, PAN, Pedido, creado, guardar};
use comun::stock::{Llego, recibir};
use comun::ventas::{
    DIA, DeVenta, GASEOSA, Linea, MINUTO, PAPA, YAPE, efectivo, monto, otro, peso, vendida, venta,
};
use comun::{A, B, DESDE_OTRO, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{
    AlAnular, DelDia, EnLista, Guardado, Hecha, LineaHecha, LineaVendida, Pago, Suma,
    VENTAS_POR_PAGINA,
};
use dominio::Dinero;
use dominio::ventas::{Cuenta, Medio};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// El 22 de marzo de 2026 a las 12:00 de Lima, en milisegundos desde 1970.
const MEDIODIA: i64 = 1_774_198_800_000;

fn dinero(centimos: i64) -> Dinero {
    Dinero::centimos(centimos)
}

fn suma(ventas: i64, vendido: i64, anuladas: i64, anulado: i64) -> Suma {
    Suma {
        ventas,
        vendido: dinero(vendido),
        anuladas,
        anulado: dinero(anulado),
    }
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

/// La bodega A con leche, gaseosa, pan y papa.
async fn cuatro_productos(prueba: &Prueba) {
    prueba.abrir().await;
    for (pedido, stock) in [(LECHE, 24), (GASEOSA, 24), (PAN, 24), (PAPA, 3000)] {
        prueba.con_stock(QUIEN_A, pedido, stock).await;
    }
    // Se contó la víspera: así las que se ponen en marzo no llegan tras contar.
    prueba.movido_en(MEDIODIA - DIA).await;
}

/// `cuantas` ventas de «Otro monto» con Yape, puestas de una vez por `mb_migra`: la número n es de
/// n céntimos y de n minutos después de `desde`, y su identificador no sigue ese orden.
async fn sembrar_muchas(prueba: &Prueba, desde: &str, cuantas: i64) {
    prueba
        .sql(&format!(
            "WITH nuevas AS (
                 INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                     redondeo, total, total_declarado, hora_celular, reloj_celular,
                                     hora, marcas, version)
                 SELECT '{A}', md5('{desde}' || n)::uuid, '{}', '{}', 'yape_plin', n, 0, n, n, h, h,
                        h, '{{}}', n
                   FROM generate_series(1, {cuantas}) AS n,
                        LATERAL (SELECT timestamp '{desde}' AT TIME ZONE 'America/Lima'
                                        + n * interval '1 minute' AS h) AS en
                 RETURNING bodega_id, id, total)
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', total FROM nuevas",
            QUIEN_A.usuario, QUIEN_A.dispositivo
        ))
        .await;
}

/// Pide las páginas de `dia` una tras otra, desde `despues_de`, hasta que no haya más.
async fn todas_las_paginas(
    prueba: &Prueba,
    dia: &str,
    mut despues_de: Option<Uuid>,
) -> Vec<DelDia> {
    let mut paginas = Vec::new();
    loop {
        let una = pagina(&prueba.base, A, Some(dia), despues_de)
            .await
            .unwrap();
        despues_de = una.ventas.last().map(|v| v.id);
        let hay_mas = una.hay_mas;
        paginas.push(una);
        if !hay_mas {
            return paginas;
        }
        assert!(paginas.len() < 10, "no termina nunca");
    }
}

fn ids(paginas: &[DelDia]) -> Vec<Uuid> {
    let ventas = paginas.iter().flat_map(|p| &p.ventas);
    ventas.map(|v| v.id).collect()
}

// --- CA-4: de qué día se resta ---

/// La primera fila de la tabla de `valores.md`, y la segunda: una compra más cara no cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_co_05_lo_anulado_se_resta_del_dia_de_la_venta(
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
    creado(base, QUIEN_A, con_costo).await;
    let leches = |id, cantidad| venta(id, &[(LECHE.id, cantidad, 450)], YAPE);
    vendida(base, QUIEN_A, &leches(0x91, 1)).await;
    let llegan = |id, pagado| Llego {
        id,
        producto: LECHE.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: Some((Some(pagado), None)),
    };
    recibir(base, QUIEN_A, llegan(0x71, 4200)).await;
    for (id, cantidad) in [(0x92, 3), (0x93, 1), (0x94, 1)] {
        vendida(base, QUIEN_A, &leches(id, cantidad)).await;
    }
    prueba.fechar(0x91, "2026-03-22 00:00:00").await;
    prueba.fechar(0x92, "2026-03-22 23:59:00").await;
    prueba.fechar(0x93, "2026-03-23 00:00:00").await;
    // La 94 es de hoy, que es cuando se anula.
    prueba
        .sql("UPDATE ventas SET hora = recibida_en, hora_celular = recibida_en WHERE version = 6")
        .await;
    let hoy = prueba.hoy().await;
    let sumas = async || {
        let mut sumas = Vec::new();
        for dia in ["2026-03-22", "2026-03-23", &hoy] {
            sumas.push(del_dia(base, A, dia).await.suma);
        }
        sumas
    };
    let del_23_y_de_hoy = [suma(1, 450, 0, 0); 2];
    assert_eq!(
        sumas().await,
        [&[suma(2, 1800, 0, 0)][..], &del_23_y_de_hoy].concat()
    );
    let ganancias = |del_22: &str| {
        [
            format!("2026-03-22|{del_22}"),
            "2026-03-23|30".to_owned(),
            format!("{hoy}|30"),
        ]
    };
    assert_eq!(prueba.ganancia_por_dia().await, ganancias("160"));

    recibir(base, QUIEN_A, llegan(0x72, 5000)).await;
    anulada(base, QUIEN_A, 0x92).await;
    assert_eq!(
        sumas().await,
        [&[suma(1, 450, 1, 1350)][..], &del_23_y_de_hoy].concat()
    );
    assert_eq!(prueba.ganancia_por_dia().await, ganancias("70"));
    // Tampoco una que llega después.
    recibir(base, QUIEN_A, llegan(0x73, 9000)).await;
    assert_eq!(prueba.ganancia_por_dia().await, ganancias("70"));
}

/// La tercera fila: CO-02 en efectivo. Una anulada no resta ni su redondeo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_co_02_anulada_el_dia_queda_en_cero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let con_costo = Pedido {
        stock: Some(3000),
        costo: Some(250),
        ..PAPA
    };
    creado(base, QUIEN_A, con_costo).await;
    let de_papa = venta(0x91, &[peso(PAPA.id, 677, 350, 237)], efectivo(500));
    vendida(base, QUIEN_A, &de_papa).await;
    prueba.fechar(0x91, "2026-03-22 12:00:00").await;
    let del_22 = del_dia(base, A, "2026-03-22").await;
    assert_eq!(del_22.suma, suma(1, 230, 0, 0));
    assert_eq!(prueba.ganancia_por_dia().await, ["2026-03-22|61"]);
    anulada(base, QUIEN_A, 0x91).await;
    let del_22 = del_dia(base, A, "2026-03-22").await;
    assert_eq!(del_22.suma, suma(0, 0, 1, 230));
    assert_eq!(del_22.ventas.len(), 1);
    assert_eq!(prueba.ganancia_por_dia().await, Vec::<String>::new());
}

// --- CA-5: la lista ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_tres_ventas_de_la_mas_nueva_a_la_mas_antigua(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    let base = &prueba.base;
    vendida(base, QUIEN_A, &co_01(0x93)).await;
    // La del medio llega la última, y la última es de otro celular.
    let suelta = venta(0x91, &[otro(150)], YAPE);
    vendida(base, DESDE_OTRO, &suelta).await;
    let de_papa = venta(0x92, &[peso(PAPA.id, 677, 350, 237)], efectivo(500));
    vendida(base, QUIEN_A, &de_papa).await;
    for (id, hora) in [(0x93, "11:59"), (0x92, "12:00"), (0x91, "12:01")] {
        prueba.fechar(id, &format!("2026-03-22 {hora}:00")).await;
    }
    // Lo de la bodega B no se ve ni se suma.
    creado(base, QUIEN_B, PAN).await;
    vendida(base, QUIEN_B, &venta(0x94, &[(PAN.id, 1, 30)], YAPE)).await;
    prueba.fechar(0x94, "2026-03-22 12:00:00").await;
    // La lista dice el nombre que tenía al venderse.
    let otro_nombre = Pedido {
        nombre: "Leche de otra marca",
        edicion: Some(1),
        ..LECHE
    };
    let editada = guardar(base, QUIEN_A, otro_nombre).await;
    assert!(matches!(editada, Guardado::Editado(_)), "{editada:?}");

    let en_lista = |id, minutos, (primero, lineas): (&str, _), medio, total, anulada| EnLista {
        id: Uuid::from_u128(id),
        hora: MEDIODIA + minutos * MINUTO,
        primero: primero.to_owned(),
        lineas,
        medio,
        total: dinero(total),
        anulada,
    };
    let hoy = prueba.hoy().await;
    let esperada = |anulada, suma| DelDia {
        dia: "2026-03-22".to_owned(),
        hoy: hoy.clone(),
        anterior: None,
        siguiente: Some(hoy.clone()),
        suma,
        ventas: vec![
            en_lista(0x91, 1, ("Otro monto", 1), Medio::YapePlin, 150, false),
            en_lista(0x92, 0, ("Papa amarilla", 1), Medio::Efectivo, 230, anulada),
            en_lista(
                0x93,
                -1,
                ("Leche Gloria 400 g", 4),
                Medio::Efectivo,
                1700,
                false,
            ),
        ],
        hay_mas: false,
    };
    assert_eq!(
        del_dia(base, A, "2026-03-22").await,
        esperada(false, suma(3, 2080, 0, 0))
    );
    // Anulada la segunda, sigue en su lugar.
    prueba.sembrar_anulacion(QUIEN_A, 0x92).await;
    assert_eq!(
        del_dia(base, A, "2026-03-22").await,
        esperada(true, suma(2, 1850, 1, 230))
    );
}

/// Una venta con tarjeta, un día sin ventas y sin decir de qué día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_sin_dia_son_las_de_hoy(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let hoy = prueba.hoy().await;
    let vacia = |dia: &str| DelDia {
        dia: dia.to_owned(),
        hoy: hoy.clone(),
        anterior: None,
        siguiente: (dia < hoy.as_str()).then(|| hoy.clone()),
        suma: suma(0, 0, 0, 0),
        ventas: Vec::new(),
        hay_mas: false,
    };
    assert_eq!(pagina(base, A, None, None).await, Some(vacia(&hoy)));
    // El primer día y el último que se pueden pedir.
    for dia in ["1970-01-01", "2026-03-22", "9999-12-31"] {
        assert_eq!(del_dia(base, A, dia).await, vacia(dia), "{dia}");
    }

    vendida(base, QUIEN_A, &venta(0x91, &[otro(305)], Pago::Tarjeta)).await;
    prueba
        .sql("UPDATE ventas SET hora = recibida_en, hora_celular = recibida_en")
        .await;
    let de_hoy = pagina(base, A, None, None).await.unwrap();
    assert_eq!(de_hoy.suma, suma(1, 305, 0, 0));
    assert_eq!(de_hoy.ventas[0].medio, Medio::Tarjeta);
    assert_eq!(del_dia(base, A, &hoy).await, de_hoy);
    assert_eq!(del_dia(base, A, "2026-03-22").await, vacia("2026-03-22"));
}

// --- CA-6: las páginas ---

/// 120 ventas, 10 en el mismo instante y con el borde de la primera página en medio de ellas.
async fn ciento_veinte(prueba: &Prueba) {
    prueba.abrir().await;
    sembrar_muchas(prueba, "2026-03-22 08:00:00", 120).await;
    // De la 66 a la 75: ocupan del lugar 46 al 55.
    prueba
        .sql(
            "UPDATE ventas SET hora = e.hora, hora_celular = e.hora, reloj_celular = e.hora
               FROM (SELECT hora FROM ventas WHERE total = 70) AS e WHERE total BETWEEN 66 AND 75",
        )
        .await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_ciento_veinte_en_tres_paginas(_: PgPoolOptions, conexion: PgConnectOptions) {
    assert_eq!(VENTAS_POR_PAGINA, 50);
    let prueba = preparar(conexion);
    ciento_veinte(&prueba).await;
    // La víspera y el día siguiente también tienen: no se mezclan.
    sembrar_muchas(&prueba, "2026-03-21 08:00:00", 3).await;
    sembrar_muchas(&prueba, "2026-03-23 08:00:00", 3).await;
    let paginas = todas_las_paginas(&prueba, "2026-03-22", None).await;
    let cuantas: Vec<(usize, bool)> = paginas
        .iter()
        .map(|p| (p.ventas.len(), p.hay_mas))
        .collect();
    assert_eq!(cuantas, [(50, true), (50, true), (20, false)]);
    let ids = ids(&paginas);
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 120);
    // Por hora y luego por identificador, de mayor a menor.
    let orden: Vec<(i64, Uuid)> = paginas
        .iter()
        .flat_map(|p| &p.ventas)
        .map(|v| (v.hora, v.id))
        .collect();
    assert!(orden.windows(2).all(|par| par[0] > par[1]), "{orden:?}");
    let iguales = orden.iter().filter(|(hora, _)| *hora == orden[49].0);
    assert_eq!((iguales.count(), orden[45].0), (10, orden[54].0));
    // 1 + 2 + … + 120 céntimos, en las tres, y los días de al lado también.
    for una in &paginas {
        assert_eq!(una.suma, suma(120, 7260, 0, 0));
        assert_eq!(una.dia, "2026-03-22");
        assert_eq!(una.anterior.as_deref(), Some("2026-03-21"));
        assert_eq!(una.siguiente.as_deref(), Some("2026-03-23"));
    }

    // Después de cualquiera de las del mismo instante siguen las que tocan.
    for n in 44..56 {
        let sigue = pagina(&prueba.base, A, Some("2026-03-22"), Some(ids[n])).await;
        let sigue = sigue.unwrap();
        let hasta = (n + 51).min(120);
        assert_eq!(self::ids(&[sigue]), ids[n + 1..hasta], "{n}");
    }
}

/// Con la primera página ya pedida entran tres atrasadas: una más nueva, una del mismo instante que
/// la última recibida y una más vieja. Y se anula una de cada lado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_una_que_entra_en_medio_no_repite_ni_esconde(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    ciento_veinte(&prueba).await;
    let base = &prueba.base;
    let antes = todas_las_paginas(&prueba, "2026-03-22", None).await;
    let antes = ids(&antes);
    let ultima = antes[49];

    // Del instante de la última, una con el identificador más chico y otra con el más grande.
    let (chica, grande) = (0x1, u128::MAX);
    for (id, en_lima) in [
        (chica, "2026-03-22 09:10:00"),
        (grande, "2026-03-22 09:10:00"),
        (0x92, "2026-03-22 08:30:30"),
        (0x93, "2026-03-22 20:00:00"),
    ] {
        let atrasada = venta(id, &[otro(1000)], YAPE);
        vendida(base, QUIEN_A, &atrasada).await;
        prueba.fechar(id, en_lima).await;
    }
    prueba.sembrar_anulacion(QUIEN_A, antes[10].as_u128()).await;
    prueba.sembrar_anulacion(QUIEN_A, antes[90].as_u128()).await;

    let siguen = todas_las_paginas(&prueba, "2026-03-22", Some(ultima)).await;
    let vistas = ids(&siguen);
    assert_eq!(vistas.len(), 72);
    let sin_las_nuevas: Vec<Uuid> = vistas
        .iter()
        .copied()
        .filter(|id| ![chica, 0x92].contains(&id.as_u128()))
        .collect();
    assert_eq!(sin_las_nuevas, antes[50..]);
    // La suma es la de ese momento: 124 ventas menos la 110 y la 30, que se anularon.
    for una in &siguen {
        assert_eq!(una.suma, suma(122, 7260 + 4000 - 140, 2, 140));
    }
    // Quien empieza de nuevo las ve todas.
    let todas = ids(&todas_las_paginas(&prueba, "2026-03-22", None).await);
    assert_eq!(todas.len(), 124);
    assert_eq!(todas.iter().collect::<HashSet<_>>().len(), 124);
}

/// Con 50 justas no falta otra página; con 51, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_en_el_borde_de_una_pagina(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (dia, cuantas, esperadas) in [
        ("2026-03-20", 49, &[49][..]),
        ("2026-03-21", 50, &[50]),
        ("2026-03-22", 51, &[50, 1]),
        ("2026-03-23", 100, &[50, 50]),
    ] {
        sembrar_muchas(&prueba, &format!("{dia} 08:00:00"), cuantas).await;
        let paginas = todas_las_paginas(&prueba, dia, None).await;
        let van: Vec<usize> = paginas.iter().map(|p| p.ventas.len()).collect();
        assert_eq!(van, esperadas, "{dia}");
        // Después de la más antigua no hay nada, y la suma sigue siendo la del día.
        let ultima = ids(&paginas).pop();
        let nada = pagina(&prueba.base, A, Some(dia), ultima).await.unwrap();
        assert_eq!((nada.ventas.len(), nada.hay_mas), (0, false), "{dia}");
        assert_eq!(nada.suma, paginas[0].suma, "{dia}");
        assert_eq!(nada.suma.ventas, cuantas, "{dia}");
    }
}

/// «Vale una de otro día: igual solo salen las de `dia`».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_despues_de_una_de_otro_dia_o_ajena(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for (quien, id, en_lima) in [
        (QUIEN_A, 0x91, "2026-03-21 23:59:59"),
        (QUIEN_A, 0x92, "2026-03-22 00:00:00"),
        (QUIEN_A, 0x93, "2026-03-22 23:59:59"),
        (QUIEN_A, 0x94, "2026-03-23 00:00:00"),
        (QUIEN_B, 0x95, "2026-03-22 12:00:00"),
    ] {
        vendida(base, quien, &venta(id, &[otro(100)], YAPE)).await;
        prueba.fechar(id, en_lima).await;
    }
    // Da lo mismo si la última recibida se anuló después.
    prueba.sembrar_anulacion(QUIEN_A, 0x93).await;
    for (despues_de, quedan) in [
        (0x94, &[0x93, 0x92][..]),
        (0x93, &[0x92]),
        (0x92, &[]),
        (0x91, &[]),
    ] {
        let id = Uuid::from_u128(despues_de);
        let sigue = pagina(base, A, Some("2026-03-22"), Some(id)).await.unwrap();
        let quedan: Vec<Uuid> = quedan.iter().copied().map(Uuid::from_u128).collect();
        assert_eq!(sigue.suma, suma(1, 100, 1, 100), "{despues_de:x}");
        assert!(!sigue.hay_mas, "{despues_de:x}");
        assert_eq!(ids(&[sigue]), quedan, "{despues_de:x}");
    }
    // Una de B responde igual que una que no existe, con día y sin él.
    for ajena in [0x95, 0x99] {
        for de_dia in [Some("2026-03-22"), None] {
            let nada = pagina(base, A, de_dia, Some(Uuid::from_u128(ajena))).await;
            assert_eq!(nada, None, "{ajena:x} {de_dia:?}");
        }
    }
    let de_b = del_dia(base, B, "2026-03-22").await;
    assert_eq!((de_b.suma, ids(&[de_b]).len()), (suma(1, 100, 0, 0), 1));
}

// --- CA-7: los días ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_dia_cambia_a_las_5_en_utc(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for (id, en_utc) in [
        (0x91, "2026-03-23 04:59:59+00"),
        (0x92, "2026-03-23 05:00:00+00"),
    ] {
        vendida(base, QUIEN_A, &venta(id, &[otro(100)], YAPE)).await;
        prueba
            .sql(&format!(
                "UPDATE ventas SET hora = '{en_utc}', hora_celular = '{en_utc}' WHERE id = '{}'",
                Uuid::from_u128(id)
            ))
            .await;
    }
    // Las 12:00 de Lima del 22 son las 17:00 en UTC: faltan 12 horas para el otro día.
    let medianoche = MEDIODIA + DIA / 2;
    for (dia, id, hora) in [
        ("2026-03-22", 0x91, medianoche - 1000),
        ("2026-03-23", 0x92, medianoche),
    ] {
        let del_dia = del_dia(base, A, dia).await;
        assert_eq!(del_dia.suma, suma(1, 100, 0, 0), "{dia}");
        assert_eq!(del_dia.ventas[0].hora, hora, "{dia}");
        assert_eq!(ids(&[del_dia]), [Uuid::from_u128(id)], "{dia}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_los_dias_de_al_lado_saltan_los_que_no_tienen(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let hoy = prueba.hoy().await;
    let hoy = hoy.as_str();
    let manana = "SELECT ((now() AT TIME ZONE 'America/Lima')::date + 1)::text";
    let manana = prueba.texto(manana).await;
    let manana = manana.as_str();
    let al_lado = async |dia: &str| {
        let del_dia = del_dia(base, A, dia).await;
        assert_eq!((del_dia.dia.as_str(), del_dia.hoy.as_str()), (dia, hoy));
        (del_dia.anterior, del_dia.siguiente)
    };
    let son = |anterior: Option<&str>, siguiente: Option<&str>| {
        (anterior.map(str::to_owned), siguiente.map(str::to_owned))
    };
    // Sin ninguna venta, adelante solo está hoy.
    assert_eq!(al_lado("2026-03-22").await, son(None, Some(hoy)));
    assert_eq!(al_lado(hoy).await, son(None, None));
    assert_eq!(al_lado(manana).await, son(None, None));

    for (quien, id, en_lima) in [
        (QUIEN_A, 0x91, "2026-03-10 00:00:00"),
        (QUIEN_A, 0x92, "2026-03-15 09:00:00"),
        (QUIEN_A, 0x93, "2026-03-15 21:00:00"),
        (QUIEN_A, 0x94, "2026-03-16 23:59:59"),
        // Los de la bodega B no cuentan.
        (QUIEN_B, 0x95, "2026-03-05 12:00:00"),
        (QUIEN_B, 0x96, "2026-03-12 12:00:00"),
        (QUIEN_B, 0x97, "2026-03-20 12:00:00"),
    ] {
        vendida(base, quien, &venta(id, &[otro(100)], YAPE)).await;
        prueba.fechar(id, en_lima).await;
    }
    // La única del 16 está anulada: ese día sigue teniendo algo que ver.
    prueba.sembrar_anulacion(QUIEN_A, 0x94).await;
    let (el_10, el_15, el_16) = ("2026-03-10", "2026-03-15", "2026-03-16");
    for (dia, anterior, siguiente) in [
        ("1970-01-01", None, Some(el_10)),
        ("2026-03-09", None, Some(el_10)),
        (el_10, None, Some(el_15)),
        ("2026-03-12", Some(el_10), Some(el_15)),
        (el_15, Some(el_10), Some(el_16)),
        (el_16, Some(el_15), Some(hoy)),
        ("2026-03-17", Some(el_16), Some(hoy)),
        (hoy, Some(el_16), None),
        (manana, Some(el_16), None),
        ("9999-12-31", Some(el_16), None),
    ] {
        assert_eq!(al_lado(dia).await, son(anterior, siguiente), "{dia}");
    }

    // Con una venta de hoy cambia lo de mañana, y nada más.
    vendida(base, QUIEN_A, &venta(0x98, &[otro(100)], YAPE)).await;
    prueba
        .sql("UPDATE ventas SET hora = recibida_en, hora_celular = recibida_en WHERE id::text LIKE '%98'")
        .await;
    assert_eq!(al_lado(el_16).await, son(Some(el_15), Some(hoy)));
    assert_eq!(al_lado(hoy).await, son(Some(el_16), None));
    assert_eq!(al_lado(manana).await, son(Some(hoy), None));
    let sin_dia = pagina(base, A, None, None).await.unwrap();
    assert_eq!(sin_dia, del_dia(base, A, hoy).await);
}

// --- Una venta con sus líneas ---

/// Los cuatro modos, con el nombre y el precio que se guardaron, y lo que se pagó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_una_venta_se_ve_como_quedo_guardada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    let base = &prueba.base;
    let lineas = [
        peso(PAPA.id, 677, 350, 237),
        (PAN.id, 5, 30).vendida(),
        otro(305),
        monto(PAPA.id, 200, 350, 571),
        // A otro precio que el del catálogo: vale el que se cobró.
        (LECHE.id, 2, 440).vendida(),
    ];
    // El celular dijo S/ 1.00: vale el del servidor.
    let pedida = DeVenta {
        total: Some(100),
        ..venta(0x91, &lineas, efectivo(2000))
    };
    vendida(base, QUIEN_A, &pedida).await;
    prueba.fechar(0x91, "2026-03-22 12:00:00").await;
    let cambiada = Pedido {
        nombre: "Leche de otra marca",
        precio: 500,
        edicion: Some(1),
        ..LECHE
    };
    guardar(base, QUIEN_A, cambiada).await;
    let nombres = [
        "Papa amarilla",
        "Pan francés",
        "Otro monto",
        "Papa amarilla",
        "Leche Gloria 400 g",
    ];
    let esperada = Hecha {
        id: Uuid::from_u128(0x91),
        hora: MEDIODIA,
        lineas: nombres
            .iter()
            .zip(lineas)
            .map(|(nombre, vendida)| LineaHecha {
                nombre: (*nombre).to_owned(),
                vendida,
                // «Otro monto» no movió nada.
                al_anular: if vendida.de.is_some() {
                    AlAnular::Vuelve
                } else {
                    AlAnular::NoVuelve
                },
            })
            .collect(),
        pago: efectivo(2000),
        cuenta: Cuenta {
            monto_exacto: dinero(1772),
            redondeo: dinero(2),
            total: dinero(1770),
        },
        anulada: None,
    };
    assert_eq!(ver(base, A, 0x91).await, Some(esperada));

    // Con Yape y con tarjeta no hay redondeo ni con cuánto se pagó.
    for (id, pago) in [(0x92, YAPE), (0x93, Pago::Tarjeta)] {
        vendida(base, DESDE_OTRO, &venta(id, &lineas, pago)).await;
        let hecha = ver(base, A, id).await.unwrap();
        assert_eq!(hecha.pago, pago);
        let cuenta = Cuenta {
            monto_exacto: dinero(1772),
            redondeo: dinero(0),
            total: dinero(1772),
        };
        assert_eq!(hecha.cuenta, cuenta);
    }
    // Una ajena y una que no existe.
    assert_eq!(ver(base, B, 0x91).await, None);
    assert_eq!(ver(base, A, 0x99).await, None);
}

/// Mirar no escribe: ni la versión de la bodega se mueve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_mirar_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    cuatro_productos(&prueba).await;
    let base = &prueba.base;
    vendida(base, QUIEN_A, &co_01(0x91)).await;
    prueba.sembrar_anulacion(QUIEN_A, 0x91).await;
    let foto = prueba.foto().await;
    let mut lectura = base.leer(A).await.unwrap();
    let id = Uuid::from_u128(0x91);
    let de_marzo = Some(dia("2026-03-22"));
    lectura.ventas_del_dia(None, None).await.unwrap();
    lectura.ventas_del_dia(de_marzo, Some(id)).await.unwrap();
    // Las dos caben en la misma foto de la base.
    assert!(lectura.venta(id).await.unwrap().is_some());
    drop(lectura);
    assert_eq!(prueba.foto().await, foto);
}
