//! Spec 020: hasta cuándo está cubierta una bodega y qué pasa al activarla (`valores.md`, «Estado» y
//! «Fechas al activar», F1 a F12). Aquí las fechas van como en esas tablas, por el último día
//! cubierto; `Plazo` lleva el siguiente. Las cuentas del barrido salen de un calendario armado con
//! `Dia::leer`, día por día.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::dia::Dia;
use dominio::suscripcion::Situacion::{self, Activa, Gracia, Prueba, SoloVer};
use dominio::suscripcion::{DIAS_DE_GRACIA, MESES_POR_PAGO, Plazo, TOPE_DE_MESES};

fn d(texto: &str) -> Dia {
    Dia::leer(texto).unwrap()
}

/// Todos los días que existen de `desde` a `hasta`, los dos años incluidos.
struct Calendario(Vec<Dia>);

impl Calendario {
    fn de(desde: i32, hasta: i32) -> Self {
        let mut dias = Vec::new();
        for anio in desde..=hasta {
            for mes in 1..=12 {
                for dia in 1..=31 {
                    dias.extend(Dia::leer(&format!("{anio:04}-{mes:02}-{dia:02}")));
                }
            }
        }
        Self(dias)
    }

    fn numero(&self, dia: Dia) -> usize {
        self.0.binary_search(&dia).unwrap()
    }

    fn siguiente(&self, dia: Dia) -> Dia {
        self.0[self.numero(dia) + 1]
    }

    fn anterior(&self, dia: Dia) -> Dia {
        self.0[self.numero(dia) - 1]
    }
}

/// `meses` después: el mismo día o, si no existe, el primero que exista hacia atrás.
fn meses_despues(dia: Dia, meses: u32) -> Dia {
    let (mut anio, mut mes) = (dia.anio, dia.mes);
    for _ in 0..meses {
        (anio, mes) = if mes == 12 {
            (anio + 1, 1)
        } else {
            (anio, mes + 1)
        };
    }
    (1..=dia.dia)
        .rev()
        .find_map(|dia| Dia::leer(&format!("{anio:04}-{mes:02}-{dia:02}")))
        .unwrap()
}

/// Un plazo dicho por sus últimos días cubiertos.
fn plazo(calendario: &Calendario, prueba: &str, pago: Option<&str>) -> Plazo {
    Plazo {
        prueba: calendario.siguiente(d(prueba)),
        pago: pago.map(|dia| calendario.siguiente(d(dia))),
    }
}

/// `(hoy, prueba hasta, pagado hasta, estado, meses, queda hasta)`.
type Fila = (
    &'static str,
    &'static str,
    Option<&'static str>,
    Situacion,
    u32,
    Option<&'static str>,
);

#[rustfmt::skip]
const FILAS: [Fila; 12] = [
    ("2026-12-28", "2027-01-06", None,               Prueba,  1,  Some("2027-02-06")),
    ("2027-01-11", "2027-01-06", None,               Gracia,  1,  Some("2027-02-06")),
    ("2027-01-12", "2027-01-06", None,               SoloVer, 1,  Some("2027-02-11")),
    ("2027-02-01", "2027-01-06", Some("2027-02-06"), Activa,  1,  Some("2027-03-06")),
    ("2027-02-11", "2027-01-06", Some("2027-02-06"), Gracia,  1,  Some("2027-03-06")),
    ("2027-02-12", "2027-01-06", Some("2027-02-06"), SoloVer, 1,  Some("2027-03-11")),
    ("2027-02-01", "2027-01-06", Some("2027-02-06"), Activa,  12, Some("2028-02-06")),
    ("2027-01-31", "2026-12-01", None,               SoloVer, 1,  Some("2027-02-27")),
    ("2028-01-31", "2026-12-01", None,               SoloVer, 1,  Some("2028-02-28")),
    ("2026-12-31", "2026-12-01", None,               SoloVer, 2,  Some("2027-02-27")),
    ("2027-02-01", "2027-01-06", Some("2028-01-31"), Activa,  12, Some("2029-01-31")),
    ("2027-02-01", "2027-01-06", Some("2028-02-01"), Activa,  12, None),
];

#[test]
fn ca_11_f1_a_f12_queda_hasta_el_dia_de_la_tabla() {
    let calendario = Calendario::de(2026, 2030);
    for (n, (hoy, prueba, pago, _, meses, queda)) in (1..).zip(FILAS) {
        let activada = plazo(&calendario, prueba, pago).al_activar(d(hoy), meses);
        let ultimo = activada.map(|dia| calendario.anterior(dia));
        assert_eq!(ultimo, queda.map(d), "F{n}");
    }
}

#[test]
fn ca_10_f1_a_f12_estan_en_el_estado_de_la_tabla() {
    let calendario = Calendario::de(2026, 2030);
    for (n, (hoy, prueba, pago, estado, ..)) in (1..).zip(FILAS) {
        let plazo = plazo(&calendario, prueba, pago);
        assert_eq!(plazo.situacion(d(hoy)), estado, "F{n}");
        assert_eq!(plazo.ultimo_dia(), d(pago.unwrap_or(prueba)), "F{n}");
    }
}

/// «Estado»: hasta el último día pagado, de prueba, los 5 que siguen, y después.
#[test]
fn ca_10_el_estado_cambia_en_su_dia() {
    let calendario = Calendario::de(2026, 2030);
    let pagada = Some("2027-02-06");
    for (prueba, pago, hoy, estado) in [
        // El ejemplo de `valores.md`, con último día 2027-02-06.
        ("2027-01-06", pagada, "2027-02-05", Activa),
        ("2027-01-06", pagada, "2027-02-06", Activa),
        ("2027-01-06", pagada, "2027-02-07", Gracia),
        ("2027-01-06", pagada, "2027-02-11", Gracia),
        ("2027-01-06", pagada, "2027-02-12", SoloVer),
        ("2027-01-06", pagada, "2030-01-01", SoloVer),
        // Pagó durante la prueba: ya no está en prueba.
        ("2027-01-06", pagada, "2027-01-06", Activa),
        ("2027-01-06", pagada, "2026-12-22", Activa),
        // Solo prueba.
        ("2027-01-06", None, "2026-12-22", Prueba),
        ("2027-01-06", None, "2027-01-06", Prueba),
        ("2027-01-06", None, "2027-01-07", Gracia),
        ("2027-01-06", None, "2027-01-11", Gracia),
        ("2027-01-06", None, "2027-01-12", SoloVer),
        // La prueba llega más lejos que lo pagado: manda ella, y es prueba solo tras lo pagado.
        ("2027-02-20", pagada, "2027-02-06", Activa),
        ("2027-02-20", pagada, "2027-02-07", Prueba),
        ("2027-02-20", pagada, "2027-02-20", Prueba),
        ("2027-02-20", pagada, "2027-02-21", Gracia),
        ("2027-02-20", pagada, "2027-02-25", Gracia),
        ("2027-02-20", pagada, "2027-02-26", SoloVer),
        // Las dos el mismo día.
        ("2027-02-06", pagada, "2027-02-06", Activa),
        ("2027-02-06", pagada, "2027-02-07", Gracia),
        // De un mes, de un año y de un febrero de 29 a otro.
        ("2027-01-29", None, "2027-02-03", Gracia),
        ("2027-01-29", None, "2027-02-04", SoloVer),
        ("2026-12-29", None, "2027-01-03", Gracia),
        ("2026-12-29", None, "2027-01-04", SoloVer),
        ("2028-02-27", None, "2028-03-03", Gracia),
        ("2028-02-27", None, "2028-03-04", SoloVer),
        ("2027-02-27", None, "2027-03-04", Gracia),
        ("2027-02-27", None, "2027-03-05", SoloVer),
    ] {
        let sale = plazo(&calendario, prueba, pago).situacion(d(hoy));
        assert_eq!(sale, estado, "{prueba}, {pago:?}, {hoy}");
    }
}

#[test]
fn ca_10_el_ultimo_dia_es_el_mas_lejano() {
    let calendario = Calendario::de(2026, 2030);
    for (prueba, pago, ultimo) in [
        ("2027-01-06", None, "2027-01-06"),
        ("2027-01-06", Some("2027-02-06"), "2027-02-06"),
        ("2027-02-20", Some("2027-02-06"), "2027-02-20"),
        ("2027-02-06", Some("2027-02-06"), "2027-02-06"),
        ("2026-12-31", None, "2026-12-31"),
        ("2027-02-28", None, "2027-02-28"),
        ("2028-02-29", None, "2028-02-29"),
        ("2027-04-30", Some("2028-02-28"), "2028-02-28"),
    ] {
        let sale = plazo(&calendario, prueba, pago).ultimo_dia();
        assert_eq!(sale, d(ultimo), "{prueba}, {pago:?}");
    }
}

/// De 1 a 12, en cualquier estado. Lo demás no se activa, ni un número enorme se da la vuelta.
#[test]
fn ca_11_solo_se_activa_de_1_a_12_meses() {
    assert_eq!((DIAS_DE_GRACIA, MESES_POR_PAGO, TOPE_DE_MESES), (5, 12, 24));
    let calendario = Calendario::de(2026, 2030);
    for (hoy, prueba, pago, ..) in FILAS.into_iter().take(10) {
        let plazo = plazo(&calendario, prueba, pago);
        for meses in [0, 13, 14, 24, 25, 256, 257, 65_537, 1 << 31, u32::MAX] {
            assert_eq!(plazo.al_activar(d(hoy), meses), None, "{hoy}, {meses}");
        }
        for meses in 1..=12 {
            let queda = plazo.al_activar(d(hoy), meses);
            assert!(queda.is_some(), "{hoy}, {meses}");
        }
    }
}

/// El tope, día por día: 24 meses contados desde hoy, incluido el último.
#[test]
fn ca_11_el_tope_es_de_24_meses_desde_hoy() {
    let calendario = Calendario::de(2026, 2032);
    for (hoy, pago, meses, queda) in [
        ("2027-02-01", "2028-12-31", 1, Some("2029-01-31")),
        ("2027-02-01", "2029-01-01", 1, None),
        ("2027-02-01", "2028-07-31", 6, Some("2029-01-31")),
        ("2027-02-01", "2028-08-01", 6, None),
        // Ya está en el tope: ni un mes más.
        ("2027-02-01", "2029-01-31", 1, None),
        // Hoy es 29 de febrero, y dentro de 24 meses no hay 29.
        ("2028-02-29", "2029-02-27", 12, Some("2030-02-27")),
        ("2028-02-29", "2029-02-28", 12, None),
        // Y al revés: el mes al que se llega es más corto.
        ("2028-01-31", "2028-12-30", 12, Some("2029-12-30")),
        ("2028-01-31", "2029-01-30", 12, Some("2030-01-30")),
        ("2028-01-31", "2029-01-31", 12, None),
    ] {
        let sale = plazo(&calendario, "2027-01-06", Some(pago)).al_activar(d(hoy), meses);
        let ultimo = sale.map(|dia| calendario.anterior(dia));
        assert_eq!(ultimo, queda.map(d), "{hoy}, {pago}, {meses}");
    }
}

/// Barrido: cada día de 2027 y 2028, con la prueba y lo pagado de 40 días antes a 25 meses después, y
/// de 1 a 12 meses. Activar siempre alarga, nunca deja vencida hoy, y da lo que da el calendario.
#[test]
fn ca_11_activar_siempre_alarga_y_nunca_deja_vencida_hoy() {
    let calendario = Calendario::de(2026, 2033);
    let (primero, ultimo) = (d("2027-01-01"), d("2028-12-31"));
    let dias = calendario.numero(primero)..=calendario.numero(ultimo);
    let mut veces = [0_u32; 2];
    for numero in dias {
        let hoy = calendario.0[numero];
        let dentro_de = |dias: i32| {
            let numero = i32::try_from(numero).unwrap() + dias;
            calendario.0[usize::try_from(numero).unwrap()]
        };
        let tope = meses_despues(hoy, 24);
        for (prueba, pago) in [
            (-40, None),
            (-5, None),
            (-4, None),
            (0, None),
            (1, None),
            (16, None),
            (-40, Some(-5)),
            (-40, Some(-4)),
            (-40, Some(1)),
            (-40, Some(28)),
            (16, Some(3)),
            (-10, Some(364)),
            (-10, Some(366)),
            (-10, Some(700)),
            (-10, Some(740)),
        ] {
            let plazo = Plazo {
                prueba: dentro_de(prueba),
                pago: pago.map(dentro_de),
            };
            let fin = pago.map_or(prueba, |pago| prueba.max(pago));
            // Vencida hace más de 5 días, se cuenta desde hoy; si no, desde que se acaba.
            let desde = dentro_de(if fin < -4 { 0 } else { fin });
            let mut anterior = dentro_de(fin);
            for meses in 1..=12 {
                let que = format!("{hoy:?}, {plazo:?}, {meses}");
                let debe = meses_despues(desde, meses);
                let sale = plazo.al_activar(hoy, meses);
                assert_eq!(sale, (debe <= tope).then_some(debe), "{que}");
                let Some(queda) = sale else {
                    assert!(
                        fin > 300,
                        "pasó del tope sin tener casi un año pagado: {que}"
                    );
                    veces[1] += 1;
                    continue;
                };
                assert!(queda > anterior, "no alargó: {que}");
                anterior = queda;
                let activada = Plazo {
                    pago: Some(queda),
                    ..plazo
                };
                assert_eq!(activada.situacion(hoy), Activa, "{que}");
                assert_eq!(activada.ultimo_dia(), calendario.anterior(queda), "{que}");
                assert!(activada.ultimo_dia() >= hoy, "{que}");
                veces[0] += 1;
            }
        }
    }
    assert!(veces.iter().all(|n| *n > 5000), "{veces:?}");
}

// --- Sumar días y meses ---

#[test]
fn ca_11_sumar_meses_cae_en_el_mismo_dia_o_en_el_ultimo_del_mes() {
    for (dia, meses, queda) in [
        ("2027-01-31", 0, "2027-01-31"),
        ("2027-01-07", 1, "2027-02-07"),
        ("2027-01-28", 1, "2027-02-28"),
        ("2027-01-29", 1, "2027-02-28"),
        ("2027-01-31", 1, "2027-02-28"),
        ("2028-01-31", 1, "2028-02-29"),
        // No arrastra el recorte: de enero a marzo hay 31.
        ("2027-01-31", 2, "2027-03-31"),
        ("2027-03-31", 1, "2027-04-30"),
        ("2026-12-31", 2, "2027-02-28"),
        ("2026-12-01", 1, "2027-01-01"),
        ("2026-11-15", 1, "2026-12-15"),
        ("2026-12-15", 12, "2027-12-15"),
        ("2027-02-07", 12, "2028-02-07"),
        ("2028-02-29", 12, "2029-02-28"),
        ("2028-02-29", 48, "2032-02-29"),
        // 2100 no es bisiesto, y 2400 sí.
        ("2099-12-31", 2, "2100-02-28"),
        ("2399-12-31", 2, "2400-02-29"),
        ("1970-01-31", 1, "1970-02-28"),
        ("9999-11-30", 1, "9999-12-30"),
        ("1970-01-01", 96_359, "9999-12-01"),
    ] {
        assert_eq!(d(dia).mas_meses(meses), Some(d(queda)), "{dia} + {meses}");
    }
    for (dia, meses) in [
        ("9999-12-01", 1),
        ("9999-01-31", 12),
        ("1970-01-01", 96_360),
        ("2027-01-01", 1 << 31),
        ("2027-01-01", u32::MAX - 1),
        ("2027-12-31", u32::MAX),
    ] {
        assert_eq!(d(dia).mas_meses(meses), None, "{dia} + {meses}");
    }
}

/// Cada día de 4 años seguidos, con uno bisiesto, contra el calendario.
#[test]
fn ca_11_sumar_meses_da_lo_mismo_que_el_calendario() {
    for dia in Calendario::de(2026, 2029).0 {
        for meses in 0..=36 {
            let debe = meses_despues(dia, meses);
            assert_eq!(dia.mas_meses(meses), Some(debe), "{dia:?} + {meses}");
        }
    }
}

#[test]
fn ca_11_sumar_dias_da_lo_mismo_que_el_calendario() {
    // Con dos fines de siglo: 2000 fue bisiesto y 2100 no.
    let calendario = Calendario::de(1995, 2105);
    let cuantos = i32::try_from(calendario.0.len()).unwrap();
    for salto in [0, 1, 5, 16, 28, 31, 59, 60, 365, 366, 1461, 36_524, 36_525] {
        for (i, dia) in (0..cuantos - salto).zip(&calendario.0) {
            let otro = calendario.0[usize::try_from(i + salto).unwrap()];
            assert_eq!(dia.mas_dias(salto), Some(otro), "{dia:?} + {salto}");
            assert_eq!(otro.mas_dias(-salto), Some(*dia), "{otro:?} - {salto}");
        }
    }
}

#[test]
fn ca_11_sumar_dias_no_sale_de_1970_a_9999() {
    for (dia, dias, queda) in [
        ("1970-01-01", 0, Some("1970-01-01")),
        ("1970-01-02", -1, Some("1970-01-01")),
        ("1970-01-01", -1, None),
        ("9999-12-30", 1, Some("9999-12-31")),
        ("9999-12-31", 1, None),
        // Los que hay entre el primero y el último, contados con el calendario de Python.
        ("1970-01-01", 2_932_896, Some("9999-12-31")),
        ("1970-01-01", 2_932_897, None),
        ("9999-12-31", -2_932_896, Some("1970-01-01")),
        ("9999-12-31", -2_932_897, None),
        ("2027-01-06", i32::MAX, None),
        ("2027-01-06", i32::MIN, None),
        ("9999-12-31", i32::MAX, None),
        ("1970-01-01", i32::MIN, None),
    ] {
        assert_eq!(d(dia).mas_dias(dias), queda.map(d), "{dia} + {dias}");
    }
}

// --- Spec 022, CA-1: hasta cuándo vende y cuántos días quedan ---

/// «`MiSuscripcion`», fila por fila: `(hoy, prueba, pago, estado, vende_hasta, quedan)`.
#[test]
fn ca_01_de_022_vende_hasta_y_quedan_fila_por_fila() {
    let calendario = Calendario::de(2026, 2030);
    let (prueba, pagado) = ("2027-01-06", Some("2027-02-28"));
    for (hoy, pago, estado, vende_hasta, quedan) in [
        ("2027-01-01", None, Prueba, "2027-01-11", Some(5)),
        ("2027-01-06", None, Prueba, "2027-01-11", Some(0)),
        ("2027-01-07", None, Gracia, "2027-01-11", None),
        ("2027-01-11", None, Gracia, "2027-01-11", None),
        ("2027-01-12", None, SoloVer, "2027-01-11", None),
        ("2027-02-25", pagado, Activa, "2027-03-05", Some(3)),
    ] {
        let plazo = plazo(&calendario, prueba, pago);
        assert_eq!(plazo.situacion(d(hoy)), estado, "{hoy}");
        assert_eq!(plazo.vende_hasta(), d(vende_hasta), "{hoy}");
        assert_eq!(plazo.quedan(d(hoy)), quedan, "{hoy}");
    }
}

/// Manda lo más lejano entre la prueba y lo pagado, también al pasar de mes, de año y por un 29 de febrero.
#[test]
fn ca_01_de_022_vende_hasta_es_el_quinto_dia_tras_el_mas_lejano() {
    let calendario = Calendario::de(2026, 2030);
    for (prueba, pago, vende_hasta) in [
        ("2027-02-20", Some("2027-02-06"), "2027-02-25"),
        ("2027-02-06", Some("2027-02-06"), "2027-02-11"),
        ("2026-12-28", None, "2027-01-02"),
        ("2028-02-26", None, "2028-03-02"),
        ("2027-02-26", None, "2027-03-03"),
        ("2028-02-29", None, "2028-03-05"),
        ("2027-01-06", Some("2028-12-31"), "2029-01-05"),
    ] {
        let sale = plazo(&calendario, prueba, pago).vende_hasta();
        assert_eq!(sale, d(vende_hasta), "{prueba}, {pago:?}");
    }
}

/// Barrido contra el calendario: 60 días alrededor de cada último día. `vende_hasta` es el último en que
/// `situacion` no dice «Solo ver», y `quedan` solo está mientras algo cubre.
#[test]
fn ca_01_de_022_vende_hasta_y_quedan_dicen_lo_mismo_que_el_estado() {
    let calendario = Calendario::de(2026, 2030);
    let primero = calendario.numero(d("2027-01-01"));
    for ultimo in (primero..primero + 1200).step_by(7) {
        for prueba in [ultimo - 300, ultimo - 1, ultimo] {
            let plazo = Plazo {
                prueba: calendario.0[prueba + 1],
                pago: Some(calendario.0[ultimo + 1]),
            };
            assert_eq!(plazo.vende_hasta(), calendario.0[ultimo + 5]);
            for numero in ultimo - 30..ultimo + 30 {
                let hoy = calendario.0[numero];
                let quedan = ultimo.checked_sub(numero);
                let quedan = quedan.map(|dias| u32::try_from(dias).unwrap());
                assert_eq!(plazo.quedan(hoy), quedan, "{hoy:?}, {plazo:?}");
                let todavia = plazo.situacion(hoy) != SoloVer;
                assert_eq!(hoy <= plazo.vende_hasta(), todavia, "{hoy:?}, {plazo:?}");
                let cubre = matches!(plazo.situacion(hoy), Prueba | Activa);
                assert_eq!(quedan.is_some(), cubre, "{hoy:?}, {plazo:?}");
            }
        }
    }
}
