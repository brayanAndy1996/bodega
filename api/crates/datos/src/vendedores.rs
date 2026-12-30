//! Los vendedores de una bodega (spec 023, RF-060 y RF-099 a RF-102; ADR 0017), con el rol
//! `mb_plataforma`. Todo toma el candado de la bodega antes de tocar otra fila.

use dominio::acceso::Celular;
use dominio::clientes::NombreCliente;
use uuid::Uuid;

use crate::{Base, Huella, Quien};

/// Cómo está el acceso de un vendedor (`valores.md`, «La lista»).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoDeVendedor {
    /// Tiene acceso y todavía no creó su PIN.
    PorEntrar,
    ConAcceso,
    /// Se lo quitó el dueño.
    SinAcceso,
    /// La bodega bajó a Básico.
    SinAccesoPorPlan,
}

/// Un vendedor. Sin `Debug`: lleva su nombre y su celular.
#[derive(Clone, PartialEq, Eq)]
pub struct Vendedor {
    pub id: Uuid,
    pub nombre: String,
    pub celular: String,
    pub estado: EstadoDeVendedor,
    /// Hasta cuándo sirve su código: milisegundos desde 1970. Vacío si no tiene uno que sirva.
    pub codigo_vence: Option<i64>,
    /// El uso más nuevo de cualquiera de sus sesiones: milisegundos desde 1970.
    pub usado: Option<i64>,
}

/// Los de una bodega. Primero los que tienen acceso, por nombre; después, los 20 últimos sin acceso.
#[derive(Clone, PartialEq, Eq)]
pub struct Vendedores {
    pub vendedores: Vec<Vendedor>,
    /// Cuántos con acceso permite el plan.
    pub tope: u32,
}

/// El dueño que pide el cambio, con su PIN ya revisado. Su sesión se mira otra vez con el candado.
#[derive(Clone, Copy)]
pub struct PideElDueno<'a> {
    pub quien: Quien,
    pub sesion: &'a Huella,
}

/// Lo que hace falta para agregar a alguien. Sin `Debug`: lleva su nombre y su celular.
#[derive(Clone, Copy)]
pub struct NuevoVendedor<'a> {
    /// Lo crea el celular: repetirlo no agrega otro.
    pub id: Uuid,
    /// Se limpia igual que el de un cliente.
    pub nombre: &'a NombreCliente,
    pub celular: &'a Celular,
}

/// Qué pasó al crear un código para un vendedor. Solo con `Listo` se guardó algo.
#[derive(Clone, PartialEq, Eq)]
pub enum ConCodigo {
    /// `vence`: milisegundos desde 1970.
    Listo { vendedor: Vendedor, vence: i64 },
    /// Quien lo pide ya no tiene su sesión, o ya no es el dueño.
    SesionCerrada,
    /// La bodega no tiene ese vendedor. También con el identificador del dueño.
    NoExiste,
    /// Al agregar: ese identificador ya es de otros datos, o de alguien sin acceso.
    YaGuardado,
    /// Plan Básico.
    SinVendedores,
    /// Ya hay tantos con acceso como permite el plan.
    Lleno,
    /// El número entra a otra cuenta.
    NumeroAjeno,
    /// La bodega está en «Solo ver», y esto daría un acceso nuevo.
    SoloVer,
}

/// Qué pasó al quitarle el acceso a un vendedor.
#[derive(Clone, PartialEq, Eq)]
pub enum SinAcceso {
    /// Como quedó. También si ya no tenía.
    Listo(Vendedor),
    /// Como en [`ConCodigo`].
    SesionCerrada,
    NoExiste,
}

impl Base {
    /// Los vendedores de una bodega, con y sin acceso.
    pub async fn vendedores(&self, bodega: Uuid) -> Result<Vendedores, sqlx::Error> {
        let _ = bodega;
        todo!("spec 023, B1")
    }

    /// Agrega un vendedor y guarda la huella de su código (`valores.md`, «Dar un código»). Repetirlo con
    /// los mismos datos cambia solo el código.
    pub async fn agregar_vendedor(
        &self,
        pide: PideElDueno<'_>,
        nuevo: NuevoVendedor<'_>,
        codigo: &Huella,
    ) -> Result<ConCodigo, sqlx::Error> {
        let _ = (pide, nuevo, codigo);
        todo!("spec 023, B1")
    }

    /// Guarda la huella de un código para ese vendedor, en lugar de la que tuviera. Si no tenía acceso, se
    /// lo devuelve.
    pub async fn dar_codigo(
        &self,
        pide: PideElDueno<'_>,
        vendedor: Uuid,
        codigo: &Huella,
    ) -> Result<ConCodigo, sqlx::Error> {
        let _ = (pide, vendedor, codigo);
        todo!("spec 023, B1")
    }

    /// Le quita el acceso, cierra sus sesiones y borra su código (`valores.md`, «Quitar»). Todo o nada.
    pub async fn quitar_vendedor(
        &self,
        pide: PideElDueno<'_>,
        vendedor: Uuid,
    ) -> Result<SinAcceso, sqlx::Error> {
        let _ = (pide, vendedor);
        todo!("spec 023, B1")
    }

    /// «Salir»: cierra todas las sesiones abiertas de ese celular en esa bodega, de quien sean, y anota
    /// una salida, la de `quien`. Sin ninguna abierta, no cambia nada.
    pub async fn salir_del_celular(&self, quien: Quien) -> Result<(), sqlx::Error> {
        let _ = quien;
        todo!("spec 023, B1")
    }
}
