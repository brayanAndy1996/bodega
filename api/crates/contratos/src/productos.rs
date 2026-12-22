use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::CodigoError;

/// Dinero en céntimos enteros.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(value_type = i64, minimum = 0, example = 450)]
pub struct Centimos(pub i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeVendePor {
    Unidad,
    Kilo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Producto {
    pub id: Uuid,
    /// 13 u 8 cifras con su dígito de control. Si empieza en 2, lo creó la app.
    #[schema(pattern = "^([0-9]{8}|[0-9]{13})$", example = "7751271021975")]
    pub codigo: String,
    pub nombre: String,
    pub se_vende_por: SeVendePor,
    /// Por unidad o por kilo, según `se_vende_por`.
    pub precio: Centimos,
    /// Sube con cualquier cambio. De dos copias vale la mayor, y la más alta que se haya bajado
    /// va en `desde`.
    pub version: i64,
    /// Sube cada vez que alguien guarda estos datos. Se envía al editar.
    pub edicion: i32,
}

/// Cuerpo de `PUT /v1/productos/{producto_id}`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct DatosProducto {
    /// Escaneado o escrito, de 8, 12 o 13 cifras. Sin él, la app crea uno propio.
    #[schema(example = "7751271021975")]
    pub codigo: Option<String>,
    /// De 1 a 60 caracteres.
    #[schema(example = "Leche de ejemplo 400 g")]
    pub nombre: String,
    pub se_vende_por: SeVendePor,
    /// De 1 a 9 999 999.
    pub precio: Centimos,
    /// La `edicion` que se estaba viendo. Sin ella, el producto es nuevo.
    pub edicion: Option<i32>,
}

/// Respuesta de `GET /v1/productos`: lo que cambió, de lo más antiguo a lo más reciente.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ListaProductos {
    pub productos: Vec<Producto>,
    /// Falta más: hay que pedir otra vez desde la `version` del último.
    pub hay_mas: bool,
}

/// Cuerpo de los 409 de `PUT /v1/productos/{producto_id}`: un error con el producto que choca.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ChoqueProducto {
    /// `codigo_repetido` o `producto_cambiado`.
    pub codigo: CodigoError,
    /// Texto listo para mostrar.
    pub mensaje: String,
    /// El que ya tiene ese código, o este mismo producto como está ahora.
    pub producto: Producto,
}
