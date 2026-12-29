//! El plan de la bodega fijada, y si está en «Solo ver» (spec 022, RF-004 y RF-005; ADR 0016), con el rol
//! `mb_tienda`. Lo que hace el administrador está en `suscripcion.rs`.

use dominio::celulares::Plan;
use dominio::dia::Dia;
use dominio::suscripcion::Plazo;

use crate::{Escritura, Lectura};

/// La bodega está en «Solo ver»: no se guardó nada. Va dentro de un [`crate::Error`]; se reconoce con
/// [`es_solo_ver`].
#[derive(Debug)]
struct EnSoloVer;

impl std::fmt::Display for EnSoloVer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("la bodega está en «Solo ver»")
    }
}

impl std::error::Error for EnSoloVer {}

/// Si algo no se guardó porque la bodega está en «Solo ver». No es una falla.
pub fn es_solo_ver(error: &crate::Error) -> bool {
    matches!(error, sqlx::Error::Decode(causa) if causa.is::<EnSoloVer>())
}

/// El plan de una bodega y hasta cuándo está cubierta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suscripcion {
    /// El de Lima, según la base.
    pub hoy: Dia,
    pub plan: Plan,
    pub plazo: Plazo,
    /// El administrador movió el plan hoy, y hay un pago que vale.
    pub cambio_hoy: bool,
}

impl Lectura {
    /// Si la bodega está ahora en «Solo ver», según el reloj de la base.
    pub async fn esta_en_solo_ver(&mut self) -> Result<bool, sqlx::Error> {
        todo!("spec 022, B1")
    }

    /// El plan de la bodega, como lo ve su dueño.
    pub async fn suscripcion(&mut self) -> Result<Suscripcion, sqlx::Error> {
        todo!("spec 022, B1")
    }
}

impl Escritura {
    /// Si la bodega estaba en «Solo ver» al tomar el candado. Es para lo que hace algo fuera de la base
    /// antes de [`Escritura::confirmar`], como escribir una foto en el disco.
    pub fn esta_en_solo_ver(&self) -> bool {
        todo!("spec 022, B1")
    }

    /// Guarda los cambios aunque la bodega esté en «Solo ver». La usan solo vender, que tiene su regla, y
    /// «Ya revisé».
    pub async fn confirmar_aunque_solo_ver(self) -> Result<(), sqlx::Error> {
        self.0.tx.commit().await
    }
}
