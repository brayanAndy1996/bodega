//! Spec 014: qué hora vale (CA-1) y qué pasa tras un cierre (CA-2). Las dos tablas salen de
//! `contrato/valores.md`, y cada hora esperada está escrita a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::horas::{Momento, PLAZO, Relojes, TOLERANCIA, Tramo, situar};

const SEGUNDO: i64 = 1000;
const MINUTO: i64 = 60 * SEGUNDO;
const HORA: i64 = 60 * MINUTO;
const DIA: i64 = 24 * HORA;

/// El lunes 21 de diciembre de 2026 a las 00:00 de Lima.
const LUNES: i64 = 1_797_829_200_000;
/// El 21 de diciembre de 2028 a las 00:00 de Lima.
const DOS_ANIOS_DESPUES: i64 = 1_860_987_600_000;
/// El 1 de enero de 1970 a las 10:42 de Lima.
const EN_1970: i64 = 56_520_000;
/// La última que acepta el contrato, del año 9999.
const ULTIMA: i64 = 253_402_300_799_999;

/// El lunes 21 a esa hora de Lima.
const fn a_las(horas: i64, minutos: i64) -> i64 {
    LUNES + horas * HORA + minutos * MINUTO
}

const ENTRO: i64 = a_las(8, 0);
const ABIERTA: Tramo = Tramo {
    inicio: ENTRO,
    cierre: None,
};
/// Se cerró el lunes a las 6:00 p. m.
const CIERRE: i64 = a_las(18, 0);
const CERRADA: Tramo = Tramo {
    inicio: ENTRO,
    cierre: Some(CIERRE),
};

const fn relojes(al_vender: i64, al_enviar: i64, ahora: i64) -> Relojes {
    Relojes {
        al_vender,
        al_enviar,
        ahora,
    }
}

/// Una hecha a esa hora en un celular bien puesto, y enviada dos semanas después.
const fn hecha(hora: i64) -> Relojes {
    let llega = LUNES + 14 * DIA;
    relojes(hora, llega, llega)
}

const fn momento(hora: i64, corregida: bool, cierre: Option<i64>) -> Option<Momento> {
    Some(Momento {
        hora,
        corregida,
        cierre,
    })
}

#[test]
fn ca_01_ca_02_la_tolerancia_es_de_5_minutos_y_el_plazo_de_3_dias() {
    assert_eq!((TOLERANCIA, PLAZO), (300_000, 259_200_000));
}

// --- CA-1: qué hora vale ---

#[test]
fn ca_01_la_tabla_que_hora_vale() {
    let llega = a_las(10, 52);
    for (celular, al_vender, al_enviar, ahora, queda, marcada) in [
        (
            "bien",
            a_las(10, 42),
            a_las(10, 52),
            llega,
            a_las(10, 42),
            false,
        ),
        (
            "4 minutos atrasado",
            a_las(10, 38),
            a_las(10, 48),
            llega,
            a_las(10, 38),
            false,
        ),
        (
            "3 minutos atrasado, recién entró",
            a_las(7, 58),
            a_las(8, 0),
            a_las(8, 3),
            a_las(8, 0),
            false,
        ),
        (
            "40 segundos atrasado, y se corrige antes de enviar",
            a_las(7, 59) + 30 * SEGUNDO,
            a_las(8, 0) + 30 * SEGUNDO,
            a_las(8, 0) + 30 * SEGUNDO,
            a_las(8, 0),
            false,
        ),
        (
            "adelantado 2 años",
            DOS_ANIOS_DESPUES + 10 * HORA + 42 * MINUTO,
            DOS_ANIOS_DESPUES + 10 * HORA + 52 * MINUTO,
            llega,
            a_las(10, 42),
            true,
        ),
        (
            "corregido entre los dos",
            DOS_ANIOS_DESPUES + 10 * HORA + 42 * MINUTO,
            a_las(10, 52),
            llega,
            a_las(10, 52),
            true,
        ),
        (
            "prendido en 1970 y corregido después",
            EN_1970,
            a_las(10, 52),
            llega,
            a_las(8, 0),
            true,
        ),
    ] {
        let relojes = relojes(al_vender, al_enviar, ahora);
        assert_eq!(
            situar(relojes, ABIERTA, None),
            momento(queda, marcada, None),
            "{celular}"
        );
    }
}

#[test]
fn ca_01_la_calculada_es_ahora_menos_lo_que_paso_en_el_celular() {
    let ahora = a_las(10, 52);
    for (que, al_vender, al_enviar, calculada) in [
        ("bien", a_las(10, 42), a_las(10, 52), a_las(10, 42)),
        ("atrasado", a_las(10, 38), a_las(10, 48), a_las(10, 42)),
        ("en 1970", EN_1970, EN_1970 + 1, ahora - 1),
        ("a la vez", a_las(3, 0), a_las(3, 0), ahora),
        // Le atrasaron la hora entre vender y enviar: nunca en el futuro.
        ("un milisegundo antes", 1, 0, ahora),
        ("dos años antes", DOS_ANIOS_DESPUES, a_las(10, 52), ahora),
        // No se limita al inicio de ninguna sesión: con ella se busca de cuál es.
        (
            "de hace un año",
            a_las(10, 52) - 365 * DIA,
            a_las(10, 52),
            ahora - 365 * DIA,
        ),
    ] {
        let relojes = relojes(al_vender, al_enviar, ahora);
        assert_eq!(relojes.calculada(), calculada, "{que}");
    }
}

/// Hasta 5 minutos exactos vale la del celular. Un milisegundo más, y se corrige.
#[test]
fn ca_01_los_5_minutos_al_milisegundo_por_los_dos_lados() {
    let (vendio, llega) = (a_las(12, 0), a_las(15, 0));
    for (corrido, queda, corregida) in [
        (-300_001, vendio, true),
        (-300_000, vendio - 300_000, false),
        (-299_999, vendio - 299_999, false),
        (-1, vendio - 1, false),
        (0, vendio, false),
        (1, vendio + 1, false),
        (299_999, vendio + 299_999, false),
        (300_000, vendio + 300_000, false),
        (300_001, vendio, true),
    ] {
        let relojes = relojes(vendio + corrido, llega + corrido, llega);
        assert_eq!(
            situar(relojes, ABIERTA, None),
            momento(queda, corregida, None),
            "{corrido}"
        );
    }
}

/// Un celular adelantado que vende y envía enseguida.
#[test]
fn ca_01_nunca_queda_en_el_futuro() {
    let ahora = a_las(12, 0);
    for (adelanto, tardo, queda, corregida) in [
        (4 * MINUTO, 0, ahora, false),
        (4 * MINUTO, MINUTO, ahora, false),
        (4 * MINUTO, 4 * MINUTO, ahora, false),
        (4 * MINUTO, 4 * MINUTO + 1, ahora - 1, false),
        (5 * MINUTO, 0, ahora, false),
        (5 * MINUTO + 1, 0, ahora, true),
        (5 * MINUTO + 1, MINUTO, ahora - MINUTO, true),
    ] {
        let relojes = relojes(ahora + adelanto - tardo, ahora + adelanto, ahora);
        assert_eq!(
            situar(relojes, ABIERTA, None),
            momento(queda, corregida, None),
            "{adelanto} {tardo}"
        );
    }
}

#[test]
fn ca_01_nunca_antes_del_inicio_de_la_sesion_al_milisegundo() {
    for (vendio, queda, corregida) in [
        (ENTRO + 1, ENTRO + 1, false),
        (ENTRO, ENTRO, false),
        (ENTRO - 1, ENTRO, false),
        (ENTRO - 300_000, ENTRO, false),
        (ENTRO - 300_001, ENTRO, true),
        (ENTRO - 40 * DIA, ENTRO, true),
    ] {
        assert_eq!(
            situar(hecha(vendio), ABIERTA, None),
            momento(queda, corregida, None),
            "{}",
            vendio - ENTRO
        );
    }
    // El celular va 4 minutos atrasado: la suya queda antes del inicio y la calculada, después.
    let atrasado = relojes(ENTRO - 1, ENTRO + HORA - 4 * MINUTO, ENTRO + HORA);
    assert_eq!(situar(atrasado, ABIERTA, None), momento(ENTRO, false, None));
}

/// El inicio se lee subido al milisegundo: una venta enviada en ese mismo puede llegar «antes».
#[test]
fn ca_01_una_sesion_que_empieza_en_este_milisegundo_no_rompe_nada() {
    let ahora = ENTRO - 1;
    let queda = situar(relojes(ahora, ahora, ahora), ABIERTA, None).unwrap();
    assert!((ENTRO - 1..=ENTRO).contains(&queda.hora), "{queda:?}");
    assert_eq!((queda.corregida, queda.cierre), (false, None));
}

/// Los números más lejanos que acepta el contrato, de 0 al año 9999.
#[test]
fn ca_01_las_horas_mas_lejanas_del_contrato_no_rompen_nada() {
    let ahora = a_las(10, 52);
    for (al_vender, al_enviar, calculada, queda) in [
        (0, 0, ahora, ahora),
        (ULTIMA, ULTIMA, ahora, ahora),
        (ULTIMA, 0, ahora, ahora),
        (ULTIMA - 1, ULTIMA, ahora - 1, ahora - 1),
        (0, 1, ahora - 1, ahora - 1),
        // 1 797 868 320 000 − 253 402 300 799 999.
        (0, ULTIMA, -251_604_432_479_999, ENTRO),
    ] {
        let relojes = relojes(al_vender, al_enviar, ahora);
        assert_eq!(relojes.calculada(), calculada, "{al_vender} {al_enviar}");
        assert_eq!(
            situar(relojes, ABIERTA, None),
            momento(queda, true, None),
            "{al_vender} {al_enviar}"
        );
    }
}

/// Vender «hace 40 días» en una sesión de hace 41 no se marca: con ella abierta no hay plazo.
#[test]
fn ca_02_con_la_sesion_abierta_no_hay_plazo() {
    let sesion = Tramo {
        inicio: LUNES - 27 * DIA,
        cierre: None,
    };
    for vendio in [LUNES - 26 * DIA, LUNES, LUNES + 14 * DIA] {
        assert_eq!(
            situar(hecha(vendio), sesion, None),
            momento(vendio, false, None)
        );
    }
}

// --- CA-2: tras un cierre ---

/// Las seis filas, con las dos columnas. Todas llegan dos semanas después: el plazo es para hacerla.
#[test]
fn ca_02_la_tabla_tras_un_cierre() {
    let jueves = a_las(18, 0) + 3 * DIA;
    let marcada = Some(CIERRE);
    for (cuando, se_hizo, si_salio) in [
        ("lunes, 5:00 p. m.", a_las(17, 0), Some(None)),
        ("lunes, 6:05 p. m.", a_las(18, 5), Some(None)),
        (
            "lunes, 6:05:01 p. m.",
            a_las(18, 5) + SEGUNDO,
            Some(marcada),
        ),
        ("martes, 10:00 a. m.", a_las(10, 0) + DIA, Some(marcada)),
        ("jueves 24, 6:00 p. m.", jueves, Some(marcada)),
        ("jueves 24, 6:00:01 p. m.", jueves + SEGUNDO, None),
    ] {
        let relojes = hecha(se_hizo);
        assert_eq!(
            situar(relojes, CERRADA, None),
            si_salio.and_then(|cierre| momento(se_hizo, false, cierre)),
            "{cuando}"
        );
        assert_eq!(
            situar(relojes, CERRADA, Some(CIERRE)),
            si_salio.and_then(|_| momento(se_hizo, false, marcada)),
            "{cuando}, le quitaron el acceso"
        );
    }
}

#[test]
fn ca_02_los_bordes_del_cierre_al_milisegundo() {
    for (despues, esperado) in [
        (-1, Some(None)),
        (0, Some(None)),
        (1, Some(None)),
        (299_999, Some(None)),
        (300_000, Some(None)),
        (300_001, Some(Some(CIERRE))),
        (259_199_999, Some(Some(CIERRE))),
        (259_200_000, Some(Some(CIERRE))),
        (259_200_001, None),
    ] {
        let hora = CIERRE + despues;
        assert_eq!(
            situar(hecha(hora), CERRADA, None),
            esperado.and_then(|cierre| momento(hora, false, cierre)),
            "{despues}"
        );
        assert_eq!(
            situar(hecha(hora), CERRADA, Some(CIERRE)),
            esperado.and_then(|_| momento(hora, false, Some(CIERRE))),
            "{despues}, le quitaron el acceso"
        );
    }
}

/// Con el cierre se compara la calculada, y no la que marcaba el celular ni la que queda.
#[test]
fn ca_02_contra_el_cierre_vale_la_calculada() {
    let llega = LUNES + 14 * DIA;
    let corridos = [-4 * MINUTO, 4 * MINUTO];
    for corrido in corridos {
        let de = |calculada: i64| relojes(calculada + corrido, llega + corrido, llega);
        for (calculada, esperado) in [
            (CIERRE + 300_000, Some(None)),
            (CIERRE + 300_001, Some(Some(CIERRE))),
            (CIERRE + 259_200_000, Some(Some(CIERRE))),
            (CIERRE + 259_200_001, None),
        ] {
            assert_eq!(
                situar(de(calculada), CERRADA, None),
                esperado.and_then(|cierre: Option<i64>| {
                    // Marcada, queda con la calculada.
                    let corrido = if cierre.is_some() { 0 } else { corrido };
                    momento(calculada + corrido, false, cierre)
                }),
                "{corrido} {}",
                calculada - CIERRE
            );
        }
    }
    // Un reloj mal puesto no salva del plazo, y las dos marcas pueden ir juntas.
    let adelantado = |calculada: i64| relojes(calculada + 730 * DIA, llega + 730 * DIA, llega);
    assert_eq!(
        situar(adelantado(CIERRE + DIA), CERRADA, None),
        momento(CIERRE + DIA, true, Some(CIERRE))
    );
    assert_eq!(situar(adelantado(CIERRE + PLAZO + 1), CERRADA, None), None);
    // Uno que marca ahora una hora de antes del cierre tampoco.
    let atrasado = relojes(a_las(9, 0), a_las(9, 0), llega);
    assert_eq!(situar(atrasado, CERRADA, None), None);
}

/// El celular iba adelantado y corrigió su hora antes de enviar: no se sabe cuándo la hizo. Vale la hora
/// en que llega, marcada como hecha tras el cierre, y el plazo no se mira: llega cuando llegue, entra.
#[test]
fn ca_02_si_el_celular_corrigio_su_hora_antes_de_enviar_no_hay_plazo() {
    let marcada = Some(CIERRE);
    for (despues, cierre) in [
        // Hasta los 5 minutos no se dice nada, como con cualquier otra.
        (300_000, None),
        (300_001, marcada),
        (DIA, marcada),
        (259_200_000, marcada),
        (259_200_001, marcada),
        (14 * DIA, marcada),
        (365 * DIA, marcada),
    ] {
        let llega = CIERRE + despues;
        for (celular, al_vender, al_enviar, corregida) in [
            ("dos años", llega + 730 * DIA, llega, true),
            ("10 minutos", llega + 10 * MINUTO, llega, true),
            ("un milisegundo", llega + 1, llega, false),
            // Sigue mal después de corregirlo, y aun así se atrasó entre los dos.
            (
                "todavía en 2028",
                DOS_ANIOS_DESPUES + 1,
                DOS_ANIOS_DESPUES,
                true,
            ),
            // El reloj que marca al vender una hora de antes del cierre tampoco dice cuándo fue.
            ("a 1970", a_las(17, 0), EN_1970, true),
        ] {
            let relojes = relojes(al_vender, al_enviar, llega);
            assert_eq!(
                situar(relojes, CERRADA, None),
                momento(llega, corregida, cierre),
                "{celular}, llega a los {despues}"
            );
            // Si además le quitaron el acceso, se marca siempre; tras su cierre, con el suyo.
            let apartado = CIERRE + 7 * DIA;
            assert_eq!(
                situar(relojes, CERRADA, Some(apartado)),
                momento(llega, corregida, cierre.or(Some(apartado))),
                "{celular}, llega a los {despues}, le quitaron el acceso"
            );
        }
    }
}

/// La tabla del celular 2 años adelantado que llega el sábado 26 a las 10:00 a. m.
#[test]
fn ca_02_la_tabla_del_celular_adelantado() {
    let sabado = a_las(10, 0) + 5 * DIA;
    let en_2028 = |hora: i64| hora - LUNES + DOS_ANIOS_DESPUES;
    let lunes_a_las_5 = a_las(17, 0);
    for (que, al_vender, al_enviar, queda) in [
        (
            "corrigió su hora antes de enviar",
            en_2028(lunes_a_las_5),
            sabado,
            momento(sabado, true, Some(CIERRE)),
        ),
        (
            "sin corregir la hora",
            en_2028(lunes_a_las_5),
            en_2028(sabado),
            momento(lunes_a_las_5, true, None),
        ),
        ("la hizo el sábado, con la hora bien", sabado, sabado, None),
    ] {
        let relojes = relojes(al_vender, al_enviar, sabado);
        assert_eq!(situar(relojes, CERRADA, None), queda, "{que}");
    }
}

/// El borde, al milisegundo: con el envío a la misma hora que la venta, o después, el plazo sigue.
#[test]
fn ca_02_el_plazo_solo_se_perdona_si_el_envio_va_antes_que_la_venta() {
    let vence = CIERRE + 259_200_000;
    let marcada = |hora: i64| momento(hora, true, Some(CIERRE));
    let vendio = DOS_ANIOS_DESPUES;
    for (al_enviar, llega, esperado) in [
        (vendio - 1, vence, marcada(vence)),
        (vendio - 1, vence + 1, marcada(vence + 1)),
        (vendio, vence, marcada(vence)),
        (vendio, vence + 1, None),
        (vendio + 1, vence + 1, marcada(vence)),
        (vendio + 1, vence + 2, None),
    ] {
        let relojes = relojes(vendio, al_enviar, llega);
        let caso = (al_enviar - vendio, llega - vence);
        assert_eq!(situar(relojes, CERRADA, None), esperado, "{caso:?}");
        assert_eq!(
            situar(relojes, CERRADA, Some(CIERRE)),
            esperado,
            "{caso:?}, le quitaron el acceso"
        );
    }
}

/// Hecha más de 5 minutos después del cierre, queda con la calculada aunque el celular difiera menos de
/// 5, y no se dice que su hora estaba mal. Hasta los 5 justos vale la del celular, también si va marcada
/// porque a la que la envía le quitaron el acceso.
#[test]
fn ca_01_ca_02_hecha_tras_el_cierre_queda_con_la_calculada() {
    let llega = LUNES + 14 * DIA;
    let apartado = CIERRE + 7 * DIA;
    for (celular, corrido) in [
        ("4 minutos atrasado", -4 * MINUTO),
        ("4 minutos adelantado", 4 * MINUTO),
        ("5 minutos atrasado", -300_000),
        ("5 minutos adelantado", 300_000),
    ] {
        let de = |calculada: i64| relojes(calculada + corrido, llega + corrido, llega);
        let (justo, pasa) = (CIERRE + 300_000, CIERRE + 300_001);
        for (quien, quitado) in [("salió", None), ("lo apartaron", Some(apartado))] {
            assert_eq!(
                situar(de(justo), CERRADA, quitado),
                momento(justo + corrido, false, quitado),
                "{celular}, {quien}"
            );
            assert_eq!(
                situar(de(pasa), CERRADA, quitado),
                momento(pasa, false, Some(CIERRE)),
                "{celular}, {quien}"
            );
        }
        // Con más diferencia sí estaba mal.
        let mal = corrido.signum() * 300_001;
        assert_eq!(
            situar(relojes(pasa + mal, llega + mal, llega), CERRADA, None),
            momento(pasa, true, Some(CIERRE)),
            "{celular}"
        );
    }
}

/// Limitarla al inicio no la saca de antes del cierre: se marca solo por la hora.
#[test]
fn ca_02_una_de_antes_de_la_sesion_ya_cerrada_entra_en_su_inicio() {
    assert_eq!(
        situar(hecha(ENTRO - DIA), CERRADA, None),
        momento(ENTRO, true, None)
    );
    assert_eq!(
        situar(hecha(ENTRO - DIA), CERRADA, Some(CIERRE)),
        momento(ENTRO, true, Some(CIERRE))
    );
}

/// La venta es de una sesión que se cerró antes, y la envía otra a la que le quitaron el acceso: el
/// plazo es el de la suya, y se marca siempre.
#[test]
fn ca_02_una_de_antes_que_envia_quien_fue_apartado_se_marca_con_ese_cierre() {
    let apartado = CIERRE + 7 * DIA;
    for hora in [a_las(17, 0), CIERRE, CIERRE + TOLERANCIA] {
        assert_eq!(
            situar(hecha(hora), CERRADA, Some(apartado)),
            momento(hora, false, Some(apartado))
        );
    }
    let entre_los_dos = situar(hecha(CIERRE + DIA), CERRADA, Some(apartado));
    assert!(entre_los_dos.is_some_and(|m| m.cierre.is_some()));
    assert_eq!(
        situar(hecha(CIERRE + PLAZO + 1), CERRADA, Some(apartado)),
        None
    );
}

/// Hecha entre los dos cierres: vale el de la sesión de la que es, desde el primer milisegundo pasados
/// los 5 minutos hasta el último del plazo, y no el de la que envía.
#[test]
fn ca_02_hecha_tras_su_cierre_se_marca_con_el_suyo_aunque_aparten_a_la_que_envia() {
    let apartado = CIERRE + 7 * DIA;
    for (despues, cierre) in [
        (300_000, apartado),
        (300_001, CIERRE),
        (DIA, CIERRE),
        (259_200_000, CIERRE),
    ] {
        let hora = CIERRE + despues;
        assert_eq!(
            situar(hecha(hora), CERRADA, Some(apartado)),
            momento(hora, false, Some(cierre)),
            "{despues}"
        );
    }
}
