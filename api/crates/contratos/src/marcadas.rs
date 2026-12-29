//! Las ventas que el dueño tiene que mirar, con su motivo (RF-091). Aquí no hay costos.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{Centimos, SeVendePor, VentaDeLista};

/// Respuesta de `GET /v1/dueno/ventas-marcadas`: primero la última que llegó.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct VentasMarcadas {
    pub ventas: Vec<VentaMarcada>,
    /// Cuántas faltan revisar en toda la bodega.
    #[schema(minimum = 0, example = 3)]
    pub nuevas: i64,
    /// Lo que se envía al revisar: hasta dónde llegan las marcadas de ahora. Sin ninguna, 0.
    #[schema(minimum = 0, example = 1284)]
    pub hasta: i64,
    /// Falta más: hay que pedir otra vez con `despues_de` y el `id` de la última.
    pub hay_mas: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct VentaMarcada {
    /// Como en la lista del día.
    pub venta: VentaDeLista,
    /// Todavía no la revisó el dueño.
    pub nueva: bool,
    /// Uno por cada marca, en el orden en que está escrito `Motivo`.
    #[schema(min_items = 1, max_items = 7)]
    pub motivos: Vec<Motivo>,
}

/// Por qué hay que mirarla. Los productos son 3 como máximo; `mas` dice cuántos no salen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "motivo", rename_all = "snake_case")]
pub enum Motivo {
    /// Se hizo después de cerrarse la sesión de ese celular, o la envió uno al que se le quitó el
    /// acceso.
    TrasUnCierre {
        /// Cuándo se cerró: milisegundos desde 1970, en UTC.
        #[schema(example = 1797940000000_i64)]
        cierre: i64,
        /// Se hizo después. Si no, se hizo antes y llegó después.
        despues: bool,
    },
    /// La hora del celular estaba mal.
    HoraCorregida {
        /// La que marcaba: milisegundos desde 1970, en UTC.
        #[schema(example = 1861026120000_i64)]
        hora_celular: i64,
    },
    /// El celular cobró otro total. Vale el del servidor.
    TotalDistinto { declarado: Centimos },
    /// Se cobró un precio que no era el de la lista.
    PrecioDistinto {
        productos: Vec<ConOtroPrecio>,
        #[schema(minimum = 0, example = 0)]
        mas: i64,
    },
    /// Se vendió de una forma cuando ya se vendía de la otra: no se restó del stock.
    FormaCambiada {
        productos: Vec<DeOtraForma>,
        #[schema(minimum = 0, example = 0)]
        mas: i64,
    },
    /// Se hizo antes de contar el producto y llegó después: se restó de lo contado.
    LlegoTrasContar {
        productos: Vec<Contado>,
        #[schema(minimum = 0, example = 0)]
        mas: i64,
    },
    /// Se hizo cuando la bodega ya estaba en «Solo ver».
    EnSoloVer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ConOtroPrecio {
    pub nombre: String,
    pub se_vende_por: SeVendePor,
    pub cobrado: Centimos,
    /// El de la lista cuando llegó la venta.
    pub catalogo: Centimos,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DeOtraForma {
    pub nombre: String,
    /// Como se vendió esa vez, no como se vende ahora.
    pub se_vendio_por: SeVendePor,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Contado {
    pub nombre: String,
    pub se_vende_por: SeVendePor,
    /// Lo que restó la venta: unidades o gramos.
    #[schema(minimum = 1, example = 2)]
    pub cantidad: i64,
}

/// Cuerpo de `PUT /v1/dueno/ventas-marcadas/revision`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosRevision {
    /// El `hasta` de la lista que vio. Una que llegó después sigue sin revisar.
    #[schema(minimum = 0, example = 1284)]
    pub hasta: i64,
}

/// Ya están revisadas.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Revisadas {
    /// Cuántas faltan revisar todavía.
    #[schema(minimum = 0, example = 0)]
    pub nuevas: i64,
}
