//! Topes de intentos (RF-080 a RF-082): cada PIN se cuenta antes de compararlo. Los valores son
//! los de `contrato/valores.md` de la spec 003, y los del panel, los de la 020 y la 021.

use std::sync::Arc;
use std::time::Duration;

use contratos::CodigoError;
use datos::{Administrador, Base, Conteo, Huella, Tope};
use dominio::acceso::Celular;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use tokio::task::JoinHandle;
use tokio::time::sleep;
use uuid::Uuid;

use crate::codigos::{huella_de_codigo, semilla};
use crate::conexion::Conexion;
use crate::fallo::{Fallo, a_tiempo};
use crate::filas::{Fila, con_filas};
use crate::sesion::hexadecimal;

const MINUTO: Duration = Duration::from_secs(60);
const DIA: Duration = Duration::from_secs(24 * 60 * 60);
/// Cuántas veces se prueba devolver un intento si la base falla, con un segundo entre una y otra.
const VECES: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tipo {
    Conocido,
    NumeroLargo,
    NumeroCorto,
    Ingresos,
    Registros,
    Conexion,
    ConexionDelPanel,
    CodigoLargo,
    CodigoCorto,
    CodigosDePin,
    NumerosLiberados,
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
            Tipo::Conocido | Tipo::NumeroCorto | Tipo::CodigoCorto => (5, DIA, Some(15 * MINUTO)),
            Tipo::NumeroLargo | Tipo::CodigoLargo => (10, DIA, Some(DIA)),
            Tipo::Ingresos => (30, DIA, None),
            Tipo::Registros => (10, DIA, None),
            Tipo::CodigosDePin | Tipo::NumerosLiberados => (20, DIA, None),
            Tipo::Conexion => (30, 60 * MINUTO, None),
            Tipo::ConexionDelPanel => (10, 60 * MINUTO, None),
        };
        Tope {
            clave: self.clave,
            maximo,
            ventana,
            bloqueo,
        }
    }

    /// El 429 de este tope.
    fn si_esta_lleno(&self, espera: Duration) -> Fallo {
        let codigo = match self.tipo {
            Tipo::Conocido
            | Tipo::NumeroLargo
            | Tipo::NumeroCorto
            | Tipo::CodigoLargo
            | Tipo::CodigoCorto => CodigoError::DemasiadosIntentos,
            Tipo::Ingresos => CodigoError::DemasiadosIngresos,
            Tipo::Registros => CodigoError::RegistrosFrenados,
            Tipo::CodigosDePin => CodigoError::DemasiadosCodigos,
            Tipo::NumerosLiberados => return Fallo::demasiados_numeros(espera),
            Tipo::Conexion | Tipo::ConexionDelPanel => CodigoError::ConexionFrenada,
        };
        Fallo::freno(codigo, espera)
    }
}

/// Un administrador hasta que renueva su cuenta.
fn con_su_sal(administrador: Uuid, sal: &[u8; 16]) -> String {
    format!("{administrador}|{}", hexadecimal(sal))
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
            Tipo::Ingresos => "ingresos",
            Tipo::Registros => "registros",
            Tipo::Conexion => "conexion",
            Tipo::ConexionDelPanel => "conexion_del_panel",
            Tipo::CodigoLargo => "codigo_largo",
            Tipo::CodigoCorto => "codigo_corto",
            Tipo::CodigosDePin => "codigos_de_pin",
            Tipo::NumerosLiberados => "numeros_liberados",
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

    /// Los aciertos de una persona: cada sesión que abre con su PIN.
    pub(crate) fn de_ingresos(&self, usuario: Uuid) -> Contador {
        self.contador(Tipo::Ingresos, &usuario.to_string())
    }

    pub(crate) fn de_registros(&self, conexion: &Conexion) -> Contador {
        self.contador(Tipo::Registros, conexion.texto())
    }

    pub(crate) fn de_conexion(&self, conexion: &Conexion) -> Contador {
        self.contador(Tipo::Conexion, conexion.texto())
    }

    /// Los errores al entrar al panel, aparte de los del PIN.
    pub(crate) fn de_conexion_del_panel(&self, conexion: &Conexion) -> Contador {
        self.contador(Tipo::ConexionDelPanel, conexion.texto())
    }

    /// Los códigos de un administrador. Llevan su sal: al renovar la cuenta empiezan de cero. Primero
    /// el largo, como en [`Intentos::de_numero`].
    pub(crate) fn de_codigos(&self, cuenta: &Administrador) -> [Contador; 2] {
        let de_quien = con_su_sal(cuenta.id, &cuenta.sal);
        [Tipo::CodigoLargo, Tipo::CodigoCorto].map(|tipo| self.contador(tipo, &de_quien))
    }

    /// La clave de los códigos de quien tiene esa sal.
    pub(crate) fn semilla(&self, sal: &[u8; 16]) -> [u8; 20] {
        semilla(&self.clave, sal)
    }

    /// Los códigos de PIN que crea un administrador. También llevan su sal: los de quien le robó el panel
    /// no le quitan los suyos.
    pub(crate) fn de_codigos_de_pin(&self, administrador: Uuid, sal: &[u8; 16]) -> Contador {
        self.contador(Tipo::CodigosDePin, &con_su_sal(administrador, sal))
    }

    /// Los que crea el dueño de una bodega para sus vendedores, aparte de los del administrador.
    pub(crate) fn de_codigos_de_vendedores(&self, bodega: Uuid) -> Contador {
        self.contador(Tipo::CodigosDePin, &bodega.to_string())
    }

    /// Los números que libera un administrador, aparte de sus códigos.
    pub(crate) fn de_numeros_liberados(&self, administrador: Uuid, sal: &[u8; 16]) -> Contador {
        self.contador(Tipo::NumerosLiberados, &con_su_sal(administrador, sal))
    }

    /// Los topes de una persona en ese celular, que vuelven a cero cuando crea un PIN con un código.
    pub(crate) fn topes_de(
        &self,
        celular: &Celular,
        usuario: Uuid,
        dispositivo: Uuid,
    ) -> [Huella; 4] {
        let [largo, corto] = self.de_numero(celular);
        let ingresos = self.de_ingresos(usuario);
        let conocido = self.de_conocido(usuario, dispositivo);
        [largo, corto, ingresos, conocido].map(|contador| contador.clave)
    }

    /// La huella de un código de PIN de esa persona.
    pub(crate) fn huella_de_codigo(&self, persona: Uuid, codigo: &str) -> Huella {
        huella_de_codigo(&self.clave, persona, codigo)
    }

    /// Suma uno a todos, o a ninguno si alguno está lleno: da el 429 del primero.
    /// `true` si con este empieza un bloqueo.
    pub(crate) async fn contar(&self, contadores: &[Contador]) -> Result<bool, Fallo> {
        a_tiempo(self.contar_sin_plazo(contadores)).await?
    }

    /// Como [`Intentos::contar`], para quien ya le puso plazo a todo lo que hace. Falla solo si falla la
    /// base: el 429 va adentro.
    pub(crate) async fn contar_sin_plazo(
        &self,
        contadores: &[Contador],
    ) -> Result<Result<bool, Fallo>, datos::Error> {
        let topes: Vec<Tope> = contadores.iter().map(Contador::tope).collect();
        Ok(match self.base.contar_intento(&topes).await? {
            Conteo::Contado { bloquea } => Ok(bloquea),
            Conteo::Rechazado { cual, espera } => Err(contadores[cual].si_esta_lleno(espera)),
        })
    }

    /// Quita el intento de esos contadores. Sigue aunque el pedido se corte. Las `filas` se
    /// sueltan al terminar: el siguiente ya no ve este intento.
    pub(crate) fn devolver(&self, contadores: &[Contador], filas: Vec<Fila>) -> JoinHandle<()> {
        self.quitar(contadores, false, filas)
    }

    fn quitar(&self, contadores: &[Contador], acierto: bool, filas: Vec<Fila>) -> JoinHandle<()> {
        let base = self.base.clone();
        let contadores = contadores.to_vec();
        tokio::spawn(async move {
            let mut filas = filas;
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
                if con_filas(&filas, hecho).await.is_ok() {
                    return;
                }
                // Con la base caída no se hace esperar a nadie por esto.
                filas.clear();
                sleep(Duration::from_secs(1)).await;
            }
        })
    }

    /// Cuenta en una tarea aparte. Si el pedido se corta cuando la base ya guardó pero todavía no
    /// responde, la tarea termina y suelta el [`Bloqueo`], que igual se anota.
    fn contar_aparte(
        &self,
        contadores: Vec<Contador>,
        filas: Vec<Fila>,
        celular: Celular,
        desde: Option<Uuid>,
    ) -> JoinHandle<Result<(Bloqueo, Vec<Fila>), Fallo>> {
        let intentos = self.clone();
        tokio::spawn(async move {
            let bloquea = con_filas(&filas, intentos.contar(&contadores)).await?;
            let bloqueo = Bloqueo {
                base: intentos.base,
                por_anotar: bloquea.then_some((celular, desde)),
            };
            Ok((bloqueo, filas))
        })
    }

    /// Cuenta un intento contra el PIN de `celular`, o contra su código, y solo entonces corre `comparar`. `desde`
    /// es el celular conocido, si lo es. Un fallo quiere decir que no se comparó, y nada queda
    /// contado.
    ///
    /// Con el PIN correcto se devuelven además `cupos`, que ya estaban contados. Si el pedido se
    /// corta antes de terminar de comparar, el intento queda contado.
    pub(crate) async fn probar(
        &self,
        filas: Vec<Fila>,
        (celular, desde): (&Celular, Option<Uuid>),
        contadores: &[Contador],
        cupos: &[Contador],
        comparar: impl Future<Output = Result<bool, Fallo>>,
    ) -> Result<Prueba, Fallo> {
        let (mut bloqueo, filas) = self
            .contar_aparte(contadores.to_vec(), filas, celular.clone(), desde)
            .await
            .map_err(|_| Fallo::interno("se interrumpió contar un intento"))??;
        match comparar.await {
            Ok(true) => {
                bloqueo.por_anotar = None;
                let contadores = [contadores, cupos].concat();
                Ok(Prueba::Acierto(self.quitar(&contadores, true, filas)))
            }
            Ok(false) => Ok(Prueba::Error(match bloqueo.anotar() {
                Some(anotado) => anotado
                    .await
                    .unwrap_or_else(|_| Err(Fallo::interno("se interrumpió anotar un bloqueo"))),
                None => Ok(()),
            })),
            Err(fallo) => {
                bloqueo.por_anotar = None;
                self.quitar(contadores, false, filas);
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
