//! Spec 014: con qué sesión llega una venta y con cuál se hizo, contra PostgreSQL (CA-2 y CA-4 a CA-7,
//! en lo que no depende de la ruta). Las sesiones se ponen a mano, con sus horas en milisegundos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO, entrar};
use comun::clientes::{CARMEN, fiado};
use comun::productos::{LECHE, creado};
use comun::ventas::{Cuando, DeVenta, Linea, YAPE, ahora, intentar_vender, otro, vender, venta};
use comun::{A, HUELLA_A, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{Entrega, NuevoPin, PorQue, Quien, Vendido};
use dominio::Dinero;
use dominio::horas::{Momento, Relojes, Tramo, situar};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// El celular en que se vende: no es el de las sesiones que siembra `abrir`.
const CELULAR: Uuid = Uuid::from_u128(0xCE);

const DUENO: Quien = Quien {
    dispositivo: CELULAR,
    ..QUIEN_A
};
const VENDEDOR: Quien = Quien {
    usuario: Uuid::from_u128(0xA2),
    ..DUENO
};

/// Los cinco por los que se cierra una sesión. `retirado` lo pondrá la 023.
const MOTIVOS: [(&str, bool); 5] = [
    ("salir", false),
    ("otro_celular", false),
    ("pin_cambiado", false),
    ("cerrado_por_el_dueno", true),
    ("retirado", true),
];

async fn abrir_con_vendedor(prueba: &Prueba) {
    prueba.abrir().await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900480319", "vendedor")
        .await;
}

async fn llega(prueba: &Prueba, n: u8) -> Option<Entrega> {
    prueba.base.entrega(&[n; 32]).await.unwrap()
}

// --- CA-2, CA-4 y CA-5: quién la envía ---

/// La tabla «Quién puede enviar una venta»: una abierta y una por cada motivo de cierre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_entrega_la_abierta_y_la_cerrada_por_cualquier_motivo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let (inicio, cierre) = (ahora() - 5 * DIA, ahora() - DIA);
    prueba.abrir_en(VENDEDOR, 1, None, inicio, inicio).await;
    for (n, (motivo, _)) in (2..).zip(MOTIVOS) {
        prueba.abrir_en(VENDEDOR, n, None, inicio, inicio).await;
        prueba.cerrar_en(n, motivo, cierre).await;
    }
    let sin_tocar = prueba.foto().await;

    let antes = prueba.ahora().await;
    let abierta = llega(&prueba, 1).await.unwrap();
    let despues = prueba.ahora().await;
    assert!((antes..=despues).contains(&abierta.ahora), "{abierta:?}");
    let esperada = Entrega {
        quien: VENDEDOR,
        sesion: Tramo {
            inicio,
            cierre: None,
        },
        apartado: None,
        ahora: abierta.ahora,
    };
    assert_eq!(abierta, esperada);
    assert!(abierta.abierta());

    // Usar la abierta puede anotarse: lo que sigue compara solo las cerradas.
    let cerradas = |foto: Vec<String>| -> Vec<String> {
        let mut foto = foto;
        foto.retain(|fila| !fila.contains("\"cerrada_en\": null"));
        foto
    };
    for (n, (motivo, apartado)) in (2..).zip(MOTIVOS) {
        let entrega = llega(&prueba, n).await.unwrap();
        let esperada = Entrega {
            quien: VENDEDOR,
            sesion: Tramo {
                inicio,
                cierre: Some(cierre),
            },
            apartado: apartado.then_some(cierre),
            ahora: entrega.ahora,
        };
        assert_eq!(entrega, esperada, "{motivo}");
        assert!(!entrega.abierta(), "{motivo}");
        // Entregar no la hace servir para nada más.
        assert_eq!(prueba.base.sesion(&[n; 32]).await.unwrap(), None);
    }
    // No anota el uso, ni la abre.
    assert_eq!(cerradas(prueba.foto().await), cerradas(sin_tocar));
}

/// «Por el motivo que sea»: el vendedor que ya no está entrega aunque su sesión se cerrara antes por
/// otra cosa. Con la sesión sin cerrar, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_entrega_quien_fue_retirado_pero_no_si_su_sesion_no_se_cerro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let (inicio, cierre) = (ahora() - 5 * DIA, ahora() - DIA);
    for n in 1..=3 {
        prueba.abrir_en(VENDEDOR, n, None, inicio, inicio).await;
    }
    prueba.cerrar_en(1, "retirado", cierre).await;
    prueba.cerrar_en(2, "otro_celular", cierre).await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE id = '{}'",
            VENDEDOR.usuario
        ))
        .await;
    let de = |entrega: Option<Entrega>| entrega.map(|e| (e.quien, e.apartado));
    assert_eq!(de(llega(&prueba, 1).await), Some((VENDEDOR, Some(cierre))));
    assert_eq!(de(llega(&prueba, 2).await), Some((VENDEDOR, None)));
    assert_eq!(llega(&prueba, 3).await, None);
}

// --- CA-6: cuándo ya no entrega ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_tras_cambiar_el_pin_el_token_de_antes_ya_no_entrega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let (inicio, cierre) = (ahora() - 5 * DIA, ahora() - DIA);
    // Una que seguía abierta, una por motivo, y la de otra persona, que no cambió el suyo.
    for n in 1..=7 {
        let quien = if n == 7 { VENDEDOR } else { DUENO };
        prueba.abrir_en(quien, n, None, inicio, inicio).await;
    }
    for (n, (motivo, _)) in (2..).zip(MOTIVOS) {
        prueba.cerrar_en(n, motivo, cierre).await;
    }
    prueba.cerrar_en(7, "salir", cierre).await;
    for n in 1..=7 {
        assert!(llega(&prueba, n).await.is_some(), "{n}");
    }
    let cambio = NuevoPin {
        quien: QUIEN_A,
        sesion: &HUELLA_A,
        anterior: PIN_HASH,
        nuevo: PIN_NUEVO,
    };
    assert!(prueba.base.cambiar_pin(cambio).await.unwrap());

    for n in 1..=6 {
        assert_eq!(llega(&prueba, n).await, None, "{n}");
    }
    assert_eq!(llega(&prueba, 7).await.unwrap().quien, VENDEDOR);
    // La que lo cambió sigue abierta.
    let esta = prueba.base.entrega(&HUELLA_A).await.unwrap().unwrap();
    assert_eq!((esta.quien, esta.abierta()), (QUIEN_A, true));
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_token_sin_uso_en_90_dias_o_inventado_no_entrega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let inicio = ahora - 200 * DIA;
    for (n, usada, cerrada, entrega) in [
        (1, ahora - 90 * DIA + MINUTO, true, true),
        (2, ahora - 90 * DIA - MINUTO, true, false),
        (3, ahora - 90 * DIA + MINUTO, false, true),
        (4, ahora - 90 * DIA - MINUTO, false, false),
    ] {
        prueba.abrir_en(DUENO, n, None, inicio, usada).await;
        if cerrada {
            // Cuenta el último uso, y no cuándo se cerró.
            prueba.cerrar_en(n, "salir", ahora - DIA).await;
        }
        assert_eq!(llega(&prueba, n).await.is_some(), entrega, "{n}");
    }
    assert_eq!(llega(&prueba, 9).await, None);
}

// --- CA-7: de qué sesión es ---

/// Una sesión del celular del caso: su huella, de quién es, desde cuándo y hasta cuándo.
type Sesion = (u8, Quien, i64, Option<i64>);

/// «De qué sesión es una venta», regla por regla. Cada caso tiene su propio celular; las horas van
/// contadas desde la misma y la que envía empezó el día 30.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_de_que_sesion_es_una_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    const ENVIA: u8 = 200;
    const SEGUNDO: i64 = 1000;
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let cero = ahora - 31 * DIA;
    let entro = 30 * DIA;
    // El día 1 a las 0 h empieza A; se cierra el día 21 a las 6:00 p. m.
    let (a, b) = ((1, VENDEDOR), (2, DUENO));
    let cierre = 20 * DIA + 18 * HORA;
    let buena = (a.0, a.1, 0, Some(cierre));
    let descartada = (b.0, b.1, 3 * SEGUNDO, Some(6 * SEGUNDO));
    let con_descartada = vec![buena, descartada];
    let en_medio = vec![buena, (b.0, b.1, 10 * DIA, Some(10 * DIA + 3 * SEGUNDO))];
    let sola = vec![buena];
    let abiertas = vec![(1, VENDEDOR, 0, None), (2, DUENO, 10 * DIA, None)];
    let cruzadas = vec![
        (1, VENDEDOR, 0, Some(12 * DIA)),
        (2, DUENO, DIA, Some(10 * DIA + 1)),
        (3, VENDEDOR, 2 * DIA, Some(10 * DIA - 1)),
    ];
    let seguidas = vec![
        (1, VENDEDOR, 0, Some(5 * DIA)),
        (2, DUENO, 6 * DIA, Some(8 * DIA)),
    ];
    let casos: Vec<(&str, Vec<Sesion>, i64, u8)> = vec![
        // La tabla.
        (
            "el 21 a las 3:00 p. m.",
            con_descartada.clone(),
            20 * DIA + 15 * HORA,
            1,
        ),
        (
            "el 21 a las 6:30 p. m.",
            con_descartada.clone(),
            cierre + 30 * MINUTO,
            1,
        ),
        // 1. Desde que empezó la que envía, es suya.
        ("al empezar la que envía", sola.clone(), entro, ENVIA),
        ("un milisegundo antes", sola.clone(), entro - 1, 1),
        ("recién", abiertas.clone(), entro + DIA, ENVIA),
        // 2. La que seguía abierta, y si eran varias, la última en empezar.
        ("dos abiertas, con las dos", abiertas.clone(), 10 * DIA, 2),
        (
            "dos abiertas, antes de la segunda",
            abiertas,
            10 * DIA - 1,
            1,
        ),
        ("antes de la descartada", en_medio.clone(), 10 * DIA - 1, 1),
        (
            "tras la descartada",
            en_medio.clone(),
            10 * DIA + 10 * SEGUNDO,
            1,
        ),
        ("tras las dos", en_medio, cierre + 1, 1),
        (
            "sigue abierta por un milisegundo",
            cruzadas.clone(),
            10 * DIA,
            2,
        ),
        ("la 2 ya se cerró", cruzadas.clone(), 10 * DIA + 2, 1),
        // Si ninguna seguía abierta, la última en cerrarse, aunque empezara antes.
        ("cruzadas y todas cerradas", cruzadas, 20 * DIA, 1),
        ("seguidas y todas cerradas", seguidas.clone(), 9 * DIA, 2),
        ("entre las dos seguidas", seguidas.clone(), 6 * DIA - 1, 1),
        ("al empezar la segunda", seguidas, 6 * DIA, 2),
        ("al empezar la primera", sola.clone(), 0, 1),
        // 3. Antes de la primera no hay ninguna: es de la que envía.
        ("antes de todas", sola, -1, ENVIA),
        ("sin otra", vec![], DIA, ENVIA),
        (
            "solo una que empezó después",
            vec![(1, VENDEDOR, 5 * DIA, None)],
            4 * DIA,
            ENVIA,
        ),
    ];
    // Lejos de las que siembra `abrir`.
    let mut huella = 0x10;
    for (n, (que, sesiones, calculada, es_de)) in (0..).zip(casos) {
        let dispositivo = Uuid::from_u128(0xCE00 + n);
        let mut tramos = Vec::new();
        for (cual, quien, inicio, cierre) in sesiones {
            huella += 1;
            let quien = Quien {
                dispositivo,
                ..quien
            };
            let inicio = cero + inicio;
            let cierre = cierre.map(|cierre| cero + cierre);
            prueba.abrir_en(quien, huella, None, inicio, inicio).await;
            if let Some(cierre) = cierre {
                prueba.cerrar_en(huella, "salir", cierre).await;
            }
            tramos.push((cual, (quien, Tramo { inicio, cierre })));
        }
        huella += 1;
        let quien = Quien {
            dispositivo,
            ..DUENO
        };
        let sesion = Tramo {
            inicio: cero + entro,
            cierre: None,
        };
        prueba
            .abrir_en(quien, huella, None, sesion.inicio, sesion.inicio)
            .await;
        tramos.push((ENVIA, (quien, sesion)));
        let entrega = Entrega {
            quien,
            sesion,
            apartado: None,
            ahora,
        };
        let vendio = prueba.base.quien_vendio(&entrega, cero + calculada).await;
        let esperado = tramos.iter().find(|(cual, _)| *cual == es_de).unwrap().1;
        assert_eq!(vendio.unwrap(), esperado, "{que}");
    }
}

/// El dueño cierra un celular que usan dos personas: sus sesiones se cierran en el mismo instante, y
/// lo vendido después es de la última en empezar. En dos celulares, con las filas guardadas en cada
/// orden: no puede depender de cuál se lee primero.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_si_se_cerraron_a_la_vez_es_de_la_ultima_en_empezar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let (cierre, entro) = (ahora - 2 * DIA, ahora - DIA);
    let (primera, segunda) = (ahora - 9 * DIA, ahora - 5 * DIA);
    for (celular, n, [(una, desde), (otra, desde_otra)]) in [
        (0xCE01, 1, [(VENDEDOR, primera), (DUENO, segunda)]),
        (0xCE02, 4, [(VENDEDOR, segunda), (DUENO, primera)]),
    ] {
        let dispositivo = Uuid::from_u128(celular);
        let en_ese = |quien| Quien {
            dispositivo,
            ..quien
        };
        prueba.abrir_en(en_ese(una), n, None, desde, desde).await;
        prueba
            .abrir_en(en_ese(otra), n + 1, None, desde_otra, desde_otra)
            .await;
        for cual in [n, n + 1] {
            prueba.cerrar_en(cual, "cerrado_por_el_dueno", cierre).await;
        }
        prueba
            .abrir_en(en_ese(DUENO), n + 2, None, entro, entro)
            .await;
        let entrega = llega(&prueba, n + 2).await.unwrap();
        let ultima = if desde == segunda { una } else { otra };
        let suya = Tramo {
            inicio: segunda,
            cierre: Some(cierre),
        };
        let vendio = prueba.base.quien_vendio(&entrega, cierre + HORA).await;
        assert_eq!(vendio.unwrap(), (en_ese(ultima), suya), "{celular:x}");
    }
}

/// La segunda se cerró en el mismo milisegundo en que se vendió: seguía abierta, y es la última en
/// empezar. Si se cerró un milisegundo antes, ya no, y es de la primera, que se cerró después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cerrada_en_ese_mismo_milisegundo_todavia_cuenta_como_abierta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let en = |dias: i64| ahora - dias * DIA;
    let tramo = |inicio, cierre| Tramo {
        inicio,
        cierre: Some(cierre),
    };
    let (primera, segunda) = (tramo(en(9), en(2)), tramo(en(8), en(5)));
    for (n, quien, sesion) in [(1, VENDEDOR, primera), (2, DUENO, segunda)] {
        prueba
            .abrir_en(quien, n, None, sesion.inicio, sesion.inicio)
            .await;
        prueba.cerrar_en(n, "salir", sesion.cierre.unwrap()).await;
    }
    prueba.abrir_en(DUENO, 3, None, en(1), en(1)).await;
    let entrega = llega(&prueba, 3).await.unwrap();
    for (calculada, esperado) in [
        (en(5) - 1, (DUENO, segunda)),
        (en(5), (DUENO, segunda)),
        (en(5) + 1, (VENDEDOR, primera)),
    ] {
        let vendio = prueba.base.quien_vendio(&entrega, calculada).await;
        assert_eq!(vendio.unwrap(), esperado, "{}", calculada - en(5));
    }
}

/// Ese mismo celular, en esa bodega: copiar la hora de otro no pone la venta a nombre de su dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_no_cuenta_la_sesion_de_otro_celular_ni_de_otra_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let inicio = ahora - 5 * DIA;
    let en_b = Quien {
        dispositivo: CELULAR,
        ..QUIEN_B
    };
    let en_otro = Quien {
        dispositivo: Uuid::from_u128(0xCF),
        ..VENDEDOR
    };
    prueba.abrir_en(en_b, 1, None, inicio, inicio).await;
    prueba.abrir_en(en_otro, 2, None, inicio, inicio).await;
    prueba.abrir_en(en_otro, 3, None, inicio, inicio).await;
    prueba.cerrar_en(3, "salir", ahora - DIA).await;
    let sesion = Tramo {
        inicio: ahora - HORA,
        cierre: None,
    };
    prueba
        .abrir_en(DUENO, 4, None, sesion.inicio, sesion.inicio)
        .await;
    let entrega = Entrega {
        quien: DUENO,
        sesion,
        apartado: None,
        ahora,
    };
    for calculada in [ahora - 2 * DIA, ahora - 2 * HORA] {
        let vendio = prueba.base.quien_vendio(&entrega, calculada).await;
        assert_eq!(vendio.unwrap(), (DUENO, sesion));
    }
}

/// Tras cambiar el PIN o retirar a la persona, las sesiones de antes ya no entregan, pero siguen
/// diciendo quién vendió: «un celular propio entrega lo suyo al volver a entrar».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cuentan_las_que_ya_no_son_conocidas_y_las_de_quien_ya_no_esta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let en = |dias: i64| ahora - dias * DIA;
    // También la que lleva más de 90 días sin usarse.
    prueba.abrir_en(DUENO, 1, None, en(200), en(120)).await;
    prueba.cerrar_en(1, "pin_cambiado", en(100)).await;
    prueba.abrir_en(VENDEDOR, 2, None, en(50), en(50)).await;
    prueba.cerrar_en(2, "retirado", en(40)).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET conocido = false WHERE dispositivo = '{CELULAR}';
             UPDATE usuarios SET activo = false WHERE id = '{}'",
            VENDEDOR.usuario
        ))
        .await;
    prueba.abrir_en(DUENO, 3, None, en(1), en(0)).await;
    let entrega = llega(&prueba, 3).await.unwrap();
    for (calculada, quien, inicio, cierre) in [
        (en(110), DUENO, en(200), en(100)),
        (en(45), VENDEDOR, en(50), en(40)),
        (en(30), VENDEDOR, en(50), en(40)),
    ] {
        let vendio = prueba.base.quien_vendio(&entrega, calculada).await.unwrap();
        let cierre = Some(cierre);
        assert_eq!(vendio, (quien, Tramo { inicio, cierre }));
    }
}

/// Un token cerrado que envía lo que se hizo desde que él empezó: es suya, aunque a esa hora hubiera
/// otra abierta en ese celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_que_envia_un_token_cerrado_desde_que_empezo_es_suyo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let (inicio, cierre) = (ahora - 5 * DIA, ahora - 3 * DIA);
    prueba.abrir_en(VENDEDOR, 1, None, inicio, inicio).await;
    prueba.cerrar_en(1, "salir", cierre).await;
    let despues = cierre + HORA;
    prueba.abrir_en(DUENO, 2, None, despues, despues).await;
    let entrega = llega(&prueba, 1).await.unwrap();
    let suya = Tramo {
        inicio,
        cierre: Some(cierre),
    };
    for calculada in [inicio, cierre, cierre + DIA, ahora] {
        let vendio = prueba.base.quien_vendio(&entrega, calculada).await;
        assert_eq!(vendio.unwrap(), (VENDEDOR, suya));
    }
}

/// La base guarda microsegundos. El inicio sube al milisegundo: con `floor`, lo vendido una fracción
/// antes de entrar sería de la sesión nueva.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_inicio_sube_al_milisegundo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let (primera, segunda) = (ahora - 5 * DIA, ahora - DIA);
    prueba.abrir_en(VENDEDOR, 1, None, primera, primera).await;
    prueba.abrir_en(DUENO, 2, None, segunda, segunda).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET creada_en = creada_en + interval '400 microseconds'
              WHERE dispositivo = '{CELULAR}'"
        ))
        .await;
    let entrega = llega(&prueba, 2).await.unwrap();
    let abierta = |inicio| Tramo {
        inicio,
        cierre: None,
    };
    assert_eq!(entrega.sesion, abierta(segunda + 1));
    for (calculada, esperado) in [
        (segunda + 1, (DUENO, abierta(segunda + 1))),
        (segunda, (VENDEDOR, abierta(primera + 1))),
        (primera + 1, (VENDEDOR, abierta(primera + 1))),
        (primera, (DUENO, abierta(segunda + 1))),
    ] {
        let vendio = prueba.base.quien_vendio(&entrega, calculada).await;
        assert_eq!(vendio.unwrap(), esperado, "{}", calculada - segunda);
    }
}

// --- Todo junto, en el orden del servidor ---

/// Lo que hace la ruta: quién la envía, de qué sesión es, cuándo se hizo y guardar. `None`: 401.
///
/// Llega a la hora que dice la venta y no a la de la base: así la calculada es exacta.
async fn entregar<L: Linea>(prueba: &Prueba, n: u8, pedida: &DeVenta<L>) -> Option<Vendido> {
    let base = &prueba.base;
    let entrega = llega(prueba, n).await?;
    let relojes = Relojes {
        al_vender: pedida.hora,
        al_enviar: pedida.reloj,
        ahora: pedida.llega,
    };
    let vendio = base.quien_vendio(&entrega, relojes.calculada()).await;
    let (quien, sesion) = vendio.unwrap();
    let cuando =
        situar(relojes, sesion, entrega.apartado).map_or(Cuando::FueraDePlazo, Cuando::Este);
    let pedida = DeVenta {
        cuando,
        ..pedida.clone()
    };
    Some(vender(base, quien, &pedida).await)
}

/// Una de «Otro monto» hecha a esa hora por un celular en hora.
fn hecha(id: u128, hora: i64) -> DeVenta<datos::LineaVendida> {
    DeVenta {
        hora,
        ..venta(id, &[otro(150)], YAPE)
    }
}

/// `venta|usuario|dispositivo|hora|marcas|cierre` de A, por versión.
async fn quedaron(prueba: &Prueba) -> Vec<String> {
    let columnas = "concat_ws('|', right(v.id::text, 2), right(v.usuario_id::text, 2),
                              right(v.dispositivo::text, 2),
                              round(extract(epoch FROM v.hora) * 1000)::bigint, v.marcas,
                              coalesce(round(extract(epoch FROM v.cierre) * 1000)::bigint::text, '-'))";
    prueba.de_las_ventas(A, columnas).await
}

/// El vendedor vendió y se le cerró; en ese celular entra ahora el dueño. Lo de antes entra con su
/// hora y a nombre del vendedor, también en el libro y en la cuenta; lo del medio, marcado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_al_volver_a_entrar_lo_de_antes_es_de_quien_vendio(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    creado(&prueba.base, QUIEN_A, LECHE).await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    let ahora = ahora();
    let (inicio, cierre, entro) = (ahora - 5 * DIA, ahora - 2 * DIA, ahora - DIA);
    prueba.abrir_en(VENDEDOR, 1, None, inicio, inicio).await;
    prueba.cerrar_en(1, "otro_celular", cierre).await;
    prueba.abrir_en(DUENO, 2, None, entro, entro).await;
    let fiada = DeVenta {
        hora: cierre - HORA,
        ..venta(0x91, &[(LECHE.id, 2, 450).vendida()], fiado(CARMEN))
    };
    for pedida in [
        fiada,
        hecha(0x92, cierre + HORA),
        hecha(0x93, entro - MINUTO),
        hecha(0x94, entro),
        hecha(0x95, ahora - HORA),
    ] {
        let vendido = entregar(&prueba, 2, &pedida).await;
        assert!(matches!(vendido, Some(Vendido::Nueva(_))), "{vendido:?}");
    }
    assert_eq!(
        quedaron(&prueba).await,
        [
            format!("91|a2|ce|{}|{{}}|-", cierre - HORA),
            format!("92|a2|ce|{}|{{tras_un_cierre}}|{cierre}", cierre + HORA),
            format!("93|a2|ce|{}|{{tras_un_cierre}}|{cierre}", entro - MINUTO),
            format!("94|a1|ce|{entro}|{{}}|-"),
            format!("95|a1|ce|{}|{{}}|-", ahora - HORA),
        ]
    );
    assert_eq!(prueba.libro().await, ["a|11|venta|-|unidad|-2|3|a2"]);
    assert_eq!(prueba.cuentas().await, ["a|c1|fiado|91|900|3|a2"]);
}

/// La tabla de la sesión descartada: un ingreso que llegó tarde y se cerró solo a los 3 segundos. Con
/// «la última que empezó antes», las dos ventas darían 422.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_ingreso_descartado_no_acorta_el_plazo_de_la_buena(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let cierre = ahora - DIA;
    let inicio = cierre - 20 * DIA;
    prueba.abrir_en(VENDEDOR, 1, None, inicio, inicio).await;
    let tarde = inicio + 3_000;
    prueba.abrir_en(DUENO, 2, None, tarde, tarde).await;
    prueba.cerrar_en(2, "salir", tarde + 3_000).await;
    prueba.cerrar_en(1, "salir", cierre).await;
    let entro = ahora - HORA;
    prueba.abrir_en(DUENO, 3, None, entro, entro).await;
    let (antes, despues) = (cierre - 3 * HORA, cierre + 30 * MINUTO);
    for pedida in [hecha(0x91, antes), hecha(0x92, despues)] {
        let vendido = entregar(&prueba, 3, &pedida).await;
        assert!(matches!(vendido, Some(Vendido::Nueva(_))), "{vendido:?}");
    }
    assert_eq!(
        quedaron(&prueba).await,
        [
            format!("91|a2|ce|{antes}|{{}}|-"),
            format!("92|a2|ce|{despues}|{{tras_un_cierre}}|{cierre}"),
        ]
    );
}

/// El mismo celular apartado entrega 8 suyas: entran las 8, marcadas y a su nombre. Si vuelve a
/// entrar con su PIN, lo de antes entra sin marca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_las_8_del_retirado_van_marcadas_y_a_su_nombre(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let (inicio, cierre) = (ahora - 20 * DIA, ahora - 14 * DIA);
    prueba.abrir_en(VENDEDOR, 1, None, inicio, inicio).await;
    prueba.cerrar_en(1, "retirado", cierre).await;
    let mut esperadas = Vec::new();
    for n in 1..=8 {
        let hora = cierre - i64::try_from(n).unwrap() * HORA;
        let vendido = entregar(&prueba, 1, &hecha(0x90 + n, hora)).await;
        assert!(matches!(vendido, Some(Vendido::Nueva(_))), "{vendido:?}");
        esperadas.push(format!("9{n}|a2|ce|{hora}|{{tras_un_cierre}}|{cierre}"));
    }
    assert_eq!(quedaron(&prueba).await, esperadas);
    // Fuera de plazo no entra, y repetir una que ya entró, sí.
    let pasada = hecha(0x99, cierre + 3 * DIA + 1);
    let vendido = entregar(&prueba, 1, &pasada).await;
    assert_eq!(vendido, Some(Vendido::FueraDePlazo));
    assert_eq!(quedaron(&prueba).await, esperadas);

    let entro = ahora - HORA;
    prueba.abrir_en(VENDEDOR, 2, None, entro, entro).await;
    let hora = cierre - 9 * HORA;
    entregar(&prueba, 2, &hecha(0x9A, hora)).await;
    esperadas.push(format!("9a|a2|ce|{hora}|{{}}|-"));
    assert_eq!(quedaron(&prueba).await, esperadas);
}

/// Básico: entrar en otro celular cierra este, y este entrega lo suyo con el token que ya tenía.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_en_basico_el_celular_que_se_cerro_al_entrar_en_otro_entrega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    prueba.sql("UPDATE bodegas SET plan = 'basico'").await;
    let inicio = ahora() - DIA;
    prueba.abrir_en(DUENO, 1, None, inicio, inicio).await;
    let en_otro = Quien {
        dispositivo: Uuid::from_u128(0xCF),
        ..DUENO
    };
    assert!(
        entrar(&prueba.base, en_otro, PIN_HASH, &[2; 32])
            .await
            .unwrap()
    );
    assert_eq!(prueba.motivos(A).await[0], "01|otro_celular");
    let hora = ahora() - HORA;
    for (id, vez) in [(0x91, 1), (0x92, 1), (0x91, 2), (0x92, 2)] {
        let vendido = entregar(&prueba, 1, &hecha(id, hora)).await;
        let esperado = if vez == 1 {
            Vendido::Nueva(vec![])
        } else {
            Vendido::Repetida {
                total: Dinero::centimos(150),
                productos: vec![],
            }
        };
        assert_eq!(vendido, Some(esperado), "{id:x} {vez}");
    }
    assert_eq!(
        quedaron(&prueba).await,
        [0x91, 0x92].map(|id| format!("{id:x}|a1|ce|{hora}|{{}}|-"))
    );
}

/// Si nadie le quitó el acceso, la que va marcada se hizo después: nunca se dice «antes», tampoco con el
/// celular 4 minutos atrasado. A los 5 minutos justos no va marcada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_al_que_salio_nunca_se_le_dice_antes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    abrir_con_vendedor(&prueba).await;
    let ahora = ahora();
    let (inicio, cierre) = (ahora - 5 * DIA, ahora - DIA);
    let mut esperadas = Vec::new();
    let mut id = 0x90;
    for (n, motivo) in [(1, "salir"), (2, "otro_celular"), (3, "pin_cambiado")] {
        prueba.abrir_en(VENDEDOR, n, None, inicio, inicio).await;
        prueba.cerrar_en(n, motivo, cierre).await;
        for corrido in [-5 * MINUTO, -4 * MINUTO, 0, 4 * MINUTO, 5 * MINUTO] {
            for (pasa, marcada) in [(300_000, false), (300_001, true)] {
                id += 1;
                let base = hecha(id, 0);
                let pedida = DeVenta {
                    hora: cierre + pasa + corrido,
                    reloj: base.llega + corrido,
                    ..base
                };
                let vendido = entregar(&prueba, n, &pedida).await;
                assert!(matches!(vendido, Some(Vendido::Nueva(_))), "{vendido:?}");
                if marcada {
                    let despues = true;
                    let motivos = vec![PorQue::TrasUnCierre { cierre, despues }];
                    esperadas.push((id, cierre + pasa, motivos));
                }
            }
        }
    }
    esperadas.reverse();
    let mut lectura = prueba.base.leer(A).await.unwrap();
    let marcadas = lectura.ventas_marcadas(None).await.unwrap().unwrap();
    let vistas: Vec<_> = marcadas
        .ventas
        .into_iter()
        .map(|m| (m.venta.id.as_u128(), m.venta.hora, m.motivos))
        .collect();
    assert_eq!(vistas, esperadas);
}

// --- CA-2: guardar con la hora ya resuelta ---

/// Se guarda cuándo se cerró, solo en las marcadas, y las dos marcas de la hora pueden ir juntas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_se_guarda_cuando_se_cerro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let (hora, cierre) = (ahora() - DIA, ahora() - 2 * DIA);
    for (id, corregida, cierre) in [
        (0x91, false, None),
        (0x92, false, Some(cierre)),
        (0x93, true, Some(cierre)),
    ] {
        let pedida = DeVenta {
            hora: if corregida { 0 } else { hora },
            cuando: Cuando::Este(Momento {
                hora,
                corregida,
                cierre,
            }),
            ..hecha(id, hora)
        };
        vender(&prueba.base, QUIEN_A, &pedida).await;
    }
    let quedan = "concat_ws('|', right(v.id::text, 2),
                            round(extract(epoch FROM v.hora) * 1000)::bigint,
                            ARRAY(SELECT unnest(v.marcas) ORDER BY 1),
                            round(extract(epoch FROM v.cierre) * 1000)::bigint)";
    assert_eq!(
        prueba.de_las_ventas(A, quedan).await,
        [
            format!("91|{hora}|{{}}"),
            format!("92|{hora}|{{tras_un_cierre}}|{cierre}"),
            format!("93|{hora}|{{hora_corregida,tras_un_cierre}}|{cierre}"),
        ]
    );
}

/// El orden de los errores: ya guardada, fuera de plazo, el producto y el cliente. Fuera de plazo no
/// se guarda nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_fuera_de_plazo_no_guarda_nada_y_repetir_la_que_entro_si_vale(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let leche = creado(base, QUIEN_A, LECHE).await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    let tarde = |pedida: &DeVenta<datos::LineaVendida>| DeVenta {
        cuando: Cuando::FueraDePlazo,
        ..pedida.clone()
    };
    let una_leche = [(LECHE.id, 1, 450).vendida()];
    let entro = venta(0x91, &una_leche, YAPE);
    vender(base, QUIEN_A, &entro).await;
    let foto = prueba.foto().await;

    let sin_producto = [(0x99, 1, 450).vendida()];
    let de_nadie = datos::Pago::Fiado {
        cliente: Uuid::from_u128(0xC9),
    };
    for (que, pedida) in [
        ("pagada", venta(0x92, &una_leche, YAPE)),
        ("fiada", venta(0x92, &una_leche, fiado(CARMEN))),
        ("sin ese producto", venta(0x92, &sin_producto, YAPE)),
        ("sin ese cliente", venta(0x92, &una_leche, de_nadie)),
    ] {
        let respuesta = intentar_vender(base, QUIEN_A, &tarde(&pedida)).await;
        assert_eq!(respuesta.unwrap(), Vendido::FueraDePlazo, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    // La que ya entró se responde igual que siempre, y con otros datos sigue siendo otra.
    let repetida = Vendido::Repetida {
        total: Dinero::centimos(450),
        productos: vec![comun::ventas::movido(&leche, -1, 3)],
    };
    assert_eq!(vender(base, QUIEN_A, &tarde(&entro)).await, repetida);
    let distinta = DeVenta {
        total: Some(100),
        ..tarde(&entro)
    };
    assert_eq!(vender(base, QUIEN_A, &distinta).await, Vendido::YaGuardada);
    assert_eq!(prueba.foto().await, foto);
}
