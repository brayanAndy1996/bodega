//! Spec 013, CA-26: 200 bodegas al azar, de 60 operaciones, dan lo mismo que una segunda
//! implementación, escrita aquí desde `valores.md`: listas, motivos, bitácora y tope. En ninguna un
//! dueño con su PIN se queda afuera. En cuatro pruebas de 50, para que corran a la vez.
//!
//! Lo que `valores.md` no dice no se pregunta: qué pasa al cerrar un celular al que solo le quedan
//! sesiones vencidas o de alguien inactivo, o al entrar pidiendo cerrar el propio.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, MINUTO};
use comun::{Prueba, celular, preparar};
use datos::{Apertura, CelularAbierto, Cerrado, Cierre, Entrada, Huella, NuevoPin, Quien};
use dominio::celulares::Modelo;
use sqlx::Row;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const OPERACIONES: i64 = 60;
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
    /// Ya había vencido cuando la cerraron: no se pregunta qué mensaje recibe.
    vencio_antes: bool,
    conocido: bool,
}

#[derive(Debug)]
struct EnMemoria {
    ahora: i64,
    basico: bool,
    activos: [bool; PERSONAS],
    pines: [String; PERSONAS],
    sesiones: Vec<Sesion>,
    bitacora: Vec<String>,
}

/// Lo que debe responder un ingreso.
#[derive(Debug, PartialEq, Eq)]
enum Debe {
    Entrar,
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

    /// Sin cerrar y sin servir: lo único que le queda a ese celular.
    fn a_medias(&self, aparato: usize) -> bool {
        let sin_cerrar = |s: &Sesion| s.aparato == aparato && s.motivo.is_none();
        !self.abierto(aparato) && self.sesiones.iter().any(sin_cerrar)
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
        let ahora = self.ahora;
        let mut cerradas = 0;
        for sesion in &mut self.sesiones {
            if sesion.motivo.is_none() && cuales(sesion) {
                sesion.vencio_antes = ahora - sesion.usado >= 90 * DIA;
                sesion.motivo = Some(motivo);
                cerradas += 1;
            }
        }
        cerradas
    }

    fn cerrar_celular(&mut self, desde: usize, id: Uuid, aparato: usize) {
        if self.cerrar("cerrado_por_el_dueno", |s| s.aparato == aparato) > 0 {
            self.anotar(DUENO, desde, "celular_cerrado", Some(id));
        }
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
    ) -> Debe {
        if !self.activos[persona] || self.pines[persona] != pin {
            return Debe::NoEntrar;
        }
        if self.basico {
            self.cerrar("otro_celular", |s| s.aparato != aparato);
            return Debe::Entrar;
        }
        let mut quedarian = self.abiertos();
        let habia = quedarian.len();
        let elegido = cerrar.filter(|_| persona == DUENO);
        let elegido = elegido.and_then(|(id, cual)| Some((id, cual?)));
        let elegido = elegido.filter(|(_, cual)| quedarian.contains(cual));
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
        Debe::Entrar
    }

    fn por_que(&self, sesion: &Sesion) -> Option<Cierre> {
        match sesion.motivo {
            _ if !self.activos[sesion.persona] => None,
            Some("otro_celular") => Some(Cierre::OtroCelular),
            Some("cerrado_por_el_dueno") => Some(Cierre::Dueno),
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
    /// antes. `None` si tocó algo que `valores.md` no dice.
    fn elegir(&mut self) -> Option<(Uuid, Option<usize>)> {
        if self.azar.por_ciento(8) {
            let ninguno = Uuid::from_u128(0x404);
            return Some((self.ajeno.unwrap_or(ninguno), None));
        }
        let de_ahora = self.azar.por_ciento(60);
        let cual = self.alguna(|debe, s| debe.sirve(s) || !de_ahora)?;
        let sesion = &self.debe.sesiones[cual];
        (!self.debe.a_medias(sesion.aparato)).then_some((sesion.id, Some(sesion.aparato)))
    }

    async fn entrar(
        &mut self,
        persona: usize,
        aparato: usize,
        pin: &str,
        cerrar: Option<(Uuid, Option<usize>)>,
    ) -> Debe {
        let cerrar = cerrar.filter(|(_, cual)| *cual != Some(aparato));
        let habia = self.debe.abiertos().len();
        let cuantas = self.debe.sesiones.len();
        let mut huella = [0; 32];
        huella[..4].copy_from_slice(&self.numero.to_be_bytes());
        huella[4..12].copy_from_slice(&u64::try_from(cuantas).unwrap().to_be_bytes());
        let modelos = [None, Some("Redmi 23053RN02A"), Some("OPPO A17")];
        let modelo = self.azar.uno_de(&modelos).unwrap();
        let leido = modelo.map(|m| Modelo::leer(m).unwrap());
        let entrada = Entrada {
            quien: self.quien(persona, aparato),
            pin_hash: pin,
            huella: &huella,
            modelo: leido.as_ref(),
            cerrar: cerrar.map(|(id, _)| id),
        };
        let cierres = self.debe.bitacora.len();
        let basico = self.debe.basico;
        let debe = self.debe.entrar(persona, aparato, pin, cerrar);
        let sale = self.prueba.base.abrir_sesion(entrada).await.unwrap();
        let sale = match sale {
            Apertura::Abierta => Debe::Entrar,
            Apertura::NoEntra => Debe::NoEntrar,
            Apertura::Llena(lista) => Debe::Tope(lista),
        };
        assert_eq!(
            sale, debe,
            "al entrar {persona} en {aparato}: {:#?}",
            self.debe
        );
        match &debe {
            Debe::Entrar => {
                self.guardar(huella, persona, aparato, modelo).await;
                let cerro = self.debe.bitacora.len() > cierres;
                self.veces.entro_cerrando += u32::from(cerro);
                self.veces.entro_con_seis += u32::from(habia > 5 && !basico);
                self.veces.salio_por_el_plan += u32::from(basico && habia > 1);
                self.debe.anotar(persona, aparato, "ingreso", None);
            }
            Debe::Tope(_) if persona == DUENO => self.veces.tope_del_dueno += 1,
            Debe::Tope(_) => self.veces.tope_del_vendedor += 1,
            Debe::NoEntrar => {}
        }
        debe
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
            vencio_antes: false,
            conocido: true,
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
        self.veces.cerro += u32::from(self.debe.abierto(cual));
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

    async fn cambiar_plan(&mut self) {
        // Básico dura poco: si no, casi nunca se llena.
        self.debe.basico = !self.debe.basico && self.azar.por_ciento(40);
        let plan = if self.debe.basico {
            "basico"
        } else {
            "negocio"
        };
        let id = self.id();
        self.prueba
            .sql(&format!(
                "UPDATE bodegas SET plan = '{plan}' WHERE id = '{id}'"
            ))
            .await;
    }

    /// Un vendedor deja de estar activo, o vuelve.
    async fn activar(&mut self) {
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
        if sesion.vencio_antes {
            return;
        }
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
        let Debe::Tope(lista) = self.entrar(DUENO, aparato, &pin, cerrar).await else {
            return;
        };
        let ids: Vec<Uuid> = lista.iter().map(|c| c.id).collect();
        let elegido = self.azar.uno_de(&ids).unwrap();
        let suya = self.debe.sesiones.iter().find(|s| s.id == elegido);
        let elegido = Some((elegido, Some(suya.unwrap().aparato)));
        let segunda = self.entrar(DUENO, aparato, &pin, elegido).await;
        assert_eq!(
            segunda,
            Debe::Entrar,
            "el dueño quedó afuera: {:#?}",
            self.debe
        );
    }

    async fn vivir(&mut self) {
        self.crear().await;
        for paso in 0..OPERACIONES {
            // De a dos pasos con la misma hora.
            self.reloj = self.debe.ahora - 8 * MINUTO + paso / 2 * 1000;
            match self.azar.menor_que(100) {
                0..50 => {
                    let persona = self.azar.menor_que(PERSONAS);
                    let aparato = self.azar.menor_que(APARATOS);
                    let cerrar = if self.azar.por_ciento(25) {
                        self.elegir()
                    } else {
                        None
                    };
                    if self.azar.por_ciento(6) {
                        self.entrar(persona, aparato, "otro-hash", cerrar).await;
                    } else if persona == DUENO {
                        self.entra_el_dueno(aparato, cerrar).await;
                    } else {
                        let pin = self.debe.pines[persona].clone();
                        self.entrar(persona, aparato, &pin, cerrar).await;
                    }
                }
                50..61 => self.cerrar_celular().await,
                61..65 => self.salir().await,
                65..68 => self.cambiar_pin().await,
                68..75 => self.cambiar_plan().await,
                75..87 => self.activar().await,
                87..93 => self.envejecer().await,
                _ => self.usar().await,
            }
            self.mirar().await;
        }
        // Al final, el dueño entra desde un celular cualquiera.
        self.reloj += 60_000;
        let aparato = self.azar.menor_que(APARATOS);
        self.entra_el_dueno(aparato, None).await;
        self.mirar().await;
        self.comparar_todo().await;
    }

    /// Cada token, y la bitácora entera.
    async fn comparar_todo(&self) {
        let id = self.id();
        let motivos: Vec<String> = self
            .prueba
            .textos(&format!(
                "SELECT id || ' ' || coalesce(motivo_cierre, '-') FROM sesiones
                  WHERE bodega_id = '{id}' ORDER BY 1"
            ))
            .await;
        let mut deben: Vec<String> = Vec::new();
        for sesion in &self.debe.sesiones {
            deben.push(format!("{} {}", sesion.id, sesion.motivo.unwrap_or("-")));
            self.motivo_de(sesion).await;
            let numero = celular(&self.numero_de(sesion.persona));
            let base = &self.prueba.base;
            let pase = base.celular_conocido(&numero, &sesion.huella).await;
            let conocido = sesion.conocido && self.debe.activos[sesion.persona];
            let conocido = conocido.then(|| self.quien_es(sesion).dispositivo);
            assert_eq!(pase.unwrap(), conocido, "{sesion:?}");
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
        assert_eq!(anotado, self.debe.bitacora);
    }
}

async fn cincuenta(prueba: &Prueba, tanda: u32) {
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
            },
            reloj: ahora,
            ajeno,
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
    } = veces;
    let menos = [
        tope_del_dueno,
        tope_del_vendedor,
        entro_cerrando,
        salio_por_el_plan,
        cerro,
        cerro_sin_sesion,
        no_existe,
    ];
    assert!(menos.iter().all(|n| *n >= 10), "{menos:?}");
    assert!(entro_con_seis >= 1, "nunca hubo seis");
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
