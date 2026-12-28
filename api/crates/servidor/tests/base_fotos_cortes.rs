//! Spec 019, la base y el disco juntos: CA-8, «Si se corta», fila por fila, y lo que falla o se congela
//! en cada paso. Tras el siguiente «poner», en la carpeta solo quedan fotos en uso, y nunca un producto
//! con una foto que falta.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::sync::Arc;
use std::time::Duration;

use comun::fotos::*;
use comun::*;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinHandle;

const VECINA: &str = "0b0de6a0-0000-4000-8000-00000000000b";

/// Una bodega con ese disco, el producto 1 con la foto 1 y el producto 2 sin foto. Da su token.
async fn con_una_foto(prueba: &Prueba, disco: &Arc<Disco>) -> String {
    prueba.cuenta(BODEGA, CELULAR).await;
    for (n, codigo) in [(1, "7750000000014"), (2, "96385074")] {
        prueba
            .producto(BODEGA, &id(n), codigo, "Producto inventado", "unidad", 450)
            .await;
    }
    let token = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    prueba.foto_puesta(BODEGA, &id(1), &foto_id(1)).await;
    disco.sembrar(BODEGA, &foto_id(1), &jpeg(1));
    token
}

fn fotos(cuales: &[u32]) -> Vec<String> {
    cuales.iter().copied().map(foto_id).collect()
}

/// Ningún producto dice una foto cuyo archivo falta.
async fn ninguna_falta(prueba: &Prueba, disco: &Disco, caso: &str) {
    let hay: BTreeSet<String> = disco.hay(BODEGA).into_iter().collect();
    for foto in prueba.en_uso(BODEGA).await {
        assert!(hay.contains(&foto), "{caso}: falta el archivo de {foto}");
    }
}

fn cortar(pedido: &JoinHandle<Respuesta>) {
    pedido.abort();
}

/// Con el servidor detenido en cada paso, se corta. Uno nuevo, con el mismo disco y la misma base, ve
/// una de las dos fotos entera, y el siguiente «poner» deja la carpeta limpia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_se_corta_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Corte {
        AntesDeLimpiar,
        AntesDeEscribir,
        DespuesDeEscribir,
        EsperandoLaBase,
        DespuesDeConfirmar,
    }
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let mut esta = 1;
    for corte in [
        Corte::AntesDeLimpiar,
        Corte::AntesDeEscribir,
        Corte::DespuesDeEscribir,
        Corte::EsperandoLaBase,
        Corte::DespuesDeConfirmar,
    ] {
        let (llega, luego) = (esta + 1, esta + 2);
        let app = prueba.con_disco(&disco);
        // Cada «poner» limpia al empezar y al terminar.
        let (paso, vez) = match corte {
            Corte::AntesDeLimpiar => (Paso::DejarSolo, 1),
            Corte::DespuesDeConfirmar => (Paso::DejarSolo, 2),
            _ => (Paso::Guardar, 1),
        };
        let hielo = match corte {
            Corte::DespuesDeEscribir | Corte::EsperandoLaBase => {
                disco.congela_al_terminar(paso, Vez::La(vez))
            }
            _ => disco.congela(paso, Vez::La(vez)),
        };
        let esperadas = disco.van(paso) + vez;
        let pedido = poniendo(&app, &token, (1, llega, Some(esta)), jpeg(llega));
        disco.llegan(paso, esperadas).await;
        if corte == Corte::EsperandoLaBase {
            let candado = con_candado(&prueba).await;
            drop(hielo);
            assert!(detenidos(&prueba, 1, std::slice::from_ref(&pedido)).await);
            cortar(&pedido);
            assert!(matches!(pedido.await, Err(e) if e.is_cancelled()));
            candado.rollback().await.unwrap();
        } else {
            cortar(&pedido);
            assert!(matches!(pedido.await, Err(e) if e.is_cancelled()));
            drop(hielo);
        }
        disco.quieto().await;
        drop(app);
        if corte == Corte::DespuesDeConfirmar {
            // Se corta el pedido y no el programa: al soltarlo, la limpieza sí terminó. Se deja la de
            // antes, como habría quedado.
            disco.sembrar(BODEGA, &foto_id(esta), &jpeg(esta));
        }

        // «Queda».
        let caso = format!("{corte:?}");
        let app = prueba.con_disco(&disco);
        let queda = if corte == Corte::DespuesDeConfirmar {
            llega
        } else {
            esta
        };
        assert_eq!(prueba.en_uso(BODEGA).await, fotos(&[queda]), "{caso}");
        es_la(queda, ver_foto(&app, &token, queda).await.jpeg());
        ninguna_falta(&prueba, &disco, &caso).await;
        match corte {
            Corte::DespuesDeEscribir | Corte::EsperandoLaBase | Corte::DespuesDeConfirmar => {
                assert_eq!(
                    disco.hay(BODEGA),
                    fotos(&[esta, llega]),
                    "{caso}: sobra uno"
                );
            }
            // Por lo mismo, aquí pudo llegar a escribir.
            Corte::AntesDeLimpiar | Corte::AntesDeEscribir => {}
        }
        // La app no supo nada y repite: es la misma foto, o entra ahora.
        let repite = poner_foto(&app, &token, 1, llega, Some(esta), &jpeg(llega)).await;
        assert_eq!(repite.json(200)["foto"], foto_id(llega), "{caso}");
        // «Se arregla en el siguiente poner».
        let siguiente = poner_foto(&app, &token, 1, luego, Some(llega), &jpeg(luego)).await;
        assert_eq!(siguiente.json(200)["foto"], foto_id(luego), "{caso}");
        assert_eq!(disco.hay(BODEGA), fotos(&[luego]), "{caso}: quedó algo");
        esta = luego;
    }
}

/// Entre escribir el archivo y anotarlo, alguien cambió la foto (con otro servidor, por ejemplo): 409,
/// y sobra un archivo hasta el siguiente «poner».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_cambia_mientras_se_escribe_da_409(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    let hielo = disco.congela(Paso::Guardar, Vez::La(1));
    let pedido = poniendo(&app, &token, (1, 2, Some(1)), jpeg(2));
    disco.llegan(Paso::Guardar, 1).await;
    disco.sembrar(BODEGA, &foto_id(3), &jpeg(3));
    prueba.foto_puesta(BODEGA, &id(1), &foto_id(3)).await;
    drop(hielo);
    let respuesta = pedido.await.unwrap();
    let ahora = en_lista(&app, &token, 1).await;
    assert_eq!(ahora["foto"], foto_id(3));
    choque(&respuesta, FOTO_CAMBIADA, &ahora);
    es_la(3, ver_foto(&app, &token, 3).await.jpeg());
    poner_foto(&app, &token, 1, 4, Some(3), &jpeg(4))
        .await
        .json(200);
    assert_eq!(disco.hay(BODEGA), fotos(&[4]));
}

/// La base rechaza el cambio: 503, sigue la foto de antes, y al repetir entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_la_base_falla_al_final_sigue_la_de_antes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    let como_estaba = prueba.foto(None).await;
    romper_cambios(&prueba, "productos").await;
    let respuesta = poner_foto(&app, &token, 1, 2, Some(1), &jpeg(2)).await;
    assert_eq!(respuesta.par(), NO_DISPONIBLE);
    assert_eq!(quitar_foto(&app, &token, 1, 1).await.par(), NO_DISPONIBLE);
    assert_eq!(prueba.foto(None).await, como_estaba);
    es_la(1, ver_foto(&app, &token, 1).await.jpeg());
    reparar(&prueba, "productos").await;
    let respuesta = poner_foto(&app, &token, 1, 2, Some(1), &jpeg(2)).await;
    assert_eq!(respuesta.json(200)["foto"], foto_id(2));
    assert_eq!(disco.hay(BODEGA), fotos(&[2]));
}

/// Un disco que falla en un paso, sin congelarse. Los tres primeros van antes de anotar la foto: 503 y
/// todo sigue igual. En el último la foto nueva ya quedó: 200.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_el_disco_falla_en_un_paso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    for paso in [Paso::DejarSolo, Paso::Libre, Paso::Guardar] {
        let como_estaba = prueba.foto(None).await;
        disco.falla(paso, Vez::Todas, ErrorKind::PermissionDenied);
        let respuesta = poner_foto(&app, &token, 1, 2, Some(1), &jpeg(2)).await;
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{paso:?}");
        assert_eq!(prueba.foto(None).await, como_estaba, "{paso:?}");
        es_la(1, ver_foto(&app, &token, 1).await.jpeg());
        disco.se_repara();
    }

    disco.falla(Paso::DejarSolo, Vez::La(2), ErrorKind::PermissionDenied);
    let respuesta = poner_foto(&app, &token, 1, 2, Some(1), &jpeg(2)).await;
    assert_eq!(respuesta.json(200)["foto"], foto_id(2));
    assert_eq!(prueba.en_uso(BODEGA).await, fotos(&[2]));
    assert_eq!(disco.hay(BODEGA), fotos(&[1, 2]), "sobra la de antes");
    es_la(2, ver_foto(&app, &token, 2).await.jpeg());
    disco.se_repara();
    let otra_vez = poner_foto(&app, &token, 1, 2, Some(1), &jpeg(2)).await;
    assert_eq!(otra_vez.json(200)["foto"], foto_id(2));
    poner_foto(&app, &token, 1, 3, Some(2), &jpeg(3))
        .await
        .json(200);
    assert_eq!(disco.hay(BODEGA), fotos(&[3]));
}

/// La limpieza de un pedido que ya venció se destraba cuando otra foto acaba de entrar: no se la puede
/// llevar. Trae una lista de fotos en uso que ya es vieja.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_una_limpieza_que_se_destraba_tarde_no_borra_la_nueva(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    // La de antes de escribir: no entró. La de después de confirmar: ya quedó.
    let mut esta = 1;
    for vez in [1, 2] {
        let (trabada, nueva) = (esta + 1, esta + 2);
        let hielo = disco.congela(Paso::DejarSolo, Vez::La(vez));
        let respuesta = poner_foto(&app, &token, 1, trabada, Some(esta), &jpeg(trabada)).await;
        let veia = if vez == 1 {
            assert_eq!(respuesta.par(), NO_DISPONIBLE);
            esta
        } else {
            assert_eq!(respuesta.json(200)["foto"], foto_id(trabada));
            trabada
        };
        entra_al_destrabarse(&prueba, &disco, &app, &token, hielo, (nueva, Some(veia))).await;
        esta = nueva;
    }
    // La de quitar: ya se quitó.
    let hielo = disco.congela(Paso::DejarSolo, Vez::La(1));
    let quitada = quitar_foto(&app, &token, 1, esta).await;
    assert_eq!(quitada.json(200).get("foto"), None);
    entra_al_destrabarse(&prueba, &disco, &app, &token, hielo, (esta + 1, None)).await;
}

/// Con la limpieza trabada, la fila de fotos de la bodega sigue tomada: otra foto no entra. Al soltarla,
/// entra y queda con su archivo.
async fn entra_al_destrabarse(
    prueba: &Prueba,
    disco: &Disco,
    app: &axum::Router,
    token: &str,
    hielo: Hielo,
    (nueva, veia): (u32, Option<u32>),
) {
    let espera = poner_foto(app, token, 1, nueva, veia, &jpeg(nueva)).await;
    assert_eq!(espera.par(), NO_DISPONIBLE);
    drop(hielo);
    disco.quieto().await;
    ninguna_falta(prueba, disco, "al destrabarse").await;
    let entra = poner_foto(app, token, 1, nueva, veia, &jpeg(nueva)).await;
    assert_eq!(entra.json(200)["foto"], foto_id(nueva));
    es_la(nueva, ver_foto(app, token, nueva).await.jpeg());
    assert_eq!(disco.hay(BODEGA), fotos(&[nueva]));
}

/// Quitar borra el archivo enseguida, y solo ese. Si el disco falla la foto igual se quitó, y su archivo
/// se va con el siguiente «poner».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_quitar_borra_el_archivo_enseguida(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    disco.sembrar(VECINA, &foto_id(1), b"de la vecina");
    let app = prueba.con_disco(&disco);
    poner_foto(&app, &token, 2, 2, None, &jpeg(2))
        .await
        .json(200);
    let quitada = quitar_foto(&app, &token, 1, 1).await;
    assert_eq!(quitada.json(200).get("foto"), None);
    assert_eq!(disco.hay(BODEGA), fotos(&[2]));
    assert_eq!(disco.hay(VECINA), fotos(&[1]));

    disco.falla(Paso::DejarSolo, Vez::Todas, ErrorKind::PermissionDenied);
    let quitada = quitar_foto(&app, &token, 2, 2).await;
    assert_eq!(quitada.json(200).get("foto"), None);
    assert!(prueba.en_uso(BODEGA).await.is_empty());
    assert_eq!(ver_foto(&app, &token, 2).await.par(), FOTO_NO_EXISTE);
    assert_eq!(disco.hay(BODEGA), fotos(&[2]), "sobra uno");
    disco.se_repara();
    poner_foto(&app, &token, 1, 3, None, &jpeg(3))
        .await
        .json(200);
    assert_eq!(disco.hay(BODEGA), fotos(&[3]));
}

/// Repetir la que ya está: si su archivo está no se escribe nada, aunque no haya lugar. Si se perdió, se
/// escribe otra vez con las reglas de siempre, y la base no cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_repetir_la_que_ya_esta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    let ahora = en_lista(&app, &token, 1).await;
    let como_estaba = prueba.foto(None).await;
    disco.quedan_libres(0);
    let repetida = poner_foto(&app, &token, 1, 1, None, &jpeg(1)).await;
    assert_eq!(repetida.json(200), ahora);
    assert_eq!(disco.van(Paso::Guardar), 0);

    disco.perder(BODEGA, &foto_id(1));
    let sin_lugar = poner_foto(&app, &token, 1, 1, None, &jpeg(1)).await;
    assert_eq!(sin_lugar.par(), SIN_LUGAR);
    let mala = poner_foto(&app, &token, 1, 1, None, b"no es una foto").await;
    assert_eq!(mala.par(), FOTO_INVALIDA);
    disco.quedan_libres(LIBRE_MINIMO);
    let repetida = poner_foto(&app, &token, 1, 1, None, &jpeg(1)).await;
    assert_eq!(repetida.json(200), ahora);
    es_la(1, ver_foto(&app, &token, 1).await.jpeg());
    assert_eq!(disco.hay(BODEGA), fotos(&[1]));
    assert_eq!(prueba.foto(None).await, como_estaba);
}

/// Cada «poner» limpia lo de su bodega, y solo lo suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_limpia_su_carpeta_y_ninguna_otra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    for sobra in 50..60 {
        disco.sembrar(BODEGA, &foto_id(sobra), b"sobra");
        disco.sembrar(VECINA, &foto_id(sobra), b"de la vecina");
    }
    let app = prueba.con_disco(&disco);
    poner_foto(&app, &token, 2, 2, None, &jpeg(2))
        .await
        .json(200);
    // La del otro producto está en uso, y sigue.
    assert_eq!(disco.hay(BODEGA), fotos(&[1, 2]));
    assert_eq!(disco.hay(VECINA).len(), 10);
}

/// Cambiarla sin parar no llena el disco: siempre hay una por producto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cambiarla_sin_parar_no_acumula(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    for foto in 2..=30 {
        poner_foto(&app, &token, 1, foto, Some(foto - 1), &jpeg(foto))
            .await
            .json(200);
        assert_eq!(disco.hay(BODEGA), fotos(&[foto]));
        // Una que se quedó en el camino y llega cuando ya se cambió.
        if foto > 2 {
            let tarde = poner_foto(&app, &token, 1, foto - 2, None, &jpeg(foto - 2)).await;
            assert_eq!(tarde.estado, 409);
        }
    }
    // Ponerlas y quitarlas tampoco.
    quitar_foto(&app, &token, 1, 30).await.json(200);
    assert!(disco.hay(BODEGA).is_empty());
    poner_foto(&app, &token, 2, 31, None, &jpeg(31))
        .await
        .json(200);
    assert_eq!(disco.hay(BODEGA), fotos(&[31]));
}

/// «Si el archivo falta por un respaldo viejo o un disco dañado, `GET` da 404, y se puede poner otra o
/// quitarla». Un error de lectura es otra cosa: 503.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_si_el_archivo_falta_o_no_se_lee(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let token = con_una_foto(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    disco.falla(Paso::Leer, Vez::La(1), ErrorKind::PermissionDenied);
    assert_eq!(ver_foto(&app, &token, 1).await.par(), NO_DISPONIBLE);
    es_la(1, ver_foto(&app, &token, 1).await.jpeg());

    disco.perder(BODEGA, &foto_id(1));
    assert_eq!(ver_foto(&app, &token, 1).await.par(), FOTO_NO_EXISTE);
    poner_foto(&app, &token, 1, 2, Some(1), &jpeg(2))
        .await
        .json(200);
    es_la(2, ver_foto(&app, &token, 2).await.jpeg());

    disco.perder(BODEGA, &foto_id(2));
    let quitada = quitar_foto(&app, &token, 1, 2).await;
    assert_eq!(quitada.json(200).get("foto"), None);
}

// --- CA-10 ---

/// Doce bodegas, cada una con el producto 1 y su foto. Da sus tokens.
async fn doce(prueba: &Prueba, disco: &Disco) -> Vec<String> {
    let mut tokens = Vec::new();
    for n in 0..12 {
        let bodega = format!("0b0de6a0-0000-4000-8000-0000000001{n:02}");
        let celular = format!("9004804{n:02}");
        prueba.cuenta(&bodega, &celular).await;
        prueba
            .producto(
                &bodega,
                &id(1),
                "96385074",
                "Producto inventado",
                "unidad",
                450,
            )
            .await;
        prueba.foto_puesta(&bodega, &id(1), &foto_id(1)).await;
        disco.sembrar(&bodega, &foto_id(1), &jpeg(1));
        tokens.push(prueba.sesion(&celular, &aparato(n), n + 1).await);
    }
    tokens
}

/// 5 segundos por la fila, otros tantos por el turno y dos pasos con el disco, con algo de aire.
const LO_MAXIMO: Duration = Duration::from_secs(20);

/// Quien no tiene a nadie delante espera al disco 2.5 segundos, y ahí se le dice que no.
async fn un_plazo(no_disponible: impl Future<Output = bool>) {
    let inicio = std::time::Instant::now();
    assert!(no_disponible.await, "no dijo «no_disponible»");
    let tardo = inicio.elapsed();
    let plazo = Duration::from_millis(2_400)..Duration::from_millis(4_500);
    assert!(plazo.contains(&tardo), "tardó {tardo:?}");
}

/// Con el disco congelado se entra con el PIN y se vende como siempre.
async fn sigue_lo_demas(app: &axum::Router, token: &str, v: u32) {
    let inicio = std::time::Instant::now();
    let una = venta(&[linea(1, 1, 450)], yape(), 450);
    vender(app, token, v, una).await.json(201);
    assert!(
        inicio.elapsed() < Duration::from_secs(1),
        "vender tardó {:?}",
        inicio.elapsed()
    );
    let inicio = std::time::Instant::now();
    ingresar(app, "900480411", PIN).await.token(201);
    assert!(
        inicio.elapsed() < Duration::from_secs(2),
        "entrar tardó {:?}",
        inicio.elapsed()
    );
}

/// Leer: 8 a la vez en todo el servidor. Los demás esperan su turno sin llegar al disco, y lo trabado
/// sigue contando aunque su pedido ya haya vencido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_10_ver_con_el_disco_congelado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let tokens = doce(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    // En caliente: la primera venta y el primer ingreso abren conexiones.
    sigue_lo_demas(&app, &tokens[0], 1).await;
    let hielo = disco.congela(Paso::Leer, Vez::Todas);
    let sola = viendo(&app, &tokens[11], 1);
    un_plazo(async { sola.await.unwrap().par() == NO_DISPONIBLE }).await;
    for ronda in 0..2 {
        let inicio = std::time::Instant::now();
        let pedidos: Vec<_> = tokens
            .iter()
            .flat_map(|token| [token; 3])
            .map(|token| viendo(&app, token, 1))
            .collect();
        disco.llegan(Paso::Leer, 8).await;
        sigue_lo_demas(&app, &tokens[ronda], 10 + ronda as u32).await;
        for pedido in pedidos {
            assert_eq!(pedido.await.unwrap().par(), NO_DISPONIBLE);
        }
        assert!(inicio.elapsed() < LO_MAXIMO, "{:?}", inicio.elapsed());
        assert_eq!(disco.dentro(&[Paso::Leer]), 8, "ronda {ronda}");
        assert_eq!(disco.van(Paso::Leer), 8, "ronda {ronda}");
    }
    disco.se_repara();
    drop(hielo);
    disco.quieto().await;
    // Los turnos volvieron todos.
    for token in &tokens {
        es_la(1, ver_foto(&app, token, 1).await.jpeg());
    }
}

/// Poner, congelado en cada uno de sus pasos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_10_poner_con_el_disco_congelado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let tokens = doce(&prueba, &disco).await;
    let app = prueba.con_disco(&disco);
    sigue_lo_demas(&app, &tokens[0], 1).await;
    let pasos = [Paso::DejarSolo, Paso::Libre, Paso::Guardar];
    for (n, paso) in (0..).zip(pasos) {
        let foto = n + 2;
        let hielo = disco.congela(paso, Vez::Todas);
        let sola = poniendo(&app, &tokens[11], (1, foto, Some(1)), jpeg(foto));
        un_plazo(async { sola.await.unwrap().par() == NO_DISPONIBLE }).await;
        let mut trabados = Vec::new();
        for ronda in 0..2 {
            let inicio = std::time::Instant::now();
            let ya = disco.van(paso);
            let pedidos: Vec<_> = tokens
                .iter()
                .flat_map(|token| [token; 2])
                .map(|token| poniendo(&app, token, (1, foto, Some(1)), jpeg(foto)))
                .collect();
            if ronda == 0 {
                disco.llegan(paso, ya + 1).await;
            }
            sigue_lo_demas(&app, &tokens[ronda], 10 * (n + 1) + ronda as u32).await;
            for pedido in pedidos {
                assert_eq!(pedido.await.unwrap().par(), NO_DISPONIBLE, "{paso:?}");
            }
            assert!(inicio.elapsed() < LO_MAXIMO, "{:?}", inicio.elapsed());
            let todos = [Paso::DejarSolo, Paso::Libre, Paso::Guardar, Paso::Leer];
            trabados.push(disco.dentro(&todos));
        }
        // Ocho trabajos de disco a la vez en todo el servidor.
        assert!(trabados.iter().all(|t| *t <= 8), "{paso:?}: {trabados:?}");
        disco.se_repara();
        drop(hielo);
        disco.quieto().await;
        for bodega in 0..12 {
            let bodega = format!("0b0de6a0-0000-4000-8000-0000000001{bodega:02}");
            assert_eq!(prueba.en_uso(&bodega).await, fotos(&[1]), "{paso:?}");
        }
    }
    // Los turnos volvieron todos, y a nadie le falta su foto.
    for token in &tokens {
        es_la(1, ver_foto(&app, token, 1).await.jpeg());
        let puesta = poner_foto(&app, token, 1, 9, Some(1), &jpeg(9)).await;
        assert_eq!(puesta.json(200)["foto"], foto_id(9));
        es_la(9, ver_foto(&app, token, 9).await.jpeg());
    }
}
