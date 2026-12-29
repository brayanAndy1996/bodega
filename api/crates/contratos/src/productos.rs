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
    /// Lo que queda: unidades, o gramos si es por kilo. Contado y bajo cero, falta registrar
    /// mercadería.
    #[schema(example = 24)]
    pub stock: i64,
    /// Si alguien ya dijo cuánto hay, al crearlo, al recibir o al corregir. Si no, `stock` solo
    /// suma lo vendido: ni 0 es «Agotado» ni bajo cero falta registrar.
    pub contado: bool,
    // Los tres de abajo, vacíos, no viajan: son miles de productos y casi ninguno los lleva.
    /// Con cuánto avisa la app: unidades, o gramos si es por kilo. Vacío, avisa al acabarse.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 1, example = 5)]
    pub minimo: Option<i64>,
    /// El último día en que sirve lo que vence primero.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-24")]
    pub vence: Option<String>,
    /// La foto que tiene ahora; se baja de `/v1/fotos/{foto_id}`. Sin foto, no viaja. Poner otra
    /// cambia el identificador: el contenido de uno nunca cambia.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foto: Option<Uuid>,
    /// Sube con cualquier cambio. De dos copias vale la mayor, y la más alta que se haya bajado
    /// va en `desde`.
    pub version: i64,
    /// Sube cada vez que alguien guarda estos datos. Se envía al editar.
    pub edicion: i32,
}

/// Cuerpo de `PUT /v1/productos/{producto_id}`. Un campo que no está aquí se rechaza: un vendedor
/// no puede enviar un costo.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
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
    /// Cuánto hay al crearlo, en unidades o gramos. Sin él, queda sin contar; 0 es que no hay. No
    /// va junto con `edicion`: después, el stock se corrige aparte.
    #[schema(minimum = 0, example = 60)]
    pub stock: Option<i64>,
    /// En unidades, hasta 99 999, o en gramos, hasta 9 999 999, según `se_vende_por`. Sin él, queda
    /// sin mínimo.
    #[schema(minimum = 1, example = 5)]
    pub minimo: Option<i64>,
    /// De 2020-01-01 a 2099-12-31. Sin él, queda sin fecha.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-24")]
    pub vence: Option<String>,
}

/// Respuesta de `GET /v1/productos`: lo que cambió, de lo más antiguo a lo más reciente.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ListaProductos {
    pub productos: Vec<Producto>,
    /// Falta más: hay que pedir otra vez desde la `version` del último.
    pub hay_mas: bool,
    /// La bodega está en «Solo ver»: no se puede empezar una venta ni anotar nada. Va en cada página.
    pub solo_ver: bool,
}

/// Cuerpo de los 409 al guardar un producto, su foto o su stock: un error con el producto que choca.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ChoqueProducto {
    /// `codigo_repetido`, `producto_cambiado`, `stock_cambiado`, `forma_cambiada`, `ya_guardado`,
    /// `foto_cambiada` o `tope_de_fotos`.
    pub codigo: CodigoError,
    /// Texto listo para mostrar.
    pub mensaje: String,
    /// El que ya tiene ese código, o este mismo producto como está ahora.
    pub producto: Producto,
}
