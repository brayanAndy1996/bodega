//! Spec 011: qué monto sirve como pago y cómo queda la cuenta (`valores.md`, «Pagar»; CA-1 a CA-3 y
//! CA-7). Lo que se perdona y lo que queda está escrito a mano.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::Dinero;
use dominio::pagos::{Pagada, monto_de_pago, pagar};
use dominio::ventas::Medio::{self, Efectivo, Fiado, Tarjeta, YapePlin};

/// `(redondeo, queda)`, o `None` si no se acepta.
fn paga(deuda: i64, monto: i64, medio: Medio) -> Option<(i64, i64)> {
    let pagada = pagar(Dinero::centimos(deuda), Dinero::centimos(monto), medio)?;
    let Pagada { redondeo, queda } = pagada;
    Some((redondeo.en_centimos(), queda.en_centimos()))
}

/// CO-06 y CO-07: dos pagos de una parte.
#[test]
fn co_06_y_co_07_una_parte_en_efectivo() {
    assert_eq!(paga(2250, 1000, Efectivo), Some((0, 1250)));
    assert_eq!(paga(1700, 1000, Efectivo), Some((0, 700)));
}

/// CA-3: la tabla de «Pagar», fila por fila.
#[test]
fn ca_03_la_tabla_de_pagar() {
    for (debe, monto, medio, da) in [
        (2250, 1000, Efectivo, Some((0, 1250))),
        (857, 850, Efectivo, Some((7, 0))),
        (857, 850, YapePlin, Some((0, 7))),
        (857, 850, Tarjeta, Some((0, 7))),
        (857, 857, YapePlin, Some((0, 0))),
        (857, 857, Tarjeta, Some((0, 0))),
        (857, 840, Efectivo, Some((0, 17))),
        (857, 857, Efectivo, None),
        (857, 860, Efectivo, None),
        (7, 10, Efectivo, None),
        (2000, 1500, Efectivo, Some((0, 500))),
        (500, 1500, Efectivo, None),
    ] {
        assert_eq!(paga(debe, monto, medio), da, "{debe} {monto} {medio:?}");
    }
}

/// Solo se perdona lo que no llega a una moneda, y solo a quien entrega la deuda bajada a la decena.
#[test]
fn ca_03_se_perdona_de_uno_a_nueve_centimos_y_nunca_diez() {
    for sueltos in 0..=9 {
        let debe = 850 + sueltos;
        assert_eq!(paga(debe, 850, Efectivo), Some((sueltos, 0)), "{debe}");
        assert_eq!(paga(debe, 840, Efectivo), Some((0, 10 + sueltos)), "{debe}");
        assert_eq!(paga(debe, 860, Efectivo), None, "{debe}");
        for medio in [YapePlin, Tarjeta] {
            assert_eq!(paga(debe, 850, medio), Some((0, sueltos)), "{debe}");
            assert_eq!(paga(debe, debe, medio), Some((0, 0)), "{debe}");
            assert_eq!(paga(debe, debe + 1, medio), None, "{debe}");
        }
    }
    // La deuda más chica que se cobra en efectivo.
    assert_eq!(paga(10, 10, Efectivo), Some((0, 0)));
    assert_eq!(paga(19, 10, Efectivo), Some((9, 0)));
    assert_eq!(paga(9, 10, Efectivo), None);
}

/// Quien no debe o tiene a favor no paga, y nadie paga fiando ni con un monto que no sirve.
#[test]
fn ca_07_lo_que_no_se_acepta() {
    for medio in [Efectivo, YapePlin, Tarjeta, Fiado] {
        for debe in [0, -7, -10, -1000, i64::MIN] {
            for monto in [-10, 0, 1, 10, 1000] {
                assert_eq!(paga(debe, monto, medio), None, "{debe} {monto} {medio:?}");
            }
        }
        for monto in [0, -1, -10, i64::MIN] {
            assert_eq!(paga(857, monto, medio), None, "{monto} {medio:?}");
        }
    }
    for monto in [7, 10, 850, 857] {
        assert_eq!(paga(857, monto, Fiado), None, "{monto}");
    }
}

/// Más que cualquier deuda real, sin desbordar.
#[test]
fn una_deuda_enorme_no_desborda() {
    // i64::MAX termina en 807.
    let (todo, decena) = (i64::MAX, i64::MAX - 7);
    assert_eq!(paga(todo, decena, Efectivo), Some((7, 0)));
    assert_eq!(paga(todo, todo, YapePlin), Some((0, 0)));
    assert_eq!(paga(todo, 1, Tarjeta), Some((0, todo - 1)));
    assert_eq!(paga(1, todo, YapePlin), None);
}

/// CA-7: `0`, `-10` y `857` en efectivo no son un pago.
#[test]
fn ca_07_que_monto_sirve() {
    for (centimos, medio, sirve) in [
        (0, Efectivo, false),
        (-10, Efectivo, false),
        (857, Efectivo, false),
        (1, Efectivo, false),
        (9, Efectivo, false),
        (10, Efectivo, true),
        (11, Efectivo, false),
        (850, Efectivo, true),
        (99_999_990, Efectivo, true),
        (0, YapePlin, false),
        (-1, YapePlin, false),
        (1, YapePlin, true),
        (857, YapePlin, true),
        (0, Tarjeta, false),
        (-857, Tarjeta, false),
        (1, Tarjeta, true),
        (99_999_999, Tarjeta, true),
        (850, Fiado, false),
        (857, Fiado, false),
        (i64::MIN, Efectivo, false),
        (i64::MIN, YapePlin, false),
    ] {
        let esperado = sirve.then_some(Dinero::centimos(centimos));
        assert_eq!(
            monto_de_pago(centimos, medio),
            esperado,
            "{centimos} {medio:?}"
        );
    }
}
