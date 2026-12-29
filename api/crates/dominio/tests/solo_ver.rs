//! Spec 022: qué ventas se hicieron en «Solo ver» y cuáles ya no entran (CA-5 y CA-7). La tabla es
//! «Ventas que llegan», de `contrato/valores.md`, y cada hora está escrita a mano. Lo que depende del plan
//! de la bodega, en `suscripcion.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::horas::{PLAZO, Relojes, TOLERANCIA, Tramo, en_solo_ver, situar};

const SEGUNDO: i64 = 1000;
const MINUTO: i64 = 60 * SEGUNDO;
const HORA: i64 = 60 * MINUTO;
const DIA: i64 = 24 * HORA;
const DOS_ANIOS: i64 = 730 * DIA;

/// El martes 12 de enero de 2027 a las 00:00 de Lima: desde ahí está en «Solo ver».
const DESDE: i64 = 1_799_730_000_000;

/// Ese día de enero de 2027, a esa hora de Lima.
const fn el(dia: i64, horas: i64, minutos: i64, segundos: i64) -> i64 {
    DESDE + (dia - 12) * DIA + horas * HORA + minutos * MINUTO + segundos * SEGUNDO
}

/// Hecha y enviada con el reloj del celular corrido `corrido` milisegundos.
const fn relojes(hecha: i64, llega: i64, corrido: i64) -> Relojes {
    Relojes {
        al_vender: hecha + corrido,
        al_enviar: llega + corrido,
        ahora: llega,
    }
}

#[test]
fn ca_05_la_tabla_de_ventas_que_llegan() {
    let el_12 = el(12, 10, 0, 0);
    let el_20 = el(20, 9, 0, 0);
    for (hecha, llega, corrido, queda) in [
        (el(11, 23, 0, 0), el_12, 0, Some(false)),
        (el(12, 0, 5, 0), el_12, 0, Some(false)),
        (el(12, 0, 5, 1), el_12, 0, Some(true)),
        (el(14, 18, 0, 0), el_20, 0, Some(true)),
        (el(15, 0, 0, 0), el_20, 0, Some(true)),
        (el(15, 0, 0, 1), el_20, 0, None),
        (el(14, 18, 0, 0), el_20, DOS_ANIOS, Some(true)),
    ] {
        assert_eq!(
            en_solo_ver(relojes(hecha, llega, corrido), DESDE),
            queda,
            "hecha en {}, corrido {corrido}",
            hecha - DESDE
        );
    }
}

/// La del 11 con el celular 2 años adelantado, que corrigió su hora antes de enviar: no se sabe cuándo se
/// hizo. Vale como hecha al llegar, y no se rechaza aunque hayan pasado más de 3 días.
#[test]
fn ca_05_si_corrigio_su_hora_antes_de_enviar_no_se_rechaza() {
    let llega = el(20, 9, 0, 0);
    let corregida = |al_vender, ahora| Relojes {
        al_vender,
        al_enviar: ahora,
        ahora,
    };
    let adelantada = corregida(el(11, 23, 0, 0) + DOS_ANIOS, llega);
    assert_eq!(en_solo_ver(adelantada, DESDE), Some(true));
    // Basta un milisegundo atrás. Con los dos iguales sí se sabe: se hizo al enviarla.
    assert_eq!(en_solo_ver(corregida(llega + 1, llega), DESDE), Some(true));
    assert_eq!(en_solo_ver(corregida(llega, llega), DESDE), None);
    // Un año después tampoco, y si llega en los primeros 5 minutos no se marca.
    let muy_tarde = el(12, 0, 0, 0) + 365 * DIA;
    assert_eq!(
        en_solo_ver(corregida(muy_tarde + DOS_ANIOS, muy_tarde), DESDE),
        Some(true)
    );
    for (pasados, marcada) in [(0, false), (TOLERANCIA, false), (TOLERANCIA + 1, true)] {
        let recien = corregida(DESDE + DOS_ANIOS, DESDE + pasados);
        assert_eq!(en_solo_ver(recien, DESDE), Some(marcada), "{pasados}");
    }
}

/// Los dos límites, al milisegundo, y con el celular bien o mal puesto: solo cuenta cuánto pasó en él entre
/// vender y enviar.
#[test]
fn ca_05_los_dos_limites_al_milisegundo_con_cualquier_reloj() {
    assert_eq!((TOLERANCIA, PLAZO), (5 * MINUTO, 3 * DIA));
    for corrido in [0, 1, -1, 4 * MINUTO, -HORA, DOS_ANIOS, -DOS_ANIOS] {
        for (pasados, queda) in [
            (-30 * DIA, Some(false)),
            (-1, Some(false)),
            (0, Some(false)),
            (5 * MINUTO - 1, Some(false)),
            (5 * MINUTO, Some(false)),
            (5 * MINUTO + 1, Some(true)),
            (3 * DIA - 1, Some(true)),
            (3 * DIA, Some(true)),
            (3 * DIA + 1, None),
            // Los 5 minutos no alargan el plazo.
            (3 * DIA + 5 * MINUTO, None),
            (300 * DIA, None),
        ] {
            let relojes = relojes(DESDE + pasados, DESDE + 400 * DIA, corrido);
            let sale = en_solo_ver(relojes, DESDE);
            assert_eq!(sale, queda, "{pasados}, corrido {corrido}");
        }
    }
}

/// CA-7: la misma venta con el celular cerrado y la bodega en «Solo ver». Cada regla dice lo suyo, con su
/// propia fecha, y ninguna cambia la otra.
#[test]
fn ca_07_el_cierre_y_solo_ver_se_miran_por_separado() {
    let llega = el(20, 9, 0, 0);
    // `(cierre, hecha, la sitúa el cierre, en_solo_ver)`; el del medio: `None` si la rechaza.
    for (cierre, hecha, por_el_cierre, por_el_plan) in [
        // Entra con las dos marcas.
        (el(13, 12, 0, 0), el(14, 18, 0, 0), Some(true), Some(true)),
        // Solo la del plan: se cerró después.
        (el(18, 12, 0, 0), el(14, 18, 0, 0), Some(false), Some(true)),
        // Solo la del cierre: se hizo antes de «Solo ver».
        (el(10, 12, 0, 0), el(11, 18, 0, 0), Some(true), Some(false)),
        // Rechaza el cierre, y el plan no.
        (el(10, 12, 0, 0), el(14, 18, 0, 0), None, Some(true)),
        // Rechaza el plan, y el cierre no.
        (el(14, 12, 0, 0), el(16, 18, 0, 0), Some(true), None),
        // Rechazan las dos.
        (el(12, 12, 0, 0), el(18, 18, 0, 0), None, None),
    ] {
        let relojes = relojes(hecha, llega, 0);
        let sesion = Tramo {
            inicio: DESDE - 60 * DIA,
            cierre: Some(cierre),
        };
        let situada = situar(relojes, sesion, None).map(|m| m.cierre.is_some());
        assert_eq!(situada, por_el_cierre, "cierre {cierre}, hecha {hecha}");
        let sale = en_solo_ver(relojes, DESDE);
        assert_eq!(sale, por_el_plan, "cierre {cierre}, hecha {hecha}");
    }
}
