//! Llegadas, correcciones y costo (ADR 0007). `productos.stock` y `contado` los mueve la base al
//! agregar una fila a `movimientos_stock`: aquí nunca se escriben.

use dominio::stock::{Compra, Proveedor};
use dominio::{Costo, Dinero};
use uuid::Uuid;

use crate::{Escritura, Lectura, Producto, Quien};

/// Mercadería que llega de un producto.
#[derive(Clone, Copy, Debug)]
pub struct Llegada<'a> {
    /// Lo crea el celular: repetirlo no suma otra vez.
    pub id: Uuid,
    pub producto: Uuid,
    /// Cómo se vende, según quien escribió la cantidad.
    pub por_kilo: bool,
    pub cantidad: i64,
    pub precio: Option<Dinero>,
    /// `None` si la anota un vendedor.
    pub compra: Option<DeCompra<'a>>,
}

/// Lo que solo el dueño escribe de una llegada; los dos datos son opcionales.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeCompra<'a> {
    pub pagado: Option<Costo>,
    pub proveedor: Option<&'a Proveedor>,
}

/// Alguien contó y dice cuánto hay.
#[derive(Clone, Copy, Debug)]
pub struct Correccion {
    /// Lo crea el celular: repetirlo no corrige otra vez.
    pub id: Uuid,
    pub producto: Uuid,
    pub por_kilo: bool,
    /// El stock que veía.
    pub habia: i64,
    pub hay: i64,
    pub motivo: Motivo,
}

/// Por qué se corrige. Los tres últimos los pone el servidor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motivo {
    Conteo,
    SeMalogro,
    SePerdio,
    UsoPropio,
    MalAnotado,
    /// Nadie lo había contado: quien corrige no dice por qué.
    PrimerConteo,
    /// El conteo con el que se creó el producto.
    AlCrear,
    /// Pasó de unidad a kilo, o al revés, y lo contado antes ya no sirve.
    CambioDeForma,
}

impl Motivo {
    /// Como se guarda.
    pub fn nombre(self) -> &'static str {
        match self {
            Motivo::Conteo => "conteo",
            Motivo::SeMalogro => "se_malogro",
            Motivo::SePerdio => "se_perdio",
            Motivo::UsoPropio => "uso_propio",
            Motivo::MalAnotado => "mal_anotado",
            Motivo::PrimerConteo => "primer_conteo",
            Motivo::AlCrear => "al_crear",
            Motivo::CambioDeForma => "cambio_de_forma",
        }
    }
}

/// Qué pasó al mover el stock. Solo con `Nuevo` hay cambios que confirmar.
#[derive(Debug, PartialEq, Eq)]
pub enum Movido {
    Nuevo(Producto),
    /// El mismo pedido otra vez. Va el producto de ahora.
    Repetido(Producto),
    /// Ese identificador ya se guardó, con otros datos.
    YaGuardado(Producto),
    NoExiste,
    /// Ahora se vende de la otra forma.
    FormaCambiada(Producto),
    /// Ya no hay lo que veía quien contó, o alguien lo contó antes que él.
    StockCambiado(Producto),
}

impl Lectura {
    /// Un producto con el costo que vale ahora. Solo para el dueño.
    pub async fn producto_con_costo(
        &mut self,
        _producto: Uuid,
    ) -> Result<Option<(Producto, Option<Compra>)>, sqlx::Error> {
        todo!("spec 005")
    }
}

impl Escritura {
    /// Como [`Lectura::producto_con_costo`], con lo que esta transacción ya cambió.
    pub async fn producto_con_costo(
        &mut self,
        producto: Uuid,
    ) -> Result<Option<(Producto, Option<Compra>)>, sqlx::Error> {
        self.0.producto_con_costo(producto).await
    }

    /// Suma lo que llegó y lo anota (`valores.md`, «Al recibir»).
    pub async fn recibir(
        &mut self,
        _quien: Quien,
        _llegada: Llegada<'_>,
    ) -> Result<Movido, sqlx::Error> {
        todo!("spec 005")
    }

    /// Deja el stock en lo que se contó y lo anota (`valores.md`, «Al corregir»).
    pub async fn corregir_stock(
        &mut self,
        _quien: Quien,
        _correccion: Correccion,
    ) -> Result<Movido, sqlx::Error> {
        todo!("spec 005")
    }
}
