//! Casos de `vectores/calculo.json`. Lo incluyen el ejemplo que lo escribe y la
//! prueba que lo vigila, para que no puedan armar listas distintas.

use dominio::stock::{Compra, costo_de};
use dominio::{Costo, Dinero, Gramos, por_monto, por_peso, redondeo_efectivo};

/// Casos al azar por cada regla.
const AL_AZAR: usize = 200;
const SEMILLA: u64 = 0x4D69_426F_6465_6761;

#[derive(Clone, Copy)]
enum Regla {
    PorPeso {
        gramos: i64,
        precio_kilo: i64,
    },
    PorMonto {
        monto: i64,
        precio_kilo: i64,
    },
    RedondeoEfectivo {
        monto_exacto: i64,
    },
    Costo {
        cantidad: i64,
        pagado: i64,
        llego: i64,
    },
}

/// Los casos de la muestra del contrato, con sus identificadores.
const FIJOS: &[(&str, Regla)] = &[
    ("por_peso-co-03", peso(150, 350)),
    ("por_peso-co-02", peso(677, 350)),
    ("por_peso-mitad-justa-sube", peso(1, 500)),
    ("por_peso-bajo-la-mitad", peso(1, 499)),
    ("por_monto-co-04", monto(500, 2200)),
    ("por_monto-dos-soles-de-papa", monto(200, 350)),
    ("por_monto-minimo-un-gramo", monto(1, 5000)),
    ("redondeo_efectivo-co-02", redondeo(237)),
    ("redondeo_efectivo-co-03", redondeo(106)),
    ("redondeo_efectivo-co-01-ya-exacto", redondeo(1700)),
    ("redondeo_efectivo-menos-de-diez", redondeo(9)),
    ("costo-regla-6", costo(5, 1000, 12)),
    ("costo-tres-por-diez-soles-una", costo(1, 1000, 3)),
    ("costo-tres-por-diez-soles-las-tres", costo(3, 1000, 3)),
    ("costo-co-02", costo(677, 250, 1000)),
    ("costo-co-05-antes", costo(1, 380, 1)),
    ("costo-co-05-despues", costo(3, 4200, 10)),
    ("costo-un-kilo", costo(1000, 4500, 20_000)),
    ("costo-mitad-justa-sube", costo(1, 1, 2)),
    ("costo-bajo-la-mitad", costo(1, 1, 3)),
    ("costo-de-nada", costo(0, 1000, 3)),
    ("costo-topes", costo(999_999, 9_999_999, 1)),
];

const fn peso(gramos: i64, precio_kilo: i64) -> Regla {
    Regla::PorPeso {
        gramos,
        precio_kilo,
    }
}

const fn monto(monto: i64, precio_kilo: i64) -> Regla {
    Regla::PorMonto { monto, precio_kilo }
}

const fn redondeo(monto_exacto: i64) -> Regla {
    Regla::RedondeoEfectivo { monto_exacto }
}

const fn costo(cantidad: i64, pagado: i64, llego: i64) -> Regla {
    Regla::Costo {
        cantidad,
        pagado,
        llego,
    }
}

/// Generador SplitMix64: la misma semilla da siempre los mismos casos.
struct Azar(u64);

impl Azar {
    fn entre(&mut self, minimo: i64, maximo: i64) -> i64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        minimo + (z % (maximo - minimo + 1).unsigned_abs()).cast_signed()
    }
}

fn linea(id: &str, regla: Regla) -> String {
    let (nombre, entrada, esperado) = match regla {
        Regla::PorPeso {
            gramos,
            precio_kilo,
        } => {
            let importe = por_peso(Gramos::nuevo(gramos), Dinero::centimos(precio_kilo));
            (
                "por_peso",
                format!(r#""gramos": {gramos}, "precio_kilo": {precio_kilo}"#),
                importe.map(|i| format!(r#""importe": {}"#, i.en_centimos())),
            )
        }
        Regla::PorMonto { monto, precio_kilo } => {
            let gramos = por_monto(Dinero::centimos(monto), Dinero::centimos(precio_kilo));
            (
                "por_monto",
                format!(r#""monto": {monto}, "precio_kilo": {precio_kilo}"#),
                gramos.map(|g| format!(r#""gramos": {}"#, g.valor())),
            )
        }
        Regla::RedondeoEfectivo { monto_exacto } => {
            let total = redondeo_efectivo(Dinero::centimos(monto_exacto));
            (
                "redondeo_efectivo",
                format!(r#""monto_exacto": {monto_exacto}"#),
                Some(format!(r#""total": {}"#, total.en_centimos())),
            )
        }
        Regla::Costo {
            cantidad,
            pagado,
            llego,
        } => {
            let compra = Compra {
                pagado: Costo::centimos(pagado),
                cantidad: llego,
            };
            (
                "costo",
                format!(r#""cantidad": {cantidad}, "pagado": {pagado}, "llego": {llego}"#),
                costo_de(cantidad, compra).map(|c| format!(r#""costo": {}"#, c.en_centimos())),
            )
        }
    };
    let Some(esperado) = esperado else {
        panic!("el caso {id} no tiene resultado");
    };
    format!(
        r#"    {{"id": "{id}", "regla": "{nombre}", "entrada": {{{entrada}}}, "esperado": {{{esperado}}}}}"#
    )
}

/// El contenido completo del archivo.
pub fn generar() -> String {
    let mut lineas: Vec<String> = FIJOS.iter().map(|(id, regla)| linea(id, *regla)).collect();

    let mut azar = Azar(SEMILLA);
    for n in 1..=AL_AZAR {
        let caso = peso(azar.entre(1, 100_000), azar.entre(1, 100_000));
        lineas.push(linea(&format!("por_peso-azar-{n:03}"), caso));
    }
    for n in 1..=AL_AZAR {
        let caso = monto(azar.entre(1, 100_000), azar.entre(1, 100_000));
        lineas.push(linea(&format!("por_monto-azar-{n:03}"), caso));
    }
    for n in 1..=AL_AZAR {
        let caso = redondeo(azar.entre(0, 10_000_000));
        lineas.push(linea(&format!("redondeo_efectivo-azar-{n:03}"), caso));
    }
    for n in 1..=AL_AZAR {
        let caso = costo(
            azar.entre(1, 100_000),
            azar.entre(1, 100_000),
            azar.entre(1, 100_000),
        );
        lineas.push(linea(&format!("costo-azar-{n:03}"), caso));
    }

    format!(
        "{{\n  \"formato\": 1,\n  \"casos\": [\n{}\n  ]\n}}\n",
        lineas.join(",\n")
    )
}
