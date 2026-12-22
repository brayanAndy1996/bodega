//! Spec 005: el costo, crear con stock, y pasar de unidad a kilo, contra PostgreSQL (CA-3, CA-7,
//! CA-10 a CA-13, CA-15 y CA-17).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar, intentar, queda};
use comun::stock::{Llego, contado, costo_de_ahora, en_numeros, recibir, recibir_en};
use comun::{
    A, B, CELULAR_A, DESDE_OTRO, DISPOSITIVO, DUENO_A, DUENO_B, Prueba, QUIEN_A, QUIEN_B, a_la_vez,
    preparar,
};
use datos::{Guardado, Movido, Producto, Quien};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const CODIGO_DEL_PAN: &str = "2000100000014";
const CODIGO_DE_LA_LECHE: &str = "7751271021975";

/// 60 panes que costaron S/ 0.55 cada uno.
const SESENTA: Pedido = Pedido {
    stock: Some(60),
    costo: Some(55),
    precio: 80,
    ..PAN
};

/// El pan, que ahora se vende por kilo a S/ 3.50.
const AL_PESO: Pedido = Pedido {
    por_kilo: true,
    precio: 350,
    ..PAN
};

/// Con edición: lo que envía quien edita viendo la edición `edicion`.
fn viendo(edicion: i32, pedido: Pedido) -> Pedido {
    Pedido {
        edicion: Some(edicion),
        ..pedido
    }
}

async fn sembrada(conexion: PgConnectOptions) -> Prueba {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
}

// --- CA-10: crear con stock y costo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_crear_con_stock_y_costo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let pan = contado(queda(SESENTA, CODIGO_DEL_PAN, 1, 1), 60);
    let primera = guardar(base, QUIEN_A, SESENTA).await;
    assert_eq!(primera, Guardado::Creado(pan.clone()));
    assert_eq!(
        prueba.libro().await,
        ["a|22|correccion|al_crear|unidad|60|1|a1"]
    );
    // Ese movimiento lleva el identificador del producto.
    let id = "SELECT (id = producto_id)::text FROM movimientos_stock";
    assert_eq!(prueba.texto(id).await, "true");
    assert_eq!(prueba.costos().await, ["a|22|55|1|unidad|1|a1"]);
    assert_eq!(prueba.compras().await, Vec::<String>::new());
    // En la bitácora solo está que se creó, y sin el costo.
    assert_eq!(prueba.bitacora().await, ["a|a1|d|producto_creado|22|-|80"]);
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((55, 1)));

    let foto = prueba.foto().await;
    for (que, pedido) in [
        ("igual", SESENTA),
        // El costo no se compara si no viene: así repite un vendedor.
        (
            "sin costo",
            Pedido {
                costo: None,
                ..SESENTA
            },
        ),
    ] {
        let respuesta = guardar(base, DESDE_OTRO, pedido).await;
        assert_eq!(respuesta, Guardado::Igual(pan.clone()), "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    for (que, stock, costo) in [
        ("otro stock", Some(50), Some(55)),
        ("stock 0", Some(0), Some(55)),
        ("sin stock", None, Some(55)),
        ("sin stock ni costo", None, None),
        ("otro costo", Some(60), Some(56)),
    ] {
        let pedido = Pedido {
            stock,
            costo,
            ..SESENTA
        };
        let respuesta = guardar(base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, Guardado::Cambiado(pan.clone()), "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }

    // Lo que se compara es lo que se puso al crear, aunque después se haya vendido.
    prueba.vender(QUIEN_A, PAN, 10).await;
    let quedan_50 = Producto {
        stock: 50,
        version: 2,
        ..pan
    };
    let respuesta = guardar(base, QUIEN_A, SESENTA).await;
    assert_eq!(respuesta, Guardado::Igual(quedan_50.clone()));
    let cincuenta = Pedido {
        stock: Some(50),
        ..SESENTA
    };
    let respuesta = guardar(base, QUIEN_A, cincuenta).await;
    assert_eq!(respuesta, Guardado::Cambiado(quedan_50));
}

/// Si el costo ya cambió, al recibir o a mano, repetir la creación no es el mismo pedido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_repetir_la_creacion_con_un_costo_que_ya_cambio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, SESENTA).await;
    let diez = Llego {
        id: 0x71,
        producto: PAN.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: Some((Some(600), None)),
    };
    recibir(base, QUIEN_A, diez).await;
    let sin_costo = Pedido {
        costo: None,
        ..SESENTA
    };
    let a_mano = Pedido {
        costo: Some(65),
        costo_visto: Some((600, 10)),
        ..viendo(1, SESENTA)
    };
    let ahora = contado(queda(SESENTA, CODIGO_DEL_PAN, 2, 1), 70);
    for cambio in [None, Some(a_mano)] {
        if let Some(cambio) = cambio {
            let respuesta = guardar(base, QUIEN_A, cambio).await;
            assert_eq!(respuesta, Guardado::Editado(ahora.clone()));
        }
        let foto = prueba.foto().await;
        let respuesta = guardar(base, QUIEN_A, SESENTA).await;
        assert_eq!(respuesta, Guardado::Cambiado(ahora.clone()));
        let respuesta = guardar(base, QUIEN_A, sin_costo).await;
        assert_eq!(respuesta, Guardado::Igual(ahora.clone()));
        assert_eq!(prueba.foto().await, foto);
    }
}

/// Vacío y 0 son distintos: uno queda sin contar y el otro, agotado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_ca_25_crear_sin_stock_no_es_crear_con_0(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let con_0 = Pedido {
        stock: Some(0),
        ..LECHE
    };
    let leche = contado(queda(LECHE, CODIGO_DE_LA_LECHE, 1, 1), 0);
    let respuesta = guardar(base, QUIEN_A, con_0).await;
    assert_eq!(respuesta, Guardado::Creado(leche.clone()));
    let pan = creado(base, QUIEN_A, PAN).await;
    assert_eq!(pan, queda(PAN, CODIGO_DEL_PAN, 2, 1));
    assert_eq!(
        prueba.libro().await,
        ["a|11|correccion|al_crear|unidad|0|1|a1"]
    );
    assert_eq!(prueba.costos().await, Vec::<String>::new());
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, None);

    let foto = prueba.foto().await;
    let pan_con_0 = Pedido {
        stock: Some(0),
        ..PAN
    };
    for (pedido, esperado) in [
        (con_0, Guardado::Igual(leche.clone())),
        (LECHE, Guardado::Cambiado(leche)),
        (PAN, Guardado::Igual(pan.clone())),
        (pan_con_0, Guardado::Cambiado(pan)),
    ] {
        let respuesta = guardar(base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, esperado, "{pedido:?}");
        assert_eq!(prueba.foto().await, foto, "{pedido:?}");
    }
}

/// Lo que se contó después de crear no es lo que se puso al crear.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_un_conteo_posterior_no_cuenta_como_al_crear(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let pan = prueba.con_stock(QUIEN_A, PAN, 60).await;
    let con_60 = Pedido {
        stock: Some(60),
        ..PAN
    };
    let respuesta = guardar(base, QUIEN_A, con_60).await;
    assert_eq!(respuesta, Guardado::Cambiado(pan.clone()));
    let respuesta = guardar(base, QUIEN_A, PAN).await;
    assert_eq!(respuesta, Guardado::Igual(pan));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_por_kilo_van_gramos_y_el_costo_de_mil(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let papa = Pedido {
        stock: Some(9_999_999),
        costo: Some(225),
        ..AL_PESO
    };
    let respuesta = guardar(base, QUIEN_A, papa).await;
    let esperado = contado(queda(papa, CODIGO_DEL_PAN, 1, 1), 9_999_999);
    assert_eq!(respuesta, Guardado::Creado(esperado.clone()));
    assert_eq!(
        prueba.libro().await,
        ["a|22|correccion|al_crear|kilo|9999999|1|a1"]
    );
    assert_eq!(prueba.costos().await, ["a|22|225|1000|kilo|1|a1"]);
    let respuesta = guardar(base, QUIEN_A, papa).await;
    assert_eq!(respuesta, Guardado::Igual(esperado));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_veinte_a_la_vez_crean_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let respuestas = a_la_vez(&prueba, A, vec![SESENTA; 20], |base, pedido| async move {
        guardar(&base, QUIEN_A, pedido).await
    })
    .await;
    let pan = contado(queda(SESENTA, CODIGO_DEL_PAN, 1, 1), 60);
    let cuantas = |esperada: Guardado| respuestas.iter().filter(|r| **r == esperada).count();
    assert_eq!(
        (
            cuantas(Guardado::Creado(pan.clone())),
            cuantas(Guardado::Igual(pan))
        ),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.libro().await.len(), 1);
    assert_eq!(prueba.costos().await.len(), 1);
    assert_eq!(prueba.contadores(A).await, "1 1");
}

/// El producto, su movimiento, su costo y su fila en la bitácora: todo o nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_ca_17_si_falta_una_parte_no_queda_ninguna(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    let foto = prueba.foto().await;
    let con_costo = viendo(
        1,
        Pedido {
            costo: Some(380),
            ..LECHE
        },
    );
    for (tabla, pedidos) in [
        ("movimientos_stock", &[SESENTA][..]),
        ("costos", &[SESENTA, con_costo]),
        ("bitacora", &[SESENTA, con_costo]),
    ] {
        prueba
            .sql(&format!(
                "ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK (false) NOT VALID"
            ))
            .await;
        for pedido in pedidos {
            let respuesta = intentar(base, QUIEN_A, *pedido).await;
            assert!(respuesta.is_err(), "{tabla}: no avisó: {respuesta:?}");
            assert_eq!(prueba.foto().await, foto, "{tabla}");
        }
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    creado(base, QUIEN_A, SESENTA).await;
}

// --- CA-11: editar sin perder el costo exacto ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_el_costo_que_se_ve_no_reemplaza_al_exacto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 12).await;
    prueba
        .sembrar_costo(QUIEN_A, LECHE.id, (1000, 12), false, 2)
        .await;
    let costos = ["a|11|1000|12|unidad|2|a1"];

    // Solo cambia el nombre: con el costo que se ve, S/ 0.83, y sin él.
    let con = |edicion, nombre, costo| Pedido {
        nombre,
        costo,
        ..viendo(edicion, LECHE)
    };
    let grande = con(1, "Leche grande", Some(83));
    let respuesta = guardar(base, QUIEN_A, grande).await;
    let esperado = contado(queda(grande, CODIGO_DE_LA_LECHE, 3, 2), 12);
    assert_eq!(respuesta, Guardado::Editado(esperado));
    assert_eq!(prueba.costos().await, costos);
    let chica = con(2, "Leche chica", None);
    let respuesta = guardar(base, QUIEN_A, chica).await;
    let esperado = contado(queda(chica, CODIGO_DE_LA_LECHE, 4, 3), 12);
    assert_eq!(respuesta, Guardado::Editado(esperado.clone()));
    assert_eq!(prueba.costos().await, costos);
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((1000, 12)));
    let anotado = [
        "a|a1|d|nombre_cambiado|11|-|-",
        "a|a1|d|nombre_cambiado|11|-|-",
    ];
    assert_eq!(prueba.anotado().await, anotado);

    // Con todo igual y el costo que se ve, no hay nada que guardar.
    let foto = prueba.foto().await;
    for edicion in [1, 3] {
        let igual = con(edicion, "Leche chica", Some(83));
        let respuesta = guardar(base, QUIEN_A, igual).await;
        assert_eq!(respuesta, Guardado::Igual(esperado.clone()));
        assert_eq!(prueba.foto().await, foto);
    }
}

/// Un vendedor no se entera de que el dueño tocó el costo: ni se baja, ni choca con lo que edita.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cambiar_solo_el_costo_no_sube_la_edicion_ni_la_version(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let leche = prueba.con_stock(QUIEN_A, LECHE, 12).await;
    let con = |costo, costo_visto| Pedido {
        costo: Some(costo),
        costo_visto,
        ..viendo(1, LECHE)
    };
    // El primero que se escribe, y luego otro.
    let respuesta = guardar(base, QUIEN_A, con(83, None)).await;
    assert_eq!(respuesta, Guardado::Editado(leche.clone()));
    let otro = con(84, Some((83, 1)));
    let respuesta = guardar(base, DESDE_OTRO, otro).await;
    assert_eq!(respuesta, Guardado::Editado(leche.clone()));
    let costos = ["a|11|83|1|unidad|3|a1", "a|11|84|1|unidad|4|a1"];
    assert_eq!(prueba.costos().await, costos);
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((84, 1)));
    assert_eq!(bajar(base, A, 0).await, (vec![leche.clone()], false));
    assert_eq!(bajar(base, A, leche.version).await, (vec![], false));
    // Quién y cuándo, sin el monto.
    let anotado = [
        "a|a1|d|costo_cambiado|11|-|-",
        "a|a1|e|costo_cambiado|11|-|-",
    ];
    assert_eq!(prueba.anotado().await, anotado);

    let foto = prueba.foto().await;
    let respuesta = guardar(base, QUIEN_A, otro).await;
    assert_eq!(respuesta, Guardado::Igual(leche.clone()));
    // Con una edición que no es la de ahora, o como si fuera nuevo, no se cambia.
    for edicion in [Some(2), None] {
        let pedido = Pedido {
            edicion,
            ..con(90, Some((84, 1)))
        };
        let respuesta = guardar(base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, Guardado::Cambiado(leche.clone()), "{edicion:?}");
    }
    assert_eq!(prueba.foto().await, foto);

    // Con otro precio a la vez sí sube, y cada cambio deja su fila.
    let los_dos = Pedido {
        precio: 480,
        ..con(90, Some((84, 1)))
    };
    let respuesta = guardar(base, QUIEN_A, los_dos).await;
    let esperado = Producto {
        precio: 480,
        version: 5,
        edicion: 2,
        ..leche
    };
    assert_eq!(respuesta, Guardado::Editado(esperado));
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((90, 1)));
    assert_eq!(
        prueba.anotado().await,
        [
            anotado[0],
            "a|a1|d|costo_cambiado|11|-|-",
            "a|a1|d|precio_cambiado|11|450|480",
            anotado[1]
        ]
    );
}

/// «El que se muestra» es el de 1 unidad o 1 000 g, ya redondeado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_el_que_se_ve_es_el_redondeado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    for (id, por_kilo, costo, se_ve) in [
        (1, false, (1, 2), 1),
        (2, false, (1000, 3), 333),
        (3, true, (4500, 20_000), 225),
        (4, true, (1, 999_999), 0),
        (5, false, (30, 100), 0),
    ] {
        let pedido = Pedido {
            id,
            por_kilo,
            ..PAN
        };
        let Producto { version, .. } = creado(base, QUIEN_A, pedido).await;
        prueba
            .sembrar_costo(QUIEN_A, id, costo, por_kilo, version)
            .await;
        // Un costo de 0 no se puede escribir: ahí, cualquiera es otro.
        if se_ve > 0 {
            let igual = Pedido {
                costo: Some(se_ve),
                ..pedido
            };
            let respuesta = guardar(base, QUIEN_A, igual).await;
            assert!(matches!(respuesta, Guardado::Igual(_)), "{respuesta:?}");
        }
        assert_eq!(costo_de_ahora(base, A, id).await, Some(costo));
        let otro = Pedido {
            costo: Some(se_ve + 1),
            costo_visto: Some(costo),
            ..viendo(1, pedido)
        };
        let respuesta = guardar(base, QUIEN_A, otro).await;
        assert!(matches!(respuesta, Guardado::Editado(_)), "{respuesta:?}");
        let uno = if por_kilo { 1000 } else { 1 };
        assert_eq!(costo_de_ahora(base, A, id).await, Some((se_ve + 1, uno)));
    }
}

/// Al editar, `stock` no se mira: se corrige aparte.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_al_editar_el_stock_no_se_toca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, SESENTA).await;
    let editado = Pedido {
        precio: 90,
        stock: Some(5),
        ..viendo(1, SESENTA)
    };
    let esperado = contado(queda(editado, CODIGO_DEL_PAN, 2, 2), 60);
    let respuesta = guardar(base, QUIEN_A, editado).await;
    assert_eq!(respuesta, Guardado::Editado(esperado.clone()));
    let respuesta = guardar(base, QUIEN_A, editado).await;
    assert_eq!(respuesta, Guardado::Igual(esperado));
    assert_eq!(prueba.libro().await.len(), 1);
}

// --- CA-3 y CO-05: el último costo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_co_05_lo_pagado_al_recibir_es_el_costo_nuevo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let leches = Pedido {
        stock: Some(10),
        costo: Some(380),
        ..LECHE
    };
    creado(base, QUIEN_A, leches).await;
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((380, 1)));

    let diez = Llego {
        id: 0x71,
        producto: LECHE.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: Some((Some(4200), None)),
    };
    // Dentro de la misma escritura ya se ve el costo nuevo, con el producto.
    let mut escritura = base.escribir(A).await.unwrap();
    let movido = recibir_en(&mut escritura, QUIEN_A, diez).await.unwrap();
    let leche = |stock, version| contado(queda(LECHE, CODIGO_DE_LA_LECHE, version, 1), stock);
    assert_eq!(movido, Movido::Nuevo(leche(20, 2)));
    let id = Uuid::from_u128(LECHE.id);
    let (producto, compra) = escritura.producto_con_costo(id).await.unwrap().unwrap();
    assert_eq!(
        (producto, compra.map(en_numeros)),
        (leche(20, 2), Some((4200, 10)))
    );
    // Hasta confirmar, los demás ven el de antes.
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((380, 1)));
    escritura.confirmar().await.unwrap();
    assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((4200, 10)));

    // Sin lo pagado, del dueño o de un vendedor, queda como estaba.
    for (id, compra) in [(0x72, Some((None, None))), (0x73, None)] {
        let llego = Llego { id, compra, ..diez };
        recibir(base, QUIEN_A, llego).await;
        assert_eq!(costo_de_ahora(base, A, LECHE.id).await, Some((4200, 10)));
    }
    assert_eq!(
        prueba.costos().await,
        ["a|11|380|1|unidad|1|a1", "a|11|4200|10|unidad|2|a1"]
    );
    // Recibir no es cambiar el costo a mano.
    assert_eq!(
        prueba.anotado().await,
        [
            "a|a1|d|mercaderia_recibida|11|10|20",
            "a|a1|d|mercaderia_recibida|11|20|30",
            "a|a1|d|mercaderia_recibida|11|30|40"
        ]
    );
}

/// 50 panes por S/ 10.00: cada uno cuesta S/ 0.20.
const CINCUENTA: Llego = Llego {
    id: 0x71,
    producto: PAN.id,
    por_kilo: false,
    cantidad: 50,
    precio: None,
    compra: Some((Some(1000), None)),
};

/// El pan con otro costo, escrito viendo `costo_visto`.
fn a_mano(costo: i64, costo_visto: Option<(i64, i64)>) -> Pedido {
    Pedido {
        costo: Some(costo),
        costo_visto,
        ..viendo(1, PAN)
    }
}

/// Alguien anotó una compra mientras otro escribía el costo: sigue valiendo el de la compra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_costo_escrito_sin_ver_el_de_ahora_no_se_guarda(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let leche = creado(base, QUIEN_A, LECHE).await;
    let pan = creado(base, QUIEN_A, PAN).await;
    // Decía ver uno y no hay ninguno.
    let foto = prueba.foto().await;
    let respuesta = guardar(base, QUIEN_A, a_mano(25, Some((1000, 50)))).await;
    assert_eq!(respuesta, Guardado::Cambiado(pan));
    assert_eq!(prueba.foto().await, foto);

    let Movido::Nuevo(pan) = recibir(base, QUIEN_A, CINCUENTA).await else {
        panic!("no se recibió");
    };
    let foto = prueba.foto().await;
    // No veía ninguno, veía otro, o uno que se muestra igual y no es el mismo.
    for visto in [
        None,
        Some((30, 1)),
        Some((20, 1)),
        Some((1000, 51)),
        Some((1001, 50)),
    ] {
        let solo_costo = a_mano(25, visto);
        let con_nombre = Pedido {
            nombre: "Pan de yema",
            ..solo_costo
        };
        // Se responde antes de mirar si el código es de otro.
        let con_codigo = Pedido {
            codigo: Some(CODIGO_DE_LA_LECHE),
            ..solo_costo
        };
        for pedido in [solo_costo, con_nombre, con_codigo] {
            let respuesta = guardar(base, QUIEN_A, pedido).await;
            assert_eq!(respuesta, Guardado::Cambiado(pan.clone()), "{pedido:?}");
            assert_eq!(prueba.foto().await, foto, "{pedido:?}");
        }
    }
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((1000, 50)));

    // Viendo el de ahora, sí. Y con el código de la leche, el que choca es el código.
    let visto = Some((1000, 50));
    let con_codigo = Pedido {
        codigo: Some(CODIGO_DE_LA_LECHE),
        ..a_mano(25, visto)
    };
    let respuesta = guardar(base, QUIEN_A, con_codigo).await;
    assert_eq!(respuesta, Guardado::CodigoRepetido(leche));
    let respuesta = guardar(base, QUIEN_A, a_mano(25, visto)).await;
    assert_eq!(respuesta, Guardado::Editado(pan));
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((25, 1)));
}

/// Repetir es el mismo pedido mientras se siga viendo ese costo, aunque ya no sea el que se veía.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_repetir_un_costo_es_igual_hasta_que_entra_otra_compra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    recibir(base, QUIEN_A, CINCUENTA).await;
    let pedido = a_mano(25, Some((1000, 50)));
    guardar(base, QUIEN_A, pedido).await;
    let pan = |stock, version| contado(queda(PAN, CODIGO_DEL_PAN, version, 1), stock);
    let foto = prueba.foto().await;
    let respuesta = guardar(base, QUIEN_A, pedido).await;
    assert_eq!(respuesta, Guardado::Igual(pan(50, 2)));
    assert_eq!(prueba.foto().await, foto);

    // Una compra que cuesta lo mismo no molesta; una distinta, sí.
    for (id, pagado, version, esperado) in [
        (0x72, 250, 4, Guardado::Igual(pan(60, 4))),
        (0x73, 300, 5, Guardado::Cambiado(pan(70, 5))),
    ] {
        let diez = Llego {
            id,
            cantidad: 10,
            compra: Some((Some(pagado), None)),
            ..CINCUENTA
        };
        recibir(base, QUIEN_A, diez).await;
        assert_eq!(prueba.contadores(A).await, format!("{version} 1"));
        let foto = prueba.foto().await;
        let respuesta = guardar(base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, esperado);
        assert_eq!(prueba.foto().await, foto);
        assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((pagado, 10)));
    }
}

/// Lo que se veía solo importa si se escribe otro costo, al editar y sin cambiar de forma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cuando_no_importa_el_costo_que_se_veia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let viejo = Some((777, 7));
    // Al crear.
    let nuevo = Pedido {
        costo: Some(20),
        costo_visto: viejo,
        ..PAN
    };
    let pan = queda(PAN, CODIGO_DEL_PAN, 1, 1);
    let respuesta = guardar(base, QUIEN_A, nuevo).await;
    assert_eq!(respuesta, Guardado::Creado(pan.clone()));

    // Con el costo que se muestra, o sin costo: ni para repetir, ni para cambiar otra cosa.
    let foto = prueba.foto().await;
    for (costo, costo_visto) in [(Some(20), viejo), (Some(20), None), (None, viejo)] {
        let igual = Pedido {
            costo,
            costo_visto,
            ..viendo(1, PAN)
        };
        let respuesta = guardar(base, QUIEN_A, igual).await;
        assert_eq!(respuesta, Guardado::Igual(pan.clone()), "{igual:?}");
        assert_eq!(prueba.foto().await, foto, "{igual:?}");
    }
    for (edicion, precio, costo, costo_visto) in [
        (1, 31, Some(20), viejo),
        (2, 32, Some(20), None),
        (3, 33, None, viejo),
    ] {
        let otro_precio = Pedido {
            precio,
            costo,
            costo_visto,
            ..viendo(edicion, PAN)
        };
        let respuesta = guardar(base, QUIEN_A, otro_precio).await;
        let version = i64::from(edicion) + 1;
        let esperado = queda(otro_precio, CODIGO_DEL_PAN, version, edicion + 1);
        assert_eq!(respuesta, Guardado::Editado(esperado), "{otro_precio:?}");
    }
    assert_eq!(prueba.costos().await, ["a|22|20|1|unidad|1|a1"]);

    // Al cambiar de forma: lo que se veía era de la otra.
    let al_peso = Pedido {
        costo: Some(225),
        costo_visto: viejo,
        ..viendo(4, AL_PESO)
    };
    let respuesta = guardar(base, QUIEN_A, al_peso).await;
    let esperado = queda(al_peso, CODIGO_DEL_PAN, 5, 5);
    assert_eq!(respuesta, Guardado::Editado(esperado));
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((225, 1000)));
}

/// Una compra y un costo a mano a la vez: gane quien gane, vale el de la compra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_una_compra_mientras_se_escribe_el_costo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    let respuestas = a_la_vez(&prueba, A, vec![true, false], |base, llega| async move {
        if llega {
            Ok(recibir(&base, QUIEN_A, CINCUENTA).await)
        } else {
            Err(guardar(&base, DESDE_OTRO, a_mano(25, None)).await)
        }
    })
    .await;
    let sin_contar = queda(PAN, CODIGO_DEL_PAN, 1, 1);
    let recibido = |version| contado(queda(PAN, CODIGO_DEL_PAN, version, 1), 50);
    let esperadas = [
        [
            Ok(Movido::Nuevo(recibido(2))),
            Err(Guardado::Cambiado(recibido(2))),
        ],
        [
            Ok(Movido::Nuevo(recibido(3))),
            Err(Guardado::Editado(sin_contar)),
        ],
    ];
    assert!(
        esperadas.iter().any(|orden| orden[..] == respuestas[..]),
        "{respuestas:?}"
    );
    let ahora = costo_de_ahora(&prueba.base, A, PAN.id).await;
    assert_eq!(ahora, Some((1000, 50)));
}

/// Vale el de mayor versión, no el último que se escribió en la tabla ni el más caro.
/// Ver un producto con su costo son dos consultas: una llegada en medio no puede mezclar el
/// producto de antes con el costo de después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_una_lectura_ve_la_misma_foto_de_principio_a_fin(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, SESENTA).await;
    let id = Uuid::from_u128(SESENTA.id);

    let mut lectura = base.leer(A).await.unwrap();
    let antes = lectura.producto_con_costo(id).await.unwrap().unwrap();
    let llego = Llego {
        id: 0x72,
        producto: SESENTA.id,
        por_kilo: false,
        cantidad: 10,
        precio: Some(90),
        compra: Some((Some(700), None)),
    };
    assert!(matches!(
        recibir(base, QUIEN_A, llego).await,
        Movido::Nuevo(_)
    ));
    assert_eq!(
        lectura.producto_con_costo(id).await.unwrap().unwrap(),
        antes
    );
    drop(lectura);

    // La lectura siguiente ya ve todo lo nuevo.
    let mut lectura = base.leer(A).await.unwrap();
    let (producto, compra) = lectura.producto_con_costo(id).await.unwrap().unwrap();
    assert_eq!((producto.stock, producto.precio), (70, 90));
    assert_eq!(compra.map(en_numeros), Some((700, 10)));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_vale_el_costo_de_mayor_version(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    for (costo, version) in [((90, 1), 3), ((20, 1), 5), ((70, 1), 4)] {
        prueba
            .sembrar_costo(QUIEN_A, PAN.id, costo, false, version)
            .await;
    }
    assert_eq!(costo_de_ahora(&prueba.base, A, PAN.id).await, Some((20, 1)));
}

// --- CA-12: de unidad a kilo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_pasar_a_kilo_lo_deja_sin_contar_y_sin_costo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let veinticuatro = Pedido {
        stock: Some(24),
        costo: Some(20),
        ..PAN
    };
    creado(base, QUIEN_A, veinticuatro).await;
    let kilo = queda(AL_PESO, CODIGO_DEL_PAN, 2, 2);
    let respuesta = guardar(base, QUIEN_A, viendo(1, AL_PESO)).await;
    assert_eq!(respuesta, Guardado::Editado(kilo.clone()));
    assert_eq!(
        prueba.libro().await,
        [
            "a|22|correccion|al_crear|unidad|24|1|a1",
            "a|22|correccion|cambio_de_forma|unidad|-24|2|a1"
        ]
    );
    let anotado = [
        "a|a1|d|forma_de_venta_cambiada|22|0|1",
        "a|a1|d|precio_cambiado|22|30|350",
        "a|a1|d|stock_corregido|22|24|-",
    ];
    assert_eq!(prueba.anotado().await, anotado);
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, None);
    // El costo de antes no se borra.
    assert_eq!(prueba.costos().await, ["a|22|20|1|unidad|1|a1"]);

    let foto = prueba.foto().await;
    let respuesta = guardar(base, QUIEN_A, viendo(1, AL_PESO)).await;
    assert_eq!(respuesta, Guardado::Igual(kilo));
    assert_eq!(prueba.foto().await, foto);

    // Llegan kilos con su costo, y vuelve a unidad: reaparece el de antes, y el stock no.
    let kilos = Llego {
        id: 0x71,
        producto: PAN.id,
        por_kilo: true,
        cantidad: 20_000,
        precio: None,
        compra: Some((Some(4500), None)),
    };
    recibir(base, QUIEN_A, kilos).await;
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((4500, 20_000)));
    let respuesta = guardar(base, QUIEN_A, viendo(2, PAN)).await;
    let unidad = queda(PAN, CODIGO_DEL_PAN, 4, 3);
    assert_eq!(respuesta, Guardado::Editado(unidad));
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((20, 1)));
    assert_eq!(
        prueba.libro().await[2..],
        [
            "a|22|llegada|-|kilo|20000|3|a1",
            "a|22|correccion|cambio_de_forma|kilo|-20000|4|a1"
        ]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_un_costo_en_el_mismo_pedido_es_por_la_forma_nueva(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let con_costo = Pedido {
        stock: Some(24),
        costo: Some(225),
        ..PAN
    };
    creado(base, QUIEN_A, con_costo).await;
    // El mismo número que se veía por unidad: ahora es lo que cuesta el kilo.
    let al_peso = Pedido {
        costo: Some(225),
        ..viendo(1, AL_PESO)
    };
    let respuesta = guardar(base, QUIEN_A, al_peso).await;
    let kilo = queda(AL_PESO, CODIGO_DEL_PAN, 2, 2);
    assert_eq!(respuesta, Guardado::Editado(kilo.clone()));
    assert_eq!(
        prueba.costos().await,
        ["a|22|225|1|unidad|1|a1", "a|22|225|1000|kilo|2|a1"]
    );
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((225, 1000)));
    assert_eq!(
        prueba.anotado().await,
        [
            "a|a1|d|costo_cambiado|22|-|-",
            "a|a1|d|forma_de_venta_cambiada|22|0|1",
            "a|a1|d|precio_cambiado|22|30|350",
            "a|a1|d|stock_corregido|22|24|-"
        ]
    );
    let respuesta = guardar(base, QUIEN_A, al_peso).await;
    assert_eq!(respuesta, Guardado::Igual(kilo));
}

/// Al volver a una forma ya usada, el costo se compara con el último de esa forma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_al_volver_el_mismo_costo_no_agrega_otro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    recibir(base, QUIEN_A, CINCUENTA).await;
    for (edicion, forma, costo, valen) in [
        (1, AL_PESO, 225, (225, 1000)),
        // S/ 0.20 es el que se veía por unidad: sigue el exacto.
        (2, PAN, 20, (1000, 50)),
        (3, AL_PESO, 226, (226, 1000)),
    ] {
        let pedido = Pedido {
            costo: Some(costo),
            ..viendo(edicion, forma)
        };
        let respuesta = guardar(base, QUIEN_A, pedido).await;
        assert!(matches!(respuesta, Guardado::Editado(_)), "{respuesta:?}");
        assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some(valen));
    }
    assert_eq!(
        prueba.costos().await,
        [
            "a|22|1000|50|unidad|2|a1",
            "a|22|225|1000|kilo|3|a1",
            "a|22|226|1000|kilo|5|a1"
        ]
    );
    let mut anotado = prueba.anotado().await;
    anotado.retain(|fila| fila.contains("|costo_cambiado|"));
    assert_eq!(anotado.len(), 2);
}

/// Solo hay movimiento si estaba contado o si el stock no era 0, y solo se anota si estaba contado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_movimiento_segun_como_estaba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    // `(contado, vendidos, movimiento, antes en la bitácora)`.
    for (id, contado, vendidos, cambio, antes) in [
        (0x31, None, 0, None, None),
        (0x32, None, 2, Some(2), None),
        (0x33, Some(0), 0, Some(0), Some(0)),
        (0x34, Some(5), 0, Some(-5), Some(5)),
        (0x35, Some(5), 5, Some(0), Some(0)),
        (0x36, Some(5), 7, Some(2), Some(-2)),
    ] {
        let pedido = Pedido { id, ..PAN };
        let Producto { codigo, .. } = match contado {
            Some(stock) => prueba.con_stock(QUIEN_A, pedido, stock).await,
            None => creado(base, QUIEN_A, pedido).await,
        };
        if vendidos > 0 {
            prueba.vender(QUIEN_A, pedido, vendidos).await;
        }
        let filas = prueba.libro().await.len();
        let al_peso = viendo(1, Pedido { id, ..AL_PESO });
        let Guardado::Editado(ahora) = guardar(base, QUIEN_A, al_peso).await else {
            panic!("no se editó {id:x}");
        };
        assert_eq!(ahora, queda(al_peso, &codigo, ahora.version, 2), "{id:x}");
        let nuevas = prueba.libro().await[filas..].to_vec();
        let esperadas: Vec<String> = cambio
            .map(|cambio| {
                let version = ahora.version;
                format!("a|{id:x}|correccion|cambio_de_forma|unidad|{cambio}|{version}|a1")
            })
            .into_iter()
            .collect();
        assert_eq!(nuevas, esperadas, "{id:x}");
        let mut anotadas = prueba.anotado().await;
        anotadas.retain(|f| f.contains("|stock_corregido|") && f.contains(&format!("|{id:x}|")));
        let esperadas: Vec<String> = antes
            .map(|antes| format!("a|a1|d|stock_corregido|{id:x}|{antes}|-"))
            .into_iter()
            .collect();
        assert_eq!(anotadas, esperadas, "{id:x}");
    }
}

// --- CA-13 y CA-15: quién ve qué ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_cada_bodega_ve_solo_sus_costos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    creado(base, QUIEN_A, PAN).await;
    creado(base, QUIEN_B, PAN).await;
    creado(base, QUIEN_B, LECHE).await;
    // El de B tiene una versión más alta, y el mismo identificador de producto.
    prueba
        .sembrar_costo(QUIEN_A, PAN.id, (20, 1), false, 1)
        .await;
    prueba
        .sembrar_costo(QUIEN_B, PAN.id, (900, 7), false, 9)
        .await;
    assert_eq!(costo_de_ahora(base, A, PAN.id).await, Some((20, 1)));
    assert_eq!(costo_de_ahora(base, B, PAN.id).await, Some((900, 7)));
    assert_eq!(costo_de_ahora(base, B, LECHE.id).await, None);

    let mut lectura = base.leer(A).await.unwrap();
    let pan = lectura.producto_con_costo(Uuid::from_u128(PAN.id)).await;
    let (producto, _) = pan.unwrap().unwrap();
    assert_eq!(producto, queda(PAN, CODIGO_DEL_PAN, 1, 1));
    for ajeno in [LECHE.id, 0x99] {
        let visto = lectura.producto_con_costo(Uuid::from_u128(ajeno)).await;
        assert_eq!(visto.unwrap(), None, "{ajeno:x}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_solo_el_dueno_activo_de_esa_bodega_es_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sembrada(conexion).await;
    let vendedor = Uuid::from_u128(0xA2);
    prueba
        .sembrar_persona(A, vendedor, "900480319", "vendedor")
        .await;
    let quien = |bodega, usuario| Quien {
        bodega,
        usuario,
        dispositivo: DISPOSITIVO,
    };
    for (caso, quien, esperado) in [
        ("el dueño de A", QUIEN_A, true),
        ("desde otro celular", DESDE_OTRO, true),
        ("el dueño de B", QUIEN_B, true),
        ("un vendedor", quien(A, vendedor), false),
        ("el dueño de B, en A", quien(A, DUENO_B), false),
        ("el dueño de A, en B", quien(B, DUENO_A), false),
        ("nadie", quien(A, Uuid::from_u128(0xFF)), false),
        ("otra bodega", quien(Uuid::from_u128(0xC), DUENO_A), false),
    ] {
        let respuesta = prueba.base.es_dueno(quien).await.unwrap();
        assert_eq!(respuesta, esperado, "{caso}");
    }
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{CELULAR_A}'"
        ))
        .await;
    assert!(!prueba.base.es_dueno(QUIEN_A).await.unwrap(), "retirado");
    assert!(prueba.base.es_dueno(QUIEN_B).await.unwrap());
}

// --- CA-17: la bitácora no lleva costos ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_17_ningun_costo_llega_a_la_bitacora(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sembrada(conexion).await;
    let base = &prueba.base;
    let con_costo = Pedido {
        stock: Some(5),
        costo: Some(77_001),
        ..PAN
    };
    creado(base, QUIEN_A, con_costo).await;
    let llego = Llego {
        id: 0x71,
        producto: PAN.id,
        por_kilo: false,
        cantidad: 3,
        precio: Some(35),
        compra: Some((Some(77_002), Some("Molino inventado"))),
    };
    recibir(base, QUIEN_A, llego).await;
    let a_mano = Pedido {
        costo: Some(77_003),
        costo_visto: Some((77_002, 3)),
        precio: 35,
        ..viendo(2, PAN)
    };
    guardar(base, QUIEN_A, a_mano).await;
    let al_peso = Pedido {
        costo: Some(77_004),
        ..viendo(2, AL_PESO)
    };
    guardar(base, QUIEN_A, al_peso).await;
    assert_eq!(prueba.costos().await.len(), 4);

    assert_eq!(
        prueba.anotado().await,
        [
            "a|a1|d|costo_cambiado|22|-|-",
            "a|a1|d|costo_cambiado|22|-|-",
            "a|a1|d|forma_de_venta_cambiada|22|0|1",
            "a|a1|d|mercaderia_recibida|22|5|8",
            "a|a1|d|precio_cambiado|22|30|35",
            "a|a1|d|precio_cambiado|22|35|350",
            "a|a1|d|stock_corregido|22|8|-"
        ]
    );
    let todo = prueba.textos("SELECT b::text FROM bitacora b").await;
    let todo = todo.join("\n");
    assert!(!todo.contains("7700") && !todo.contains("Molino"), "{todo}");
}
