//! Lo que se anota de un gasto: qué se acepta (RF-044; spec 016, `valores.md`, «Anotar»).

use crate::Dinero;
use crate::acceso::limpiar_nombre;
use crate::dia::{Dia, Mes};

/// En qué se gastó: de 1 a 40 caracteres, limpio como el nombre de un producto. Sin `Debug`: puede
/// nombrar a alguien y no debe llegar a un registro.
#[derive(Clone, PartialEq, Eq)]
pub struct Concepto(String);

impl Concepto {
    pub fn leer(texto: &str) -> Option<Self> {
        limpiar_nombre(texto, 40).map(Self)
    }

    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Lo gastado, de S/ 0.01 a S/ 99 999.99.
pub fn monto_de_gasto(centimos: i64) -> Option<Dinero> {
    (1..=9_999_999)
        .contains(&centimos)
        .then(|| Dinero::centimos(centimos))
}

/// Si un gasto de `fecha` se puede anotar cuando es `hoy`: del día 1 del mes pasado a hoy («Qué
/// fechas valen»).
pub fn fecha_de_gasto_vale(fecha: Dia, hoy: Dia) -> bool {
    let Mes { anio, mes } = Mes::de(hoy);
    let pasado = if mes == 1 {
        Mes {
            anio: anio - 1,
            mes: 12,
        }
    } else {
        Mes { anio, mes: mes - 1 }
    };
    fecha <= hoy && Mes::de(fecha) >= pasado
}
