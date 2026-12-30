//! Gastos y compras de un mes (RF-044; S7 y S8). Solo salen por las rutas `/v1/dueno/`.

use std::fmt;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{Centimos, Producto, SeVendePor};

// Sin `Debug` en lo que lleva el concepto: puede nombrar a alguien y no debe llegar a un registro.

/// Dinero que salió y no es mercadería.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Gasto {
    pub id: Uuid,
    #[schema(example = "Luz")]
    pub concepto: String,
    pub monto: Centimos,
    /// Un día de Lima.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-15")]
    pub fecha: String,
}

/// Cuerpo de `PUT /v1/dueno/gastos/{gasto_id}`.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosGasto {
    /// De 1 a 40 caracteres.
    #[schema(example = "Luz")]
    pub concepto: String,
    /// De 1 a 9 999 999.
    pub monto: Centimos,
    /// El día del gasto: del día 1 del mes pasado a hoy.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-15")]
    pub fecha: String,
}

/// Cuerpo de `PUT /v1/dueno/gastos/{gasto_id}/anulacion`: vacío.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct QuitarGasto {}

/// Respuesta de `GET /v1/dueno/gastos`. Los quitados no salen ni suman.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct GastosDelMes {
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}$", example = "2026-12")]
    pub mes: String,
    /// El día de ahora según el servidor.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub hoy: String,
    /// El mes más cercano hacia atrás con algo en esta lista. Vacío si no hay.
    #[schema(example = "2026-11")]
    pub anterior: Option<String>,
    /// El más cercano hacia adelante. Si no hay y `mes` es de antes de este, este.
    #[schema(example = json!(null))]
    pub siguiente: Option<String>,
    /// Del mes entero, no solo de lo que va en esta respuesta.
    pub suma: SumaDeGastos,
    pub gastos: Vec<Gasto>,
    /// Falta más: hay que pedir otra vez con `despues_de` y el `id` del último.
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SumaDeGastos {
    /// Cuántos.
    #[schema(minimum = 0, example = 4)]
    pub gastos: i64,
    pub gastado: Centimos,
}

/// Una llegada que no está anulada.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Compra {
    /// El de su llegada.
    pub id: Uuid,
    pub producto_id: Uuid,
    /// El de ahora.
    #[schema(example = "Pan francés")]
    pub nombre: String,
    /// Como se contaba al llegar.
    pub se_vende_por: SeVendePor,
    /// Unidades o gramos.
    #[schema(minimum = 1, example = 50)]
    pub cantidad: i64,
    /// Lo pagado por todo. Vacío: falta completarlo.
    pub pagado: Option<Centimos>,
    #[schema(example = "Distribuidora de ejemplo")]
    pub proveedor: Option<String>,
    /// El día de Lima en que se anotó.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub dia: String,
    /// El vendedor que la anotó. Vacío: el dueño.
    #[schema(example = "María")]
    pub anoto: Option<String>,
}

// A mano: ni el proveedor ni el vendedor que la anotó deben llegar a un registro ni al mensaje de una
// prueba.
impl fmt::Debug for Compra {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Compra")
            .field("id", &self.id)
            .field("producto_id", &self.producto_id)
            .field("nombre", &self.nombre)
            .field("se_vende_por", &self.se_vende_por)
            .field("cantidad", &self.cantidad)
            .field("pagado", &self.pagado)
            .field("dia", &self.dia)
            .finish_non_exhaustive()
    }
}

/// Cuerpo de `PUT /v1/dueno/compras/{compra_id}/pagado`.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosDeCompra {
    /// Lo pagado por todo.
    pub pagado: Centimos,
    /// De 1 a 60 caracteres. Sin él, la compra queda sin proveedor.
    #[schema(example = "Distribuidora de ejemplo")]
    pub proveedor: Option<String>,
}

/// Cuerpo de `PUT /v1/dueno/compras/{compra_id}/anulacion`: vacío.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AnularCompra {}

/// Cómo quedó el producto al anular una de sus compras.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CompraAnulada {
    pub producto: Producto,
    /// Se restó del stock. Si no, alguien lo contó después o hoy se vende de otra forma.
    pub resto: bool,
}

/// Respuesta de `GET /v1/dueno/compras`. Trae también lo que anotó un vendedor, y no lo anulado.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ComprasDelMes {
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}$", example = "2026-12")]
    pub mes: String,
    /// El día de ahora según el servidor.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub hoy: String,
    /// El mes más cercano hacia atrás con algo en esta lista. Vacío si no hay.
    #[schema(example = "2026-11")]
    pub anterior: Option<String>,
    /// El más cercano hacia adelante. Si no hay y `mes` es de antes de este, este.
    #[schema(example = json!(null))]
    pub siguiente: Option<String>,
    /// Del mes entero, no solo de lo que va en esta respuesta.
    pub suma: SumaDeCompras,
    pub compras: Vec<Compra>,
    /// Falta más: hay que pedir otra vez con `despues_de` y el `id` del último.
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SumaDeCompras {
    /// Cuántas.
    #[schema(minimum = 0, example = 4)]
    pub compras: i64,
    /// De las que dicen cuánto.
    pub pagado: Centimos,
    /// Las que no lo dicen.
    #[schema(minimum = 0, example = 1)]
    pub sin_monto: i64,
}
