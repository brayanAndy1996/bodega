//! Spec 015, CA-10: 100 bodegas al azar dan lo mismo que la segunda cuenta de `comun/resumen.rs`, con
//! pagos, redondeos quitados, ventas atrasadas y anulaciones de otro día. En cuatro pruebas de 25, para
//! que corran a la vez.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{CARMEN, Escrito, LUCIA, fiado};
use comun::pagos::{pagado, pago};
use comun::productos::{LECHE, PAN};
use comun::resumen::{EnSuHora, Vista, escrito, numero_de, unidades, ver_resumen};
use comun::ventas::{GASEOSA, PAPA, QUESO, YAPE, efectivo, monto, otro, peso};
use comun::{Prueba, preparar};
use datos::{LineaVendida, Pago, Quien};
use dominio::Dinero;
use dominio::ventas::Medio;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Generador SplitMix64: la misma semilla da siempre las mismas bodegas.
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

    fn uno_de<T: Copy>(&mut self, de: &[T]) -> T {
        let ultimo = i64::try_from(de.len()).unwrap() - 1;
        de[usize::try_from(self.entre(0, ultimo)).unwrap()]
    }

    /// Una hora de Lima de ese día, muchas veces en el borde.
    fn hora(&mut self, dia: i64) -> String {
        let segundos = match self.entre(0, 4) {
            0 => 0,
            1 => 24 * 3600 - 1,
            _ => self.entre(0, 24 * 3600 - 1),
        };
        let (horas, minutos) = (segundos / 3600, segundos / 60 % 60);
        format!(
            "{} {horas:02}:{minutos:02}:{:02}",
            escrito(dia),
            segundos % 60
        )
    }

    /// Los importes se calculan aquí, sin `dominio`: al entero más cercano, y la mitad sube.
    fn linea(&mut self) -> LineaVendida {
        match self.entre(0, 6) {
            0 | 1 => unidades(LECHE, self.entre(1, 6), 450),
            2 => unidades(PAN, self.entre(1, 20), 30),
            3 => unidades(GASEOSA, self.entre(1, 3), 303),
            4 => {
                let (gramos, (id, precio)) = (
                    self.entre(50, 3000),
                    self.uno_de(&[(PAPA.id, 350), (QUESO.id, 2200)]),
                );
                peso(id, gramos, precio, (gramos * precio + 500) / 1000)
            }
            5 => {
                let importe = self.entre(1, 30) * 50;
                monto(PAPA.id, importe, 350, (importe * 2000 + 350) / 700)
            }
            _ => otro(self.entre(1, 900)),
        }
    }
}

/// Lo que hay que ver pasar, para saber que el azar llegó a lo que importa.
#[derive(Debug, Default)]
struct Hubo {
    atrasadas: usize,
    sin_saber: usize,
    perdidas: usize,
    devueltos: usize,
    de_pagos: usize,
}

/// 50 cosas en una bodega, entre 40 días antes de `hoy` y un día después.
async fn una_bodega(prueba: &Prueba, azar: &mut Azar, n: u16, hoy: i64, hubo: &mut Hubo) -> Quien {
    let quien = prueba.otra_bodega(n).await;
    let leche = azar.uno_de(&[Some((380, 1)), Some((500, 1)), None]);
    let papa = azar.uno_de(&[Some((250, 1000)), None]);
    let gaseosa = azar.uno_de(&[Some((2400, 12)), Some((4000, 12)), None]);
    for (pedido, compra) in [
        (LECHE, leche),
        (PAPA, papa),
        (GASEOSA, gaseosa),
        (PAN, None),
        (QUESO, None),
    ] {
        prueba.con_costo(quien, pedido, compra).await;
    }
    prueba.sembrar_cliente(quien, CARMEN).await;
    prueba.sembrar_cliente(quien, LUCIA).await;
    // `(id, día)` de lo que todavía se puede anular.
    let mut ventas: Vec<(u128, i64)> = Vec::new();
    let mut pagos: Vec<(u128, i64)> = Vec::new();
    for paso in 0..50_u128 {
        let id = 0x1000 + paso;
        // La mitad, en la última semana.
        let atras = azar.uno_de(&[6, 40]);
        let dia = hoy - azar.entre(-1, atras);
        match azar.entre(0, 99) {
            0..50 => {
                let mut lineas = Vec::new();
                for _ in 0..azar.entre(1, 3) {
                    lineas.push(azar.linea());
                }
                let suma: i64 = lineas.iter().map(|l| l.importe.en_centimos()).sum();
                let pago = match azar.entre(0, 6) {
                    // Menos de 10 céntimos no se cobran en efectivo.
                    0..=1 if suma >= 10 => efectivo(100_000),
                    3 => Pago::Tarjeta,
                    4..=6 => fiado(azar.uno_de(&[CARMEN, LUCIA])),
                    _ => YAPE,
                };
                let hecha = azar.hora(dia);
                let tarda = azar.uno_de(&[0, 0, 0, 1, 2]).min(hoy + 1 - dia);
                let llego = if tarda == 0 {
                    hecha.clone()
                } else {
                    hubo.atrasadas += 1;
                    azar.hora(dia + tarda)
                };
                let cierre = azar.uno_de(&[None, Some("2023-12-01 00:00:00")]);
                let venta = EnSuHora {
                    id,
                    hecha: &hecha,
                    llego: &llego,
                    cierre: cierre.filter(|_| tarda > 0),
                    total: None,
                    lineas: &lineas,
                    pago,
                };
                prueba.vendida_en_su_hora(quien, &venta).await;
                ventas.push((id, dia));
            }
            50..75 => {
                let cliente = azar.uno_de(&[CARMEN, LUCIA]);
                if cobrar(prueba, azar, quien, id, cliente, dia).await {
                    pagos.push((id, dia));
                }
            }
            que => {
                let de = if que < 90 { &mut ventas } else { &mut pagos };
                if de.is_empty() {
                    continue;
                }
                // Muchas veces, lo último: así se va el redondeo con el que se cerró una cuenta.
                let ultimo = i64::try_from(de.len()).unwrap() - 1;
                let primero = azar.uno_de(&[0, ultimo]);
                let cual = usize::try_from(azar.entre(primero, ultimo)).unwrap();
                let (id, dia) = de.swap_remove(cual);
                // En el mismo día podría salir antes que la venta: para el resumen da igual.
                let cuando = azar.entre(dia, hoy + 1);
                let hora = azar.hora(cuando);
                if que < 90 {
                    prueba.anulada_el(quien, id, &hora).await;
                } else {
                    prueba.pago_anulado_el(quien, id, &hora).await;
                }
            }
        }
    }
    quien
}

/// Lo anota `Escritura::pagar`, con el redondeo que le toca, y se pone en su hora. `false` si no debe
/// nada que se pueda pagar.
async fn cobrar(
    prueba: &Prueba,
    azar: &mut Azar,
    quien: Quien,
    id: u128,
    cliente: Escrito,
    dia: i64,
) -> bool {
    let cliente_id = Uuid::from_u128(cliente.id);
    let mut lectura = prueba.base.leer(quien.bodega).await.unwrap();
    let cuenta = lectura.cuenta_de(cliente_id, None).await.unwrap();
    drop(lectura);
    let deuda = cuenta.unwrap().cliente.deuda;
    let (monto, medio) = match azar.entre(0, 3) {
        0 => (azar.entre(1, deuda.max(1)), Medio::YapePlin),
        1 => (azar.entre(0, deuda.max(0) / 10) * 10, Medio::Efectivo),
        // Todo lo que debe: con redondeo, si no termina en 0.
        _ => (deuda - deuda.rem_euclid(10), Medio::Efectivo),
    };
    if monto <= 0 || monto > deuda {
        return false;
    }
    pagado(&prueba.base, quien, pago(id, cliente, monto, medio)).await;
    prueba
        .sql(&format!(
            "UPDATE movimientos_cuenta
                SET hora = timestamp '{hora}' AT TIME ZONE 'America/Lima'
              WHERE bodega_id = '{bodega}' AND '{pago}' IN (id, de_pago);
             UPDATE clientes c
                SET ultima_vez = (SELECT max(hora) FROM movimientos_cuenta m
                                   WHERE m.bodega_id = c.bodega_id AND m.cliente_id = c.id)
              WHERE bodega_id = '{bodega}'",
            hora = azar.hora(dia),
            bodega = quien.bodega,
            pago = Uuid::from_u128(id)
        ))
        .await;
    true
}

async fn veinticinco(prueba: &Prueba, semilla: u64) {
    let mut azar = Azar(semilla);
    let mut hubo = Hubo::default();
    let mut por_ver = Vec::new();
    for n in 1..=25 {
        let hoy = azar.uno_de(&[
            "2026-12-22",
            "2026-12-01",
            "2026-08-31",
            "2026-03-01",
            "2026-01-01",
            "2026-01-03",
            "2024-03-01",
        ]);
        let hoy = numero_de(hoy);
        let quien = una_bodega(prueba, &mut azar, n, hoy, &mut hubo).await;
        // También unos días antes, con muchas cosas de después.
        por_ver.extend([hoy, hoy - 6].map(|dia| (quien.bodega, escrito(dia))));
    }
    let mut cuentas: Vec<Vista> = Vec::new();
    for (bodega, hoy) in &por_ver {
        cuentas.push(prueba.segunda_cuenta(*bodega, hoy).await);
    }
    for Vista { resumen, ganancias } in &cuentas {
        for (periodo, gano) in [
            (&resumen.de_hoy, ganancias.de_hoy),
            (&resumen.de_7_dias, ganancias.de_7_dias),
            (&resumen.del_mes, ganancias.del_mes),
        ] {
            hubo.sin_saber += usize::from(gano.ganancia.is_none());
            hubo.perdidas += usize::from(gano.ganancia < Some(Dinero::centimos(0)));
            hubo.devueltos += usize::from(periodo.devuelto > Dinero::centimos(0));
            hubo.de_pagos += usize::from(periodo.de_pagos > Dinero::centimos(0));
        }
    }
    // Redondeos que ya no valen, de pagos que sí.
    let quitados = "SELECT count(*)::text FROM movimientos_cuenta r
                     WHERE r.tipo = 'redondeo'
                       AND EXISTS (SELECT FROM movimientos_cuenta d
                                    WHERE d.bodega_id = r.bodega_id AND d.anula = r.id)
                       AND NOT EXISTS (SELECT FROM movimientos_cuenta d
                                        WHERE d.bodega_id = r.bodega_id AND d.anula = r.de_pago)";
    let quitados: usize = prueba.texto(quitados).await.parse().unwrap();
    for (que, cuantos, minimo) in [
        ("ventas atrasadas", hubo.atrasadas, 50),
        ("ganancias vacías", hubo.sin_saber, 5),
        ("pérdidas", hubo.perdidas, 5),
        ("devueltos", hubo.devueltos, 10),
        ("cobros de fiados", hubo.de_pagos, 20),
        ("redondeos quitados sin su pago", quitados, 5),
    ] {
        assert!(cuantos >= minimo, "solo {cuantos} {que}");
    }

    for ((bodega, hoy), cuenta) in por_ver.iter().zip(&cuentas) {
        let vista = ver_resumen(&prueba.base, *bodega, hoy).await;
        assert_eq!(&vista, cuenta, "{bodega}, {hoy}");
    }
}

/// Aquí no se prueba un corte de luz, y así va más rápido.
fn sin_esperar_al_disco(conexion: PgConnectOptions) -> PgConnectOptions {
    conexion.options([("synchronous_commit", "off")])
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_bodegas_al_azar_1(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    veinticinco(&prueba, 1510).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_bodegas_al_azar_2(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    veinticinco(&prueba, 1520).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_bodegas_al_azar_3(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    veinticinco(&prueba, 1530).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_bodegas_al_azar_4(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    veinticinco(&prueba, 1540).await;
}
