//! Escenarios de la spec 023, parte 1: cada uno junta varias reglas, como en las semanas en que a una bodega
//! le entran y se le van vendedores, uno cambia de bodega o el plan sube y baja. El dueño y tres vendedores
//! o más, en celulares propios y en el del mostrador. Al final, quién entra, qué ventas hay, a nombre de
//! quién, el stock y la ganancia se comparan con un cuaderno llevado aparte, y además van escritos a mano.
//!
//! Escritos desde `02-requerimientos.md` (RF-060, 061, 087, 099 a 102, S2 y CO-06) y `contrato/valores.md`
//! de la 023, y los de la 013, 014, 015 y 021, con datos inventados. Los días no se esperan:
//! [`Mundo::pasa`] corre hacia atrás todo lo que guarda la base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::Row;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const HORA: i64 = 60 * MINUTO;
/// Lo que una venta puede pasar de la hora de su cierre sin marcarse (014).
const TOLERANCIA: i64 = 5 * MINUTO;
/// Lo que puede demorar un pedido en una máquina lenta. Todo lo que se compara está a minutos.
const DEMORA: i64 = 60_000;

const DUENO: &str = "900000001";
const MARIA: &str = "900000002";
const LUIS: &str = "900000003";
const ROSA: &str = "900000004";
const PEDRO: &str = "900000005";
const JUANA: &str = "900000006";

// Además de `PIN`, el de los dueños, `PIN_NUEVO` y `OTRO_PIN`.
const PIN_DE_ROSA: &str = "283650";
const PIN_DE_PEDRO: &str = "739154";
const PIN_ERRADO: &str = "594071";

// --- Los errores, copiados de `contrato/valores.md` ---

const VENDEDOR_YA_GUARDADO: Fallo = (
    409,
    r#"{"codigo":"vendedor_ya_guardado","mensaje":"Ese vendedor ya se había guardado. Míralo en tu lista."}"#,
);
const PLAN_SIN_VENDEDORES: Fallo = (
    409,
    r#"{"codigo":"plan_sin_vendedores","mensaje":"Tu plan Básico no incluye vendedores."}"#,
);
const NUMERO_DE_OTRA_CUENTA: Fallo = (
    409,
    r#"{"codigo":"numero_de_otra_cuenta","mensaje":"Ese número ya tiene cuenta en Mi Bodega. Usa otro, o que su otra bodega le quite primero el acceso."}"#,
);
const RETIRADO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"El dueño de la bodega te quitó el acceso."}"#,
);
const SIN_VENDEDORES: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"La bodega cambió de plan y sus vendedores ya no pueden entrar. Habla con el dueño."}"#,
);
const PIN_DE_VENDEDOR: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Se creó un PIN nuevo para tu cuenta con un código del dueño. Si no fuiste tú, avísale."}"#,
);
const BODEGA_LIBERADA: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Esta bodega ya no se puede usar. Habla con el dueño."}"#,
);

/// Que sea ese error. El de los celulares llenos puede traer, además, una lista vacía.
#[track_caller]
fn es(r: &Respuesta, fallo: Fallo, caso: &str) {
    if fallo == TOPE_DE_CELULARES {
        let mut cuerpo = r.json(409);
        let lista = cuerpo.as_object_mut().unwrap().remove("celulares");
        assert!(lista.is_none_or(|l| l == json!([])), "{caso}: {}", r.texto);
        let espera: Value = serde_json::from_str(TOPE_DE_CELULARES.1).unwrap();
        assert_eq!(cuerpo, espera, "{caso}");
    } else {
        assert_eq!(r.par(), fallo, "{caso}");
    }
}

/// El identificador del vendedor número `n`.
fn vendedor_id(n: u32) -> String {
    format!("7e4de000-0000-4000-8000-{n:012}")
}

fn ruta_vendedor(n: u32) -> String {
    format!("/v1/dueno/vendedores/{}", vendedor_id(n))
}

/// Lo que ganan esas leches: S/ 4.50 cada una, y costaron 3 por S/ 10.00. Escrito a mano, de 1 a 6:
/// 4.50 − 3.33, 9.00 − 6.67, 13.50 − 10.00, 18.00 − 13.33, 22.50 − 16.67 y 27.00 − 20.00.
fn ganan(leches: i64) -> i64 {
    [0, 117, 233, 350, 467, 583, 700][usize::try_from(leches).unwrap()]
}

// --- La cuenta aparte ---

#[derive(Clone)]
struct Persona {
    bodega: u32,
    /// El de un vendedor, con su número. El dueño no tiene.
    vendedor: Option<(u32, &'static str)>,
    celular: String,
    /// Vacío hasta que un vendedor use su primer código.
    pin: Option<String>,
    activa: bool,
    /// Perdió el acceso porque la bodega bajó de plan.
    por_plan: bool,
}

impl Persona {
    fn dueno(&self) -> bool {
        self.vendedor.is_none()
    }
}

#[derive(Clone)]
struct Sesion {
    token: String,
    persona: usize,
    aparato: u32,
    entro: i64,
    cierre: Option<(i64, &'static str)>,
    /// Si cerrada entrega sus ventas: no, tras un PIN nuevo.
    conocida: bool,
    /// Cuándo el dueño le quitó el acceso a esa persona.
    apartada: Option<i64>,
}

#[derive(Clone)]
struct Codigo {
    persona: usize,
    cifras: String,
    creado: i64,
}

/// Una venta que ya está en las cuentas de una bodega.
#[derive(Clone, Debug)]
struct Anotada {
    bodega: u32,
    /// Quién la hizo, y quién la envió si fue otra persona.
    persona: String,
    entrego: Option<String>,
    total: i64,
    leches: i64,
    fiada: bool,
    hora: i64,
    /// Solo en las marcadas: el cierre que se le dice al dueño.
    cierre: Option<i64>,
    anulada: bool,
}

/// Una venta hecha en un celular, enviada o no: unas leches y, si sobra, «Otro monto».
#[derive(Clone, Copy)]
struct Venta {
    v: u32,
    hecha: i64,
    leches: i64,
    total: i64,
    fiada: bool,
}

/// Qué pasa al enviar una venta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Llega {
    SinMarca,
    Marcada,
    /// 401: ese token ya no entrega.
    NoEntrega,
    /// 422: se hizo más de 3 días después del cierre.
    Tarde,
}

/// Lo que debe pasar, según la spec, sin mirar el servidor. Las horas son las del cuento: milisegundos
/// desde 1970, con los días que se hicieron pasar ya sumados.
#[derive(Clone, Default)]
struct Cuaderno {
    /// El plan de cada bodega.
    planes: BTreeMap<u32, &'static str>,
    personas: Vec<Persona>,
    sesiones: Vec<Sesion>,
    codigos: Vec<Codigo>,
    ventas: BTreeMap<u32, Anotada>,
    /// Lo que pagó Carmen, la única que debe.
    pagado: i64,
}

impl Cuaderno {
    fn activa(&self, celular: &str) -> Option<usize> {
        let suya = |p: &Persona| p.activa && p.celular == celular;
        self.personas.iter().position(suya)
    }

    fn vendedor(&self, bodega: u32, n: u32) -> Option<usize> {
        let es = |p: &Persona| p.bodega == bodega && p.vendedor.is_some_and(|(m, _)| m == n);
        self.personas.iter().position(es)
    }

    fn bodega_de(&self, sesion: usize) -> u32 {
        self.personas[self.sesiones[sesion].persona].bodega
    }

    /// Cierra las que cumplan eso y sigan abiertas.
    fn cierra(&mut self, motivo: &'static str, ahora: i64, cuales: impl Fn(&Self, usize) -> bool) {
        for s in 0..self.sesiones.len() {
            if self.sesiones[s].cierre.is_none() && cuales(self, s) {
                self.sesiones[s].cierre = Some((ahora, motivo));
            }
        }
    }

    fn abre(&mut self, persona: usize, aparato: u32, ahora: i64) {
        self.sesiones.push(Sesion {
            token: String::new(),
            persona,
            aparato,
            entro: ahora,
            cierre: None,
            conocida: true,
            apartada: None,
        });
    }

    /// Los celulares de esa bodega con una sesión sin cerrar.
    fn abiertos(&self, bodega: u32) -> Vec<u32> {
        let suyas = (0..self.sesiones.len())
            .filter(|&s| self.bodega_de(s) == bodega && self.sesiones[s].cierre.is_none());
        let mut aparatos: Vec<u32> = suyas.map(|s| self.sesiones[s].aparato).collect();
        aparatos.sort_unstable();
        aparatos.dedup();
        aparatos
    }

    /// De quién dice el dueño que es cada celular abierto: el que entró último en él, o nada si es él mismo.
    fn de_quienes(&self, bodega: u32) -> Vec<Option<&'static str>> {
        let ultimo = |aparato: u32| {
            let suya = |s: &&Sesion| {
                s.aparato == aparato
                    && s.cierre.is_none()
                    && self.personas[s.persona].bodega == bodega
            };
            let sesion = self.sesiones.iter().rev().find(suya).unwrap();
            self.personas[sesion.persona]
                .vendedor
                .map(|(_, nombre)| nombre)
        };
        let mut nombres: Vec<_> = self.abiertos(bodega).into_iter().map(ultimo).collect();
        nombres.sort_unstable();
        nombres
    }

    fn hay_lugar(&self, bodega: u32, aparato: u32) -> bool {
        let abiertos = self.abiertos(bodega);
        abiertos.len() < 5 || abiertos.contains(&aparato)
    }

    /// Entra con su PIN.
    fn entra(
        &mut self,
        (aparato, celular, pin): (u32, &str, &str),
        ahora: i64,
    ) -> Result<(), Fallo> {
        let quien = self
            .activa(celular)
            .filter(|&p| self.personas[p].pin.as_deref() == Some(pin))
            .ok_or(CREDENCIALES_INVALIDAS)?;
        let bodega = self.personas[quien].bodega;
        if self.planes[&bodega] == "basico" {
            assert!(self.personas[quien].dueno(), "en Básico no hay vendedores");
            self.cierra("otro_celular", ahora, |c, s| {
                c.bodega_de(s) == bodega && c.sesiones[s].aparato != aparato
            });
        } else if !self.hay_lugar(bodega, aparato) {
            return Err(TOPE_DE_CELULARES);
        }
        self.abre(quien, aparato, ahora);
        Ok(())
    }

    /// Si ese número queda para otra cuenta. Quien nunca creó su PIN y no tiene un código que sirva pierde
    /// su lugar.
    fn queda_libre(&mut self, celular: &str, ahora: i64) -> bool {
        let Some(quien) = self.activa(celular) else {
            return true;
        };
        if self.personas[quien].pin.is_some() || self.codigo_de(quien, ahora).is_some() {
            return false;
        }
        self.personas[quien].activa = false;
        self.codigos.retain(|c| c.persona != quien);
        true
    }

    /// Su código, si todavía sirve.
    fn codigo_de(&self, persona: usize, ahora: i64) -> Option<&Codigo> {
        let suyo = |c: &&Codigo| c.persona == persona && ahora - c.creado < DIA;
        self.codigos.iter().find(suyo)
    }

    fn cabe(&self, bodega: u32) -> Result<(), Fallo> {
        if self.planes[&bodega] == "basico" {
            return Err(PLAN_SIN_VENDEDORES);
        }
        let suyos = |p: &&Persona| p.bodega == bodega && p.activa && !p.dueno();
        let cuantos = self.personas.iter().filter(suyos).count();
        assert!(cuantos < 10, "estos escenarios no llegan al tope");
        Ok(())
    }

    /// El dueño agrega a alguien, o repite el mismo pedido.
    fn agrega(
        &mut self,
        bodega: u32,
        (n, nombre, celular): (u32, &'static str, &str),
        ahora: i64,
    ) -> Result<usize, Fallo> {
        if let Some(ya) = self.vendedor(bodega, n) {
            let p = &self.personas[ya];
            let igual = p.activa && p.vendedor == Some((n, nombre)) && p.celular == celular;
            return if igual {
                Ok(ya)
            } else {
                Err(VENDEDOR_YA_GUARDADO)
            };
        }
        self.cabe(bodega)?;
        if !self.queda_libre(celular, ahora) {
            return Err(NUMERO_DE_OTRA_CUENTA);
        }
        self.personas.push(Persona {
            bodega,
            vendedor: Some((n, nombre)),
            celular: celular.to_owned(),
            pin: None,
            activa: true,
            por_plan: false,
        });
        Ok(self.personas.len() - 1)
    }

    /// El dueño le da un código, y con él su acceso si no lo tenía.
    fn da_un_codigo(&mut self, bodega: u32, n: u32, ahora: i64) -> Result<usize, Fallo> {
        let quien = self.vendedor(bodega, n).expect("no es de esa bodega");
        if !self.personas[quien].activa {
            self.cabe(bodega)?;
            let celular = self.personas[quien].celular.clone();
            if !self.queda_libre(&celular, ahora) {
                return Err(NUMERO_DE_OTRA_CUENTA);
            }
            self.personas[quien].activa = true;
            self.personas[quien].por_plan = false;
        }
        Ok(quien)
    }

    fn codigo_nuevo(&mut self, persona: usize, cifras: &str, creado: i64) {
        self.codigos.retain(|c| c.persona != persona);
        self.codigos.push(Codigo {
            persona,
            cifras: cifras.to_owned(),
            creado,
        });
    }

    /// Crea su PIN con un código. Da cuándo se había creado.
    fn usa_un_codigo(
        &mut self,
        (aparato, celular, cifras, nuevo): (u32, &str, &str, &str),
        ahora: i64,
    ) -> Result<i64, Fallo> {
        let quien = self.activa(celular).ok_or(CODIGO_DE_PIN_ERRADO)?;
        let creado = self
            .codigo_de(quien, ahora)
            .filter(|c| c.cifras == cifras)
            .ok_or(CODIGO_DE_PIN_ERRADO)?
            .creado;
        assert!(!self.personas[quien].dueno(), "aquí solo los usan ellos");
        if !self.hay_lugar(self.personas[quien].bodega, aparato) {
            return Err(TOPE_DE_CELULARES);
        }
        self.codigos.retain(|c| c.persona != quien);
        self.personas[quien].pin = Some(nuevo.to_owned());
        let suyas = |c: &Self, s: usize| c.sesiones[s].persona == quien;
        self.cierra("pin_restablecido", ahora, suyas);
        for sesion in self.sesiones.iter_mut().filter(|s| s.persona == quien) {
            sesion.conocida = false;
        }
        self.abre(quien, aparato, ahora);
        Ok(creado)
    }

    /// El dueño le quita el acceso. Otra vez, no cambia nada.
    fn quita(&mut self, bodega: u32, n: u32, ahora: i64) -> usize {
        let quien = self.vendedor(bodega, n).expect("no es de esa bodega");
        let p = &mut self.personas[quien];
        if p.activa || p.por_plan {
            p.activa = false;
            p.por_plan = false;
            self.codigos.retain(|c| c.persona != quien);
            self.cierra("retirado", ahora, |c, s| c.sesiones[s].persona == quien);
            for sesion in self.sesiones.iter_mut().filter(|s| s.persona == quien) {
                sesion.apartada.get_or_insert(ahora);
            }
        }
        quien
    }

    fn libera(&mut self, bodega: u32, ahora: i64) {
        self.cierra("numero_liberado", ahora, |c, s| c.bodega_de(s) == bodega);
        let Self {
            personas, codigos, ..
        } = self;
        codigos.retain(|c| personas[c.persona].bodega != bodega);
        for persona in personas.iter_mut().filter(|p| p.bodega == bodega) {
            persona.activa = false;
        }
    }

    /// Queda en ese plan. Al bajar a Básico pierden el acceso los vendedores, y sigue el celular del dueño.
    fn queda_en(&mut self, bodega: u32, plan: &'static str, ahora: i64) {
        if plan == "basico" && self.planes[&bodega] == "negocio" {
            self.cierra("cambio_de_plan", ahora, |c, s| {
                c.bodega_de(s) == bodega && !c.personas[c.sesiones[s].persona].dueno()
            });
            let quedan = self.abiertos(bodega).len();
            assert_eq!(quedan, 1, "el cuaderno no sabe cuál usó último");
            for (n, persona) in self.personas.iter_mut().enumerate() {
                if persona.bodega == bodega && persona.activa && !persona.dueno() {
                    persona.activa = false;
                    persona.por_plan = true;
                    self.codigos.retain(|c| c.persona != n);
                }
            }
        }
        self.planes.insert(bodega, plan);
    }

    /// Qué recibe esa sesión al pedir una lista.
    fn dice(&self, sesion: usize) -> Result<(), Fallo> {
        let Sesion {
            cierre, persona, ..
        } = &self.sesiones[sesion];
        let Some((_, motivo)) = cierre else {
            return Ok(());
        };
        let persona = &self.personas[*persona];
        Err(match (*motivo, persona.dueno(), persona.activa) {
            ("retirado", ..) => RETIRADO,
            ("cambio_de_plan", false, _) => SIN_VENDEDORES,
            ("numero_liberado", false, _) => BODEGA_LIBERADA,
            ("numero_liberado", true, _) => CERRADA_POR_NUMERO_LIBERADO,
            ("pin_restablecido", false, true) => PIN_DE_VENDEDOR,
            ("otro_celular", _, true) => CERRADA_POR_OTRO_CELULAR,
            _ => SESION_CERRADA,
        })
    }

    /// Una venta que llega con esa sesión (014, «De qué sesión es una venta» y «Tras un cierre»; 023,
    /// «Quitar» y «Al cambiar de plan»). El reloj de todos los celulares va bien.
    fn recibe(&mut self, sesion: usize, venta: &Venta) -> Llega {
        let envia = self.sesiones[sesion].clone();
        if envia.cierre.is_some() && !envia.conocida {
            return Llega::NoEntrega;
        }
        let bodega = self.bodega_de(sesion);
        // De qué sesión de ese mismo celular es.
        let de_quien = if venta.hecha >= envia.entro {
            sesion
        } else {
            // A 5 minutos o menos de entrar podría contar como de la nueva, por el reloj: aquí no pasa.
            assert!(envia.entro - venta.hecha > TOLERANCIA, "{}", venta.v);
            let antes = (0..self.sesiones.len())
                .filter(|&s| self.bodega_de(s) == bodega)
                .filter(|&s| self.sesiones[s].aparato == envia.aparato)
                .filter(|&s| self.sesiones[s].entro <= venta.hecha);
            let fin = |s: usize| self.sesiones[s].cierre.map_or(i64::MAX, |(en, _)| en);
            // La última en empezar de las que seguían abiertas; si ninguna, la última en cerrarse.
            let puesto = |s: &usize| {
                let seguia = fin(*s) >= venta.hecha;
                let desempata = if seguia { 0 } else { fin(*s) };
                (seguia, desempata, self.sesiones[*s].entro)
            };
            antes.max_by_key(puesto).expect("nadie había entrado ahí")
        };
        let duena = &self.sesiones[de_quien];
        let tras = duena
            .cierre
            .map(|(en, _)| en)
            .filter(|en| venta.hecha > en + TOLERANCIA);
        if tras.is_some_and(|en| venta.hecha > en + 3 * DIA) {
            return Llega::Tarde;
        }
        // La envía alguien a quien se lo quitaron, y con su sesión de antes. Bajar de plan no es quitárselo.
        let suya = &self.personas[envia.persona];
        let sin_acceso = envia
            .cierre
            .filter(|_| envia.apartada.is_some() || !(suya.activa || suya.por_plan))
            .map(|(en, _)| envia.apartada.unwrap_or(en));
        // Si la hizo antes de que se lo quitaran a una persona y la envía otra con su sesión abierta, la
        // spec no dice claro si va marcada: aquí no pasa.
        assert!(
            tras.is_some() || duena.persona == envia.persona || duena.apartada.is_none(),
            "la venta {} es dudosa",
            venta.v
        );
        let anotada = Anotada {
            bodega,
            persona: self.personas[duena.persona].celular.clone(),
            entrego: (duena.persona != envia.persona).then(|| suya.celular.clone()),
            total: venta.total,
            leches: venta.leches,
            fiada: venta.fiada,
            hora: venta.hecha,
            cierre: tras.or(sin_acceso),
            anulada: false,
        };
        // Repetida: vale como entró la primera vez.
        let anotada = self.ventas.entry(venta.v).or_insert(anotada);
        if anotada.cierre.is_some() {
            Llega::Marcada
        } else {
            Llega::SinMarca
        }
    }

    /// Los vendedores de una bodega como los ve el dueño: `nombre|celular|estado`, y con `+` si hay un
    /// código que sirve. Primero los que tienen acceso, por nombre; después los demás, que aquí también
    /// se ordenan por nombre.
    fn lista(&self, bodega: u32, ahora: i64) -> Vec<String> {
        let mut filas: Vec<(bool, String)> = Vec::new();
        for (n, p) in self.personas.iter().enumerate() {
            let Some((_, nombre)) = p.vendedor.filter(|_| p.bodega == bodega) else {
                continue;
            };
            let estado = match (p.activa, p.por_plan, &p.pin) {
                (true, _, None) => "por_entrar",
                (true, _, Some(_)) => "con_acceso",
                (false, true, _) => "sin_acceso_por_plan",
                (false, false, _) => "sin_acceso",
            };
            let codigo = self.codigo_de(n, ahora).map_or("", |_| "+");
            let fila = format!("{nombre}|{}|{estado}{codigo}", p.celular);
            filas.push((!p.activa, fila));
        }
        filas.sort();
        filas.into_iter().map(|(_, fila)| fila).collect()
    }

    fn deuda(&self) -> i64 {
        let fiadas = self.ventas.values().filter(|v| v.fiada && !v.anulada);
        fiadas.map(|v| v.total).sum::<i64>() - self.pagado
    }

    fn leches_que_quedan(&self, bodega: u32) -> i64 {
        let suyas = |v: &&Anotada| v.bodega == bodega && !v.anulada;
        50 - self
            .ventas
            .values()
            .filter(suyas)
            .map(|v| v.leches)
            .sum::<i64>()
    }
}

// --- El mundo ---

struct Mundo {
    prueba: Prueba,
    app: Router,
    admin: String,
    /// Cuánto se hizo pasar: lo que el cuento va adelante del reloj de verdad.
    pasado: i64,
    cuaderno: Cuaderno,
}

impl Mundo {
    /// El administrador adentro, y ninguna bodega.
    async fn nuevo(conexion: PgConnectOptions) -> Self {
        let prueba = Prueba::nueva(conexion);
        Self {
            app: prueba.servidor(CLAVE),
            admin: prueba.con_administrador().await,
            pasado: 0,
            cuaderno: Cuaderno::default(),
            prueba,
        }
    }

    fn ahora(&self) -> i64 {
        reloj() + self.pasado
    }

    /// Pasa ese tiempo para todo lo guardado, menos los libros que no se tocan, lo del administrador y los
    /// plazos de pago. Lee el catálogo: una columna nueva entra sola.
    async fn pasa(&mut self, tiempo: i64) {
        let columnas = format!(
            "SELECT format('UPDATE %I SET ', c.table_name) || string_agg(format(
                        CASE c.udt_name
                             WHEN 'timestamptz' THEN '%1$I = %1$I - interval %2$L'
                             ELSE '%1$I = ARRAY(SELECT f - interval %2$L
                                                  FROM unnest(%1$I) WITH ORDINALITY u(f, n)
                                                 ORDER BY n)' END,
                        c.column_name, '{tiempo} milliseconds'), ', ')
               FROM information_schema.columns c
               JOIN information_schema.tables t USING (table_schema, table_name)
              WHERE table_schema = 'public' AND t.table_type = 'BASE TABLE'
                AND c.udt_name IN ('timestamptz', '_timestamptz')
                AND c.column_name NOT IN ('prueba_hasta', 'pago_hasta', 'solo_ver_desde')
                AND c.table_name NOT IN ('_sqlx_migrations', 'administradores', 'sesiones_admin',
                                         'bitacora', 'bitacora_admin', 'pagos_suscripcion')
              GROUP BY c.table_name ORDER BY c.table_name"
        );
        let cambios = self.prueba.filas(&columnas).await;
        assert!(cambios.len() >= 5, "{cambios:?}");
        self.prueba.sql_en_intentos(&cambios.join("; ")).await;
        self.pasado += tiempo;
    }

    /// El servidor visto desde ese celular, que tiene sus propios datos.
    fn desde(&self, aparato: u32) -> Router {
        desde(&self.app, &format!("198.51.100.{aparato}"))
    }

    fn quien(&self, sesion: usize) -> (u32, String) {
        let sesion = &self.cuaderno.sesiones[sesion];
        (sesion.aparato, sesion.token.clone())
    }

    /// Un pedido con esa sesión, desde su celular.
    async fn pide(
        &self,
        sesion: usize,
        metodo: &str,
        ruta: &str,
        cuerpo: Option<Value>,
    ) -> Respuesta {
        let (aparato, token) = self.quien(sesion);
        pedir(&self.desde(aparato), metodo, ruta, Some(&token), cuerpo).await
    }

    // Los siete pedidos de la spec 023. Nadie más los arma.

    async fn pide_agregar(
        &self,
        sesion: usize,
        (n, nombre, celular): (u32, &str, &str),
        pin: &str,
    ) -> Respuesta {
        let cuerpo = json!({ "nombre": nombre, "celular": celular, "pin": pin });
        self.pide(sesion, "PUT", &ruta_vendedor(n), Some(cuerpo))
            .await
    }

    async fn pide_un_codigo(&self, sesion: usize, n: u32) -> Respuesta {
        let ruta = format!("{}/codigos-de-pin", ruta_vendedor(n));
        self.pide(sesion, "POST", &ruta, Some(json!({ "pin": PIN })))
            .await
    }

    async fn pide_quitar(&self, sesion: usize, n: u32) -> Respuesta {
        self.pide(sesion, "DELETE", &ruta_vendedor(n), None).await
    }

    async fn pide_la_lista(&self, sesion: usize) -> Respuesta {
        self.pide(sesion, "GET", "/v1/dueno/vendedores", None).await
    }

    async fn pide_salir_de_todo(&self, sesion: usize) -> Respuesta {
        self.pide(sesion, "DELETE", "/v1/sesiones/actual?todas=si", None)
            .await
    }

    async fn pide_activar(&self, bodega: u32, pago: u32, plan: &str) -> Respuesta {
        activar_un_mes(&self.app, &self.admin, (bodega, pago), plan).await
    }

    async fn pide_deshacer(&self, bodega: u32, pago: u32) -> Respuesta {
        deshacer(&self.app, &self.admin, (bodega, pago)).await
    }

    /// La bodega `n`, que ya existía: en Negocio y en prueba, con su dueño y 50 leches a S/ 4.50, de las que
    /// 3 costaron S/ 10.00.
    async fn ya_estaba(&mut self, n: u32) {
        let prueba = &self.prueba;
        prueba.con_dueno(n).await;
        let bodega = bodega_id(n);
        prueba
            .sql(&format!(
                "UPDATE bodegas SET creada_en = now() - interval '3 days',
                        prueba_hasta = (((now() AT TIME ZONE 'America/Lima')::date + 13)::timestamp
                                        AT TIME ZONE 'America/Lima')
                  WHERE id = '{bodega}'"
            ))
            .await;
        prueba
            .producto(&bodega, &id(n), "96385074", "Leche", "unidad", 450)
            .await;
        prueba
            .mover(&bodega, &id(n), "correccion", "conteo", 50)
            .await;
        prueba.costo(&bodega, &id(n), 1_000, 3).await;
        prueba
            .sql(&format!(
                "UPDATE movimientos_stock SET en = now() - interval '2 days'
                  WHERE bodega_id = '{bodega}'"
            ))
            .await;
        self.cuaderno.planes.insert(n, "negocio");
        self.dueno(n, &celular_de(n), PIN);
    }

    fn dueno(&mut self, bodega: u32, celular: &str, pin: &str) {
        self.cuaderno.personas.push(Persona {
            bodega,
            vendedor: None,
            celular: celular.to_owned(),
            pin: Some(pin.to_owned()),
            activa: true,
            por_plan: false,
        });
    }

    /// Registra su bodega. Da su sesión, o nada si ese número ya tiene cuenta.
    async fn registra(
        &mut self,
        n: u32,
        (aparato, celular, pin): (u32, &str, &str),
    ) -> Option<usize> {
        let cuerpo = registro("Bodega inventada", celular, pin);
        let cuerpo = con(cuerpo, "dispositivo", comun::aparato(aparato));
        let r = registrar(&self.desde(aparato), &bodega_id(n), cuerpo).await;
        let ahora = self.ahora();
        if !self.cuaderno.queda_libre(celular, ahora) {
            assert_eq!(r.par(), CELULAR_REGISTRADO, "la bodega {n}");
            return None;
        }
        assert_eq!(r.json(201)["rol"], "dueno");
        self.cuaderno.planes.insert(n, "negocio");
        self.dueno(n, celular, pin);
        let quien = self.cuaderno.personas.len() - 1;
        self.cuaderno.abre(quien, aparato, ahora);
        Some(self.queda_abierta(&r))
    }

    /// La que se acaba de abrir en el cuaderno, que trae el rol de su persona. Da su número.
    fn queda_abierta(&mut self, r: &Respuesta) -> usize {
        let ultima = self.cuaderno.sesiones.len() - 1;
        let persona = &self.cuaderno.personas[self.cuaderno.sesiones[ultima].persona];
        let rol = if persona.dueno() { "dueno" } else { "vendedor" };
        let cuerpo = r.json(201);
        assert_eq!(cuerpo["rol"], rol, "la sesión {ultima}");
        assert_eq!(cuerpo["bodega"]["id"], bodega_id(persona.bodega));
        self.cuaderno.sesiones[ultima].token = r.token(201);
        ultima
    }

    /// Entra con ese PIN, si el cuaderno dice que entra. Da su sesión. Manda también el último token de ese
    /// número en ese celular, como la app.
    async fn entra(&mut self, quien: (u32, &str, &str)) -> Option<usize> {
        let (aparato, celular, pin) = quien;
        let c = &self.cuaderno;
        let suya = |s: &&Sesion| s.aparato == aparato && c.personas[s.persona].celular == celular;
        let mut extra = json!({});
        if let Some(antes) = c.sesiones.iter().rev().find(suya) {
            extra["pase"] = json!(antes.token);
        }
        let r = entrar_con(&self.desde(aparato), (celular, pin), aparato, extra).await;
        let ahora = self.ahora();
        match self.cuaderno.entra(quien, ahora) {
            Ok(()) => Some(self.queda_abierta(&r)),
            Err(fallo) => {
                es(&r, fallo, &format!("{celular}, desde {aparato}"));
                None
            }
        }
    }

    /// Toca «Salir»: en ese celular no queda nadie.
    async fn sale(&mut self, sesion: usize) {
        let r = self.pide_salir_de_todo(sesion).await;
        assert_eq!(r.estado, 204, "{}", r.texto);
        let ahora = self.ahora();
        let bodega = self.cuaderno.bodega_de(sesion);
        let aparato = self.cuaderno.sesiones[sesion].aparato;
        self.cuaderno.cierra("salir", ahora, |c, s| {
            c.bodega_de(s) == bodega && c.sesiones[s].aparato == aparato
        });
    }

    /// Otra persona entró sin que esta saliera: la app cierra solo esta.
    async fn se_descarta(&mut self, sesion: usize) {
        let (aparato, token) = self.quien(sesion);
        let r = salir(&self.desde(aparato), &token).await;
        assert_eq!(r.estado, 204, "{}", r.texto);
        let ahora = self.ahora();
        self.cuaderno.cierra("salir", ahora, |_, s| s == sesion);
    }

    /// Lo que responde al dar un código: ese vendedor, como está ahora, y las 12 cifras.
    fn trae_un_codigo(&mut self, r: &Respuesta, persona: usize, ya: i64) -> String {
        let cuerpo = r.json(201);
        let cifras = las_cifras(r);
        assert_eq!(cifras.len(), 12);
        assert!(cifras.bytes().all(|b| b.is_ascii_digit()));
        let vence = cuerpo["vence"].as_i64().unwrap();
        assert!((-2..=DEMORA).contains(&(vence - ya - DIA)), "{vence}, {ya}");
        let creado = vence - DIA + self.pasado;
        self.cuaderno.codigo_nuevo(persona, &cifras, creado);
        assert_eq!(cuerpo["vendedor"]["codigo_vence"], cuerpo["vence"]);
        self.es_como_dice(&cuerpo["vendedor"], persona);
        cifras
    }

    /// Que un vendedor vaya en una respuesta como lo tiene el cuaderno.
    fn es_como_dice(&self, dicho: &Value, persona: usize) {
        let p = &self.cuaderno.personas[persona];
        let (n, nombre) = p.vendedor.unwrap();
        assert_eq!(dicho["id"], vendedor_id(n));
        assert_eq!(dicho["nombre"], nombre);
        assert_eq!(dicho["celular"], p.celular);
        let lista = self.cuaderno.lista(p.bodega, self.ahora());
        let estado = dicho["estado"].as_str().unwrap();
        let codigo = if dicho["codigo_vence"].is_null() {
            ""
        } else {
            "+"
        };
        let fila = format!("{nombre}|{}|{estado}{codigo}", p.celular);
        assert!(lista.contains(&fila), "{fila}: {lista:?}");
        let entro = self.cuaderno.sesiones.iter().any(|s| s.persona == persona);
        assert_eq!(!dicho["usado"].is_null(), entro, "{dicho}");
    }

    /// El dueño agrega a alguien: número, nombre y celular. Da su código, si se pudo.
    async fn agrega(
        &mut self,
        sesion: usize,
        quien: (u32, &'static str, &'static str),
    ) -> Option<String> {
        let ya = reloj();
        let r = self.pide_agregar(sesion, quien, PIN).await;
        let (ahora, bodega) = (self.ahora(), self.cuaderno.bodega_de(sesion));
        match self.cuaderno.agrega(bodega, quien, ahora) {
            Ok(persona) => Some(self.trae_un_codigo(&r, persona, ya)),
            Err(fallo) => {
                es(&r, fallo, quien.1);
                None
            }
        }
    }

    /// El dueño le da un código a uno de su lista. Da sus cifras, si se pudo.
    async fn da_un_codigo(&mut self, sesion: usize, n: u32) -> Option<String> {
        let ya = reloj();
        let r = self.pide_un_codigo(sesion, n).await;
        let (ahora, bodega) = (self.ahora(), self.cuaderno.bodega_de(sesion));
        match self.cuaderno.da_un_codigo(bodega, n, ahora) {
            Ok(persona) => Some(self.trae_un_codigo(&r, persona, ya)),
            Err(fallo) => {
                es(&r, fallo, &format!("el vendedor {n}"));
                None
            }
        }
    }

    /// El dueño le quita el acceso.
    async fn quita(&mut self, sesion: usize, n: u32) {
        let r = self.pide_quitar(sesion, n).await;
        let (ahora, bodega) = (self.ahora(), self.cuaderno.bodega_de(sesion));
        let persona = self.cuaderno.quita(bodega, n, ahora);
        self.es_como_dice(&r.json(200), persona);
    }

    /// Escribe un código y su PIN nuevo: celular, número, código y PIN. Da su sesión, si sirvió.
    async fn usa(&mut self, quien: (u32, &str, &str, &str)) -> Option<usize> {
        let (aparato, celular, codigo, nuevo) = quien;
        let cuerpo = con_codigo(celular, codigo, nuevo, aparato);
        let r = usar(&self.desde(aparato), cuerpo).await;
        let ahora = self.ahora();
        match self.cuaderno.usa_un_codigo(quien, ahora) {
            Ok(creado) => {
                let dicho = r.json(201)["restablecido"].as_i64().unwrap() + self.pasado;
                assert!((dicho - creado).abs() <= 1, "{dicho} y no {creado}");
                Some(self.queda_abierta(&r))
            }
            Err(fallo) => {
                es(&r, fallo, &format!("{celular}, desde {aparato}"));
                None
            }
        }
    }

    /// El administrador libera el número de esa bodega.
    async fn libera(&mut self, bodega: u32) {
        let r = liberar(&self.app, &self.admin, bodega).await;
        assert_eq!(r.json(200)["bodega"]["celular"], Value::Null);
        let ahora = self.ahora();
        self.cuaderno.libera(bodega, ahora);
    }

    /// Paga un mes en ese plan.
    async fn paga(&mut self, (bodega, pago): (u32, u32), plan: &'static str) {
        let r = self.pide_activar(bodega, pago, plan).await;
        assert_eq!(r.json(200)["bodega"]["plan"], plan);
        let ahora = self.ahora();
        self.cuaderno.queda_en(bodega, plan, ahora);
    }

    /// Se deshace ese pago, y la bodega vuelve a ese plan.
    async fn deshace(&mut self, (bodega, pago): (u32, u32), plan: &'static str) {
        let r = self.pide_deshacer(bodega, pago).await;
        assert_eq!(r.json(200)["bodega"]["plan"], plan);
        let ahora = self.ahora();
        self.cuaderno.queda_en(bodega, plan, ahora);
    }

    /// Una venta hecha ahora en un celular sin señal: «Otro monto».
    fn guarda(&self, v: u32, monto: i64) -> Venta {
        Venta {
            v,
            hecha: self.ahora(),
            leches: 0,
            total: monto,
            fiada: false,
        }
    }

    /// Lo mismo, de esas leches.
    fn guarda_leches(&self, v: u32, leches: i64) -> Venta {
        Venta {
            leches,
            ..self.guarda(v, leches * 450)
        }
    }

    /// Fiada a Carmen: esas leches y otro monto.
    fn fia(&self, v: u32, leches: i64, otro: i64) -> Venta {
        Venta {
            leches,
            fiada: true,
            ..self.guarda(v, leches * 450 + otro)
        }
    }

    /// Envía una venta con esa sesión, abierta o no. Dice cómo llegó, que es como dice el cuaderno.
    async fn envia(&mut self, sesion: usize, venta: &Venta) -> Llega {
        let bodega = self.cuaderno.bodega_de(sesion);
        let ya_estaba = self.cuaderno.ventas.contains_key(&venta.v);
        let mut lineas = Vec::new();
        if venta.leches > 0 {
            lineas.push(linea(bodega, venta.leches, 450));
        }
        if venta.total > venta.leches * 450 {
            lineas.push(otro_monto(venta.total - venta.leches * 450));
        }
        let cuerpo = json!({
            "lineas": lineas, "pago": if venta.fiada { fiado(1) } else { yape() },
            "total": venta.total, "hora": venta.hecha - self.pasado, "reloj": reloj(),
        });
        let r = self
            .pide(sesion, "PUT", &ruta_venta(venta.v), Some(cuerpo))
            .await;
        let llega = self.cuaderno.recibe(sesion, venta);
        let caso = format!("la venta {}, con la sesión {sesion}", venta.v);
        match (llega, self.cuaderno.dice(sesion)) {
            (Llega::NoEntrega, dice) => es(&r, dice.unwrap_err(), &caso),
            (Llega::Tarde, _) => es(&r, FUERA_DE_PLAZO, &caso),
            (_, abierta) => {
                let estado = if ya_estaba { 200 } else { 201 };
                assert_eq!(r.estado, estado, "{caso}: {}", r.texto);
                if abierta.is_err() {
                    entregada(&r, estado, venta.v, venta.total);
                }
            }
        }
        llega
    }

    /// Anula esa venta con esa sesión.
    async fn anula(&mut self, sesion: usize, v: u32) {
        let (aparato, token) = self.quien(sesion);
        let r = anular(&self.desde(aparato), &token, v).await;
        assert!([200, 201].contains(&r.estado), "{}", r.texto);
        self.cuaderno.ventas.get_mut(&v).unwrap().anulada = true;
    }

    /// Carmen paga eso, y lo anota esa sesión. Da lo que queda debiendo.
    async fn cobra(&mut self, sesion: usize, pago: u32, monto: i64) -> i64 {
        let (aparato, token) = self.quien(sesion);
        let r = pagar(&self.desde(aparato), &token, 1, pago, monto, "yape_plin").await;
        r.json(201);
        self.cuaderno.pagado += monto;
        self.debe_carmen(sesion).await
    }

    async fn debe_carmen(&self, sesion: usize) -> i64 {
        let (aparato, token) = self.quien(sesion);
        let lista = listar_clientes(&self.desde(aparato), &token, 0).await;
        let deuda = lista.json(200)["clientes"][0]["deuda"].as_i64().unwrap();
        assert_eq!(deuda, self.cuaderno.deuda());
        deuda
    }

    /// La base está como el cuaderno: lo que recibe cada sesión que hubo; los vendedores y los celulares que
    /// ve el dueño con esa sesión; y las ventas de todas las bodegas, con quién, cuándo y por qué van marcadas.
    async fn cuadra(&self, dueno: usize) {
        for n in 0..self.cuaderno.sesiones.len() {
            let r = self.pide(n, "GET", "/v1/productos", None).await;
            match self.cuaderno.dice(n) {
                Ok(()) => assert_eq!(r.estado, 200, "la sesión {n}: {}", r.texto),
                Err(fallo) => es(&r, fallo, &format!("la sesión {n}")),
            }
        }
        self.cuadran_los_vendedores(dueno).await;
        self.cuadran_las_ventas().await;
    }

    async fn cuadran_los_vendedores(&self, dueno: usize) {
        let bodega = self.cuaderno.bodega_de(dueno);
        let lista = self.pide_la_lista(dueno).await.json(200);
        let basico = self.cuaderno.planes[&bodega] == "basico";
        assert_eq!(lista["tope"], if basico { 0 } else { 10 });
        let mut dichos: Vec<(bool, String)> = Vec::new();
        for v in lista["vendedores"].as_array().unwrap() {
            let texto = |campo: &str| v[campo].as_str().unwrap().to_owned();
            let estado = texto("estado");
            let codigo = if v["codigo_vence"].is_null() { "" } else { "+" };
            let fila = format!("{}|{}|{estado}{codigo}", texto("nombre"), texto("celular"));
            dichos.push((estado.starts_with("sin_acceso"), fila));
        }
        assert!(dichos.is_sorted_by_key(|(sin, _)| *sin), "{dichos:?}");
        // Los que no tienen acceso van por cuándo se crearon: aquí no se compara su orden.
        let con_acceso = dichos.iter().filter(|(sin, _)| !sin).count();
        dichos[con_acceso..].sort();
        let dichos: Vec<String> = dichos.into_iter().map(|(_, fila)| fila).collect();
        assert_eq!(dichos, self.cuaderno.lista(bodega, self.ahora()));

        let (aparato, token) = self.quien(dueno);
        let r = ver_celulares(&self.desde(aparato), &token).await.json(200);
        let abiertos = r["celulares"].as_array().unwrap();
        let mut de_quienes: Vec<_> = abiertos.iter().map(|c| c["persona"].as_str()).collect();
        de_quienes.sort_unstable();
        assert_eq!(de_quienes, self.cuaderno.de_quienes(bodega));
    }

    async fn cuadran_las_ventas(&self) {
        let guardadas = sqlx::query(
            "SELECT right(v.id::text, 12)::int, right(v.bodega_id::text, 12)::int, u.celular, v.total,
                    round(extract(epoch FROM v.hora) * 1000)::bigint,
                    round(extract(epoch FROM v.cierre) * 1000)::bigint, v.marcas, e.celular
               FROM ventas v JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
               LEFT JOIN usuarios e ON e.bodega_id = v.bodega_id AND e.id = v.entrego_id
              ORDER BY v.id",
        )
        .fetch_all(&self.prueba.admin)
        .await
        .unwrap();
        assert_eq!(guardadas.len(), self.cuaderno.ventas.len());
        for (fila, (v, espera)) in guardadas.iter().zip(&self.cuaderno.ventas) {
            assert_eq!(fila.get::<i32, _>(0).unsigned_abs(), *v);
            let de = (
                fila.get::<i32, _>(1).unsigned_abs(),
                fila.get::<String, _>(2),
                fila.get::<Option<String>, _>(7),
                fila.get::<i64, _>(3),
            );
            let (persona, entrego) = (espera.persona.clone(), espera.entrego.clone());
            let esperada = (espera.bodega, persona, entrego, espera.total);
            assert_eq!(de, esperada, "la venta {v}");
            // La hora de una hecha tras un cierre la pone el servidor, y cuenta lo que tardó el pedido.
            let corrida = fila.get::<i64, _>(4) + self.pasado - espera.hora;
            let puede = if espera.cierre.is_some() { DEMORA } else { 0 };
            assert!((0..=puede).contains(&corrida), "la venta {v}: {corrida} ms");
            let cierre = fila.get::<Option<i64>, _>(5).map(|en| en + self.pasado);
            let igual = match (cierre, espera.cierre) {
                (Some(dice), Some(cuando)) => (dice - cuando).abs() <= DEMORA,
                (dice, cuando) => dice == cuando,
            };
            assert!(igual, "la venta {v}: cierre {cierre:?} y no {espera:?}");
            let marcas: &[&str] = if espera.cierre.is_some() {
                &["tras_un_cierre"]
            } else {
                &[]
            };
            assert_eq!(fila.get::<Vec<String>, _>(6), marcas, "la venta {v}");
        }
    }

    /// Las ventas de cada bodega como las dice el cuaderno, que ya se comparó: `bodega: venta venta*`, con
    /// un asterisco en las marcadas y una cruz en las anuladas, y cuánto suman las que valen.
    fn ventas(&self) -> Vec<String> {
        let mut de_cada = BTreeMap::<u32, (String, i64)>::new();
        for (v, venta) in &self.cuaderno.ventas {
            let marca = if venta.cierre.is_some() { "*" } else { "" };
            let cruz = if venta.anulada { "x" } else { "" };
            let (lista, suma) = de_cada.entry(venta.bodega).or_default();
            *lista += &format!(" {v}{marca}{cruz}");
            *suma += if venta.anulada { 0 } else { venta.total };
        }
        let dicha = |(n, (lista, suma)): (&u32, &(String, i64))| format!("{n}:{lista} = {suma}");
        de_cada.iter().map(dicha).collect()
    }

    /// Qué ventas son de cada persona de esa bodega: `número: venta venta`. Con una flecha, quién la envió
    /// si fue otra.
    fn de_cada_uno(&self, bodega: u32) -> Vec<String> {
        let mut de_cada = BTreeMap::<&str, String>::new();
        let suyas = self.cuaderno.ventas.iter();
        for (v, venta) in suyas.filter(|(_, venta)| venta.bodega == bodega) {
            let lista = de_cada.entry(&venta.persona).or_default();
            *lista += &format!(" {v}");
            if let Some(entrego) = &venta.entrego {
                *lista += &format!("→{entrego}");
            }
        }
        let dicha = |(quien, lista): (&&str, &String)| format!("{quien}:{lista}");
        de_cada.iter().map(dicha).collect()
    }

    /// El resumen del dueño, sus tres periodos, contra el cuaderno; y el de un vendedor, que es el mismo sin
    /// lo que se ganó. Da vendido, ganancia y sin costo de los 7 días.
    async fn resumen(&self, dueno: usize, vendedor: usize) -> (i64, i64, i64) {
        // Si cambió el día entre los dos pedidos, se piden otra vez.
        let (suyo, visto) = loop {
            let suyo = self.pide(dueno, "GET", "/v1/dueno/resumen", None).await;
            let visto = self.pide(vendedor, "GET", "/v1/resumen", None).await;
            let (suyo, visto) = (suyo.json(200), visto.json(200));
            if suyo["resumen"]["hoy"] == visto["hoy"] {
                break (suyo, visto);
            }
        };
        assert_eq!(suyo["resumen"], visto);
        let r = self.pide(vendedor, "GET", "/v1/dueno/resumen", None).await;
        assert_eq!(r.par(), SOLO_DUENO);

        let bodega = self.cuaderno.bodega_de(dueno);
        let dias = self
            .prueba
            .filas(&format!(
                "SELECT right(id::text, 12)::int::text || '|' || dia FROM ventas
                  WHERE bodega_id = '{}'",
                bodega_id(bodega)
            ))
            .await;
        for periodo in ["de_hoy", "de_7_dias", "del_mes"] {
            let desde = visto[periodo]["desde"].as_str().unwrap();
            let [mut cuantas, mut vendido, mut fiadas] = [0; 3];
            let [mut ganancia, mut con_costo, mut sin_costo] = [0; 3];
            for fila in &dias {
                let (v, dia) = fila.split_once('|').unwrap();
                let venta = &self.cuaderno.ventas[&v.parse().unwrap()];
                if venta.anulada || dia < desde {
                    continue;
                }
                cuantas += 1;
                vendido += venta.total;
                fiadas += if venta.fiada { venta.total } else { 0 };
                ganancia += ganan(venta.leches);
                con_costo += i64::from(venta.leches > 0);
                sin_costo += venta.total - venta.leches * 450;
            }
            let ganancia = (cuantas == 0 || con_costo > 0).then_some(ganancia);
            assert_eq!(
                suyo[periodo],
                json!({ "ganancia": ganancia, "sin_costo": sin_costo, "gastos": 0 }),
                "{periodo}"
            );
            let dicho = ["ventas", "vendido", "fiado"].map(|c| visto[periodo][c].as_i64().unwrap());
            assert_eq!(dicho, [cuantas, vendido, fiadas], "{periodo}");
        }
        (
            visto["de_7_dias"]["vendido"].as_i64().unwrap(),
            suyo["de_7_dias"]["ganancia"].as_i64().unwrap(),
            suyo["de_7_dias"]["sin_costo"].as_i64().unwrap(),
        )
    }

    /// Prueba cada número con cada PIN desde un celular que nunca se vio, sin topes de por medio. Da los que
    /// entran, `número con PIN a la bodega`, que son los del cuaderno. Va al final: abre y cierra sesiones.
    async fn quien_entra(&mut self, numeros: &[&str], pines: &[&str]) -> Vec<String> {
        let mut entran = Vec::new();
        for celular in numeros {
            for pin in pines {
                self.prueba.olvidar_intentos().await;
                let Some(sesion) = self.entra((99, celular, pin)).await else {
                    continue;
                };
                let bodega = self.cuaderno.bodega_de(sesion);
                entran.push(format!("{celular} con {pin} a la {bodega}"));
                self.sale(sesion).await;
            }
        }
        entran
    }

    /// Las leches que quedan, según la base, que son las del cuaderno.
    async fn quedan_leches(&self, bodega: u32) -> i64 {
        let cuantas = format!(
            "SELECT stock::text FROM productos WHERE bodega_id = '{}'",
            bodega_id(bodega)
        );
        let quedan = self.prueba.filas(&cuantas).await[0].parse().unwrap();
        assert_eq!(quedan, self.cuaderno.leches_que_quedan(bodega));
        quedan
    }
}

// --- Una semana en el mostrador ---

/// Una semana. María, Luis, Rosa y Pedro reciben su código, uno se pierde y otro vence. En el celular del
/// mostrador venden tres personas sin señal, y cada una envía lo de la anterior. María fía a Carmen y le
/// cobra. A Luis lo despiden con ventas por enviar en dos celulares, y vuelve; a Rosa también, y no vuelve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_semana_en_el_mostrador(_: PgPoolOptions, conexion: PgConnectOptions) {
    const SUYO: u32 = 1;
    const MOSTRADOR: u32 = 2;
    const DE_MARIA: u32 = 3;
    const DE_LUIS: u32 = 4;
    const DE_ROSA: u32 = 5;
    const DE_PEDRO: u32 = 6;
    let mut m = Mundo::nuevo(conexion).await;
    m.ya_estaba(1).await;
    let dueno = m.entra((SUYO, DUENO, PIN)).await.unwrap();

    // El lunes. Con el PIN errado no se guarda nada; el primer código de María se pierde en el camino.
    let maria = (2, "María", MARIA);
    let r = m
        .pide_agregar(dueno, (2, "María", "900 000 002"), PIN_ERRADO)
        .await;
    assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
    m.cuadra(dueno).await;
    let perdido = m.agrega(dueno, maria).await.unwrap();
    assert_eq!(m.entra((DE_MARIA, MARIA, PIN_NUEVO)).await, None);
    let codigo = m.agrega(dueno, maria).await.unwrap();
    let otra = (2, "María Elena", MARIA);
    assert_eq!(m.agrega(dueno, otra).await, None);
    assert_eq!(m.usa((DE_MARIA, MARIA, &perdido, PIN_NUEVO)).await, None);
    let maria = m.usa((DE_MARIA, MARIA, &codigo, PIN_NUEVO)).await.unwrap();
    let codigo = m.agrega(dueno, (3, "Luis", LUIS)).await.unwrap();
    let luis = m.usa((DE_LUIS, LUIS, &codigo, OTRO_PIN)).await.unwrap();
    let de_rosa = m.agrega(dueno, (4, "Rosa", ROSA)).await.unwrap();
    m.cuadra(dueno).await;

    // El martes. El dueño atiende sin señal en el mostrador, y sale; después María, que no sale; después Luis.
    m.pasa(DIA + HORA).await;
    m.cuadra(dueno).await;
    let una = m.guarda_leches(1, 2);
    assert_eq!(m.envia(maria, &una).await, Llega::SinMarca);
    let dueno_ahi = m.entra((MOSTRADOR, DUENO, PIN)).await.unwrap();
    m.pasa(HORA).await;
    let del_dueno = m.guarda_leches(2, 1);
    m.pasa(HORA).await;
    m.sale(dueno_ahi).await;
    m.pasa(10 * MINUTO).await;
    let maria_ahi = m.entra((MOSTRADOR, MARIA, PIN_NUEVO)).await.unwrap();
    assert_eq!(m.envia(maria_ahi, &del_dueno).await, Llega::SinMarca);
    m.pasa(HORA).await;
    let de_maria = m.guarda_leches(3, 3);
    m.pasa(HORA).await;
    let luis_ahi = m.entra((MOSTRADOR, LUIS, OTRO_PIN)).await.unwrap();
    m.cuadra(dueno).await;
    m.se_descarta(maria_ahi).await;
    assert_eq!(m.envia(luis_ahi, &de_maria).await, Llega::SinMarca);
    let una = m.guarda(4, 500);
    assert_eq!(m.envia(luis_ahi, &una).await, Llega::SinMarca);
    m.cuadra(dueno).await;
    // CO-06, entero con María: debe S/ 22.50, luego S/ 12.50, luego S/ 29.50.
    {
        let (aparato, token) = m.quien(maria);
        let carmen = datos_de_cliente("Carmen", None);
        crear_cliente(&m.desde(aparato), &token, 1, carmen)
            .await
            .json(201);
    }
    let una = m.fia(5, 5, 0);
    assert_eq!(m.envia(maria, &una).await, Llega::SinMarca);
    assert_eq!(m.debe_carmen(maria).await, 2_250);
    assert_eq!(m.cobra(maria, 1, 1_000).await, 1_250);
    let una = m.fia(6, 2, 800);
    assert_eq!(m.envia(maria, &una).await, Llega::SinMarca);
    assert_eq!(m.debe_carmen(maria).await, 2_950);

    // El miércoles. A Luis se le va la señal, y el dueño lo despide. En los dos celulares sigue vendiendo.
    m.pasa(DIA).await;
    let de_luis_1 = m.guarda_leches(7, 2);
    let de_luis_2 = m.guarda_leches(8, 4);
    let de_luis_3 = m.fia(9, 1, 0);
    m.pasa(HORA).await;
    m.quita(dueno, 3).await;
    m.quita(dueno, 3).await;
    m.cuadra(dueno).await;
    assert_eq!(m.entra((DE_LUIS, LUIS, OTRO_PIN)).await, None);
    m.pasa(2 * HORA).await;
    let de_luis_4 = m.guarda(10, 640);
    let de_luis_ahi = m.guarda_leches(11, 1);
    m.pasa(HORA).await;
    let maria_ahi = m.entra((MOSTRADOR, MARIA, PIN_NUEVO)).await.unwrap();
    assert_eq!(m.envia(maria_ahi, &de_luis_ahi).await, Llega::Marcada);
    assert_eq!(m.envia(luis, &de_luis_1).await, Llega::Marcada);
    assert_eq!(m.envia(luis, &de_luis_4).await, Llega::Marcada);
    // El código de Rosa, del lunes, ya no sirve. Con el que sigue, sí. Rosa anula una que hizo María.
    let usado = (DE_ROSA, ROSA, &*de_rosa, PIN_DE_ROSA);
    assert_eq!(m.usa(usado).await, None);
    let codigo = m.da_un_codigo(dueno, 4).await.unwrap();
    let rosa = m.usa((DE_ROSA, ROSA, &codigo, PIN_DE_ROSA)).await.unwrap();
    let una = m.guarda_leches(12, 1);
    assert_eq!(m.envia(rosa, &una).await, Llega::SinMarca);
    m.anula(rosa, 1).await;
    m.cuadra(dueno).await;

    // El jueves. Luis vuelve, y entra con su PIN de antes. Lo que hizo antes de irse entra sin marca con su
    // ingreso nuevo, y marcado con el de antes.
    m.pasa(DIA).await;
    let codigo = m.da_un_codigo(dueno, 3).await.unwrap();
    m.cuadra(dueno).await;
    let luis_volvio = m.entra((DE_LUIS, LUIS, OTRO_PIN)).await.unwrap();
    assert_eq!(m.envia(luis_volvio, &de_luis_2).await, Llega::SinMarca);
    assert_eq!(m.envia(luis, &de_luis_3).await, Llega::Marcada);
    assert_eq!(m.debe_carmen(maria).await, 3_400);
    // Ya son cinco celulares: Pedro no entra, y su código sigue sirviendo.
    let de_pedro = m.agrega(dueno, (5, "Pedro", PEDRO)).await.unwrap();
    let suyo = (DE_PEDRO, PEDRO, &*de_pedro, PIN_DE_PEDRO);
    assert_eq!(m.usa(suyo).await, None);
    assert_eq!(m.entra((DE_PEDRO, MARIA, PIN_NUEVO)).await, None);
    m.cuadra(dueno).await;
    m.sale(maria_ahi).await;
    let pedro = m.usa(suyo).await.unwrap();
    let una = m.guarda(13, 300);
    assert_eq!(m.envia(pedro, &una).await, Llega::SinMarca);
    // Luis usa por fin su código: lo de antes ya no sale con lo que tenía ese celular, pero sí con lo nuevo.
    m.pasa(HORA).await;
    let de_luis_5 = m.guarda_leches(14, 1);
    m.pasa(HORA).await;
    let luis_nuevo = m.usa((DE_LUIS, LUIS, &codigo, PIN)).await.unwrap();
    for sesion in [luis, luis_volvio] {
        assert_eq!(m.envia(sesion, &de_luis_5).await, Llega::NoEntrega);
    }
    assert_eq!(m.envia(luis_nuevo, &de_luis_5).await, Llega::SinMarca);
    // Rosa se va, y no se entera: su celular queda sin señal hasta el domingo.
    let de_rosa_1 = m.guarda_leches(15, 2);
    m.pasa(HORA).await;
    m.quita(dueno, 4).await;
    m.cuadra(dueno).await;
    m.pasa(DIA).await;
    let de_rosa_2 = m.guarda(16, 720);
    m.pasa(2 * DIA + HORA).await;
    let de_rosa_3 = m.guarda(17, 9_900);
    m.pasa(HORA).await;
    assert_eq!(m.envia(rosa, &de_rosa_3).await, Llega::Tarde);
    assert_eq!(m.envia(rosa, &de_rosa_1).await, Llega::Marcada);
    assert_eq!(m.envia(rosa, &de_rosa_2).await, Llega::Marcada);
    assert_eq!(m.envia(rosa, &de_rosa_1).await, Llega::Marcada);
    let una = m.guarda_leches(18, 1);
    assert_eq!(m.envia(maria, &una).await, Llega::SinMarca);
    m.cuadra(dueno).await;

    assert_eq!(m.cuaderno.abiertos(1), [SUYO, DE_MARIA, DE_LUIS, DE_PEDRO]);
    // Sin la 1, que se anuló: 450 + 1 350 + 500 + 2 250 + 1 700 + 900 + 1 800 + 450 + 640 + 450 + 450 + 300
    // + 450 + 900 + 720 + 450.
    assert_eq!(
        m.ventas(),
        ["1: 1x 2 3 4 5 6 7* 8 9* 10* 11* 12 13 14 15* 16* 18 = 13760"]
    );
    assert_eq!(
        m.de_cada_uno(1),
        [
            "900000001: 2→900000002",
            "900000002: 1 3→900000003 5 6 18",
            "900000003: 4 7 8 9 10 11→900000002 14",
            "900000004: 12 15 16",
            "900000005: 13",
        ]
    );
    // De leche: 1 + 3 + 5 + 2 + 2 + 4 + 1 + 1 + 1 + 1 + 2 + 1 = 24. Ganan 1.17 las seis ventas de una, 2.33
    // las tres de dos, y 3.50, 4.67 y 5.83 las de tres, cuatro y cinco. Sin costo: 5.00, 8.00, 6.40, 3.00
    // y 7.20.
    assert_eq!(m.quedan_leches(1).await, 26);
    assert_eq!(m.resumen(dueno, maria).await, (13_760, 2_801, 2_960));
    assert_eq!(m.debe_carmen(luis_nuevo).await, 3_400);
    assert_eq!(
        m.cuaderno.lista(1, m.ahora()),
        [
            "Luis|900000003|con_acceso",
            "María|900000002|con_acceso",
            "Pedro|900000005|con_acceso",
            "Rosa|900000004|sin_acceso",
        ]
    );
    let quitados = m.prueba.anotaron("vendedor_quitado").await;
    assert_eq!(quitados, ["900000001|1", "900000001|1"]);
    let pines = [PIN, PIN_NUEVO, OTRO_PIN, PIN_DE_ROSA, PIN_DE_PEDRO];
    assert_eq!(
        m.quien_entra(&[DUENO, MARIA, LUIS, ROSA, PEDRO], &pines)
            .await,
        [
            "900000001 con 480216 a la 1",
            "900000002 con 702945 a la 1",
            "900000003 con 480216 a la 1",
            "900000005 con 739154 a la 1",
        ]
    );
}

// --- De una bodega a otra ---

/// Casi una semana. María trabaja en una bodega, después en otra y al final abre la suya, siempre con su
/// celular: lo de cada una entra en la suya. Un número mal escrito no frena a su dueña más de un día, y al
/// liberar una bodega sus vendedores quedan libres para la otra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn de_una_bodega_a_otra(_: PgPoolOptions, conexion: PgConnectOptions) {
    const OTRO_DUENO: &str = "900000009";
    const DEL_UNO: u32 = 1;
    const DE_MARIA: u32 = 3;
    const DE_LUIS: u32 = 4;
    const DE_ROSA: u32 = 5;
    const DEL_NUEVE: u32 = 9;
    let mut m = Mundo::nuevo(conexion).await;
    m.ya_estaba(1).await;
    m.ya_estaba(9).await;
    let uno = m.entra((DEL_UNO, DUENO, PIN)).await.unwrap();
    let nueve = m.entra((DEL_NUEVE, OTRO_DUENO, PIN)).await.unwrap();
    let codigo = m.agrega(uno, (2, "María", MARIA)).await.unwrap();
    let en_uno = m.usa((DE_MARIA, MARIA, &codigo, PIN_NUEVO)).await.unwrap();

    // El primer día. Mientras trabaja en la 1, ni la 9 la puede agregar ni ella registrarse.
    m.pasa(DIA).await;
    let una = m.guarda_leches(11, 1);
    assert_eq!(m.envia(en_uno, &una).await, Llega::SinMarca);
    let en_la_nueve = (22, "María", MARIA);
    assert_eq!(m.agrega(nueve, en_la_nueve).await, None);
    let suya = (DE_MARIA, MARIA, PIN_DE_ROSA);
    assert_eq!(m.registra(5, suya).await, None);
    let en_uno_1 = m.guarda_leches(12, 2);
    m.pasa(HORA).await;
    m.quita(uno, 2).await;
    m.pasa(HORA).await;
    let en_uno_2 = m.guarda(13, 700);
    // La 9 ya puede. Desde el mismo celular, lo de la 1 sale a la 1 y lo de la 9, a la 9.
    let codigo = m.agrega(nueve, en_la_nueve).await.unwrap();
    let en_nueve = m
        .usa((DE_MARIA, MARIA, &codigo, PIN_DE_ROSA))
        .await
        .unwrap();
    let una = m.guarda_leches(91, 3);
    assert_eq!(m.envia(en_nueve, &una).await, Llega::SinMarca);
    assert_eq!(m.envia(en_uno, &en_uno_1).await, Llega::Marcada);
    assert_eq!(m.envia(en_uno, &en_uno_2).await, Llega::Marcada);
    assert_eq!(m.da_un_codigo(uno, 2).await, None);
    m.cuadra(uno).await;
    m.cuadra(nueve).await;

    // Los dos dueños escriben mal un número: el de Rosa y el de Juana, que todavía no usan la app. Mientras
    // sirve el código, nadie más puede usarlos; Luis, que creó su PIN, no pierde el suyo.
    let codigo = m.agrega(nueve, (23, "Luis", LUIS)).await.unwrap();
    let luis = m.usa((DE_LUIS, LUIS, &codigo, OTRO_PIN)).await.unwrap();
    m.agrega(uno, (4, "Pedro", ROSA)).await.unwrap();
    m.agrega(uno, (5, "Pedro", JUANA)).await.unwrap();
    let de_rosa = (DE_ROSA, ROSA, PIN_DE_ROSA);
    let juana = (24, "Juana", JUANA);
    assert_eq!(m.registra(8, de_rosa).await, None);
    assert_eq!(m.agrega(nueve, juana).await, None);
    m.cuadra(uno).await;
    m.pasa(DIA + 10 * MINUTO).await;
    m.cuadra(uno).await;
    let intruso = (DE_ROSA, LUIS, PIN_DE_PEDRO);
    assert_eq!(m.registra(7, intruso).await, None);
    assert_eq!(m.agrega(uno, (3, "Luis", LUIS)).await, None);
    let rosa = m.registra(8, de_rosa).await.unwrap();
    m.agrega(nueve, juana).await.unwrap();
    for n in [4, 5] {
        assert_eq!(m.da_un_codigo(uno, n).await, None);
    }
    let una = m.guarda(81, 260);
    assert_eq!(m.envia(rosa, &una).await, Llega::SinMarca);
    m.cuadra(uno).await;
    m.cuadra(nueve).await;

    // María deja la 9 y abre la suya, en el mismo celular. Ahora nadie puede volver a darle acceso.
    m.pasa(DIA).await;
    let en_nueve_1 = m.guarda_leches(92, 2);
    m.pasa(HORA).await;
    m.quita(nueve, 22).await;
    let maria = m.registra(5, (DE_MARIA, MARIA, OTRO_PIN)).await.unwrap();
    let una = m.guarda(51, 830);
    assert_eq!(m.envia(maria, &una).await, Llega::SinMarca);
    assert_eq!(m.envia(en_nueve, &en_nueve_1).await, Llega::Marcada);
    assert_eq!(m.da_un_codigo(uno, 2).await, None);
    assert_eq!(m.da_un_codigo(nueve, 22).await, None);
    m.cuadra(uno).await;
    m.cuadra(nueve).await;
    // Las de la 9, antes de que se cierre: 13.50 + 9.00 + 27.00 de leche, que ganan 3.50 + 2.33 + 7.00.
    let una = m.guarda_leches(93, 6);
    assert_eq!(m.envia(luis, &una).await, Llega::SinMarca);
    assert_eq!(m.resumen(nueve, luis).await, (4_950, 1_283, 0));
    assert_eq!(m.quedan_leches(9).await, 39);

    // El administrador libera la 9. Luis se entera por el mensaje, y la 1 lo toma.
    let de_luis_1 = m.guarda(94, 480);
    m.pasa(HORA).await;
    m.libera(9).await;
    m.pasa(HORA).await;
    let de_luis_2 = m.guarda(95, 350);
    m.cuadra(uno).await;
    assert_eq!(m.entra((DE_LUIS, LUIS, OTRO_PIN)).await, None);
    let codigo = m.agrega(uno, (3, "Luis", LUIS)).await.unwrap();
    let luis_en_uno = m.usa((DE_LUIS, LUIS, &codigo, PIN_DE_PEDRO)).await.unwrap();
    let una = m.guarda_leches(14, 4);
    assert_eq!(m.envia(luis_en_uno, &una).await, Llega::SinMarca);
    assert_eq!(m.envia(luis, &de_luis_1).await, Llega::Marcada);
    assert_eq!(m.envia(luis, &de_luis_2).await, Llega::Marcada);
    // Más de tres días después de irse de la 1, lo que María seguía anotando con su cuenta de ahí ya no entra.
    m.pasa(DIA + 2 * HORA).await;
    let tarde = m.guarda(15, 5_000);
    assert_eq!(m.envia(en_uno, &tarde).await, Llega::Tarde);
    m.cuadra(uno).await;

    assert_eq!(
        m.ventas(),
        [
            "1: 11 12* 13* 14 = 3850",
            "5: 51 = 830",
            "8: 81 = 260",
            "9: 91 92* 93 94* 95* = 5780",
        ]
    );
    assert_eq!(m.de_cada_uno(1), ["900000002: 11 12 13", "900000003: 14"]);
    assert_eq!(
        m.de_cada_uno(9),
        ["900000002: 91 92", "900000003: 93 94 95"]
    );
    // En la 1, de leche: 1 + 2 + 4 = 7, que ganan 1.17 + 2.33 + 4.67. Sin costo, los S/ 7.00.
    assert_eq!(m.quedan_leches(1).await, 43);
    assert_eq!(m.resumen(uno, luis_en_uno).await, (3_850, 817, 700));
    assert_eq!(
        m.cuaderno.lista(1, m.ahora()),
        [
            "Luis|900000003|con_acceso",
            "María|900000002|sin_acceso",
            "Pedro|900000004|sin_acceso",
            "Pedro|900000006|sin_acceso",
        ]
    );
    let numeros = [DUENO, MARIA, LUIS, ROSA, JUANA, OTRO_DUENO];
    let pines = [PIN, PIN_NUEVO, OTRO_PIN, PIN_DE_ROSA, PIN_DE_PEDRO];
    assert_eq!(
        m.quien_entra(&numeros, &pines).await,
        [
            "900000001 con 480216 a la 1",
            "900000002 con 702946 a la 5",
            "900000003 con 739154 a la 1",
            "900000004 con 283650 a la 8",
        ]
    );
}

// --- El plan sube y baja ---

/// Cinco días y tres pagos. La bodega baja a Básico pagando y baja otra vez al deshacer: las dos veces sus
/// vendedores quedan afuera y lo que ya habían vendido entra sin marca. A uno el dueño lo quita antes, a otro
/// lo quita estando en Básico, y a dos les devuelve el acceso cada vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_plan_sube_y_baja(_: PgPoolOptions, conexion: PgConnectOptions) {
    const SUYO: u32 = 1;
    const MOSTRADOR: u32 = 2;
    const DE_MARIA: u32 = 3;
    const DE_LUIS: u32 = 4;
    const DE_ROSA: u32 = 5;
    const DE_PEDRO: u32 = 6;
    let mut m = Mundo::nuevo(conexion).await;
    m.ya_estaba(1).await;
    let dueno = m.entra((SUYO, DUENO, PIN)).await.unwrap();
    let codigo = m.agrega(dueno, (2, "María", MARIA)).await.unwrap();
    let maria = m.usa((DE_MARIA, MARIA, &codigo, PIN_NUEVO)).await.unwrap();
    let codigo = m.agrega(dueno, (3, "Luis", LUIS)).await.unwrap();
    let luis = m.usa((DE_LUIS, LUIS, &codigo, OTRO_PIN)).await.unwrap();
    let codigo = m.agrega(dueno, (5, "Pedro", PEDRO)).await.unwrap();
    let pedro = m
        .usa((DE_PEDRO, PEDRO, &codigo, PIN_DE_PEDRO))
        .await
        .unwrap();

    // El primer día nadie tiene señal. María atiende también en el mostrador, y sale. A Pedro lo quitan, y
    // Rosa recibe un código que no alcanza a usar.
    m.pasa(DIA).await;
    let maria_ahi = m.entra((MOSTRADOR, MARIA, PIN_NUEVO)).await.unwrap();
    m.pasa(HORA).await;
    let en_el_mostrador = m.guarda_leches(1, 2);
    m.pasa(HORA).await;
    m.sale(maria_ahi).await;
    let de_maria_1 = m.guarda_leches(2, 1);
    let de_maria_2 = m.guarda(3, 250);
    let de_luis_1 = m.guarda_leches(4, 3);
    let de_pedro = m.guarda(5, 900);
    m.pasa(HORA).await;
    m.quita(dueno, 5).await;
    let de_rosa = m.agrega(dueno, (4, "Rosa", ROSA)).await.unwrap();
    m.cuadra(dueno).await;
    m.pasa(HORA).await;
    m.paga((1, 1), "basico").await;
    m.cuadra(dueno).await;
    assert_eq!(m.cuaderno.abiertos(1), [SUYO]);
    assert_eq!(
        m.cuaderno.lista(1, m.ahora()),
        [
            "Luis|900000003|sin_acceso_por_plan",
            "María|900000002|sin_acceso_por_plan",
            "Pedro|900000005|sin_acceso",
            "Rosa|900000004|sin_acceso_por_plan",
        ]
    );
    // En Básico no entra nadie, ni con su código ni con su PIN, y probar no saca al dueño.
    let suyo = (DE_ROSA, ROSA, &*de_rosa, PIN_DE_ROSA);
    assert_eq!(m.usa(suyo).await, None);
    assert_eq!(m.entra((DE_MARIA, MARIA, PIN_NUEVO)).await, None);
    assert_eq!(m.agrega(dueno, (6, "Juana", JUANA)).await, None);
    assert_eq!(m.da_un_codigo(dueno, 2).await, None);
    assert_eq!(m.da_un_codigo(dueno, 5).await, None);
    m.cuadra(dueno).await;

    // Siguen vendiendo sin saberlo. Lo de antes del cambio entra sin marca, también lo del mostrador; lo de
    // después y lo de Pedro, marcado.
    m.pasa(HORA).await;
    let de_maria_3 = m.guarda(6, 410);
    let de_luis_2 = m.guarda_leches(7, 1);
    assert_eq!(m.envia(maria_ahi, &en_el_mostrador).await, Llega::SinMarca);
    assert_eq!(m.envia(maria, &de_maria_1).await, Llega::SinMarca);
    assert_eq!(m.envia(maria, &de_maria_3).await, Llega::Marcada);
    assert_eq!(m.envia(pedro, &de_pedro).await, Llega::Marcada);
    // El dueño quita a Luis, y desde ahí todo lo suyo va marcado.
    m.quita(dueno, 3).await;
    assert_eq!(m.envia(luis, &de_luis_1).await, Llega::Marcada);
    assert_eq!(m.envia(luis, &de_luis_2).await, Llega::Marcada);
    m.cuadra(dueno).await;
    // En Básico, el dueño alterna entre sus dos celulares.
    let dueno = m.entra((MOSTRADOR, DUENO, PIN)).await.unwrap();
    let una = m.guarda_leches(8, 2);
    assert_eq!(m.envia(dueno, &una).await, Llega::SinMarca);
    m.cuadra(dueno).await;

    // Se deshace el pago. Nadie vuelve solo: el dueño le da un código a María, que entra con su PIN de antes,
    // y a Rosa, que todavía no tenía.
    m.pasa(DIA).await;
    m.deshace((1, 1), "negocio").await;
    m.cuadra(dueno).await;
    assert_eq!(m.entra((DE_MARIA, MARIA, PIN_NUEVO)).await, None);
    let de_maria = m.da_un_codigo(dueno, 2).await.unwrap();
    let maria = m.entra((DE_MARIA, MARIA, PIN_NUEVO)).await.unwrap();
    assert_eq!(m.envia(maria, &de_maria_2).await, Llega::SinMarca);
    assert_eq!(m.usa(suyo).await, None);
    let codigo = m.da_un_codigo(dueno, 4).await.unwrap();
    m.cuadra(dueno).await;
    let rosa = m.usa((DE_ROSA, ROSA, &codigo, PIN_DE_ROSA)).await.unwrap();
    let una = m.guarda_leches(9, 1);
    assert_eq!(m.envia(rosa, &una).await, Llega::SinMarca);
    assert_eq!(m.entra((DE_LUIS, LUIS, OTRO_PIN)).await, None);
    m.cuadra(dueno).await;

    // Baja y sube el mismo día: quedan afuera igual, y el código de María, que no había vencido, ya no sirve.
    m.pasa(20 * HORA).await;
    m.paga((1, 2), "basico").await;
    m.cuadra(dueno).await;
    m.paga((1, 3), "negocio").await;
    m.cuadra(dueno).await;
    assert_eq!(m.usa((DE_MARIA, MARIA, &de_maria, PIN)).await, None);
    assert_eq!(m.entra((DE_ROSA, ROSA, PIN_DE_ROSA)).await, None);
    m.da_un_codigo(dueno, 2).await.unwrap();
    let maria = m.entra((DE_MARIA, MARIA, PIN_NUEVO)).await.unwrap();
    // Ese pago también se deshace, y la bodega vuelve a Básico.
    let de_maria_4 = m.guarda_leches(10, 2);
    m.pasa(HORA).await;
    m.deshace((1, 3), "basico").await;
    m.cuadra(dueno).await;
    m.pasa(HORA).await;
    let de_maria_5 = m.guarda(11, 130);
    assert_eq!(m.envia(maria, &de_maria_4).await, Llega::SinMarca);
    assert_eq!(m.envia(maria, &de_maria_5).await, Llega::Marcada);
    // Y el otro: queda en Negocio, como al principio. María crea otro PIN y Rosa vuelve con el suyo.
    m.deshace((1, 2), "negocio").await;
    let codigo = m.da_un_codigo(dueno, 2).await.unwrap();
    let maria = m.usa((DE_MARIA, MARIA, &codigo, PIN)).await.unwrap();
    m.da_un_codigo(dueno, 4).await.unwrap();
    let rosa = m.entra((DE_ROSA, ROSA, PIN_DE_ROSA)).await.unwrap();
    let una = m.guarda_leches(12, 5);
    assert_eq!(m.envia(maria, &una).await, Llega::SinMarca);
    m.cuadra(dueno).await;

    assert_eq!(m.cuaderno.abiertos(1), [MOSTRADOR, DE_MARIA, DE_ROSA]);
    // 900 + 450 + 250 + 1 350 + 900 + 410 + 450 + 900 + 450 + 900 + 130 + 2 250.
    assert_eq!(m.ventas(), ["1: 1 2 3 4* 5* 6* 7* 8 9 10 11* 12 = 9340"]);
    assert_eq!(
        m.de_cada_uno(1),
        [
            "900000001: 8",
            "900000002: 1 2 3 6 10 11 12",
            "900000003: 4 7",
            "900000004: 9",
            "900000005: 5",
        ]
    );
    // De leche: 2 + 1 + 3 + 1 + 2 + 1 + 2 + 5 = 17. Ganan 1.17 las tres ventas de una, 2.33 las tres de dos,
    // y 3.50 y 5.83. Sin costo: 2.50, 9.00, 4.10 y 1.30.
    assert_eq!(m.quedan_leches(1).await, 33);
    assert_eq!(m.resumen(dueno, rosa).await, (9_340, 1_983, 1_690));
    assert_eq!(
        m.cuaderno.lista(1, m.ahora()),
        [
            "María|900000002|con_acceso",
            "Rosa|900000004|con_acceso+",
            "Luis|900000003|sin_acceso",
            "Pedro|900000005|sin_acceso",
        ]
    );
    let pines = [PIN, PIN_NUEVO, OTRO_PIN, PIN_DE_ROSA, PIN_DE_PEDRO];
    assert_eq!(
        m.quien_entra(&[DUENO, MARIA, LUIS, ROSA, PEDRO], &pines)
            .await,
        [
            "900000001 con 480216 a la 1",
            "900000002 con 480216 a la 1",
            "900000004 con 283650 a la 1",
        ]
    );
}
