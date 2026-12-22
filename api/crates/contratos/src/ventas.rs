//! Vender. Aquí no hay costos: ninguna respuesta de vender los devuelve (RF-061).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{Centimos, Producto};

/// Una línea de la venta. `modo` dice cómo se vendió; la app nueva agrega los suyos.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(tag = "modo", rename_all = "snake_case", deny_unknown_fields)]
pub enum LineaDeVenta {
    /// Por unidad: el importe es `cantidad` × `precio`.
    Unidad {
        producto_id: Uuid,
        #[schema(minimum = 1, maximum = 9999, example = 3)]
        cantidad: i64,
        /// El que se cobró por cada uno, aunque el del catálogo ya sea otro.
        precio: Centimos,
    },
}

/// Cómo pagó el cliente.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(tag = "medio", rename_all = "snake_case", deny_unknown_fields)]
pub enum Pago {
    Efectivo {
        /// Cuánto entregó. Si pagó justo, el total.
        paga_con: Centimos,
    },
    YapePlin {},
    Tarjeta {},
}

/// Cuerpo de `PUT /v1/ventas/{venta_id}`: una venta que ya ocurrió.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosVenta {
    #[schema(min_items = 1, max_items = 200)]
    pub lineas: Vec<LineaDeVenta>,
    pub pago: Pago,
    /// Lo que cobró el celular. Si no es lo que calcula el servidor, vale el del servidor y la
    /// venta queda marcada.
    pub total: Centimos,
    /// Cuándo se confirmó, según el celular: milisegundos desde 1970, en UTC.
    #[schema(
        minimum = 0,
        maximum = 253402300799999_i64,
        example = 1797954120000_i64
    )]
    pub hora: i64,
    /// Lo que marca el mismo reloj al enviar este pedido. Cambia en cada intento.
    #[schema(
        minimum = 0,
        maximum = 253402300799999_i64,
        example = 1797954120350_i64
    )]
    pub reloj: i64,
}

/// La venta ya está en el servidor.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct VentaGuardada {
    pub id: Uuid,
    /// El que vale, calculado por el servidor.
    pub total: Centimos,
    /// Los productos de la venta como están ahora, una vez cada uno, para poner al día el catálogo.
    pub productos: Vec<Producto>,
}
