//! Acceso a PostgreSQL. Todo lo que consulta la base pasa por [`Base`].

use std::str::FromStr;
use std::time::Duration;

use secrecy::{ExposeSecret, SecretString};
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{Connection, Postgres, Transaction};
use uuid::Uuid;

mod acceso;
mod administradores;
mod bitacora;
mod celulares;
mod clientes;
mod codigos_de_pin;
mod compras;
mod entregas;
mod fotos;
mod gastos;
mod hechas;
mod intentos;
mod marcadas;
mod pagos;
mod permisos;
mod productos;
mod resumen;
mod solo_ver;
mod stock;
mod suscripcion;
mod vendedores;
mod ventas;

pub use acceso::{
    Alta, Apertura, Cuenta, Entrada, Huella, NuevoPin, Persona, Quien, ResultadoAlta,
};
pub use administradores::{
    Administrador, DesdeElPanel, Entrado, NuevoAdministrador, QuienAdministra,
    guardar_administrador, hay_administrador, se_cerro_el_panel,
};
pub use bitacora::{Accion, Detalle};
pub use celulares::{Abiertos, CelularAbierto, Cerrado, Cierre};
pub use clientes::{
    Cliente, ClienteGuardado, CuentaDeCliente, DatosCliente, DeCuenta, MOVIMIENTOS_POR_PAGINA,
    TipoDeCuenta,
};
pub use codigos_de_pin::{CodigoCreado, Liberada, Restablecer, Restablecido};
pub use compras::{Completada, CompraAnulada, LoPagado};
pub use entregas::Entrega;
pub use fotos::ConFoto;
pub use gastos::{
    Anotado, CompraHecha, ComprasDelMes, DEL_MES_POR_PAGINA, Gasto, GastoNuevo, GastosDelMes,
    Quitado, SumaDeCompras, SumaDeGastos,
};
pub use hechas::{AlAnular, Anulada, DelDia, EnLista, Hecha, LineaHecha, Suma, VENTAS_POR_PAGINA};
pub use intentos::{Conteo, Tope};
pub use marcadas::{
    ConOtroPrecio, Contado, DeOtraForma, MARCADAS_POR_PAGINA, Marcada, Marcadas, PorQue, Varios,
};
pub use pagos::{Pagado, PagoAnulado, PagoDeCliente};
pub use permisos::{NoPuede, Puede, Rol, ya_no_puede};
pub use productos::{DatosProducto, Guardado, PAGINA, Producto};
pub use resumen::{DiaVendido, Ganancia, Ganancias, Gastado, MasVendido, Periodo, Resumen};
pub use solo_ver::{Suscripcion, es_solo_ver};
pub use sqlx::Error;
pub use stock::{Correccion, DeCompra, Llegada, Motivo, Movido};
pub use suscripcion::{
    ACTIVACIONES_A_LA_VISTA, Activacion, Activada, BODEGAS_POR_PAGINA, Busqueda, ConPagos,
    Deshecha, Filtro, Lugar, Pagina, PagoAnotado, SiSeDeshace, Suscrita,
};
pub use vendedores::{
    ConCodigo, ConSuPin, EstadoDeVendedor, NuevoVendedor, PideElDueno, SinAcceso, Vendedor,
    Vendedores, cambio_el_pin,
};
pub use ventas::{DeProducto, LineaVendida, Modo, Pago, Vendido, Venta};

/// Espera máxima para conseguir una conexión o saber si la base responde.
const ESPERA: Duration = Duration::from_secs(2);

/// Migraciones de la base, metidas en el binario.
pub static MIGRADOR: Migrator = sqlx::migrate!("./migrations");

/// Los dos grupos de conexiones, uno por rol. No se entregan a nadie.
#[derive(Clone)]
pub struct Base {
    tienda: PgPool,
    plataforma: PgPool,
}

/// Fila de `bodegas`.
#[derive(Debug)]
pub struct Bodega {
    pub id: Uuid,
    pub nombre: String,
    pub version: i64,
}

/// Transacción que solo ve la bodega fijada. Al soltarla se deshace.
pub struct Lectura {
    tx: Transaction<'static, Postgres>,
    bodega: Uuid,
}

/// Transacción de escritura: tiene el candado de la bodega (ADR 0007).
///
/// Sin [`Escritura::confirmar`] no se guarda nada. Lo segundo es desde cuándo la bodega está en «Solo ver»,
/// en milisegundos desde 1970; vacío si no lo está.
pub struct Escritura(Lectura, Option<i64>);

fn grupo(url: &SecretString) -> Result<PgPool, sqlx::Error> {
    let opciones = PgConnectOptions::from_str(url.expose_secret())?;
    Ok(PgPoolOptions::new()
        .acquire_timeout(ESPERA)
        // Una consulta cortada deja la conexión a medias: si no contesta a tiempo, se cierra
        // en vez de volver al grupo.
        .after_release(|conexion, _| {
            Box::pin(async move {
                let contesta = tokio::time::timeout(ESPERA, conexion.ping()).await;
                Ok(matches!(contesta, Ok(Ok(()))))
            })
        })
        .connect_lazy_with(opciones))
}

/// Aplica las migraciones que falten. Se usa con el rol `mb_migra`.
pub async fn migrar(url: &SecretString) -> Result<(), MigrateError> {
    MIGRADOR.run(&grupo(url)?).await
}

impl Base {
    /// Prepara las conexiones sin abrirlas: no falla si la base está caída.
    pub fn perezosa(tienda: &SecretString, plataforma: &SecretString) -> Result<Self, sqlx::Error> {
        Ok(Self::desde_grupos(grupo(tienda)?, grupo(plataforma)?))
    }

    /// Para las pruebas, que necesitan mirar las conexiones por dentro.
    pub fn desde_grupos(tienda: PgPool, plataforma: PgPool) -> Self {
        Self { tienda, plataforma }
    }

    /// `true` si la base contesta a los dos roles a tiempo.
    pub async fn responde(&self) -> bool {
        let consultas = async {
            tokio::try_join!(
                sqlx::query!(r#"SELECT 1 AS "uno!""#).fetch_one(&self.tienda),
                sqlx::query!(r#"SELECT 1 AS "uno!""#).fetch_one(&self.plataforma),
            )
        };
        matches!(tokio::time::timeout(ESPERA, consultas).await, Ok(Ok(_)))
    }

    /// Abre una transacción que solo ve `bodega` y no puede escribir. Todas sus consultas ven la
    /// misma foto de la base, aunque alguien guarde algo entre una y otra.
    pub async fn leer(&self, bodega: Uuid) -> Result<Lectura, sqlx::Error> {
        self.fijar(bodega, "BEGIN ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .await
    }

    async fn fijar(&self, bodega: Uuid, abrir: &'static str) -> Result<Lectura, sqlx::Error> {
        let mut tx = self.tienda.begin_with(abrir).await?;
        sqlx::query!(
            "SELECT set_config('app.bodega_id', $1, true)",
            bodega.to_string()
        )
        .fetch_one(&mut *tx)
        .await?;
        Ok(Lectura { tx, bodega })
    }

    /// Como [`Base::leer`], pero primero sube `version`, que bloquea la bodega. No mira quién escribe: es
    /// solo para vender. Lo demás empieza con [`Base::escribir_como`].
    ///
    /// Falla con `RowNotFound` si la bodega no existe.
    pub async fn escribir(&self, bodega: Uuid) -> Result<Escritura, sqlx::Error> {
        // Sin foto fija: después de esperar el candado hay que ver lo que guardó el anterior.
        let mut lectura = self.fijar(bodega, "BEGIN").await?;
        // Lo que devuelve es de después de esperar: si se activó mientras tanto, ya no está en «Solo ver».
        let solo_ver_desde = sqlx::query_scalar!(
            "UPDATE bodegas SET version = version + 1 WHERE id = $1
             RETURNING CASE WHEN solo_ver_desde <= now()
                            THEN floor(extract(epoch FROM solo_ver_desde) * 1000)::bigint END",
            bodega
        )
        .fetch_one(&mut *lectura.tx)
        .await?;
        Ok(Escritura(lectura, solo_ver_desde))
    }
}

/// Qué falló, sin los datos de la consulta: el detalle de PostgreSQL puede traer un celular.
pub fn motivo(error: &Error) -> String {
    match error {
        // Ni el mensaje ni el detalle: solo el código y el nombre de la regla.
        Error::Database(base) => format!(
            "PostgreSQL {} {}",
            base.code().unwrap_or_default(),
            base.constraint().unwrap_or_default()
        ),
        Error::Io(causa) => format!("sin conexión con la base ({:?})", causa.kind()),
        Error::PoolTimedOut => "la base no respondió a tiempo".to_owned(),
        Error::Tls(_) => "falló la conexión cifrada con la base".to_owned(),
        _ => "falló la consulta a la base".to_owned(),
    }
}

impl Lectura {
    /// La bodega fijada, o `None` si no existe.
    pub async fn bodega(&mut self) -> Result<Option<Bodega>, sqlx::Error> {
        sqlx::query_as!(
            Bodega,
            "SELECT id, nombre, version FROM bodegas WHERE id = $1",
            self.bodega
        )
        .fetch_optional(&mut *self.tx)
        .await
    }
}

impl Escritura {
    /// La bodega fijada, con lo que esta transacción ya cambió.
    pub async fn bodega(&mut self) -> Result<Option<Bodega>, sqlx::Error> {
        self.0.bodega().await
    }

    /// Guarda los cambios. Con la bodega en «Solo ver» no guarda nada y falla: se reconoce con
    /// [`es_solo_ver`].
    pub async fn confirmar(self) -> Result<(), sqlx::Error> {
        if self.esta_en_solo_ver() {
            return Err(solo_ver::no_se_guarda());
        }
        self.confirmar_aunque_solo_ver().await
    }
}
