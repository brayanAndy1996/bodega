//! Vender. Aquí no hay costos: ninguna respuesta de vender los devuelve (RF-061).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{Centimos, Cliente, Producto};

/// Una línea de la venta. `modo` dice cómo se vendió. Dos pesadas del mismo producto son dos líneas.
///
/// Solo viaja lo que pasó en el mostrador. Lo que se calcula (el importe de un peso, los gramos de
/// un monto) lo hace el servidor con las mismas reglas que la app.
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
    /// Por peso: el importe es `gramos` × `precio` ÷ 1000, redondeado al céntimo.
    Peso {
        producto_id: Uuid,
        #[schema(minimum = 1, maximum = 999999, example = 677)]
        gramos: i64,
        /// El que se cobró por el kilo.
        precio: Centimos,
    },
    /// Por monto, «dame 2 soles de papa»: el importe es `monto` y los gramos salen de `precio`.
    Monto {
        producto_id: Uuid,
        /// Lo que pidió el cliente: hasta S/ 99 999.99.
        monto: Centimos,
        /// El que se cobró por el kilo.
        precio: Centimos,
    },
    /// «Otro monto»: un importe sin producto. No mueve stock ni tiene costo.
    Otro {
        /// Hasta S/ 99 999.99.
        monto: Centimos,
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
    /// No pagó: la venta se anota en su cuenta. No se redondea.
    Fiado {
        /// Solo su identificador: su nombre no viaja con la venta.
        cliente_id: Uuid,
    },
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
    /// Vacío si todo fue «Otro monto».
    pub productos: Vec<Producto>,
    /// A quién se le fió, con su deuda de ahora. Solo va en un fiado: lo demás responde como antes.
    /// Con una sesión cerrada no va, y `productos` llega vacío: entrega lo suyo y no recibe nada.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub cliente: Option<Cliente>,
}

/// Con qué se pagó, sin los montos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MedioDePago {
    Efectivo,
    YapePlin,
    Tarjeta,
    Fiado,
}

/// Respuesta de `GET /v1/ventas`: las ventas de un día de Lima, de la más nueva a la más antigua.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct VentasDelDia {
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub dia: String,
    /// El día de ahora según el servidor.
    #[schema(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", example = "2026-12-22")]
    pub hoy: String,
    /// El día con ventas más cercano hacia atrás. Vacío si no hay.
    #[schema(example = "2026-12-20")]
    pub anterior: Option<String>,
    /// El más cercano hacia adelante. Si no hay y `dia` es de antes de hoy, hoy.
    #[schema(example = json!(null))]
    pub siguiente: Option<String>,
    /// Del día entero, no solo de lo que va en esta respuesta.
    pub suma: SumaDelDia,
    pub ventas: Vec<VentaDeLista>,
    /// Falta más: hay que pedir otra vez con `despues_de` y el `id` de la última.
    pub hay_mas: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SumaDelDia {
    /// Cuántas valen, sin las anuladas, y cuánto se cobró por ellas.
    #[schema(minimum = 0, example = 42)]
    pub ventas: i64,
    pub vendido: Centimos,
    /// Cuántas se anularon, y cuánto se había cobrado por ellas.
    #[schema(minimum = 0, example = 1)]
    pub anuladas: i64,
    pub anulado: Centimos,
}

/// Una venta en la lista. No dice quién la hizo: eso lo ve solo el dueño.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct VentaDeLista {
    pub id: Uuid,
    /// La que vale: milisegundos desde 1970, en UTC.
    #[schema(example = 1797954120000_i64)]
    pub hora: i64,
    /// El nombre de su primera línea.
    #[schema(example = "Leche de ejemplo 400 g")]
    pub primero: String,
    /// Cuántas líneas tiene.
    #[schema(minimum = 1, maximum = 200, example = 3)]
    pub lineas: i64,
    pub medio: MedioDePago,
    pub total: Centimos,
    pub anulada: bool,
}

/// Una venta con sus líneas, en el orden en que se vendieron.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct VentaDetalle {
    pub id: Uuid,
    #[schema(example = 1797954120000_i64)]
    pub hora: i64,
    pub lineas: Vec<LineaGuardada>,
    pub pago: Pago,
    pub monto_exacto: Centimos,
    pub redondeo: Centimos,
    /// Lo que se cobró, y lo que hay que devolver si se anula. En un fiado, lo que se le anotó.
    pub total: Centimos,
    /// Cuándo se anuló, según el servidor. Vacío: la venta vale.
    #[schema(example = json!(null))]
    pub anulada: Option<i64>,
}

/// Una línea como quedó guardada, con los nombres y precios de ese momento.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "modo", rename_all = "snake_case")]
pub enum LineaGuardada {
    Unidad {
        nombre: String,
        cantidad: i64,
        precio: Centimos,
        importe: Centimos,
        al_anular: AlAnular,
    },
    Peso {
        nombre: String,
        gramos: i64,
        precio: Centimos,
        importe: Centimos,
        al_anular: AlAnular,
    },
    Monto {
        nombre: String,
        gramos: i64,
        precio: Centimos,
        importe: Centimos,
        al_anular: AlAnular,
    },
    /// «Otro monto»: no movió stock, así que nada vuelve.
    Otro { importe: Centimos },
}

/// Qué pasa con el stock de una línea si se anula la venta; o qué pasó, si ya se anuló.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AlAnular {
    Vuelve,
    /// Vuelve, pero alguien contó el producto después de la venta: hay que revisar cuánto queda.
    VuelveYSeConto,
    /// No movió stock, o el producto ya se vende de otra forma.
    NoVuelve,
}

/// Cuerpo de `PUT /v1/ventas/{venta_id}/anulacion`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosAnulacion {
    /// Lo que marca el celular al anular: milisegundos desde 1970, en UTC. Solo se guarda; la hora
    /// que vale es la del servidor.
    #[schema(
        minimum = 0,
        maximum = 253402300799999_i64,
        example = 1797957720000_i64
    )]
    pub hora: i64,
}

/// La venta ya está anulada.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VentaAnulada {
    pub venta: VentaDetalle,
    /// Los productos de la venta como están ahora, una vez cada uno, para poner al día el catálogo.
    pub productos: Vec<Producto>,
    /// A quién se le había fiado, con su deuda de ahora. Solo va en un fiado.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub cliente: Option<Cliente>,
}
