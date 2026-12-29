//! Spec 019, las rutas de la foto: CA-1 a CA-6 y CA-12. Los textos, los topes y las tablas se copian de
//! `contrato/valores.md`. El disco es el de `comun/fotos.rs`, en memoria. Toda imagen se hace con código.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::Arc;

use axum::Router;
use comun::fotos::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480319";
const VECINA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const CELULAR_VECINO: &str = "900480318";

struct Tienda {
    disco: Arc<Disco>,
    app: Router,
    dueno: String,
    vendedor: String,
}

/// Una bodega con su dueño, un vendedor y `productos` productos por unidad, sin foto. El producto `n`
/// queda en la versión `n`.
async fn abrir(prueba: &Prueba, productos: u32) -> Tienda {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    for n in 1..=productos {
        let codigo = format!("2413860{n:06}");
        prueba
            .producto(BODEGA, &id(n), &codigo, "Producto inventado", "unidad", 450)
            .await;
    }
    let disco = Disco::nuevo();
    Tienda {
        app: prueba.con_disco(&disco),
        dueno: prueba.sesion(CELULAR, &aparato(1), 1).await,
        vendedor: prueba.sesion(VENDEDOR, &aparato(2), 2).await,
        disco,
    }
}

/// Otra bodega, con el producto 1 también suyo. Da el token de su dueño.
async fn vecina(prueba: &Prueba) -> String {
    prueba.cuenta(VECINA, CELULAR_VECINO).await;
    prueba
        .producto(VECINA, &id(1), "96385074", "Producto vecino", "unidad", 300)
        .await;
    prueba.sesion(CELULAR_VECINO, &aparato(3), 3).await
}

/// El producto `n` de [`abrir`], con esa foto y esa versión.
fn producto(n: u32, foto: Option<u32>, version: i64) -> Value {
    let mut producto = json!({
        "id": id(n), "codigo": format!("2413860{n:06}"), "nombre": "Producto inventado",
        "se_vende_por": "unidad", "precio": 450, "stock": 0, "contado": false,
        "version": version, "edicion": 1,
    });
    // Sin foto, el campo no viaja.
    if let Some(foto) = foto {
        producto["foto"] = json!(foto_id(foto));
    }
    producto
}

// --- CA-1 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_dueno_y_el_vendedor_ponen_una_foto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 2).await;
    for (n, token, otro) in [(1, &t.dueno, &t.vendedor), (2, &t.vendedor, &t.dueno)] {
        let puesta = poner_foto(&t.app, token, n, n, None, &jpeg(n)).await;
        // Sube `version`, la de la bodega, y no `edicion`.
        let version = i64::from(n) + 2;
        let esperado = producto(n, Some(n), version);
        assert_eq!(puesta.json(200), esperado);
        // Al otro celular le llega como un cambio más.
        let ruta = format!("/v1/productos?desde={}", version - 1);
        let lista = pedir(&t.app, "GET", &ruta, Some(otro), None).await;
        assert_eq!(
            lista.json(200),
            json!({ "productos": [esperado], "hay_mas": false, "solo_ver": false })
        );
        for quien in [token, otro] {
            let bajada = ver_foto(&t.app, quien, n).await;
            es_la(n, bajada.jpeg());
            let mut cabeceras = bajada.cabeceras.clone();
            // El largo lo pone el servidor web.
            cabeceras.retain(|c| !c.starts_with("content-length: "));
            assert_eq!(
                cabeceras,
                [
                    "cache-control: no-store",
                    "content-type: image/jpeg",
                    "x-content-type-options: nosniff",
                ]
            );
        }
    }
    assert_eq!(t.disco.hay(BODEGA), [foto_id(1), foto_id(2)]);
    // No se anota en la bitácora.
    let bitacora = "SELECT count(*)::text FROM bitacora";
    assert_eq!(prueba.filas(bitacora).await, ["0"]);
}

/// Toda respuesta que lleva un producto dice su foto. Si a una le faltara, el celular que la recibe
/// volvería al dibujo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_foto_va_en_toda_respuesta_con_un_producto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    poner_foto(&t.app, &t.dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let (app, dueno) = (&t.app, &t.dueno);
    let suya = json!(foto_id(1));

    let llego = recibir(app, dueno, 1, llegada(1, 10)).await.json(201);
    assert_eq!(llego["foto"], suya, "{llego}");
    let compro = compra(llegada(1, 5), Some(1_000), None);
    let compro = comprar(app, dueno, 2, compro).await.json(201);
    assert_eq!(compro["producto"]["foto"], suya, "{compro}");
    let conto = corregir(app, dueno, 1, correccion(1, 15, 12, Some("conteo"))).await;
    assert_eq!(conto.json(201)["foto"], suya, "{}", conto.texto);
    let viejo = corregir(app, dueno, 2, correccion(1, 99, 12, Some("conteo"))).await;
    assert_eq!(viejo.json(409)["producto"]["foto"], suya, "{}", viejo.texto);
    let vendio = vender(app, dueno, 1, venta(&[linea(1, 2, 450)], yape(), 900)).await;
    let vendio = vendio.json(201);
    assert_eq!(vendio["productos"][0]["foto"], suya, "{vendio}");
    let anulo = anular(app, dueno, 1).await.json(201);
    assert_eq!(anulo["productos"][0]["foto"], suya, "{anulo}");
    let costo = ver_con_costo(app, dueno, 1).await.json(200);
    assert_eq!(costo["producto"]["foto"], suya, "{costo}");
}

/// También los 409 que devuelven un producto: la app se queda con ese.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_foto_va_en_todo_409_con_un_producto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 2).await;
    let (app, dueno) = (&t.app, &t.dueno);
    poner_foto(app, dueno, 1, 1, None, &jpeg(1)).await.json(200);
    recibir(app, dueno, 1, llegada(1, 10)).await.json(201);
    // Un código de fábrica, que se puede escribir en otro producto.
    prueba
        .sql(&format!(
            "UPDATE productos SET codigo = '96385074' WHERE id = '{}'",
            id(1)
        ))
        .await;
    let editado = |edicion: i32| con(datos(None, "Otro nombre", 500), "edicion", edicion);
    let con_costo = |cuerpo: Value| json!({ "datos": cuerpo, "costo": 300 });
    // El del producto 1, que lo tiene otro: el que vuelve es el 1, con su foto.
    let repetido = datos(Some("96385074"), "Nuevo", 100);
    let en_kilos = con(llegada(1, 5), "se_vende_por", "kilo");
    for (ruta, cuerpo, dice) in [
        (
            format!("/v1/productos/{}", id(9)),
            repetido.clone(),
            CODIGO_REPETIDO,
        ),
        (
            format!("/v1/productos/{}", id(2)),
            con(repetido.clone(), "edicion", 1),
            CODIGO_REPETIDO,
        ),
        (ruta_dueno(9), con_costo(repetido), CODIGO_REPETIDO),
        (
            format!("/v1/productos/{}", id(1)),
            editado(7),
            PRODUCTO_CAMBIADO,
        ),
        (ruta_dueno(1), con_costo(editado(7)), PRODUCTO_CAMBIADO),
        (ruta_llegada(1), llegada(1, 11), YA_GUARDADO),
        (ruta_llegada(2), en_kilos, FORMA_CAMBIADA),
        (
            ruta_correccion(1),
            correccion(1, 99, 12, Some("conteo")),
            STOCK_CAMBIADO,
        ),
    ] {
        let respuesta = poner(app, dueno, &ruta, cuerpo).await;
        let ahora = en_lista(app, dueno, 1).await;
        assert_eq!(ahora["foto"], foto_id(1));
        choque(&respuesta, dice, &ahora);
    }
}

// --- CA-2 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_lo_que_se_acepta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let normal = jpeg(7);
    let con_final = |pegado: &[u8]| [&normal, pegado, &[0xFF, 0xD9]].concat();
    let mut antes = None;
    for (n, (cual, foto, queda)) in (1..).zip([
        ("en color", normal.clone(), Some(7)),
        ("en gris", en_gris(), None),
        ("progresivo", progresivo(10), None),
        ("de 153 600", de_peso(normal.clone(), PESO_MAXIMO), Some(7)),
        (
            "con un ZIP y su final",
            con_final(b"PK\x03\x04zqpegado.txt"),
            Some(7),
        ),
        (
            "con un script y su final",
            con_final(b"<script>zqpegado()</script>"),
            Some(7),
        ),
    ]) {
        let respuesta = poner_foto(&t.app, &t.dueno, 1, n, antes, &foto).await;
        assert_eq!(respuesta.estado, 200, "{cual}: {}", respuesta.texto);
        assert_eq!(respuesta.json(200)["foto"], foto_id(n), "{cual}");
        let bajada = ver_foto(&t.app, &t.dueno, n).await;
        let bajada = bajada.jpeg();
        let vista = image::load_from_memory(bajada).unwrap();
        assert_eq!((vista.width(), vista.height()), (600, 600), "{cual}");
        if let Some(queda) = queda {
            es_la(queda, bajada);
        }
        for pegado in [
            b"zqpegado".as_slice(),
            b"PK\x03\x04",
            b"script",
            b"xxxxxxxx",
        ] {
            assert!(!lleva(bajada, pegado), "{cual}: quedó lo pegado");
        }
        antes = Some(n);
    }
}

fn lleva(bytes: &[u8], trozo: &[u8]) -> bool {
    bytes.windows(trozo.len()).any(|w| w == trozo)
}

/// El mismo JPEG, pero su cabecera dice que mide eso.
fn dice_que_mide(mut jpeg: Vec<u8>, ancho: u16, alto: u16) -> Vec<u8> {
    let marca = jpeg
        .windows(4)
        .position(|w| w[0] == 0xFF && matches!(w[1], 0xC0 | 0xC2) && w[2] == 0)
        .unwrap();
    jpeg[marca + 5..marca + 7].copy_from_slice(&alto.to_be_bytes());
    jpeg[marca + 7..marca + 9].copy_from_slice(&ancho.to_be_bytes());
    jpeg
}

/// Lo rechazado, y también con una sesión que sirve y un producto que existe: 422, y la base y el disco
/// quedan como estaban.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_lo_rechazado_no_cambia_la_base_ni_el_disco(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 2).await;
    poner_foto(&t.app, &t.dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let normal = jpeg(7);
    let sin_final = normal[..normal.len() - 2].to_vec();
    let mut sin_empezar = normal.clone();
    sin_empezar[2] = 0;
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend([0; 200]);
    let mut disfrazado = b"<html><script>alert(1)</script></html>".to_vec();
    disfrazado.extend([0xFF, 0xD9]);
    let mut vacio_por_dentro = vec![0xFF, 0xD8, 0xFF];
    vacio_por_dentro.extend([0; 500]);
    vacio_por_dentro.extend([0xFF, 0xD9]);
    let muchas_pasadas = progresivo(8_309);
    assert!((99_000..=PESO_MAXIMO).contains(&muchas_pasadas.len()));
    let bomba = de_peso(dice_que_mide(normal.clone(), 65_500, 65_500), 41_000);

    let antes = (prueba.foto(None).await, t.disco.todo());
    for (cual, foto) in [
        ("vacío", vec![]),
        ("un byte", vec![0xFF]),
        ("solo empieza y termina", vec![0xFF, 0xD8, 0xFF, 0xD9]),
        ("de 153 601", de_peso(normal.clone(), PESO_MAXIMO + 1)),
        ("de 1 MB", de_peso(normal.clone(), 1024 * 1024)),
        ("de 599 × 600", imagen(7, 599, 600)),
        ("de 600 × 599", imagen(7, 600, 599)),
        ("de 1200 × 1200", imagen(7, 1_200, 1_200)),
        ("de 1 × 1", imagen(7, 1, 1)),
        ("bomba de puntos", bomba),
        ("bomba de pasadas", muchas_pasadas),
        ("PNG", png),
        ("HTML", disfrazado),
        ("JSON", b"{}".to_vec()),
        ("cortado a la mitad", normal[..normal.len() / 2].to_vec()),
        ("sin sus dos últimos bytes", sin_final),
        ("sin su comienzo", sin_empezar),
        ("nada por dentro", vacio_por_dentro),
        (
            "con un ZIP pegado",
            [normal.as_slice(), b"PK\x03\x04zq"].concat(),
        ),
        (
            "con un script pegado",
            [normal.as_slice(), b"<script></script>"].concat(),
        ),
    ] {
        // Sobre un producto con foto y sobre uno sin ella.
        for (n, veia) in [(1, Some(1)), (2, None)] {
            let respuesta = poner_foto(&t.app, &t.dueno, n, 9, veia, &foto).await;
            assert_eq!(respuesta.par(), FOTO_INVALIDA, "{cual}, producto {n}");
        }
        assert!(t.disco.todo() == antes.1, "{cual}: cambió el disco");
        assert_eq!(prueba.foto(None).await, antes.0, "{cual}");
    }
}

/// Lo que dice la app del cuerpo no se mira.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_tipo_que_dice_el_pedido_no_importa(_: PgPoolOptions, conexion: PgConnectOptions) {
    use axum::body::Body;
    use axum::http::{Request, header};

    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let mut antes = None;
    for (n, tipo) in (1..).zip([
        None,
        Some("application/json"),
        Some("text/html"),
        Some("image/png"),
    ]) {
        let mut pedido = Request::put(ruta_poner(1, n, antes))
            .header(header::AUTHORIZATION, format!("Bearer {}", t.dueno));
        if let Some(tipo) = tipo {
            pedido = pedido.header(header::CONTENT_TYPE, tipo);
        }
        let respuesta = enviar(&t.app, pedido.body(Body::from(jpeg(n))).unwrap()).await;
        assert_eq!(respuesta.json(200)["foto"], foto_id(n), "{tipo:?}");
        antes = Some(n);
    }
}

// --- CA-3 ---

/// Los datos ocultos de una foto con ubicación, marca, autor y comentario, y además una orientación.
fn exif() -> Vec<u8> {
    let entrada = |etiqueta: u16, tipo: u16, cuantos: u32, valor: u32| {
        [
            etiqueta.to_be_bytes().as_slice(),
            &tipo.to_be_bytes(),
            &cuantos.to_be_bytes(),
            &valor.to_be_bytes(),
        ]
        .concat()
    };
    let (marca, autor, grados) = (b"ZQMARCA\0", b"ZQAUTOR\0", [12, 1, 2, 1, 3, 1]);
    // La cabecera ocupa 8 bytes; la primera lista, 2 + 4 × 12 + 4; la de la ubicación, 2 + 2 × 12 + 4.
    let textos = 8 + 54 + 30;
    let mut tiff = b"MM\0\x2A\0\0\0\x08".to_vec();
    tiff.extend(4_u16.to_be_bytes());
    tiff.extend(entrada(0x010F, 2, 8, textos));
    // Girada: 6 en los dos primeros de los cuatro bytes.
    tiff.extend(entrada(0x0112, 3, 1, 6 << 16));
    tiff.extend(entrada(0x013B, 2, 8, textos + 8));
    tiff.extend(entrada(0x8825, 4, 1, 8 + 54));
    tiff.extend([0; 4]);
    tiff.extend(2_u16.to_be_bytes());
    // «S» y tres fracciones.
    tiff.extend(entrada(1, 2, 2, u32::from(b'S') << 24));
    tiff.extend(entrada(2, 5, 3, textos + 16));
    tiff.extend([0; 4]);
    tiff.extend(marca);
    tiff.extend(autor);
    tiff.extend(grados.into_iter().flat_map(u32::to_be_bytes));
    [b"Exif\0\0".as_slice(), &tiff].concat()
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_no_se_guarda_ni_se_entrega_ningun_dato_oculto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let ocultos: [(u8, Vec<u8>); 5] = [
        (0xE1, exif()),
        (
            0xE1,
            b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta>ZQXMP exif:GPSLatitude=\"12,2.5S\"</x:xmpmeta>"
                .to_vec(),
        ),
        (
            0xED,
            b"Photoshop 3.0\08BIM\x04\x04\0\0\0\0\0\x0B\x1C\x02\x50\0\x06ZQIPTC".to_vec(),
        ),
        (0xEB, b"ZQAPP11 inventado".to_vec()),
        (0xFE, b"ZQCOMENTARIO".to_vec()),
    ];
    let mut foto = jpeg(3);
    for (marca, contenido) in &ocultos {
        foto = con_segmento(&foto, *marca, contenido);
    }
    poner_foto(&t.app, &t.dueno, 1, 1, None, &foto)
        .await
        .json(200);

    let guardada = t.disco.todo().into_values().next().unwrap();
    let bajada = ver_foto(&t.app, &t.vendedor, 1).await;
    for (donde, jpeg) in [("se guardó", &guardada), ("se entregó", &bajada.cuerpo)] {
        // La orientación del archivo no se usa: sigue como venían los puntos.
        es_la(3, jpeg);
        for dato in [
            b"ZQ".as_slice(),
            b"Exif",
            b"MM\0\x2A",
            b"GPS",
            b"xmpmeta",
            b"8BIM",
            &[0, 0, 0, 12, 0, 0, 0, 1, 0, 0, 0, 2],
        ] {
            let dato_legible = String::from_utf8_lossy(dato);
            assert!(!lleva(jpeg, dato), "{donde} {dato_legible:?}");
        }
        // Control: la que llegó sí los llevaba.
        assert!(lleva(&foto, b"ZQMARCA") && lleva(&foto, b"ZQCOMENTARIO"));
    }
}

// --- CA-4 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_poner_y_quitar_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let (x, y) = (1, 2);
    let poner = async |foto: u32, antes: Option<u32>| {
        poner_foto(&t.app, &t.dueno, 1, foto, antes, &jpeg(foto)).await
    };
    let hay = || t.disco.hay(BODEGA);

    // Nada, y quitar cualquiera.
    let quitada = quitar_foto(&t.app, &t.dueno, 1, x).await;
    assert_eq!(quitada.json(200), producto(1, None, 1));
    // Nada, y llega Y con antes=X.
    let choca = poner(y, Some(x)).await;
    choque(&choca, FOTO_CAMBIADA, &producto(1, None, 1));
    assert_eq!(ver_foto(&t.app, &t.dueno, y).await.par(), FOTO_NO_EXISTE);
    // Nada, y llega X sin antes.
    let con_x = producto(1, Some(x), 2);
    assert_eq!(poner(x, None).await.json(200), con_x);
    assert_eq!(hay(), [foto_id(x)]);
    // X otra vez, con cualquier antes: nada cambia.
    let como_estaba = (prueba.foto(None).await, t.disco.todo());
    for antes in [None, Some(x), Some(y), Some(9)] {
        assert_eq!(poner(x, antes).await.json(200), con_x, "{antes:?}");
        assert_eq!(prueba.foto(None).await, como_estaba.0, "{antes:?}");
        assert!(t.disco.todo() == como_estaba.1, "{antes:?}");
    }
    // X, y llega Y con antes=X: el archivo de X se borra.
    let con_y = producto(1, Some(y), 3);
    assert_eq!(poner(y, Some(x)).await.json(200), con_y);
    assert_eq!(hay(), [foto_id(y)]);
    es_la(y, ver_foto(&t.app, &t.dueno, y).await.jpeg());
    assert_eq!(ver_foto(&t.app, &t.dueno, x).await.par(), FOTO_NO_EXISTE);
    // Y, y llega X con otro antes que no es Y. La repetida de una ya cambiada es la de `None`.
    for antes in [None, Some(x), Some(9)] {
        choque(&poner(x, antes).await, FOTO_CAMBIADA, &con_y);
        es_la(y, ver_foto(&t.app, &t.dueno, y).await.jpeg());
        assert_eq!(ver_foto(&t.app, &t.dueno, x).await.par(), FOTO_NO_EXISTE);
    }
    // Y, y quitar X. El mensaje es otro.
    let quitada = quitar_foto(&t.app, &t.dueno, 1, x).await;
    choque(&quitada, FOTO_CAMBIADA_AL_QUITAR, &con_y);
    assert_eq!(en_lista(&t.app, &t.dueno, 1).await, con_y);
    // Y, y quitarla, como vendedor.
    let sin_foto = producto(1, None, 4);
    let quitada = quitar_foto(&t.app, &t.vendedor, 1, y).await;
    assert_eq!(quitada.json(200), sin_foto);
    assert!(hay().is_empty());
    assert_eq!(ver_foto(&t.app, &t.dueno, y).await.par(), FOTO_NO_EXISTE);
    // Repetirlo no cambia nada.
    let como_estaba = prueba.foto(None).await;
    let otra_vez = quitar_foto(&t.app, &t.vendedor, 1, y).await;
    assert_eq!(otra_vez.json(200), sin_foto);
    assert_eq!(prueba.foto(None).await, como_estaba);
    assert_eq!(en_lista(&t.app, &t.dueno, 1).await, sin_foto);
    // Y una que se quitó se puede volver a poner.
    assert_eq!(poner(x, None).await.json(200), producto(1, Some(x), 5));
    assert_eq!(hay(), [foto_id(x)]);
}

/// El contenido de un identificador nunca cambia: repetirlo con otros bytes deja los primeros.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_repetir_con_otra_imagen_deja_la_primera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    for n in [1, 2] {
        poner_foto(&t.app, &t.dueno, 1, 5, None, &jpeg(n))
            .await
            .json(200);
        es_la(1, ver_foto(&t.app, &t.dueno, 5).await.jpeg());
    }
    assert_eq!(en_lista(&t.app, &t.dueno, 1).await["version"], 2);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_la_misma_foto_dos_veces_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    // El primero se detiene al escribir: el segundo llega con el otro a medio camino.
    let hielo = t.disco.congela(Paso::Guardar, Vez::La(1));
    let primero = poniendo(&t.app, &t.dueno, (1, 1, None), jpeg(1));
    t.disco.llegan(Paso::Guardar, 1).await;
    prueba.sin_usar(&t.dueno).await;
    let segundo = poniendo(&t.app, &t.dueno, (1, 1, None), jpeg(1));
    prueba.ya_la_uso(&t.dueno).await;
    drop(hielo);
    for pedido in [primero, segundo] {
        assert_eq!(pedido.await.unwrap().json(200), producto(1, Some(1), 2));
    }
    assert_eq!(t.disco.hay(BODEGA), [foto_id(1)]);
}

/// Con el identificador de la foto de otro producto suyo: 400, y la de ese otro sigue intacta, en la
/// base y en el disco.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_la_foto_de_otro_producto_da_400(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 3).await;
    for n in [1, 2] {
        poner_foto(&t.app, &t.dueno, n, n, None, &jpeg(n))
            .await
            .json(200);
    }
    let como_estaba = (prueba.foto(None).await, t.disco.todo());
    for (n, antes) in [(2, Some(2)), (2, Some(1)), (3, None)] {
        let respuesta = poner_foto(&t.app, &t.dueno, n, 1, antes, &jpeg(9)).await;
        // Con otro `antes` también choca: cualquiera de las dos respuestas vale, y nada cambia.
        if n == 2 && antes == Some(1) {
            assert!(matches!(respuesta.estado, 400 | 409), "{}", respuesta.texto);
        } else {
            assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "producto {n}");
        }
        assert_eq!(prueba.foto(None).await, como_estaba.0, "producto {n}");
        assert!(t.disco.todo() == como_estaba.1, "cambió el disco");
    }
    es_la(1, ver_foto(&t.app, &t.dueno, 1).await.jpeg());
}

// --- CA-5 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_dos_celulares_ponen_fotos_distintas_cien_rondas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let mut antes = None;
    for ronda in 0..100 {
        let fotos = [ronda * 2 + 1, ronda * 2 + 2];
        let juntos = [(&t.dueno, fotos[0]), (&t.vendedor, fotos[1])]
            .map(|(token, foto)| poniendo(&t.app, token, (1, foto, antes), jpeg(foto)));
        let [uno, otro] = juntos;
        let respuestas = [uno.await.unwrap(), otro.await.unwrap()];
        assert_eq!(estados(&respuestas), [200, 409], "ronda {ronda}");
        let gana = usize::from(respuestas[1].estado == 200);
        let ahora = en_lista(&t.app, &t.dueno, 1).await;
        assert_eq!(ahora["foto"], foto_id(fotos[gana]), "ronda {ronda}");
        assert_eq!(respuestas[gana].json(200), ahora);
        choque(&respuestas[1 - gana], FOTO_CAMBIADA, &ahora);
        // El que perdió la vuelve a enviar, viendo ya la de ahora.
        let (pierde, token) = (fotos[1 - gana], [&t.dueno, &t.vendedor][1 - gana]);
        let otra = poner_foto(&t.app, token, 1, pierde, Some(fotos[gana]), &jpeg(pierde)).await;
        assert_eq!(otra.json(200)["foto"], foto_id(pierde), "ronda {ronda}");
        assert_eq!(t.disco.hay(BODEGA), [foto_id(pierde)], "ronda {ronda}");
        antes = Some(pierde);
    }
    es_la(
        antes.unwrap(),
        ver_foto(&t.app, &t.dueno, antes.unwrap()).await.jpeg(),
    );
    let version = en_lista(&t.app, &t.dueno, 1).await["version"].clone();
    assert_eq!(version, 201, "dos cambios por ronda");
}

// --- CA-6 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_ajena_inexistente_y_cambiada_dan_el_mismo_404(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let vecina = vecina(&prueba).await;
    // La vecina tiene la 5. Aquí se puso la 1 y se cambió por la 2, y en el disco sobra la 3.
    poner_foto(&t.app, &vecina, 1, 5, None, &jpeg(5))
        .await
        .json(200);
    for (foto, antes) in [(1, None), (2, Some(1))] {
        poner_foto(&t.app, &t.dueno, 1, foto, antes, &jpeg(foto))
            .await
            .json(200);
    }
    for sobra in [1, 3] {
        t.disco.sembrar(BODEGA, &foto_id(sobra), &jpeg(sobra));
    }
    for (cual, foto) in [
        ("de otra bodega", 5),
        ("ya cambiada", 1),
        ("que sobra", 3),
        ("que no existe", 9),
    ] {
        let bajada = ver_foto(&t.app, &t.dueno, foto).await;
        assert_eq!(bajada.par(), FOTO_NO_EXISTE, "{cual}");
    }

    // Lo mismo con el producto, al poner y al quitar.
    prueba
        .producto(VECINA, &id(8), "2413870000014", "Otro", "unidad", 100)
        .await;
    let como_estaba = (prueba.foto(None).await, t.disco.todo());
    for n in [8, 99] {
        let puesta = poner_foto(&t.app, &t.dueno, n, 7, None, &jpeg(7)).await;
        assert_eq!(puesta.par(), PRODUCTO_NO_EXISTE, "producto {n}");
        let quitada = quitar_foto(&t.app, &t.dueno, n, 5).await;
        assert_eq!(quitada.par(), PRODUCTO_NO_EXISTE, "producto {n}");
    }
    assert_eq!(prueba.foto(None).await, como_estaba.0);
    assert!(t.disco.todo() == como_estaba.1, "cambió el disco");
}

/// Dos bodegas con el mismo identificador de foto y de producto: cada una ve y quita la suya.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_dos_bodegas_con_el_mismo_identificador(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let vecina = vecina(&prueba).await;
    for (token, imagen) in [(&t.dueno, 1), (&vecina, 2)] {
        poner_foto(&t.app, token, 1, 5, None, &jpeg(imagen))
            .await
            .json(200);
    }
    es_la(1, ver_foto(&t.app, &t.dueno, 5).await.jpeg());
    es_la(2, ver_foto(&t.app, &vecina, 5).await.jpeg());
    quitar_foto(&t.app, &t.dueno, 1, 5).await.json(200);
    poner_foto(&t.app, &t.dueno, 1, 6, None, &jpeg(6))
        .await
        .json(200);
    assert_eq!(ver_foto(&t.app, &t.dueno, 5).await.par(), FOTO_NO_EXISTE);
    es_la(2, ver_foto(&t.app, &vecina, 5).await.jpeg());
    assert_eq!(t.disco.hay(BODEGA), [foto_id(6)]);
    assert_eq!(t.disco.hay(VECINA), [foto_id(5)]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_identificador_raro_nunca_sale_bien(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    let vecina = vecina(&prueba).await;
    poner_foto(&t.app, &vecina, 1, 5, None, &jpeg(5))
        .await
        .json(200);
    let como_estaba = (prueba.foto(None).await, t.disco.todo());
    let (suya, p) = (foto_id(5), id(1));
    for raro in [
        "..".to_owned(),
        "%2e%2e".to_owned(),
        "../..".to_owned(),
        "..%2F..%2Fetc%2Fpasswd".to_owned(),
        format!("..%2F{VECINA}%2F{suya}"),
        format!("../{VECINA}/{suya}"),
        format!("{VECINA}/{suya}"),
        format!("{VECINA}%2F{suya}"),
        format!("{suya}.jpg"),
        format!("{suya}%00"),
        format!("{suya}%2F.."),
        format!("%20{suya}"),
        "*".to_owned(),
        "%FF".to_owned(),
        "1".to_owned(),
    ] {
        let vista = ver_en(&t.app, &t.dueno, &format!("/v1/fotos/{raro}")).await;
        let mut dados = vec![(format!("ver {raro}"), vista.estado)];
        for ruta in [ruta_foto(&p, &raro), ruta_foto(&raro, &suya)] {
            let foto = jpeg(1);
            let puesta = mandar(&t.app, "PUT", &ruta, Some(&t.dueno), foto).await;
            dados.push((format!("poner {ruta}"), puesta.estado));
            let quitada = mandar(&t.app, "DELETE", &ruta, Some(&t.dueno), vec![]).await;
            dados.push((format!("quitar {ruta}"), quitada.estado));
        }
        let antes = format!("{}?antes={raro}", ruta_foto(&p, &foto_id(1)));
        let puesta = mandar(&t.app, "PUT", &antes, Some(&t.dueno), jpeg(1)).await;
        dados.push((antes, puesta.estado));
        for (cual, estado) in dados {
            assert!((400..500).contains(&estado), "{cual}: {estado}");
        }
    }
    assert_eq!(prueba.foto(None).await, como_estaba.0);
    assert!(t.disco.todo() == como_estaba.1, "cambió el disco");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_sin_sesion_o_cerrada_da_401(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    poner_foto(&t.app, &t.dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let (salio, corrida) = (
        prueba.sesion(VENDEDOR, &aparato(4), 4).await,
        prueba.sesion(VENDEDOR, &aparato(5), 5).await,
    );
    prueba.cerrar_token(&salio, "salir").await;
    prueba.cerrar_token(&corrida, "cerrado_por_el_dueno").await;
    let como_estaba = (prueba.foto(None).await, t.disco.todo());
    let inventado = "f".repeat(64);
    for (token, dice) in [
        (None, SESION_CERRADA),
        (Some(&inventado), SESION_CERRADA),
        (Some(&salio), SESION_CERRADA),
        (Some(&corrida), CERRADA_POR_EL_DUENO),
    ] {
        let token = token.map(String::as_str);
        // La sesión se mira antes que la imagen y que el producto.
        for foto in [jpeg(2), b"no es una foto".to_vec(), vec![]] {
            for n in [1, 99] {
                let ruta = ruta_poner(n, 2, Some(1));
                let puesta = mandar(&t.app, "PUT", &ruta, token, foto.clone()).await;
                assert_eq!(puesta.par(), dice);
            }
        }
        for (metodo, ruta) in [
            ("DELETE", ruta_foto(&id(1), &foto_id(1))),
            ("GET", format!("/v1/fotos/{}", foto_id(1))),
        ] {
            let respuesta = pedir(&t.app, metodo, &ruta, token, None).await;
            assert_eq!(respuesta.par(), dice, "{metodo}");
        }
    }
    assert_eq!(prueba.foto(None).await, como_estaba.0);
    assert!(t.disco.todo() == como_estaba.1, "cambió el disco");
}

/// Un celular robado que esperaba su turno cuando el dueño lo cerró: ni pone ni quita.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_cerrada_mientras_esperaba_no_pone_ni_quita(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 2).await;
    poner_foto(&t.app, &t.dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    // Dos robados, para saber que los dos llegaron a esperar.
    let robados = [
        prueba.sesion(VENDEDOR, &aparato(4), 4).await,
        prueba.sesion(VENDEDOR, &aparato(5), 5).await,
    ];
    // Una foto que no termina de subir tiene tomada la fila.
    let (cuerpo, remitente) = a_medias(&jpeg(2)[..100]);
    let lenta = poniendo(&t.app, &t.dueno, (2, 2, None), cuerpo);
    remitente.espera_que_lo_lean().await;

    for robado in &robados {
        prueba.sin_usar(robado).await;
    }
    let poner = poniendo(&t.app, &robados[0], (1, 3, Some(1)), jpeg(3));
    let quitar = {
        let (app, robado) = (t.app.clone(), robados[1].clone());
        tokio::spawn(async move { quitar_foto(&app, &robado, 1, 1).await })
    };
    for robado in &robados {
        prueba.ya_la_uso(robado).await;
        prueba.cerrar_token(robado, "cerrado_por_el_dueno").await;
    }
    remitente.envia(&jpeg(2)[100..]);
    drop(remitente);

    lenta.await.unwrap().json(200);
    for pedido in [poner, quitar] {
        assert_eq!(pedido.await.unwrap().par(), CERRADA_POR_EL_DUENO);
    }
    assert_eq!(prueba.en_uso(BODEGA).await, [foto_id(1), foto_id(2)]);
    assert_eq!(t.disco.hay(BODEGA), [foto_id(1), foto_id(2)]);
}

/// Lo mismo al ver: la foto ni se lee.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_cerrada_mientras_esperaba_no_ve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    poner_foto(&t.app, &t.dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let robado = prueba.sesion(VENDEDOR, &aparato(4), 4).await;
    let hielo = t.disco.congela(Paso::Leer, Vez::La(1));
    let primera = viendo(&t.app, &t.dueno, 1);
    t.disco.llegan(Paso::Leer, 1).await;
    prueba.sin_usar(&robado).await;
    let espera = viendo(&t.app, &robado, 1);
    prueba.ya_la_uso(&robado).await;
    prueba.cerrar_token(&robado, "salir").await;
    drop(hielo);
    es_la(1, primera.await.unwrap().jpeg());
    assert_eq!(espera.await.unwrap().par(), SESION_CERRADA);
    assert_eq!(t.disco.van(Paso::Leer), 1);
}

// --- «Orden al poner» ---

/// Cuando hay varias razones para rechazar, manda la primera de la lista de `valores.md`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_orden_al_poner(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    poner_foto(&t.app, &t.dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    t.disco.quedan_libres(0);
    let ahora = producto(1, Some(1), 2);
    let mala = b"no es una foto".to_vec();
    let direccion_mala = format!("/v1/productos/{}/foto/no-es-uuid", id(99));
    let antes_malo = format!("{}?antes=no-es-uuid", ruta_poner(99, 2, None));
    for (ruta, token, foto, dice) in [
        // Dirección, antes que sesión.
        (direccion_mala, None, mala.clone(), PEDIDO_INVALIDO),
        (antes_malo, None, mala.clone(), PEDIDO_INVALIDO),
        // Sesión, antes que la imagen.
        (ruta_poner(99, 2, None), None, mala.clone(), SESION_CERRADA),
        // La imagen, antes que el producto.
        (
            ruta_poner(99, 2, None),
            Some(&t.dueno),
            mala.clone(),
            FOTO_INVALIDA,
        ),
        (ruta_poner(1, 2, None), Some(&t.dueno), mala, FOTO_INVALIDA),
        // El producto, antes que el lugar en el disco.
        (
            ruta_poner(99, 2, None),
            Some(&t.dueno),
            jpeg(2),
            PRODUCTO_NO_EXISTE,
        ),
        (
            ruta_poner(1, 2, Some(1)),
            Some(&t.dueno),
            jpeg(2),
            SIN_LUGAR,
        ),
    ] {
        let respuesta = mandar(&t.app, "PUT", &ruta, token.map(String::as_str), foto).await;
        assert_eq!(respuesta.par(), dice, "{ruta}");
    }
    // El choque, también antes que el lugar en el disco.
    let choca = poner_foto(&t.app, &t.dueno, 1, 2, None, &jpeg(2)).await;
    choque(&choca, FOTO_CAMBIADA, &ahora);
    assert_eq!(en_lista(&t.app, &t.dueno, 1).await, ahora);
}

// --- CA-12 ---

/// La app de antes guarda el producto sin decir nada de la foto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_guardar_desde_una_app_anterior_conserva_la_foto(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    poner_foto(&t.app, &t.dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    let nuevo = |nombre: &str, edicion: i32| con(datos(None, nombre, 500), "edicion", edicion);
    // Con la edición que vio antes de la foto: ponerla no choca con quien edita.
    let editado = guardar(&t.app, &t.vendedor, &id(1), nuevo("Uno", 1)).await;
    let editado = editado.json(200);
    assert_eq!(editado["foto"], foto_id(1));
    assert_eq!(editado["edicion"], 2);
    let costo = json!({ "datos": nuevo("Dos", 2), "costo": 300 });
    let editado = pedir(&t.app, "PUT", &ruta_dueno(1), Some(&t.dueno), Some(costo)).await;
    assert_eq!(editado.json(200)["producto"]["foto"], foto_id(1));
    // Y al revés: la foto se cambia sin haber visto esas ediciones, y no toca lo guardado.
    let cambiada = poner_foto(&t.app, &t.dueno, 1, 2, Some(1), &jpeg(2)).await;
    let cambiada = cambiada.json(200);
    assert_eq!(cambiada["nombre"], "Dos");
    assert_eq!(cambiada["precio"], 500);
    assert_eq!(cambiada["edicion"], 3);
    assert_eq!(cambiada["foto"], foto_id(2));
    // La foto no entra por la ruta de guardar, ni al crear ni al editar.
    let como_estaba = prueba.foto(None).await;
    for (n, cuerpo) in [(1, nuevo("Tres", 3)), (7, datos(None, "Siete", 100))] {
        let con_foto = con(cuerpo, "foto", foto_id(9));
        let respuesta = guardar(&t.app, &t.dueno, &id(n), con_foto).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO);
    }
    assert_eq!(prueba.foto(None).await, como_estaba);
}

/// Uno edita y otro pone la foto, a la vez: quedan las dos cosas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_editar_y_poner_a_la_vez_no_choca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = abrir(&prueba, 1).await;
    for ronda in 1..=20_u32 {
        let antes = (ronda > 1).then(|| ronda - 1);
        let foto = poniendo(&t.app, &t.dueno, (1, ronda, antes), jpeg(ronda));
        let nombre = format!("Nombre {ronda}");
        let cuerpo = con(datos(None, &nombre, 500), "edicion", ronda);
        let editado = guardar(&t.app, &t.vendedor, &id(1), cuerpo).await;
        editado.json(200);
        foto.await.unwrap().json(200);
        let ahora = en_lista(&t.app, &t.dueno, 1).await;
        assert_eq!(ahora["nombre"], nombre);
        assert_eq!(ahora["foto"], foto_id(ronda));
        assert_eq!(ahora["edicion"], ronda + 1);
    }
}
