//! Ataque a `situar` tras quitar el plazo a quien corrige su hora (spec 014, R1): una rejilla de relojes
//! y cierres contra la regla escrita aparte. Lo que entra sin plazo nunca entra callado ni fuera de hora.

#![allow(clippy::unwrap_used)]

use dominio::horas::{Momento, Relojes, Tramo, situar};

const MINUTO: i64 = 60_000;
const DIA: i64 = 24 * 60 * MINUTO;
const TOLERANCIA: i64 = 5 * MINUTO;
const PLAZO: i64 = 3 * DIA;
/// El 10 de diciembre de 2026.
const ENTRO: i64 = 1_796_878_800_000;
const CIERRE: i64 = ENTRO + 11 * DIA;

#[test]
fn sin_plazo_entra_marcada_y_a_la_hora_en_que_llega() {
    let saltos = [
        0,
        1,
        MINUTO,
        TOLERANCIA,
        TOLERANCIA + 1,
        DIA,
        PLAZO,
        PLAZO + 1,
        90 * DIA,
        730 * DIA,
    ];
    let con_signo = || saltos.into_iter().flat_map(|s| [-s, s]);
    let sesion = Tramo {
        inicio: ENTRO,
        cierre: Some(CIERRE),
    };
    let (mut perdonadas, mut rechazadas) = (0, 0);
    for llega_tras in saltos {
        let ahora = CIERRE + llega_tras;
        for (mal, paso) in con_signo().flat_map(|mal| con_signo().map(move |paso| (mal, paso))) {
            for apartado in [None, Some(CIERRE), Some(ahora)] {
                let relojes = Relojes {
                    al_vender: ahora + mal,
                    al_enviar: ahora + mal + paso,
                    ahora,
                };
                let caso = format!("{relojes:?}, {apartado:?}");
                let calculada = ahora - paso.max(0);
                let Some(Momento {
                    hora,
                    corregida,
                    cierre,
                }) = situar(relojes, sesion, apartado)
                else {
                    rechazadas += 1;
                    assert!(paso >= 0 && calculada - CIERRE > PLAZO, "{caso}");
                    continue;
                };
                assert!((ENTRO..=ahora).contains(&hora), "{caso}: {hora}");
                assert!(paso < 0 || calculada - CIERRE <= PLAZO, "{caso}");
                // Nada de después del cierre entra callado, ni con una hora de antes de él.
                if calculada - CIERRE > TOLERANCIA {
                    assert_eq!((hora, cierre), (calculada, Some(CIERRE)), "{caso}");
                } else {
                    assert_eq!(cierre, apartado, "{caso}");
                }
                assert_eq!(
                    corregida,
                    (relojes.al_vender - calculada.max(ENTRO)).abs() > TOLERANCIA,
                    "{caso}"
                );
                if paso < 0 && llega_tras > PLAZO {
                    perdonadas += 1;
                    assert_eq!(hora, ahora, "{caso}");
                }
            }
        }
    }
    assert!(perdonadas > 0 && rechazadas > 0);
}

/// Con la sesión abierta no cambia nada: ni plazo ni marca de cierre, corrija su hora o no.
#[test]
fn con_la_sesion_abierta_corregir_la_hora_no_marca_un_cierre() {
    let abierta = Tramo {
        inicio: ENTRO,
        cierre: None,
    };
    let ahora = ENTRO + 30 * DIA;
    for paso in [-730 * DIA, -PLAZO, -1, 0, 1, PLAZO, 20 * DIA] {
        let relojes = Relojes {
            al_vender: ahora - paso,
            al_enviar: ahora,
            ahora,
        };
        let quedo = situar(relojes, abierta, None).unwrap();
        assert_eq!(quedo.cierre, None, "{paso}");
        assert_eq!(quedo.hora, ahora - paso.max(0), "{paso}");
    }
}
