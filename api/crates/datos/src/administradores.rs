//! La cuenta del administrador, sus sesiones y su bitácora (spec 020, RF-104 y RF-105; ADR 0014).
//! El servidor las usa con el rol `mb_plataforma`; crear o renovar una cuenta, solo con `mb_migra`.

use secrecy::SecretString;
use uuid::Uuid;

use crate::{Base, Huella};

/// La cuenta de un administrador. Sin `Debug`: lleva la contraseña cifrada y la sal.
pub struct Administrador {
    pub id: Uuid,
    pub usuario: String,
    pub clave_hash: String,
    /// Con la clave del servidor da la clave de los códigos.
    pub sal: [u8; 16],
}

/// Lo que guarda la orden, cuando la persona ya probó un código. Sin `Debug`, por lo mismo.
#[derive(Clone, Copy)]
pub struct NuevoAdministrador<'a> {
    pub usuario: &'a str,
    pub clave_hash: &'a str,
    pub sal: [u8; 16],
    /// El paso del código que probó: ya no sirve para entrar.
    pub paso: i64,
}

/// Quién hace un pedido del panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuienAdministra {
    pub administrador: Uuid,
}

/// Una sesión del panel recién abierta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entrado {
    /// Cuándo empezó la anterior de este administrador: milisegundos desde 1970.
    pub anterior: Option<i64>,
}

/// Si ya hay un administrador con ese usuario. Con el rol `mb_migra`.
pub async fn hay_administrador(url: &SecretString, usuario: &str) -> Result<bool, sqlx::Error> {
    let _ = (url, usuario);
    todo!("spec 020, B1")
}

/// Crea al administrador o, si ese usuario ya existe, le cambia la contraseña y la sal y cierra sus
/// sesiones. Todo o nada, y queda anotado. Con el rol `mb_migra`.
///
/// `true` si lo creó; `false` si lo renovó.
pub async fn guardar_administrador(
    url: &SecretString,
    nuevo: NuevoAdministrador<'_>,
) -> Result<bool, sqlx::Error> {
    let _ = (url, nuevo);
    todo!("spec 020, B1")
}

impl Base {
    /// La cuenta de ese usuario, si existe.
    pub async fn administrador(&self, usuario: &str) -> Result<Option<Administrador>, sqlx::Error> {
        let _ = usuario;
        todo!("spec 020, B1")
    }

    /// Gasta el código de ese `paso`, abre la sesión y lo anota; todo o nada.
    ///
    /// `None`, sin guardar nada, si ese paso o uno mayor ya se usó, o si mientras tanto la cuenta se
    /// renovó y ya no es la de `administrador`.
    pub async fn entrar_al_panel(
        &self,
        administrador: &Administrador,
        paso: i64,
        huella: &Huella,
    ) -> Result<Option<Entrado>, sqlx::Error> {
        let _ = (administrador, paso, huella);
        todo!("spec 020, B1")
    }

    /// De quién es una sesión del panel que sigue abierta, y anota su uso. `None` si se cerró, si lleva
    /// 30 minutos sin pedir nada o si empezó hace 8 horas.
    pub async fn sesion_del_panel(
        &self,
        huella: &Huella,
    ) -> Result<Option<QuienAdministra>, sqlx::Error> {
        let _ = huella;
        todo!("spec 020, B1")
    }

    /// Cierra esa sesión del panel y lo anota. Cerrarla otra vez no cambia nada.
    pub async fn salir_del_panel(&self, huella: &Huella) -> Result<(), sqlx::Error> {
        let _ = huella;
        todo!("spec 020, B1")
    }

    /// Anota que los códigos de ese administrador quedaron bloqueados: alguien sabe su contraseña.
    pub async fn anotar_codigo_bloqueado(&self, administrador: Uuid) -> Result<(), sqlx::Error> {
        let _ = administrador;
        todo!("spec 020, B1")
    }
}
