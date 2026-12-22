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
                .and_then(|linea| linea.to_str().ok()?.rsplit(',').next()?.trim().parse().ok())
                .map_or(direccion, |cliente: IpAddr| cliente.to_canonical());
        }
        if let IpAddr::V6(ipv6) = direccion {
            direccion = Ipv6Addr::from_bits(ipv6.to_bits() & PRIMEROS_64_BITS).into();
        }
        Ok(Self(direccion.to_string()))
    }
}
