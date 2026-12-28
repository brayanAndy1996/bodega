//! Spec 019, «Topes»: CA-7, fila por fila; CA-9, que una avalancha de fotos no frene las ventas; y
//! CA-13, lo que tardan con 3 000.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use comun::fotos::*;
use comun::*;
use servidor::Carpeta;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VECINA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const CELULAR_VECINO: &str = "900480318";

/// `cuantos` productos por unidad, del 1 en adelante. Los primeros `con_foto` llevan la suya: el
/// producto `n`, la foto `n`.
async fn sembrar(prueba: &Prueba, bodega: &str, cuantos: u32, con_foto: u32) {
    prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT '{bodega}', ('94094c70-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    '2413' || lpad(n::text, 9, '0'), 'Producto ' || n, 'unidad', 450, n
               FROM generate_series(1, {cuantos}) n;
             UPDATE bodegas SET version = {cuantos} WHERE id = '{bodega}';
             UPDATE productos
                SET foto = ('f0700000-0000-4000-8000-' || lpad(version::text, 12, '0'))::uuid
              WHERE bodega_id = '{bodega}' AND version <= {con_foto}"
        ))
        .await;
}

/// La bodega de siempre y una vecina, con esos productos cada una. Da los dos tokens.
async fn dos_bodegas(prueba: &Prueba, cuantos: u32, con_foto: u32) -> (String, String) {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.cuenta(VECINA, CELULAR_VECINO).await;
    sembrar(prueba, BODEGA, cuantos, con_foto).await;
    sembrar(prueba, VECINA, 3, 0).await;
    (
        prueba.sesion(CELULAR, &aparato(1), 1).await,
        prueba.sesion(CELULAR_VECINO, &aparato(2), 2).await,
    )
}

/// Vende uno del producto 1.
async fn vende(app: &Router, token: &str, v: u32) -> Duration {
    let inicio = Instant::now();
    let una = venta(&[linea(1, 1, 450)], yape(), 450);
    vender(app, token, v, una).await.json(201);
    inicio.elapsed()
}

// --- CA-7 ---

/// 10 segundos para llegar, contados desde que empieza el pedido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_una_foto_tiene_10_segundos_para_llegar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, _) = dos_bodegas(&prueba, 2, 0).await;
    let app = prueba.con_disco(&disco);
    let foto = jpeg(1);
    let pasan = async |tiempo: Duration| {
        tokio::time::pause();
        tokio::time::advance(tiempo).await;
        tokio::time::resume();
    };

    // La que termina a los 9 segundos entra.
    let (cuerpo, remitente) = a_medias(&foto[..100]);
    let pedido = poniendo(&app, &token, (1, 1, None), cuerpo);
    remitente.espera_que_lo_lean().await;
    pasan(Duration::from_secs(9)).await;
    remitente.envia(&foto[100..]);
    drop(remitente);
    assert_eq!(pedido.await.unwrap().json(200)["foto"], foto_id(1));

    // La que no, 503. Y no cambió nada.
    let como_estaba = (prueba.foto(None).await, disco.todo());
    let (cuerpo, remitente) = a_medias(&foto[..100]);
    let pedido = poniendo(&app, &token, (2, 2, None), cuerpo);
    remitente.espera_que_lo_lean().await;
    pasan(Duration::from_secs(11)).await;
    let respuesta = tokio::time::timeout(Duration::from_secs(5), pedido).await;
    let respuesta = respuesta.expect("sigue esperando el envío").unwrap();
    assert_eq!(respuesta.par(), NO_DISPONIBLE);
    drop(remitente);
    assert_eq!(prueba.foto(None).await, como_estaba.0);
    assert!(disco.todo() == como_estaba.1, "cambió el disco");
}

/// Lo que tardó en subir no se descuenta de los 5 segundos de espera: después de 6 subiendo, todavía
/// espera a que termine una venta de su bodega, y entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_subir_despacio_no_gasta_la_espera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, _) = dos_bodegas(&prueba, 2, 0).await;
    let app = prueba.con_disco(&disco);
    let foto = jpeg(1);
    let (cuerpo, remitente) = a_medias(&foto[..100]);
    let mut pedido = poniendo(&app, &token, (1, 1, None), cuerpo);
    remitente.espera_que_lo_lean().await;
    // Pasan sin esperarlos.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(6)).await;
    tokio::time::resume();

    // La venta tiene la fila de la bodega, detenida en la base.
    let candado = con_candado(&prueba).await;
    let vendiendo = {
        let (app, token) = (app.clone(), token.clone());
        tokio::spawn(async move { vende(&app, &token, 1).await })
    };
    assert!(detenidos(&prueba, 1, std::slice::from_ref(&vendiendo)).await);
    remitente.envia(&foto[100..]);
    drop(remitente);
    // Con la espera gastada diría que no apenas llega a esa fila. Menos que el plazo de la venta.
    let pronto = tokio::time::timeout(Duration::from_millis(700), &mut pedido).await;
    if let Ok(respuesta) = pronto {
        panic!("no esperó: {}", respuesta.unwrap().texto);
    }
    candado.rollback().await.unwrap();
    vendiendo.await.unwrap();
    assert_eq!(pedido.await.unwrap().json(200)["foto"], foto_id(1));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_una_bodega_tiene_3000_fotos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, vecina) = dos_bodegas(&prueba, 3_002, 2_999).await;
    let app = prueba.con_disco(&disco);
    // La 3 000 entra.
    let puesta = poner_foto(&app, &token, 3_000, 3_000, None, &jpeg(1)).await;
    let puesta = puesta.json(200);
    assert_eq!(puesta["foto"], foto_id(3_000));
    // La 3 001, no, y no deja nada.
    let como_estaba = (prueba.foto(None).await, disco.todo());
    let de_mas = poner_foto(&app, &token, 3_001, 3_001, None, &jpeg(2)).await;
    let su_producto = de_mas.json(409)["producto"].clone();
    assert_eq!(su_producto["id"], id(3_001));
    assert_eq!(su_producto["foto"], serde_json::Value::Null);
    choque(&de_mas, TOPE_DE_FOTOS, &su_producto);
    assert_eq!(prueba.foto(None).await, como_estaba.0);
    assert!(disco.todo() == como_estaba.1, "cambió el disco");
    // Repetir la que ya está no es una más, y cambiar una tampoco.
    let repetida = poner_foto(&app, &token, 3_000, 3_000, None, &jpeg(1)).await;
    assert_eq!(repetida.json(200), puesta);
    let cambiada = poner_foto(&app, &token, 1, 4_001, Some(1), &jpeg(3)).await;
    assert_eq!(cambiada.json(200)["foto"], foto_id(4_001));
    // Es por bodega.
    poner_foto(&app, &vecina, 1, 1, None, &jpeg(4))
        .await
        .json(200);
    // Al quitar una, cabe otra.
    quitar_foto(&app, &token, 2, 2).await.json(200);
    poner_foto(&app, &token, 3_001, 3_001, None, &jpeg(2))
        .await
        .json(200);
    let de_mas = poner_foto(&app, &token, 3_002, 3_002, None, &jpeg(2)).await;
    assert_eq!(de_mas.json(409)["codigo"], "tope_de_fotos");
    assert_eq!(prueba.en_uso(BODEGA).await.len(), 3_000);
}

/// Sin lugar no se guarda ninguna, de nadie. Lo demás sigue igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_menos_de_5_gb_no_se_guarda_ninguna(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, vecina) = dos_bodegas(&prueba, 3, 0).await;
    let app = prueba.con_disco(&disco);
    // Con lo justo todavía entra.
    disco.quedan_libres(LIBRE_MINIMO);
    poner_foto(&app, &token, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    disco.quedan_libres(LIBRE_MINIMO - 1);
    for quien in [&token, &vecina] {
        let como_estaba = (prueba.foto(None).await, disco.todo());
        let respuesta = poner_foto(&app, quien, 2, 2, None, &jpeg(2)).await;
        assert_eq!(respuesta.par(), SIN_LUGAR);
        assert_eq!(prueba.foto(None).await, como_estaba.0);
        assert!(disco.todo() == como_estaba.1, "cambió el disco");
    }
    sin_lugar_sigue_lo_demas(&app, &token).await;
    // Con lugar otra vez, entra.
    disco.quedan_libres(LIBRE_MINIMO);
    poner_foto(&app, &token, 2, 2, None, &jpeg(2))
        .await
        .json(200);
}

/// Vender, guardar un producto, ver su foto y quitarla.
async fn sin_lugar_sigue_lo_demas(app: &Router, token: &str) {
    vende(app, token, 1).await;
    guardar(app, token, &id(50), datos(None, "Nuevo", 100))
        .await
        .json(201);
    let editado = con(datos(None, "Con otro nombre", 450), "edicion", 1);
    let editado = guardar(app, token, &id(1), editado).await;
    assert_eq!(editado.json(200)["foto"], foto_id(1));
    es_la(1, ver_foto(app, token, 1).await.jpeg());
    quitar_foto(app, token, 1, 1).await.json(200);
}

/// Había lugar al mirar, y se acabó al escribir: la respuesta es la misma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_disco_se_llena_al_escribir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, _) = dos_bodegas(&prueba, 3, 0).await;
    let app = prueba.con_disco(&disco);
    poner_foto(&app, &token, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let como_estaba = prueba.foto(None).await;
    disco.falla(Paso::Guardar, Vez::Todas, ErrorKind::StorageFull);
    for (n, antes) in [(1, Some(1)), (2, None)] {
        let respuesta = poner_foto(&app, &token, n, 2, antes, &jpeg(2)).await;
        assert_eq!(respuesta.par(), SIN_LUGAR);
    }
    assert_eq!(prueba.foto(None).await, como_estaba);
    sin_lugar_sigue_lo_demas(&app, &token).await;
}

/// Poner y quitar van de una en una, con 5 segundos de espera. Las ventas, las fotos que se ven y la
/// otra bodega no hacen esa fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_de_una_en_una_con_5_segundos_de_espera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, vecina) = dos_bodegas(&prueba, 3, 0).await;
    let app = prueba.con_disco(&disco);
    poner_foto(&app, &token, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let (cuerpo, remitente) = a_medias(&jpeg(2)[..100]);
    let lenta = poniendo(&app, &token, (2, 2, None), cuerpo);
    remitente.espera_que_lo_lean().await;

    let inicio = Instant::now();
    // El turno va antes que la imagen: la mala también espera, y se entera después.
    let espera = poniendo(&app, &token, (3, 3, None), jpeg(3));
    let mala = poniendo(&app, &token, (3, 3, None), b"no es una foto".to_vec());
    let quita = {
        let (app, token) = (app.clone(), token.clone());
        tokio::spawn(async move { quitar_foto(&app, &token, 1, 1).await })
    };
    poner_foto(&app, &vecina, 1, 1, None, &jpeg(4))
        .await
        .json(200);
    es_la(1, ver_foto(&app, &token, 1).await.jpeg());
    vende(&app, &token, 1).await;
    guardar(&app, &token, &id(50), datos(None, "Nuevo", 100))
        .await
        .json(201);
    assert!(!espera.is_finished() && !mala.is_finished() && !quita.is_finished());
    for pedido in [espera, mala, quita] {
        assert_eq!(pedido.await.unwrap().par(), NO_DISPONIBLE);
        assert!(inicio.elapsed() >= Duration::from_millis(4_900));
    }
    assert!(inicio.elapsed() < Duration::from_secs(8));
    assert_eq!(prueba.en_uso(BODEGA).await, [foto_id(1)]);

    drop(remitente);
    assert_eq!(lenta.await.unwrap().par(), FOTO_INVALIDA);
    poner_foto(&app, &token, 3, 3, None, &jpeg(3))
        .await
        .json(200);
}

/// Ver también va de una en una, en otra fila. Trabada la de ver, se pone; trabada en la bodega, la
/// vecina ve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_ver_va_en_otra_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, vecina) = dos_bodegas(&prueba, 3, 0).await;
    let app = prueba.con_disco(&disco);
    for quien in [&token, &vecina] {
        poner_foto(&app, quien, 1, 1, None, &jpeg(1))
            .await
            .json(200);
    }
    let hielo = disco.congela(Paso::Leer, Vez::La(1));
    let primera = viendo(&app, &token, 1);
    disco.llegan(Paso::Leer, 1).await;
    prueba.sin_usar(&token).await;
    let segunda = viendo(&app, &token, 1);
    prueba.ya_la_uso(&token).await;
    // La segunda no llegó al disco, y nadie más espera.
    assert_eq!(disco.van(Paso::Leer), 1);
    es_la(1, ver_foto(&app, &vecina, 1).await.jpeg());
    poner_foto(&app, &token, 2, 2, None, &jpeg(2))
        .await
        .json(200);
    vende(&app, &token, 1).await;
    drop(hielo);
    for pedido in [primera, segunda] {
        es_la(1, pedido.await.unwrap().jpeg());
    }
}

// --- CA-9 ---

/// 200 envíos de una bodega a la vez, la mitad a medio subir, y 500 pedidos de ver. Mientras tanto, ella
/// y otra venden en menos de un segundo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_09_una_avalancha_de_fotos_no_frena_las_ventas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let (token, vecina) = dos_bodegas(&prueba, 201, 0).await;
    let app = prueba.con_disco(&disco);
    poner_foto(&app, &token, 201, 1_000, None, &jpeg(1))
        .await
        .json(200);
    // Todas distintas, con el peso máximo.
    let foto = de_peso(jpeg(2), PESO_MAXIMO);
    let mut remitentes = Vec::new();
    let mut poniendo_se = Vec::new();
    for n in 1..=100 {
        let (cuerpo, remitente) = a_medias(&foto[..PESO_MAXIMO / 2]);
        remitentes.push(remitente);
        poniendo_se.push(poniendo(&app, &token, (n * 2 - 1, n * 2 - 1, None), cuerpo));
        poniendo_se.push(poniendo(&app, &token, (n * 2, n * 2, None), foto.clone()));
    }
    let viendo_se: Vec<_> = (0..500).map(|_| viendo(&app, &token, 1_000)).collect();
    // Las primeras no se miden: salen cuando los 700 recién llegan, y abren conexiones.
    for (v, quien) in (1..).zip([&token, &vecina]) {
        vende(&app, quien, v).await;
    }
    let mut tardaron = Vec::new();
    for v in 3..23 {
        let quien = if v % 2 == 0 { &token } else { &vecina };
        tardaron.push(vende(&app, quien, v).await);
    }
    assert!(
        poniendo_se.iter().any(|pedido| !pedido.is_finished()),
        "la avalancha terminó antes de medir"
    );
    let peor = tardaron.iter().max().unwrap();
    assert!(*peor < Duration::from_secs(1), "{tardaron:?}");

    // Los que quedaron a medias se cortan. Ninguno falla de otra forma.
    drop(remitentes);
    let mut dieron: BTreeMap<u16, usize> = BTreeMap::new();
    for pedido in poniendo_se {
        *dieron.entry(pedido.await.unwrap().estado).or_default() += 1;
    }
    assert!(
        dieron.keys().all(|e| [200, 422, 503].contains(e)),
        "{dieron:?}"
    );
    for pedido in viendo_se {
        let bajada = pedido.await.unwrap();
        assert!(matches!(bajada.estado, 200 | 503), "{}", bajada.estado);
    }
    disco.quieto().await;
    // Todo cuadra al final: las que entraron tienen su archivo.
    let hay = disco.hay(BODEGA);
    let en_uso = prueba.en_uso(BODEGA).await;
    assert!(en_uso.iter().all(|foto| hay.contains(foto)));
    assert_eq!(en_uso.len(), 1 + dieron.get(&200).copied().unwrap_or(0));
}

// --- CA-13 ---

/// Una carpeta de verdad, que se borra al terminar.
struct DeVerdad(PathBuf);

impl Drop for DeVerdad {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Con el disco de verdad y 3 000 fotos, ponerla y verla toman medio segundo o menos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_13_con_3000_fotos_toma_medio_segundo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (token, _) = dos_bodegas(&prueba, 3_000, 3_000).await;
    let carpeta = DeVerdad(archivo("fotos-ca-13"));
    let _ = std::fs::remove_dir_all(&carpeta.0);
    let suya = carpeta.0.join(BODEGA);
    std::fs::create_dir_all(&suya).unwrap();
    let una = jpeg(1);
    for n in 1..=3_000 {
        std::fs::write(suya.join(format!("{}.jpg", foto_id(n))), &una).unwrap();
    }
    let app = prueba.con_archivos(Arc::new(Carpeta::abrir(&carpeta.0).unwrap()));

    let (mut poner, mut ver) = (Vec::new(), Vec::new());
    for n in 1..=8 {
        // Como la envía la app, con lo que más puede pesar.
        let foto = de_peso(jpeg(n), PESO_MAXIMO);
        let inicio = Instant::now();
        let puesta = poner_foto(&app, &token, n, 5_000 + n, Some(n), &foto).await;
        poner.push(inicio.elapsed());
        assert_eq!(puesta.json(200)["foto"], foto_id(5_000 + n));
        let inicio = Instant::now();
        let vista = ver_foto(&app, &token, 5_000 + n).await;
        ver.push(inicio.elapsed());
        es_la(n, vista.jpeg());
    }
    assert_eq!(std::fs::read_dir(&suya).unwrap().count(), 3_000);
    // Las tres primeras abren conexiones y llenan memorias: no se miden.
    for (cual, tardo) in [("poner", poner), ("ver", ver)] {
        let en_caliente = mediana(tardo[3..].to_vec());
        assert!(
            en_caliente <= Duration::from_millis(500),
            "{cual}: {tardo:?}"
        );
    }
}
