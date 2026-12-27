//! Stock y costo. `Costo`, `pagado` y `proveedor` solo pueden salir en las rutas `/v1/dueno/`.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{Centimos, DatosProducto, Producto, SeVendePor};

/// Lo que se pagó y lo que llegó, sin dividir: el costo de cada uno sale de aquí sin perder
/// céntimos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Costo {
    #[schema(example = 1000)]
    pub pagado: Centimos,
    /// Unidades, o gramos si el producto es por kilo.
    #[schema(minimum = 1, example = 3)]
    pub cantidad: i64,
}

/// Un producto como lo ve el dueño.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ProductoDueno {
    pub producto: Producto,
    /// El que vale ahora. Sin él, todavía no se sabe.
    pub costo: Option<Costo>,
}

/// Cuerpo de `PUT /v1/dueno/productos/{producto_id}`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosProductoDueno {
    pub datos: DatosProducto,
    /// Lo que cuesta cada unidad o cada kilo. Sin él, el costo queda como estaba.
    pub costo: Option<Centimos>,
    /// El costo que se veía al escribir el nuevo, tal como llegó. Sin él, no se veía ninguno.
    /// Al editar, si ya no es el de ahora, da 409: alguien anotó una compra en medio.
    pub costo_visto: Option<Costo>,
}

/// Cuerpo de `PUT /v1/llegadas/{llegada_id}`: lo que puede anotar un vendedor.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosLlegada {
    pub producto_id: Uuid,
    /// Como lo veía quien escribió la cantidad.
    pub se_vende_por: SeVendePor,
    /// Hasta 9 999 unidades o 999 999 gramos.
    #[schema(minimum = 1, example = 50)]
    pub cantidad: i64,
    /// El precio de venta nuevo. Sin él, sigue el de ahora.
    pub precio: Option<Centimos>,
    /// Cuándo vence lo que llegó. El producto se queda con la fecha que venza primero.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-24")]
    pub vence: Option<String>,
}

/// Cuerpo de `PUT /v1/dueno/llegadas/{llegada_id}`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosLlegadaDueno {
    pub llegada: DatosLlegada,
    /// Lo pagado por todo. Sin él, el costo queda como estaba.
    pub pagado: Option<Centimos>,
    /// A quién se le compró, de 1 a 60 caracteres.
    #[schema(example = "Distribuidora de ejemplo")]
    pub proveedor: Option<String>,
}

/// Por qué se corrige el stock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MotivoCorreccion {
    Conteo,
    SeMalogro,
    SePerdio,
    UsoPropio,
    MalAnotado,
}

/// Cuerpo de `PUT /v1/correcciones/{correccion_id}`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosCorreccion {
    pub producto_id: Uuid,
    /// Como lo veía quien contó.
    pub se_vende_por: SeVendePor,
    /// El stock que mostraba la app al contar. Si ya es otro, no se guarda.
    #[schema(example = 46)]
    pub habia: i64,
    /// Lo que hay de verdad: hasta 99 999 unidades o 9 999 999 gramos.
    #[schema(minimum = 0, example = 40)]
    pub hay: i64,
    /// Sin él, es la primera vez que se cuenta. Si el producto ya estaba contado, no se guarda.
    pub motivo: Option<MotivoCorreccion>,
}
