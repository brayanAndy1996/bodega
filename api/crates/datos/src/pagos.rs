//! Pagos de lo fiado y su anulación (spec 011, ADR 0007).

use dominio::Dinero;
use dominio::ventas::Medio;
use uuid::Uuid;

use crate::{Cliente, DeCuenta, Escritura, Quien};

/// Un pago que ya se recibió.
#[derive(Clone, Copy, Debug)]
pub struct PagoDeCliente {
    /// Lo crea el celular: repetirlo no anota otro.
    pub id: Uuid,
    pub cliente: Uuid,
    pub monto: Dinero,
    /// Nunca `Fiado`.
    pub medio: Medio,
}

/// Qué pasó al anotar un pago. Solo con `Nuevo` hay cambios que confirmar. El cliente va como está
/// ahora.
#[derive(Debug, PartialEq, Eq)]
pub enum Pagado {
    Nuevo(DeCuenta, Cliente),
    /// El mismo pedido otra vez. Si alguien lo anuló en medio, sigue anulado.
    Repetido(DeCuenta, Cliente),
    /// Ese identificador ya es de otro movimiento.
    YaGuardado(Cliente),
    MayorQueLaDeuda(Cliente),
    /// La bodega no tiene ese cliente.
    NoExiste,
}

/// Qué pasó al anular un pago. Solo con `Nuevo` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum PagoAnulado {
    Nuevo(DeCuenta, Cliente),
    /// Ya estaba anulado.
    Repetido(DeCuenta, Cliente),
    /// La bodega no tiene ese pago.
    NoExiste,
}

impl Escritura {
    /// Anota el pago y, si con él deja la cuenta en cero, su redondeo (`valores.md`, «Pagar»).
    pub async fn pagar(
        &mut self,
        _quien: Quien,
        _pago: PagoDeCliente,
    ) -> Result<Pagado, sqlx::Error> {
        todo!("spec 011")
    }

    /// La deuda vuelve. El pago no se borra (`valores.md`, «Anular un pago»).
    pub async fn anular_pago(
        &mut self,
        _quien: Quien,
        _pago: Uuid,
    ) -> Result<PagoAnulado, sqlx::Error> {
        todo!("spec 011")
    }
}
