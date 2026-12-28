//! Lo que el administrador ve de las bodegas, y el libro que mueve su plan (spec 020, RF-070 y RF-071;
//! ADR 0014), con el rol `mb_plataforma`. Aquí no se lee nada del negocio de nadie.

use dominio::Dinero;
use dominio::celulares::Plan;
use dominio::dia::Dia;
use dominio::suscripcion::Plazo;
use uuid::Uuid;

use crate::{Base, QuienAdministra};

/// Cuántas bodegas lleva cada página.
pub const BODEGAS_POR_PAGINA: i64 = 50;

/// Cuántos pagos se ven de una bodega: los más nuevos.
pub const ACTIVACIONES_A_LA_VISTA: i64 = 24;

/// Qué bodegas se piden. Las reglas están en `valores.md`, «Buscar»; cada una dice lo mismo que
/// [`Plazo::situacion`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filtro {
    PorVencer,
    SoloVer,
    Todas,
}

/// Dónde quedó una página: lo que ordena, según el filtro, y la bodega.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lugar {
    pub orden: i64,
    pub bodega: Uuid,
}

/// Lo que se busca. Sin `Debug`: puede ser un nombre o un celular.
#[derive(Clone, Copy)]
pub struct Busqueda<'a> {
    pub filtro: Filtro,
    /// Como se escribió, de 1 a 40 letras. La base decide si es un celular o parte de un nombre.
    pub texto: Option<&'a str>,
    pub despues_de: Option<Lugar>,
}

/// Una bodega como la ve el administrador. Sin `Debug`: lleva su nombre y el celular del dueño.
#[derive(Clone, PartialEq, Eq)]
pub struct Suscrita {
    pub id: Uuid,
    pub nombre: String,
    /// El del dueño activo, si hay.
    pub celular: Option<String>,
    pub plan: Plan,
    pub plazo: Plazo,
    /// El día de Lima en que se registró.
    pub registrada: Dia,
}

/// Hasta [`BODEGAS_POR_PAGINA`] bodegas.
#[derive(Clone, PartialEq, Eq)]
pub struct Pagina {
    /// El de Lima, según la base: con él se eligieron.
    pub hoy: Dia,
    pub bodegas: Vec<Suscrita>,
    /// Vacío si no hay más.
    pub siguiente: Option<Lugar>,
}

/// Un pago anotado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PagoAnotado {
    pub id: Uuid,
    /// El día de Lima en que se anotó.
    pub dia: Dia,
    /// El usuario de quien lo anotó.
    pub administrador: String,
    pub plan: Plan,
    pub meses: u32,
    pub monto: Dinero,
    /// El primer día que ya no cubre, como en [`Plazo`].
    pub hasta: Dia,
    pub deshecho: bool,
}

/// Cómo quedaría una bodega si se deshace la última activación sin deshacer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiSeDeshace {
    pub activacion: Uuid,
    pub plan: Plan,
    pub plazo: Plazo,
}

/// Una bodega con sus pagos.
#[derive(Clone, PartialEq, Eq)]
pub struct ConPagos {
    pub hoy: Dia,
    pub bodega: Suscrita,
    pub al_deshacer: Option<SiSeDeshace>,
    /// Del más nuevo al más viejo, hasta [`ACTIVACIONES_A_LA_VISTA`].
    pub pagos: Vec<PagoAnotado>,
}

/// Lo que se activa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Activacion {
    /// Lo crea el panel: repetirlo no anota otro pago.
    pub id: Uuid,
    pub plan: Plan,
    pub meses: u32,
    pub monto: Dinero,
    /// El último día que se vio que iba a quedar cubierto.
    pub ultimo_dia: Dia,
}

/// Qué pasó al activar. Solo si es un pago nuevo se cambió algo.
#[derive(Clone, PartialEq, Eq)]
pub enum Activada {
    /// Como está ahora. También si ese mismo pago ya estaba, aunque después se haya deshecho.
    Lista(ConPagos),
    /// Ese identificador ya es de un pago con otros datos.
    YaGuardada,
    /// Quedaría pagada a más de 24 meses de hoy.
    PasaDelTope,
    /// Ya no quedaría hasta el día que se vio.
    Cambiada,
    /// No hay esa bodega.
    NoExiste,
}

/// Qué pasó al deshacer.
#[derive(Clone, PartialEq, Eq)]
pub enum Deshecha {
    /// Como está ahora. También si ya estaba deshecha.
    Lista(ConPagos),
    /// No es la última sin deshacer.
    Cambiada,
    /// La bodega no tiene esa activación.
    NoEsSuya,
    /// No hay esa bodega.
    NoExiste,
}

impl Base {
    /// Una página de bodegas (`valores.md`, «Buscar»).
    pub async fn buscar_bodegas(&self, busqueda: Busqueda<'_>) -> Result<Pagina, sqlx::Error> {
        let _ = busqueda;
        todo!("spec 020, B1")
    }

    /// Una bodega con sus pagos. `None` si no existe.
    pub async fn bodega_del_panel(&self, bodega: Uuid) -> Result<Option<ConPagos>, sqlx::Error> {
        let _ = bodega;
        todo!("spec 020, B1")
    }

    /// Anota el pago, que mueve el plan y la fecha; al quedar en Básico cierra los demás celulares, y
    /// lo anota en la bitácora. Todo o nada (`valores.md`, «Activar y deshacer»).
    pub async fn activar(
        &self,
        quien: QuienAdministra,
        bodega: Uuid,
        activacion: Activacion,
    ) -> Result<Activada, sqlx::Error> {
        let _ = (quien, bodega, activacion);
        todo!("spec 020, B1")
    }

    /// Deshace la última activación: vuelven el plan y la fecha de antes. Todo o nada.
    pub async fn deshacer(
        &self,
        quien: QuienAdministra,
        bodega: Uuid,
        activacion: Uuid,
    ) -> Result<Deshecha, sqlx::Error> {
        let _ = (quien, bodega, activacion);
        todo!("spec 020, B1")
    }
}
