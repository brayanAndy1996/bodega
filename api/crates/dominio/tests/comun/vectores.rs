//! Casos de `vectores/calculo.json`. Lo incluyen el ejemplo que lo escribe y la
//! prueba que lo vigila, para que no puedan armar listas distintas.

use dominio::pagos::pagar;
use dominio::stock::{Compra, costo_de};
use dominio::ventas::{
    Cuenta, Medio, cuenta, linea_por_monto, linea_por_peso, monto_pedido, por_unidad,
};
use dominio::{Costo, Dinero, Gramos, por_monto, por_peso, redondeo_efectivo};

/// Casos al azar por cada regla.
const AL_AZAR: usize = 200;
const SEMILLA: u64 = 0x4D69_426F_6465_6761;

#[derive(Clone, Copy)]
enum Regla<'a> {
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
    /// Cada línea es `(cantidad, precio)`.
    Venta {
        medio: Medio,
        lineas: &'a [(i64, i64)],
    },
    VentaMixta {
        medio: Medio,
        lineas: &'a [Linea],
    },
    Pago {
        medio: Medio,
        deuda: i64,
        monto: i64,
    },
}

/// Una línea como viaja, sin su producto. `precio` es el de una unidad o el del kilo.
#[derive(Clone, Copy)]
enum Linea {
    Unidad { cantidad: i64, precio: i64 },
    Peso { gramos: i64, precio: i64 },
    Monto { monto: i64, precio: i64 },
    Otro { monto: i64 },
}

impl Linea {
    fn como_viaja(self) -> String {
        match self {
            Linea::Unidad { cantidad, precio } => {
                format!(r#"{{"modo": "unidad", "cantidad": {cantidad}, "precio": {precio}}}"#)
            }
            Linea::Peso { gramos, precio } => {
                format!(r#"{{"modo": "peso", "gramos": {gramos}, "precio": {precio}}}"#)
            }
            Linea::Monto { monto, precio } => {
                format!(r#"{{"modo": "monto", "monto": {monto}, "precio": {precio}}}"#)
            }
            Linea::Otro { monto } => format!(r#"{{"modo": "otro", "monto": {monto}}}"#),
        }
    }

    /// Su importe, y sus gramos si pesa.
    fn cuenta(self) -> Option<(Dinero, Option<Gramos>)> {
        match self {
            Linea::Unidad { cantidad, precio } => {
                Some((por_unidad(cantidad, Dinero::centimos(precio))?, None))
            }
            Linea::Peso { gramos, precio } => {
                let gramos = Gramos::nuevo(gramos);
                let importe = linea_por_peso(gramos, Dinero::centimos(precio))?;
                Some((importe, Some(gramos)))
            }
            Linea::Monto { monto, precio } => {
                let monto = Dinero::centimos(monto);
                let gramos = linea_por_monto(monto, Dinero::centimos(precio))?;
                Some((monto, Some(gramos)))
            }
            Linea::Otro { monto } => Some((monto_pedido(monto)?, None)),
        }
    }
}

/// Los casos de la muestra del contrato, con sus identificadores.
const FIJOS: &[(&str, Regla<'static>)] = &[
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

/// Los de la spec 006. Van al final del archivo, para no mover los que ya estaban.
const VENTAS_FIJAS: &[(&str, Regla<'static>)] = &[
    (
        "venta-co-01-por-unidad",
        venta(Medio::Efectivo, &[(1, 450), (3, 300), (5, 30)]),
    ),
    ("venta-co-08", venta(Medio::YapePlin, &[(2, 560)])),
    (
        "venta-redondeo-efectivo",
        venta(Medio::Efectivo, &[(1, 237)]),
    ),
    ("venta-redondeo-yape", venta(Medio::YapePlin, &[(1, 237)])),
    ("venta-redondeo-tarjeta", venta(Medio::Tarjeta, &[(1, 237)])),
    (
        "venta-redondea-una-vez-y-no-por-linea",
        venta(Medio::Efectivo, &[(1, 55), (1, 55)]),
    ),
    (
        "venta-minimo-en-efectivo",
        venta(Medio::Efectivo, &[(1, 10)]),
    ),
    ("venta-minimo-con-yape", venta(Medio::YapePlin, &[(1, 1)])),
    (
        "venta-tope",
        venta(Medio::YapePlin, &[(9_999, 10_000), (1, 9_999)]),
    ),
];

/// Los de la spec 008: lo que está en el borde, y los que no tienen resultado.
const BORDES: &[(&str, Regla<'static>)] = &[
    ("por_peso-nada", peso(0, 350)),
    ("por_peso-precio-cero", peso(677, 0)),
    ("por_peso-negativo", peso(-1, 350)),
    ("por_peso-precio-negativo", peso(677, -1)),
    ("por_monto-monto-cero", monto(0, 350)),
    ("por_monto-precio-cero", monto(200, 0)),
    ("por_monto-los-dos-cero", monto(0, 0)),
    ("por_monto-negativo", monto(-1, 350)),
    ("por_monto-precio-negativo", monto(200, -1)),
    ("por_monto-azafran", monto(10, 900_000)),
    ("por_monto-mitad-justa-sube", monto(5, 400)),
    ("por_monto-bajo-la-mitad", monto(5, 401)),
];

const MIXTAS_FIJAS: &[(&str, Regla<'static>)] = &[
    (
        "venta_mixta-co-01",
        mixta(
            Medio::Efectivo,
            &[
                de_unidad(1, 450),
                de_unidad(3, 300),
                de_monto(200, 350),
                de_unidad(5, 30),
            ],
        ),
    ),
    (
        "venta_mixta-co-02-efectivo",
        mixta(Medio::Efectivo, &[de_peso(677, 350)]),
    ),
    (
        "venta_mixta-co-02-yape",
        mixta(Medio::YapePlin, &[de_peso(677, 350)]),
    ),
    (
        "venta_mixta-co-03",
        mixta(Medio::Efectivo, &[de_peso(150, 350), de_peso(150, 350)]),
    ),
    (
        "venta_mixta-co-04",
        mixta(Medio::Efectivo, &[de_monto(500, 2200)]),
    ),
    (
        "venta_mixta-dos-de-157",
        mixta(Medio::Efectivo, &[de_peso(157, 350), de_peso(157, 350)]),
    ),
    (
        "venta_mixta-azafran",
        mixta(Medio::Efectivo, &[de_monto(10, 900_000)]),
    ),
    (
        "venta_mixta-mismos-numeros",
        mixta(Medio::YapePlin, &[de_peso(571, 350), de_monto(200, 350)]),
    ),
    (
        "venta_mixta-kilo-y-cuarto",
        mixta(Medio::Efectivo, &[de_peso(1250, 350)]),
    ),
    (
        "venta_mixta-solo-otro-monto",
        mixta(Medio::Efectivo, &[otro(305)]),
    ),
    (
        "venta_mixta-tope-de-peso",
        mixta(Medio::Tarjeta, &[de_peso(999_999, 100)]),
    ),
    (
        "venta_mixta-tope-de-monto",
        mixta(
            Medio::Tarjeta,
            &[de_monto(9_999_990, 10_000), otro(9_999_999)],
        ),
    ),
];

/// Los de la spec 010. Fiar no se redondea.
const FIADAS: &[(&str, Regla<'static>)] = &[
    ("venta-fiado-co-06", venta(Medio::Fiado, &[(5, 450)])),
    (
        "venta-fiado-no-se-redondea",
        venta(Medio::Fiado, &[(1, 237)]),
    ),
    ("venta-fiado-un-centimo", venta(Medio::Fiado, &[(1, 1)])),
    (
        "venta-fiado-suma-antes",
        venta(Medio::Fiado, &[(1, 53), (1, 53)]),
    ),
    (
        "venta-fiado-el-mayor",
        venta(Medio::Fiado, &[(10, 9_999_999), (9, 1)]),
    ),
];

/// Los de la spec 011. Lo que no se acepta no tiene resultado, sea 422 o 409.
const PAGOS: &[(&str, Regla<'static>)] = &[
    ("pago-co-06", pago(Medio::Efectivo, 2250, 1000)),
    ("pago-co-07", pago(Medio::Efectivo, 1700, 1000)),
    ("pago-todo-con-redondeo", pago(Medio::Efectivo, 857, 850)),
    ("pago-yape-no-redondea", pago(Medio::YapePlin, 857, 850)),
    ("pago-todo-con-yape", pago(Medio::YapePlin, 857, 857)),
    ("pago-todo-con-tarjeta", pago(Medio::Tarjeta, 857, 857)),
    ("pago-tarjeta-no-redondea", pago(Medio::Tarjeta, 857, 850)),
    ("pago-parcial-no-redondea", pago(Medio::Efectivo, 857, 840)),
    ("pago-falta-una-decena", pago(Medio::Efectivo, 860, 850)),
    ("pago-ya-exacto", pago(Medio::Efectivo, 850, 850)),
    ("pago-redondeo-1", pago(Medio::Efectivo, 851, 850)),
    ("pago-redondeo-9", pago(Medio::Efectivo, 859, 850)),
    (
        "pago-efectivo-con-centimos",
        pago(Medio::Efectivo, 857, 857),
    ),
    ("pago-efectivo-de-mas", pago(Medio::Efectivo, 857, 860)),
    ("pago-yape-de-mas", pago(Medio::YapePlin, 857, 858)),
    ("pago-siete-centimos-yape", pago(Medio::YapePlin, 7, 7)),
    ("pago-siete-centimos-efectivo", pago(Medio::Efectivo, 7, 10)),
    ("pago-cero", pago(Medio::Efectivo, 7, 0)),
    ("pago-negativo", pago(Medio::Efectivo, 857, -10)),
    ("pago-sin-deuda", pago(Medio::YapePlin, 0, 1)),
    ("pago-con-saldo-a-favor", pago(Medio::YapePlin, -1000, 1)),
    ("pago-nadie-paga-fiando", pago(Medio::Fiado, 857, 857)),
    (
        "pago-el-mayor",
        pago(Medio::Efectivo, 99_999_999, 99_999_990),
    ),
    (
        "pago-el-mayor-yape",
        pago(Medio::YapePlin, 99_999_999, 99_999_999),
    ),
];

const fn peso(gramos: i64, precio_kilo: i64) -> Regla<'static> {
    Regla::PorPeso {
        gramos,
        precio_kilo,
    }
}

const fn monto(monto: i64, precio_kilo: i64) -> Regla<'static> {
    Regla::PorMonto { monto, precio_kilo }
}

const fn redondeo(monto_exacto: i64) -> Regla<'static> {
    Regla::RedondeoEfectivo { monto_exacto }
}

const fn costo(cantidad: i64, pagado: i64, llego: i64) -> Regla<'static> {
    Regla::Costo {
        cantidad,
        pagado,
        llego,
    }
}

const fn venta(medio: Medio, lineas: &[(i64, i64)]) -> Regla<'_> {
    Regla::Venta { medio, lineas }
}

const fn mixta(medio: Medio, lineas: &[Linea]) -> Regla<'_> {
    Regla::VentaMixta { medio, lineas }
}

const fn pago(medio: Medio, deuda: i64, monto: i64) -> Regla<'static> {
    Regla::Pago {
        medio,
        deuda,
        monto,
    }
}

const fn de_unidad(cantidad: i64, precio: i64) -> Linea {
    Linea::Unidad { cantidad, precio }
}

const fn de_peso(gramos: i64, precio: i64) -> Linea {
    Linea::Peso { gramos, precio }
}

const fn de_monto(monto: i64, precio: i64) -> Linea {
    Linea::Monto { monto, precio }
}

const fn otro(monto: i64) -> Linea {
    Linea::Otro { monto }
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

fn linea(id: &str, regla: Regla<'_>) -> String {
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
        Regla::Venta { medio, lineas } => {
            let importes: Option<Vec<Dinero>> = lineas
                .iter()
                .map(|&(cantidad, precio)| por_unidad(cantidad, Dinero::centimos(precio)))
                .collect();
            let cobrado = importes.and_then(|importes| cuenta(&importes, medio));
            let medio = nombre_de(medio);
            let lineas: Vec<String> = lineas
                .iter()
                .map(|(cantidad, precio)| format!("[{cantidad}, {precio}]"))
                .collect();
            (
                "venta",
                format!(r#""medio": "{medio}", "lineas": [{}]"#, lineas.join(", ")),
                cobrado.map(lo_cobrado),
            )
        }
        Regla::VentaMixta { medio, lineas } => {
            let viajan: Vec<String> = lineas.iter().map(|l| l.como_viaja()).collect();
            let entrada = format!(
                r#""medio": "{}", "lineas": [{}]"#,
                nombre_de(medio),
                viajan.join(", ")
            );
            ("venta_mixta", entrada, esperado_mixta(medio, lineas))
        }
        Regla::Pago {
            medio,
            deuda,
            monto,
        } => {
            let pagada = pagar(Dinero::centimos(deuda), Dinero::centimos(monto), medio);
            (
                "pago",
                format!(
                    r#""medio": "{}", "deuda": {deuda}, "monto": {monto}"#,
                    nombre_de(medio)
                ),
                pagada.map(|p| {
                    format!(
                        r#""redondeo": {}, "queda": {}"#,
                        p.redondeo.en_centimos(),
                        p.queda.en_centimos()
                    )
                }),
            )
        }
    };
    // Sin resultado: `None` en Rust, `RangeError` en TypeScript.
    let esperado = esperado.map_or("null".to_owned(), |e| format!("{{{e}}}"));
    format!(
        r#"    {{"id": "{id}", "regla": "{nombre}", "entrada": {{{entrada}}}, "esperado": {esperado}}}"#
    )
}

fn nombre_de(medio: Medio) -> &'static str {
    match medio {
        Medio::Efectivo => "efectivo",
        Medio::YapePlin => "yape_plin",
        Medio::Tarjeta => "tarjeta",
        Medio::Fiado => "fiado",
    }
}

fn lo_cobrado(cuenta: Cuenta) -> String {
    format!(
        r#""monto_exacto": {}, "redondeo": {}, "total": {}"#,
        cuenta.monto_exacto.en_centimos(),
        cuenta.redondeo.en_centimos(),
        cuenta.total.en_centimos()
    )
}

fn esperado_mixta(medio: Medio, lineas: &[Linea]) -> Option<String> {
    let cuentas: Vec<(Dinero, Option<Gramos>)> =
        lineas.iter().map(|l| l.cuenta()).collect::<Option<_>>()?;
    let importes: Vec<Dinero> = cuentas.iter().map(|(importe, _)| *importe).collect();
    let cobrado = cuenta(&importes, medio)?;
    let importes: Vec<String> = importes
        .iter()
        .map(|i| i.en_centimos().to_string())
        .collect();
    let gramos: Vec<String> = cuentas
        .iter()
        .map(|(_, gramos)| gramos.map_or("null".to_owned(), |g| g.valor().to_string()))
        .collect();
    Some(format!(
        r#""importes": [{}], "gramos": [{}], {}"#,
        importes.join(", "),
        gramos.join(", "),
        lo_cobrado(cobrado)
    ))
}

fn linea_al_azar(azar: &mut Azar) -> Linea {
    match azar.entre(0, 3) {
        0 => de_unidad(azar.entre(1, 30), azar.entre(10, 5_000)),
        1 => de_peso(azar.entre(20, 5_000), azar.entre(50, 5_000)),
        2 => de_monto(azar.entre(10, 5_000), azar.entre(50, 5_000)),
        _ => otro(azar.entre(10, 5_000)),
    }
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
    lineas.extend(VENTAS_FIJAS.iter().map(|(id, regla)| linea(id, *regla)));
    let medios = [Medio::Efectivo, Medio::YapePlin, Medio::Tarjeta];
    for (n, medio) in (1..=AL_AZAR).zip(medios.into_iter().cycle()) {
        let cuantas = azar.entre(1, 6);
        let de_la_venta: Vec<(i64, i64)> = (0..cuantas)
            .map(|_| (azar.entre(1, 30), azar.entre(10, 5_000)))
            .collect();
        let caso = venta(medio, &de_la_venta);
        lineas.push(linea(&format!("venta-azar-{n:03}"), caso));
    }
    let nuevos = BORDES.iter().chain(MIXTAS_FIJAS);
    lineas.extend(nuevos.map(|(id, regla)| linea(id, *regla)));
    for (n, medio) in (1..=AL_AZAR).zip(medios.into_iter().cycle()) {
        let cuantas = azar.entre(1, 6);
        let de_la_venta: Vec<Linea> = (0..cuantas).map(|_| linea_al_azar(&mut azar)).collect();
        let caso = mixta(medio, &de_la_venta);
        lineas.push(linea(&format!("venta_mixta-azar-{n:03}"), caso));
    }
    let del_final = FIADAS.iter().chain(PAGOS);
    lineas.extend(del_final.map(|(id, regla)| linea(id, *regla)));

    format!(
        "{{\n  \"formato\": 1,\n  \"casos\": [\n{}\n  ]\n}}\n",
        lineas.join(",\n")
    )
}
