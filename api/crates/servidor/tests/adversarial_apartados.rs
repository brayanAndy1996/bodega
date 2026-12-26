//! Segunda ronda de ataque a la spec 014: quitarle el acceso a un celular (`apartada_en`) y los 5
//! minutos de tolerancia al entrar.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480319";
const SEGUNDO: i64 = 1_000;
const HORA: i64 = 60 * MINUTO;

/// Una bodega de hace 90 días con un vendedor.
async fn bodega(prueba: &Prueba) -> Router {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.desde_hace(BODEGA, "90 days").await;
    prueba.servidor(CLAVE)
}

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

fn normal() -> Value {
    venta(&[otro_monto(100)], yape(), 100)
}

// --- Muchas sesiones ---

/// Un celular con 50 000 sesiones, como en CA-14. Quitarle el acceso las toca todas, con el candado de
/// la bodega tomado: el dueño igual lo cierra, desde la lista y al entrar con el tope lleno, y quien
/// cobra mientras tanto no recibe 503.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_apartar_un_celular_con_50_000_sesiones(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 30 * DIA).await;
    let cobra = sesion(&prueba, 2, VENDEDOR, 2, ya - 30 * DIA).await;
    for n in [7, 8] {
        prueba
            .sql(&format!(
                "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en,
                                       usada_en, cerrada_en, motivo_cierre)
                 SELECT u.bodega_id, u.id, '{}', sha256(('vieja {n} ' || i)::bytea), h.entro,
                        h.entro, h.entro + interval '10 minutes', 'salir'
                   FROM usuarios u, generate_series(1, 50000) i,
                        LATERAL (SELECT now() - i * interval '2 minutes' AS entro) h
                  WHERE u.rol = 'vendedor'",
                aparato(n)
            ))
            .await;
        sesion(&prueba, n, VENDEDOR, n, ya - HORA).await;
    }
    prueba.sql("ANALYZE").await;
    for n in [7, 8] {
        let vende = {
            let (app, cobra) = (app.clone(), cobra.clone());
            tokio::spawn(async move { vender(&app, &cobra, n, normal()).await })
        };
        if n == 7 {
            cerrar_celular(&app, &dueno, &sesion_id(n)).await.json(200);
        } else {
            // Entra en el 9 y elige cerrar ese.
            let extra = json!({ "cerrar": sesion_id(n) });
            entrar(&app, CELULAR, 9, extra).await.token(201);
        }
        vende.await.unwrap().json(201);
    }
    let quedan = "SELECT count(*)::text FROM sesiones
                   WHERE right(dispositivo::text, 1) IN ('7', '8') AND apartada_en IS NULL";
    assert_eq!(prueba.filas(quedan).await, ["0"]);
}

/// La leche se contó una vez, hace 2 horas, y desde entonces entró 20 000 veces. Llegan 20 ventas de 200
/// líneas hechas antes: encontrar ese último conteo no recorre todo lo que se movió después, con las
/// cuentas de la base al día o sin ellas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_el_ultimo_conteo_quedo_muy_atras(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    prueba
        .producto(BODEGA, &id(1), "7751271021975", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(BODEGA, &id(1), "correccion", "conteo", 9_000)
        .await;
    prueba.anotado_a_las(ya - 2 * HORA).await;
    for _ in 0..80 {
        prueba
            .sql(&format!(
                "INSERT INTO movimientos_stock
                     (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
                 SELECT b.id, '{}', 'llegada', false, 1, b.version + n, u.id
                   FROM bodegas b JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'vendedor',
                        generate_series(1, 250) n;
                 UPDATE bodegas SET version = version + 250",
                id(1)
            ))
            .await;
    }
    let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 30 * DIA).await;
    let larga = venta(&vec![linea(1, 1, 450); 200], yape(), 200 * 450);
    let medio = Duration::from_millis(500);
    for (vuelta, al_dia) in [(0, false), (1, true)] {
        if al_dia {
            prueba.sql("ANALYZE").await;
        }
        let mut tardaron = Vec::new();
        for v in vuelta * 20 + 1..=vuelta * 20 + 20 {
            let una = hecha_a_las(larga.clone(), ya - 3 * HORA);
            let inicio = Instant::now();
            vender(&app, &dueno, v, una).await.json(201);
            tardaron.push(inicio.elapsed());
        }
        let vender = mediana(tardaron);
        let mut tardaron = Vec::new();
        for _ in 0..3 {
            let inicio = Instant::now();
            let vistas = ver_marcadas(&app, &dueno, None).await.json(200);
            tardaron.push(inicio.elapsed());
            assert_eq!(vistas["nuevas"], (vuelta + 1) * 20);
        }
        let ver = mediana(tardaron);
        let caso = format!("al día {al_dia}: vender {vender:?}, ver {ver:?}");
        assert!(vender <= medio && ver <= medio, "{caso}");
    }
}

// --- Dos dueños a la vez ---

/// Con los lugares llenos, dos personas del dueño entran a la vez y eligen cerrar el mismo celular, que
/// en ese momento sale y entrega con un pase de antes. Nadie recibe 503, el celular queda apartado una
/// sola vez y con una sola hora, y lo que entregue después va marcado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn dos_entran_y_cierran_el_mismo_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let fuera = PgPool::connect(&prueba.url("mb_migra")).await.unwrap();
    let servidores = [app.clone(), prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let tope = {
        let dueno = sesion(&prueba, 1, CELULAR, 1, ya - 30 * DIA).await;
        let lista = ver_celulares(&app, &dueno).await.json(200);
        u32::try_from(lista["tope"].as_u64().unwrap()).unwrap()
    };
    for ronda in 1..=5_u32 {
        let base = ronda * 100;
        prueba
            .sql("DELETE FROM sesiones WHERE cerrada_en IS NULL")
            .await;
        // Llenos: el que van a cerrar es el primero, y tiene un pase de antes.
        let viejo = sesion(&prueba, base + 50, VENDEDOR, base, ya - 9 * DIA).await;
        prueba.cerrada(base + 50, "salir", ya - 8 * DIA).await;
        let mut suyo = String::new();
        for n in (0..tope).rev() {
            suyo = sesion(&prueba, base + n, VENDEDOR, base + n, ya - 2 * DIA).await;
        }
        let entra = |en: u32| {
            let mut cuerpo = con(ingreso(CELULAR, PIN), "dispositivo", aparato(base + en));
            cuerpo["cerrar"] = json!(sesion_id(base));
            ("POST", "/v1/sesiones".to_owned(), None, Some(cuerpo))
        };
        let entrega = hecha_a_las(normal(), ya - 8 * DIA - HORA);
        let mandados = vec![
            entra(30),
            (
                "PUT",
                ruta_venta(base),
                Some(viejo.clone()),
                Some(entrega.clone()),
            ),
            entra(31),
            (
                "DELETE",
                "/v1/sesiones/actual".to_owned(),
                Some(suyo.clone()),
                None,
            ),
        ];
        let (r, _) = cruzar(&prueba, &fuera, &servidores, mandados, 2).await;
        let caso = format!("ronda {ronda}");
        let entraron = [r[0].estado, r[2].estado];
        // Cabe uno solo: el segundo ya no encuentra ese abierto.
        assert!(
            entraron == [201, 409] || entraron == [409, 201],
            "{caso}: {entraron:?} {} {}",
            r[0].texto,
            r[2].texto
        );
        assert_eq!(r[1].estado, 201, "{caso}: {}", r[1].texto);
        assert!([204, 401].contains(&r[3].estado), "{caso}: {}", r[3].texto);
        let horas = format!(
            "SELECT count(*) || '|' || count(cerrada_en) || '|' || count(apartada_en) || '|'
                    || count(DISTINCT apartada_en)
               FROM sesiones WHERE dispositivo = '{}'",
            aparato(base)
        );
        assert_eq!(prueba.filas(&horas).await, ["2|2|2|1"], "{caso}");
        for (v, token, hora) in [
            (base + 1, &viejo, ya - 8 * DIA - HORA),
            (base + 2, &suyo, ya - HORA),
        ] {
            let una = hecha_a_las(normal(), hora);
            entregada(&vender(&app, token, v, una).await, 201, v, 100);
            let marcas = prueba.quedo(v).await.unwrap().marcas;
            assert_eq!(marcas, ["tras_un_cierre"], "{caso}, {v}");
        }
    }
}

// --- La tolerancia, al segundo ---

#[derive(Clone, Copy, Debug)]
struct Una {
    persona: &'static str,
    inicio: i64,
    cierre: Option<i64>,
    motivo: &'static str,
    apartada: Option<i64>,
}

/// Cómo tiene que quedar: de quién, a qué hora y con qué `cierre`.
type Queda = (&'static str, i64, Option<i64>);

/// `valores.md` escrito otra vez: «De qué sesión es una venta», «Qué hora vale» con un celular bien
/// puesto, y «Tras un cierre». `None`: 422. Lo último dice si la regla 3 le cambió la sesión.
fn segun_la_tabla(sesiones: &[Una], envia: &Una, hora: i64) -> (Option<Queda>, bool) {
    let mut suya = *envia;
    let mut por_el_reloj = false;
    if hora < envia.inicio {
        let mut antes: Vec<&Una> = sesiones.iter().filter(|s| s.inicio <= hora).collect();
        // La que seguía abierta gana a las cerradas; entre abiertas, la última en empezar.
        antes.sort_by_key(|s| match s.cierre {
            Some(cierre) if cierre < hora => (0, cierre, s.inicio),
            _ => (1, 0, s.inicio),
        });
        if let Some(otra) = antes.last() {
            let hace_rato = otra.cierre.is_some_and(|c| hora - c > 5 * MINUTO);
            por_el_reloj = hace_rato && envia.inicio - hora <= 5 * MINUTO;
            if !por_el_reloj {
                suya = **otra;
            }
        }
    }
    let despues = suya.cierre.map_or(i64::MIN, |c| hora - c);
    if despues > 3 * DIA {
        return (None, por_el_reloj);
    }
    let sin_acceso = envia.cierre.and_then(|cierre| {
        let lo_cerro = envia.motivo == "cerrado_por_el_dueno";
        envia.apartada.or(lo_cerro.then_some(cierre))
    });
    let cierre = suya.cierre.filter(|_| despues > 5 * MINUTO).or(sin_acceso);
    (
        Some((suya.persona, hora.max(suya.inicio), cierre)),
        por_el_reloj,
    )
}

/// Ocho sesiones seguidas en un celular, con huecos de 0 a 14 minutos, de dos personas; algunas se
/// apartaron después. Ventas cada pocos segundos alrededor de cada ingreso y cada cierre, enviadas con
/// cualquiera: persona, hora y `cierre` son los de la tabla. Y la tolerancia nunca toca una venta hecha
/// con una sesión abierta. El azar es siempre el mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_tolerancia_no_le_quita_ventas_a_nadie(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let mut semilla = 14_014_u64;
    let mut azar = |hasta: i64| {
        semilla = semilla
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from(semilla >> 33).unwrap() % hasta
    };
    let (mut v, mut rechazadas, mut del_reloj, mut marcadas) = (0, 0, 0, 0);
    for vuelta in 1..=6_u32 {
        let ya = reloj();
        let mut sesiones = Vec::new();
        let mut va = ya - 9 * DIA;
        for n in 0..8 {
            // Una vez por celular pasa más del plazo sin que nadie entre.
            va += if n == 4 { 4 * DIA } else { azar(15) * MINUTO };
            let inicio = va;
            va += (1 + azar(40)) * MINUTO;
            let motivo = ["salir", "otro_celular", "cerrado_por_el_dueno"]
                [usize::try_from(azar(3)).unwrap()];
            sesiones.push(Una {
                persona: [CELULAR, VENDEDOR][usize::try_from(azar(2)).unwrap()],
                inicio,
                cierre: (n < 7).then_some(va),
                motivo,
                apartada: None,
            });
        }
        // Al cerrarlo el dueño quedan apartadas todas las que hubo hasta ahí, si no lo estaban.
        for n in 0..7 {
            if sesiones[n].motivo == "cerrado_por_el_dueno" {
                let cuando = sesiones[n].cierre;
                for una in &mut sesiones[..=n] {
                    una.apartada = una.apartada.or(cuando);
                }
            }
        }
        let mut tokens = Vec::new();
        for (n, una) in (vuelta * 100..).zip(&sesiones) {
            tokens.push(sesion(&prueba, n, una.persona, vuelta, una.inicio).await);
            if let Some(cierre) = una.cierre {
                prueba.cerrada(n, una.motivo, cierre).await;
            }
            if let Some(apartada) = una.apartada {
                prueba
                    .sql(&format!(
                        "UPDATE sesiones SET apartada_en = timestamptz 'epoch'
                                + {apartada} * interval '1 ms' WHERE id = '{}'",
                        sesion_id(n)
                    ))
                    .await;
            }
        }
        for _ in 0..60 {
            v += 1;
            let envia = usize::try_from(azar(8)).unwrap();
            // A medio minuto de cualquier borde: el pedido puede demorar, y estos son minutos justos.
            let cerca_de = sesiones[usize::try_from(azar(8)).unwrap()];
            let de = cerca_de.cierre.filter(|_| azar(2) == 0);
            let hora = de.unwrap_or(cerca_de.inicio) + (azar(20) - 10) * MINUTO + 30 * SEGUNDO;
            let hora = if hora > ya { ya - 30 * SEGUNDO } else { hora };
            let r = vender(&app, &tokens[envia], v, hecha_a_las(normal(), hora)).await;
            let quedo = prueba.quedo(v).await;
            let caso = format!("celular {vuelta}, venta {v}, envía {envia}");
            let (queda, por_el_reloj) = segun_la_tabla(&sesiones, &sesiones[envia], hora);
            if por_el_reloj {
                del_reloj += 1;
                let abierta =
                    |s: &Una| s.inicio <= hora && s.cierre.is_none_or(|c| hora - c <= 5 * MINUTO);
                assert!(!sesiones.iter().any(abierta), "{caso}: se la quitó a otra");
            }
            let Some((persona, suya, cierre)) = queda else {
                assert_eq!(r.par(), FUERA_DE_PLAZO, "{caso}");
                assert!(quedo.is_none(), "{caso}");
                rechazadas += 1;
                continue;
            };
            assert_eq!(r.estado, 201, "{caso}: {}", r.texto);
            let quedo = quedo.unwrap();
            assert_eq!((&*quedo.persona, quedo.cierre), (persona, cierre), "{caso}");
            let corrida = quedo.hora - suya;
            assert!((0..30 * SEGUNDO).contains(&corrida), "{caso}: {corrida}");
            // Antes de su primer ingreso y por más de 5 minutos: la hora se corrige y se dice.
            let mut esperadas = vec![];
            if suya - hora > 5 * MINUTO {
                esperadas.push("hora_corregida");
            }
            if cierre.is_some() {
                esperadas.push("tras_un_cierre");
            }
            assert_eq!(quedo.marcas, esperadas, "{caso}");
            marcadas += u32::from(cierre.is_some());
        }
    }
    let hubo = format!("{rechazadas} 422, {del_reloj} por el reloj, {marcadas} marcadas de {v}");
    assert!(rechazadas >= 5 && del_reloj >= 5, "{hubo}");
    assert!((50..v - 50).contains(&marcadas), "{hubo}");
}
