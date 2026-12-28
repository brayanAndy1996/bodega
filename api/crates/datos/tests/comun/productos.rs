//! Guardar y bajar productos en las pruebas: lo que escribe una persona y cómo tiene que quedar.

use datos::{Base, DatosProducto, Guardado, Producto, Quien};
use dominio::Costo;
use dominio::productos::{Codigo, NombreProducto, precio_de_venta};
use dominio::stock::Compra;
use uuid::Uuid;

/// Lo que escribe una persona. El código va como se escanea o se escribe.
#[derive(Clone, Copy, Debug)]
pub struct Pedido {
    pub id: u128,
    pub codigo: Option<&'static str>,
    pub nombre: &'static str,
    pub por_kilo: bool,
    pub precio: i64,
    pub edicion: Option<i32>,
    pub stock: Option<i64>,
    /// Lo que cuesta uno, o un kilo. Solo lo envía el dueño.
    pub costo: Option<i64>,
    /// `(pagado, cantidad)` del que se veía al escribir `costo`.
    pub costo_visto: Option<(i64, i64)>,
}

pub const LECHE: Pedido = Pedido {
    id: 0x11,
    codigo: Some("7751271021975"),
    nombre: "Leche Gloria 400 g",
    por_kilo: false,
    precio: 450,
    edicion: None,
    stock: None,
    costo: None,
    costo_visto: None,
};

/// Sin código: la app le pone uno.
pub const PAN: Pedido = Pedido {
    id: 0x22,
    codigo: None,
    nombre: "Pan francés",
    por_kilo: false,
    precio: 30,
    edicion: None,
    stock: None,
    costo: None,
    costo_visto: None,
};

pub const PINA: Pedido = Pedido {
    id: 0x33,
    codigo: Some("036000291452"),
    nombre: "Piña en almíbar",
    por_kilo: false,
    precio: 980,
    edicion: None,
    stock: None,
    costo: None,
    costo_visto: None,
};

/// Cómo tiene que quedar `pedido` si nadie lo ha contado.
pub fn queda(pedido: Pedido, codigo: &str, version: i64, edicion: i32) -> Producto {
    Producto {
        id: Uuid::from_u128(pedido.id),
        codigo: codigo.to_owned(),
        nombre: pedido.nombre.to_owned(),
        por_kilo: pedido.por_kilo,
        precio: pedido.precio,
        stock: 0,
        contado: false,
        minimo: None,
        vence: None,
        foto: None,
        version,
        edicion,
    }
}

/// Como el servidor: una escritura por pedido, que solo se confirma si cambió algo.
pub async fn intentar(base: &Base, quien: Quien, pedido: Pedido) -> Result<Guardado, datos::Error> {
    let codigo = pedido.codigo.map(|texto| Codigo::leer(texto).unwrap());
    let nombre = NombreProducto::leer(pedido.nombre).unwrap();
    let datos = DatosProducto {
        id: Uuid::from_u128(pedido.id),
        codigo: codigo.as_ref(),
        nombre: &nombre,
        por_kilo: pedido.por_kilo,
        precio: precio_de_venta(pedido.precio).unwrap(),
        edicion: pedido.edicion,
        stock: pedido.stock,
        minimo: None,
        vence: None,
        costo: pedido.costo.map(Costo::centimos),
        costo_visto: pedido.costo_visto.map(|(pagado, cantidad)| Compra {
            pagado: Costo::centimos(pagado),
            cantidad,
        }),
    };
    let mut escritura = base.escribir(quien.bodega).await?;
    let guardado = escritura.guardar_producto(quien, datos).await?;
    if matches!(guardado, Guardado::Creado(_) | Guardado::Editado(_)) {
        escritura.confirmar().await?;
    }
    Ok(guardado)
}

pub async fn guardar(base: &Base, quien: Quien, pedido: Pedido) -> Guardado {
    intentar(base, quien, pedido).await.unwrap()
}

pub async fn creado(base: &Base, quien: Quien, pedido: Pedido) -> Producto {
    match guardar(base, quien, pedido).await {
        Guardado::Creado(producto) => producto,
        otro => panic!("no se creó {}: {otro:?}", pedido.nombre),
    }
}

/// Lo que responde `productos_desde` a la bodega `bodega`.
pub async fn bajar(base: &Base, bodega: Uuid, desde: i64) -> (Vec<Producto>, bool) {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura.productos_desde(desde).await.unwrap()
}
