//! El código con que el dueño crea un PIN nuevo, y liberar el número de una bodega (spec 021, RF-073 y
//! RF-106; ADR 0015), con el rol `mb_plataforma`.

use dominio::celulares::Modelo;
use uuid::Uuid;

use crate::{Base, ConPagos, Huella, Quien, QuienAdministra};

/// Qué pasó al crear un código. Solo con `Guardado` se cambió algo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodigoCreado {
    /// Cuándo vence: milisegundos desde 1970.
    Guardado { vence: i64 },
    /// Nadie entra con esa bodega.
    SinDueno,
    /// No hay esa bodega.
    NoExiste,
}

/// Lo que hace falta para crear un PIN con un código. Sin `Debug`: lleva el PIN cifrado.
#[derive(Clone, Copy)]
pub struct Restablecer<'a> {
    pub quien: Quien,
    pub codigo: &'a Huella,
    pub pin_hash: &'a str,
    /// La de la sesión que se abre.
    pub sesion: &'a Huella,
    pub modelo: Option<&'a Modelo>,
    /// Los topes de la persona que vuelven a cero, como en [`crate::Tope`].
    pub topes: &'a [Huella],
}

/// Qué pasó al liberar un número.
#[derive(Clone, PartialEq, Eq)]
pub enum Liberada {
    /// Como está ahora. También si ya estaba liberada.
    Lista(ConPagos),
    /// Tiene algún pago anotado, aunque esté deshecho.
    Activada,
    /// No hay esa bodega.
    NoExiste,
}

impl Base {
    /// Guarda la huella de un código para el dueño activo de esa bodega, en lugar de la que tuviera, y
    /// lo anota. `huella` la calcula con el identificador de esa persona. No cambia nada más.
    pub async fn guardar_codigo_de_pin(
        &self,
        quien: QuienAdministra,
        bodega: Uuid,
        huella: impl FnOnce(Uuid) -> Huella,
    ) -> Result<CodigoCreado, sqlx::Error> {
        let _ = (quien, bodega, huella);
        todo!("spec 021, B1")
    }

    /// Si ese código sirve ahora para esa persona. No lo gasta: eso lo hace
    /// [`Base::crear_pin_con_codigo`], que lo mira otra vez.
    pub async fn codigo_de_pin_sirve(
        &self,
        bodega: Uuid,
        usuario: Uuid,
        codigo: &Huella,
    ) -> Result<bool, sqlx::Error> {
        let _ = (bodega, usuario, codigo);
        todo!("spec 021, B1")
    }

    /// Gasta el código, cambia el PIN, cierra las demás sesiones de la persona y abre una; todo o nada
    /// (`valores.md`, «Usar el código»).
    ///
    /// Da cuándo se creó el código, en milisegundos desde 1970. `None`, sin cambiar nada, si el código
    /// ya no sirve o la persona ya no está activa.
    pub async fn crear_pin_con_codigo(
        &self,
        restablecer: Restablecer<'_>,
    ) -> Result<Option<i64>, sqlx::Error> {
        let _ = restablecer;
        todo!("spec 021, B1")
    }

    /// Desactiva a las personas de una bodega que nunca tuvo un pago, y cierra sus sesiones. Todo o
    /// nada (`valores.md`, «Liberar»).
    pub async fn liberar_numero(
        &self,
        quien: QuienAdministra,
        bodega: Uuid,
    ) -> Result<Liberada, sqlx::Error> {
        let _ = (quien, bodega);
        todo!("spec 021, B1")
    }
}
