//! Spec 013, CA-26: 200 bodegas al azar, de 60 operaciones o más, dan lo mismo que una segunda
//! implementación, escrita aquí desde `valores.md`: listas, motivos, bitácora y tope. En ninguna un
//! dueño con su PIN se queda afuera. En cuatro pruebas de 50, para que corran a la vez.
//!
//! Con la spec 021 se suman entrar cerrando los demás, crear un código y usarlo, y liberar el número: en
//! ninguna un dueño con su PIN o con su código en la mano se queda afuera, y nunca queda una liberada y
//! pagada. La segunda implementación de eso sale de su `contrato/valores.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO};
use comun::codigos::que_paso_al_liberar;
use comun::panel::{EJEMPLO, activacion, activar, desde, poner_plan, que_paso};
use comun::{Prueba, celular, preparar};
use datos::{
    Apertura, CelularAbierto, Cerrado, Cierre, CodigoCreado, Entrada, Huella, NuevoPin, Quien,
    Restablecer,
};
use dominio::celulares::{Modelo, Plan};
use sqlx::Row;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Eran 60 en la 013; con las de la 021 hacen falta más para pasar igual de seguido por las de antes.
const OPERACIONES: i64 = 90;
const DUENO: usize = 0;
/// El dueño y dos vendedores.
const PERSONAS: usize = 3;
const APARATOS: usize = 9;

/// Generador SplitMix64: la misma semilla da siempre las mismas bodegas.
struct Azar(u64);

impl Azar {
    fn menor_que(&mut self, limite: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        usize::try_from(z % u64::try_from(limite).unwrap()).unwrap()
    }

    fn por_ciento(&mut self, cuanto: usize) -> bool {
        self.menor_que(100) < cuanto
    }

    fn uno_de<T: Copy>(&mut self, de: &[T]) -> Option<T> {
        (!de.is_empty()).then(|| de[self.menor_que(de.len())])
    }
}

// --- La segunda implementación ---

#[derive(Clone, Debug)]
struct Sesion {
    huella: Huella,
    id: Uuid,
    persona: usize,
    aparato: usize,
    modelo: Option<&'static str>,
    entro: i64,
    usado: i64,
    motivo: Option<&'static str>,
    conocido: bool,
    /// El dueño le quitó el acceso a su celular.
    apartada: bool,
}

/// El que está guardado, y cuándo se creó.
#[derive(Clone, Copy, Debug)]
struct Codigo {
    huella: Huella,
    creado: i64,
}

#[derive(Debug)]
struct EnMemoria {
    ahora: i64,
    basico: bool,
    activos: [bool; PERSONAS],
    pines: [String; PERSONAS],
    sesiones: Vec<Sesion>,
    /// Las filas de cerrar todos al entrar empiezan con `+` y dicen el celular, no cuál de sus sesiones:
    /// el contrato no dice cuál ni en qué orden van.
    bitacora: Vec<String>,
    codigo: Option<Codigo>,
    pagada: bool,
    liberada: bool,
    del_panel: Vec<&'static str>,
}

/// Lo que debe responder un ingreso.
#[derive(Debug, PartialEq, Eq)]
enum Debe {
    /// Cuántos cerró al entrar con `cerrar_los_demas`.
    Entrar(u32),
    NoEntrar,
    Tope(Vec<CelularAbierto>),
}

impl EnMemoria {
    fn vencida(&self, sesion: &Sesion) -> bool {
        self.ahora - sesion.usado >= 90 * DIA
    }

    fn sirve(&self, sesion: &Sesion) -> bool {
        sesion.motivo.is_none() && self.activos[sesion.persona] && !self.vencida(sesion)
    }

    /// Los celulares abiertos, sin repetir.
    fn abiertos(&self) -> Vec<usize> {
        (0..APARATOS).filter(|a| self.abierto(*a)).collect()
    }

    fn abierto(&self, aparato: usize) -> bool {
        self.sesiones
            .iter()
            .any(|s| s.aparato == aparato && self.sirve(s))
    }

    fn lista(&self, este: Option<usize>) -> Vec<CelularAbierto> {
        let mut lista: Vec<CelularAbierto> = Vec::new();
        for aparato in self.abiertos() {
            let suyas = || {
                self.sesiones
                    .iter()
                    .filter(|s| s.aparato == aparato && self.sirve(s))
            };
            let nueva = suyas().max_by_key(|s| s.entro).unwrap();
            lista.push(CelularAbierto {
                id: nueva.id,
                modelo: nueva.modelo.map(str::to_owned),
                entro: nueva.entro,
                usado: suyas().map(|s| s.usado).max().unwrap(),
                este: este == Some(aparato),
            });
        }
        lista.sort_by_key(|c| (!c.este, -c.usado, -c.entro, c.id));
        lista
    }

    fn cerrar(&mut self, motivo: &'static str, cuales: impl Fn(&Sesion) -> bool) -> usize {
        let mut cerradas = 0;
        for sesion in &mut self.sesiones {
            if sesion.motivo.is_none() && cuales(sesion) {
                sesion.motivo = Some(motivo);
                cerradas += 1;
            }
        }
        cerradas
    }

    /// Todas las que nadie cerró, sirvan o no. La fila, solo si estaba abierto.
    fn cerrar_celular(&mut self, desde: usize, id: Uuid, aparato: usize) {
        let estaba_abierto = self.abierto(aparato);
        self.apartar(aparato);
        if estaba_abierto {
            self.anotar(DUENO, desde, "celular_cerrado", Some(id));
        }
    }

    /// Cierra las suyas, y en todas las que tuvo queda que se le quitó el acceso.
    fn apartar(&mut self, aparato: usize) {
        self.cerrar("cerrado_por_el_dueno", |s| s.aparato == aparato);
        for sesion in &mut self.sesiones {
            sesion.apartada |= sesion.aparato == aparato;
        }
    }

    /// Todo celular con sesiones sin cerrar, menos este. Cuenta los que estaban abiertos.
    fn cerrar_los_demas(&mut self, este: usize) -> u32 {
        let mut abiertos = 0;
        for otro in (0..APARATOS).filter(|otro| *otro != este) {
            let sin_cerrar = |s: &Sesion| s.aparato == otro && s.motivo.is_none();
            if !self.sesiones.iter().any(sin_cerrar) {
                continue;
            }
            if self.abierto(otro) {
                abiertos += 1;
                self.bitacora
                    .push(format!("+{DUENO}|{este}|celular_cerrado|{otro}"));
            }
            self.apartar(otro);
        }
        abiertos
    }

    /// Todo lo que cambia al usar un código bueno, menos abrir la sesión.
    fn restablecer(&mut self, aparato: usize, pin: String) {
        self.codigo = None;
        self.pines[DUENO] = pin;
        self.cerrar("pin_restablecido", |s| s.persona == DUENO);
        for sesion in &mut self.sesiones {
            sesion.conocido &= sesion.persona != DUENO;
        }
        if self.basico {
            self.cerrar("otro_celular", |s| s.aparato != aparato);
        }
        self.anotar(DUENO, aparato, "pin_restablecido", None);
    }

    fn el_codigo_sirve(&self, huella: &Huella) -> bool {
        self.codigo
            .is_some_and(|c| c.huella == *huella && self.ahora - c.creado < DIA)
    }

    fn anotar(&mut self, persona: usize, aparato: usize, accion: &str, objeto: Option<Uuid>) {
        let objeto = objeto.map_or("-".to_owned(), |id| id.to_string());
        self.bitacora
            .push(format!("{persona}|{aparato}|{accion}|{objeto}"));
    }

    fn entrar(
        &mut self,
        persona: usize,
        aparato: usize,
        pin: &str,
        cerrar: Option<(Uuid, Option<usize>)>,
        todos: bool,
    ) -> Debe {
        if !self.activos[persona] || self.pines[persona] != pin {
            return Debe::NoEntrar;
        }
        // Va antes de mirar el plan y el tope, y manda sobre `cerrar`.
        let cerrados = if todos && persona == DUENO {
            self.cerrar_los_demas(aparato)
        } else {
            0
        };
        if self.basico {
            self.cerrar("otro_celular", |s| s.aparato != aparato);
            return Debe::Entrar(cerrados);
        }
        let mut quedarian = self.abiertos();
        let habia = quedarian.len();
        let elegido = cerrar.filter(|_| persona == DUENO && !todos);
        let elegido = elegido.and_then(|(id, cual)| Some((id, cual?)));
        let elegido = elegido.filter(|(_, cual)| *cual != aparato);
        quedarian.retain(|a| Some(*a) != elegido.map(|(_, cual)| cual));
        if !quedarian.contains(&aparato) {
            quedarian.push(aparato);
        }
        if quedarian.len() > 5 && quedarian.len() > habia {
            let lista = if persona == DUENO {
                self.lista(None)
            } else {
                vec![]
            };
            return Debe::Tope(lista);
        }
        if let Some((id, cual)) = elegido {
            self.cerrar_celular(aparato, id, cual);
        }
        Debe::Entrar(cerrados)
    }

    fn por_que(&self, sesion: &Sesion) -> Option<Cierre> {
        match sesion.motivo {
            Some("numero_liberado") => Some(Cierre::NumeroLiberado),
            _ if !self.activos[sesion.persona] => None,
            Some("otro_celular") => Some(Cierre::OtroCelular),
            Some("cerrado_por_el_dueno") => Some(Cierre::Dueno),
            Some("pin_restablecido") => Some(Cierre::PinRestablecido),
            _ => None,
        }
    }
}

// --- Las dos, lado a lado ---

/// Cuántas veces pasó lo que vale la pena probar.
#[derive(Debug, Default)]
struct Veces {
    tope_del_dueno: u32,
    tope_del_vendedor: u32,
    entro_cerrando: u32,
    entro_con_seis: u32,
    salio_por_el_plan: u32,
    cerro: u32,
    cerro_sin_sesion: u32,
    no_existe: u32,
    /// A un celular sin abrir le quedaban sesiones vencidas o de alguien inactivo.
    cerro_lo_que_quedaba: u32,
    /// Entró pidiendo cerrar el mismo celular.
    pidio_el_propio: u32,
    cerro_todos: u32,
    /// Con cinco o más ocupados: sin cerrarlos no habría entrado.
    cerro_todos_estando_llena: u32,
    /// Lo mandó un vendedor.
    vendedor_con_todos: u32,
    uso_su_codigo: u32,
    uso_su_codigo_estando_llena: u32,
    codigo_malo: u32,
    libero: u32,
    no_se_libero: u32,
}

struct Bodega<'a> {
    prueba: &'a Prueba,
    numero: u32,
    azar: Azar,
    debe: EnMemoria,
    /// La hora de la siguiente operación: avanza de a poco y se repite, para que haya empates.
    reloj: i64,
    /// Un celular de otra bodega.
    ajeno: Option<Uuid>,
    /// En estas nadie paga: solo así se pueden liberar.
    sin_pagos: bool,
    veces: &'a mut Veces,
}

impl Bodega<'_> {
    fn id(&self) -> Uuid {
        Uuid::from_u128(0x1_0000 + u128::from(self.numero))
    }

    fn persona(&self, persona: usize) -> Uuid {
        Uuid::from_u128(0x1000 * u128::from(self.numero) + persona as u128 + 1)
    }

    fn numero_de(&self, persona: usize) -> String {
        format!("9{:08}", self.numero * 10 + u32::try_from(persona).unwrap())
    }

    fn quien(&self, persona: usize, aparato: usize) -> Quien {
        Quien {
            bodega: self.id(),
            usuario: self.persona(persona),
            dispositivo: Uuid::from_u128(0xD0 + aparato as u128),
        }
    }

    fn quien_es(&self, sesion: &Sesion) -> Quien {
        self.quien(sesion.persona, sesion.aparato)
    }

    async fn crear(&mut self) {
        let (id, prueba) = (self.id(), self.prueba);
        prueba
            .sql(&format!(
                "INSERT INTO bodegas (id, nombre) VALUES ('{id}', 'Bodega inventada')"
            ))
            .await;
        for persona in 0..PERSONAS {
            let rol = if persona == DUENO {
                "dueno"
            } else {
                "vendedor"
            };
            let numero = self.numero_de(persona);
            let suya = self.persona(persona);
            prueba.sembrar_persona(id, suya, &numero, rol).await;
        }
    }

    /// Elige una sesión, abierta o no.
    fn alguna(&mut self, cuales: impl Fn(&EnMemoria, &Sesion) -> bool) -> Option<usize> {
        let debe = &self.debe;
        let sirven: Vec<usize> = (0..debe.sesiones.len())
            .filter(|n| cuales(debe, &debe.sesiones[*n]))
            .collect();
        self.azar.uno_de(&sirven)
    }

    /// Un `id` para cerrar y de qué celular es: casi siempre de esta bodega, uno de los de ahora o de
    /// antes. `None` si todavía no hay ninguno.
    fn elegir(&mut self) -> Option<(Uuid, Option<usize>)> {
        if self.azar.por_ciento(8) {
            let ninguno = Uuid::from_u128(0x404);
            return Some((self.ajeno.unwrap_or(ninguno), None));
        }
        let de_ahora = self.azar.por_ciento(60);
        let cual = self.alguna(|debe, s| debe.sirve(s) || !de_ahora)?;
        let sesion = &self.debe.sesiones[cual];
        Some((sesion.id, Some(sesion.aparato)))
    }

    async fn entrar(
        &mut self,
        persona: usize,
        aparato: usize,
        pin: &str,
        cerrar: Option<(Uuid, Option<usize>)>,
        todos: bool,
    ) -> Debe {
        let habia = self.debe.abiertos().len();
        let (huella, modelo) = self.por_abrir();
        let leido = modelo.map(|m| Modelo::leer(m).unwrap());
        let entrada = Entrada {
            quien: self.quien(persona, aparato),
            pin_hash: pin,
            huella: &huella,
            modelo: leido.as_ref(),
            cerrar: cerrar.map(|(id, _)| id),
            cerrar_los_demas: todos,
        };
        let cierres = self.debe.bitacora.len();
        let basico = self.debe.basico;
        let debe = self.debe.entrar(persona, aparato, pin, cerrar, todos);
        let sale = self.prueba.base.abrir_sesion(entrada).await.unwrap();
        let sale = match sale {
            Apertura::Abierta { cerrados } => Debe::Entrar(cerrados),
            Apertura::NoEntra => Debe::NoEntrar,
            Apertura::Llena(lista) => Debe::Tope(lista),
        };
        assert_eq!(
            sale, debe,
            "al entrar {persona} en {aparato}: {:#?}",
            self.debe
        );
        match &debe {
            Debe::Entrar(cerrados) => {
                self.guardar(huella, persona, aparato, modelo).await;
                let cerro = self.debe.bitacora.len() > cierres;
                self.veces.entro_cerrando += u32::from(cerro && !todos);
                self.veces.cerro_todos += u32::from(*cerrados > 0);
                let sin_sitio = *cerrados >= 5 && !basico;
                self.veces.cerro_todos_estando_llena += u32::from(sin_sitio);
                self.veces.vendedor_con_todos += u32::from(todos && persona != DUENO);
                let propio = cerrar.is_some_and(|(_, cual)| cual == Some(aparato));
                self.veces.pidio_el_propio +=
                    u32::from(propio && persona == DUENO && !basico && !todos);
                self.veces.entro_con_seis += u32::from(habia > 5 && !basico && !todos);
                self.veces.salio_por_el_plan += u32::from(basico && habia > 1);
                self.debe.anotar(persona, aparato, "ingreso", None);
            }
            Debe::Tope(_) if persona == DUENO => self.veces.tope_del_dueno += 1,
            Debe::Tope(_) => self.veces.tope_del_vendedor += 1,
            Debe::NoEntrar => {}
        }
        debe
    }

    /// La huella de la siguiente sesión y el modelo que dice su celular.
    fn por_abrir(&mut self) -> (Huella, Option<&'static str>) {
        let cuantas = u64::try_from(self.debe.sesiones.len()).unwrap();
        let mut huella = [0; 32];
        huella[..4].copy_from_slice(&self.numero.to_be_bytes());
        huella[4..12].copy_from_slice(&cuantas.to_be_bytes());
        let modelos = [None, Some("Redmi 23053RN02A"), Some("OPPO A17")];
        (huella, self.azar.uno_de(&modelos).unwrap())
    }

    /// La sesión que se acaba de abrir, con una hora puesta a mano: la de la base no se puede adivinar.
    async fn guardar(
        &mut self,
        huella: Huella,
        persona: usize,
        aparato: usize,
        modelo: Option<&'static str>,
    ) {
        let mut entro = self.reloj;
        // Dos del mismo celular nunca empiezan a la vez: no estaría dicho cuál es la más nueva.
        while self
            .debe
            .sesiones
            .iter()
            .any(|s| s.aparato == aparato && s.entro == entro)
        {
            entro += 1;
        }
        let id = self.poner_hora(&huella, "creada_en", entro).await;
        self.poner_hora(&huella, "usada_en", entro).await;
        self.debe.sesiones.push(Sesion {
            huella,
            id,
            persona,
            aparato,
            modelo,
            entro,
            usado: entro,
            motivo: None,
            conocido: true,
            apartada: false,
        });
    }

    async fn poner_hora(&self, huella: &Huella, columna: &'static str, hora: i64) -> Uuid {
        let orden = if columna == "creada_en" {
            "UPDATE sesiones SET creada_en = timestamptz 'epoch' + $2 * interval '1 millisecond'
              WHERE huella = $1 RETURNING id"
        } else {
            "UPDATE sesiones SET usada_en = timestamptz 'epoch' + $2 * interval '1 millisecond'
              WHERE huella = $1 RETURNING id"
        };
        sqlx::query(orden)
            .bind(&huella[..])
            .bind(hora)
            .fetch_one(&self.prueba.admin)
            .await
            .unwrap()
            .get(0)
    }

    async fn cerrar_celular(&mut self) {
        let viva = self.azar.por_ciento(70);
        let sirve = |debe: &EnMemoria, s: &Sesion| debe.sirve(s) || !viva;
        let Some(desde) = self.alguna(|debe, s| s.persona == DUENO && sirve(debe, s)) else {
            return;
        };
        let Some((id, cual)) = self.elegir() else {
            return;
        };
        let desde = self.debe.sesiones[desde].clone();
        let quien = self.quien_es(&desde);
        let base = &self.prueba.base;
        let sale = base.cerrar_celular(quien, &desde.huella, id).await.unwrap();
        if !self.debe.sirve(&desde) {
            self.veces.cerro_sin_sesion += 1;
            assert_eq!(sale, Cerrado::SesionCerrada, "{:#?}", self.debe);
            return;
        }
        let Some(cual) = cual else {
            self.veces.no_existe += 1;
            assert_eq!(sale, Cerrado::NoExiste, "{:#?}", self.debe);
            return;
        };
        let abierto = self.debe.abierto(cual);
        let sin_cerrar = |s: &Sesion| s.aparato == cual && s.motivo.is_none();
        let quedaba = !abierto && self.debe.sesiones.iter().any(sin_cerrar);
        self.veces.cerro += u32::from(abierto);
        self.veces.cerro_lo_que_quedaba += u32::from(quedaba);
        self.debe.cerrar_celular(desde.aparato, id, cual);
        let Cerrado::Listo(quedan) = sale else {
            panic!("no se cerró: {sale:?} {:#?}", self.debe);
        };
        let deben = self.debe.lista(Some(desde.aparato));
        assert_eq!(
            quedan.celulares, deben,
            "al cerrar {cual}: {:#?}",
            self.debe
        );
        assert_eq!(quedan.tope, if self.debe.basico { 1 } else { 5 });
    }

    async fn salir(&mut self) {
        let Some(cual) = self.alguna(|debe, s| debe.sirve(s) || s.motivo.is_some()) else {
            return;
        };
        let Sesion {
            huella,
            persona,
            aparato,
            ..
        } = self.debe.sesiones[cual];
        let base = &self.prueba.base;
        base.cerrar_sesion(&huella, "salir").await.unwrap();
        if self.debe.cerrar("salir", |s| s.huella == huella) > 0 {
            self.debe.anotar(persona, aparato, "salida", None);
        }
    }

    async fn cambiar_pin(&mut self) {
        let Some(cual) = self.alguna(|debe, s| !debe.vencida(s)) else {
            return;
        };
        let sesion = self.debe.sesiones[cual].clone();
        let persona = sesion.persona;
        let anterior = self.debe.pines[persona].clone();
        let nuevo = format!("hash-inventado-{}", self.azar.menor_que(1_000_000_000));
        let cambio = NuevoPin {
            quien: self.quien_es(&sesion),
            sesion: &sesion.huella,
            anterior: &anterior,
            nuevo: &nuevo,
        };
        let cambiado = self.prueba.base.cambiar_pin(cambio).await.unwrap();
        assert_eq!(cambiado, self.debe.sirve(&sesion), "{:#?}", self.debe);
        if cambiado {
            self.debe.pines[persona] = nuevo;
            let otras = |s: &Sesion| s.persona == persona && s.huella != sesion.huella;
            self.debe.cerrar("pin_cambiado", otras);
            for otra in &mut self.debe.sesiones {
                otra.conocido &= !(otra.persona == persona && otra.huella != sesion.huella);
            }
            self.debe
                .anotar(persona, sesion.aparato, "pin_cambiado", None);
        }
    }

    /// El administrador crea un código. A veces ya pasó un rato desde entonces.
    async fn crear_codigo(&mut self) {
        let mut huella = [0xC0; 32];
        huella[1..5].copy_from_slice(&self.numero.to_be_bytes());
        let cuantos = u32::try_from(self.debe.del_panel.len()).unwrap();
        huella[5..9].copy_from_slice(&cuantos.to_be_bytes());
        let (id, dueno) = (self.id(), self.persona(DUENO));
        let para = |persona| {
            assert_eq!(persona, dueno);
            huella
        };
        let creado = self
            .prueba
            .base
            .guardar_codigo_de_pin(desde(EJEMPLO), id, para);
        let creado = creado.await.unwrap();
        if self.debe.liberada {
            assert_eq!(creado, CodigoCreado::SinDueno, "{:#?}", self.debe);
            return;
        }
        assert!(
            matches!(creado, CodigoCreado::Guardado { .. }),
            "{creado:?}"
        );
        self.debe.del_panel.push("codigo_de_pin_creado");
        let hace = [HORA, 23 * HORA, 23 * HORA, 25 * HORA];
        let creado = self.debe.ahora - self.azar.uno_de(&hace).unwrap();
        self.prueba
            .sql(&format!(
                "UPDATE codigos_de_pin
                    SET creado_en = timestamptz 'epoch' + {creado} * interval '1 millisecond'
                  WHERE bodega_id = '{id}'"
            ))
            .await;
        self.debe.codigo = Some(Codigo { huella, creado });
    }

    /// El dueño escribe un código: el que tiene, o uno que no es. Da si entró.
    async fn usar_codigo(&mut self) -> bool {
        let aparato = self.azar.menor_que(APARATOS);
        let mut codigo = self.debe.codigo.map_or([0xC0; 32], |c| c.huella);
        if self.azar.por_ciento(20) {
            codigo[31] ^= 1;
        }
        let creado = self.debe.codigo.map(|c| c.creado);
        let sirve = self.debe.el_codigo_sirve(&codigo);
        let base = &self.prueba.base;
        let (id, dueno) = (self.id(), self.persona(DUENO));
        let mirado = base.codigo_de_pin_sirve(id, dueno, &codigo).await;
        assert_eq!(mirado.unwrap(), sirve, "{:#?}", self.debe);
        let (sesion, modelo) = self.por_abrir();
        let leido = modelo.map(|m| Modelo::leer(m).unwrap());
        let pin = format!("hash-del-codigo-{}", self.azar.menor_que(1_000_000_000));
        let con = Restablecer {
            quien: self.quien(DUENO, aparato),
            codigo: &codigo,
            pin_hash: &pin,
            sesion: &sesion,
            modelo: leido.as_ref(),
            topes: &[],
        };
        let usado = self.prueba.base.crear_pin_con_codigo(con).await.unwrap();
        // Con su código en la mano, el dueño no se queda afuera.
        assert_eq!(usado, creado.filter(|_| sirve), "{:#?}", self.debe);
        if !sirve {
            self.veces.codigo_malo += 1;
            return false;
        }
        let llena = !self.debe.basico && self.debe.abiertos().len() >= 5;
        self.veces.uso_su_codigo += 1;
        self.veces.uso_su_codigo_estando_llena += u32::from(llena);
        self.debe.restablecer(aparato, pin);
        self.guardar(sesion, DUENO, aparato, modelo).await;
        true
    }

    async fn liberar(&mut self) {
        let liberada = self
            .prueba
            .base
            .liberar_numero(desde(EJEMPLO), self.id())
            .await;
        let liberada = que_paso_al_liberar(&liberada.unwrap());
        if self.debe.pagada {
            self.veces.no_se_libero += 1;
            assert_eq!(liberada, "activada", "{:#?}", self.debe);
            return;
        }
        assert_eq!(liberada, "lista", "{:#?}", self.debe);
        if self.debe.liberada {
            return;
        }
        self.veces.libero += 1;
        self.debe.liberada = true;
        self.debe.activos = [false; PERSONAS];
        self.debe.codigo = None;
        self.debe.cerrar("numero_liberado", |_| true);
        self.debe.del_panel.push("numero_liberado");
    }

    async fn cambiar_plan(&mut self) {
        if self.debe.liberada {
            // El pago no llega a mirarse: no hay dueño.
            let pago = activacion(0xC1, Plan::Negocio, 1, 3000, 21_000);
            let activada = activar(&self.prueba.base, self.id(), pago).await;
            assert_eq!(que_paso(&activada), "sin dueño");
            return;
        }
        if self.sin_pagos {
            return;
        }
        self.debe.pagada = true;
        // Básico dura poco: si no, casi nunca se llena.
        self.debe.basico = !self.debe.basico && self.azar.por_ciento(40);
        let plan = if self.debe.basico {
            "basico"
        } else {
            "negocio"
        };
        let id = self.id();
        self.prueba.sql(&poner_plan(plan, Some(id))).await;
    }

    /// Un vendedor deja de estar activo, o vuelve.
    async fn activar(&mut self) {
        if self.debe.liberada {
            return;
        }
        let persona = 1 + self.azar.menor_que(PERSONAS - 1);
        let activo = !self.debe.activos[persona];
        self.debe.activos[persona] = activo;
        let id = self.persona(persona);
        self.prueba
            .sql(&format!(
                "UPDATE usuarios SET activo = {activo} WHERE id = '{id}'"
            ))
            .await;
    }

    /// Pasa tiempo sin que se use una sesión.
    async fn envejecer(&mut self) {
        let Some(cual) = self.alguna(|_, _| true) else {
            return;
        };
        let hace = [9 * MINUTO, 11 * MINUTO, 89 * DIA, 91 * DIA];
        let usado = self.debe.ahora - self.azar.uno_de(&hace).unwrap();
        let huella = self.debe.sesiones[cual].huella;
        self.debe.sesiones[cual].usado = usado;
        self.poner_hora(&huella, "usada_en", usado).await;
    }

    /// Un pedido cualquiera con un token: sirve o no, y anota el uso si pasaron 10 minutos.
    async fn usar(&mut self) {
        let Some(cual) = self.alguna(|_, _| true) else {
            return;
        };
        let sesion = self.debe.sesiones[cual].clone();
        let sirve = self.debe.sirve(&sesion);
        let antes = self.prueba.escritura_de(&sesion.huella).await;
        let hallada = self.prueba.base.sesion(&sesion.huella).await.unwrap();
        assert_eq!(hallada, sirve.then(|| self.quien_es(&sesion)), "{sesion:?}");
        let escrita = self.prueba.escritura_de(&sesion.huella).await != antes;
        let toca = sirve && self.debe.ahora - sesion.usado > 10 * MINUTO;
        assert_eq!(escrita, toca, "{sesion:?}");
        if escrita {
            let reloj = self.reloj;
            self.debe.sesiones[cual].usado = reloj;
            self.poner_hora(&sesion.huella, "usada_en", reloj).await;
        }
        self.motivo_de(&sesion).await;
    }

    async fn motivo_de(&self, sesion: &Sesion) {
        let dice = self.prueba.base.por_que_se_cerro(&sesion.huella).await;
        assert_eq!(dice.unwrap(), self.debe.por_que(sesion), "{sesion:?}");
    }

    /// La lista desde una sesión del dueño que sirva, si hay.
    async fn mirar(&mut self) {
        let Some(desde) = self.alguna(|debe, s| s.persona == DUENO && debe.sirve(s)) else {
            return;
        };
        let desde = self.debe.sesiones[desde].clone();
        let quien = self.quien_es(&desde);
        let base = &self.prueba.base;
        let lista = base.celulares(quien, &desde.huella).await.unwrap();
        let debe = self.debe.lista(Some(desde.aparato));
        assert_eq!(lista.celulares, debe, "{:#?}", self.debe);
        assert_eq!(lista.tope, if self.debe.basico { 1 } else { 5 });
    }

    /// El dueño con su PIN: si está lleno, le basta elegir cualquiera de la lista.
    async fn entra_el_dueno(&mut self, aparato: usize, cerrar: Option<(Uuid, Option<usize>)>) {
        let pin = self.debe.pines[DUENO].clone();
        let Debe::Tope(lista) = self.entrar(DUENO, aparato, &pin, cerrar, false).await else {
            return;
        };
        let ids: Vec<Uuid> = lista.iter().map(|c| c.id).collect();
        let elegido = self.azar.uno_de(&ids).unwrap();
        let suya = self.debe.sesiones.iter().find(|s| s.id == elegido);
        let elegido = Some((elegido, Some(suya.unwrap().aparato)));
        let segunda = self.entrar(DUENO, aparato, &pin, elegido, false).await;
        assert_eq!(
            segunda,
            Debe::Entrar(0),
            "el dueño quedó afuera: {:#?}",
            self.debe
        );
    }

    /// Una de cada cuatro empieza con cinco celulares de los vendedores, y el dueño entra con su código:
    /// casi siempre quedan seis. Al azar pasa muy poco.
    async fn llenar(&mut self) {
        for aparato in 0..5 {
            let persona = 1 + aparato % 2;
            let pin = self.debe.pines[persona].clone();
            let entro = self.entrar(persona, aparato, &pin, None, false).await;
            assert_eq!(entro, Debe::Entrar(0));
        }
        self.crear_codigo().await;
        self.usar_codigo().await;
        self.mirar().await;
        self.reloj += 60_000;
        self.entra_el_dueno(APARATOS - 1, None).await;
    }

    async fn vivir(&mut self) {
        self.crear().await;
        if self.numero % 4 == 1 {
            self.llenar().await;
        }
        for paso in 0..OPERACIONES {
            // De a dos pasos con la misma hora.
            self.reloj = self.debe.ahora - 8 * MINUTO + paso / 2 * 1000;
            match self.azar.menor_que(100) {
                0..46 => {
                    let persona = self.azar.menor_que(PERSONAS);
                    let aparato = self.azar.menor_que(APARATOS);
                    let cerrar = if self.azar.por_ciento(25) {
                        self.elegir()
                    } else {
                        None
                    };
                    // Sobre todo al dueño y con la bodega llena, que es cuando hace falta.
                    let hace_falta = persona == DUENO && self.debe.abiertos().len() >= 5;
                    let todos = self.azar.por_ciento(if hace_falta { 30 } else { 7 });
                    let pin = self.debe.pines[persona].clone();
                    if self.azar.por_ciento(6) {
                        self.entrar(persona, aparato, "otro-hash", cerrar, todos)
                            .await;
                    } else if persona == DUENO && todos {
                        let entro = self.entrar(persona, aparato, &pin, cerrar, true).await;
                        let puede = !self.debe.liberada;
                        assert_eq!(matches!(entro, Debe::Entrar(_)), puede, "{:#?}", self.debe);
                    } else if persona == DUENO {
                        self.entra_el_dueno(aparato, cerrar).await;
                    } else {
                        self.entrar(persona, aparato, &pin, cerrar, todos).await;
                    }
                }
                46..56 => self.cerrar_celular().await,
                56..60 => self.salir().await,
                60..63 => self.cambiar_pin().await,
                63..70 => self.cambiar_plan().await,
                70..81 => self.activar().await,
                81..86 => self.envejecer().await,
                86..90 => self.usar().await,
                90..95 => self.crear_codigo().await,
                95..99 => {
                    self.usar_codigo().await;
                }
                _ => self.liberar().await,
            }
            // Con más de cinco, cualquiera de ellos vuelve a entrar. Casi nunca pasa solo.
            let abiertos = self.debe.abiertos();
            if abiertos.len() > 5 {
                let aparato = self.azar.uno_de(&abiertos).unwrap();
                self.entra_el_dueno(aparato, None).await;
            }
            self.mirar().await;
        }
        // Al final, el dueño entra desde un celular cualquiera.
        self.reloj += 60_000;
        let aparato = self.azar.menor_que(APARATOS);
        self.entra_el_dueno(aparato, None).await;
        self.mirar().await;
        // Y otra vez con lo que tenga en la mano: su código o cerrando los demás.
        self.reloj += 60_000;
        if !self.usar_codigo().await {
            let pin = self.debe.pines[DUENO].clone();
            let entro = self.entrar(DUENO, aparato, &pin, None, true).await;
            let puede = !self.debe.liberada;
            assert_eq!(matches!(entro, Debe::Entrar(_)), puede, "{:#?}", self.debe);
        }
        self.mirar().await;
        self.comparar_todo().await;
    }

    /// Cada token, y la bitácora entera.
    async fn comparar_todo(&self) {
        let id = self.id();
        let motivos: Vec<String> = self
            .prueba
            .textos(&format!(
                "SELECT concat_ws(' ', id, coalesce(motivo_cierre, '-'), apartada_en IS NOT NULL)
                   FROM sesiones
                  WHERE bodega_id = '{id}' ORDER BY 1"
            ))
            .await;
        let mut deben: Vec<String> = Vec::new();
        for sesion in &self.debe.sesiones {
            let motivo = sesion.motivo.unwrap_or("-");
            let apartada = if sesion.apartada { "t" } else { "f" };
            deben.push(format!("{} {motivo} {apartada}", sesion.id));
            self.motivo_de(sesion).await;
            let numero = celular(&self.numero_de(sesion.persona));
            let base = &self.prueba.base;
            let pase = base.celular_conocido(&numero, &sesion.huella).await;
            let conocido = sesion.conocido && self.debe.activos[sesion.persona];
            let conocido = conocido.then(|| self.quien_es(sesion).dispositivo);
            assert_eq!(pase.unwrap(), conocido, "{sesion:?}");
            // Qué token todavía entrega ventas, y si van marcadas.
            let entrega = base.entrega(&sesion.huella).await.unwrap();
            let activo = self.debe.activos[sesion.persona];
            let cerrada = sesion.motivo.is_some();
            let entrega_algo = if cerrada { sesion.conocido } else { activo };
            let entrega_algo = entrega_algo && !self.debe.vencida(sesion);
            let marcadas = sesion.apartada || (cerrada && !activo);
            assert_eq!(
                entrega.map(|e| (e.quien, e.apartado.is_some())),
                entrega_algo.then(|| (self.quien_es(sesion), marcadas)),
                "{sesion:?}"
            );
        }
        deben.sort();
        assert_eq!(motivos, deben);

        let primera = self.persona(DUENO);
        let mut anotado = Vec::new();
        for fila in self
            .prueba
            .textos(&format!(
                "SELECT concat_ws('|', usuario_id, dispositivo, accion, coalesce(objeto::text, '-'),
                                  num_nonnulls(antes, despues))
                   FROM bitacora WHERE bodega_id = '{id}' ORDER BY en, cmin::text::int"
            ))
            .await
        {
            let partes: Vec<&str> = fila.split('|').collect();
            let numero = |texto: &str| texto.parse::<Uuid>().unwrap().as_u128();
            let persona = numero(partes[0]) - primera.as_u128();
            let aparato = numero(partes[1]) - 0xD0;
            assert_eq!(partes[4], "0", "{fila}");
            anotado.push(format!("{persona}|{aparato}|{}|{}", partes[2], partes[3]));
        }
        assert_eq!(anotado.len(), self.debe.bitacora.len(), "{anotado:#?}");
        // Los de cerrar todos al entrar, cada grupo por celular; los demás, uno a uno.
        let de_que_celular = |fila: &String| {
            let (antes, id) = fila.rsplit_once('|').unwrap();
            let suya = self.debe.sesiones.iter().find(|s| s.id.to_string() == id);
            let aparato = suya.expect("la sesión no es de la bodega").aparato;
            format!("+{antes}|{aparato}")
        };
        let mut van = 0;
        for grupo in self
            .debe
            .bitacora
            .chunk_by(|a, b| a.starts_with('+') && b.starts_with('+'))
        {
            let mut suyas = anotado[van..van + grupo.len()].to_vec();
            van += grupo.len();
            let mut deben = grupo.to_vec();
            if grupo[0].starts_with('+') {
                suyas = suyas.iter().map(de_que_celular).collect();
                suyas.sort();
                deben.sort();
            }
            assert_eq!(suyas, deben, "{anotado:#?}");
        }

        let del_panel = self
            .prueba
            .textos(&format!(
                "SELECT concat_ws(' ', accion, coalesce(objeto = '{primera}', false))
                   FROM bitacora_admin WHERE bodega_id = '{id}' ORDER BY en"
            ))
            .await;
        let deben = self.debe.del_panel.iter().map(|accion| {
            let con_persona = *accion == "codigo_de_pin_creado";
            format!("{accion} {}", if con_persona { "t" } else { "f" })
        });
        assert_eq!(del_panel, deben.collect::<Vec<_>>());
        let codigos =
            format!("SELECT encode(huella, 'hex') FROM codigos_de_pin WHERE bodega_id = '{id}'");
        let guardado = self.prueba.textos(&codigos).await;
        let debe = self.debe.codigo.iter();
        let debe = debe.map(|c| c.huella.iter().map(|b| format!("{b:02x}")).collect());
        assert_eq!(guardado, debe.collect::<Vec<String>>());
    }
}

async fn cincuenta(prueba: &Prueba, tanda: u32) {
    prueba.sembrar_administradores().await;
    let mut veces = Veces::default();
    let mut ajeno = None;
    for numero in tanda * 50 + 1..=tanda * 50 + 50 {
        let ahora = prueba.ahora().await;
        let mut bodega = Bodega {
            prueba,
            numero,
            azar: Azar(u64::from(numero)),
            debe: EnMemoria {
                ahora,
                basico: false,
                activos: [true; PERSONAS],
                pines: std::array::from_fn(|_| comun::PIN_HASH.to_owned()),
                sesiones: Vec::new(),
                bitacora: Vec::new(),
                codigo: None,
                pagada: false,
                liberada: false,
                del_panel: Vec::new(),
            },
            reloj: ahora,
            ajeno,
            sin_pagos: numero % 3 == 0,
            veces: &mut veces,
        };
        bodega.vivir().await;
        ajeno = bodega.debe.sesiones.last().map(|s| s.id);
    }
    // Si el azar no pasara por aquí, la prueba no probaría nada.
    let Veces {
        tope_del_dueno,
        tope_del_vendedor,
        entro_cerrando,
        entro_con_seis,
        salio_por_el_plan,
        cerro,
        cerro_sin_sesion,
        no_existe,
        cerro_lo_que_quedaba,
        pidio_el_propio,
        cerro_todos,
        cerro_todos_estando_llena,
        vendedor_con_todos,
        uso_su_codigo,
        uso_su_codigo_estando_llena,
        codigo_malo,
        libero,
        no_se_libero,
    } = veces;
    let menos = [
        tope_del_dueno,
        tope_del_vendedor,
        entro_cerrando,
        salio_por_el_plan,
        cerro,
        cerro_sin_sesion,
        no_existe,
        cerro_todos,
        vendedor_con_todos,
        uso_su_codigo,
        codigo_malo,
    ];
    let raras = [
        entro_con_seis,
        cerro_lo_que_quedaba,
        pidio_el_propio,
        cerro_todos_estando_llena,
        uso_su_codigo_estando_llena,
        libero,
        no_se_libero,
    ];
    assert!(menos.iter().all(|n| *n >= 10), "{menos:?}");
    assert!(raras.iter().all(|n| *n >= 1), "{raras:?}");
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_26_bodegas_al_azar_1(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(&preparar(conexion), 0).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_26_bodegas_al_azar_2(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(&preparar(conexion), 1).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_26_bodegas_al_azar_3(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(&preparar(conexion), 2).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_26_bodegas_al_azar_4(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(&preparar(conexion), 3).await;
}
