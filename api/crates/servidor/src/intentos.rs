//! Topes de intentos (RF-080 a RF-082): cada PIN se cuenta antes de compararlo. Los valores son
//! los de `contrato/valores.md` de la spec 003.

use std::sync::Arc;
use std::time::Duration;

use contratos::CodigoError;
use datos::{Base, Conteo, Huella, Tope};
use dominio::acceso::Celular;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use tokio::task::JoinHandle;
use tokio::time::sleep;
use uuid::Uuid;

use crate::conexion::Conexion;
use crate::fallo::{Fallo, a_tiempo};
use crate::filas::Fila;

const MINUTO: Duration = Duration::from_secs(60);
const DIA: Duration = Duration::from_secs(24 * 60 * 60);
/// Cuántas veces se prueba devolver un intento si la base falla, con un segundo entre una y otra.
const VECES: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tipo {
    Conocido,
    NumeroLargo,
    NumeroCorto,
    Registros,
    Conexion,
}

/// Dónde se cuentan los intentos de alguien: qué tope y de quién.
#[derive(Clone, Copy)]
pub(crate) struct Contador {
    tipo: Tipo,
    clave: Huella,
}

impl Contador {
    fn tope(&self) -> Tope {
        let (maximo, ventana, bloqueo) = match self.tipo {
            Tipo::Conocido | Tipo::NumeroCorto => (5, DIA, Some(15 * MINUTO)),
            Tipo::NumeroLargo => (10, DIA, Some(DIA)),
            Tipo::Registros => (10, DIA, None),
            Tipo::Conexion => (30, 60 * MINUTO, None),
        };
        Tope {
            clave: self.clave,
            maximo,
            ventana,
            bloqueo,
        }
    }

    fn si_esta_lleno(&self) -> CodigoError {
        match self.tipo {
            Tipo::Conocido | Tipo::NumeroLargo | Tipo::NumeroCorto => {
                CodigoError::DemasiadosIntentos
            }
            Tipo::Registros => CodigoError::RegistrosFrenados,
            Tipo::Conexion => CodigoError::ConexionFrenada,
        }
    }
}

/// En qué terminó un intento que se llegó a comparar.
pub(crate) enum Prueba {
    /// Es el PIN. El intento se está quitando de la cuenta.
    Acierto(JoinHandle<()>),
    /// No es el PIN y quedó contado. Lleva un fallo si había un bloqueo y no se pudo anotar.
    Error(Result<(), Fallo>),
}

#[derive(Clone)]
pub(crate) struct Intentos {
    base: Base,
    clave: Arc<SecretString>,
}

impl Intentos {
    pub(crate) fn nuevo(base: Base, clave: Arc<SecretString>) -> Self {
        Self { base, clave }
    }

    fn contador(&self, tipo: Tipo, dato: &str) -> Contador {
        let nombre = match tipo {
            Tipo::Conocido => "conocido",
            Tipo::NumeroLargo => "numero_largo",
            Tipo::NumeroCorto => "numero_corto",
            Tipo::Registros => "registros",
            Tipo::Conexion => "conexion",
        };
        // Sin la clave del servidor, quien lea la base probaría todos los números.
        let clave = Sha256::new()
            .chain_update(self.clave.expose_secret())
            .chain_update(format!("|{nombre}|{dato}"))
            .finalize()
            .into();
        Contador { tipo, clave }
    }

    pub(crate) fn de_conocido(&self, usuario: Uuid, dispositivo: Uuid) -> Contador {
        self.contador(Tipo::Conocido, &format!("{usuario}|{dispositivo}"))
    }

    /// Primero el largo: si los dos están llenos, se informa ese.
    pub(crate) fn de_numero(&self, celular: &Celular) -> [Contador; 2] {
        [Tipo::NumeroLargo, Tipo::NumeroCorto].map(|tipo| self.contador(tipo, celular.cifras()))
    }

    pub(crate) fn de_registros(&self, conexion: &Conexion) -> Contador {
        self.contador(Tipo::Registros, conexion.texto())
    }

    pub(crate) fn de_conexion(&self, conexion: &Conexion) -> Contador {
        self.contador(Tipo::Conexion, conexion.texto())
    }

    /// Suma uno a todos, o a ninguno si alguno está lleno: da el 429 del primero.
    /// `true` si con este empieza un bloqueo.
    pub(crate) async fn contar(&self, contadores: &[Contador]) -> Result<bool, Fallo> {
        let topes: Vec<Tope> = contadores.iter().map(Contador::tope).collect();
        match a_tiempo(self.base.contar_intento(&topes)).await? {
            Conteo::Contado { bloquea } => Ok(bloquea),
            Conteo::Rechazado { cual, espera } => {
                Err(Fallo::freno(contadores[cual].si_esta_lleno(), espera))
            }
        }
    }

    /// Quita el intento de esos contadores. Sigue aunque el pedido se corte.
    pub(crate) fn devolver(&self, contadores: &[Contador]) -> JoinHandle<()> {
        self.quitar(contadores, false, None)
    }

    /// `fila` se suelta al terminar: el siguiente ya no ve este intento.
    fn quitar(&self, contadores: &[Contador], acierto: bool, fila: Option<Fila>) -> JoinHandle<()> {
        let base = self.base.clone();
        let contadores = contadores.to_vec();
        tokio::spawn(async move {
            let _fila = fila;
            for _ in 0..VECES {
                let hecho = a_tiempo(async {
                    match contadores[..] {
                        // El tope de un conocido va solo, y un acierto lo deja en cero.
                        [
                            Contador {
                                tipo: Tipo::Conocido,
                                clave,
                            },
                        ] if acierto => base.olvidar_intentos(&clave).await,
                        _ => {
                            let claves: Vec<Huella> = contadores.iter().map(|c| c.clave).collect();
                            base.devolver_intento(&claves).await
                        }
                    }
                });
                if hecho.await.is_ok() {
                    return;
                }
                sleep(Duration::from_secs(1)).await;
            }
        })
    }

    /// Cuenta un intento contra el PIN de `celular` y solo entonces corre `comparar`. `desde`
    /// es el celular conocido, si lo es. Un fallo quiere decir que no se comparó, y nada queda
    /// contado.
    ///
    /// Con el PIN correcto se devuelven además `cupos`, que ya estaban contados. Si el pedido se
    /// corta antes de terminar de comparar, el intento queda contado.
    pub(crate) async fn probar(
        &self,
        fila: Fila,
        (celular, desde): (&Celular, Option<Uuid>),
        contadores: &[Contador],
        cupos: &[Contador],
        comparar: impl Future<Output = Result<bool, Fallo>>,
    ) -> Result<Prueba, Fallo> {
        let bloquea = self.contar(contadores).await?;
        let mut bloqueo = Bloqueo {
            base: self.base.clone(),
            por_anotar: bloquea.then(|| (celular.clone(), desde)),
        };
        match comparar.await {
            Ok(true) => {
                bloqueo.por_anotar = None;
                let contadores = [contadores, cupos].concat();
                Ok(Prueba::Acierto(self.quitar(&contadores, true, Some(fila))))
            }
            Ok(false) => Ok(Prueba::Error(match bloqueo.anotar() {
                Some(anotado) => anotado
                    .await
                    .unwrap_or_else(|_| Err(Fallo::interno("se interrumpió anotar un bloqueo"))),
                None => Ok(()),
            })),
            Err(fallo) => {
                bloqueo.por_anotar = None;
                self.quitar(contadores, false, Some(fila));
                Err(fallo)
            }
        }
    }
}

/// El bloqueo que empezó con un intento, si empezó. También se anota cuando el pedido se corta:
/// si no, cortar la conexión serviría para bloquear una cuenta sin dejar rastro.
struct Bloqueo {
    base: Base,
    por_anotar: Option<(Celular, Option<Uuid>)>,
}

impl Bloqueo {
    fn anotar(&mut self) -> Option<JoinHandle<Result<(), Fallo>>> {
        let (celular, desde) = self.por_anotar.take()?;
        let base = self.base.clone();
        Some(tokio::spawn(async move {
            a_tiempo(base.anotar_bloqueo(&celular, desde)).await
        }))
    }
}

impl Drop for Bloqueo {
    fn drop(&mut self) {
        self.anotar();
    }
}
