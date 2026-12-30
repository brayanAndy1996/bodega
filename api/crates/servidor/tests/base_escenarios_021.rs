//! Escenarios de la spec 021: cada uno junta varias reglas, como en las semanas en que a una bodega le
//! roban un celular, un número pasa de mano en mano o a medio barrio se le olvida el PIN. El panel y tres
//! celulares o más, cada uno contra las mismas rutas. Al final, quién entra y qué ventas hay se comparan con
//! un cuaderno llevado aparte, y además van escritos a mano.
//!
//! Escritos desde `contrato/valores.md` de la 021, y los de la 003, 013, 014 y 020, con datos inventados. Los
//! días no se esperan: [`Mundo::pasa`] corre hacia atrás todo lo que guarda la base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::vendedores::{BODEGA_LIBERADA, SIN_VENDEDORES_POR_EL_PLAN};
use comun::*;
use serde_json::{Value, json};
use sqlx::Row;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const HORA: i64 = 60 * MINUTO;
/// Lo que una venta puede pasar de la hora de su cierre sin marcarse (014).
const TOLERANCIA: i64 = 5 * MINUTO;
/// Lo que puede demorar un pedido en una máquina lenta. Todo lo que se compara está a minutos.
const DEMORA: i64 = 30_000;

const DUENO: &str = "900000001";
const VENDEDOR: &str = "900000008";

// Además de `PIN`, `PIN_NUEVO` y `OTRO_PIN`.
const PIN_DEL_LADRON: &str = "739154";
const OTRO_DEL_LADRON: &str = "618203";
const PIN_ERRADO: &str = "594071";

// --- La cuenta aparte ---

#[derive(Clone)]
struct Persona {
    bodega: u32,
    celular: String,
    pin: String,
    dueno: bool,
    activa: bool,
    /// Perdió el acceso porque la bodega bajó a Básico: lo que ya vendió no se marca.
    por_plan: bool,
}

#[derive(Clone)]
struct Sesion {
    token: String,
    persona: usize,
    aparato: u32,
    entro: i64,
    cierre: Option<(i64, &'static str)>,
    /// Si todavía prueba que ese celular ya entró, y si cerrada entrega sus ventas.
    conocida: bool,
    /// Cuándo el dueño le quitó el acceso a ese celular.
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
    persona: String,
    total: i64,
    hora: i64,
    /// Solo en las marcadas: el cierre que se le dice al dueño.
    cierre: Option<i64>,
}

/// Una venta hecha en un celular, enviada o no.
#[derive(Clone)]
struct Venta {
    v: u32,
    hecha: i64,
    lineas: Vec<Value>,
    total: i64,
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
    /// El plan de cada bodega, y si tuvo un pago alguna vez.
    bodegas: BTreeMap<u32, (&'static str, bool)>,
    personas: Vec<Persona>,
    sesiones: Vec<Sesion>,
    codigos: Vec<Codigo>,
    ventas: BTreeMap<u32, Anotada>,
}

impl Cuaderno {
    fn activa(&self, celular: &str) -> Option<usize> {
        let suya = |p: &Persona| p.activa && p.celular == celular;
        self.personas.iter().position(suya)
    }

    fn dueno_de(&self, bodega: u32) -> Option<usize> {
        let es = |p: &Persona| p.activa && p.dueno && p.bodega == bodega;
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

    /// El dueño le quita el acceso a ese celular (013 y 014).
    fn aparta(&mut self, bodega: u32, aparato: u32, ahora: i64) {
        self.cierra("cerrado_por_el_dueno", ahora, |c, s| {
            c.bodega_de(s) == bodega && c.sesiones[s].aparato == aparato
        });
        for s in 0..self.sesiones.len() {
            if self.bodega_de(s) == bodega && self.sesiones[s].aparato == aparato {
                self.sesiones[s].apartada.get_or_insert(ahora);
            }
        }
    }

    /// Entra con su PIN. Da cuántos cerró.
    fn entra(
        &mut self,
        (aparato, celular, pin): (u32, &str, &str),
        cerrando: bool,
        ahora: i64,
    ) -> Result<i64, Fallo> {
        let quien = self
            .activa(celular)
            .filter(|&p| self.personas[p].pin == pin)
            .ok_or(CREDENCIALES_INVALIDAS)?;
        let Persona { bodega, dueno, .. } = self.personas[quien];
        if !dueno && self.bodegas[&bodega].0 == "basico" {
            return Err(CREDENCIALES_INVALIDAS);
        }
        let mut cerrados = 0;
        if cerrando && dueno {
            for otro in self.abiertos(bodega) {
                if otro != aparato {
                    self.aparta(bodega, otro, ahora);
                    cerrados += 1;
                }
            }
        }
        if self.bodegas[&bodega].0 == "basico" {
            self.solo_queda(bodega, aparato, ahora);
        } else {
            let mut quedan = self.abiertos(bodega);
            quedan.retain(|a| *a != aparato);
            assert!(quedan.len() < 5, "estos escenarios no llenan la bodega");
        }
        self.abre(quien, aparato, ahora);
        Ok(cerrados)
    }

    fn solo_queda(&mut self, bodega: u32, aparato: u32, ahora: i64) {
        self.cierra("otro_celular", ahora, |c, s| {
            c.bodega_de(s) == bodega && c.sesiones[s].aparato != aparato
        });
    }

    fn cambia_el_pin(&mut self, sesion: usize, nuevo: &str, ahora: i64) -> Result<(), Fallo> {
        self.dice(sesion)?;
        let persona = self.sesiones[sesion].persona;
        nuevo.clone_into(&mut self.personas[persona].pin);
        let otras = |c: &Self, s: usize| c.sesiones[s].persona == persona && s != sesion;
        self.cierra("pin_cambiado", ahora, otras);
        for s in 0..self.sesiones.len() {
            if otras(self, s) {
                self.sesiones[s].conocida = false;
            }
        }
        Ok(())
    }

    fn crea_un_codigo(&mut self, bodega: u32, cifras: &str, creado: i64) -> Result<(), Fallo> {
        if !self.bodegas.contains_key(&bodega) {
            return Err(BODEGA_NO_EXISTE);
        }
        let persona = self.dueno_de(bodega).ok_or(BODEGA_SIN_DUENO)?;
        self.codigos.retain(|c| c.persona != persona);
        self.codigos.push(Codigo {
            persona,
            cifras: cifras.to_owned(),
            creado,
        });
        Ok(())
    }

    /// Crea su PIN con un código. Da cuándo se había creado.
    fn usa_un_codigo(
        &mut self,
        (aparato, celular, cifras, nuevo): (u32, &str, &str, &str),
        ahora: i64,
    ) -> Result<i64, Fallo> {
        let quien = self.activa(celular).ok_or(CODIGO_DE_PIN_ERRADO)?;
        let cual = self
            .codigos
            .iter()
            .position(|c| c.persona == quien && c.cifras == cifras && ahora - c.creado < DIA)
            .ok_or(CODIGO_DE_PIN_ERRADO)?;
        let creado = self.codigos.remove(cual).creado;
        nuevo.clone_into(&mut self.personas[quien].pin);
        let suyas = |c: &Self, s: usize| c.sesiones[s].persona == quien;
        self.cierra("pin_restablecido", ahora, suyas);
        for s in 0..self.sesiones.len() {
            if suyas(self, s) {
                self.sesiones[s].conocida = false;
            }
        }
        let bodega = self.personas[quien].bodega;
        if self.bodegas[&bodega].0 == "basico" {
            self.solo_queda(bodega, aparato, ahora);
        }
        self.abre(quien, aparato, ahora);
        Ok(creado)
    }

    fn libera(&mut self, bodega: u32, ahora: i64) -> Result<(), Fallo> {
        let (_, pago) = self.bodegas.get(&bodega).ok_or(BODEGA_NO_EXISTE)?;
        if *pago {
            return Err(BODEGA_ACTIVADA);
        }
        self.cierra("numero_liberado", ahora, |c, s| c.bodega_de(s) == bodega);
        let Self {
            personas, codigos, ..
        } = self;
        codigos.retain(|c| personas[c.persona].bodega != bodega);
        for persona in personas.iter_mut().filter(|p| p.bodega == bodega) {
            persona.activa = false;
        }
        Ok(())
    }

    /// Queda en ese plan. Al bajar a Básico sigue solo el celular del dueño, que tiene uno abierto.
    fn queda_en(&mut self, bodega: u32, plan: &'static str, ahora: i64) {
        if plan == "basico" && self.bodegas[&bodega].0 == "negocio" {
            let del_dueno: Vec<u32> = (0..self.sesiones.len())
                .filter(|&s| self.sesiones[s].cierre.is_none())
                .filter(|&s| self.bodega_de(s) == bodega)
                .filter(|&s| self.personas[self.sesiones[s].persona].dueno)
                .map(|s| self.sesiones[s].aparato)
                .collect();
            assert_eq!(del_dueno.len(), 1, "el cuaderno no sabe cuál usó último");
            self.cierra("cambio_de_plan", ahora, |c, s| {
                let suya = c.personas[c.sesiones[s].persona].dueno;
                c.bodega_de(s) == bodega && !(suya && c.sesiones[s].aparato == del_dueno[0])
            });
            // Los vendedores se quedan sin acceso, y volver a Negocio no se lo devuelve (spec 023).
            let vende = |p: &&mut Persona| p.bodega == bodega && !p.dueno && p.activa;
            for persona in self.personas.iter_mut().filter(vende) {
                (persona.activa, persona.por_plan) = (false, true);
            }
        }
        self.bodegas.insert(bodega, (plan, true));
    }

    /// Qué recibe esa sesión al pedir una lista.
    fn dice(&self, sesion: usize) -> Result<(), Fallo> {
        let Sesion {
            cierre, persona, ..
        } = &self.sesiones[sesion];
        let Some((_, motivo)) = cierre else {
            return Ok(());
        };
        Err(match (*motivo, self.personas[*persona].activa) {
            // A un vendedor se le dice otra cosa, aunque ya no tenga acceso (spec 023).
            ("numero_liberado", _) if !self.personas[*persona].dueno => BODEGA_LIBERADA,
            ("cambio_de_plan", _) if !self.personas[*persona].dueno => SIN_VENDEDORES_POR_EL_PLAN,
            ("numero_liberado", _) => CERRADA_POR_NUMERO_LIBERADO,
            ("pin_restablecido", true) => CERRADA_POR_PIN_RESTABLECIDO,
            ("otro_celular", true) => CERRADA_POR_OTRO_CELULAR,
            ("cerrado_por_el_dueno", true) => CERRADA_POR_EL_DUENO,
            ("cambio_de_plan", true) => CERRADA_POR_EL_PLAN,
            _ => SESION_CERRADA,
        })
    }

    /// Una venta que llega con esa sesión (014, «De qué sesión es una venta» y «Tras un cierre»). El
    /// reloj de todos los celulares va bien.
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
        // Le quitaron el acceso a la que envía, y no volvió a entrar.
        let sin_acceso = envia.cierre.filter(|(_, motivo)| {
            envia.apartada.is_some()
                || *motivo == "cerrado_por_el_dueno"
                || !(self.personas[envia.persona].activa || self.personas[envia.persona].por_plan)
        });
        let cierre = tras.or(sin_acceso.map(|(en, _)| envia.apartada.unwrap_or(en)));
        let anotada = Anotada {
            bodega,
            persona: self.personas[duena.persona].celular.clone(),
            total: venta.total,
            hora: venta.hecha,
            cierre,
        };
        // Repetida: vale como entró la primera vez.
        let anotada = self.ventas.entry(venta.v).or_insert(anotada);
        if anotada.cierre.is_some() {
            Llega::Marcada
        } else {
            Llega::SinMarca
        }
    }
}

// --- El mundo ---

struct Mundo {
    prueba: Prueba,
    app: Router,
    admin: String,
    /// Cuánto se hizo pasar: lo que el cuento va adelante del reloj de verdad.
    pasado: i64,
    /// La red en que están todos los celulares. Vacía: cada uno con sus datos.
    wifi: Option<&'static str>,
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
            wifi: None,
            cuaderno: Cuaderno::default(),
            prueba,
        }
    }

    fn ahora(&self) -> i64 {
        reloj() + self.pasado
    }

    /// Pasa ese tiempo para todo lo guardado, menos los dos libros que no se tocan, el del
    /// administrador y los plazos de pago. Lee el catálogo: una columna nueva entra sola.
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

    /// El servidor visto desde ese celular.
    fn desde(&self, aparato: u32) -> Router {
        let suya = format!("198.51.100.{aparato}");
        desde(&self.app, self.wifi.unwrap_or(&suya))
    }

    /// La bodega `n`, que ya existía: en Negocio y en prueba, con su dueño y 50 leches a S/ 4.50.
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
        prueba
            .sql(&format!(
                "UPDATE movimientos_stock SET en = now() - interval '2 days'
                  WHERE bodega_id = '{bodega}'"
            ))
            .await;
        self.cuaderno.bodegas.insert(n, ("negocio", false));
        self.persona(n, &celular_de(n), PIN, true);
    }

    fn persona(&mut self, bodega: u32, celular: &str, pin: &str, dueno: bool) {
        self.cuaderno.personas.push(Persona {
            bodega,
            celular: celular.to_owned(),
            pin: pin.to_owned(),
            dueno,
            activa: true,
            por_plan: false,
        });
    }

    /// Un vendedor de esa bodega, con [`PIN`].
    async fn vendedor(&mut self, bodega: u32, celular: &str) {
        self.prueba.vendedor(&bodega_id(bodega), celular).await;
        self.persona(bodega, celular, PIN, false);
    }

    /// El dueño, con esa sesión y su PIN, le da un código a quien quedó sin acceso por el plan. No lo usa.
    async fn devuelve_el_acceso(&mut self, sesion: usize, celular: &str, pin: &str) {
        let (aparato, token) = self.quien(sesion);
        let ruta = self.prueba.ruta_de_su_codigo(celular, "Luis").await;
        let cuerpo = Some(json!({ "pin": pin }));
        let r = pedir(&self.desde(aparato), "POST", &ruta, Some(&token), cuerpo).await;
        assert_eq!(r.json(201)["vendedor"]["estado"], "con_acceso");
        let suya = |p: &&mut Persona| p.celular == celular && p.por_plan;
        let persona = self.cuaderno.personas.iter_mut().find(suya).unwrap();
        (persona.activa, persona.por_plan) = (true, false);
    }

    /// Registra su bodega. Falso si ese número ya tiene cuenta.
    async fn registra(&mut self, n: u32, (aparato, celular, pin): (u32, &str, &str)) -> bool {
        let cuerpo = registro("Bodega inventada", celular, pin);
        let cuerpo = con(cuerpo, "dispositivo", comun::aparato(aparato));
        let r = registrar(&self.desde(aparato), &bodega_id(n), cuerpo).await;
        if self.cuaderno.activa(celular).is_some() {
            assert_eq!(r.par(), CELULAR_REGISTRADO, "la bodega {n}");
            return false;
        }
        let token = r.token(201);
        let ahora = self.ahora();
        self.cuaderno.bodegas.insert(n, ("negocio", false));
        self.persona(n, celular, pin, true);
        let quien = self.cuaderno.personas.len() - 1;
        self.cuaderno.abre(quien, aparato, ahora);
        self.queda_abierta(token);
        true
    }

    /// La que se acaba de abrir en el cuaderno. Da su número.
    fn queda_abierta(&mut self, token: String) -> usize {
        let ultima = self.cuaderno.sesiones.len() - 1;
        self.cuaderno.sesiones[ultima].token = token;
        ultima
    }

    /// Lo que manda la app al entrar: también el último token de ese número en ese celular.
    async fn manda_su_pin(
        &self,
        (aparato, celular, pin): (u32, &str, &str),
        cerrando: bool,
    ) -> Respuesta {
        let c = &self.cuaderno;
        let suya = |s: &&Sesion| s.aparato == aparato && c.personas[s.persona].celular == celular;
        let mut extra = json!({});
        if let Some(antes) = c.sesiones.iter().rev().find(suya) {
            extra["pase"] = json!(antes.token);
        }
        if cerrando {
            extra["cerrar_los_demas"] = json!(true);
        }
        entrar_con(&self.desde(aparato), (celular, pin), aparato, extra).await
    }

    /// Entra con ese PIN, si el cuaderno dice que entra. Da su sesión.
    async fn entra(&mut self, quien: (u32, &str, &str)) -> Option<usize> {
        self.prueba_a_entrar(quien, None).await
    }

    /// Entra cerrando los demás, que eran `cuantos`.
    async fn entra_cerrando(&mut self, quien: (u32, &str, &str), cuantos: i64) -> usize {
        let entro = self.prueba_a_entrar(quien, Some(cuantos)).await;
        entro.expect("no entró")
    }

    async fn prueba_a_entrar(
        &mut self,
        quien: (u32, &str, &str),
        cerrando: Option<i64>,
    ) -> Option<usize> {
        let r = self.manda_su_pin(quien, cerrando.is_some()).await;
        let ahora = self.ahora();
        match self.cuaderno.entra(quien, cerrando.is_some(), ahora) {
            Ok(cerrados) => {
                let cuerpo = r.json(201);
                assert_eq!(cerrados, cerrando.unwrap_or(0), "el cuaderno, {quien:?}");
                assert_eq!(cuerpo["celulares_cerrados"].as_i64(), cerrando, "{quien:?}");
                Some(self.queda_abierta(r.token(201)))
            }
            Err(fallo) => {
                assert_eq!(r.par(), fallo, "{quien:?}");
                None
            }
        }
    }

    /// Espera a que la cuenta más larga, la del wifi, quede en esas: devolver un intento bueno puede tardar
    /// un poco más que la respuesta.
    async fn vuelve_a_contar(&self, esperados: usize) {
        let mayor = "SELECT max(cardinality(fallos))::text FROM intentos_ingreso";
        let inicio = Instant::now();
        while self.prueba.filas(mayor).await != [esperados.to_string()] {
            assert!(
                inicio.elapsed() < Duration::from_secs(3),
                "no se devolvió el bueno"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Alguien prueba PIN errados contra ese número, desde ese celular. Llegan a compararse todos.
    async fn tantea(&self, aparato: u32, celular: &str, veces: usize) {
        for n in 0..veces {
            let r = self
                .manda_su_pin((aparato, celular, PIN_ERRADO), false)
                .await;
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{celular}, el {n}");
        }
    }

    /// El número está bloqueado para ese celular, hasta con su PIN. Da los segundos que faltan.
    async fn bloqueado(&self, quien: (u32, &str, &str)) -> u64 {
        let r = self.manda_su_pin(quien, false).await;
        r.espera(DEMASIADOS_INTENTOS)
    }

    async fn sale(&mut self, sesion: usize) {
        let (aparato, token) = self.quien(sesion);
        let r = salir(&self.desde(aparato), &token).await;
        assert_eq!(r.estado, 204, "{}", r.texto);
        let ahora = self.ahora();
        self.cuaderno.cierra("salir", ahora, |_, s| s == sesion);
    }

    fn quien(&self, sesion: usize) -> (u32, String) {
        let sesion = &self.cuaderno.sesiones[sesion];
        (sesion.aparato, sesion.token.clone())
    }

    /// Con esa sesión del dueño, quita el acceso a ese otro celular.
    async fn aparta(&mut self, sesion: usize, otro: u32) {
        let (aparato, token) = self.quien(sesion);
        let bodega = self.cuaderno.bodega_de(sesion);
        let cual = format!(
            "SELECT id::text FROM sesiones
              WHERE bodega_id = '{}' AND dispositivo = '{}' ORDER BY creada_en DESC LIMIT 1",
            bodega_id(bodega),
            comun::aparato(otro)
        );
        let cual = self.prueba.filas(&cual).await.remove(0);
        let r = cerrar_celular(&self.desde(aparato), &token, &cual).await;
        let quedan = r.json(200)["celulares"].as_array().unwrap().len();
        let ahora = self.ahora();
        self.cuaderno.aparta(bodega, otro, ahora);
        assert_eq!(quedan, self.cuaderno.abiertos(bodega).len());
    }

    async fn cambia_el_pin(&mut self, sesion: usize, nuevo: &str) {
        let (aparato, token) = self.quien(sesion);
        let actual = self.cuaderno.personas[self.cuaderno.sesiones[sesion].persona]
            .pin
            .clone();
        let r = cambiar_pin(&self.desde(aparato), &token, &actual, nuevo).await;
        let ahora = self.ahora();
        let cambio = self.cuaderno.cambia_el_pin(sesion, nuevo, ahora);
        assert_eq!((r.estado, cambio), (204, Ok(())), "{}", r.texto);
    }

    /// El administrador crea un código. `None` si no hay a quién dárselo.
    async fn crea_un_codigo(&mut self, bodega: u32) -> Option<String> {
        let r = crear_codigo(&self.app, &self.admin, bodega).await;
        let ya = reloj();
        if r.estado == 201 {
            let vence = r.json(201)["vence"].as_i64().unwrap();
            assert!((0..=DEMORA).contains(&(ya + DIA - vence)), "{}", r.texto);
            let cifras = las_cifras(&r);
            let creado = vence - DIA + self.pasado;
            let anotado = self.cuaderno.crea_un_codigo(bodega, &cifras, creado);
            assert_eq!(anotado, Ok(()), "la bodega {bodega}");
            Some(cifras)
        } else {
            let fallo = self.cuaderno.clone().crea_un_codigo(bodega, "", 0);
            assert_eq!(Err(r.par()), fallo, "la bodega {bodega}");
            None
        }
    }

    /// Escribe un código y su PIN nuevo: celular, número, código y PIN. Da su sesión, si sirvió.
    async fn usa(
        &mut self,
        (aparato, celular, codigo, nuevo): (u32, &str, &str, &str),
    ) -> Option<usize> {
        let cuerpo = con_codigo(celular, codigo, nuevo, aparato);
        let r = usar(&self.desde(aparato), cuerpo).await;
        let ahora = self.ahora();
        let quien = (aparato, celular, codigo, nuevo);
        match self.cuaderno.usa_un_codigo(quien, ahora) {
            Ok(creado) => {
                let cuerpo = r.json(201);
                let dicho = cuerpo["restablecido"].as_i64().unwrap() + self.pasado;
                assert!((dicho - creado).abs() <= 1, "{dicho} y no {creado}");
                let sesion = self.queda_abierta(r.token(201));
                let bodega = bodega_id(self.cuaderno.bodega_de(sesion));
                assert_eq!(cuerpo["bodega"]["id"], bodega);
                Some(sesion)
            }
            Err(fallo) => {
                assert_eq!(r.par(), fallo, "{celular}, desde {aparato}");
                None
            }
        }
    }

    /// Libera el número de esa bodega. Falso si no se puede porque ya pagó.
    async fn libera(&mut self, bodega: u32) -> bool {
        let r = liberar(&self.app, &self.admin, bodega).await;
        let ahora = self.ahora();
        match self.cuaderno.libera(bodega, ahora) {
            Ok(()) => {
                assert_eq!(r.json(200)["bodega"]["celular"], Value::Null);
                true
            }
            Err(fallo) => {
                assert_eq!(r.par(), fallo, "la bodega {bodega}");
                false
            }
        }
    }

    /// Paga un mes en ese plan. Falso si nadie entra con ella.
    async fn paga(&mut self, (bodega, pago): (u32, u32), plan: &'static str) -> bool {
        let r = activar_un_mes(&self.app, &self.admin, (bodega, pago), plan).await;
        if self.cuaderno.dueno_de(bodega).is_none() {
            assert_eq!(r.par(), BODEGA_SIN_DUENO, "la bodega {bodega}");
            return false;
        }
        assert_eq!(r.json(200)["bodega"]["plan"], plan);
        let ahora = self.ahora();
        self.cuaderno.queda_en(bodega, plan, ahora);
        true
    }

    /// Una venta hecha ahora en un celular sin señal: «Otro monto».
    fn guarda(&self, v: u32, monto: i64) -> Venta {
        Venta {
            v,
            hecha: self.ahora(),
            lineas: vec![otro_monto(monto)],
            total: monto,
        }
    }

    /// Lo mismo, de esas leches de la bodega `n`.
    fn guarda_leches(&self, v: u32, n: u32, cuantas: i64) -> Venta {
        Venta {
            lineas: vec![linea(n, cuantas, 450)],
            ..self.guarda(v, cuantas * 450)
        }
    }

    /// Envía una venta con esa sesión, abierta o no. Dice cómo llegó, que es como dice el cuaderno.
    async fn envia(&mut self, sesion: usize, venta: &Venta) -> Llega {
        let (aparato, token) = self.quien(sesion);
        let ya_estaba = self.cuaderno.ventas.contains_key(&venta.v);
        let cuerpo = json!({
            "lineas": venta.lineas, "pago": yape(), "total": venta.total,
            "hora": venta.hecha - self.pasado, "reloj": reloj(),
        });
        let r = vender(&self.desde(aparato), &token, venta.v, cuerpo).await;
        let llega = self.cuaderno.recibe(sesion, venta);
        let caso = format!("la venta {}, desde {aparato}", venta.v);
        match (llega, self.cuaderno.dice(sesion)) {
            (Llega::NoEntrega, dice) => assert_eq!(Err(r.par()), dice, "{caso}"),
            (Llega::Tarde, _) => assert_eq!(r.par(), FUERA_DE_PLAZO, "{caso}"),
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

    /// La base está como el cuaderno: lo que recibe cada sesión que hubo, y las ventas de cada bodega,
    /// con quién, cuándo y por qué va marcada.
    async fn cuadra(&self) {
        for (n, sesion) in self.cuaderno.sesiones.iter().enumerate() {
            let r = listar(&self.desde(sesion.aparato), &sesion.token).await;
            match self.cuaderno.dice(n) {
                Ok(()) => assert_eq!(r.estado, 200, "la sesión {n}: {}", r.texto),
                Err(fallo) => assert_eq!(r.par(), fallo, "la sesión {n}"),
            }
        }
        let guardadas = sqlx::query(
            "SELECT right(v.id::text, 12)::int, right(v.bodega_id::text, 12)::int, u.celular, v.total,
                    round(extract(epoch FROM v.hora) * 1000)::bigint,
                    round(extract(epoch FROM v.cierre) * 1000)::bigint, v.marcas
               FROM ventas v JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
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
                fila.get::<i64, _>(3),
            );
            assert_eq!(
                de,
                (espera.bodega, espera.persona.clone(), espera.total),
                "la venta {v}"
            );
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
    /// un asterisco en las marcadas, y cuánto suman.
    fn ventas(&self) -> Vec<String> {
        let mut de_cada = BTreeMap::<u32, (String, i64)>::new();
        for (v, venta) in &self.cuaderno.ventas {
            let marca = if venta.cierre.is_some() { "*" } else { "" };
            let (lista, suma) = de_cada.entry(venta.bodega).or_default();
            *lista += &format!(" {v}{marca}");
            *suma += venta.total;
        }
        let dicha = |(n, (lista, suma)): (&u32, &(String, i64))| format!("{n}:{lista} = {suma}");
        de_cada.iter().map(dicha).collect()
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

    async fn quedan_leches(&self, bodega: u32) -> String {
        let cuantas = format!(
            "SELECT stock::text FROM productos WHERE bodega_id = '{}'",
            bodega_id(bodega)
        );
        self.prueba.filas(&cuantas).await.remove(0)
    }
}

// --- El celular robado ---

/// Una semana. Al dueño le roban un celular con su cuenta abierta. El ladrón cierra los demás; el dueño vuelve
/// cerrando al ladrón; el ladrón, que le vio el PIN, hace lo mismo y se lo cambia. El primer código llega
/// tarde; con el segundo, aunque el ladrón cambió el PIN otra vez, el dueño se queda con su cuenta. Mientras,
/// los tres celulares vendieron sin señal.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_ladron_que_sabe_el_pin(_: PgPoolOptions, conexion: PgConnectOptions) {
    const SUYO: u32 = 1;
    const ROBADO: u32 = 2;
    const DE_LUIS: u32 = 3;
    let mut m = Mundo::nuevo(conexion).await;
    m.ya_estaba(1).await;
    m.vendedor(1, VENDEDOR).await;
    let dueno = m.entra((SUYO, DUENO, PIN)).await.unwrap();
    let robado = m.entra((ROBADO, DUENO, PIN)).await.unwrap();
    let luis = m.entra((DE_LUIS, VENDEDOR, PIN)).await.unwrap();

    // El lunes, de día.
    m.pasa(DIA).await;
    let una = m.guarda_leches(1, 1, 2);
    assert_eq!(m.envia(dueno, &una).await, Llega::SinMarca);
    let una = m.guarda(2, 700);
    assert_eq!(m.envia(luis, &una).await, Llega::SinMarca);
    // Se va la señal en los dos. Alguien se lleva el tercero.
    m.pasa(HORA).await;
    let del_dueno_1 = m.guarda_leches(3, 1, 1);
    m.pasa(HORA).await;
    let del_dueno_2 = m.guarda_leches(4, 1, 3);
    let de_luis_1 = m.guarda(5, 1_230);
    m.pasa(HORA).await;
    m.aparta(robado, SUYO).await;
    m.aparta(robado, DE_LUIS).await;
    m.pasa(30 * MINUTO).await;
    // Luis todavía no se entera.
    let de_luis_2 = m.guarda(6, 90);

    // Al dueño le vuelve la señal: lo de antes sale solo, y queda por revisar.
    assert_eq!(m.envia(dueno, &del_dueno_1).await, Llega::Marcada);
    m.cuadra().await;
    let dueno_otra_vez = m.entra_cerrando((SUYO, DUENO, PIN), 1).await;
    m.cuadra().await;
    m.pasa(10 * MINUTO).await;
    // El ladrón vio el PIN: hace lo mismo, y lo cambia.
    let ladron = m.entra_cerrando((ROBADO, DUENO, PIN), 1).await;
    m.cambia_el_pin(ladron, PIN_DEL_LADRON).await;
    m.cuadra().await;
    m.pasa(20 * MINUTO).await;
    // Al dueño ya no le vale nada: ni su token ni su PIN. Y su número se bloquea.
    let del_dueno_3 = m.guarda_leches(7, 1, 1);
    for sesion in [dueno, dueno_otra_vez] {
        assert_eq!(m.envia(sesion, &del_dueno_2).await, Llega::NoEntrega);
    }
    assert_eq!(m.entra((SUYO, DUENO, PIN)).await, None);
    m.tantea(SUYO, DUENO, 4).await;
    m.bloqueado((SUYO, DUENO, PIN)).await;
    // Luis entra con su PIN: lo que vendió antes de que lo sacaran va sin marca, y lo de después, con ella.
    let luis = m.entra((DE_LUIS, VENDEDOR, PIN)).await.unwrap();
    assert_eq!(m.envia(luis, &de_luis_1).await, Llega::SinMarca);
    assert_eq!(m.envia(luis, &de_luis_2).await, Llega::Marcada);

    // El administrador le da un código, y él lo lee al día siguiente, tarde.
    let tarde = m.crea_un_codigo(1).await.unwrap();
    m.pasa(DIA + 10 * MINUTO).await;
    assert_eq!(m.usa((SUYO, DUENO, &tarde, PIN_NUEVO)).await, None);
    assert_eq!(m.usa((ROBADO, DUENO, CODIGO, PIN)).await, None);
    let a_tiempo = m.crea_un_codigo(1).await.unwrap();
    assert_eq!(m.usa((SUYO, DUENO, &tarde, PIN_NUEVO)).await, None);
    m.pasa(5 * HORA).await;
    // El ladrón cambia el PIN otra vez, y vende algo que nunca existió. Sigue adentro hasta que se use.
    m.cambia_el_pin(ladron, OTRO_DEL_LADRON).await;
    let inventada = m.guarda(8, 99_000);
    m.cuadra().await;
    let dueno = m.usa((SUYO, DUENO, &a_tiempo, PIN_NUEVO)).await.unwrap();
    m.cuadra().await;
    for sesion in [robado, ladron] {
        assert_eq!(m.envia(sesion, &inventada).await, Llega::NoEntrega);
    }
    for pin in [PIN, PIN_DEL_LADRON, OTRO_DEL_LADRON] {
        assert_eq!(m.entra((ROBADO, DUENO, pin)).await, None);
    }
    assert_eq!(m.usa((ROBADO, DUENO, &a_tiempo, PIN)).await, None);
    // Lo que el dueño tenía guardado: lo de su primera sesión, sin marca; lo que hizo ya afuera, marcado.
    assert_eq!(m.envia(dueno, &del_dueno_2).await, Llega::SinMarca);
    assert_eq!(m.envia(dueno, &del_dueno_3).await, Llega::Marcada);
    assert_eq!(m.envia(dueno, &del_dueno_1).await, Llega::Marcada);

    // Días después sigue todo igual.
    m.pasa(4 * DIA).await;
    let una = m.guarda_leches(9, 1, 1);
    assert_eq!(m.envia(dueno, &una).await, Llega::SinMarca);
    m.cuadra().await;
    assert_eq!(m.cuaderno.abiertos(1), [SUYO, DE_LUIS]);
    // 900 + 700 + 450 + 1 350 + 1 230 + 90 + 450 + 450. De leche salieron 2 + 1 + 3 + 1 + 1.
    assert_eq!(m.ventas(), ["1: 1 2 3* 4 5 6* 7* 9 = 5620"]);
    assert_eq!(m.quedan_leches(1).await, "42");
    let pines = [PIN, PIN_DEL_LADRON, OTRO_DEL_LADRON, PIN_NUEVO];
    assert_eq!(
        m.quien_entra(&[DUENO, VENDEDOR], &pines).await,
        ["900000001 con 702945 a la 1", "900000008 con 480216 a la 1"]
    );
    assert_eq!(
        m.prueba.bitacora_del_panel().await.len(),
        2,
        "dos códigos creados"
    );
}

// --- El número que pasa de mano en mano ---

/// Dos semanas y tres bodegas con el mismo número. Primero lo usa quien no debe, con un vendedor; después Rosa,
/// que tuvo que esperar; y al final quien compró el chip y el celular de Rosa. Cada uno deja ventas por enviar,
/// y cada venta entra en la bodega en que se hizo, aunque dos salgan del mismo aparato.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_numero_y_tres_bodegas(_: PgPoolOptions, conexion: PgConnectOptions) {
    const DEL_INTRUSO: u32 = 1;
    const DEL_VENDEDOR: u32 = 2;
    const DE_ROSA: u32 = 3;
    const PRESTADO: u32 = 4;
    const NUMERO: &str = DUENO;
    const PIN_DE_ROSA: &str = "283650";
    let mut m = Mundo::nuevo(conexion).await;
    assert!(m.registra(1, (DEL_INTRUSO, NUMERO, PIN)).await);
    let intruso = m.cuaderno.sesiones.len() - 1;
    m.vendedor(1, VENDEDOR).await;
    let vendedor = m.entra((DEL_VENDEDOR, VENDEDOR, PIN)).await.unwrap();
    m.pasa(DIA).await;
    let una = m.guarda(11, 500);
    assert_eq!(m.envia(intruso, &una).await, Llega::SinMarca);

    // Rosa no puede registrarse, y se cansa de probar PIN: primero 15 minutos y después un día.
    assert!(!m.registra(2, (DE_ROSA, NUMERO, PIN_DE_ROSA)).await);
    m.tantea(DE_ROSA, NUMERO, 5).await;
    let espera = m.bloqueado((DE_ROSA, NUMERO, PIN_DE_ROSA)).await;
    assert!(espera <= 15 * 60, "{espera}");
    m.pasa(16 * MINUTO).await;
    m.tantea(DE_ROSA, NUMERO, 5).await;
    let espera = m.bloqueado((DE_ROSA, NUMERO, PIN_DE_ROSA)).await;
    assert!(espera > 23 * 60 * 60, "{espera}");
    // Al que ya había entrado no le estorba.
    let intruso_otra_vez = m.entra((DEL_INTRUSO, NUMERO, PIN)).await.unwrap();

    // El administrador primero crea un código, y luego se da cuenta de que es otro caso.
    let equivocado = m.crea_un_codigo(1).await.unwrap();
    m.pasa(HORA).await;
    let del_intruso_1 = m.guarda(12, 1_000);
    let del_vendedor_1 = m.guarda(13, 350);
    m.pasa(HORA).await;
    m.cuadra().await;
    assert!(m.libera(1).await);
    m.cuadra().await;
    assert_eq!(
        m.usa((DE_ROSA, NUMERO, &equivocado, PIN_DE_ROSA)).await,
        None
    );
    assert_eq!(m.entra((PRESTADO, VENDEDOR, PIN)).await, None);
    m.pasa(HORA).await;
    // Sin señal, no se enteran.
    let del_intruso_2 = m.guarda(14, 2_000);
    let del_vendedor_2 = m.guarda(15, 480);

    // El número sigue bloqueado para entrar, y eso no le impide a Rosa registrarse.
    assert!(m.registra(2, (DE_ROSA, NUMERO, PIN_DE_ROSA)).await);
    let rosa = m.cuaderno.sesiones.len() - 1;
    m.bloqueado((PRESTADO, NUMERO, PIN_DE_ROSA)).await;
    // El vendedor también quedó libre: abre la suya, desde el mismo aparato.
    assert!(m.registra(3, (DEL_VENDEDOR, VENDEDOR, OTRO_PIN)).await);
    let suya = m.cuaderno.sesiones.len() - 1;
    let una = m.guarda(31, 260);
    assert_eq!(m.envia(suya, &una).await, Llega::SinMarca);
    let una = m.guarda(21, 830);
    assert_eq!(m.envia(rosa, &una).await, Llega::SinMarca);
    // Lo de la bodega de antes sale con el token de antes, y va a ella.
    assert_eq!(m.envia(vendedor, &del_vendedor_1).await, Llega::Marcada);
    assert_eq!(m.envia(vendedor, &del_vendedor_2).await, Llega::Marcada);
    assert_eq!(
        m.envia(intruso_otra_vez, &del_intruso_1).await,
        Llega::Marcada
    );
    m.cuadra().await;

    // Rosa olvida su PIN en otro celular, con el número todavía bloqueado. El código lo desbloquea.
    let codigo = m.crea_un_codigo(2).await.unwrap();
    assert_eq!(m.crea_un_codigo(1).await, None);
    let de_rosa = m.guarda(22, 1_170);
    m.pasa(20 * MINUTO).await;
    let rosa_2 = m.usa((PRESTADO, NUMERO, &codigo, PIN_NUEVO)).await.unwrap();
    assert_eq!(m.envia(rosa, &de_rosa).await, Llega::NoEntrega);
    m.sale(rosa_2).await;
    let rosa_3 = m.entra((DE_ROSA, NUMERO, PIN_NUEVO)).await.unwrap();
    assert_eq!(m.envia(rosa_3, &de_rosa).await, Llega::SinMarca);

    // Cuatro días después, el intruso, que seguía vendiendo sin señal, se conecta.
    m.pasa(4 * DIA).await;
    let del_intruso_3 = m.guarda(16, 3_000);
    assert_eq!(m.envia(intruso, &del_intruso_2).await, Llega::Marcada);
    assert_eq!(m.envia(intruso, &del_intruso_3).await, Llega::Tarde);
    m.cuadra().await;

    // Rosa deja el número y vende su celular con una venta por enviar y un código que nunca usó.
    m.pasa(6 * DIA).await;
    let olvidada = m.guarda(23, 440);
    let sin_usar = m.crea_un_codigo(2).await.unwrap();
    m.pasa(HORA).await;
    assert!(!m.registra(4, (DE_ROSA, NUMERO, PIN_DEL_LADRON)).await);
    assert!(m.libera(2).await);
    assert!(m.registra(4, (DE_ROSA, NUMERO, PIN_DEL_LADRON)).await);
    let tercero = m.cuaderno.sesiones.len() - 1;
    assert_eq!(m.usa((PRESTADO, NUMERO, &sin_usar, PIN)).await, None);
    let una = m.guarda(41, 620);
    assert_eq!(m.envia(tercero, &una).await, Llega::SinMarca);
    assert_eq!(m.envia(rosa_3, &olvidada).await, Llega::Marcada);
    m.cuadra().await;

    // Paga, y ya nadie le quita el número. Las de antes ni se pagan ni cambian al liberarlas otra vez.
    assert!(m.paga((4, 1), "negocio").await);
    for (bodega, se_libera) in [(4, false), (2, true), (1, true)] {
        assert_eq!(m.libera(bodega).await, se_libera, "la bodega {bodega}");
    }
    for bodega in [1, 2] {
        assert!(!m.paga((bodega, 10 + bodega), "negocio").await);
    }
    m.pasa(DIA).await;
    m.cuadra().await;
    assert_eq!(
        m.ventas(),
        [
            "1: 11 12* 13* 14* 15* = 4330",
            "2: 21 22 23* = 2440",
            "3: 31 = 260",
            "4: 41 = 620",
        ]
    );
    let pines = [PIN, PIN_DE_ROSA, PIN_NUEVO, PIN_DEL_LADRON, OTRO_PIN];
    assert_eq!(
        m.quien_entra(&[NUMERO, VENDEDOR], &pines).await,
        ["900000001 con 739154 a la 4", "900000008 con 702946 a la 3"]
    );
    // Lo del administrador: tres códigos, dos números liberados y un pago, sin lo que se repitió.
    let mut anotado: Vec<String> = m
        .prueba
        .bitacora_del_panel()
        .await
        .iter()
        .map(|fila| {
            fila.split('|')
                .skip(1)
                .take(2)
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect();
    anotado.sort();
    assert_eq!(
        anotado,
        [
            "bodega_activada|0004",
            "codigo_de_pin_creado|0001",
            "codigo_de_pin_creado|0002",
            "codigo_de_pin_creado|0002",
            "numero_liberado|0001",
            "numero_liberado|0002",
        ]
    );
}

// --- El día en que a todos se les olvidó ---

/// Día y medio con seis bodegas y un solo wifi. El administrador gasta sus 20 códigos en dos tandas; en el local
/// comunal, tres celulares se equivocan de número, de código y de PIN hasta que el wifi se frena. Quien tiene
/// datos entra; quien ya había entrado, también; y cada tanda vence a su hora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn veinte_codigos_y_un_solo_wifi(_: PgPoolOptions, conexion: PgConnectOptions) {
    const WIFI: &str = "203.0.113.7";
    let numero: Vec<String> = (0..=7).map(celular_de).collect();
    let mut m = Mundo::nuevo(conexion).await;
    for n in 1..=7 {
        m.ya_estaba(n).await;
    }
    // Cada dueño en su celular. El 7 deja libre su número desde el principio.
    let mut adentro = vec![0];
    for n in 1..=6 {
        adentro.push(m.entra((n, &numero[n as usize], PIN)).await.unwrap());
    }
    assert!(m.libera(7).await);
    m.pasa(2 * HORA).await;
    let mut guardadas = Vec::new();
    for n in 1..=6 {
        guardadas.push(m.guarda_leches(100 + n, n, i64::from(n)));
    }

    // Primera tanda: dos para cada una. Vale el segundo.
    let mut primeros = Vec::new();
    let mut codigos = vec![String::new()];
    for n in 1..=6 {
        primeros.push(m.crea_un_codigo(n).await.unwrap());
        codigos.push(m.crea_un_codigo(n).await.unwrap());
        // Lo que no se pudo dar no gasta el cupo.
        assert_eq!(m.crea_un_codigo(7).await, None);
        assert_eq!(m.crea_un_codigo(8).await, None);
    }
    m.pasa(10 * HORA).await;
    // Segunda, diez horas después: otros dos para las cuatro primeras. Con eso son 20.
    for n in 1..=4 {
        primeros.push(std::mem::take(&mut codigos[n as usize]));
        primeros.push(m.crea_un_codigo(n).await.unwrap());
        codigos[n as usize] = m.crea_un_codigo(n).await.unwrap();
    }
    let r = crear_codigo(&m.app, &m.admin, 5).await;
    let espera = r.espera(DEMASIADOS_CODIGOS);
    let falta = 14 * 60 * 60;
    assert!((falta - 60..=falta).contains(&espera), "{espera}");

    // En el wifi, tres celulares nuevos: 12 códigos que ya no valen, de los 14 reemplazados.
    m.wifi = Some(WIFI);
    assert_eq!(primeros.len(), 14);
    for (n, viejo) in primeros.iter().take(12).enumerate() {
        let n = n % 3;
        assert_eq!(
            m.usa((21 + n as u32, &numero[1 + n], viejo, PIN_NUEVO))
                .await,
            None
        );
    }
    // El código de la 6 con el número de la 5, al revés, y con uno que ya no tiene cuenta: van 15.
    for (quien, de) in [(5, 6), (6, 5), (7, 6)] {
        let ajeno = codigos[de].clone();
        assert_eq!(m.usa((22, &numero[quien], &ajeno, PIN_NUEVO)).await, None);
    }
    // Y 14 PIN errados, repartidos para que ningún número se bloquee.
    for (n, veces) in [(1, 4), (2, 4), (3, 4), (6, 2)] {
        m.tantea(23, &numero[n], veces).await;
    }
    // Con 29 todavía sirve uno bueno, y no deja cuenta: queda sitio para un error más.
    let codigo = codigos[1].clone();
    let uno = m.usa((21, &numero[1], &codigo, PIN_NUEVO)).await.unwrap();
    m.vuelve_a_contar(29).await;
    assert_eq!(m.usa((21, &numero[1], &codigo, OTRO_PIN)).await, None);
    // El wifi se frenó: ni el código bueno, que no se gasta, ni el PIN bueno en un celular nuevo.
    let cuerpo = con_codigo(&numero[2], &codigos[2], PIN_NUEVO, 22);
    let r = usar(&m.desde(22), cuerpo).await;
    r.espera(CONEXION_FRENADA);
    let r = m.manda_su_pin((23, &numero[4], PIN), false).await;
    r.espera(CONEXION_FRENADA);
    // Quien ya había entrado en su celular sigue vendiendo, sale y vuelve a entrar ahí mismo.
    assert_eq!(m.envia(adentro[3], &guardadas[2]).await, Llega::SinMarca);
    m.sale(adentro[3]).await;
    adentro[3] = m.entra((3, &numero[3], PIN)).await.unwrap();
    m.cuadra().await;
    // La 2 pone sus datos y entra con el mismo código. La 5, que no alcanzó otro, con el de la primera tanda.
    m.wifi = None;
    for n in [2, 5] {
        let codigo = codigos[n].clone();
        let quien = (20 + n as u32, &*numero[n], &*codigo, PIN_NUEVO);
        assert!(m.usa(quien).await.is_some(), "la {n}");
    }
    m.cuadra().await;

    // Una hora después el wifi ya deja. Han pasado 12 horas y 1 minuto desde la primera tanda.
    m.pasa(2 * HORA + MINUTO).await;
    m.wifi = Some(WIFI);
    let codigo = codigos[3].clone();
    let tres = m.usa((23, &numero[3], &codigo, PIN_NUEVO)).await.unwrap();
    m.wifi = None;
    let r = crear_codigo(&m.app, &m.admin, 6).await;
    r.espera(DEMASIADOS_CODIGOS);

    // Al cumplirse el día se van 12 del cupo y el código de la 6. El de la 4, de la segunda tanda, vale.
    m.pasa(12 * HORA).await;
    let codigo = codigos[6].clone();
    assert_eq!(m.usa((6, &numero[6], &codigo, PIN_NUEVO)).await, None);
    let codigo = codigos[4].clone();
    assert!(m.usa((4, &numero[4], &codigo, OTRO_PIN)).await.is_some());
    let mut ultimo = String::new();
    for _ in 0..12 {
        ultimo = m.crea_un_codigo(6).await.unwrap();
    }
    let r = crear_codigo(&m.app, &m.admin, 1).await;
    r.espera(DEMASIADOS_CODIGOS);
    assert!(m.usa((6, &numero[6], &ultimo, OTRO_PIN)).await.is_some());
    m.cuadra().await;

    // Cada uno vuelve a su celular de siempre y manda lo que tenía. Con el token de antes ya no sale.
    for n in [1, 2, 5] {
        assert_eq!(
            m.envia(adentro[n], &guardadas[n - 1]).await,
            Llega::NoEntrega
        );
        let quien = (n as u32, &*numero[n], PIN_NUEVO);
        let sesion = m.entra(quien).await.unwrap();
        assert_eq!(m.envia(sesion, &guardadas[n - 1]).await, Llega::SinMarca);
    }
    // La 4 y la 6 usaron el código ahí mismo.
    for n in [4, 6] {
        let suya = m.cuaderno.sesiones.iter();
        let sesion = suya.clone().count() - 1 - suya.rev().position(|s| s.aparato == n).unwrap();
        let venta = guardadas[n as usize - 1].clone();
        assert_eq!(m.envia(sesion, &venta).await, Llega::SinMarca);
    }
    for (sesion, v) in [(uno, 201), (tres, 203)] {
        let una = m.guarda(v, 150);
        assert_eq!(m.envia(sesion, &una).await, Llega::SinMarca);
    }
    m.cuadra().await;
    // Cada bodega vendió tantas leches como su número, a 450.
    assert_eq!(
        m.ventas(),
        [
            "1: 101 201 = 600",
            "2: 102 = 900",
            "3: 103 203 = 1500",
            "4: 104 = 1800",
            "5: 105 = 2250",
            "6: 106 = 2700",
        ]
    );
    let numeros: Vec<&str> = numero[1..].iter().map(String::as_str).collect();
    assert_eq!(
        m.quien_entra(&numeros, &[PIN, PIN_NUEVO, OTRO_PIN]).await,
        [
            "900000001 con 702945 a la 1",
            "900000002 con 702945 a la 2",
            "900000003 con 702945 a la 3",
            "900000004 con 702946 a la 4",
            "900000005 con 702945 a la 5",
            "900000006 con 702946 a la 6",
        ]
    );
}

// --- Un plan que cambia con un código en la mano ---

/// Diez días. El dueño pide un código y antes de usarlo pagan el plan Básico: el código sigue valiendo. En Básico
/// se alterna entre tres celulares, y cada uno envía lo suyo. Después se deshace el pago, pierde un
/// celular y entra cerrando los demás desde uno que ya estaba abierto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_codigo_y_dos_cambios_de_plan(_: PgPoolOptions, conexion: PgConnectOptions) {
    const VIEJO: u32 = 1;
    const DE_LUIS: u32 = 2;
    const NUEVO: u32 = 3;
    let mut m = Mundo::nuevo(conexion).await;
    m.ya_estaba(1).await;
    m.vendedor(1, VENDEDOR).await;
    let viejo = m.entra((VIEJO, DUENO, PIN)).await.unwrap();
    let luis_1 = m.entra((DE_LUIS, VENDEDOR, PIN)).await.unwrap();
    m.pasa(DIA).await;
    let codigo = m.crea_un_codigo(1).await.unwrap();
    m.pasa(HORA).await;
    let de_luis_1 = m.guarda_leches(1, 1, 2);
    let del_viejo_1 = m.guarda_leches(2, 1, 1);
    m.pasa(HORA).await;

    // Pagan Básico. Sale Luis, y lo que ya había vendido entra sin marca. Ya no puede entrar: lo que siguió
    // vendiendo sin saberlo va marcado, y el dueño sigue adentro.
    assert!(m.paga((1, 1), "basico").await);
    m.cuadra().await;
    m.pasa(10 * MINUTO).await;
    let de_luis_2 = m.guarda(3, 210);
    assert_eq!(m.envia(luis_1, &de_luis_1).await, Llega::SinMarca);
    m.pasa(20 * MINUTO).await;
    assert_eq!(m.entra((DE_LUIS, VENDEDOR, PIN)).await, None);
    assert_eq!(m.envia(luis_1, &de_luis_2).await, Llega::Marcada);
    m.pasa(2 * HORA).await;
    let del_viejo_2 = m.guarda(4, 330);
    let de_luis_3 = m.guarda(5, 770);
    m.pasa(HORA).await;
    assert_eq!(m.envia(viejo, &del_viejo_1).await, Llega::SinMarca);

    // El código de antes del cambio de plan sirve, en un celular nuevo: queda solo ese.
    let nuevo_1 = m.usa((NUEVO, DUENO, &codigo, PIN_NUEVO)).await.unwrap();
    m.cuadra().await;
    assert_eq!(m.cuaderno.abiertos(1), [NUEVO]);
    // El viejo ya no entrega con lo que tenía; Luis, que es otra persona, sí.
    assert_eq!(m.envia(viejo, &del_viejo_2).await, Llega::NoEntrega);
    assert_eq!(m.envia(luis_1, &de_luis_3).await, Llega::Marcada);
    let del_nuevo = m.guarda_leches(6, 1, 4);
    m.pasa(HORA).await;
    // Vuelve al viejo con su PIN nuevo: ahora sí. Y sale el nuevo.
    assert_eq!(m.entra((VIEJO, DUENO, PIN)).await, None);
    let viejo_2 = m.entra((VIEJO, DUENO, PIN_NUEVO)).await.unwrap();
    assert_eq!(m.envia(viejo_2, &del_viejo_2).await, Llega::SinMarca);
    assert_eq!(m.envia(nuevo_1, &del_nuevo).await, Llega::SinMarca);
    m.cuadra().await;

    // Se equivocaron: no era Básico. Lo deshacen, y nadie vuelve solo. Tampoco se puede liberar.
    m.pasa(2 * DIA).await;
    let r = deshacer(&m.app, &m.admin, (1, 1)).await;
    assert_eq!(r.json(200)["bodega"]["plan"], "negocio");
    let ahora = m.ahora();
    m.cuaderno.queda_en(1, "negocio", ahora);
    assert!(!m.libera(1).await);
    m.cuadra().await;
    // Luis necesita que el dueño le devuelva el acceso. Entra con el PIN que ya tenía.
    assert_eq!(m.entra((DE_LUIS, VENDEDOR, PIN)).await, None);
    m.devuelve_el_acceso(viejo_2, VENDEDOR, PIN_NUEVO).await;
    m.cuadra().await;
    let luis_3 = m.entra((DE_LUIS, VENDEDOR, PIN)).await.unwrap();
    let nuevo_2 = m.entra((NUEVO, DUENO, PIN_NUEVO)).await.unwrap();
    m.cuadra().await;
    assert_eq!(m.cuaderno.abiertos(1), [VIEJO, DE_LUIS, NUEVO]);

    // Pierde el nuevo. Desde el viejo, que ya estaba abierto, entra cerrando: no se cierra a sí mismo.
    let pendiente = m.crea_un_codigo(1).await.unwrap();
    m.pasa(HORA).await;
    let de_luis_4 = m.guarda(7, 640);
    let del_perdido = m.guarda(8, 125);
    m.pasa(HORA).await;
    let viejo_3 = m.entra_cerrando((VIEJO, DUENO, PIN_NUEVO), 2).await;
    m.cuadra().await;
    assert_eq!(m.cuaderno.abiertos(1), [VIEJO]);
    assert_eq!(m.cuaderno.dice(viejo_2), Ok(()));
    // Otra vez, sin nadie más: cero.
    m.entra_cerrando((VIEJO, DUENO, PIN_NUEVO), 0).await;
    // El perdido entrega lo que tenía, por revisar. Con el PIN de antes no entra.
    assert_eq!(m.envia(nuevo_2, &del_perdido).await, Llega::Marcada);
    assert_eq!(m.entra((NUEVO, DUENO, PIN)).await, None);
    // Luis sigue sin señal, y sin saber que lo sacaron. Un día después, entra; cuatro después, ya no.
    m.pasa(DIA).await;
    let de_luis_5 = m.guarda(9, 80);
    m.pasa(3 * DIA).await;
    let de_luis_6 = m.guarda(10, 5_000);
    m.pasa(HORA).await;
    assert_eq!(m.envia(luis_3, &de_luis_5).await, Llega::Marcada);
    let luis_4 = m.entra((DE_LUIS, VENDEDOR, PIN)).await.unwrap();
    assert_eq!(m.envia(luis_4, &de_luis_4).await, Llega::SinMarca);
    for sesion in [luis_3, luis_4] {
        assert_eq!(m.envia(sesion, &de_luis_6).await, Llega::Tarde);
    }
    // El código que no se usó ya venció, y no cambió nada.
    assert_eq!(m.usa((NUEVO, DUENO, &pendiente, OTRO_PIN)).await, None);
    let una = m.guarda_leches(11, 1, 1);
    assert_eq!(m.envia(viejo_3, &una).await, Llega::SinMarca);
    m.cuadra().await;
    // 900 + 450 + 210 + 330 + 770 + 1 800 + 640 + 125 + 80 + 450. De leche: 2 + 1 + 4 + 1.
    assert_eq!(m.ventas(), ["1: 1 2 3* 4 5* 6 7 8* 9* 11 = 5755"]);
    assert_eq!(m.quedan_leches(1).await, "42");
    assert_eq!(
        m.quien_entra(&[DUENO, VENDEDOR], &[PIN, PIN_NUEVO, OTRO_PIN])
            .await,
        ["900000001 con 702945 a la 1", "900000008 con 480216 a la 1"]
    );
}

// --- Todos a la vez ---

/// Lo que se manda a la vez en una ronda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hace {
    /// El dueño usa su código en el celular 1.
    Usa,
    /// El dueño entra en el celular 2 con el PIN de antes, cerrando los demás.
    EntraCerrando,
    /// El ladrón cambia el PIN desde el celular 3.
    CambiaElPin,
    /// El administrador crea otro código.
    CreaOtro,
    /// El administrador libera el número.
    Libera,
}

/// Todos los órdenes en que pudieron pasar.
fn ordenes(cosas: &[Hace]) -> Vec<Vec<Hace>> {
    if cosas.is_empty() {
        return vec![vec![]];
    }
    let mut todos = Vec::new();
    for (n, primera) in cosas.iter().enumerate() {
        let mut resto = cosas.to_vec();
        resto.remove(n);
        for mut orden in ordenes(&resto) {
            orden.insert(0, *primera);
            todos.push(orden);
        }
    }
    todos
}

/// Cómo quedó una ronda: lo que recibió cada uno, los celulares con su motivo de cierre, con qué PIN
/// se entra y si quedó un código.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Final {
    respuestas: BTreeMap<String, String>,
    sesiones: Vec<String>,
    pin: Option<&'static str>,
    con_codigo: bool,
}

/// Lo que dice esa respuesta, sin lo que es al azar.
fn en_corto(resultado: Result<i64, Fallo>, estado: u16) -> String {
    match resultado {
        Ok(cerrados) => format!("{estado}, cerró {cerrados}"),
        Err((estado, texto)) => format!("{estado} {texto}"),
    }
}

/// Lo que pasa si van en ese orden.
fn en_fila(cuaderno: &Cuaderno, n: u32, orden: &[Hace], codigo: &str) -> Final {
    let mut c = cuaderno.clone();
    let numero = celular_de(n);
    let suya = |c: &Cuaderno, aparato: u32| {
        let es = |s: usize| c.bodega_de(s) == n && c.sesiones[s].aparato == aparato;
        (0..c.sesiones.len()).position(es).unwrap()
    };
    let ladron = suya(&c, 3);
    let mut respuestas = BTreeMap::new();
    for hace in orden {
        let dicho = match hace {
            Hace::Usa => {
                let usado = c.usa_un_codigo((1, &numero, codigo, PIN_NUEVO), 0);
                en_corto(usado.map(|_| 0), 201)
            }
            Hace::EntraCerrando => en_corto(c.entra((2, &numero, PIN), true, 0), 201),
            Hace::CambiaElPin => {
                let cambiado = c.cambia_el_pin(ladron, PIN_DEL_LADRON, 0);
                en_corto(cambiado.map(|()| 0), 204)
            }
            Hace::CreaOtro => en_corto(c.crea_un_codigo(n, "otro", 0).map(|()| 0), 201),
            Hace::Libera => en_corto(c.libera(n, 0).map(|()| 0), 200),
        };
        respuestas.insert(format!("{hace:?}"), dicho);
    }
    let mut sesiones: Vec<String> = (0..c.sesiones.len())
        .filter(|&s| c.bodega_de(s) == n)
        .map(|s| {
            let motivo = c.sesiones[s].cierre.map_or("-", |(_, motivo)| motivo);
            format!("{}|{motivo}", c.sesiones[s].aparato)
        })
        .collect();
    sesiones.sort();
    let dueno = c.dueno_de(n);
    let pines = [PIN, PIN_NUEVO, PIN_DEL_LADRON];
    Final {
        respuestas,
        sesiones,
        pin: dueno.and_then(|p| pines.into_iter().find(|pin| c.personas[p].pin == *pin)),
        con_codigo: c.codigos.iter().any(|c| Some(c.persona) == dueno),
    }
}

/// Doce rondas, cada una en su bodega. A la vez, y en cuatro servidores: el dueño usa su código en un
/// celular y entra cerrando los demás en otro, el ladrón cambia el PIN, el administrador crea otro código
/// y, en la mitad, libera el número; y el vendedor envía una venta. Pase lo que pase, queda como si
/// hubieran ido de uno en uno en algún orden, y la venta entra una vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todos_a_la_vez_es_como_de_uno_en_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mut m = Mundo::nuevo(conexion).await;
    let candados = fuera(&m.prueba).await;
    let servidores: Vec<Router> = (0..4).map(|_| m.prueba.servidor(CLAVE)).collect();
    let mut cruces = 0;
    for n in 1..=12 {
        m.ya_estaba(n).await;
        let numero = celular_de(n);
        let del_vendedor = format!("900000{:03}", 100 + n);
        m.vendedor(n, &del_vendedor).await;
        for aparato in [1, 3] {
            m.entra((aparato, &numero, PIN)).await.unwrap();
        }
        let ladron = m.cuaderno.sesiones.len() - 1;
        let vendedor = m.entra((4, &del_vendedor, PIN)).await.unwrap();
        // Puesto a mano: el cupo del administrador no alcanza para doce rondas de dos.
        let codigo = format!("{:012}", 700_100_200_300 + u64::from(n));
        m.prueba.codigo_puesto(&numero, &codigo).await;
        let ahora = m.ahora();
        m.cuaderno.crea_un_codigo(n, &codigo, ahora).unwrap();
        // Para la comparación no cuentan los días.
        for suyo in &mut m.cuaderno.codigos {
            suyo.creado = 0;
        }

        let mut cosas = vec![
            Hace::Usa,
            Hace::EntraCerrando,
            Hace::CambiaElPin,
            Hace::CreaOtro,
        ];
        if n % 2 == 0 {
            cosas.push(Hace::Libera);
        }
        // Cada ronda empieza por otra.
        let primera = (n as usize / 2) % cosas.len();
        cosas.rotate_left(primera);
        let mut mandados: Vec<Mandado> = cosas
            .iter()
            .map(|hace| -> Mandado {
                match hace {
                    Hace::Usa => (
                        "POST",
                        OLVIDADO.to_owned(),
                        None,
                        Some(con_codigo(&numero, &codigo, PIN_NUEVO, 1)),
                    ),
                    Hace::EntraCerrando => (
                        "POST",
                        "/v1/sesiones".to_owned(),
                        None,
                        Some(json!({
                            "celular": numero, "pin": PIN, "dispositivo": aparato(2),
                            "cerrar_los_demas": true,
                        })),
                    ),
                    Hace::CambiaElPin => (
                        "PUT",
                        "/v1/pin".to_owned(),
                        Some(m.cuaderno.sesiones[ladron].token.clone()),
                        Some(json!({ "actual": PIN, "nuevo": PIN_DEL_LADRON })),
                    ),
                    Hace::CreaOtro => ("POST", ruta_codigos(n), Some(m.admin.clone()), None),
                    Hace::Libera => ("PUT", ruta_liberacion(n), Some(m.admin.clone()), None),
                }
            })
            .collect();
        let token = m.cuaderno.sesiones[vendedor].token.clone();
        let una = venta(&[linea(n, 1, 450)], yape(), 450);
        mandados.push(("PUT", ruta_venta(n), Some(token), Some(una)));
        let (mut respuestas, cruzados) =
            cruzar(&m.prueba, &candados, &servidores, mandados, 3).await;
        cruces += usize::from(cruzados);

        // La venta entró, en su bodega y una vez.
        let vendida = respuestas.pop().unwrap();
        assert_eq!(vendida.estado, 201, "ronda {n}: {}", vendida.texto);
        let suyas = format!(
            "SELECT right(id::text, 12)::int::text FROM ventas WHERE bodega_id = '{}'",
            bodega_id(n)
        );
        assert_eq!(m.prueba.filas(&suyas).await, [n.to_string()]);
        assert_eq!(m.quedan_leches(n).await, "49");

        let mut dichas = BTreeMap::new();
        for (hace, r) in cosas.iter().zip(&respuestas) {
            let dicho = if r.estado >= 400 {
                format!("{} {}", r.estado, r.texto)
            } else {
                let cuerpo: Value = serde_json::from_str(&r.texto).unwrap_or_default();
                let cerrados = cuerpo["celulares_cerrados"].as_i64().unwrap_or(0);
                format!("{}, cerró {cerrados}", r.estado)
            };
            dichas.insert(format!("{hace:?}"), dicho);
        }
        let sesiones = format!(
            "SELECT right(dispositivo::text, 12)::int || '|' || coalesce(motivo_cierre, '-')
               FROM sesiones WHERE bodega_id = '{}'",
            bodega_id(n)
        );
        let mut sesiones = m.prueba.filas(&sesiones).await;
        sesiones.sort();
        let codigos = m.prueba.codigos().await;
        let hay = codigos.iter().any(|c| c.starts_with(&numero));
        // Con cuál se entra ahora: con uno, o con ninguno si se liberó.
        let mut sirven = Vec::new();
        for pin in [PIN, PIN_NUEVO, PIN_DEL_LADRON] {
            let app = desde(&m.app, &format!("198.51.101.{n}"));
            let r = entrar_con(&app, (&numero, pin), 9, json!({})).await;
            if r.estado == 201 {
                sirven.push(pin);
            } else {
                assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "ronda {n}");
            }
        }
        assert!(sirven.len() <= 1, "ronda {n}: entran {sirven:?}");
        let quedo = Final {
            respuestas: dichas,
            sesiones,
            pin: sirven.first().copied(),
            con_codigo: hay,
        };
        let pudo: Vec<Final> = ordenes(&cosas)
            .iter()
            .map(|orden| en_fila(&m.cuaderno, n, orden, &codigo))
            .collect();
        assert!(
            pudo.contains(&quedo),
            "ronda {n}: no sale de ningún orden: {quedo:#?}"
        );
        // Con un código a la mano y sin liberar, el dueño nunca queda afuera.
        if let Some(codigo) = quedo.con_codigo.then_some(CODIGO) {
            m.prueba.codigo_puesto(&numero, codigo).await;
            usar(&m.desde(5), con_codigo(&numero, codigo, OTRO_PIN, 5))
                .await
                .token(201);
        }
    }
    assert!(cruces >= 1, "nunca llegaron juntos");
}
