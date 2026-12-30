//! Spec 005: recibir mercadería, corregir el stock y su libro, contra PostgreSQL (CA-4 a CA-9,
//! CA-13, CA-14, CA-17 y CA-25).
//!
//! Los productos se cuentan y se venden con filas puestas a mano por `mb_tienda`: así cada
//! prueba depende solo de lo que prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar, queda};
use comun::stock::{
    Cuenta, Llego, contado, corregir, corregir_en, intentar_corregir, intentar_recibir, recibir,
    recibir_en,
};
use comun::{A, B, DESDE_OTRO, DUENO_B, Prueba, QUIEN_A, QUIEN_B, a_la_vez, preparar, sin_permiso};
use datos::{Guardado, Motivo, Movido, Producto, Quien};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const CODIGO_DEL_PAN: &str = "2000100000014";

/// 50 panes por S/ 10.00.
const CINCUENTA: Llego = Llego {
    id: 0x71,
    producto: PAN.id,
    por_kilo: false,
    cantidad: 50,
    precio: None,
    compra: Some((Some(1000), Some("Distribuidora inventada"))),
};

/// Lo mismo, anotado por un vendedor: no dice lo pagado.
const DE_VENDEDOR: Llego = Llego {
    compra: None,
    ..CINCUENTA
};

/// Había 46 panes y se cuentan 40.
const CUARENTA: Cuenta = Cuenta {
    id: 0x81,
    producto: PAN.id,
    por_kilo: false,
    habia: 46,
    hay: 40,
    motivo: Motivo::Conteo,
};

/// El pan ya contado, sin haber cambiado de precio.
fn panes(stock: i64, version: i64) -> Producto {
    contado(queda(PAN, CODIGO_DEL_PAN, version, 1), stock)
}

/// Las dos bodegas, y en A el pan con 46: la bodega queda en la versión 2.
async fn con_46_panes(conexion: PgConnectOptions) -> Prueba {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    assert_eq!(prueba.con_stock(QUIEN_A, PAN, 46).await, panes(46, 2));
    prueba
}

/// Las dos bodegas, y en A el pan sin contar: la bodega queda en la versión 1.
async fn sin_contar(conexion: PgConnectOptions) -> Prueba {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    prueba
}

// --- CA-4: llega mercadería ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_recibir_suma_y_deja_una_fila_en_cada_libro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let primera = recibir(base, QUIEN_A, CINCUENTA).await;
    assert_eq!(primera, Movido::Nuevo(panes(96, 3)));
    assert_eq!(
        prueba.libro().await,
        [
            "a|22|correccion|primer_conteo|unidad|46|2|a1",
            "a|22|llegada|-|unidad|50|3|a1"
        ]
    );
    assert_eq!(
        prueba.compras().await,
        ["a|71|Distribuidora inventada|1000"]
    );
    assert_eq!(prueba.costos().await, ["a|22|1000|50|unidad|3|a1"]);
    assert_eq!(
        prueba.anotado().await,
        ["a|a1|d|mercaderia_recibida|22|46|96"]
    );
    assert_eq!(prueba.contadores(A).await, "3 1");
    // Quien baja desde antes lo recibe.
    assert_eq!(bajar(base, A, 2).await, (vec![panes(96, 3)], false));

    // Otra vez, y desde otro celular: no suma.
    let foto = prueba.foto().await;
    for quien in [QUIEN_A, DESDE_OTRO] {
        let otra_vez = recibir(base, quien, CINCUENTA).await;
        assert_eq!(otra_vez, Movido::Repetido(panes(96, 3)));
        assert_eq!(prueba.foto().await, foto);
    }

    // Después de otra llegada, repetir la primera da lo que hay ahora.
    let cinco = Llego {
        id: 0x72,
        cantidad: 5,
        compra: Some((None, None)),
        ..CINCUENTA
    };
    let segunda = recibir(base, QUIEN_A, cinco).await;
    assert_eq!(segunda, Movido::Nuevo(panes(101, 4)));
    let foto = prueba.foto().await;
    let otra_vez = recibir(base, QUIEN_A, CINCUENTA).await;
    assert_eq!(otra_vez, Movido::Repetido(panes(101, 4)));
    assert_eq!(prueba.foto().await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_veinte_a_la_vez_suman_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let pedidos = vec![CINCUENTA; 20];
    let respuestas = a_la_vez(&prueba, A, pedidos, |base, llego| async move {
        recibir(&base, QUIEN_A, llego).await
    })
    .await;
    let cuantas = |esperada: Movido| respuestas.iter().filter(|r| **r == esperada).count();
    assert_eq!(
        (
            cuantas(Movido::Nuevo(panes(96, 3))),
            cuantas(Movido::Repetido(panes(96, 3)))
        ),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.libro().await.len(), 2);
    assert_eq!(prueba.compras().await.len(), 1);
    assert_eq!(prueba.costos().await.len(), 1);
    assert_eq!(prueba.anotado().await.len(), 1);
    assert_eq!(prueba.contadores(A).await, "3 1");
}

/// S8: quien no puede decir lo pagado anota cuánto llegó, y si quiere el precio. El dueño que usa
/// esa misma ruta cuenta como cualquiera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_solo_lo_que_anota_el_dueno_deja_una_compra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let vendedor = Uuid::from_u128(0xA2);
    prueba
        .sembrar_persona(A, vendedor, "900480319", "vendedor")
        .await;
    let vende = Quien {
        usuario: vendedor,
        ..DESDE_OTRO
    };
    let de_vendedor = recibir(base, vende, DE_VENDEDOR).await;
    assert_eq!(de_vendedor, Movido::Nuevo(panes(96, 3)));
    let como_cualquiera = Llego {
        id: 0x75,
        cantidad: 4,
        ..DE_VENDEDOR
    };
    let del_dueno = recibir(base, QUIEN_A, como_cualquiera).await;
    assert_eq!(del_dueno, Movido::Nuevo(panes(100, 4)));
    assert_eq!(prueba.compras().await, Vec::<String>::new());
    assert_eq!(prueba.costos().await, Vec::<String>::new());

    // Del dueño, como dueño, hay compra aunque no diga nada, y costo solo si dijo lo pagado.
    let compras = [
        (0x72, Some((None, None)), "a|72|-|-"),
        (0x73, Some((Some(250), None)), "a|73|-|250"),
        (
            0x74,
            Some((None, Some("Molino inventado"))),
            "a|74|Molino inventado|-",
        ),
    ];
    let mut esperadas = Vec::new();
    for (id, compra, fila) in compras {
        let llego = Llego {
            id,
            compra,
            cantidad: 1,
            ..CINCUENTA
        };
        let movido = recibir(base, QUIEN_A, llego).await;
        assert!(matches!(movido, Movido::Nuevo(_)), "{movido:?}");
        esperadas.push(fila);
        assert_eq!(prueba.compras().await, esperadas);
    }
    assert_eq!(prueba.costos().await, ["a|22|250|1|unidad|6|a1"]);
    assert_eq!(
        prueba.libro().await[1..],
        [
            "a|22|llegada|-|unidad|50|3|a2",
            "a|22|llegada|-|unidad|4|4|a1",
            "a|22|llegada|-|unidad|1|5|a1",
            "a|22|llegada|-|unidad|1|6|a1",
            "a|22|llegada|-|unidad|1|7|a1"
        ]
    );
    assert_eq!(
        prueba.anotado().await,
        [
            "a|a1|d|mercaderia_recibida|22|100|101",
            "a|a1|d|mercaderia_recibida|22|101|102",
            "a|a1|d|mercaderia_recibida|22|102|103",
            "a|a1|d|mercaderia_recibida|22|96|100",
            "a|a2|e|mercaderia_recibida|22|46|96"
        ]
    );
}

// --- CA-5: el mismo identificador con otros datos ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_un_dato_distinto_no_se_guarda(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let leche = creado(base, QUIEN_A, LECHE).await;
    let original = Llego {
        precio: Some(35),
        ..CINCUENTA
    };
    let ahora = Producto {
        precio: 35,
        edicion: 2,
        ..panes(96, 4)
    };
    let primera = recibir(base, QUIEN_A, original).await;
    assert_eq!(primera, Movido::Nuevo(ahora.clone()));

    let foto = prueba.foto().await;
    let con_compra = |pagado, proveedor| Llego {
        compra: Some((pagado, proveedor)),
        ..original
    };
    let distribuidora = Some("Distribuidora inventada");
    for (que, llego) in [
        (
            "cantidad",
            Llego {
                cantidad: 51,
                ..original
            },
        ),
        (
            "forma",
            Llego {
                por_kilo: true,
                ..original
            },
        ),
        ("pago", con_compra(Some(1001), distribuidora)),
        (
            "proveedor",
            con_compra(Some(1000), Some("Molino inventado")),
        ),
        (
            "precio",
            Llego {
                precio: Some(36),
                ..original
            },
        ),
    ] {
        let respuesta = recibir(base, QUIEN_A, llego).await;
        assert_eq!(respuesta, Movido::YaGuardado(ahora.clone()), "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    // Lo que el pedido no dice de la compra no se compara (spec 023, «Anular»): así quien la anotó no nota que
    // el dueño la completó.
    for (que, compra) in [
        ("sin pago", Some((None, distribuidora))),
        ("sin proveedor", Some((Some(1000), None))),
        ("sin ninguno", Some((None, None))),
        ("la anota un vendedor", None),
    ] {
        let llego = Llego { compra, ..original };
        let respuesta = recibir(base, QUIEN_A, llego).await;
        assert_eq!(respuesta, Movido::Repetido(ahora.clone()), "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    // Con otro producto, va el que se pidió; si la bodega no lo tiene, no existe.
    for (producto, esperado) in [
        (LECHE.id, Movido::YaGuardado(leche)),
        (0x99, Movido::NoExiste),
    ] {
        let respuesta = recibir(
            base,
            QUIEN_A,
            Llego {
                producto,
                ..original
            },
        )
        .await;
        assert_eq!(respuesta, esperado, "{producto:x}");
        assert_eq!(prueba.foto().await, foto, "{producto:x}");
    }
    // Sin precio no se compara; con él, tiene que ser el de ahora, no el que se envió antes.
    let sin_precio = recibir(base, QUIEN_A, CINCUENTA).await;
    assert_eq!(sin_precio, Movido::Repetido(ahora));
    let mas_caro = Pedido {
        precio: 40,
        edicion: Some(2),
        ..PAN
    };
    let editado = guardar(base, QUIEN_A, mas_caro).await;
    let ahora = contado(queda(mas_caro, CODIGO_DEL_PAN, 5, 3), 96);
    assert_eq!(editado, Guardado::Editado(ahora.clone()));
    let respuesta = recibir(base, QUIEN_A, original).await;
    assert_eq!(respuesta, Movido::YaGuardado(ahora.clone()));
    let respuesta = recibir(base, QUIEN_A, CINCUENTA).await;
    assert_eq!(respuesta, Movido::Repetido(ahora));
}

/// Lo que quedó vacío no se escribe repitiendo la llegada: decirlo después es otro pedido, y para eso está
/// «Completar» (spec 023). Repetirla sin decir nada es la misma, la anotara quien la anotara.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_lo_vacio_no_es_igual_a_lo_escrito(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let vacia = Some((None, None));
    let (con_pago, con_proveedor) = (
        Some((Some(1000), None)),
        Some((None, Some("Molino inventado"))),
    );
    for (id, primero) in [(0x71, None), (0x72, vacia)] {
        let llego = |compra| Llego {
            id,
            compra,
            ..CINCUENTA
        };
        let Movido::Nuevo(ahora) = recibir(base, QUIEN_A, llego(primero)).await else {
            panic!("no se guardó {primero:?}");
        };
        let foto = prueba.foto().await;
        for compra in [con_pago, con_proveedor] {
            let respuesta = recibir(base, QUIEN_A, llego(compra)).await;
            assert_eq!(
                respuesta,
                Movido::YaGuardado(ahora.clone()),
                "{primero:?} {compra:?}"
            );
            assert_eq!(prueba.foto().await, foto);
        }
        for compra in [None, vacia] {
            let respuesta = recibir(base, QUIEN_A, llego(compra)).await;
            assert_eq!(
                respuesta,
                Movido::Repetido(ahora.clone()),
                "{primero:?} {compra:?}"
            );
            assert_eq!(prueba.foto().await, foto);
        }
    }
}

// --- CA-6: dos celulares, y un stock en negativo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_dos_celulares_reciben_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let diez = Llego {
        cantidad: 10,
        ..DE_VENDEDOR
    };
    let cinco = Llego {
        id: 0x72,
        cantidad: 5,
        ..DE_VENDEDOR
    };
    let pedidos = vec![(QUIEN_A, diez), (DESDE_OTRO, cinco)];
    let respuestas = a_la_vez(&prueba, A, pedidos, |base, (quien, llego)| async move {
        recibir(&base, quien, llego).await
    })
    .await;
    let esperadas = [
        [Movido::Nuevo(panes(56, 3)), Movido::Nuevo(panes(61, 4))],
        [Movido::Nuevo(panes(61, 4)), Movido::Nuevo(panes(51, 3))],
    ];
    assert!(
        esperadas.iter().any(|orden| orden[..] == respuestas[..]),
        "{respuestas:?}"
    );
    assert_eq!(bajar(&prueba.base, A, 0).await.0, [panes(61, 4)]);
    assert_eq!(prueba.libro().await.len(), 3);
}

/// CO-08: se vendieron 2 sin tenerlos anotados y luego llegan 10. Contado queda 8. Si nadie los
/// había contado parte de 0 y queda 10 (spec 006, CA-31).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_co_08_con_menos_2_llegan_10_y_quedan_8(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sin_contar(conexion).await;
    let base = &prueba.base;
    let diez = Llego {
        cantidad: 10,
        ..CINCUENTA
    };
    prueba.con_stock(QUIEN_B, PAN, 0).await;
    prueba.vender(QUIEN_B, PAN, 2).await;
    let en_b = |stock, version| Producto {
        codigo: "2000110000011".to_owned(),
        ..panes(stock, version)
    };
    assert_eq!(bajar(base, B, 0).await.0, [en_b(-2, 3)]);
    let respuesta = recibir(base, QUIEN_B, diez).await;
    assert_eq!(respuesta, Movido::Nuevo(en_b(8, 4)));
    let contado = "b|b1|d|mercaderia_recibida|22|-2|8";
    assert_eq!(prueba.anotado().await, [contado]);

    prueba.vender(QUIEN_A, PAN, 2).await;
    let antes = Producto {
        stock: -2,
        ..queda(PAN, CODIGO_DEL_PAN, 2, 1)
    };
    assert_eq!(bajar(base, A, 0).await.0, [antes]);
    let respuesta = recibir(base, QUIEN_A, diez).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(10, 3)));
    // Estaba sin contar: en la bitácora, lo de antes va vacío.
    assert_eq!(
        prueba.anotado().await,
        ["a|a1|d|mercaderia_recibida|22|-|10", contado]
    );
}

// --- CA-7: el precio nuevo ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_precio_nuevo_cambia_el_producto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    // Cada uno costó S/ 0.35 y se venderá a S/ 0.25: pierde, y se acepta.
    let llego = Llego {
        precio: Some(25),
        compra: Some((Some(1750), None)),
        ..CINCUENTA
    };
    let barato = Producto {
        precio: 25,
        edicion: 2,
        ..panes(96, 3)
    };
    let respuesta = recibir(base, QUIEN_A, llego).await;
    assert_eq!(respuesta, Movido::Nuevo(barato.clone()));
    assert_eq!(bajar(base, A, 0).await.0, std::slice::from_ref(&barato));
    let anotado = [
        "a|a1|d|mercaderia_recibida|22|46|96",
        "a|a1|d|precio_cambiado|22|30|25",
    ];
    assert_eq!(prueba.anotado().await, anotado);

    // Con el precio de ahora, no es un cambio: ni edición ni fila.
    let igual = Llego {
        id: 0x72,
        cantidad: 4,
        precio: Some(25),
        compra: None,
        ..CINCUENTA
    };
    let respuesta = recibir(base, QUIEN_A, igual).await;
    let cien = Producto {
        stock: 100,
        version: 4,
        ..barato
    };
    assert_eq!(respuesta, Movido::Nuevo(cien.clone()));
    assert_eq!(
        prueba.anotado().await,
        [
            anotado[0],
            "a|a1|d|mercaderia_recibida|22|96|100",
            anotado[1]
        ]
    );

    // Quien editaba con la edición de antes se entera; el stock por sí solo no lo molesta.
    let otro_nombre = |edicion| Pedido {
        nombre: "Pan de yema",
        precio: 25,
        edicion: Some(edicion),
        ..PAN
    };
    let respuesta = guardar(base, QUIEN_A, otro_nombre(1)).await;
    assert_eq!(respuesta, Guardado::Cambiado(cien));
    let respuesta = guardar(base, QUIEN_A, otro_nombre(2)).await;
    let esperado = contado(queda(otro_nombre(2), CODIGO_DEL_PAN, 5, 3), 100);
    assert_eq!(respuesta, Guardado::Editado(esperado));
}

/// Dos llegadas con precio: vale el último que llega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_de_dos_precios_vale_el_ultimo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    for (id, precio, edicion, version) in [(0x71, 40, 2, 3), (0x72, 35, 3, 4)] {
        let llego = Llego {
            id,
            precio: Some(precio),
            cantidad: 1,
            ..DE_VENDEDOR
        };
        let respuesta = recibir(&prueba.base, QUIEN_A, llego).await;
        let esperado = Producto {
            precio,
            edicion,
            ..panes(44 + version, version)
        };
        assert_eq!(respuesta, Movido::Nuevo(esperado));
    }
}

// --- CA-8: corregir ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_corregir_deja_lo_contado_y_su_motivo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let primera = corregir(base, QUIEN_A, CUARENTA).await;
    assert_eq!(primera, Movido::Nuevo(panes(40, 3)));
    assert_eq!(
        prueba.libro().await[1..],
        ["a|22|correccion|conteo|unidad|-6|3|a1"]
    );
    assert_eq!(prueba.anotado().await, ["a|a1|d|stock_corregido|22|46|40"]);
    assert_eq!(prueba.costos().await, Vec::<String>::new());
    assert_eq!(prueba.compras().await, Vec::<String>::new());
    assert_eq!(bajar(base, A, 2).await, (vec![panes(40, 3)], false));

    let foto = prueba.foto().await;
    let otra_vez = corregir(base, DESDE_OTRO, CUARENTA).await;
    assert_eq!(otra_vez, Movido::Repetido(panes(40, 3)));
    assert_eq!(prueba.foto().await, foto);

    // Aunque el stock ya sea otro.
    prueba.vender(QUIEN_A, PAN, 3).await;
    let foto = prueba.foto().await;
    let otra_vez = corregir(base, QUIEN_A, CUARENTA).await;
    assert_eq!(otra_vez, Movido::Repetido(panes(37, 4)));
    assert_eq!(prueba.foto().await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_repetir_compara_producto_forma_motivo_y_diferencia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let leche = creado(base, QUIEN_A, LECHE).await;
    corregir(base, QUIEN_A, CUARENTA).await;
    let ahora = panes(40, 4);
    let foto = prueba.foto().await;
    for (que, cuenta) in [
        (
            "hay",
            Cuenta {
                hay: 41,
                ..CUARENTA
            },
        ),
        (
            "había",
            Cuenta {
                habia: 47,
                ..CUARENTA
            },
        ),
        (
            "la diferencia al revés",
            Cuenta {
                habia: 40,
                hay: 46,
                ..CUARENTA
            },
        ),
        (
            "motivo",
            Cuenta {
                motivo: Motivo::SePerdio,
                ..CUARENTA
            },
        ),
        (
            "sin motivo",
            Cuenta {
                motivo: Motivo::PrimerConteo,
                ..CUARENTA
            },
        ),
        (
            "forma",
            Cuenta {
                por_kilo: true,
                ..CUARENTA
            },
        ),
    ] {
        let respuesta = corregir(base, QUIEN_A, cuenta).await;
        assert_eq!(respuesta, Movido::YaGuardado(ahora.clone()), "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    // Con otro producto, va el que se pidió; si la bodega no lo tiene, no existe.
    for (producto, esperado) in [
        (LECHE.id, Movido::YaGuardado(leche)),
        (0x99, Movido::NoExiste),
    ] {
        let cuenta = Cuenta {
            producto,
            ..CUARENTA
        };
        let respuesta = corregir(base, QUIEN_A, cuenta).await;
        assert_eq!(respuesta, esperado, "{producto:x}");
        assert_eq!(prueba.foto().await, foto, "{producto:x}");
    }
    // Lo que se compara es la diferencia: 41 donde había 47 es el mismo −6.
    let misma_diferencia = Cuenta {
        habia: 47,
        hay: 41,
        ..CUARENTA
    };
    let respuesta = corregir(base, QUIEN_A, misma_diferencia).await;
    assert_eq!(respuesta, Movido::Repetido(ahora));
}

/// Un identificador es de una sola cosa, aunque el stock se haya movido lo mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_una_llegada_no_se_repite_como_correccion_ni_al_reves(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    recibir(base, QUIEN_A, DE_VENDEDOR).await;
    let mas_50 = Cuenta {
        id: DE_VENDEDOR.id,
        habia: 46,
        hay: 96,
        ..CUARENTA
    };
    let respuesta = corregir(base, QUIEN_A, mas_50).await;
    assert_eq!(respuesta, Movido::YaGuardado(panes(96, 3)));

    let mas_4 = Cuenta {
        habia: 96,
        hay: 100,
        ..CUARENTA
    };
    let respuesta = corregir(base, QUIEN_A, mas_4).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(100, 4)));
    let foto = prueba.foto().await;
    let llegan_4 = Llego {
        id: CUARENTA.id,
        cantidad: 4,
        ..DE_VENDEDOR
    };
    let respuesta = recibir(base, QUIEN_A, llegan_4).await;
    assert_eq!(respuesta, Movido::YaGuardado(panes(100, 4)));
    assert_eq!(prueba.foto().await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cada_motivo_queda_en_el_libro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let mut habia = 46;
    for (id, motivo, nombre, hay) in [
        (0x81, Motivo::Conteo, "conteo", 45),
        (0x82, Motivo::SeMalogro, "se_malogro", 43),
        (0x83, Motivo::SePerdio, "se_perdio", 40),
        (0x84, Motivo::UsoPropio, "uso_propio", 36),
        // También hacia arriba, y sin diferencia.
        (0x85, Motivo::MalAnotado, "mal_anotado", 60),
        (0x86, Motivo::Conteo, "conteo", 60),
    ] {
        let cuenta = Cuenta {
            id,
            habia,
            hay,
            motivo,
            ..CUARENTA
        };
        let respuesta = corregir(&prueba.base, QUIEN_A, cuenta).await;
        let version = i64::try_from(id).unwrap() - 0x81 + 3;
        assert_eq!(respuesta, Movido::Nuevo(panes(hay, version)), "{motivo:?}");
        let ultima = prueba.libro().await.pop().unwrap();
        assert_eq!(
            ultima,
            format!(
                "a|22|correccion|{nombre}|unidad|{}|{version}|a1",
                hay - habia
            )
        );
        habia = hay;
    }
    let anotado = prueba.anotado().await;
    assert_eq!(anotado.len(), 6);
    assert!(anotado.contains(&"a|a1|d|stock_corregido|22|60|60".to_owned()));
}

// --- CA-9: el stock cambió mientras contaban ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_si_llegaron_5_mientras_contaban_se_pregunta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let cinco = Llego {
        cantidad: 5,
        ..DE_VENDEDOR
    };
    recibir(base, QUIEN_A, cinco).await;
    let foto = prueba.foto().await;
    let respuesta = corregir(base, QUIEN_A, CUARENTA).await;
    assert_eq!(respuesta, Movido::StockCambiado(panes(51, 3)));
    assert_eq!(prueba.foto().await, foto);

    // El rechazado no gastó su identificador.
    let otra_vez = Cuenta {
        habia: 51,
        ..CUARENTA
    };
    let respuesta = corregir(base, QUIEN_A, otra_vez).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(40, 4)));
    assert_eq!(
        prueba.libro().await[2..],
        ["a|22|correccion|conteo|unidad|-11|4|a1"]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_sin_motivo_solo_si_nadie_lo_habia_contado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sin_contar(conexion).await;
    let base = &prueba.base;
    let primero = Cuenta {
        habia: 0,
        hay: 0,
        motivo: Motivo::PrimerConteo,
        ..CUARENTA
    };
    let respuesta = corregir(base, QUIEN_A, primero).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(0, 2)));
    assert_eq!(
        prueba.libro().await,
        ["a|22|correccion|primer_conteo|unidad|0|2|a1"]
    );
    // Antes no se sabía cuánto había.
    assert_eq!(prueba.anotado().await, ["a|a1|d|stock_corregido|22|-|0"]);

    // Otro celular que lo veía sin contar: el stock sigue en 0, pero ya no es lo mismo.
    let foto = prueba.foto().await;
    let segundo = Cuenta {
        id: 0x82,
        hay: 40,
        ..primero
    };
    let respuesta = corregir(base, DESDE_OTRO, segundo).await;
    assert_eq!(respuesta, Movido::StockCambiado(panes(0, 2)));
    assert_eq!(prueba.foto().await, foto);
    let con_motivo = Cuenta {
        motivo: Motivo::MalAnotado,
        ..segundo
    };
    let respuesta = corregir(base, DESDE_OTRO, con_motivo).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(40, 3)));
    let foto = prueba.foto().await;
    let tercero = Cuenta {
        id: 0x83,
        habia: 40,
        hay: 41,
        ..primero
    };
    let respuesta = corregir(base, QUIEN_A, tercero).await;
    assert_eq!(respuesta, Movido::StockCambiado(panes(40, 3)));
    assert_eq!(prueba.foto().await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_primer_conteo_de_uno_que_ya_se_vendio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sin_contar(conexion).await;
    let base = &prueba.base;
    prueba.vender(QUIEN_A, PAN, 2).await;
    let cuenta = |id, habia, motivo| Cuenta {
        id,
        habia,
        hay: 10,
        motivo,
        ..CUARENTA
    };
    // También sin contar tiene que ser el stock que se veía.
    let foto = prueba.foto().await;
    let ahora = Producto {
        stock: -2,
        ..queda(PAN, CODIGO_DEL_PAN, 2, 1)
    };
    let respuesta = corregir(base, QUIEN_A, cuenta(0x81, 0, Motivo::PrimerConteo)).await;
    assert_eq!(respuesta, Movido::StockCambiado(ahora));
    assert_eq!(prueba.foto().await, foto);

    let respuesta = corregir(base, QUIEN_A, cuenta(0x81, -2, Motivo::PrimerConteo)).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(10, 3)));
    assert_eq!(
        prueba.libro().await[1..],
        ["a|22|correccion|primer_conteo|unidad|12|3|a1"]
    );
    assert_eq!(prueba.anotado().await, ["a|a1|d|stock_corregido|22|-|10"]);
}

/// Decir por qué está permitido aunque nadie lo hubiera contado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_sin_contar_tambien_se_acepta_un_motivo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sin_contar(conexion).await;
    let cuenta = Cuenta {
        habia: 0,
        ..CUARENTA
    };
    let respuesta = corregir(&prueba.base, QUIEN_A, cuenta).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(40, 2)));
    assert_eq!(
        prueba.libro().await,
        ["a|22|correccion|conteo|unidad|40|2|a1"]
    );
    assert_eq!(prueba.anotado().await, ["a|a1|d|stock_corregido|22|-|40"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_dos_celulares_corrigen_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let cuentas = [
        CUARENTA,
        Cuenta {
            id: 0x82,
            hay: 44,
            motivo: Motivo::SePerdio,
            ..CUARENTA
        },
    ];
    let respuestas = a_la_vez(&prueba, A, cuentas.to_vec(), |base, cuenta| async move {
        corregir(&base, QUIEN_A, cuenta).await
    })
    .await;
    let gano = usize::from(matches!(respuestas[1], Movido::Nuevo(_)));
    let ahora = panes(cuentas[gano].hay, 3);
    assert_eq!(respuestas[gano], Movido::Nuevo(ahora.clone()));
    assert_eq!(respuestas[1 - gano], Movido::StockCambiado(ahora));
    assert_eq!(prueba.libro().await.len(), 2);
    assert_eq!(prueba.anotado().await.len(), 1);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_dos_celulares_cuentan_por_primera_vez_a_la_vez(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = sin_contar(conexion).await;
    // Los dos dicen que no queda nada: solo `contado` distingue al segundo.
    let cuenta = |id| Cuenta {
        id,
        habia: 0,
        hay: 0,
        motivo: Motivo::PrimerConteo,
        ..CUARENTA
    };
    let cuentas = vec![cuenta(0x81), cuenta(0x82)];
    let respuestas = a_la_vez(&prueba, A, cuentas, |base, cuenta| async move {
        corregir(&base, QUIEN_A, cuenta).await
    })
    .await;
    let gano = usize::from(matches!(respuestas[1], Movido::Nuevo(_)));
    assert_eq!(respuestas[gano], Movido::Nuevo(panes(0, 2)));
    assert_eq!(respuestas[1 - gano], Movido::StockCambiado(panes(0, 2)));
    assert_eq!(prueba.libro().await.len(), 1);
}

/// Llegan 5 mientras se corrige de 46 a 40: gane quien gane, nada se pisa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_llega_mercaderia_mientras_se_corrige(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let respuestas = a_la_vez(&prueba, A, vec![true, false], |base, llega| async move {
        if llega {
            let cinco = Llego {
                cantidad: 5,
                ..DE_VENDEDOR
            };
            recibir(&base, QUIEN_A, cinco).await
        } else {
            corregir(&base, DESDE_OTRO, CUARENTA).await
        }
    })
    .await;
    let esperadas = [
        [
            Movido::Nuevo(panes(51, 3)),
            Movido::StockCambiado(panes(51, 3)),
        ],
        [Movido::Nuevo(panes(45, 4)), Movido::Nuevo(panes(40, 3))],
    ];
    assert!(
        esperadas.iter().any(|orden| orden[..] == respuestas[..]),
        "{respuestas:?}"
    );
}

/// `valores.md`: «Cualquier `habia` sirve, también el entero más chico».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_un_habia_absurdo_no_rompe_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    let absurdo = |id, habia, hay| Cuenta {
        id,
        habia,
        hay,
        ..CUARENTA
    };
    let foto = prueba.foto().await;
    for (habia, hay) in [
        (i64::MIN, 0),
        (i64::MIN, 99_999),
        (i64::MIN + 1, 40),
        (i64::MAX, 0),
        (-1, 99_999),
    ] {
        let respuesta = corregir(base, QUIEN_A, absurdo(0x82, habia, hay)).await;
        assert_eq!(
            respuesta,
            Movido::StockCambiado(panes(46, 2)),
            "{habia} {hay}"
        );
        assert_eq!(prueba.foto().await, foto);
    }
    // Y con un identificador que ya se guardó.
    corregir(base, QUIEN_A, CUARENTA).await;
    for (habia, hay) in [(i64::MIN, 0), (i64::MIN, 99_999), (i64::MAX, 0)] {
        let respuesta = corregir(base, QUIEN_A, absurdo(CUARENTA.id, habia, hay)).await;
        assert_eq!(respuesta, Movido::YaGuardado(panes(40, 3)), "{habia} {hay}");
    }
}

// --- CA-12 y CA-13: lo que no existe, la forma vieja y el orden ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_uno_ajeno_o_inexistente_no_mueve_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_B, PAN, 46).await;
    let foto = prueba.foto().await;
    for producto in [PAN.id, 0x99] {
        let llego = Llego {
            producto,
            precio: Some(35),
            ..CINCUENTA
        };
        assert_eq!(recibir(base, QUIEN_A, llego).await, Movido::NoExiste);
        let cuenta = Cuenta {
            producto,
            ..CUARENTA
        };
        assert_eq!(corregir(base, QUIEN_A, cuenta).await, Movido::NoExiste);
        assert_eq!(prueba.foto().await, foto);
    }

    // Los identificadores de una bodega no estorban a los de otra.
    let en_b = |stock, version| Producto {
        codigo: "2000110000011".to_owned(),
        ..panes(stock, version)
    };
    let de_b = recibir(base, QUIEN_B, CINCUENTA).await;
    assert_eq!(de_b, Movido::Nuevo(en_b(96, 3)));
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    let de_a = recibir(base, QUIEN_A, CINCUENTA).await;
    assert_eq!(de_a, Movido::Nuevo(panes(96, 3)));
    assert_eq!(bajar(base, B, 0).await.0, [en_b(96, 3)]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_con_la_forma_vieja_no_se_recibe_ni_se_corrige(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    let papa = Pedido {
        por_kilo: true,
        ..PAN
    };
    let ahora = prueba.con_stock(QUIEN_A, papa, 2500).await;
    let foto = prueba.foto().await;
    let llego = Llego {
        precio: Some(35),
        ..CINCUENTA
    };
    let respuesta = recibir(base, QUIEN_A, llego).await;
    assert_eq!(respuesta, Movido::FormaCambiada(ahora.clone()));
    // La forma, antes que el stock y que el motivo.
    for motivo in [Motivo::Conteo, Motivo::PrimerConteo] {
        let respuesta = corregir(base, QUIEN_A, Cuenta { motivo, ..CUARENTA }).await;
        assert_eq!(respuesta, Movido::FormaCambiada(ahora.clone()));
    }
    assert_eq!(prueba.foto().await, foto);

    // En la de ahora sí, en gramos.
    let llego = Llego {
        por_kilo: true,
        cantidad: 20_000,
        ..CINCUENTA
    };
    let respuesta = recibir(base, QUIEN_A, llego).await;
    let esperado = Producto {
        stock: 22_500,
        version: 3,
        ..ahora
    };
    assert_eq!(respuesta, Movido::Nuevo(esperado.clone()));
    assert_eq!(prueba.costos().await, ["a|22|1000|20000|kilo|3|a1"]);
    let cuenta = Cuenta {
        por_kilo: true,
        habia: 22_500,
        hay: 9_999_999,
        ..CUARENTA
    };
    let respuesta = corregir(base, QUIEN_A, cuenta).await;
    let esperado = Producto {
        stock: 9_999_999,
        version: 4,
        ..esperado
    };
    assert_eq!(respuesta, Movido::Nuevo(esperado));
}

/// Un pedido guardado antes de cambiar la forma sigue siendo el mismo pedido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_lo_ya_guardado_se_reconoce_antes_que_la_forma(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let base = &prueba.base;
    recibir(base, QUIEN_A, CINCUENTA).await;
    let cuenta = Cuenta {
        habia: 96,
        ..CUARENTA
    };
    corregir(base, QUIEN_A, cuenta).await;
    let al_peso = Pedido {
        por_kilo: true,
        edicion: Some(1),
        ..PAN
    };
    guardar(base, QUIEN_A, al_peso).await;
    let ahora = queda(al_peso, CODIGO_DEL_PAN, 5, 2);
    let foto = prueba.foto().await;
    let respuesta = recibir(base, QUIEN_A, CINCUENTA).await;
    assert_eq!(respuesta, Movido::Repetido(ahora.clone()));
    let respuesta = corregir(base, QUIEN_A, cuenta).await;
    assert_eq!(respuesta, Movido::Repetido(ahora));
    assert_eq!(prueba.foto().await, foto);
}

/// Una llegada en unidades y el paso a kilo, a la vez: gane quien gane, queda sin contar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_llega_mercaderia_mientras_pasa_a_kilo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let al_peso = Pedido {
        por_kilo: true,
        edicion: Some(1),
        ..PAN
    };
    let respuestas = a_la_vez(
        &prueba,
        A,
        vec![true, false],
        move |base, llega| async move {
            if llega {
                Ok(recibir(&base, QUIEN_A, CINCUENTA).await)
            } else {
                Err(guardar(&base, DESDE_OTRO, al_peso).await)
            }
        },
    )
    .await;
    let kilo = |version| queda(al_peso, CODIGO_DEL_PAN, version, 2);
    let esperadas = [
        [
            Ok(Movido::Nuevo(panes(96, 3))),
            Err(Guardado::Editado(kilo(4))),
        ],
        [
            Ok(Movido::FormaCambiada(kilo(3))),
            Err(Guardado::Editado(kilo(3))),
        ],
    ];
    assert!(
        esperadas.iter().any(|orden| orden[..] == respuestas[..]),
        "{respuestas:?}"
    );
}

// --- CA-17: todo o nada ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_17_sin_su_fila_en_la_bitacora_no_se_mueve_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    prueba
        .sql("ALTER TABLE bitacora ADD CONSTRAINT llena CHECK (false) NOT VALID")
        .await;
    let foto = prueba.foto().await;
    let recibida = intentar_recibir(&prueba.base, QUIEN_A, CINCUENTA).await;
    assert!(recibida.is_err(), "no avisó: {recibida:?}");
    assert_eq!(prueba.foto().await, foto);
    let corregida = intentar_corregir(&prueba.base, QUIEN_A, CUARENTA).await;
    assert!(corregida.is_err(), "no avisó: {corregida:?}");
    assert_eq!(prueba.foto().await, foto);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_17_sin_confirmar_no_queda_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    let foto = prueba.foto().await;
    let mut escritura = prueba.base.escribir(A).await.unwrap();
    let llego = Llego {
        precio: Some(35),
        ..CINCUENTA
    };
    let respuesta = recibir_en(&mut escritura, QUIEN_A, llego).await.unwrap();
    assert!(matches!(respuesta, Movido::Nuevo(_)), "{respuesta:?}");
    let cuenta = Cuenta {
        habia: 96,
        ..CUARENTA
    };
    let respuesta = corregir_en(&mut escritura, QUIEN_A, cuenta).await.unwrap();
    assert!(matches!(respuesta, Movido::Nuevo(_)), "{respuesta:?}");
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    // Y los identificadores siguen libres.
    let respuesta = recibir(&prueba.base, QUIEN_A, CINCUENTA).await;
    assert_eq!(respuesta, Movido::Nuevo(panes(96, 3)));
}

// --- CA-25: la tabla «Sin contar» ---

impl Prueba {
    /// `(stock, contado)` del pan en A.
    async fn pan(&self) -> (i64, bool) {
        let (productos, _) = bajar(&self.base, A, 0).await;
        (productos[0].stock, productos[0].contado)
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_25_vender_y_anular_no_cuentan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = sin_contar(conexion).await;
    assert_eq!(prueba.pan().await, (0, false));
    // Anular devuelve la última venta: lleva la misma cantidad.
    let (venta, anulacion) = (("venta", None), ("anulacion", None));
    let conteo = ("correccion", Some("primer_conteo"));
    let corregido = ("correccion", Some("conteo"));
    let de_forma = ("correccion", Some("cambio_de_forma"));
    let mut ultima = 0x90;
    for (que, cambio, stock, contado) in [
        (venta, -2, -2, false),
        (anulacion, 2, 0, false),
        (conteo, 10, 10, true),
        (venta, -10, 0, true),
        (anulacion, 10, 10, true),
        (venta, -3, 7, true),
        (de_forma, -7, 0, false),
        (anulacion, 3, 3, false),
        (("llegada", None), 5, 8, true),
        (corregido, 0, 8, true),
        (de_forma, -8, 0, false),
        (corregido, 0, 0, true),
    ] {
        if que == venta {
            ultima += 1;
            let lineas = [(PAN.id, -cambio, PAN.precio)];
            prueba.sembrar_venta(QUIEN_A, Some(ultima), &lineas).await;
        } else if que == anulacion {
            prueba.sembrar_anulacion(QUIEN_A, ultima).await;
        } else {
            let movida = prueba.mover(QUIEN_A, PAN.id, que, false, cambio).await;
            movida.unwrap();
        }
        assert_eq!(prueba.pan().await, (stock, contado), "{que:?} {cambio}");
    }
}

// --- CA-14: el libro ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_libro_no_acepta_lo_que_no_se_cuenta_como_se_vende(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let foto = prueba.foto().await;
    for (que, por_kilo) in [
        (("venta", None), true),
        (("llegada", None), true),
        (("correccion", Some("conteo")), true),
        // Un motivo es de una corrección, y toda corrección lo lleva.
        (("correccion", None), false),
        (("venta", Some("conteo")), false),
        (("llegada", Some("conteo")), false),
        (("regalo", None), false),
        (("correccion", Some("Conté 5")), false),
    ] {
        let movida = prueba.mover(QUIEN_A, PAN.id, que, por_kilo, -1).await;
        assert!(movida.is_err(), "{que:?} {por_kilo}");
        assert_eq!(prueba.foto().await, foto, "{que:?} {por_kilo}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_una_fila_repetida_no_mueve_y_dos_del_mismo_producto_suman(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    let mut tx = prueba.tienda.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
        .bind(A.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    for _ in 0..2 {
        sqlx::query(
            "INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
             SELECT $1, d.id, $2, 'venta', false, d.cambio, 3, $3
               FROM (VALUES (uuid '00000000-0000-0000-0000-000000000091', -1),
                            (uuid '00000000-0000-0000-0000-000000000092', -4)) AS d (id, cambio)
             ON CONFLICT DO NOTHING",
        )
        .bind(A)
        .bind(Uuid::from_u128(PAN.id))
        .bind(QUIEN_A.usuario)
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    // La venta de esas dos filas, para que todo cuadre al terminar.
    sqlx::raw_sql(
        "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo,
                             total, total_declarado, hora_celular, reloj_celular, hora, marcas,
                             version)
         SELECT bodega_id, id, usuario_id, id, 'yape_plin', 150, 0, 150, 150, now(), now(), now(),
                '{}', version
           FROM movimientos_stock WHERE cambio = -1;
         INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo, cantidad,
                                   precio, precio_catalogo, importe, movimiento_id)
         SELECT m.bodega_id, v.id, row_number() OVER (ORDER BY m.id), m.producto_id, 'Pan', 'unidad',
                -m.cambio, 30, 30, -m.cambio * 30, m.id
           FROM movimientos_stock m, ventas v WHERE m.tipo = 'venta'",
    )
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(prueba.pan().await, (41, true));
}

/// Borrar una bodega se lleva su libro, y no toca el de otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_una_bodega_se_va_con_su_libro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    prueba.con_stock(QUIEN_B, PAN, 7).await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_costo(quien, PAN.id, (20, 1), false, 2).await;
    }
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    assert_eq!(
        prueba.libro().await,
        ["b|22|correccion|primer_conteo|unidad|7|2|b1"]
    );
    assert_eq!(prueba.costos().await, ["b|22|20|1|unidad|2|b1"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_ni_stock_ni_contado_se_escriben_y_el_libro_no_se_cambia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion).await;
    prueba
        .sembrar_costo(QUIEN_A, PAN.id, (20, 1), false, 2)
        .await;
    let foto = prueba.foto().await;
    for orden in [
        "UPDATE productos SET stock = 0",
        "UPDATE productos SET contado = false",
        "UPDATE productos SET precio = 1, stock = 0",
        "UPDATE movimientos_stock SET cambio = 0",
        "DELETE FROM movimientos_stock",
        "UPDATE costos SET pagado = 1",
        "DELETE FROM costos",
        "DELETE FROM compras",
    ] {
        let resultado = sqlx::query(orden).execute(&prueba.tienda).await;
        assert!(sin_permiso(resultado), "{orden}");
    }
    for tabla in ["productos", "movimientos_stock", "costos", "compras"] {
        let consulta = format!("SELECT count(*) FROM {tabla}");
        let resultado = sqlx::query(sqlx::AssertSqlSafe(consulta))
            .fetch_all(&prueba.plataforma)
            .await;
        assert!(sin_permiso(resultado), "{tabla}");
    }
    assert_eq!(prueba.foto().await, foto);
}

/// De una compra, lo pagado se puede escribir desde la 023, pero solo donde estaba vacío: con la bodega fijada, la
/// orden no toca la fila que ya lo dice. Lo demás, en `base_compras.rs`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_lo_pagado_no_se_cambia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = con_46_panes(conexion).await;
    recibir(&prueba.base, QUIEN_A, CINCUENTA).await;
    let foto = prueba.foto().await;
    let mut tx = prueba.tienda.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
        .bind(A.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let se_ve = sqlx::query("SELECT FROM compras").fetch_all(&mut *tx).await;
    assert_eq!(se_ve.unwrap().len(), 1);
    for orden in [
        "UPDATE compras SET pagado = 1",
        "UPDATE compras SET pagado = NULL",
        "UPDATE compras SET proveedor = 'x'",
    ] {
        let hecho = sqlx::query(orden).execute(&mut *tx).await.unwrap();
        assert_eq!(hecho.rows_affected(), 0, "{orden}");
    }
    tx.commit().await.unwrap();
    assert_eq!(prueba.foto().await, foto);
}

// --- CA-14: la comprobación que corre al terminar cada prueba ---

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// Cada descuadre hace fallar la prueba al soltar `Prueba`, y dice de qué producto es.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_un_descuadre_sembrado_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion.clone()).await;
    prueba.con_stock(QUIEN_B, PAN, 0).await;
    creado(&prueba.base, QUIEN_B, LECHE).await;
    // Cada caso, cómo se siembra, cómo se deshace y qué tiene que decir.
    let con = |bodega: Uuid, id: u128, cambio: &str| {
        let id = Uuid::from_u128(id);
        format!("UPDATE productos SET {cambio} WHERE bodega_id = '{bodega}' AND id = '{id}'")
    };
    let fila_suelta = format!(
        "SET session_replication_role = replica;
         INSERT INTO movimientos_stock
             (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
         VALUES ('{B}', '{B}', '{}', 'venta', false, -3, 9, '{DUENO_B}');
         SET session_replication_role = origin",
        Uuid::from_u128(LECHE.id)
    );
    for (caso, sembrar, deshacer, dice) in [
        (
            "sobra uno",
            con(A, PAN.id, "stock = 47"),
            con(A, PAN.id, "stock = 46"),
            "a|22: hay 47, contado t; su libro dice 46, contado t",
        ),
        (
            "contado que el libro no dice",
            con(B, LECHE.id, "contado = true"),
            con(B, LECHE.id, "contado = false"),
            "b|11: hay 0, contado t; su libro dice 0, contado f",
        ),
        (
            "sin contar, y el libro dice que sí",
            con(A, PAN.id, "contado = false"),
            con(A, PAN.id, "contado = true"),
            "a|22: hay 46, contado f; su libro dice 46, contado t",
        ),
        (
            "una fila que no movió el stock",
            fila_suelta,
            "DELETE FROM movimientos_stock WHERE cambio = -3".to_owned(),
            "b|11: hay 0, contado f; su libro dice -3, contado f",
        ),
        (
            "pasó a kilo sin dejarlo en 0",
            con(A, PAN.id, "se_vende_por = 'kilo'"),
            con(A, PAN.id, "se_vende_por = 'unidad'"),
            "a|22: hay 46, contado t; su libro dice 0, contado f",
        ),
        (
            "pasó a kilo con 0 y siguió contado",
            con(B, PAN.id, "se_vende_por = 'kilo'"),
            con(B, PAN.id, "se_vende_por = 'unidad'"),
            "b|22: hay 0, contado t; su libro dice 0, contado f",
        ),
    ] {
        prueba.sql(&sembrar).await;
        let otra = preparar(conexion.clone());
        let fallo = fallo_de(|| drop(otra)).unwrap_or_else(|| panic!("no falló: {caso}"));
        assert!(
            fallo.contains("el stock no cuadra con su libro") && fallo.contains(dice),
            "{caso}: {fallo}"
        );
        prueba.sql(&deshacer).await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{caso}");
    }
}

/// Una prueba que ya venía fallando dice por qué, no que además hay un descuadre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_un_descuadre_no_esconde_el_fallo_de_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = con_46_panes(conexion.clone()).await;
    prueba.sql("UPDATE productos SET stock = 47").await;
    let otra = preparar(conexion);
    let fallo = fallo_de(|| {
        let _prueba = otra;
        panic!("el fallo de verdad");
    });
    assert_eq!(fallo.as_deref(), Some("el fallo de verdad"));
    prueba.sql("UPDATE productos SET stock = 46").await;
}

/// Si no se puede comprobar, tampoco pasa.
#[test]
fn ca_14_sin_base_la_comprobacion_falla() {
    let nadie = PgConnectOptions::new_without_pgpass()
        .host("127.0.0.1")
        .port(1);
    let saldos = comun::Saldos::de(&nadie);
    let fallo = fallo_de(|| drop(saldos)).expect("no falló");
    assert!(fallo.contains("no se pudo comprobar"), "{fallo}");
}

/// Toda prueba con base, también las que vengan, tiene la comprobación.
#[test]
fn ca_14_ninguna_prueba_con_base_se_queda_sin_la_comprobacion() {
    let carpeta = format!("{}/tests", env!("CARGO_MANIFEST_DIR"));
    let mut revisadas = 0;
    for archivo in std::fs::read_dir(carpeta).unwrap() {
        let ruta = archivo.unwrap().path();
        if ruta.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let texto = std::fs::read_to_string(&ruta).unwrap();
        for prueba in texto.split("\n#[sqlx::test").skip(1) {
            let hasta = prueba.find("\n}\n").unwrap_or(prueba.len());
            let cuerpo = &prueba[..hasta];
            assert!(
                [
                    "preparar(",
                    "Saldos::de(",
                    "con_46_panes(",
                    "sin_contar(",
                    "sembrada("
                ]
                .iter()
                .any(|abre| cuerpo.contains(abre)),
                "falta `let _saldos = Saldos::de(…)` en {}: {}",
                ruta.display(),
                cuerpo.lines().find(|l| l.contains("fn ")).unwrap_or(cuerpo)
            );
            revisadas += 1;
        }
    }
    assert!(revisadas > 100, "solo encontró {revisadas}");
}
