//! Spec 011, CA-15: 2 000 cuentas al azar dan lo mismo que una segunda implementación, escrita aquí
//! desde `valores.md` y sin nada de `dominio`. En cuatro pruebas de 500, para que corran a la vez.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{CARMEN, Escrito};
use comun::hechas::{HORA, anular};
use comun::pagos::{DePago, anular_pago, cuenta_entera, pagar, pago};
use comun::ventas::MINUTO;
use comun::{Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{Anulada, Pagado, PagoAnulado, Quien};
use dominio::ventas::Medio::{self, Efectivo, Tarjeta, YapePlin};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Generador SplitMix64: la misma semilla da siempre las mismas cuentas.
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
}

/// Un fiado o un pago. El redondeo va con su pago y vale o no por su cuenta.
#[derive(Clone, Copy, Debug)]
struct Fila {
    id: u128,
    es_pago: bool,
    /// Lo que se fió, o lo que entregó.
    monto: i64,
    redondeo: i64,
    vale: bool,
}

impl Fila {
    /// Lo que mueve hoy la deuda.
    fn mueve(&self) -> i64 {
        let monto = if self.vale { self.monto } else { 0 };
        if self.es_pago {
            -monto - self.redondeo
        } else {
            monto
        }
    }
}

/// La cuenta de una persona, en el orden en que llegó cada cosa.
#[derive(Debug, Default)]
struct EnMemoria(Vec<Fila>);

impl EnMemoria {
    fn deuda(&self) -> i64 {
        self.0.iter().map(Fila::mueve).sum()
    }

    fn fiar(&mut self, id: u128, monto: i64) {
        self.0.push(Fila {
            id,
            es_pago: false,
            monto,
            redondeo: 0,
            vale: true,
        });
    }

    /// El redondeo, o `None` si debe menos.
    fn pagar(&mut self, id: u128, monto: i64, medio: Medio) -> Option<i64> {
        let deuda = self.deuda();
        if monto > deuda {
            return None;
        }
        // Entrega la deuda bajada a la decena: lo que falta no llega a una moneda.
        let falta = deuda - monto;
        let redondeo = if medio == Efectivo && falta < 10 {
            falta
        } else {
            0
        };
        self.0.push(Fila {
            id,
            es_pago: true,
            monto,
            redondeo,
            vale: true,
        });
        Some(redondeo)
    }

    /// Se quita su redondeo y el del pago que lo dejó en cero: el primero, desde lo anulado, en que lo
    /// que vale suma 0 o menos. Después, lo perdonado nunca pasa de lo fiado: se quita desde el último.
    fn anular(&mut self, lugar: usize) {
        let mut suma = 0;
        let mut cierre = None;
        for (este, fila) in self.0.iter().enumerate() {
            suma += fila.mueve();
            if este >= lugar && suma <= 0 {
                cierre = Some(este);
                break;
            }
        }
        for cual in [Some(lugar), cierre].into_iter().flatten() {
            self.0[cual].redondeo = 0;
        }
        self.0[lugar].vale = false;
        let fiados = self.0.iter().filter(|fila| !fila.es_pago && fila.vale);
        let fiado: i64 = fiados.map(|fila| fila.monto).sum();
        while self.0.iter().map(|fila| fila.redondeo).sum::<i64>() > fiado {
            let ultimo = self.0.iter().rposition(|fila| fila.redondeo > 0);
            self.0[ultimo.unwrap()].redondeo = 0;
        }
    }

    fn lo_pagado(&self) -> i64 {
        let valen = self.0.iter().filter(|fila| fila.es_pago && fila.vale);
        valen.map(|fila| fila.monto).sum()
    }
}

/// Un monto de los que pasan en una bodega, con los que están en el borde de lo que se debe.
fn cuanto_paga(azar: &mut Azar, deuda: i64) -> (i64, Medio) {
    let medio = azar.uno_de(&[Efectivo, Efectivo, YapePlin, Tarjeta]);
    let decena = deuda - deuda.rem_euclid(10);
    let monto = match azar.entre(0, 5) {
        0 | 1 => decena,
        2 => deuda,
        3 => decena + azar.uno_de(&[-10, 10]),
        4 => azar.entre(1, 3000),
        _ => azar.entre(1, deuda.max(1)),
    };
    // En efectivo solo se entregan monedas: lo demás no llega hasta aquí.
    let monto = match medio {
        Efectivo => monto - monto.rem_euclid(10),
        _ => monto,
    };
    if monto > 0 {
        (monto, medio)
    } else {
        (10, medio)
    }
}

#[derive(Default)]
struct Hubo {
    redondeos: usize,
    rechazados: usize,
    a_favor: usize,
    /// Anulaciones que quitaron el redondeo de otro.
    ajenos: usize,
}

struct Persona<'a> {
    prueba: &'a Prueba,
    quien: Quien,
    escrito: Escrito,
    cuenta: EnMemoria,
}

impl Persona<'_> {
    async fn deuda_guardada(&self) -> i64 {
        let mut lectura = self.prueba.base.leer(self.quien.bodega).await.unwrap();
        let id = Uuid::from_u128(self.escrito.id);
        let cuenta = lectura.cuenta_de(id, None).await.unwrap();
        cuenta.unwrap().cliente.deuda
    }

    async fn paga(&mut self, pedido: DePago) -> Option<i64> {
        let esperado = self.cuenta.pagar(pedido.id, pedido.monto, pedido.medio);
        let respuesta = pagar(&self.prueba.base, self.quien, pedido).await;
        let (deuda, redondeo) = match &respuesta {
            Pagado::Nuevo(fila, cliente) => (cliente.deuda, Some(fila.redondeo)),
            Pagado::MayorQueLaDeuda(cliente) => (cliente.deuda, None),
            otra => panic!("{pedido:?}: {otra:?}"),
        };
        let esperada = (self.cuenta.deuda(), esperado);
        assert_eq!((deuda, redondeo), esperada, "{pedido:?} {:?}", self.cuenta);
        esperado
    }

    async fn anula(&mut self, lugar: usize) {
        let Fila {
            id, es_pago, vale, ..
        } = self.cuenta.0[lugar];
        if vale {
            self.cuenta.anular(lugar);
        }
        let base = &self.prueba.base;
        let deuda = if es_pago {
            match anular_pago(base, self.quien, id).await {
                PagoAnulado::Nuevo(_, cliente) if vale => cliente.deuda,
                PagoAnulado::Repetido(_, cliente) if !vale => cliente.deuda,
                otra => panic!("{lugar} {:?}: {otra:?}", self.cuenta),
            }
        } else {
            match anular(base, self.quien, id).await {
                Anulada::Nueva(..) if vale => {}
                Anulada::Repetida(..) if !vale => {}
                otra => panic!("{lugar} {:?}: {otra:?}", self.cuenta),
            }
            self.deuda_guardada().await
        };
        assert_eq!(deuda, self.cuenta.deuda(), "{lugar} {:?}", self.cuenta);
    }

    /// Lo que responde la cuenta, fila por fila.
    async fn se_ve_igual(&self) {
        let mut lectura = self.prueba.base.leer(self.quien.bodega).await.unwrap();
        let id = Uuid::from_u128(self.escrito.id);
        let filas = cuenta_entera(&mut lectura, id).await.unwrap();
        let mut se_ven: Vec<_> = filas
            .iter()
            .map(|fila| {
                let id = if fila.medio.is_some() {
                    fila.id
                } else {
                    fila.venta.unwrap()
                };
                let vale = fila.anulado.is_none();
                (id.as_u128(), fila.cambio, fila.redondeo, vale)
            })
            .collect();
        let mut esperadas: Vec<_> = self
            .cuenta
            .0
            .iter()
            .map(|fila| {
                let cambio = if fila.es_pago {
                    -fila.monto
                } else {
                    fila.monto
                };
                (fila.id, cambio, fila.redondeo, fila.vale)
            })
            .collect();
        se_ven.sort_unstable();
        esperadas.sort_unstable();
        assert_eq!(se_ven, esperadas);
    }
}

/// De 3 a 25 operaciones con cada persona, comparando la deuda después de cada una, y al final se anula
/// todo.
async fn al_azar(prueba: &Prueba, quien: Quien, semilla: u64, personas: u128) -> Hubo {
    let mut azar = Azar(semilla);
    let mut hubo = Hubo::default();
    for n in 0..personas {
        let escrito = Escrito {
            id: 0xD_0000 + n,
            ..CARMEN
        };
        prueba.sembrar_cliente(quien, escrito).await;
        let mut persona = Persona {
            prueba,
            quien,
            escrito,
            cuenta: EnMemoria::default(),
        };
        for paso in 0..azar.entre(3, 25) {
            let id = (n << 16) + u128::try_from(paso).unwrap() + 1;
            let que = azar.entre(0, 99);
            let deuda = persona.cuenta.deuda();
            if persona.cuenta.0.is_empty() || que < 38 {
                let monto = match azar.entre(0, 2) {
                    0 => azar.entre(1, 99),
                    1 => azar.entre(100, 3000),
                    _ => azar.entre(1, 30) * 50,
                };
                // Unas llegan atrasadas: la hora no decide nada.
                let hora = HORA + azar.entre(-9000, 9000) * MINUTO;
                prueba.sembrar_fiado(quien, id, escrito, monto, hora).await;
                persona.cuenta.fiar(id, monto);
            } else if que < 75 {
                let (monto, medio) = cuanto_paga(&mut azar, deuda);
                match persona.paga(pago(id, escrito, monto, medio)).await {
                    Some(0) => {}
                    Some(_) => hubo.redondeos += 1,
                    None => hubo.rechazados += 1,
                }
            } else {
                let ultimo = i64::try_from(persona.cuenta.0.len()).unwrap() - 1;
                let lugar = usize::try_from(azar.entre(0, ultimo)).unwrap();
                let de_antes: Vec<i64> = persona.cuenta.0.iter().map(|f| f.redondeo).collect();
                persona.anula(lugar).await;
                let ahora = persona.cuenta.0.iter().map(|f| f.redondeo).enumerate();
                hubo.ajenos += ahora
                    .filter(|&(este, redondeo)| este != lugar && redondeo != de_antes[este])
                    .count();
            }
            let a_favor = -persona.cuenta.deuda();
            assert!(
                a_favor <= persona.cuenta.lo_pagado(),
                "{:?}",
                persona.cuenta
            );
            hubo.a_favor += usize::from(a_favor > 0);
        }
        assert_eq!(persona.deuda_guardada().await, persona.cuenta.deuda());
        persona.se_ve_igual().await;
        // Al anular todo, en cualquier orden, queda en 0.
        while let Some(lugar) = {
            let valen: Vec<usize> = (0..persona.cuenta.0.len())
                .filter(|&lugar| persona.cuenta.0[lugar].vale)
                .collect();
            (!valen.is_empty()).then(|| azar.uno_de(&valen))
        } {
            persona.anula(lugar).await;
        }
        assert_eq!(persona.deuda_guardada().await, 0, "{:?}", persona.cuenta);
    }
    hubo
}

/// 500 cuentas: 250 en cada bodega, a la vez y con los mismos identificadores.
async fn quinientas(prueba: &Prueba, semilla: u64) {
    prueba.abrir().await;
    let (en_a, en_b) = tokio::join!(
        al_azar(prueba, QUIEN_A, semilla, 250),
        al_azar(prueba, QUIEN_B, semilla + 1, 250)
    );
    // Que el azar sí haya pasado por lo que importa.
    for (que, hubo) in [
        ("redondeos", en_a.redondeos.min(en_b.redondeos)),
        ("pagos de más", en_a.rechazados.min(en_b.rechazados)),
        ("saldos a favor", en_a.a_favor.min(en_b.a_favor)),
        ("redondeos de otro pago", en_a.ajenos.min(en_b.ajenos)),
    ] {
        assert!(hubo >= 20, "solo {hubo} {que}");
    }
}

/// Aquí no se prueba un corte de luz, y así va más rápido.
fn sin_esperar_al_disco(conexion: PgConnectOptions) -> PgConnectOptions {
    conexion.options([("synchronous_commit", "off")])
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_cuentas_al_azar_1(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    quinientas(&prueba, 1100).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_cuentas_al_azar_2(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    quinientas(&prueba, 1200).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_cuentas_al_azar_3(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    quinientas(&prueba, 1300).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_cuentas_al_azar_4(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(sin_esperar_al_disco(conexion));
    quinientas(&prueba, 1400).await;
}
