//! Cuándo se hizo una venta y si todavía se podía vender (RF-087 y RF-088, ADR 0006 y 0016).
//!
//! Todas las horas son milisegundos desde 1970. El reloj de un celular no es de fiar: de él solo
//! se usa cuánto tiempo pasó entre vender y enviar.

/// Hasta cuánto pueden diferir dos relojes sin que se diga nada: 5 minutos.
pub const TOLERANCIA: i64 = 5 * 60 * 1000;

/// Hasta cuándo se aceptan las ventas hechas después de cerrarse la sesión: 3 días.
pub const PLAZO: i64 = 3 * 24 * 60 * 60 * 1000;

/// Lo que dicen los dos relojes de una venta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relojes {
    /// El del celular al confirmar y al enviar.
    pub al_vender: i64,
    pub al_enviar: i64,
    /// El del servidor al recibirla.
    pub ahora: i64,
}

/// Una sesión, de cuándo a cuándo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tramo {
    pub inicio: i64,
    /// Vacío: sigue abierta.
    pub cierre: Option<i64>,
}

/// La hora que vale para una venta, y lo que hay que decirle al dueño de ella.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Momento {
    pub hora: i64,
    /// Se aleja más de [`TOLERANCIA`] de la que marcaba el celular.
    pub corregida: bool,
    /// El cierre por el que va marcada «hecha tras un cierre».
    pub cierre: Option<i64>,
}

impl Relojes {
    /// Cuándo se vendió según el servidor: ahora, menos lo que pasó en el celular entre vender y
    /// enviar. Nunca en el futuro.
    pub fn calculada(self) -> i64 {
        let hace = self.al_enviar - self.al_vender;
        self.ahora - hace.max(0)
    }

    /// `false` si el celular iba adelantado y corrigió su hora antes de enviar.
    fn se_sabe_cuando(self) -> bool {
        self.al_enviar >= self.al_vender
    }
}

/// Sitúa una venta en la sesión en que se hizo (`valores.md` de la 014, «Qué hora vale» y «Tras un
/// cierre»). `None`: se hizo más de [`PLAZO`] después del cierre y no se acepta.
///
/// Si `al_enviar` es menor que `al_vender`, el celular iba adelantado y corrigió su hora: no se
/// sabe cuándo se hizo, así que el plazo no se mira y vale la hora en que llega.
///
/// `apartado` es cuándo se le quitó el acceso a quien la envía. Con él se marca siempre.
pub fn situar(relojes: Relojes, sesion: Tramo, apartado: Option<i64>) -> Option<Momento> {
    let calculada = relojes.calculada();
    let pasa_por = |cuanto: i64| move |cierre: &i64| calculada - cierre > cuanto;
    if relojes.se_sabe_cuando() && sesion.cierre.as_ref().is_some_and(pasa_por(PLAZO)) {
        return None;
    }
    // En este orden y no con `clamp`: el pedido puede llegar en el milisegundo en que empieza la
    // sesión, y entonces `ahora` queda antes del inicio.
    let limitar = |hora: i64| hora.max(sesion.inicio).min(relojes.ahora);
    let segun_el_servidor = limitar(calculada);
    let corregida = (relojes.al_vender - segun_el_servidor).abs() > TOLERANCIA;
    let tras_su_cierre = sesion.cierre.filter(pasa_por(TOLERANCIA));
    Some(Momento {
        // Si sale casi la del celular, vale la del celular: la otra suma lo que tardó el pedido.
        // Tras el cierre no: tiene que quedar después de él.
        hora: if corregida || tras_su_cierre.is_some() {
            segun_el_servidor
        } else {
            limitar(relojes.al_vender)
        },
        corregida,
        cierre: tras_su_cierre.or(apartado),
    })
}

/// Si una venta se hizo cuando la bodega ya estaba en «Solo ver», que empezó en `desde` (`valores.md` de
/// la 022, «Ventas que llegan»). `None`: se hizo más de [`PLAZO`] después y no se acepta.
///
/// Se suma a [`situar`] y no la cambia. Aquí también se toleran [`TOLERANCIA`], y a un celular que
/// corrigió su hora no se le mira el plazo.
pub fn en_solo_ver(relojes: Relojes, desde: i64) -> Option<bool> {
    let pasados = relojes.calculada() - desde;
    if relojes.se_sabe_cuando() && pasados > PLAZO {
        return None;
    }
    Some(pasados > TOLERANCIA)
}
