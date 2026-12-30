//! Tipos de la API. De aquí salen `openapi.json` y el cliente TypeScript.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Si la base de datos contesta.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstadoBase {
    Responde,
    NoResponde,
}

/// Respuesta de `GET /v1/salud`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Salud {
    pub base: EstadoBase,
    #[schema(example = "0.1.0")]
    pub version: String,
}

mod acceso;
mod celulares;
mod clientes;
mod errores;
mod etiquetas;
mod gastos;
mod marcadas;
mod nombres;
mod pagos;
mod panel;
mod productos;
mod resumen;
mod stock;
mod suscripcion;
mod vendedores;
mod ventas;

pub use acceso::{
    Ayuda, BodegaPropia, CambioPin, Ingreso, Pin, PinConCodigo, PinCreado, Registro, Rol,
    SesionAbierta, Todas, Token,
};
pub use celulares::{CelularAbierto, CelularesAbiertos, TopeDeCelulares};
pub use clientes::{
    ChoqueCliente, Cliente, CuentaCliente, DatosCliente, DatosClienteDueno, ListaClientes,
    MovimientoDeCuenta, Saldo, TipoDeMovimiento,
};
pub use errores::{CodigoError, ErrorApi};
pub use etiquetas::{EtiquetasDeProducto, PedidoEtiquetas, TamanoEtiquetas};
pub use gastos::{
    AnularCompra, Compra, CompraAnulada, ComprasDelMes, DatosDeCompra, DatosGasto, Gasto,
    GastosDelMes, QuitarGasto, SumaDeCompras, SumaDeGastos,
};
pub use marcadas::{
    ConOtroPrecio, Contado, DatosRevision, DeOtraForma, Motivo, Revisadas, VentaMarcada,
    VentasMarcadas,
};
pub use nombres::NombreEncontrado;
pub use pagos::{AnularPago, DatosPago, MedioDeCobro, PagoGuardado};
pub use panel::{
    Activacion, AlDeshacer, BodegaConPagos, BodegaDelPanel, BuscarBodegas, CodigoDePin,
    DatosActivacion, EstadoDeBodega, Filtro, IngresoDelPanel, ListaDeBodegas, Plan, Secreto,
    SesionDelPanel,
};
pub use productos::{
    Centimos, ChoqueProducto, DatosProducto, ListaProductos, Producto, SeVendePor,
};
pub use resumen::{DiaVendido, Ganancia, MasVendido, Periodo, Resumen, ResumenDueno};
pub use stock::{
    Costo, DatosCorreccion, DatosLlegada, DatosLlegadaDueno, DatosProductoDueno, MotivoCorreccion,
    ProductoDueno,
};
pub use suscripcion::MiSuscripcion;
pub use vendedores::{
    ConfirmaConPin, DatosVendedor, EstadoDeVendedor, ListaVendedores, Vendedor, VendedorConCodigo,
};
pub use ventas::{
    AlAnular, DatosAnulacion, DatosVenta, LineaDeVenta, LineaGuardada, MedioDePago, Pago,
    SumaDelDia, VentaAnulada, VentaDeLista, VentaDetalle, VentaGuardada, VentasDelDia,
};
