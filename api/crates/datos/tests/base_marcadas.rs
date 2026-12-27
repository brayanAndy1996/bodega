//! Spec 014: las ventas marcadas, contra PostgreSQL (CA-9 a CA-13). Los montos y las cantidades
//! están escritos a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::panic::{AssertUnwindSafe, catch_unwind};

use comun::celulares::HORA;
use comun::clientes::{CARMEN, fiado};
use comun::hechas::anular;
use comun::productos::{LECHE, PAN, PINA, Pedido, creado, guardar};
use comun::stock::{Cuenta, Llego, corregir, recibir};
use comun::ventas::{
    ARROZ, Cuando, DIA, DeVenta, GASEOSA, Linea, MINUTO, PAPA, YAPE, ahora, efectivo, movido, otro,
    peso, vender, vendida, venta,
};
use comun::{A, B, DESDE_OTRO, Prueba, QUIEN_A, QUIEN_B, preparar, sin_permiso};
use datos::{
    Base, ConOtroPrecio, Contado, DeOtraForma, EnLista, Guardado, LineaVendida,
    MARCADAS_POR_PAGINA, Marcada, Marcadas, Motivo, Movido, PorQue, Quien, Varios, Vendido,
};
use dominio::Dinero;
use dominio::horas::Momento;
use dominio::ventas::Medio;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

fn dinero(centimos: i64) -> Dinero {
    Dinero::centimos(centimos)
}

/// Las marcas de cada venta de A, por versión.
async fn marcas(prueba: &Prueba) -> Vec<String> {
    let ordenadas = "right(v.id::text, 2) || ' ' || ARRAY(SELECT unnest(marcas) ORDER BY 1)::text";
    prueba.de_las_ventas(A, ordenadas).await
}

async fn marcadas(base: &Base, bodega: Uuid, despues_de: Option<Uuid>) -> Option<Marcadas> {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura.ventas_marcadas(despues_de).await.unwrap()
}

/// La primera página.
async fn lista(base: &Base, bodega: Uuid) -> Marcadas {
    marcadas(base, bodega, None).await.unwrap()
}

/// `(venta, nueva)` de cada una, en su orden.
fn cuales(marcadas: &Marcadas) -> Vec<(u128, bool)> {
    let ventas = marcadas.ventas.iter();
    ventas.map(|m| (m.venta.id.as_u128(), m.nueva)).collect()
}

/// Como el servidor: una escritura que se confirma. Da cuántas faltan revisar.
async fn revisar(base: &Base, quien: Quien, hasta: i64) -> i64 {
    let mut escritura = base.escribir(quien.bodega).await.unwrap();
    let nuevas = escritura.revisar_marcadas(hasta).await.unwrap();
    escritura.confirmar().await.unwrap();
    nuevas
}

/// Hecha a esa hora, y llega ahora.
fn hecha<L: Linea>(id: u128, hora: i64, lineas: &[L]) -> DeVenta<L> {
    DeVenta {
        hora,
        ..venta(id, lineas, YAPE)
    }
}

/// Una con otro total: siempre queda marcada.
fn con_otro_total(id: u128) -> DeVenta<LineaVendida> {
    DeVenta {
        total: Some(100),
        ..venta(id, &[otro(150)], YAPE)
    }
}

const TARDE: &str = "{llego_tras_contar}";

// --- CA-9: llegó tras contar ---

/// CO-10 y después un conteo: 2 leches de las 9:00, contadas en 40 a las 10:00 desde otro celular,
/// llegan a las 11:00.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_dos_leches_que_llegan_tras_contar_40(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 42).await;
    let llega = ahora();
    prueba.movido_en(llega - DIA).await;
    let cuenta = Cuenta {
        id: 0x71,
        producto: LECHE.id,
        por_kilo: false,
        habia: 42,
        hay: 40,
        motivo: Motivo::Conteo,
    };
    let Movido::Nuevo(leche) = corregir(base, DESDE_OTRO, cuenta).await else {
        panic!("no se contó");
    };
    let a_las_10 =
        "UPDATE movimientos_stock SET en = en - interval '1 hour' WHERE motivo = 'conteo'";
    prueba.sql(a_las_10).await;

    let pedida = hecha(0x91, llega - 2 * HORA, &[(LECHE.id, 2, 450)]);
    assert_eq!(
        vendida(base, QUIEN_A, &pedida).await,
        [movido(&leche, 38, 4)]
    );
    assert_eq!(marcas(&prueba).await, [format!("91 {TARDE}")]);
    // Repetirla no la cambia, y una de después de contar no se marca.
    let repetida = vender(base, QUIEN_A, &pedida).await;
    assert!(matches!(repetida, Vendido::Repetida { .. }), "{repetida:?}");
    let otra = hecha(0x92, llega - HORA + MINUTO, &[(LECHE.id, 1, 450)]);
    vendida(base, QUIEN_A, &otra).await;
    assert_eq!(
        marcas(&prueba).await,
        [format!("91 {TARDE}"), "92 {}".to_owned()]
    );
}

/// Contado 5 minutos después o menos, no. Un milisegundo más, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_los_5_minutos_al_milisegundo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let conto = ahora() - HORA;
    prueba.movido_en(conto).await;
    let casos = [
        (300_001, TARDE),
        (300_000, "{}"),
        (299_999, "{}"),
        (0, "{}"),
        (-1, "{}"),
        (DIA, TARDE),
    ];
    let mut esperadas = Vec::new();
    for (id, (antes, marca)) in (0x91..).zip(casos) {
        let pedida = hecha(id, conto - antes, &[(LECHE.id, 1, 450)]);
        vendida(&prueba.base, QUIEN_A, &pedida).await;
        esperadas.push(format!("{id:x} {marca}"));
    }
    assert_eq!(marcas(&prueba).await, esperadas);
}

/// La hora de un conteo es la de cuando empezó su pedido, antes de hacer fila: de dos que se cruzan
/// por dos servidores, puede entrar último el que empezó primero. Vale el último en entrar, al vender
/// y en la lista.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_de_dos_conteos_cruzados_vale_el_ultimo_en_entrar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let conteo = ("correccion", Some("conteo"));
    prueba
        .mover(QUIEN_A, LECHE.id, conteo, false, -1)
        .await
        .unwrap();
    let conto = ahora() - HORA;
    prueba.movido_en(conto).await;
    // El último en entrar había empezado un segundo antes.
    prueba
        .sql(
            "UPDATE movimientos_stock SET en = en - interval '1 second'
              WHERE version = (SELECT max(version) FROM movimientos_stock)",
        )
        .await;
    let entre_los_dos = conto - 300_500;
    let una_leche = (LECHE.id, 1, 450);
    for (id, hora, lineas) in [
        (0x91, entre_los_dos, vec![una_leche]),
        (0x92, conto - 301_000, vec![una_leche]),
        (0x93, conto - 301_001, vec![una_leche]),
        (0x94, entre_los_dos, vec![una_leche, (PAN.id, 1, 30)]),
    ] {
        vendida(&prueba.base, QUIEN_A, &hecha(id, hora, &lineas)).await;
    }
    assert_eq!(
        marcas(&prueba).await,
        [
            "91 {}".to_owned(),
            "92 {}".to_owned(),
            format!("93 {TARDE}"),
            format!("94 {TARDE}")
        ]
    );
    // De la 94, solo el pan.
    let vistas = lista(&prueba.base, A).await.ventas;
    let motivos: Vec<_> = vistas.into_iter().map(|m| m.motivos).collect();
    let solo = |que| {
        vec![PorQue::LlegoTrasContar(varios(
            vec![resto(que, false, 1)],
            0,
        ))]
    };
    assert_eq!(motivos, [solo("Pan francés"), solo("Leche Gloria 400 g")]);
}

/// Se compara con la hora que vale, y no con la del celular ni con la calculada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_se_compara_con_la_hora_que_vale(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let conto = ahora() - HORA;
    prueba.movido_en(conto).await;
    for (id, hora, vale, corregida) in [
        // Dos años adelantado, y se hizo antes de contar.
        (0x91, conto + 730 * DIA, conto - 10 * MINUTO, true),
        // Prendido en 1970, y se hizo después.
        (0x92, 0, conto + MINUTO, true),
    ] {
        let pedida = DeVenta {
            cuando: Cuando::Este(Momento {
                hora: vale,
                corregida,
                cierre: None,
            }),
            ..hecha(id, hora, &[(LECHE.id, 1, 450)])
        };
        vendida(&prueba.base, QUIEN_A, &pedida).await;
    }
    assert_eq!(
        marcas(&prueba).await,
        [
            "91 {hora_corregida,llego_tras_contar}",
            "92 {hora_corregida}"
        ]
    );
}

/// Qué cuenta como contar: cada motivo de una corrección, y lo que no es una.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_que_cuenta_como_contar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let mut esperadas = Vec::new();
    for (id, (tipo, motivo, marca)) in (0x91..).zip([
        ("correccion", Some(Motivo::Conteo), TARDE),
        ("correccion", Some(Motivo::SeMalogro), TARDE),
        ("correccion", Some(Motivo::SePerdio), TARDE),
        ("correccion", Some(Motivo::UsoPropio), TARDE),
        ("correccion", Some(Motivo::MalAnotado), TARDE),
        ("correccion", Some(Motivo::PrimerConteo), TARDE),
        ("correccion", Some(Motivo::AlCrear), "{}"),
        ("correccion", Some(Motivo::AlRecibir), "{}"),
        ("correccion", Some(Motivo::CambioDeForma), "{}"),
        ("llegada", None, "{}"),
    ]) {
        // Cada uno con su producto. Sin código: la app les pone uno.
        let producto = Pedido {
            id: 0x1000 + id,
            ..PAN
        };
        creado(base, QUIEN_A, producto).await;
        let fila = (tipo, motivo.map(Motivo::nombre));
        prueba
            .mover(QUIEN_A, producto.id, fila, false, 10)
            .await
            .unwrap();
        let pedida = hecha(id, ahora() - HORA, &[(producto.id, 1, 30)]);
        vendida(base, QUIEN_A, &pedida).await;
        esperadas.push(format!("{id:x} {marca}"));
    }
    assert_eq!(marcas(&prueba).await, esperadas);
}

/// Lo mismo por el camino de verdad: crear contando y recibir uno bajo cero no son contar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_crear_contando_y_recibir_bajo_cero_no_marcan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let contada = Pedido {
        stock: Some(24),
        ..LECHE
    };
    creado(base, QUIEN_A, contada).await;
    creado(base, QUIEN_A, PAN).await;
    let hora = ahora() - HORA;
    vendida(base, QUIEN_A, &hecha(0x91, hora, &[(PAN.id, 3, 30)])).await;
    let llegan = Llego {
        id: 0x71,
        producto: PAN.id,
        por_kilo: false,
        cantidad: 50,
        precio: None,
        compra: None,
    };
    recibir(base, QUIEN_A, llegan).await;
    let motivos = "SELECT motivo FROM movimientos_stock WHERE motivo IS NOT NULL ORDER BY 1";
    assert_eq!(prueba.textos(motivos).await, ["al_crear", "al_recibir"]);
    let las_dos = [(LECHE.id, 1, 450), (PAN.id, 1, 30)];
    vendida(base, QUIEN_A, &hecha(0x92, hora, &las_dos)).await;
    assert_eq!(marcas(&prueba).await, ["91 {}", "92 {}"]);
}

/// «Otro monto», lo que ya no movió stock, otro producto, otra bodega y lo contado después de llegar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_lo_que_no_se_resto_de_lo_contado_no_se_marca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    creado(base, QUIEN_A, PAN).await;
    prueba.con_stock(QUIEN_B, PAN, 24).await;
    // Se contó por unidad, y ahora va por kilo.
    prueba.con_stock(QUIEN_A, GASEOSA, 24).await;
    let al_peso = Pedido {
        por_kilo: true,
        edicion: Some(1),
        ..GASEOSA
    };
    guardar(base, QUIEN_A, al_peso).await;
    let hora = ahora() - HORA;
    vendida(base, QUIEN_A, &hecha(0x91, hora, &[otro(450)])).await;
    vendida(base, QUIEN_A, &hecha(0x92, hora, &[(GASEOSA.id, 1, 300)])).await;
    vendida(base, QUIEN_A, &hecha(0x93, hora, &[(PAN.id, 1, 30)])).await;
    // Contar el pan después de que llegó no la marca, y la siguiente sí.
    let conteo = ("correccion", Some("primer_conteo"));
    prueba
        .mover(QUIEN_A, PAN.id, conteo, false, 24)
        .await
        .unwrap();
    vendida(base, QUIEN_A, &hecha(0x94, hora, &[(PAN.id, 1, 30)])).await;
    assert_eq!(
        marcas(&prueba).await,
        [
            "91 {}".to_owned(),
            "92 {forma_cambiada}".to_owned(),
            "93 {}".to_owned(),
            format!("94 {TARDE}")
        ]
    );
}

/// Contado por unidad, pasó a kilo y volvió: ese conteo vale igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_vale_un_conteo_de_antes_de_cambiar_de_forma_y_volver(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    for (por_kilo, edicion) in [(true, 1), (false, 2)] {
        let otra_forma = Pedido {
            por_kilo,
            edicion: Some(edicion),
            ..LECHE
        };
        let guardado = guardar(base, QUIEN_A, otra_forma).await;
        assert!(matches!(guardado, Guardado::Editado(_)), "{guardado:?}");
    }
    let pedida = hecha(0x91, ahora() - HORA, &[(LECHE.id, 2, 450)]);
    vendida(base, QUIEN_A, &pedida).await;
    assert_eq!(marcas(&prueba).await, [format!("91 {TARDE}")]);
    assert_eq!(
        lista(base, A).await.ventas[0].motivos,
        [PorQue::LlegoTrasContar(varios(
            vec![resto("Leche Gloria 400 g", false, 2)],
            0
        ))]
    );
}

// --- CA-10: la lista ---

fn en_lista(id: u128, hora: i64, (primero, lineas): (&str, i64), total: i64) -> EnLista {
    EnLista {
        id: Uuid::from_u128(id),
        hora,
        primero: primero.to_owned(),
        lineas,
        medio: Medio::YapePlin,
        total: dinero(total),
        anulada: false,
    }
}

fn precio(nombre: &str, por_kilo: bool, cobrado: i64, catalogo: i64) -> ConOtroPrecio {
    ConOtroPrecio {
        nombre: nombre.to_owned(),
        por_kilo,
        cobrado: dinero(cobrado),
        catalogo: dinero(catalogo),
    }
}

fn resto(nombre: &str, por_kilo: bool, cantidad: i64) -> Contado {
    Contado {
        nombre: nombre.to_owned(),
        por_kilo,
        cantidad,
    }
}

fn varios<T>(productos: Vec<T>, mas: i64) -> Varios<T> {
    Varios { productos, mas }
}

/// Una venta con cada marca, una con las seis y una sin ninguna.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_cada_marca_con_su_motivo_y_en_su_orden(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    const ADELANTO: i64 = 730 * DIA;
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    assert_eq!(
        lista(base, A).await,
        Marcadas {
            ventas: vec![],
            nuevas: 0,
            hasta: 0,
            hay_mas: false
        }
    );
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    prueba.con_stock(QUIEN_A, PAPA, 3_000).await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    let al_peso = Pedido {
        por_kilo: true,
        edicion: Some(1),
        ..PAN
    };
    // A queda en la versión 7.
    guardar(base, QUIEN_A, al_peso).await;
    let ahora = ahora();
    let (recien, hace_1_hora) = (ahora - 4 * MINUTO, ahora - HORA);
    let en = |hora, corregida, cierre| {
        Cuando::Este(Momento {
            hora,
            corregida,
            cierre,
        })
    };
    let leche = [(LECHE.id, 1, 450).vendida()];
    let pedidas = [
        hecha(0x90, recien, &leche),
        DeVenta {
            total: Some(100),
            ..hecha(0x91, recien, &leche)
        },
        hecha(
            0x92,
            recien,
            &[(LECHE.id, 2, 50).vendida(), peso(PAPA.id, 1000, 300, 300)],
        ),
        hecha(
            0x93,
            recien,
            &[(PAN.id, 5, 30).vendida(), (LECHE.id, 1, 450).vendida()],
        ),
        DeVenta {
            cuando: en(recien, true, None),
            ..hecha(0x94, recien + ADELANTO, &leche)
        },
        // Tras el cierre, y antes: llegó de un celular al que se le quitó el acceso.
        DeVenta {
            cuando: en(recien, false, Some(hace_1_hora)),
            ..hecha(0x95, recien, &leche)
        },
        DeVenta {
            cuando: en(recien, false, Some(recien + MINUTO)),
            ..hecha(0x96, recien, &leche)
        },
        // De uno al que se le quitó el acceso, 1 segundo después: dentro de la tolerancia se dice
        // «antes».
        DeVenta {
            cuando: en(recien, false, Some(recien - 1000)),
            ..hecha(0x97, recien, &leche)
        },
        hecha(0x98, hace_1_hora, &leche),
        DeVenta {
            total: Some(1),
            cuando: en(hace_1_hora, true, Some(hace_1_hora - HORA)),
            ..hecha(
                0x99,
                hace_1_hora + ADELANTO,
                &[
                    peso(PAPA.id, 1000, 300, 300),
                    (PAN.id, 1, 30).vendida(),
                    (LECHE.id, 2, 450).vendida(),
                ],
            )
        },
    ];
    for pedida in &pedidas {
        vendida(base, QUIEN_A, pedida).await;
    }

    let de_leche = |id, hora, motivo| Marcada {
        venta: en_lista(id, hora, ("Leche Gloria 400 g", 1), 450),
        nueva: true,
        motivos: vec![motivo],
    };
    let pan = || DeOtraForma {
        nombre: "Pan francés".to_owned(),
        por_kilo: false,
    };
    let total = |declarado| PorQue::TotalDistinto {
        declarado: dinero(declarado),
    };
    let tras = |cierre, despues| PorQue::TrasUnCierre { cierre, despues };
    let esperadas = vec![
        Marcada {
            venta: en_lista(0x99, hace_1_hora, ("Papa amarilla", 3), 1230),
            nueva: true,
            motivos: vec![
                tras(hace_1_hora - HORA, true),
                PorQue::HoraCorregida {
                    hora_celular: hace_1_hora + ADELANTO,
                },
                total(1),
                PorQue::PrecioDistinto(varios(vec![precio("Papa amarilla", true, 300, 350)], 0)),
                PorQue::FormaCambiada(varios(vec![pan()], 0)),
                PorQue::LlegoTrasContar(varios(
                    vec![
                        resto("Papa amarilla", true, 1000),
                        resto("Leche Gloria 400 g", false, 2),
                    ],
                    0,
                )),
            ],
        },
        de_leche(
            0x98,
            hace_1_hora,
            PorQue::LlegoTrasContar(varios(vec![resto("Leche Gloria 400 g", false, 1)], 0)),
        ),
        de_leche(0x97, recien, tras(recien - 1000, false)),
        de_leche(0x96, recien, tras(recien + MINUTO, false)),
        de_leche(0x95, recien, tras(hace_1_hora, true)),
        de_leche(
            0x94,
            recien,
            PorQue::HoraCorregida {
                hora_celular: recien + ADELANTO,
            },
        ),
        Marcada {
            venta: en_lista(0x93, recien, ("Pan francés", 2), 600),
            nueva: true,
            motivos: vec![PorQue::FormaCambiada(varios(vec![pan()], 0))],
        },
        Marcada {
            venta: en_lista(0x92, recien, ("Leche Gloria 400 g", 2), 400),
            nueva: true,
            motivos: vec![PorQue::PrecioDistinto(varios(
                vec![
                    precio("Leche Gloria 400 g", false, 50, 450),
                    precio("Papa amarilla", true, 300, 350),
                ],
                0,
            ))],
        },
        de_leche(0x91, recien, total(100)),
    ];
    assert_eq!(
        lista(base, A).await,
        Marcadas {
            ventas: esperadas,
            nuevas: 9,
            hasta: 17,
            hay_mas: false
        }
    );
    // La otra bodega no ve ninguna.
    assert_eq!(cuales(&lista(base, B).await), []);
}

/// `despues` pide que la hora pase del cierre por más de 5 minutos, al milisegundo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_se_hizo_despues_solo_con_mas_de_5_minutos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let cierre = ahora() - DIA;
    // De la última que llegó a la primera, como sale en la lista.
    let casos = [
        (0x95, 300_001, true),
        (0x94, 300_000, false),
        (0x93, 1, false),
        (0x92, 0, false),
        (0x91, -1, false),
    ];
    for (id, pasa, _) in casos.into_iter().rev() {
        let hora = cierre + pasa;
        let pedida = DeVenta {
            cuando: Cuando::Este(Momento {
                hora,
                corregida: false,
                cierre: Some(cierre),
            }),
            ..hecha(id, hora, &[otro(150)])
        };
        vendida(base, QUIEN_A, &pedida).await;
    }
    let vistas: Vec<_> = lista(base, A)
        .await
        .ventas
        .into_iter()
        .map(|m| (m.venta.id.as_u128(), m.motivos))
        .collect();
    let esperadas =
        casos.map(|(id, _, despues)| (id, vec![PorQue::TrasUnCierre { cierre, despues }]));
    assert_eq!(vistas, esperadas);
}

/// Sin repetir, en el orden de las líneas, 3 como máximo; `mas` dice cuántos no salen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_tres_productos_y_cuantos_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let cinco = [PINA, LECHE, GASEOSA, ARROZ, PAN];
    for pedido in cinco {
        prueba.con_stock(QUIEN_A, pedido, 50).await;
    }
    let hora = ahora() - HORA;
    // La piña se repite; la leche va primero a su precio, y después a otro.
    let lineas = [
        (PINA.id, 2, 900),
        (LECHE.id, 1, 450),
        (PINA.id, 3, 900),
        (GASEOSA.id, 1, 250),
        (LECHE.id, 1, 400),
        (ARROZ.id, 1, 500),
        (PAN.id, 4, 20),
    ];
    vendida(base, QUIEN_A, &hecha(0x91, hora, &lineas)).await;
    // Con tres justos no hay más.
    vendida(base, QUIEN_A, &hecha(0x92, hora, &lineas[..4])).await;
    // Todos cambian de forma: ninguno mueve stock.
    for pedido in cinco {
        let al_peso = Pedido {
            por_kilo: true,
            edicion: Some(1),
            ..pedido
        };
        guardar(base, QUIEN_A, al_peso).await;
    }
    vendida(base, QUIEN_A, &hecha(0x93, hora, &lineas)).await;

    let vistas = lista(base, A).await;
    assert_eq!(cuales(&vistas), [(0x93, true), (0x92, true), (0x91, true)]);
    let [ultima, segunda, primera] = &vistas.ventas[..] else {
        panic!("{vistas:?}");
    };
    let forma = |nombre: &str| DeOtraForma {
        nombre: nombre.to_owned(),
        por_kilo: false,
    };
    assert_eq!(
        ultima.motivos,
        [PorQue::FormaCambiada(varios(
            vec![
                forma("Piña en almíbar"),
                forma("Leche Gloria 400 g"),
                forma("Gaseosa inventada 1 L")
            ],
            2
        ))]
    );
    // La leche de la segunda va a su precio.
    assert_eq!(
        segunda.motivos,
        [
            PorQue::PrecioDistinto(varios(
                vec![
                    precio("Piña en almíbar", false, 900, 980),
                    precio("Gaseosa inventada 1 L", false, 250, 300)
                ],
                0
            )),
            PorQue::LlegoTrasContar(varios(
                vec![
                    resto("Piña en almíbar", false, 5),
                    resto("Leche Gloria 400 g", false, 1),
                    resto("Gaseosa inventada 1 L", false, 1)
                ],
                0
            )),
        ]
    );
    let [
        PorQue::PrecioDistinto(precios),
        PorQue::LlegoTrasContar(contados),
    ] = &primera.motivos[..]
    else {
        panic!("{primera:?}");
    };
    // La leche entra por su segunda línea, después de la gaseosa.
    assert_eq!(
        *precios,
        varios(
            vec![
                precio("Piña en almíbar", false, 900, 980),
                precio("Gaseosa inventada 1 L", false, 250, 300),
                precio("Leche Gloria 400 g", false, 400, 450)
            ],
            2
        )
    );
    assert_eq!(
        *contados,
        varios(
            vec![
                resto("Piña en almíbar", false, 5),
                resto("Leche Gloria 400 g", false, 2),
                resto("Gaseosa inventada 1 L", false, 1)
            ],
            2
        )
    );
}

/// La leche va a su precio, a 4.00 y a 4.20: la primera a otro precio da su lugar y lo cobrado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_en_varias_lineas_cuenta_la_primera_con_otro_precio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for pedido in [LECHE, PINA, PAN] {
        creado(base, QUIEN_A, pedido).await;
    }
    let lineas = [
        (LECHE.id, 1, 450),
        (PINA.id, 1, 900),
        (LECHE.id, 1, 400),
        (PAN.id, 1, 20),
        (LECHE.id, 1, 420),
    ];
    vendida(base, QUIEN_A, &venta(0x91, &lineas, YAPE)).await;
    assert_eq!(
        lista(base, A).await.ventas[0].motivos,
        [PorQue::PrecioDistinto(varios(
            vec![
                precio("Piña en almíbar", false, 900, 980),
                precio("Leche Gloria 400 g", false, 400, 450),
                precio("Pan francés", false, 20, 30)
            ],
            0
        ))]
    );
}

/// De una venta con varios, solo se nombra lo que se había contado cuando llegó. Contar otro después,
/// recibir o anularla no lo cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_solo_nombra_lo_contado_antes_de_que_llegara(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    for pedido in [PAN, GASEOSA, PAPA] {
        creado(base, QUIEN_A, pedido).await;
    }
    let lineas = [
        (PAN.id, 1, 30).vendida(),
        (GASEOSA.id, 1, 300).vendida(),
        peso(PAPA.id, 1000, 350, 350),
        (LECHE.id, 2, 450).vendida(),
    ];
    let hora = ahora() - HORA;
    vendida(base, QUIEN_A, &hecha(0x91, hora, &lineas)).await;
    let solo_leche = [PorQue::LlegoTrasContar(varios(
        vec![resto("Leche Gloria 400 g", false, 2)],
        0,
    ))];
    assert_eq!(lista(base, A).await.ventas[0].motivos, solo_leche);
    for (producto, por_kilo) in [(PAN.id, false), (PAPA.id, true), (LECHE.id, false)] {
        let conteo = ("correccion", Some("conteo"));
        prueba
            .mover(QUIEN_A, producto, conteo, por_kilo, 24)
            .await
            .unwrap();
    }
    anular(base, QUIEN_A, 0x91).await;
    let marcada = lista(base, A).await.ventas.remove(0);
    assert_eq!(marcada.motivos, solo_leche);
    assert!(marcada.venta.anulada);
}

/// Los que solo tienen lo que no es contar no se nombran, aunque vayan en una venta marcada por otro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_no_nombra_lo_que_no_se_conto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    let mut lineas = Vec::new();
    for (id, motivo) in (0x1001..).zip([Motivo::AlCrear, Motivo::AlRecibir, Motivo::CambioDeForma])
    {
        creado(base, QUIEN_A, Pedido { id, ..PAN }).await;
        let fila = ("correccion", Some(motivo.nombre()));
        prueba.mover(QUIEN_A, id, fila, false, 10).await.unwrap();
        lineas.push((id, 1, 30));
    }
    lineas.push((LECHE.id, 2, 450));
    vendida(base, QUIEN_A, &hecha(0x91, ahora() - HORA, &lineas)).await;
    let solo_leche = [PorQue::LlegoTrasContar(varios(
        vec![resto("Leche Gloria 400 g", false, 2)],
        0,
    ))];
    assert_eq!(lista(base, A).await.ventas[0].motivos, solo_leche);
}

/// Salen con cualquier medio, también anuladas y ya revisadas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_salen_las_fiadas_las_anuladas_y_las_revisadas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    for (id, pago) in [(0x91, efectivo(2000)), (0x92, fiado(CARMEN))] {
        let pedida = DeVenta {
            pago,
            ..con_otro_total(id)
        };
        vender(base, QUIEN_A, &pedida).await;
    }
    prueba.sembrar_anulacion(QUIEN_A, 0x91).await;
    let vistas = |marcadas: Marcadas| -> Vec<_> {
        let ventas = marcadas.ventas.into_iter();
        ventas
            .map(|m| {
                (
                    m.venta.id.as_u128(),
                    m.venta.medio,
                    m.venta.anulada,
                    m.nueva,
                )
            })
            .collect()
    };
    assert_eq!(
        vistas(lista(base, A).await),
        [
            (0x92, Medio::Fiado, false, true),
            (0x91, Medio::Efectivo, true, true)
        ]
    );
    // El cliente gastó la versión 1; las ventas, la 2 y la 3.
    assert_eq!(revisar(base, QUIEN_A, 2).await, 1);
    let quedan = lista(base, A).await;
    assert_eq!((quedan.nuevas, quedan.hasta), (1, 3));
    assert_eq!(
        vistas(quedan),
        [
            (0x92, Medio::Fiado, false, true),
            (0x91, Medio::Efectivo, true, false)
        ]
    );
}

/// El identificador de la número `n`: no sigue el orden en que llegaron.
fn revuelta(n: i64) -> u128 {
    0x9000 + u128::try_from(n * 37 % 101).unwrap()
}

/// Ventas de `desde` a `hasta`, cada una con otro total, puestas de una vez por `mb_migra`. Cada una
/// gasta una versión. Las horas van al revés de como llegan.
async fn sembrar_marcadas(prueba: &Prueba, desde: i64, hasta: i64) {
    let ids: Vec<String> = (desde..=hasta)
        .map(|n| format!("('{}'::uuid, {n})", Uuid::from_u128(revuelta(n))))
        .collect();
    prueba
        .sql(&format!(
            "WITH nuevas AS (
                 INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                     redondeo, total, total_declarado, hora_celular, reloj_celular,
                                     hora, marcas, version)
                 SELECT b.id, d.id, '{}', '{}', 'yape_plin', 150, 0, 150, 100, h, h, h,
                        '{{total_distinto}}', b.version + d.n - {desde} + 1
                   FROM (VALUES {}) AS d (id, n), bodegas b,
                        LATERAL (SELECT now() - d.n * interval '1 hour' AS h) AS en
                  WHERE b.id = '{A}'
                 RETURNING bodega_id, id, total)
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', total FROM nuevas;
             UPDATE bodegas SET version = version + {hasta} - {desde} + 1 WHERE id = '{A}'",
            QUIEN_A.usuario,
            QUIEN_A.dispositivo,
            ids.join(", ")
        ))
        .await;
}

/// 45 marcadas llegan en 20, 20 y 5, cada una una vez, aunque entre otra en medio.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_45_en_tres_paginas_aunque_entre_otra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    assert_eq!(MARCADAS_POR_PAGINA, 20);
    sembrar_marcadas(&prueba, 1, 45).await;
    let mut vistas = Vec::new();
    let mut despues_de = None;
    // La que entra va en la versión 46, y las páginas siguientes ya la cuentan.
    for (cuantas, nuevas, hasta, hay_mas) in
        [(20, 45, 45, true), (20, 46, 46, true), (5, 46, 46, false)]
    {
        let pagina = marcadas(base, A, despues_de).await.unwrap();
        assert_eq!(
            (
                pagina.ventas.len(),
                pagina.nuevas,
                pagina.hasta,
                pagina.hay_mas
            ),
            (cuantas, nuevas, hasta, hay_mas)
        );
        vistas.extend(cuales(&pagina));
        despues_de = pagina.ventas.last().map(|m| m.venta.id);
        if vistas.len() == 20 {
            vendida(base, QUIEN_A, &con_otro_total(0x91)).await;
        }
    }
    let esperadas: Vec<_> = (1..=45).rev().map(|n| (revuelta(n), true)).collect();
    assert_eq!(vistas, esperadas);
    // Después de la última no hay nada, y la que entró va primero.
    let nada = marcadas(base, A, despues_de).await.unwrap();
    assert_eq!((nada.ventas, nada.hay_mas), (vec![], false));
    assert_eq!((nada.nuevas, nada.hasta), (46, 46));
    assert_eq!(cuales(&lista(base, A).await)[0], (0x91, true));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_con_20_justas_no_hay_mas_y_con_21_si(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for (desde, hasta, hay_mas) in [(1, 20, false), (21, 21, true)] {
        sembrar_marcadas(&prueba, desde, hasta).await;
        let pagina = lista(base, A).await;
        assert_eq!((pagina.ventas.len(), pagina.hay_mas), (20, hay_mas));
    }
}

/// CA-12: después de una ajena o de una que no existe no hay lista. Después de una propia sin marca,
/// sí: las que llegaron antes que ella.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_despues_de_una_venta_que_la_bodega_no_tiene_es_none(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    vender(base, QUIEN_A, &con_otro_total(0x91)).await;
    vender(base, QUIEN_A, &venta(0x92, &[otro(150)], YAPE)).await;
    vender(base, QUIEN_A, &con_otro_total(0x93)).await;
    vender(base, QUIEN_B, &con_otro_total(0x94)).await;
    let id = |venta| Some(Uuid::from_u128(venta));
    assert_eq!(marcadas(base, A, id(0x94)).await, None);
    assert_eq!(marcadas(base, A, id(0x99)).await, None);
    assert_eq!(marcadas(base, B, id(0x91)).await, None);
    let tras_la_buena = marcadas(base, A, id(0x92)).await.unwrap();
    assert_eq!(cuales(&tras_la_buena), [(0x91, true)]);
    assert_eq!((tras_la_buena.nuevas, tras_la_buena.hasta), (2, 3));
    assert_eq!(cuales(&lista(base, B).await), [(0x94, true)]);
}

// --- CA-11: revisar ---

async fn revisadas_hasta(prueba: &Prueba) -> Vec<String> {
    let consulta = "SELECT right(id::text, 1) || ' ' || revisadas_hasta FROM bodegas ORDER BY 1";
    prueba.textos(consulta).await
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_revisar_hasta_la_que_vio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    for id in [0x91, 0x92, 0x93] {
        vender(base, QUIEN_A, &con_otro_total(id)).await;
        vender(base, QUIEN_B, &con_otro_total(id)).await;
    }
    let vio = lista(base, A).await;
    assert_eq!((vio.nuevas, vio.hasta), (3, 3));
    // Llega otra antes de tocar: es la única que queda.
    vender(base, QUIEN_A, &con_otro_total(0x94)).await;
    assert_eq!(revisar(base, QUIEN_A, vio.hasta).await, 1);
    let queda = lista(base, A).await;
    assert_eq!(
        cuales(&queda),
        [(0x94, true), (0x93, false), (0x92, false), (0x91, false)]
    );
    assert_eq!((queda.nuevas, queda.hasta), (1, 4));

    // Repetirlo, o enviar uno menor, no cambia nada.
    for hasta in [vio.hasta, 1, 0] {
        assert_eq!(revisar(base, QUIEN_A, hasta).await, 1, "{hasta}");
        assert_eq!(lista(base, A).await, queda, "{hasta}");
    }
    assert_eq!(revisar(base, QUIEN_A, queda.hasta).await, 0);
    assert_eq!(revisar(base, QUIEN_A, 1).await, 0);
    assert_eq!(lista(base, A).await.nuevas, 0);
    // Lo de B sigue sin revisar.
    assert_eq!(revisadas_hasta(&prueba).await, ["a 4", "b 0"]);
    assert_eq!(lista(base, B).await.nuevas, 3);
}

/// Uno enorme no esconde la siguiente, ni la que sigue a esa.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_uno_enorme_no_esconde_la_siguiente(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    vender(base, QUIEN_A, &con_otro_total(0x91)).await;
    for (id, enorme) in [
        (0x92, 9_000_000_000_000_000_000),
        (0x93, i64::MAX),
        (0x94, 1_000),
    ] {
        assert_eq!(revisar(base, QUIEN_A, enorme).await, 0, "{enorme}");
        let paso = "SELECT (revisadas_hasta <= version)::text FROM bodegas ORDER BY id LIMIT 1";
        assert_eq!(prueba.texto(paso).await, "true", "{enorme}");
        vender(base, QUIEN_A, &con_otro_total(id)).await;
        let queda = lista(base, A).await;
        assert_eq!(queda.nuevas, 1, "{enorme}");
        assert_eq!(cuales(&queda)[0], (id, true), "{enorme}");
    }
}

/// Sin ninguna marcada también se puede, y sin confirmar no queda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_sin_marcadas_y_sin_confirmar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    assert_eq!(revisar(base, QUIEN_A, 0).await, 0);
    vender(base, QUIEN_A, &con_otro_total(0x91)).await;
    let foto = prueba.foto().await;
    let mut escritura = base.escribir(A).await.unwrap();
    let hasta = lista(base, A).await.hasta;
    assert_eq!(escritura.revisar_marcadas(hasta).await.unwrap(), 0);
    drop(escritura);
    assert_eq!(lista(base, A).await.nuevas, 1);
    assert_eq!(prueba.foto().await, foto);
}

// --- CA-13: lo que impide la base, y «Siempre cuadra» ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_la_base_rechaza_marcas_y_cierres_que_no_van(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let guardar = |marcas: &'static str, cierre: &'static str| {
        let tienda = prueba.tienda.clone();
        async move {
            let mut tx = tienda.begin().await.unwrap();
            let orden = format!(
                "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                     redondeo, total, total_declarado, hora_celular,
                                     reloj_celular, hora, marcas, cierre, version)
                 VALUES ('{A}', gen_random_uuid(), '{}', '{}', 'yape_plin', 150, 0, 150, 150,
                         now(), now(), now(), '{marcas}', {cierre}, 1)",
                QUIEN_A.usuario, QUIEN_A.dispositivo
            );
            let fijar = format!("SELECT set_config('app.bodega_id', '{A}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
            // Se deshace al soltarla: solo importa si la base la acepta.
            let resultado = sqlx::raw_sql(AssertSqlSafe(orden)).execute(&mut *tx).await;
            match resultado {
                Ok(_) => "entra".to_owned(),
                Err(sqlx::Error::Database(e)) => e.constraint().unwrap_or_default().to_owned(),
                Err(otro) => panic!("{otro}"),
            }
        }
    };
    let (marcas_check, cierre_check) = ("ventas_marcas_check", "ventas_cierre_check");
    for (marcas, cierre, dice) in [
        ("{}", "NULL", "entra"),
        ("{total_distinto}", "NULL", "entra"),
        ("{precio_distinto}", "NULL", "entra"),
        ("{forma_cambiada}", "NULL", "entra"),
        ("{hora_corregida}", "NULL", "entra"),
        ("{llego_tras_contar}", "NULL", "entra"),
        ("{tras_un_cierre}", "now()", "entra"),
        ("{hora_corregida,tras_un_cierre}", "now()", "entra"),
        ("{otra}", "NULL", marcas_check),
        ("{total_distinto,otra}", "NULL", marcas_check),
        ("{TRAS_UN_CIERRE}", "NULL", marcas_check),
        ("{tras_un_cierre}", "NULL", cierre_check),
        ("{}", "now()", cierre_check),
        ("{llego_tras_contar}", "now()", cierre_check),
    ] {
        assert_eq!(guardar(marcas, cierre).await, dice, "{marcas} {cierre}");
    }
    let mira = sqlx::query("SELECT creada_en, cerrada_en FROM sesiones")
        .fetch_all(&prueba.tienda)
        .await;
    assert!(sin_permiso(mira));
}

/// Lo que dice el fallo de `hacer`, o `None` si no falla.
fn fallo_de(hacer: impl FnOnce()) -> Option<String> {
    let fallo = catch_unwind(AssertUnwindSafe(hacer)).err()?;
    let texto = fallo.downcast_ref::<String>().cloned();
    texto.or_else(|| fallo.downcast_ref::<&str>().map(|t| (*t).to_owned()))
}

/// Con las dos marcas nuevas, un descuadre hace fallar cualquier prueba al soltar `Prueba`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_un_descuadre_de_las_marcas_nuevas_hace_fallar_la_prueba(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    // La 91 es de antes de contar y va marcada; la 92, de justo 5 minutos antes, y no.
    for id in [0x91, 0x92] {
        prueba
            .sembrar_venta(QUIEN_A, Some(id), &[(LECHE.id, 2, 450)])
            .await;
    }
    // Contar después de que llegaron no marca ninguna.
    let conteo = ("correccion", Some("conteo"));
    prueba
        .mover(QUIEN_A, LECHE.id, conteo, false, 1)
        .await
        .unwrap();
    let de = |id: u8| format!("id = '00000000-0000-0000-0000-0000000000{id:x}'");
    let poner = |id: u8, hace: &str, marcas: &str| {
        format!(
            "UPDATE ventas SET marcas = '{marcas}', hora = h, hora_celular = h, reloj_celular = h
               FROM (SELECT en - interval '{hace}' AS h FROM movimientos_stock
                      WHERE motivo = 'primer_conteo') AS c
              WHERE {}",
            de(id)
        )
    };
    let bien = [
        poner(0x91, "300.001 seconds", TARDE),
        poner(0x92, "300 seconds", "{}"),
    ]
    .join(";");
    // La base impide un cierre sin su marca: para probar la comprobación hay que quitar la regla.
    prueba
        .sql("ALTER TABLE ventas DROP CONSTRAINT ventas_cierre_check")
        .await;
    prueba.sql(&bien).await;
    assert_eq!(fallo_de(|| drop(preparar(conexion.clone()))), None);

    let cierre = |id: u8, marcas: &str, cierre: &str| {
        format!(
            "UPDATE ventas SET marcas = '{marcas}', cierre = {cierre} WHERE {}",
            de(id)
        )
    };
    for (caso, cambiar, dice) in [
        (
            "llegó tras contar, sin su marca",
            poner(0x91, "300.001 seconds", "{}"),
            "a|91: lleva las marcas {} y le tocan {llego_tras_contar}",
        ),
        (
            "la marca, con 5 minutos justos",
            poner(0x92, "300 seconds", TARDE),
            "a|92: lleva las marcas {llego_tras_contar} y le tocan {}",
        ),
        (
            "la marca, si solo contaron después de que llegó",
            "UPDATE movimientos_stock SET version = 90, motivo = 'conteo'
              WHERE motivo = 'primer_conteo'"
                .to_owned(),
            "a|91: lleva las marcas {llego_tras_contar} y le tocan {}",
        ),
        (
            "la marca, si fue al recibir",
            "UPDATE movimientos_stock SET motivo = 'al_recibir' WHERE motivo = 'primer_conteo'"
                .to_owned(),
            "a|91: lleva las marcas {llego_tras_contar} y le tocan {}",
        ),
        (
            "tras un cierre, sin cierre",
            cierre(0x92, "{tras_un_cierre}", "NULL"),
            "a|92: lleva las marcas {tras_un_cierre} y le tocan {}",
        ),
        (
            "un cierre, sin su marca",
            cierre(0x92, "{}", "now()"),
            "a|92: lleva las marcas {} y le tocan {tras_un_cierre}",
        ),
    ] {
        prueba.sql(&cambiar).await;
        let otra = preparar(conexion.clone());
        let fallo = fallo_de(|| drop(otra)).unwrap_or_else(|| panic!("no falló: {caso}"));
        assert!(
            fallo.contains(&format!("las ventas no cuadran: {dice}")),
            "{caso}: {fallo}"
        );
        // Como estaba: la venta nunca es la primera versión, así que el primer conteo es la 2.
        prueba
            .sql(
                "UPDATE movimientos_stock SET motivo = 'primer_conteo', version = 2
                  WHERE cambio = 24;
                 UPDATE ventas SET cierre = NULL",
            )
            .await;
        prueba.sql(&bien).await;
        let otra = preparar(conexion.clone());
        assert_eq!(fallo_de(|| drop(otra)), None, "{caso}");
    }
}
