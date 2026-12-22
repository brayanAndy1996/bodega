//! Desde qué conexión llega un pedido, para contar sus errores (RF-082).

use std::convert::Infallible;
use std::net::{IpAddr, Ipv6Addr};

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::{Estado, Extremo};

const REENVIADO_POR: &str = "x-forwarded-for";
const PRIMEROS_64_BITS: u128 = !0 << 64;

/// La dirección como se cuenta. Sin `Debug`: no debe llegar a un registro.
pub(crate) struct Conexion(String);

impl Conexion {
    pub(crate) fn texto(&self) -> &str {
        &self.0
    }
}

/// Se busca en los bytes: lo de delante puede no ser texto.
fn ultimo_valor(linea: &[u8]) -> Option<IpAddr> {
    let ultimo = linea.rsplit(|byte| *byte == b',').next()?;
    std::str::from_utf8(ultimo).ok()?.trim().parse().ok()
}

impl FromRequestParts<Estado> for Conexion {
    type Rejection = Infallible;

    async fn from_request_parts(pedido: &mut Parts, estado: &Estado) -> Result<Self, Infallible> {
        let Some(Extremo(extremo)) = pedido.extensions.get() else {
            return Ok(Self(String::new()));
        };
        // `to_canonical` convierte la IPv4 escrita dentro de una IPv6.
        let mut direccion = extremo.to_canonical();
        if estado.proxy.map(|proxy| proxy.to_canonical()) == Some(direccion) {
            // Solo el último valor lo puso el proxy; los de delante los pudo inventar cualquiera.
            direccion = pedido
                .headers
                .get_all(REENVIADO_POR)
                .iter()
                .next_back()
                .and_then(|linea| ultimo_valor(linea.as_bytes()))
                .map_or(direccion, |cliente| cliente.to_canonical());
        }
        if let IpAddr::V6(ipv6) = direccion {
            direccion = Ipv6Addr::from_bits(ipv6.to_bits() & PRIMEROS_64_BITS).into();
        }
        Ok(Self(direccion.to_string()))
    }
}
