//! Clientes a los que se les fía. Su nombre y su celular son datos personales: aquí nada que los
//! lleve se puede imprimir entero.

use std::fmt;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::CodigoError;

/// Céntimos con signo. En una deuda, bajo cero es saldo a favor del cliente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(value_type = i64, example = 2950)]
pub struct Saldo(pub i64);

/// Un cliente y cuánto debe.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Cliente {
    pub id: Uuid,
    #[schema(example = "Cliente de ejemplo")]
    pub nombre: String,
    /// 9 cifras que empiezan en 9.
    #[schema(pattern = "^9[0-9]{8}$", example = json!(null))]
    pub celular: Option<String>,
    pub deuda: Saldo,
    /// La hora de su movimiento más nuevo: milisegundos desde 1970, en UTC. Vacío si no tiene.
    #[schema(example = 1797954120000_i64)]
    pub ultima_vez: Option<i64>,
    /// Sube con cualquier cambio. De dos copias vale la mayor, y la más alta que se haya bajado
    /// va en `desde`.
    pub version: i64,
    /// Sube cada vez que alguien corrige sus datos. Se envía al corregirlos.
    pub edicion: i32,
}

/// Respuesta de `GET /v1/clientes`: lo que cambió, de lo más antiguo a lo más reciente.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ListaClientes {
    pub clientes: Vec<Cliente>,
    /// Falta más: hay que pedir otra vez desde la `version` del último.
    pub hay_mas: bool,
}

/// Cuerpo de `PUT /v1/clientes/{cliente_id}`: un cliente nuevo.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosCliente {
    /// De 1 a 40 caracteres.
    #[schema(example = "Cliente de ejemplo")]
    pub nombre: String,
    /// Un celular peruano, o nada.
    #[schema(example = json!(null))]
    pub celular: Option<String>,
}

/// Cuerpo de `PUT /v1/dueno/clientes/{cliente_id}`: los datos corregidos de uno que ya existe.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DatosClienteDueno {
    /// De 1 a 40 caracteres.
    #[schema(example = "Cliente de ejemplo")]
    pub nombre: String,
    /// Sin él, se queda sin celular.
    #[schema(example = json!(null))]
    pub celular: Option<String>,
    /// La `edicion` que se estaba viendo.
    pub edicion: i32,
}

/// Cuerpo de los 409 al guardar un cliente: un error con el cliente como está ahora.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ChoqueCliente {
    /// `cliente_ya_guardado` o `cliente_cambiado`.
    pub codigo: CodigoError,
    /// Texto listo para mostrar. No lleva el nombre.
    pub mensaje: String,
    pub cliente: Cliente,
}

/// Respuesta de `GET /v1/clientes/{cliente_id}/cuenta`: el cliente como está ahora y sus
/// movimientos, del más nuevo al más antiguo.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CuentaCliente {
    pub cliente: Cliente,
    pub movimientos: Vec<MovimientoDeCuenta>,
    /// Falta más: hay que pedir otra vez con `despues_de` y el `id` del último.
    pub hay_mas: bool,
}

/// Algo que cambió la deuda. No dice quién lo anotó: eso lo ve solo el dueño.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct MovimientoDeCuenta {
    pub id: Uuid,
    pub tipo: TipoDeMovimiento,
    /// La que vale: milisegundos desde 1970, en UTC.
    #[schema(example = 1797954120000_i64)]
    pub hora: i64,
    /// Lo que subió la deuda, o lo que bajó si es menor que cero.
    pub cambio: Saldo,
    /// La venta que se fió. Vacío en lo que no es una venta.
    pub venta_id: Option<Uuid>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TipoDeMovimiento {
    Fiado,
}

// A mano: el nombre y el celular no deben llegar a un registro ni al mensaje de una prueba.
impl fmt::Debug for Cliente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cliente")
            .field("id", &self.id)
            .field("deuda", &self.deuda.0)
            .field("version", &self.version)
            .field("edicion", &self.edicion)
            .finish_non_exhaustive()
    }
}
