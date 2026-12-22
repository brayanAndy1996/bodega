//! Spec 004: guardar un producto y bajar lo que cambió, contra PostgreSQL (CA-1 a CA-9).
//!
//! Los códigos propios que se esperan se calcularon con un guion aparte: la bodega A
//! (`…000a`, 10 en decimal) empieza en `200010` y la B, en `200011`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use comun::{
    A, B, CELULAR_A, DISPOSITIVO, DUENO_A, DUENO_B, HUELLA_A, OTRO_DISPOSITIVO, Prueba, QUIEN_A,
    alta, preparar,
};
use datos::{Base, DatosProducto, Guardado, PAGINA, Producto, Quien};
use dominio::productos::{Codigo, NombreProducto, precio_de_venta};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const QUIEN_B: Quien = Quien {
    bodega: B,
    usuario: DUENO_B,
    dispositivo: DISPOSITIVO,
};

/// El dueño de A desde otro celular.
const DESDE_OTRO: Quien = Quien {
    dispositivo: OTRO_DISPOSITIVO,
    ..QUIEN_A
};

/// La bodega de `valores.md`, «Código», y otra que solo se distingue en la última cifra.
const ROSA: Uuid = Uuid::from_u128(0x0b0d_e6a0_0000_4000_8000_0000_0000_000a);
const VECINA: Uuid = Uuid::from_u128(0x0b0d_e6a0_0000_4000_8000_0000_0000_000b);

const DE_ROSA: Quien = Quien {
    bodega: ROSA,
    usuario: DUENO_A,
    dispositivo: DISPOSITIVO,
};
const DE_LA_VECINA: Quien = Quien {
    bodega: VECINA,
    usuario: DUENO_B,
    dispositivo: DISPOSITIVO,
};

/// Lo que escribe una persona. El código va como se escanea o se escribe.
#[derive(Clone, Copy, Debug)]
struct Pedido {
    id: u128,
    codigo: Option<&'static str>,
    nombre: &'static str,
    por_kilo: bool,
    precio: i64,
    edicion: Option<i32>,
}

const LECHE: Pedido = Pedido {
    id: 0x11,
    codigo: Some("7751271021975"),
    nombre: "Leche Gloria 400 g",
    por_kilo: false,
    precio: 450,
    edicion: None,
};

/// Sin código: la app le pone uno.
const PAN: Pedido = Pedido {
    id: 0x22,
    codigo: None,
    nombre: "Pan francés",
    por_kilo: false,
    precio: 30,
    edicion: None,
};

const PINA: Pedido = Pedido {
    id: 0x33,
    codigo: Some("036000291452"),
    nombre: "Piña en almíbar",
    por_kilo: false,
    precio: 980,
    edicion: None,
};

/// Cómo tiene que quedar `pedido`.
fn queda(pedido: Pedido, codigo: &str, version: i64, edicion: i32) -> Producto {
    Producto {
        id: Uuid::from_u128(pedido.id),
        codigo: codigo.to_owned(),
        nombre: pedido.nombre.to_owned(),
        por_kilo: pedido.por_kilo,
        precio: pedido.precio,
        version,
        edicion,
    }
}

/// Como el servidor: una escritura por pedido, que solo se confirma si cambió algo.
async fn intentar(base: &Base, quien: Quien, pedido: Pedido) -> Result<Guardado, datos::Error> {
    let codigo = pedido.codigo.map(|texto| Codigo::leer(texto).unwrap());
    let nombre = NombreProducto::leer(pedido.nombre).unwrap();
    let datos = DatosProducto {
        id: Uuid::from_u128(pedido.id),
        codigo: codigo.as_ref(),
        nombre: &nombre,
        por_kilo: pedido.por_kilo,
        precio: precio_de_venta(pedido.precio).unwrap(),
        edicion: pedido.edicion,
    };
    let mut escritura = base.escribir(quien.bodega).await?;
    let guardado = escritura.guardar_producto(quien, datos).await?;
    if matches!(guardado, Guardado::Creado(_) | Guardado::Editado(_)) {
        escritura.confirmar().await?;
    }
    Ok(guardado)
}

async fn guardar(base: &Base, quien: Quien, pedido: Pedido) -> Guardado {
    intentar(base, quien, pedido).await.unwrap()
}

async fn creado(base: &Base, quien: Quien, pedido: Pedido) -> Producto {
    match guardar(base, quien, pedido).await {
        Guardado::Creado(producto) => producto,
        otro => panic!("no se creó {}: {otro:?}", pedido.nombre),
    }
}

/// Lanza los pedidos con la bodega tomada desde fuera y no la suelta hasta que todos están
/// esperando: así se cruzan siempre. Devuelve las respuestas en el orden de los pedidos.
async fn a_la_vez(prueba: &Prueba, pedidos: Vec<(Quien, Pedido)>) -> Vec<Guardado> {
    let cuantos = pedidos.len();
    let bodega = pedidos[0].0.bodega;
    let base = prueba.base_ancha(u32::try_from(cuantos).unwrap());
    let mut candado = prueba.directa("mb_migra").await;
    sqlx::query("BEGIN").execute(&mut candado).await.unwrap();
    sqlx::query("SELECT id FROM bodegas WHERE id = $1 FOR UPDATE")
        .bind(bodega)
        .execute(&mut candado)
        .await
        .unwrap();
    let tareas: Vec<_> = pedidos
        .into_iter()
        .map(|(quien, pedido)| {
            let base = base.clone();
            tokio::spawn(async move { guardar(&base, quien, pedido).await })
        })
        .collect();
    prueba
        .hasta_que_espere(&tareas[0], i64::try_from(cuantos).unwrap())
        .await;
    let adelantadas = tareas.iter().filter(|t| t.is_finished()).count();
    sqlx::query("COMMIT").execute(&mut candado).await.unwrap();
    let mut respuestas = Vec::new();
    for tarea in tareas {
        respuestas.push(tarea.await.unwrap());
    }
    assert_eq!(adelantadas, 0, "alguna no esperó a las demás");
    respuestas
}

impl Prueba {
    /// `bodega|producto|código|nombre|venta|precio|versión|edición`, con el final de cada
    /// identificador.
    async fn productos(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(id::text, 2), codigo,
                              nombre, se_vende_por, precio, version, edicion)
               FROM productos ORDER BY 1",
        )
        .await
    }

    /// `versión códigos_propios` de una bodega.
    async fn contadores(&self, bodega: Uuid) -> String {
        self.texto(&format!(
            "SELECT version || ' ' || codigos_propios FROM bodegas WHERE id = '{bodega}'"
        ))
        .await
    }

    async fn sembrar_rosa(&self) {
        for (bodega, dueno, celular) in
            [(ROSA, DUENO_A, "900480317"), (VECINA, DUENO_B, "900480318")]
        {
            self.sql(&format!(
                "INSERT INTO bodegas (id, nombre) VALUES ('{bodega}', 'Bodega inventada')"
            ))
            .await;
            self.sembrar_persona(bodega, dueno, celular, "dueno").await;
        }
    }

    /// Productos puestos con `mb_migra`, uno por cada versión de `versiones`, en el orden
    /// inverso. El número `n` de cada uno va en su identificador y en su código.
    async fn sembrar_versiones(&self, desde: u32, versiones: &str) {
        self.sql(&format!(
            "INSERT INTO productos
                 (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
             SELECT '{A}', lpad(to_hex(n), 32, '0')::uuid, 'Producto ' || n, 'unidad', 380,
                    lpad(n::text, 13, '0'), v
               FROM unnest({versiones}) WITH ORDINALITY AS t(v, i),
                    LATERAL (SELECT {desde} + i::int - 1 AS n) AS u
              ORDER BY n DESC"
        ))
        .await;
    }
}

// --- CA-1: crear y repetir ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_crear_guarda_el_producto_y_repetirlo_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let leche = queda(LECHE, "7751271021975", 1, 1);
    let primero = guardar(&prueba.base, QUIEN_A, LECHE).await;
    assert_eq!(primero, Guardado::Creado(leche.clone()));
    assert_eq!(
        prueba.productos().await,
        ["a|11|7751271021975|Leche Gloria 400 g|unidad|450|1|1"]
    );
    assert_eq!(prueba.bitacora().await, ["a|a1|d|producto_creado|11|-|450"]);
    assert_eq!(prueba.contadores(A).await, "1 0");

    // Con los mismos datos, sea cual sea la edición, es el mismo pedido.
    let foto = prueba.foto().await;
    for edicion in [None, Some(1), Some(7)] {
        let pedido = Pedido {
            codigo: Some("775 1271-021975"),
            edicion,
            ..LECHE
        };
        let otra_vez = guardar(&prueba.base, DESDE_OTRO, pedido).await;
        assert_eq!(otra_vez, Guardado::Igual(leche.clone()), "{edicion:?}");
        assert_eq!(prueba.foto().await, foto, "{edicion:?}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_veinte_a_la_vez_crean_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    // Con código, y sin él: el mismo pedido sin código tampoco gasta veinte.
    for (pedido, codigo, version, contadores) in [
        (LECHE, "7751271021975", 1, "1 0"),
        (PAN, "2000100000014", 2, "2 1"),
    ] {
        let respuestas = a_la_vez(&prueba, vec![(QUIEN_A, pedido); 20]).await;
        let esperado = queda(pedido, codigo, version, 1);
        let creados = respuestas
            .iter()
            .filter(|r| **r == Guardado::Creado(esperado.clone()))
            .count();
        let iguales = respuestas
            .iter()
            .filter(|r| **r == Guardado::Igual(esperado.clone()))
            .count();
        assert_eq!((creados, iguales), (1, 19), "{respuestas:?}");
        assert_eq!(prueba.contadores(A).await, contadores);
    }
    assert_eq!(prueba.productos().await.len(), 2);
    assert_eq!(
        prueba.bitacora().await,
        [
            "a|a1|d|producto_creado|11|-|450",
            "a|a1|d|producto_creado|22|-|30"
        ]
    );
}

// --- CA-2: editar ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_editar_sube_la_edicion_y_repetirlo_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    creado(&prueba.base, QUIEN_A, LECHE).await;
    let mas_cara = Pedido {
        precio: 480,
        edicion: Some(1),
        ..LECHE
    };
    let leche = queda(mas_cara, "7751271021975", 2, 2);
    let editada = guardar(&prueba.base, QUIEN_A, mas_cara).await;
    assert_eq!(editada, Guardado::Editado(leche.clone()));
    assert_eq!(
        prueba.productos().await,
        ["a|11|7751271021975|Leche Gloria 400 g|unidad|480|2|2"]
    );

    let foto = prueba.foto().await;
    let otra_vez = guardar(&prueba.base, QUIEN_A, mas_cara).await;
    assert_eq!(otra_vez, Guardado::Igual(leche.clone()));
    assert_eq!(prueba.foto().await, foto);

    // Otros datos sin la edición de ahora: se devuelve cómo está y no se toca.
    for edicion in [None, Some(1), Some(3), Some(-1), Some(i32::MAX)] {
        let pedido = Pedido {
            precio: 500,
            edicion,
            ..LECHE
        };
        let respuesta = guardar(&prueba.base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, Guardado::Cambiado(leche.clone()), "{edicion:?}");
        assert_eq!(prueba.foto().await, foto, "{edicion:?}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_dos_celulares_editan_distinto_a_la_vez(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    creado(&prueba.base, QUIEN_A, LECHE).await;
    let segunda = Pedido {
        precio: 480,
        edicion: Some(1),
        ..LECHE
    };
    guardar(&prueba.base, QUIEN_A, segunda).await;
    let precio = Pedido {
        precio: 500,
        edicion: Some(2),
        ..LECHE
    };
    let nombre = Pedido {
        nombre: "Leche Gloria grande",
        precio: 480,
        edicion: Some(2),
        ..LECHE
    };
    let pedidos = [(QUIEN_A, precio), (DESDE_OTRO, nombre)];
    let respuestas = a_la_vez(&prueba, pedidos.to_vec()).await;

    let gano = usize::from(matches!(respuestas[1], Guardado::Editado(_)));
    let perdio = 1 - gano;
    let ganadora = queda(pedidos[gano].1, "7751271021975", 3, 3);
    assert_eq!(respuestas[gano], Guardado::Editado(ganadora.clone()));
    assert_eq!(respuestas[perdio], Guardado::Cambiado(ganadora));
    assert_eq!(prueba.contadores(A).await, "3 0");

    // Quien perdió reenvía lo suyo con la edición que ahora ve.
    let (quien, pedido) = pedidos[perdio];
    let reenvio = Pedido {
        edicion: Some(3),
        ..pedido
    };
    let respuesta = guardar(&prueba.base, quien, reenvio).await;
    let esperado = queda(reenvio, "7751271021975", 4, 4);
    assert_eq!(respuesta, Guardado::Editado(esperado));
}

/// `valores.md`, «Al guardar»: cuando se cumplen dos, manda la primera de la lista.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_ca_05_ca_06_se_responde_lo_primero_que_se_cumpla(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let leche = creado(&prueba.base, QUIEN_A, LECHE).await;
    let pan = creado(&prueba.base, QUIEN_A, PAN).await;
    assert_eq!(pan.codigo, "2000100000014");
    let foto = prueba.foto().await;

    let con = |codigo, edicion| Pedido {
        codigo: Some(codigo),
        precio: 999,
        edicion,
        ..LECHE
    };
    let nadie = |codigo| Pedido {
        id: 0x99,
        codigo,
        edicion: Some(1),
        ..LECHE
    };
    for (caso, pedido, esperado) in [
        (
            "no existe, antes que el código repetido",
            nadie(Some("7751271021975")),
            Guardado::NoExiste,
        ),
        (
            "no existe, antes que el código de otra tienda",
            nadie(Some("2000000000015")),
            Guardado::NoExiste,
        ),
        (
            "cambiado, antes que el código repetido",
            con("2000100000014", Some(9)),
            Guardado::Cambiado(leche.clone()),
        ),
        (
            "cambiado, antes que el código de otra tienda",
            con("2000000000015", None),
            Guardado::Cambiado(leche),
        ),
        (
            "repetido, antes que de otra tienda",
            con("2000100000014", Some(1)),
            Guardado::CodigoRepetido(pan),
        ),
    ] {
        let respuesta = guardar(&prueba.base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, esperado, "{caso}");
        assert_eq!(prueba.foto().await, foto, "{caso}");
    }
}

// --- CA-3: un código, un producto ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_upc_a_y_su_ean_13_son_el_mismo_codigo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let pina = queda(PINA, "0036000291452", 1, 1);
    let primera = guardar(&prueba.base, QUIEN_A, PINA).await;
    assert_eq!(primera, Guardado::Creado(pina.clone()));

    let foto = prueba.foto().await;
    let ean = Pedido {
        codigo: Some("0036000291452"),
        ..PINA
    };
    let la_misma = guardar(&prueba.base, QUIEN_A, ean).await;
    assert_eq!(la_misma, Guardado::Igual(pina.clone()));
    let otra = Pedido { id: 0x34, ..ean };
    let repetida = guardar(&prueba.base, QUIEN_A, otra).await;
    assert_eq!(repetida, Guardado::CodigoRepetido(pina));
    assert_eq!(prueba.foto().await, foto);

    // Cada bodega tiene los suyos.
    let en_b = guardar(&prueba.base, QUIEN_B, ean).await;
    assert_eq!(en_b, Guardado::Creado(queda(ean, "0036000291452", 1, 1)));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_dos_celulares_a_la_vez_con_el_mismo_codigo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let otra = Pedido {
        id: 0x12,
        nombre: "Leche inventada",
        ..LECHE
    };
    let pedidos = [(QUIEN_A, LECHE), (DESDE_OTRO, otra)];
    let respuestas = a_la_vez(&prueba, pedidos.to_vec()).await;

    let gano = usize::from(matches!(respuestas[1], Guardado::Creado(_)));
    let ganadora = queda(pedidos[gano].1, "7751271021975", 1, 1);
    assert_eq!(respuestas[gano], Guardado::Creado(ganadora.clone()));
    assert_eq!(respuestas[1 - gano], Guardado::CodigoRepetido(ganadora));
    assert_eq!(prueba.productos().await.len(), 1);
    assert_eq!(prueba.bitacora().await.len(), 1);
    assert_eq!(prueba.contadores(A).await, "1 0");
}

// --- CA-4: el código propio ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_sin_codigo_la_app_pone_el_suyo_y_no_lo_vuelve_a_usar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_rosa().await;
    let base = &prueba.base;
    let pan = creado(base, DE_ROSA, PAN).await;
    assert_eq!(pan, queda(PAN, "2413860000017", 1, 1));
    let otro = Pedido { id: 0x23, ..PAN };
    assert_eq!(
        creado(base, DE_ROSA, otro).await,
        queda(otro, "2413860000024", 2, 1)
    );

    // El mismo pedido, sin código o con el que ya recibió.
    let foto = prueba.foto().await;
    for codigo in [None, Some("2413860000017")] {
        let repetido = guardar(base, DE_ROSA, Pedido { codigo, ..PAN }).await;
        assert_eq!(repetido, Guardado::Igual(pan.clone()), "{codigo:?}");
        assert_eq!(prueba.foto().await, foto, "{codigo:?}");
    }

    // Al editar sin código, conserva el suyo.
    let mas_caro = Pedido {
        precio: 40,
        edicion: Some(1),
        ..PAN
    };
    let editado = guardar(base, DE_ROSA, mas_caro).await;
    let esperado = queda(mas_caro, "2413860000017", 3, 2);
    assert_eq!(editado, Guardado::Editado(esperado));
    assert_eq!(prueba.contadores(ROSA).await, "3 2");

    // Con el de fábrica en su lugar, el anterior no pasa a otro producto.
    let de_fabrica = Pedido {
        codigo: Some("7751271021975"),
        precio: 40,
        edicion: Some(2),
        ..PAN
    };
    let cambiado = guardar(base, DE_ROSA, de_fabrica).await;
    let esperado = queda(de_fabrica, "7751271021975", 4, 3);
    assert_eq!(cambiado, Guardado::Editado(esperado));
    let tercero = Pedido { id: 0x24, ..PAN };
    assert_eq!(creado(base, DE_ROSA, tercero).await.codigo, "2413860000031");
    assert_eq!(prueba.contadores(ROSA).await, "5 3");

    // La otra bodega lleva su propia cuenta y sus propias 5 cifras.
    assert_eq!(
        creado(base, DE_LA_VECINA, PAN).await.codigo,
        "2413870000014"
    );
    assert_eq!(prueba.contadores(VECINA).await, "1 1");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_uno_con_codigo_de_fabrica_guardado_sin_codigo_recibe_uno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let leche = creado(&prueba.base, QUIEN_A, LECHE).await;
    let foto = prueba.foto().await;
    // Los datos no son iguales: le falta el código de fábrica.
    let sin_codigo = Pedido {
        codigo: None,
        ..LECHE
    };
    for edicion in [None, Some(2)] {
        let pedido = Pedido {
            edicion,
            ..sin_codigo
        };
        let respuesta = guardar(&prueba.base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, Guardado::Cambiado(leche.clone()), "{edicion:?}");
    }
    assert_eq!(prueba.foto().await, foto);

    let con_edicion = Pedido {
        edicion: Some(1),
        ..sin_codigo
    };
    let editada = guardar(&prueba.base, QUIEN_A, con_edicion).await;
    let esperado = queda(con_edicion, "2000100000014", 2, 2);
    assert_eq!(editada, Guardado::Editado(esperado.clone()));
    assert_eq!(prueba.contadores(A).await, "2 1");
    let otra_vez = guardar(&prueba.base, QUIEN_A, con_edicion).await;
    assert_eq!(otra_vez, Guardado::Igual(esperado));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_veinte_sin_codigo_a_la_vez_reciben_veinte_distintos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_rosa().await;
    let pedidos = (1..=20)
        .map(|n| (DE_ROSA, Pedido { id: n, ..PAN }))
        .collect();
    let mut codigos = BTreeSet::new();
    let mut versiones = BTreeSet::new();
    for respuesta in a_la_vez(&prueba, pedidos).await {
        let Guardado::Creado(producto) = respuesta else {
            panic!("no se creó: {respuesta:?}");
        };
        codigos.insert(producto.codigo);
        versiones.insert(producto.version);
    }
    assert_eq!(
        codigos.into_iter().collect::<Vec<_>>(),
        [
            "2413860000017",
            "2413860000024",
            "2413860000031",
            "2413860000048",
            "2413860000055",
            "2413860000062",
            "2413860000079",
            "2413860000086",
            "2413860000093",
            "2413860000109",
            "2413860000116",
            "2413860000123",
            "2413860000130",
            "2413860000147",
            "2413860000154",
            "2413860000161",
            "2413860000178",
            "2413860000185",
            "2413860000192",
            "2413860000208",
        ]
    );
    assert_eq!(
        versiones.into_iter().collect::<Vec<_>>(),
        Vec::from_iter(1..=20)
    );
    assert_eq!(prueba.contadores(ROSA).await, "20 20");
}

// --- CA-5: los que empiezan en 2 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_un_codigo_en_2_solo_sirve_si_ya_es_de_ese_producto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    creado(base, QUIEN_B, PAN).await;
    creado(base, QUIEN_A, LECHE).await;

    // De otra tienda, de otra bodega o el que esta todavía no ha repartido.
    let foto = prueba.foto().await;
    for codigo in [
        "2000000000015",
        "20000004",
        "2000110000011",
        "2000100000014",
    ] {
        let nuevo = Pedido {
            codigo: Some(codigo),
            ..PAN
        };
        let respuesta = guardar(base, QUIEN_A, nuevo).await;
        assert_eq!(respuesta, Guardado::CodigoDeOtraTienda, "{codigo}");
        assert_eq!(prueba.foto().await, foto, "{codigo}");
    }

    let pan = creado(base, QUIEN_A, PAN).await;
    assert_eq!(pan.codigo, "2000100000014");
    let foto = prueba.foto().await;
    let nuevo_con_el_del_pan = Pedido {
        id: 0x44,
        codigo: Some("2000100000014"),
        ..PAN
    };
    let leche_con_el_del_pan = Pedido {
        codigo: Some("2000100000014"),
        edicion: Some(1),
        ..LECHE
    };
    for pedido in [nuevo_con_el_del_pan, leche_con_el_del_pan] {
        let respuesta = guardar(base, QUIEN_A, pedido).await;
        assert_eq!(
            respuesta,
            Guardado::CodigoRepetido(pan.clone()),
            "{pedido:?}"
        );
    }
    let pan_con_uno_ajeno = Pedido {
        codigo: Some("2000000000015"),
        edicion: Some(1),
        ..PAN
    };
    let respuesta = guardar(base, QUIEN_A, pan_con_uno_ajeno).await;
    assert_eq!(respuesta, Guardado::CodigoDeOtraTienda);
    assert_eq!(prueba.foto().await, foto);

    // El que ya tiene se acepta, aunque venga escrito.
    let mas_caro = Pedido {
        codigo: Some("2000100000014"),
        precio: 40,
        edicion: Some(1),
        ..PAN
    };
    let editado = guardar(base, QUIEN_A, mas_caro).await;
    let esperado = queda(mas_caro, "2000100000014", 3, 2);
    assert_eq!(editado, Guardado::Editado(esperado));

    // Si lo dejó por el de fábrica, ya no lo tiene nadie: es como uno ajeno.
    let de_fabrica = Pedido {
        codigo: Some("96385074"),
        edicion: Some(2),
        ..mas_caro
    };
    let respuesta = guardar(base, QUIEN_A, de_fabrica).await;
    assert!(matches!(respuesta, Guardado::Editado(_)), "{respuesta:?}");
    let de_vuelta = Pedido {
        edicion: Some(3),
        ..mas_caro
    };
    let respuesta = guardar(base, QUIEN_A, de_vuelta).await;
    assert_eq!(respuesta, Guardado::CodigoDeOtraTienda);
}

// --- CA-6: lo que no existe ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_editar_uno_que_no_es_de_la_bodega_no_guarda_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    creado(&prueba.base, QUIEN_B, LECHE).await;
    let foto = prueba.foto().await;
    // El identificador es de un producto de B: con sus datos, con otros y sin código.
    for (codigo, precio) in [
        (LECHE.codigo, 450),
        (LECHE.codigo, 1),
        (None, 450),
        (Some("96385074"), 450),
    ] {
        let pedido = Pedido {
            codigo,
            precio,
            edicion: Some(1),
            ..LECHE
        };
        let respuesta = guardar(&prueba.base, QUIEN_A, pedido).await;
        assert_eq!(respuesta, Guardado::NoExiste, "{pedido:?}");
        assert_eq!(prueba.foto().await, foto, "{pedido:?}");
    }

    // Sin edición es uno nuevo de A, y el de B queda como estaba.
    let mio = Pedido {
        precio: 500,
        ..LECHE
    };
    let respuesta = guardar(&prueba.base, QUIEN_A, mio).await;
    assert_eq!(
        respuesta,
        Guardado::Creado(queda(mio, "7751271021975", 1, 1))
    );
    assert_eq!(
        prueba.productos().await,
        [
            "a|11|7751271021975|Leche Gloria 400 g|unidad|500|1|1",
            "b|11|7751271021975|Leche Gloria 400 g|unidad|450|1|1"
        ]
    );
}

// --- CA-7: lo que cambió ---

/// Lo que responde `productos_desde` a la bodega `bodega`.
async fn bajar(base: &Base, bodega: Uuid, desde: i64) -> (Vec<Producto>, bool) {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura.productos_desde(desde).await.unwrap()
}

fn nombres_y_versiones(productos: &[Producto]) -> Vec<(&str, i64)> {
    productos
        .iter()
        .map(|p| (p.nombre.as_str(), p.version))
        .collect()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_desde_da_solo_lo_posterior_y_en_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    assert_eq!(bajar(base, A, 0).await, (vec![], false));
    let leche = creado(base, QUIEN_A, LECHE).await;
    let pan = creado(base, QUIEN_A, PAN).await;
    let pina = creado(base, QUIEN_A, PINA).await;
    // Las versiones de B son más altas y no se ven desde A.
    for n in 1..=5 {
        creado(base, QUIEN_B, Pedido { id: n, ..PAN }).await;
    }
    assert_eq!(
        bajar(base, A, 0).await,
        (vec![leche, pan.clone(), pina.clone()], false)
    );
    assert_eq!(bajar(base, A, 1).await, (vec![pan, pina.clone()], false));
    assert_eq!(bajar(base, A, 2).await, (vec![pina], false));
    for desde in [3, 4, i64::MAX] {
        assert_eq!(bajar(base, A, desde).await, (vec![], false), "{desde}");
    }

    // Una edición lleva el producto al final, y es lo único nuevo.
    let mas_cara = Pedido {
        precio: 480,
        edicion: Some(1),
        ..LECHE
    };
    guardar(base, QUIEN_A, mas_cara).await;
    let leche = queda(mas_cara, "7751271021975", 4, 2);
    assert_eq!(bajar(base, A, 3).await, (vec![leche], false));
    let (todos, _) = bajar(base, A, 0).await;
    assert_eq!(
        nombres_y_versiones(&todos),
        [
            ("Pan francés", 2),
            ("Piña en almíbar", 3),
            ("Leche Gloria 400 g", 4)
        ]
    );
}

/// Los códigos de 13 cifras de los sembrados dan su número.
fn numeros(productos: &[Producto]) -> BTreeSet<u32> {
    productos
        .iter()
        .map(|p| p.codigo.parse().unwrap())
        .collect()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_van_200_mas_los_que_empaten_con_el_ultimo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    assert_eq!(PAGINA, 200);
    // `(versiones, cuántos van desde 0, hay_mas, cuántos quedan después del último)`.
    let empatados_al_final = "ARRAY(SELECT least(g, 200) FROM generate_series(1, 229) g)
                              || ARRAY[201, 201, 201, 201, 201]::int[]";
    for (versiones, van, hay_mas, quedan) in [
        ("ARRAY(SELECT generate_series(1, 199))", 199, false, 0),
        ("ARRAY(SELECT generate_series(1, 200))", 200, true, 0),
        ("ARRAY(SELECT generate_series(1, 201))", 200, true, 1),
        (empatados_al_final, 229, true, 5),
        ("array_fill(7, ARRAY[450])", 450, true, 0),
    ] {
        prueba.sql("DELETE FROM productos").await;
        prueba.sembrar_versiones(1, versiones).await;
        let (primeros, mas) = bajar(&prueba.base, A, 0).await;
        assert_eq!((primeros.len(), mas), (van, hay_mas), "{versiones}");
        assert!(primeros.is_sorted_by_key(|p| p.version), "{versiones}");
        // Van los de las versiones más bajas, sin saltarse ninguno.
        let van = u32::try_from(van).unwrap();
        assert_eq!(numeros(&primeros), (1..=van).collect(), "{versiones}");

        let ultima = primeros.last().unwrap().version;
        let (resto, mas) = bajar(&prueba.base, A, ultima).await;
        assert_eq!((resto.len(), mas), (quedan, false), "{versiones}");
        let quedan = u32::try_from(quedan).unwrap();
        assert_eq!(
            numeros(&resto),
            (van + 1..=van + quedan).collect(),
            "{versiones}"
        );
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_3000_y_otro_celular_creando_no_falta_ninguno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba
        .sembrar_versiones(1, "ARRAY(SELECT generate_series(1, 3000))")
        .await;
    prueba
        .sql("UPDATE bodegas SET version = 3000 WHERE id = '00000000-0000-0000-0000-00000000000a'")
        .await;
    let base = &prueba.base;

    let mut guardados: BTreeMap<Uuid, i64> = BTreeMap::new();
    let (mut desde, mut creados, mut paginas) = (0, 0_u32, 0_u32);
    loop {
        // Con una escritura abierta, la lectura no espera ni la ve.
        let mut abierta = None;
        if paginas == 1 {
            let mut escritura = base.escribir(A).await.unwrap();
            let datos = DatosProducto {
                id: Uuid::from_u128(0xFFFF),
                codigo: None,
                nombre: &NombreProducto::leer("A medio guardar").unwrap(),
                por_kilo: false,
                precio: precio_de_venta(1).unwrap(),
                edicion: None,
            };
            escritura.guardar_producto(DESDE_OTRO, datos).await.unwrap();
            abierta = Some(escritura);
        }
        let pagina = tokio::time::timeout(Duration::from_secs(10), bajar(base, A, desde));
        let (productos, hay_mas) = pagina.await.expect("la lectura se quedó esperando");
        if let Some(escritura) = abierta {
            assert!(productos.iter().all(|p| p.nombre != "A medio guardar"));
            escritura.confirmar().await.unwrap();
        }
        paginas += 1;
        for producto in &productos {
            assert!(producto.version > desde, "repite lo que ya dio");
            desde = producto.version;
            guardados.insert(producto.id, producto.version);
        }
        // Entre una página y otra, el otro celular crea cuatro, y edita uno que ya se bajó y
        // otro que todavía no.
        if creados < 60 {
            for _ in 0..4 {
                creados += 1;
                let id = 0x1_0000 + u128::from(creados);
                creado(base, DESDE_OTRO, Pedido { id, ..PAN }).await;
            }
            for n in [creados / 4, 3001 - creados / 4] {
                let cambio = Pedido {
                    id: u128::from(n),
                    precio: 500,
                    edicion: Some(1),
                    ..PAN
                };
                let respuesta = guardar(base, DESDE_OTRO, cambio).await;
                assert!(matches!(respuesta, Guardado::Editado(_)), "{respuesta:?}");
            }
        } else if !hay_mas {
            break;
        }
        assert!(paginas < 40, "no termina de bajar");
    }

    let en_la_base: BTreeMap<Uuid, i64> = sqlx::query_as("SELECT id, version FROM productos")
        .fetch_all(&prueba.admin)
        .await
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(en_la_base.len(), 3061);
    let faltan: Vec<_> = en_la_base
        .iter()
        .filter(|(id, version)| guardados.get(id) != Some(version))
        .collect();
    assert!(faltan.is_empty(), "faltan o quedaron viejos: {faltan:?}");
}

// --- CA-8: la bitácora ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cada_cambio_deja_su_fila_con_quien_y_desde_que_celular(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let vendedor = Uuid::from_u128(0xA2);
    prueba
        .sembrar_persona(A, vendedor, "900480319", "vendedor")
        .await;
    let vende = Quien {
        usuario: vendedor,
        ..DESDE_OTRO
    };
    let base = &prueba.base;
    let otro_codigo = Pedido {
        codigo: Some("036000291452"),
        precio: 480,
        ..LECHE
    };
    let otro_nombre = Pedido {
        nombre: "Leche Gloria grande",
        ..otro_codigo
    };
    let al_peso = Pedido {
        por_kilo: true,
        ..otro_nombre
    };
    let todo = Pedido {
        codigo: Some("96385074"),
        nombre: "Queso fresco",
        por_kilo: false,
        precio: 2600,
        ..LECHE
    };
    let sin_codigo = Pedido {
        codigo: None,
        ..todo
    };
    // Cada paso, con las filas que agrega.
    let pasos: [(Quien, Pedido, &[&str]); 8] = [
        (QUIEN_A, LECHE, &["a|a1|d|producto_creado|11|-|450"]),
        (
            vende,
            Pedido {
                precio: 480,
                ..LECHE
            },
            &["a|a2|e|precio_cambiado|11|450|480"],
        ),
        (
            vende,
            otro_codigo,
            &["a|a2|e|codigo_cambiado|11|7751271021975|36000291452"],
        ),
        (QUIEN_A, otro_nombre, &["a|a1|d|nombre_cambiado|11|-|-"]),
        (QUIEN_A, al_peso, &["a|a1|d|forma_de_venta_cambiada|11|0|1"]),
        (
            QUIEN_A,
            otro_nombre,
            &["a|a1|d|forma_de_venta_cambiada|11|1|0"],
        ),
        (
            vende,
            todo,
            &[
                "a|a2|e|codigo_cambiado|11|36000291452|96385074",
                "a|a2|e|forma_de_venta_cambiada|11|0|0",
                "a|a2|e|nombre_cambiado|11|-|-",
                "a|a2|e|precio_cambiado|11|480|2600",
            ],
        ),
        (
            QUIEN_A,
            sin_codigo,
            &["a|a1|d|codigo_cambiado|11|96385074|2000100000014"],
        ),
    ];
    let mut esperadas: Vec<String> = Vec::new();
    for (edicion, (quien, pedido, filas)) in (0..).zip(pasos) {
        let pedido = Pedido {
            edicion: (edicion > 0).then_some(edicion),
            ..pedido
        };
        let respuesta = guardar(base, quien, pedido).await;
        assert!(
            matches!(respuesta, Guardado::Creado(_) | Guardado::Editado(_)),
            "{pedido:?}: {respuesta:?}"
        );
        // En el paso «todo», la forma de venta no cambia: no lleva fila.
        esperadas.extend(
            filas
                .iter()
                .filter(|fila| !fila.ends_with("|0|0"))
                .map(|fila| (*fila).to_owned()),
        );
        esperadas.sort();
        let mut hay = prueba.bitacora().await;
        hay.sort();
        assert_eq!(hay, esperadas, "{pedido:?}");
    }

    // Repetido y rechazados: ninguna fila.
    creado(base, QUIEN_A, PINA).await;
    let antes = prueba.bitacora().await;
    for pedido in [
        Pedido {
            edicion: Some(7),
            ..sin_codigo
        },
        Pedido {
            precio: 1,
            edicion: Some(1),
            ..sin_codigo
        },
        Pedido {
            codigo: PINA.codigo,
            edicion: Some(8),
            ..sin_codigo
        },
        Pedido {
            codigo: Some("2000000000015"),
            edicion: Some(8),
            ..sin_codigo
        },
        Pedido {
            id: 0x99,
            edicion: Some(1),
            ..sin_codigo
        },
    ] {
        guardar(base, QUIEN_A, pedido).await;
        assert_eq!(prueba.bitacora().await, antes, "{pedido:?}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_sin_su_fila_no_se_guarda_el_producto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    creado(&prueba.base, QUIEN_A, LECHE).await;
    prueba
        .sql("ALTER TABLE bitacora ADD CONSTRAINT llena CHECK (false) NOT VALID")
        .await;
    let foto = prueba.foto().await;
    let editada = Pedido {
        precio: 480,
        edicion: Some(1),
        ..LECHE
    };
    for pedido in [PAN, editada] {
        let respuesta = intentar(&prueba.base, QUIEN_A, pedido).await;
        assert!(respuesta.is_err(), "no avisó: {respuesta:?}");
        assert_eq!(prueba.foto().await, foto, "{pedido:?}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_ca_08_sin_confirmar_no_queda_nada_ni_se_gasta_un_codigo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let foto = prueba.foto().await;
    let mut escritura = prueba.base.escribir(A).await.unwrap();
    let datos = DatosProducto {
        id: Uuid::from_u128(PAN.id),
        codigo: None,
        nombre: &NombreProducto::leer(PAN.nombre).unwrap(),
        por_kilo: PAN.por_kilo,
        precio: precio_de_venta(PAN.precio).unwrap(),
        edicion: None,
    };
    let respuesta = escritura.guardar_producto(QUIEN_A, datos).await.unwrap();
    assert_eq!(
        respuesta,
        Guardado::Creado(queda(PAN, "2000100000014", 1, 1))
    );
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
    assert_eq!(
        creado(&prueba.base, QUIEN_A, PAN).await.codigo,
        "2000100000014"
    );
}

// --- CA-9: una bodega nueva ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_una_bodega_recien_registrada_no_tiene_productos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    alta(&prueba.base, A, "Bodega inventada", CELULAR_A, HUELLA_A)
        .await
        .unwrap();
    assert_eq!(bajar(&prueba.base, A, 0).await, (vec![], false));
    assert_eq!(prueba.productos().await, Vec::<String>::new());
    assert_eq!(prueba.contadores(A).await, "0 0");
}
