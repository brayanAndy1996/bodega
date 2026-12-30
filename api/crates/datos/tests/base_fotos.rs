//! Spec 019: la foto de cada producto en la base, que solo guarda su identificador (CA-1, CA-4 a CA-6 y
//! CA-12). Las fotos de partida se siembran con `mb_migra`: así ninguna prueba depende de la función que
//! prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::productos::{LECHE, PAN, PINA, Pedido, bajar, creado, guardar};
use comun::stock::{Llego, recibir};
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar, sin_permiso};
use datos::{Base, ConFoto, Guardado, MIGRADOR, Producto};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const X: Uuid = Uuid::from_u128(0xF1);
const Y: Uuid = Uuid::from_u128(0xF2);
const Z: Uuid = Uuid::from_u128(0xF3);

fn id(pedido: Pedido) -> Uuid {
    Uuid::from_u128(pedido.id)
}

/// Como el servidor: una escritura por pedido, que solo se confirma si cambió algo.
async fn intentar_poner(
    base: &Base,
    bodega: Uuid,
    producto: Uuid,
    foto: Uuid,
    antes: Option<Uuid>,
) -> Result<ConFoto, datos::Error> {
    let mut escritura = base.escribir(bodega).await?;
    let quedo = escritura.poner_foto(producto, foto, antes).await?;
    if matches!(quedo, ConFoto::Lista(_)) {
        escritura.confirmar().await?;
    }
    Ok(quedo)
}

async fn poner(
    base: &Base,
    bodega: Uuid,
    producto: Uuid,
    foto: Uuid,
    antes: Option<Uuid>,
) -> ConFoto {
    intentar_poner(base, bodega, producto, foto, antes)
        .await
        .unwrap()
}

async fn quitar(base: &Base, bodega: Uuid, producto: Uuid, foto: Uuid) -> ConFoto {
    let mut escritura = base.escribir(bodega).await.unwrap();
    let quedo = escritura.quitar_foto(producto, foto).await.unwrap();
    if matches!(quedo, ConFoto::Lista(_)) {
        escritura.confirmar().await.unwrap();
    }
    quedo
}

async fn hay(base: &Base, bodega: Uuid, foto: Uuid) -> bool {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura.hay_foto(foto).await.unwrap()
}

/// Lo que responde `fotos_en_uso`, con las fotos en orden. Se suelta sin confirmar.
async fn en_uso(base: &Base, bodega: Uuid, producto: Uuid) -> (Option<Producto>, Vec<Uuid>) {
    let mut escritura = base.escribir(bodega).await.unwrap();
    let (producto, mut fotos) = escritura.fotos_en_uso(producto).await.unwrap();
    fotos.sort_unstable();
    (producto, fotos)
}

/// El producto con esa foto y una versión más. `edicion` no se mueve.
fn con_foto(antes: &Producto, foto: Option<Uuid>) -> Producto {
    Producto {
        foto,
        version: antes.version + 1,
        ..antes.clone()
    }
}

impl Prueba {
    /// Una foto puesta por `mb_migra`, sin subir ninguna versión.
    async fn sembrar_foto(&self, bodega: Uuid, producto: Uuid, foto: Uuid) {
        self.sql(&format!(
            "UPDATE productos SET foto = '{foto}' WHERE bodega_id = '{bodega}' AND id = '{producto}'"
        ))
        .await;
    }

    /// `bodega|producto|foto|versión|edición`, con el final de cada identificador, y la versión de
    /// cada bodega.
    async fn fotos(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(id::text, 2),
                              coalesce(right(foto::text, 2), '-'), version, edicion)
               FROM productos
             UNION ALL SELECT concat_ws('|', 'version', right(id::text, 1), version) FROM bodegas
              ORDER BY 1",
        )
        .await
    }
}

/// Lo que llega: poner una, con lo que se veía antes, o quitarla.
#[derive(Clone, Copy, Debug)]
enum Llega {
    Poner(Uuid, Option<Uuid>),
    Quitar(Uuid),
}

#[derive(Clone, Copy, Debug)]
enum Queda {
    /// Con esa foto: 200 y una versión más.
    Lista(Option<Uuid>),
    /// Igual que antes: 200 y nada cambia.
    Igual,
    /// Igual que antes: 409 con el producto de ahora.
    Cambiada,
}

/// CA-1 y CA-4: «Poner y quitar», fila por fila. Poner o quitar sube `version` y no `edicion`, y no se
/// anota en la bitácora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_poner_y_quitar_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    creado(base, QUIEN_A, PAN).await;
    creado(base, QUIEN_B, LECHE).await;
    // Un vecino y otro producto con su foto: nadie los toca.
    prueba.sembrar_foto(A, id(PAN), Uuid::from_u128(0xF8)).await;
    prueba
        .sembrar_foto(B, id(LECHE), Uuid::from_u128(0xF9))
        .await;
    let bitacora = prueba.bitacora().await;

    use Llega::{Poner, Quitar};
    use Queda::{Cambiada, Igual, Lista};
    for (tiene, llega, queda) in [
        (None, Poner(X, None), Lista(Some(X))),
        (Some(X), Poner(X, None), Igual),
        (Some(X), Poner(X, Some(X)), Igual),
        (Some(X), Poner(X, Some(Z)), Igual),
        (Some(X), Poner(Y, Some(X)), Lista(Some(Y))),
        (Some(Y), Poner(X, Some(Z)), Cambiada),
        (Some(Y), Poner(X, Some(X)), Cambiada),
        (Some(Y), Poner(X, None), Cambiada),
        (None, Poner(Y, Some(X)), Cambiada),
        (None, Poner(X, Some(X)), Cambiada),
        (Some(X), Quitar(X), Lista(None)),
        (None, Quitar(X), Igual),
        (Some(Y), Quitar(X), Cambiada),
    ] {
        let fila = format!("tiene {tiene:?}, llega {llega:?}");
        prueba
            .sql(&format!(
                "UPDATE productos SET foto = NULL WHERE bodega_id = '{A}' AND id = '{}'",
                id(LECHE)
            ))
            .await;
        if let Some(foto) = tiene {
            prueba.sembrar_foto(A, id(LECHE), foto).await;
        }
        let de_antes = bajar(base, A, 0).await.0;
        let leche = de_antes.iter().find(|p| p.id == id(LECHE)).unwrap();
        let subio: i64 = prueba.contadores(A).await.split(' ').collect::<Vec<_>>()[0]
            .parse()
            .unwrap();
        let guardado = prueba.fotos().await;

        let responde = match llega {
            Poner(foto, antes) => poner(base, A, id(LECHE), foto, antes).await,
            Quitar(foto) => quitar(base, A, id(LECHE), foto).await,
        };

        match queda {
            Lista(foto) => {
                let nuevo = Producto {
                    version: subio + 1,
                    ..con_foto(leche, foto)
                };
                assert_eq!(responde, ConFoto::Lista(nuevo.clone()), "{fila}");
                // Los otros celulares lo reciben; el resto quedó como estaba.
                let nuevos = bajar(base, A, subio).await;
                assert_eq!(nuevos, (vec![nuevo.clone()], false), "{fila}");
                let cambiaron: Vec<String> = prueba
                    .fotos()
                    .await
                    .into_iter()
                    .filter(|f| !guardado.contains(f))
                    .collect();
                let foto = foto.map_or("-".to_owned(), |f| f.to_string().split_off(34));
                assert_eq!(
                    cambiaron,
                    [
                        format!("a|11|{foto}|{}|{}", nuevo.version, leche.edicion),
                        format!("version|a|{}", subio + 1)
                    ],
                    "{fila}"
                );
            }
            Igual => assert_eq!(responde, ConFoto::Igual(leche.clone()), "{fila}"),
            Cambiada => assert_eq!(responde, ConFoto::Cambiada(leche.clone()), "{fila}"),
        }
        if !matches!(queda, Lista(_)) {
            assert_eq!(prueba.fotos().await, guardado, "{fila}");
        }
    }
    assert_eq!(prueba.bitacora().await, bitacora);
}

/// CA-6: el producto de otra bodega y uno que no existe son lo mismo, y no cambian nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_el_producto_de_otra_bodega_no_existe(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    creado(base, QUIEN_B, PAN).await;
    prueba.sembrar_foto(B, id(PAN), X).await;
    let guardado = prueba.fotos().await;

    for producto in [id(PAN), Uuid::from_u128(0x99)] {
        for antes in [None, Some(X)] {
            let puesta = poner(base, A, producto, Y, antes).await;
            assert_eq!(puesta, ConFoto::NoExiste, "{antes:?}");
        }
        assert_eq!(poner(base, A, producto, X, None).await, ConFoto::NoExiste);
        assert_eq!(quitar(base, A, producto, X).await, ConFoto::NoExiste);
        assert_eq!(en_uso(base, A, producto).await, (None, vec![]));
    }
    assert_eq!(prueba.fotos().await, guardado);
}

/// CA-6: solo cuenta la que un producto de esa bodega tiene ahora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_solo_hay_la_foto_que_un_producto_de_la_bodega_tiene_ahora(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    let leche = id(LECHE);
    creado(base, QUIEN_A, LECHE).await;
    creado(base, QUIEN_B, LECHE).await;
    assert!(!hay(base, A, X).await, "todavía nadie la tiene");

    prueba.sembrar_foto(A, leche, X).await;
    assert!(hay(base, A, X).await);
    assert!(!hay(base, B, X).await, "es de otra bodega");
    // Ni el identificador del producto ni el de la bodega son una foto.
    assert!(!hay(base, A, leche).await);
    assert!(!hay(base, A, A).await);

    prueba.sembrar_foto(A, leche, Y).await;
    assert!(!hay(base, A, X).await, "ya es otra");
    assert!(hay(base, A, Y).await);

    prueba.sql("UPDATE productos SET foto = NULL").await;
    assert!(!hay(base, A, Y).await, "ya no tiene");
}

/// Lo que limpia la carpeta borra todo lo demás: tienen que estar todas las de la bodega, sin páginas,
/// y ninguna de otra. Pedirlas no cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_fotos_en_uso_da_las_3000_de_la_bodega_y_ninguna_de_otra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    let sin_foto = creado(base, QUIEN_A, LECHE).await;
    creado(base, QUIEN_B, LECHE).await;
    prueba.sembrar_foto(B, id(LECHE), X).await;
    assert_eq!(
        en_uso(base, A, id(LECHE)).await,
        (Some(sin_foto.clone()), vec![])
    );
    // Del producto 1001 al 4000, cada uno con la foto 100 000 más allá.
    prueba
        .sql(&format!(
            "INSERT INTO productos
                 (bodega_id, id, nombre, se_vende_por, precio, codigo, version, foto)
             SELECT '{A}', lpad(to_hex(n), 32, '0')::uuid, 'Producto ' || n, 'unidad', 380,
                    lpad(n::text, 13, '0'), n, lpad(to_hex(100000 + n), 32, '0')::uuid
               FROM generate_series(1001, 4000) n;
             UPDATE bodegas SET version = 4000 WHERE id = '{A}'"
        ))
        .await;
    let guardado = prueba.fotos().await;
    let todas: Vec<Uuid> = (101_001..=104_000).map(Uuid::from_u128).collect();
    assert_eq!(todas.len(), 3000);

    assert_eq!(
        en_uso(base, A, id(LECHE)).await,
        (Some(sin_foto), todas.clone())
    );
    let (con, fotos) = en_uso(base, A, Uuid::from_u128(1001)).await;
    assert_eq!(con.unwrap().foto, Some(Uuid::from_u128(101_001)));
    assert_eq!(fotos, todas);
    assert_eq!(en_uso(base, A, Uuid::from_u128(0x99)).await, (None, todas));
    assert_eq!(prueba.fotos().await, guardado);
}

/// CA-8: si no se sabe si la anterior entró, `fotos_en_uso` espera el candado y ya lo sabe: así no se
/// borra el archivo de una foto que se estaba confirmando.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_fotos_en_uso_espera_a_la_que_se_estaba_confirmando(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let leche = id(LECHE);
    creado(&prueba.base, QUIEN_A, LECHE).await;
    prueba.sembrar_foto(A, leche, X).await;

    for (confirma, quedan) in [(false, X), (true, Y)] {
        let ancha = prueba.base_ancha(2);
        let mut a_medias = ancha.escribir(A).await.unwrap();
        let puesta = a_medias.poner_foto(leche, Y, Some(X)).await.unwrap();
        assert!(matches!(puesta, ConFoto::Lista(_)), "{puesta:?}");
        let otra = ancha.clone();
        let tarea = tokio::spawn(async move { en_uso(&otra, A, leche).await });
        // La detiene la escritura a medias, que es de la tienda.
        prueba.hasta_que_espere_a("mb_tienda", &tarea, 1).await;
        assert!(!tarea.is_finished(), "no esperó a la que se confirmaba");
        if confirma {
            a_medias.confirmar().await.unwrap();
        } else {
            drop(a_medias);
        }
        let (producto, fotos) = tarea.await.unwrap();
        assert_eq!(producto.unwrap().foto, Some(quedan));
        assert_eq!(fotos, [quedan]);
    }
}

/// CA-5: dos celulares ponen fotos distintas a la vez, cien veces: una entra, y la otra recibe el
/// producto de ahora. Repetida con ese `antes`, entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_dos_fotos_a_la_vez_cien_veces(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let leche = id(LECHE);
    let mut ahora = creado(&prueba.base, QUIEN_A, LECHE).await;
    for ronda in 0..100_u128 {
        let nuevas = [0x1000 + 2 * ronda, 0x1001 + 2 * ronda].map(Uuid::from_u128);
        let antes = ahora.foto;
        let respuestas = a_la_vez(&prueba, A, nuevas.to_vec(), |base, foto| async move {
            poner(&base, A, leche, foto, antes).await
        })
        .await;
        let (entro, choco, perdio) = match <[ConFoto; 2]>::try_from(respuestas).unwrap() {
            [ConFoto::Lista(entro), ConFoto::Cambiada(choco)] => (entro, choco, nuevas[1]),
            [ConFoto::Cambiada(choco), ConFoto::Lista(entro)] => (entro, choco, nuevas[0]),
            otras => panic!("ronda {ronda}: {otras:?}"),
        };
        let gano = nuevas.into_iter().find(|foto| *foto != perdio);
        assert_eq!(entro, con_foto(&ahora, gano), "ronda {ronda}");
        assert_eq!(choco, entro, "ronda {ronda}");

        let segunda = poner(&prueba.base, A, leche, perdio, choco.foto).await;
        ahora = con_foto(&entro, Some(perdio));
        assert_eq!(segunda, ConFoto::Lista(ahora.clone()), "ronda {ronda}");
    }
    assert_eq!(ahora.edicion, 1);
    assert_eq!(bajar(&prueba.base, A, 0).await, (vec![ahora], false));
}

/// CA-4: el mismo pedido dos veces a la vez: entra una vez, y la otra ya lo encuentra así.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_la_misma_foto_dos_veces_a_la_vez_entra_una(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let leche = id(LECHE);
    let nueva = creado(&prueba.base, QUIEN_A, LECHE).await;
    let respuestas = en_ese_orden(&prueba, A, [(), ()], |base, ()| async move {
        poner(&base, A, leche, X, None).await
    })
    .await;
    let queda = con_foto(&nueva, Some(X));
    assert_eq!(
        respuestas,
        [ConFoto::Lista(queda.clone()), ConFoto::Igual(queda.clone())]
    );
    assert_eq!(bajar(&prueba.base, A, 0).await, (vec![queda], false));
}

/// CA-5: uno la cambia y otro la quita a la vez, en los dos órdenes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_cambiarla_y_quitarla_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let leche = id(LECHE);
    let hacer = |base: Base, pone: bool| async move {
        if pone {
            poner(&base, A, leche, Y, Some(X)).await
        } else {
            quitar(&base, A, leche, X).await
        }
    };
    let nueva = creado(&prueba.base, QUIEN_A, LECHE).await;
    prueba.sembrar_foto(A, leche, X).await;
    let respuestas = en_ese_orden(&prueba, A, [true, false], hacer).await;
    let puesta = con_foto(&nueva, Some(Y));
    assert_eq!(
        respuestas,
        [
            ConFoto::Lista(puesta.clone()),
            ConFoto::Cambiada(puesta.clone())
        ]
    );

    prueba.sembrar_foto(A, leche, X).await;
    let respuestas = en_ese_orden(&prueba, A, [false, true], hacer).await;
    let quitada = con_foto(&puesta, None);
    assert_eq!(
        respuestas,
        [ConFoto::Lista(quitada.clone()), ConFoto::Cambiada(quitada)]
    );
}

/// Usar la foto de otro producto: si los dos la tuvieran, al cambiar uno se borraría la del otro. En la
/// misma bodega la base no lo deja; en otra bodega es otra foto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_la_foto_de_otro_producto_de_la_bodega_no_se_acepta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    creado(base, QUIEN_A, PAN).await;
    let de_b = creado(base, QUIEN_B, PAN).await;
    prueba.sembrar_foto(A, id(LECHE), X).await;
    let guardado = prueba.fotos().await;

    match intentar_poner(base, A, id(PAN), X, None).await {
        Err(datos::Error::Database(fallo)) => {
            assert_eq!(fallo.constraint(), Some("productos_foto"));
        }
        otro => panic!("dos productos con la misma foto: {otro:?}"),
    }
    assert_eq!(prueba.fotos().await, guardado);

    let en_b = poner(base, B, id(PAN), X, None).await;
    assert_eq!(en_b, ConFoto::Lista(con_foto(&de_b, Some(X))));
    assert!(hay(base, A, X).await && hay(base, B, X).await);
}

/// Si la foto es de otro producto y además `antes` ya no es la que hay, gana el 409: va el producto de ahora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_si_antes_no_coincide_gana_a_la_foto_de_otro_producto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    let pan = creado(base, QUIEN_A, PAN).await;
    prueba.sembrar_foto(A, id(LECHE), X).await;
    // El pan sin foto, y después con una que no es la de `antes`.
    for (tiene, antes) in [(None, Some(Z)), (Some(Y), Some(Z)), (Some(Y), None)] {
        if let Some(foto) = tiene {
            prueba.sembrar_foto(A, id(PAN), foto).await;
        }
        let ahora = Producto {
            foto: tiene,
            ..pan.clone()
        };
        let guardado = prueba.fotos().await;
        let responde = poner(base, A, id(PAN), X, antes).await;
        assert_eq!(responde, ConFoto::Cambiada(ahora), "{tiene:?} {antes:?}");
        assert_eq!(prueba.fotos().await, guardado);
    }
}

/// CA-1: como la foto no sube `edicion`, no choca con quien estaba editando el precio, ni al revés.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_poner_la_foto_no_choca_con_quien_edita(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    let nueva = creado(base, QUIEN_A, LECHE).await;
    // Los dos vieron la edición 1 y ninguna foto.
    let puesta = poner(base, A, id(LECHE), X, None).await;
    assert_eq!(puesta, ConFoto::Lista(con_foto(&nueva, Some(X))));
    let caro = Pedido {
        precio: 480,
        edicion: Some(1),
        ..LECHE
    };
    let editado = Producto {
        precio: 480,
        version: nueva.version + 2,
        edicion: 2,
        foto: Some(X),
        ..nueva
    };
    assert_eq!(
        guardar(base, QUIEN_A, caro).await,
        Guardado::Editado(editado.clone())
    );
    let otra = poner(base, A, id(LECHE), Y, Some(X)).await;
    assert_eq!(otra, ConFoto::Lista(con_foto(&editado, Some(Y))));
}

/// CA-12: ni guardar el producto, que es lo que hace una app anterior sin saber de fotos, ni recibir
/// mercadería tocan la foto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_guardar_el_producto_conserva_su_foto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    prueba.sembrar_foto(A, id(LECHE), X).await;
    let distinto = Pedido {
        nombre: "Leche inventada 1 L",
        codigo: Some("96385074"),
        precio: 620,
        por_kilo: true,
        edicion: Some(1),
        ..LECHE
    };
    for pedido in [LECHE, distinto, distinto] {
        let producto = match guardar(base, QUIEN_A, pedido).await {
            Guardado::Igual(producto) | Guardado::Editado(producto) => producto,
            otro => panic!("{otro:?}"),
        };
        assert_eq!(producto.foto, Some(X), "{pedido:?}");
    }
    let llego = Llego {
        id: 1,
        producto: LECHE.id,
        por_kilo: true,
        cantidad: 10,
        precio: None,
        compra: None,
    };
    recibir(base, QUIEN_A, llego).await;
    let (lista, _) = bajar(base, A, 0).await;
    assert_eq!((lista[0].precio, lista[0].stock), (620, 10));
    assert_eq!(lista[0].foto, Some(X));
}

/// Los permisos: `mb_tienda` cambia la foto de un producto suyo, y nadie más. Ningún producto nace con
/// foto, tampoco con un `ON CONFLICT`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_ningun_producto_nace_con_foto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    creado(base, QUIEN_A, LECHE).await;
    creado(base, QUIEN_B, LECHE).await;
    let en_a = |orden: String| {
        let tienda = prueba.tienda.clone();
        async move {
            let mut tx = tienda.begin().await?;
            sqlx::query("SELECT set_config('app.bodega_id', $1, true)")
                .bind(A.to_string())
                .execute(&mut *tx)
                .await?;
            let filas = sqlx::query(sqlx::AssertSqlSafe(orden))
                .execute(&mut *tx)
                .await?
                .rows_affected();
            tx.commit().await?;
            Ok::<_, sqlx::Error>(filas)
        }
    };
    let nuevo = |columnas: &str, valores: &str| {
        format!(
            "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version{columnas})
             VALUES ('{A}', '{}', 'Piña inventada', 'unidad', 450, '96385074', 1{valores})",
            id(PINA)
        )
    };
    let con_foto = nuevo(", foto", &format!(", '{X}'"));
    assert!(sin_permiso(en_a(con_foto.clone()).await));
    assert!(sin_permiso(en_a(nuevo(", foto", ", NULL")).await));
    let conflicto =
        format!("{con_foto} ON CONFLICT (bodega_id, id) DO UPDATE SET foto = excluded.foto");
    assert!(sin_permiso(en_a(conflicto).await));
    // Sin la foto, la misma orden sirve: lo que faltaba era ese permiso.
    assert_eq!(en_a(nuevo("", "")).await.unwrap(), 1);

    let de_la_leche = |bodega: Uuid| {
        format!(
            "UPDATE productos SET foto = '{Z}' WHERE bodega_id = '{bodega}' AND id = '{}'",
            id(LECHE)
        )
    };
    assert_eq!(en_a(de_la_leche(A)).await.unwrap(), 1);
    assert_eq!(en_a(de_la_leche(B)).await.unwrap(), 0, "es de otra bodega");
    let desde_afuera = sqlx::query("UPDATE productos SET foto = NULL")
        .execute(&prueba.plataforma)
        .await;
    assert!(sin_permiso(desde_afuera));
    let puestas = "SELECT coalesce(string_agg(concat_ws(' ', bodega_id, id, foto), ','), '')
                     FROM productos WHERE foto IS NOT NULL";
    assert_eq!(
        prueba.texto(puestas).await,
        format!("{A} {} {Z}", id(LECHE))
    );
}

/// De cada tabla, columna, regla y función, quién puede qué. Sin la columna nueva, que se mira aparte.
const PERMISOS: &str = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relowner::regrole,
                                          c.relacl, c.relrowsecurity, c.relforcerowsecurity)
      FROM pg_class c
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
    UNION ALL
    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, a.attacl)
      FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND a.attnum > 0
       AND NOT a.attisdropped AND NOT (c.relname = 'productos' AND a.attname = 'foto')
    UNION ALL SELECT 'regla ' || p::text FROM pg_policies p
    UNION ALL
    SELECT concat_ws(' ', 'funcion', proname, proowner::regrole, proacl, prosecdef, prosrc)
      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
     ORDER BY 1";

/// CA-12: las dos bodegas venían trabajando con la 018. Migrar no cambia ninguna fila ni versión, todos
/// quedan sin foto, y el único permiso nuevo es el de cambiarla.
#[sqlx::test(migrations = false)]
async fn ca_12_migrar_una_base_de_la_018_no_cambia_ninguna_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(15, &prueba.admin).await.unwrap();
    let columna = "SELECT count(*)::text FROM information_schema.columns
                    WHERE table_schema = 'public' AND column_name = 'foto'";
    assert_eq!(prueba.texto(columna).await, "0", "ya estaba la 019");
    // El código de hoy ya lee la columna: se le presta para sembrar, y se quita antes de migrar.
    prueba
        .sql("ALTER TABLE productos ADD COLUMN foto uuid")
        .await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
    }
    prueba
        .sql("UPDATE productos SET minimo = 6, vence = '2027-01-15' WHERE nombre LIKE 'Leche%'")
        .await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    // Con la columna prestada y vacía, al final de cada fila: así la deja migrar.
    let filas = prueba.foto().await;
    prueba.sql("ALTER TABLE productos DROP COLUMN foto").await;
    let permisos = prueba.textos(PERMISOS).await;

    // Hasta la 0016: la 0017 sí cambia permisos, y los mira `base_panel_migracion.rs`.
    MIGRADOR.run_to(16, &prueba.admin).await.unwrap();

    assert_eq!(prueba.texto(columna).await, "1");
    assert_eq!(prueba.foto().await, filas);
    assert_eq!(prueba.textos(PERMISOS).await, permisos);
    let cuantos = "SELECT concat_ws(' ', count(*), count(foto)) FROM productos";
    assert_eq!(prueba.texto(cuantos).await, "18 0", "9 en cada bodega");
    let de_la_foto = "SELECT string_agg(concat_ws(' ', rol, permiso), ', ' ORDER BY rol, permiso)
        FROM unnest(ARRAY['mb_tienda', 'mb_plataforma']) rol,
             unnest(ARRAY['SELECT', 'INSERT', 'UPDATE', 'REFERENCES']) permiso
       WHERE has_column_privilege(rol, 'productos', 'foto', permiso)";
    assert_eq!(
        prueba.texto(de_la_foto).await,
        "mb_tienda SELECT, mb_tienda UPDATE"
    );
    // Lo de antes ya se baja, sin foto, y ya se le puede poner una.
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    for bodega in [A, B] {
        let (lista, _) = bajar(&prueba.base, bodega, 0).await;
        assert_eq!(lista.len(), 9);
        assert!(lista.iter().all(|producto| producto.foto.is_none()));
    }
    let version: i64 = prueba.contadores(A).await.split(' ').collect::<Vec<_>>()[0]
        .parse()
        .unwrap();
    let ConFoto::Lista(leche) = poner(&prueba.base, A, id(LECHE), X, None).await else {
        panic!("no se puso");
    };
    assert_eq!((leche.foto, leche.version), (Some(X), version + 1));
}
