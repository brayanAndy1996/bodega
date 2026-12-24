//! Clientes de una bodega y la cuenta de cada uno (spec 010, ADR 0006 y 0007).

use std::fmt;

use dominio::acceso::Celular;
use dominio::clientes::NombreCliente;
use uuid::Uuid;

use crate::{Escritura, Lectura, Quien};

/// Cuántos movimientos lleva cada respuesta de [`Lectura::cuenta_de`].
pub const MOVIMIENTOS_POR_PAGINA: i64 = 50;

/// Fila de `clientes`.
#[derive(Clone, PartialEq, Eq)]
pub struct Cliente {
    pub id: Uuid,
    pub nombre: String,
    /// 9 cifras.
    pub celular: Option<String>,
    /// En céntimos. La mueve la base, igual que `ultima_vez`.
    pub deuda: i64,
    /// Milisegundos desde 1970.
    pub ultima_vez: Option<i64>,
    pub version: i64,
    pub edicion: i32,
}

// A mano: el nombre y el celular no deben llegar a un registro ni al mensaje de una prueba.
impl fmt::Debug for Cliente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cliente")
            .field("id", &self.id)
            .field("deuda", &self.deuda)
            .field("version", &self.version)
            .field("edicion", &self.edicion)
            .finish_non_exhaustive()
    }
}

/// Lo que una persona escribió de un cliente.
#[derive(Clone, Copy)]
pub struct DatosCliente<'a> {
    pub id: Uuid,
    pub nombre: &'a NombreCliente,
    pub celular: Option<&'a Celular>,
}

/// Qué pasó al crear o corregir. Solo con `Creado` y `Corregido` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum ClienteGuardado {
    Creado(Cliente),
    Corregido(Cliente),
    /// Ya estaba guardado así: es el mismo pedido otra vez.
    Igual(Cliente),
    /// Se quiso crear con un identificador que ya tiene otros datos. Va el de ahora.
    YaGuardado(Cliente),
    /// Se quiso corregir y la edición no es la actual. Va el de ahora.
    Cambiado(Cliente),
    /// Se quiso corregir uno que esta bodega no tiene.
    NoExiste,
}

/// Un cliente con una página de sus movimientos, del más nuevo al más antiguo.
#[derive(Debug, PartialEq, Eq)]
pub struct CuentaDeCliente {
    pub cliente: Cliente,
    pub movimientos: Vec<DeCuenta>,
    pub hay_mas: bool,
}

/// Fila de `movimientos_cuenta`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeCuenta {
    pub id: Uuid,
    pub tipo: TipoDeCuenta,
    /// Milisegundos desde 1970.
    pub hora: i64,
    /// En céntimos.
    pub cambio: i64,
    pub venta: Option<Uuid>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoDeCuenta {
    Fiado,
}

impl Lectura {
    /// Los clientes que cambiaron después de `version`, en ese orden, y si falta pedir más. Igual
    /// que [`Lectura::productos_desde`], también en el tamaño de la página.
    pub async fn clientes_desde(
        &mut self,
        _version: i64,
    ) -> Result<(Vec<Cliente>, bool), sqlx::Error> {
        todo!("spec 010")
    }

    /// La cuenta de un cliente. Con `despues_de`, los movimientos que siguen a ese.
    ///
    /// `None` si la bodega no tiene ese cliente o `despues_de` no es de su cuenta.
    pub async fn cuenta_de(
        &mut self,
        _cliente: Uuid,
        _despues_de: Option<Uuid>,
    ) -> Result<Option<CuentaDeCliente>, sqlx::Error> {
        todo!("spec 010")
    }
}

impl Escritura {
    /// Un cliente nuevo. Lo anota en la bitácora sin su nombre.
    pub async fn crear_cliente(
        &mut self,
        _quien: Quien,
        _datos: DatosCliente<'_>,
    ) -> Result<ClienteGuardado, sqlx::Error> {
        todo!("spec 010")
    }

    /// Corrige su nombre y su celular. La bitácora dice que cambió, no qué decía (RF-108).
    pub async fn corregir_cliente(
        &mut self,
        _quien: Quien,
        _datos: DatosCliente<'_>,
        _edicion: i32,
    ) -> Result<ClienteGuardado, sqlx::Error> {
        todo!("spec 010")
    }

    /// El cliente como está ahora, con lo que esta transacción ya cambió. `None` si no es de aquí.
    pub async fn cliente(&mut self, _id: Uuid) -> Result<Option<Cliente>, sqlx::Error> {
        todo!("spec 010")
    }
}
