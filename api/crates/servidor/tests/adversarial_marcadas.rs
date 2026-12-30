//! Ataques a la entrega con la sesión cerrada y a las ventas marcadas (spec 014, A1): que un token
//! cerrado sirva para algo más, que una venta se pierda o entre a nombre de otro, y que una rara no
//! llegue al dueño.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use comun::vendedores::RETIRADO;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480319";
const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const PIN_NUEVO: &str = "702945";
const HORA: i64 = 60 * MINUTO;

const LECHE: u32 = 1;

/// Una bodega de hace 90 días con un vendedor, una clienta y leche contada hace mucho.
async fn bodega(prueba: &Prueba) -> Router {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.desde_hace(BODEGA, "90 days").await;
    prueba
        .producto(BODEGA, &id(LECHE), "7751271021975", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(BODEGA, &id(LECHE), "correccion", "conteo", 1_000)
        .await;
    prueba.cliente(BODEGA, 1, "Clienta inventada", None).await;
    prueba.anotado_a_las(reloj() - 89 * DIA).await;
    prueba.servidor(CLAVE)
}

/// La sesión `n` de esa persona, en ese celular y desde esa hora.
async fn sesion(prueba: &Prueba, n: u32, celular: &str, en: u32, entro: i64) -> String {
    let abierta = Abierta {
        n,
        celular,
        aparato: en,
        modelo: None,
        entro,
        usado: reloj(),
    };
    prueba.abrir(&abierta).await
}

fn una_leche() -> Value {
    venta(&[linea(LECHE, 1, 450)], yape(), 450)
}

/// «Otro monto» con el total mal declarado: llega marcada siempre.
fn rara() -> Value {
    venta(&[otro_monto(100)], yape(), 900)
}

// --- El celular robado ---

/// El celular guarda también el pase de la vez anterior, de cuando se tocó «Salir» (`pases`). El dueño
/// le quita el acceso a ese celular, y él inventa una venta enviándola con el pase viejo: tiene que
/// llegar marcada igual, porque «lo que llega de un celular al que el dueño le quitó el acceso va
/// siempre marcado».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_celular_apartado_no_se_libra_con_su_pase_viejo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 30 * DIA).await;
    let viejo = sesion(&prueba, 2, VENDEDOR, 2, ya - 20 * DIA).await;
    assert_eq!(salir(&app, &viejo).await.estado, 204);
    let ultimo = entrar(&app, VENDEDOR, 2, json!({})).await.token(201);
    let celulares = ver_celulares(&app, &dueno).await.json(200);
    let robado = cuales(&celulares["celulares"])
        .into_iter()
        .find(|cual| *cual != sesion_id(1))
        .unwrap();
    cerrar_celular(&app, &dueno, &robado).await.json(200);
    assert_eq!(listar(&app, &ultimo).await.par(), CERRADA_POR_EL_DUENO);

    let inventada = |v: i64| hecha_a_las(una_leche(), ya - v * DIA);
    entregada(&vender(&app, &ultimo, 1, inventada(1)).await, 201, 1, 450);
    entregada(&vender(&app, &viejo, 2, inventada(2)).await, 201, 2, 450);
    let vistas = ver_marcadas(&app, &dueno, None).await.json(200);
    let marcas = [1, 2].map(async |v| prueba.quedo(v).await.unwrap().marcas);
    let [con_el_ultimo, con_el_viejo] = marcas;
    assert_eq!(con_el_ultimo.await, ["tras_un_cierre"]);
    assert_eq!(
        con_el_viejo.await,
        ["tras_un_cierre"],
        "el dueño no se entera de la venta que llegó con el pase viejo: ve {}",
        vistas["nuevas"]
    );
}

/// El ladrón toca «Salir» justo antes de que el dueño toque «Cerrar» en su lista. Al dueño se le dice que
/// ese celular quedó cerrado, y lo que llegue de él tiene que ir marcado igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_celular_apartado_no_se_libra_saliendo_antes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 30 * DIA).await;
    let robado = sesion(&prueba, 2, VENDEDOR, 2, ya - 20 * DIA).await;
    let lista = ver_celulares(&app, &dueno).await.json(200);
    assert!(cuales(&lista["celulares"]).contains(&sesion_id(2)));
    assert_eq!(salir(&app, &robado).await.estado, 204);
    let r = cerrar_celular(&app, &dueno, &sesion_id(2)).await.json(200);
    assert_eq!(cuales(&r["celulares"]), [sesion_id(1)]);

    let inventada = hecha_a_las(una_leche(), ya - 2 * DIA);
    entregada(&vender(&app, &robado, 1, inventada).await, 201, 1, 450);
    assert_eq!(prueba.quedo(1).await.unwrap().marcas, ["tras_un_cierre"]);
}

/// Un vendedor que tocó «Salir» y después fue retirado: su pase viejo no tiene el motivo `retirado`, y
/// lo que invente con él también tiene que llegar marcado (RF-088: «entran marcadas»).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_retirado_no_se_libra_con_un_pase_de_antes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let viejo = sesion(&prueba, 2, VENDEDOR, 2, ya - 20 * DIA).await;
    prueba.cerrada(2, "salir", ya - 10 * DIA).await;
    sesion(&prueba, 3, VENDEDOR, 3, ya - 9 * DIA).await;
    prueba.cerrada(3, "retirado", ya - DIA).await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    let inventada = hecha_a_las(una_leche(), ya - 12 * DIA);
    let r = vender(&app, &viejo, 1, inventada).await;
    if r.estado == 201 {
        assert_eq!(prueba.quedo(1).await.unwrap().marcas, ["tras_un_cierre"]);
    }
}

/// Con el token cerrado, ni anular su propia venta, ni verla con `HEAD`, ni una ruta escrita de otra
/// forma. Y nada de lo que contesta el servidor dice el `dispositivo`, que serviría para copiarlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_token_cerrado_solo_vende(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 10 * DIA).await;
    let cerrada = sesion(&prueba, 2, CELULAR, 2, ya - 10 * DIA).await;
    prueba.cerrada(2, "retirado", ya - HORA).await;
    let suya = venta(&[linea(LECHE, 1, 450)], fiado(1), 450);
    let entro = vender(&app, &cerrada, 1, suya.clone()).await;
    entregada(&entro, 201, 1, 450);
    let otra = vender(&app, &cerrada, 1, con(suya.clone(), "total", 451)).await;
    assert_eq!(otra.par(), VENTA_YA_GUARDADA);
    let antes = prueba.foto(None).await;
    assert_eq!(anular(&app, &cerrada, 1).await.par(), RETIRADO);
    let venta_1 = ruta_venta(1);
    let mayusculas = venta_1.replace("7e47a000", "7E47A000");
    for (metodo, ruta) in [
        ("HEAD", "/v1/productos".to_owned()),
        ("HEAD", "/v1/dueno/ventas-marcadas".to_owned()),
        ("HEAD", venta_1.clone()),
        ("GET", mayusculas),
        ("GET", format!("{venta_1}/")),
        ("GET", format!("{venta_1}%2Fanulacion")),
        ("POST", venta_1.clone()),
        ("PATCH", venta_1.clone()),
        ("PUT", format!("{venta_1}/anulacion/")),
        (
            "PUT",
            format!("{venta_1}/../../dueno/ventas-marcadas/revision"),
        ),
    ] {
        let cuerpo = (metodo == "PUT").then(|| json!({ "hasta": 9, "hora": ya }));
        let r = pedir(&app, metodo, &ruta, Some(&cerrada), cuerpo).await;
        assert!(
            [400, 401, 404, 405].contains(&r.estado),
            "{metodo} {ruta}: {}",
            r.estado
        );
        assert!(!r.texto.contains("Leche"), "{metodo} {ruta}");
    }
    assert_eq!(prueba.foto(None).await, antes);
    for r in [
        entro,
        otra,
        vender(&app, &dueno, 2, suya).await,
        ver_marcadas(&app, &dueno, None).await,
        ver_celulares(&app, &dueno).await,
        ver_venta(&app, &dueno, 1).await,
    ] {
        assert!(!r.texto.contains(&aparato(1)[..8]), "{}", r.texto);
    }
}

// --- Horas elegidas ---

/// Todas las combinaciones de `hora` y `reloj` en los bordes del contrato, con la sesión abierta y con
/// la cerrada: nunca un error del servidor, la hora queda entre el inicio de la sesión y ahora, y se
/// guarda lo que dijo el celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn horas_y_relojes_en_los_bordes(_: PgPoolOptions, conexion: PgConnectOptions) {
    const FIN: i64 = 253_402_300_799_999;
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let entro = ya - 10 * DIA;
    let abierta = sesion(&prueba, 1, CELULAR, 1, entro).await;
    let cerrada = sesion(&prueba, 2, CELULAR, 2, entro).await;
    prueba.cerrada(2, "cerrado_por_el_dueno", ya - DIA).await;
    let relojes = [0, 1, entro, ya - 2 * DIA, ya, FIN - 1, FIN];
    let mut v = 0;
    for token in [&abierta, &cerrada] {
        for hora in relojes {
            for reloj_suyo in relojes {
                v += 1;
                let cuerpo = con(con(una_leche(), "hora", hora), "reloj", reloj_suyo);
                let caso = format!("{v}: {hora} {reloj_suyo}");
                let r = vender(&app, token, v, cuerpo.clone()).await;
                assert_eq!(r.estado, 201, "{caso}: {}", r.texto);
                assert_eq!(vender(&app, token, v, cuerpo).await.estado, 200, "{caso}");
                let quedo = prueba.quedo(v).await.unwrap();
                assert!((entro..=reloj()).contains(&quedo.hora), "{caso}");
                assert_eq!(quedo.hora_celular, hora, "{caso}");
                let marcada = quedo.marcas.contains(&"tras_un_cierre".to_owned());
                assert_eq!(marcada, *token == cerrada, "{caso}");
            }
        }
    }
    for (hora, reloj_suyo) in [(-1, ya), (ya, -1), (FIN + 1, ya), (i64::MAX, i64::MIN)] {
        let cuerpo = con(con(una_leche(), "hora", hora), "reloj", reloj_suyo);
        let r = vender(&app, &cerrada, 900, cuerpo).await;
        assert!([400, 422].contains(&r.estado), "{hora}: {}", r.estado);
    }
    assert_eq!(prueba.quedo(900).await.map(|q| q.hora), None);
}

/// El celular estaba 40 segundos atrasado al entrar, vendió enseguida y la hora se corrigió sola antes de
/// enviar. La cuenta cae unos segundos antes del ingreso, en la sesión de la que salió hace 20 días: la
/// venta es real y no puede rechazarse por eso.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_hora_se_corrige_sola_recien_entrado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    sesion(&prueba, 2, VENDEDOR, 2, ya - 40 * DIA).await;
    prueba.cerrada(2, "salir", ya - 20 * DIA).await;
    let nueva = sesion(&prueba, 3, CELULAR, 2, ya - 30_000).await;
    // Se hizo a los 10 segundos de entrar, y él marcaba 40 menos.
    let cuerpo = hecha_a_las(una_leche(), ya - 20_000 - 40_000);
    let r = vender(&app, &nueva, 1, cuerpo).await;
    assert_eq!(r.estado, 201, "{}", r.texto);
    assert_eq!(prueba.quedo(1).await.unwrap().persona, CELULAR);
}

/// «De qué sesión es una venta» y «Tras un cierre», escritas aquí otra vez desde `valores.md`: quién
/// vendió, y si entra marcada, sin marca o no entra.
fn segun_la_tabla(sesiones: &[Una], envia: usize, calculada: i64) -> Option<(&'static str, bool)> {
    let la_que_envia = sesiones[envia];
    let abierta_a_esa_hora = |s: &Una| s.cierre.is_none_or(|cierre| cierre >= calculada);
    let suya = if calculada >= la_que_envia.inicio {
        la_que_envia
    } else {
        let faltaba = la_que_envia.inicio - calculada;
        let antes = || sesiones.iter().filter(|s| s.inicio <= calculada).copied();
        antes()
            .filter(abierta_a_esa_hora)
            .max_by_key(|s| s.inicio)
            .or_else(|| {
                let ultima = antes().max_by_key(|s| (s.cierre, s.inicio))?;
                // Regla 3: la que envía empezaba enseguida, y la otra se cerró hace rato.
                let hace_rato = calculada - ultima.cierre? > 5 * MINUTO;
                (faltaba > 5 * MINUTO || !hace_rato).then_some(ultima)
            })
            .unwrap_or(la_que_envia)
    };
    let despues = suya.cierre.map_or(i64::MIN, |cierre| calculada - cierre);
    let apartado = la_que_envia.cierre.is_some() && la_que_envia.motivo != "salir";
    (despues <= 3 * DIA).then_some((suya.persona, despues > 5 * MINUTO || apartado))
}

#[derive(Clone, Copy)]
struct Una {
    persona: &'static str,
    inicio: i64,
    cierre: Option<i64>,
    motivo: &'static str,
}

/// Diez sesiones al azar que se pisan en un mismo celular, de dos personas, y 25 ventas por celular
/// enviadas con cualquiera de ellas: cada una queda a nombre de quien dice la tabla, marcada solo si
/// toca, y las que no caben dan 422 sin guardar nada. El azar es siempre el mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn sesiones_que_se_pisan_al_azar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let mut semilla = 20_261_226_u64;
    let mut azar = |hasta: i64| {
        semilla = semilla
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from(semilla >> 33).unwrap() % hasta
    };
    let (mut v, mut casos) = (0, [0; 3]);
    for vuelta in 1..=6_u32 {
        let ya = reloj();
        let mut sesiones = Vec::new();
        for _ in 0..10 {
            // En punto y con cierres a los 30 minutos: ninguna hora de venta cae justo en un borde.
            let hace = 24 + azar(20 * 24);
            let dura = azar(hace.min(8 * 24));
            sesiones.push(Una {
                persona: [CELULAR, VENDEDOR][usize::try_from(azar(2)).unwrap()],
                inicio: ya - hace * HORA,
                cierre: (azar(6) > 0).then_some(ya - (hace - dura) * HORA + 30 * MINUTO),
                motivo: ["salir", "cerrado_por_el_dueno"][usize::try_from(azar(2)).unwrap()],
            });
        }
        let mut tokens = Vec::new();
        for (n, una) in (vuelta * 100..).zip(&sesiones) {
            tokens.push(sesion(&prueba, n, una.persona, vuelta, una.inicio).await);
            if let Some(cierre) = una.cierre {
                prueba.cerrada(n, una.motivo, cierre).await;
            }
        }
        for _ in 0..25 {
            v += 1;
            let envia = usize::try_from(azar(10)).unwrap();
            // Una de cada cinco, 3 minutos antes de que empiece la que la envía.
            let hora = if azar(5) == 0 {
                sesiones[envia].inicio - 3 * MINUTO
            } else {
                ya - azar(22 * 24) * HORA - 15 * MINUTO
            };
            let r = vender(&app, &tokens[envia], v, hecha_a_las(una_leche(), hora)).await;
            let quedo = prueba.quedo(v).await;
            let caso = format!("celular {vuelta}, venta {v}");
            let Some((persona, marcada)) = segun_la_tabla(&sesiones, envia, hora) else {
                assert_eq!(r.par(), FUERA_DE_PLAZO, "{caso}");
                assert!(quedo.is_none(), "{caso}");
                casos[0] += 1;
                continue;
            };
            assert_eq!(r.estado, 201, "{caso}: {}", r.texto);
            let quedo = quedo.unwrap();
            assert_eq!(quedo.persona, persona, "{caso}");
            let tras = quedo.marcas.contains(&"tras_un_cierre".to_owned());
            assert_eq!(tras, quedo.cierre.is_some(), "{caso}");
            // Si al celular le quitaron el acceso alguna vez, un pase viejo puede marcar de más.
            let de_un_apartado = sesiones[envia].cierre.is_some()
                && sesiones
                    .iter()
                    .any(|s| s.cierre.is_some() && s.motivo != "salir");
            if marcada || !de_un_apartado {
                assert_eq!(tras, marcada, "{caso}");
            }
            casos[1 + usize::from(marcada)] += 1;
        }
    }
    assert!(casos.iter().all(|n| *n >= 10), "{casos:?}");
}

// --- Entregas que se cruzan ---

/// La misma venta sale a la vez con el token cerrado y con la sesión nueva de otra persona en ese
/// celular, por dos servidores: entra una vez, a nombre de quien la hizo y a su hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_entrega_y_el_ingreso_envian_la_misma(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let cerrada = sesion(&prueba, 2, VENDEDOR, 2, ya - 10 * DIA).await;
    prueba.cerrada(2, "salir", ya - HORA).await;
    let nueva = sesion(&prueba, 3, CELULAR, 2, ya - MINUTO).await;
    let servidores = [app.clone(), prueba.servidor(CLAVE)];
    for v in 1..=6 {
        // Unas de antes del cierre y otras de entre el cierre y el ingreso.
        let hora = ya - 2 * HORA + i64::from(v) * 18 * MINUTO;
        let fiada = venta(&[linea(LECHE, 1, 450)], fiado(1), 450);
        let cuerpo = hecha_a_las(fiada, hora);
        let mut dos = vec![(&*cerrada, v, cuerpo.clone()), (&*nueva, v, cuerpo)];
        if v % 2 == 0 {
            dos.reverse();
        }
        let r = vender_a_la_vez(&prueba, &servidores, dos).await;
        assert_eq!(estados(&r), [200, 201], "{v}");
        let quedo = prueba.quedo(v).await.unwrap();
        assert_eq!(quedo.persona, VENDEDOR, "{v}");
        let corrida = quedo.hora - hora;
        assert!((-2..60_000).contains(&corrida), "{v}: {corrida}");
        assert_eq!(
            quedo.marcas.is_empty(),
            hora <= ya - HORA + 5 * MINUTO,
            "{v}"
        );
    }
    assert_eq!(
        prueba.filas("SELECT stock::text FROM productos").await,
        ["994"]
    );
}

/// Cambiar el PIN en medio de la entrega de 24 ventas: cada una entra entera o da 401, ninguna de las
/// enviadas después del cambio entra, y el dueño ve todas las que entraron.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cambiar_el_pin_en_medio_de_la_entrega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 10 * DIA).await;
    let robado = sesion(&prueba, 2, CELULAR, 2, ya - 10 * DIA).await;
    prueba.cerrada(2, "cerrado_por_el_dueno", ya - HORA).await;
    let otro = prueba.servidor(CLAVE);
    let entrega = |v: u32, app: &Router| {
        let (app, robado) = (app.clone(), robado.clone());
        let cuerpo = hecha_a_las(una_leche(), ya - 2 * HORA);
        tokio::spawn(async move { vender(&app, &robado, v, cuerpo).await })
    };
    let mut ventas: Vec<_> = (1..=12).map(|v| entrega(v, &app)).collect();
    let cambio = {
        let (otro, dueno) = (otro.clone(), dueno.clone());
        tokio::spawn(async move { cambiar_pin(&otro, &dueno, PIN, PIN_NUEVO).await })
    };
    ventas.extend((13..=24).map(|v| entrega(v, &otro)));
    assert_eq!(cambio.await.unwrap().estado, 204);
    let mut entraron = 0;
    for (v, venta) in (1..).zip(ventas) {
        let r = venta.await.unwrap();
        if r.estado == 201 {
            entregada(&r, 201, v, 450);
            entraron += 1;
        } else {
            assert_eq!(r.par(), CERRADA_POR_EL_DUENO, "{v}");
            assert!(prueba.quedo(v).await.is_none(), "{v}");
        }
    }
    for (v, app) in [(31, &app), (32, &otro)] {
        let r = entrega(v, app).await.unwrap();
        assert_eq!(r.par(), CERRADA_POR_EL_DUENO, "{v}");
    }
    let vistas = ver_marcadas(&app, &dueno, None).await.json(200);
    assert_eq!(vistas["nuevas"], entraron);
}

// --- Revisar mientras llegan ---

/// El dueño mira la lista una y otra vez mientras entran raras por dos servidores. Lo que diga `hasta`
/// tiene que ser la primera de esa misma lista: si fuera más, «Ya revisé» daría por vista una que no
/// salió en la pantalla.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_lista_no_promete_mas_de_lo_que_muestra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 10 * DIA).await;
    let cerrada = sesion(&prueba, 2, VENDEDOR, 2, ya - 10 * DIA).await;
    prueba.cerrada(2, "retirado", ya - HORA).await;
    let otro = prueba.servidor(CLAVE);
    let entregas: Vec<_> = [app.clone(), otro.clone()]
        .into_iter()
        .zip([0, 100])
        .map(|(app, desde)| {
            let cerrada = cerrada.clone();
            tokio::spawn(async move {
                for v in desde + 1..=desde + 60 {
                    vender(&app, &cerrada, v, rara()).await.json(201);
                }
            })
        })
        .collect();
    let mut paginas = Vec::new();
    while !entregas.iter().all(tokio::task::JoinHandle::is_finished) {
        paginas.push(ver_marcadas(&app, &dueno, None).await.json(200));
    }
    for entrega in entregas {
        entrega.await.unwrap();
    }
    paginas.push(ver_marcadas(&app, &dueno, None).await.json(200));
    for pagina in &paginas {
        let ventas = pagina["ventas"].as_array().unwrap();
        let Some(primera) = ventas.first() else {
            assert_eq!(
                (&pagina["nuevas"], &pagina["hasta"]),
                (&json!(0), &json!(0))
            );
            continue;
        };
        let suya = format!(
            "SELECT version::text FROM ventas WHERE id = {}",
            primera["venta"]["id"].to_string().replace('"', "'")
        );
        let version = prueba.filas(&suya).await[0].parse::<i64>().unwrap();
        assert_eq!(pagina["hasta"], version, "{} páginas", paginas.len());
        let hasta_ahi = format!("SELECT count(*)::text FROM ventas WHERE version <= {version}");
        let hay = prueba.filas(&hasta_ahi).await[0].parse::<i64>().unwrap();
        assert_eq!(pagina["nuevas"], hay);
    }
}

// --- Todo a la vez ---

/// Entregas con el token cerrado, ventas, anulaciones, conteos, revisiones y un cierre, a la vez y por
/// tres servidores: nada se traba, ninguna venta se pierde ni entra dos veces, y ninguna rara queda sin
/// contar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todo_a_la_vez_no_se_traba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 10 * DIA).await;
    let vende = sesion(&prueba, 2, VENDEDOR, 2, ya - 10 * DIA).await;
    let cerrada = sesion(&prueba, 3, VENDEDOR, 3, ya - 10 * DIA).await;
    prueba.cerrada(3, "retirado", ya - HORA).await;
    let servidores = [app.clone(), prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let mut juntos = Vec::new();
    for n in 1..=20_u32 {
        let app = servidores[n as usize % 3].clone();
        let (dueno, vende, cerrada) = (dueno.clone(), vende.clone(), cerrada.clone());
        juntos.push(tokio::spawn(async move {
            let vieja = hecha_a_las(una_leche(), ya - 2 * HORA);
            let fiada = venta(&[linea(LECHE, 1, 450)], fiado(1), 450);
            let habia = 1_000 - i64::from(n);
            let conteo = correccion(LECHE, habia, habia + 1, Some("conteo"));
            let (uno, dos, tres, cuatro, conteo) = tokio::join!(
                vender(&app, &cerrada, n, vieja.clone()),
                vender(&app, &cerrada, n, vieja),
                vender(&app, &vende, 100 + n, fiada),
                revisar_marcadas(&app, &dueno, 0),
                corregir(&app, &dueno, n, conteo),
            );
            // Si el stock ya no era ese, 409: nunca 503.
            assert!([201, 409].contains(&conteo.estado), "{}", conteo.texto);
            let cinco = anular(&app, &dueno, 100 + n).await;
            let seis = ver_marcadas(&app, &dueno, None).await;
            let siete = if n == 10 {
                cerrar_celular(&app, &dueno, &sesion_id(2)).await
            } else {
                ver_celulares(&app, &dueno).await
            };
            [uno, dos, tres, cuatro, cinco, seis, siete].map(|r| r.estado)
        }));
    }
    for (n, varios) in (1..).zip(juntos) {
        let [uno, dos, tres, cuatro, cinco, seis, siete] = varios.await.unwrap();
        assert_eq!(uno.min(dos), 200, "{n}");
        assert_eq!(uno.max(dos), 201, "{n}");
        assert_eq!(
            [tres, cuatro, cinco, seis, siete],
            [201, 200, 201, 200, 200],
            "{n}"
        );
    }
    let hay = "SELECT count(*) || '|' || count(*) FILTER (WHERE marcas <> '{}') FROM ventas";
    let raras = prueba.filas(hay).await[0].clone();
    let (todas, raras) = raras.split_once('|').unwrap();
    assert_eq!(todas, "40");
    let vistas = ver_marcadas(&app, &dueno, None).await.json(200);
    assert_eq!(vistas["nuevas"].to_string(), raras);
}

// --- Otra bodega ---

/// Un token cerrado manda 300 ventas a la vez. Otra bodega vende, mira y entra en 3 segundos cada cosa, y
/// el dueño lo corta cambiando su PIN en ese mismo tiempo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_avalancha_cerrada_no_frena_a_otra_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 10 * DIA).await;
    let cerrada = sesion(&prueba, 2, CELULAR, 2, ya - 10 * DIA).await;
    prueba.cerrada(2, "cerrado_por_el_dueno", ya - HORA).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ajena = prueba.sesion(OTRO_CELULAR, &aparato(9), 9).await;
    let avalancha: Vec<_> = (1..=300)
        .map(|v| {
            let (app, cerrada) = (app.clone(), cerrada.clone());
            tokio::spawn(async move { vender(&app, &cerrada, v, rara()).await.estado })
        })
        .collect();
    let mut peor = Duration::ZERO;
    let mut pasos = Vec::new();
    for v in 1..=5 {
        let inicio = Instant::now();
        let normal = venta(&[otro_monto(100)], yape(), 100);
        vender(&app, &ajena, v, normal).await.json(201);
        let vendio = inicio.elapsed();
        listar(&app, &ajena).await.json(200);
        let las_dos = inicio.elapsed();
        pasos.push(format!(
            "venta {v} {vendio:?}, lista {:?}",
            las_dos - vendio
        ));
        peor = peor.max(las_dos);
    }
    let inicio = Instant::now();
    entrar(&app, OTRO_CELULAR, 8, json!({})).await.token(201);
    let entro = inicio.elapsed();
    pasos.push(format!("entrar {entro:?}"));
    let inicio = Instant::now();
    let cambio = cambiar_pin(&app, &dueno, PIN, PIN_NUEVO).await;
    assert_eq!(cambio.estado, 204, "{}", cambio.texto);
    let cambio = inicio.elapsed();
    let en_fila = avalancha.iter().filter(|una| !una.is_finished()).count();
    pasos.push(format!(
        "cambiar el PIN {cambio:?}, con {en_fila} ventas todavía en la fila"
    ));
    peor = peor.max(entro).max(cambio);
    assert!(
        peor <= Duration::from_secs(3),
        "{peor:?}:\n{}",
        pasos.join("\n")
    );
    let mut entraron = 0;
    for una in avalancha {
        let estado = una.await.unwrap();
        assert!([201, 401, 503].contains(&estado), "{estado}");
        entraron += usize::from(estado == 201);
    }
    let hay = format!("SELECT count(*)::text FROM ventas WHERE bodega_id = '{BODEGA}'");
    assert_eq!(prueba.filas(&hay).await, [entraron.to_string()]);
}

/// Un celular alterado manda 300 ventas a la vez y repone cada una que termina, sin parar. Cerrar un
/// celular y cambiar el PIN no hacen esa fila (spec 015, A1): salen a la primera, y sin esperar a que
/// entren las que ya estaban. Cambiado el PIN, solo entra lo que estaba en la fila. `robado` es la sesión
/// que vende y `cual`, el celular que se cierra.
async fn el_dueno_corta_las_ventas_sin_parar(
    prueba: &Prueba,
    app: &Router,
    dueno: &str,
    robado: &str,
    cual: &str,
) {
    const A_LA_VEZ: u32 = 300;
    let (siguiente, entraron) = (Arc::new(AtomicU32::new(1)), Arc::new(AtomicU32::new(0)));
    let sin_parar: Vec<_> = (0..A_LA_VEZ)
        .map(|_| {
            let (app, robado) = (app.clone(), robado.to_owned());
            let (siguiente, entraron) = (siguiente.clone(), entraron.clone());
            // Cada uno manda otra apenas le contestan, hasta que su token ya no sirve.
            tokio::spawn(async move {
                loop {
                    let v = siguiente.fetch_add(1, Ordering::Relaxed);
                    let r = vender(&app, &robado, v, rara()).await;
                    match r.estado {
                        201 => entraron.fetch_add(1, Ordering::Relaxed),
                        401 => return,
                        _ => {
                            assert_eq!(r.par(), NO_DISPONIBLE);
                            0
                        }
                    };
                }
            })
        })
        .collect();
    let van = || entraron.load(Ordering::Relaxed);
    // Que ya se haya repuesto una vuelta entera.
    while van() < A_LA_VEZ {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let antes = van();
    cerrar_celular(app, dueno, cual).await.json(200);
    let al_cerrar = van() - antes;
    let antes = van();
    let cambio = cambiar_pin(app, dueno, PIN, PIN_NUEVO).await;
    assert_eq!(cambio.estado, 204, "{}", cambio.texto);
    let al_cambiar = van() - antes;
    // Detrás de las que ya estaban en la fila serían 300 o casi. No se mide el tiempo, sino cuántas.
    assert!(
        al_cerrar < A_LA_VEZ / 2 && al_cambiar < A_LA_VEZ * 3 / 4,
        "mientras el dueño esperaba entraron {al_cerrar} ventas al cerrar y {al_cambiar} al cambiar el PIN"
    );

    // Todos terminan con un 401: el ataque se acabó.
    for uno in sin_parar {
        let termino = tokio::time::timeout(Duration::from_secs(30), uno).await;
        termino.expect("siguen entrando ventas").unwrap();
    }
    let hay = format!("SELECT count(*)::text FROM ventas WHERE bodega_id = '{BODEGA}'");
    assert_eq!(prueba.filas(&hay).await, [van().to_string()]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cambiar_el_pin_corta_un_token_cerrado_que_vende_sin_parar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 10 * DIA).await;
    let robado = sesion(&prueba, 2, CELULAR, 2, ya - 10 * DIA).await;
    prueba.cerrada(2, "cerrado_por_el_dueno", ya - HORA).await;
    // El robado ya está cerrado: se cierra otro.
    sesion(&prueba, 3, VENDEDOR, 3, ya - 10 * DIA).await;
    el_dueno_corta_las_ventas_sin_parar(&prueba, &app, &dueno, &robado, &sesion_id(3)).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cambiar_el_pin_corta_un_token_abierto_que_vende_sin_parar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 10 * DIA).await;
    let robado = sesion(&prueba, 2, CELULAR, 2, ya - 10 * DIA).await;
    el_dueno_corta_las_ventas_sin_parar(&prueba, &app, &dueno, &robado, &sesion_id(2)).await;
}

// --- Una lista que no abre ---

/// Cuenta ese producto 8 000 veces, como lo dejaría la ruta: uno cada 10 segundos de hace dos días y el
/// último, hace `ultimo`. Por partes: en una sola orden, mover tantas veces el mismo tarda mucho más.
async fn contado_8000_veces(prueba: &Prueba, n: u32, ultimo: &str) {
    for parte in 0..32 {
        prueba
            .sql(&format!(
                "INSERT INTO movimientos_stock
                     (bodega_id, producto_id, tipo, motivo, por_kilo, cambio, version, usuario_id, en)
                 SELECT b.id, '{}', 'correccion', 'conteo', false, CASE n % 2 WHEN 0 THEN 1 ELSE -1 END,
                        b.version + n, u.id,
                        CASE WHEN {parte} = 31 AND n = 250 THEN now() - interval '{ultimo}'
                             ELSE now() - interval '2 days'
                                  + ({parte} * 250 + n) * interval '10 seconds' END
                   FROM bodegas b JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'vendedor',
                        generate_series(1, 250) n;
                 UPDATE bodegas SET version = version + 250",
                id(n)
            ))
            .await;
    }
}

/// Entrega 20 ventas con esas 200 líneas, hechas hace 3 horas, y comprueba que el dueño las ve en 0.5
/// segundos (CA-14) y que por llegar tras contar nombra solo `resto`: si la lista no abre,
/// ninguna rara le llega. Deja la base sin ventas.
async fn abre_y_solo_nombra(prueba: &Prueba, app: &Router, lineas: &[Value], resto: Value) {
    let ya = reloj();
    let dueno = sesion(prueba, 1, CELULAR, 1, ya - 60 * DIA).await;
    let cerrada = sesion(prueba, 2, VENDEDOR, 2, ya - 60 * DIA).await;
    prueba.cerrada(2, "retirado", ya).await;
    assert_eq!(lineas.len(), 200);
    for v in 1..=20 {
        let larga = venta(lineas, yape(), 200 * 450);
        let r = vender(app, &cerrada, v, hecha_a_las(larga, ya - 3 * HORA)).await;
        entregada(&r, 201, v, 200 * 450);
    }
    prueba.sql("ANALYZE").await;
    let mut paginas = Vec::new();
    for _ in 0..3 {
        let inicio = Instant::now();
        let r = ver_marcadas(app, &dueno, None).await;
        paginas.push((r, inicio.elapsed()));
    }
    // «Siempre cuadra» cruza cada conteo con cada línea, y aquí no le alcanza el tiempo.
    prueba.sql("TRUNCATE ventas, productos CASCADE").await;
    let motivo = json!({ "motivo": "llego_tras_contar", "mas": 0, "productos": [resto] });
    for (r, tardo) in &paginas {
        assert_eq!(r.estado, 200, "en {tardo:?}: {}", r.texto);
        let vistas = r.json(200);
        assert_eq!(vistas["nuevas"], 20);
        let ventas = vistas["ventas"].as_array().unwrap();
        assert_eq!(ventas.len(), 20);
        for marcada in ventas {
            assert_eq!(marcada["motivos"][1], motivo);
        }
    }
    let tardo = mediana(paginas.into_iter().map(|(_, tardo)| tardo).collect());
    assert!(tardo <= Duration::from_millis(500), "{tardo:?}");
}

/// Con una sesión abierta alguien cuenta 8 000 veces la leche. Después llegan 20 ventas de 200 líneas de
/// leche hechas antes del último conteo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_la_lista_abre_con_un_producto_muy_contado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    contado_8000_veces(&prueba, LECHE, "1 hour").await;
    let resto = json!({ "nombre": "Leche", "se_vende_por": "unidad", "cantidad": 200 });
    abre_y_solo_nombra(&prueba, &app, &vec![linea(LECHE, 1, 450); 200], resto).await;
}

/// Diez productos contados 8 000 veces cada uno, y solo el décimo se contó después de vender. Los otros
/// nueve tienen miles de conteos y ninguno sirve: buscar entre todos tardaba 4.8 segundos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_la_lista_abre_con_diez_muy_contados_y_uno_que_la_marca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    for n in 2..=10_u32 {
        let (codigo, nombre) = (format!("77500000{n:05}"), format!("Inventado {n}"));
        prueba
            .producto(BODEGA, &id(n), &codigo, &nombre, "unidad", 450)
            .await;
    }
    for n in 1..=10 {
        let ultimo = if n == 10 { "1 hour" } else { "4 hours" };
        contado_8000_veces(&prueba, n, ultimo).await;
    }
    let lineas: Vec<_> = (0..200).map(|n| linea(n % 10 + 1, 1, 450)).collect();
    let resto = json!({ "nombre": "Inventado 10", "se_vende_por": "unidad", "cantidad": 20 });
    abre_y_solo_nombra(&prueba, &app, &lineas, resto).await;
}
