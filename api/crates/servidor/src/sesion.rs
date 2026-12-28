//! Tokens de sesión: se crean aquí y se comprueban en cada pedido (ADR 0008).

use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;
use contratos::{CodigoError, Token};
use datos::{Cierre, Entrega, Huella, Quien};
use sha2::{Digest, Sha256};

use crate::Estado;
use crate::fallo::{Fallo, a_tiempo};

/// La sesión abierta que hace el pedido.
#[derive(Clone)]
pub(crate) struct Sesion {
    pub(crate) quien: Quien,
    pub(crate) huella: Huella,
}

/// La sesión abierta de un dueño: la piden las rutas `/v1/dueno/`. Con la de un vendedor da 403
/// `solo_dueno`: después del 400 de un pedido que no se entiende, y antes de revisar sus datos o de
/// buscar lo que pide.
pub(crate) struct Dueno(pub(crate) Quien);

/// Quién envía una venta. Solo lo pide la ruta de vender, que también acepta el token de una sesión
/// cerrada (`valores.md` de la 014, «Quién puede enviar una venta»).
pub(crate) struct Envia(pub(crate) Entrega);

/// Lo que guarda la base en lugar del token.
pub(crate) fn huella_de(token: &str) -> Huella {
    Sha256::digest(token).into()
}

pub(crate) fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// La huella del token que trae el pedido, si tiene la forma de uno.
pub(crate) fn huella_del_pedido(pedido: &Parts) -> Option<Huella> {
    let valor = pedido.headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let token = valor.strip_prefix("Bearer ")?;
    (token.len() == 64).then(|| huella_de(token))
}

/// Un token al azar y su huella.
pub(crate) fn token_nuevo() -> Result<(Token, Huella), Fallo> {
    let mut azar = [0; 32];
    getrandom::fill(&mut azar).map_err(|_| Fallo::interno("el sistema no dio bytes al azar"))?;
    let texto = hexadecimal(&azar);
    let huella = huella_de(&texto);
    Ok((Token::nuevo(texto), huella))
}

/// Lo que dijo la base del token de un pedido. Queda en el pedido: hay rutas que piden la sesión y
/// el dueño, y la base se pregunta una sola vez. Si no contestó, tampoco se la espera de nuevo.
#[derive(Clone)]
enum Vista {
    Abierta(Sesion),
    Cerrada(Option<Cierre>),
    /// La base falló, y ya se escribió en el registro.
    SinBase,
}

impl Vista {
    async fn mirar(pedido: &Parts, estado: &Estado) -> Self {
        let Some(huella) = huella_del_pedido(pedido) else {
            return Self::Cerrada(None);
        };
        // Un solo plazo para las dos consultas.
        let vista = a_tiempo(Self::consultar(huella, estado));
        vista.await.unwrap_or(Self::SinBase)
    }

    async fn consultar(huella: Huella, estado: &Estado) -> Result<Self, datos::Error> {
        Ok(match estado.base.sesion(&huella).await? {
            Some(quien) => Self::Abierta(Sesion { quien, huella }),
            None => Self::Cerrada(estado.base.por_que_se_cerro(&huella).await?),
        })
    }
}

impl Sesion {
    /// Pregunta otra vez, para quien esperó su turno: mientras tanto pudieron cerrar la sesión o, si
    /// la ruta es `del_dueno`, cambiarle el rol. Da con qué responder si ya no puede. Quien llama
    /// pone el plazo.
    pub(crate) async fn ya_no_puede(
        &self,
        estado: &Estado,
        del_dueno: bool,
    ) -> Result<Option<Fallo>, datos::Error> {
        Ok(match Vista::consultar(self.huella, estado).await? {
            Vista::Abierta(sesion) => (del_dueno && !estado.base.es_dueno(sesion.quien).await?)
                .then(|| CodigoError::SoloDueno.into()),
            Vista::Cerrada(cierre) => Some(Fallo::sesion_cerrada(cierre)),
            Vista::SinBase => Some(Fallo::ya_anotado()),
        })
    }
}

impl FromRequestParts<Estado> for Sesion {
    type Rejection = Fallo;

    async fn from_request_parts(pedido: &mut Parts, estado: &Estado) -> Result<Self, Fallo> {
        let vista = match pedido.extensions.get::<Vista>() {
            Some(vista) => vista.clone(),
            None => {
                let vista = Vista::mirar(pedido, estado).await;
                pedido.extensions.insert(vista.clone());
                vista
            }
        };
        match vista {
            Vista::Abierta(sesion) => Ok(sesion),
            Vista::Cerrada(cierre) => Err(Fallo::sesion_cerrada(cierre)),
            Vista::SinBase => Err(Fallo::ya_anotado()),
        }
    }
}

impl FromRequestParts<Estado> for Dueno {
    type Rejection = Fallo;

    async fn from_request_parts(pedido: &mut Parts, estado: &Estado) -> Result<Self, Fallo> {
        let quien = Sesion::from_request_parts(pedido, estado).await?.quien;
        // Se mira en cada pedido: el rol puede cambiar con la sesión abierta.
        if !a_tiempo(estado.base.es_dueno(quien)).await? {
            return Err(CodigoError::SoloDueno.into());
        }
        Ok(Self(quien))
    }
}

impl FromRequestParts<Estado> for Envia {
    type Rejection = Fallo;

    async fn from_request_parts(pedido: &mut Parts, estado: &Estado) -> Result<Self, Fallo> {
        // Si está abierta, anota el uso; si no, sabe qué decir.
        let no_sirve = match Sesion::from_request_parts(pedido, estado).await {
            Ok(_) => Fallo::sesion_cerrada(None),
            // La base no contestó: no se la espera de nuevo.
            Err(fallo) if fallo.interno => return Err(fallo),
            Err(fallo) => fallo,
        };
        let Some(huella) = huella_del_pedido(pedido) else {
            return Err(no_sirve);
        };
        let entrega = a_tiempo(estado.base.entrega(&huella)).await?;
        entrega.map(Self).ok_or(no_sirve)
    }
}
