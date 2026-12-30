//! Entrar, y celulares abiertos puestos a mano (spec 013).

use datos::{Apertura, Base, Entrada, Huella, Quien};
use dominio::celulares::Modelo;
use sqlx::Row;
use uuid::Uuid;

use super::Prueba;

/// Milisegundos: así van las horas de un celular.
pub const MINUTO: i64 = 60_000;
pub const HORA: i64 = 60 * MINUTO;
pub const DIA: i64 = 24 * HORA;

/// Entra sin decir el modelo ni pedir que se cierre ninguno, donde el tope no estorba. Da `false` si
/// la persona o el PIN no son.
pub async fn entrar(
    base: &Base,
    quien: Quien,
    pin_hash: &str,
    huella: &Huella,
) -> Result<bool, datos::Error> {
    let entrada = Entrada {
        quien,
        pin_hash,
        huella,
        modelo: None,
        cerrar: None,
        cerrar_los_demas: false,
    };
    match base.abrir_sesion(entrada).await? {
        Apertura::Abierta { cerrados } => {
            assert_eq!(cerrados, 0, "cerró celulares sin que se pidiera");
            Ok(true)
        }
        Apertura::NoEntra => Ok(false),
        Apertura::Llena(celulares) => panic!("no entró por el tope: {celulares:?}"),
    }
}

pub fn modelo(texto: &str) -> Modelo {
    Modelo::leer(texto).unwrap()
}

impl Prueba {
    /// Todos los vendedores vuelven a tener acceso, con el PIN de antes: así lo que no prueba devolverlo no
    /// depende de `Base::dar_codigo`.
    pub async fn devolver_accesos_a_mano(&self) {
        self.sql(
            "UPDATE usuarios SET activo = true, por_plan = false
              WHERE rol = 'vendedor' AND NOT activo",
        )
        .await;
    }

    /// La hora de la base, en milisegundos desde 1970.
    pub async fn ahora(&self) -> i64 {
        self.texto("SELECT floor(extract(epoch FROM now()) * 1000)::bigint::text")
            .await
            .parse()
            .unwrap()
    }

    /// Una sesión de `quien` con la huella `[n; 32]`, puesta con `mb_migra`: así lo que no prueba
    /// entrar no depende de `abrir_sesion`. Empezó hace `entro` milisegundos y se usó hace `usado`.
    /// Devuelve su identificador.
    pub async fn abrir_a_mano(
        &self,
        quien: Quien,
        n: u8,
        modelo: Option<&str>,
        entro: i64,
        usado: i64,
    ) -> Uuid {
        let ahora = self.ahora().await;
        self.abrir_en(quien, n, modelo, ahora - entro, ahora - usado)
            .await
    }

    /// Igual, con las dos horas en milisegundos desde 1970.
    pub async fn abrir_en(
        &self,
        quien: Quien,
        n: u8,
        modelo: Option<&str>,
        entro: i64,
        usado: i64,
    ) -> Uuid {
        sqlx::query(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, modelo, creada_en,
                                   usada_en)
             VALUES ($1, $2, $3, $4, $5,
                     timestamptz 'epoch' + $6 * interval '1 millisecond',
                     timestamptz 'epoch' + $7 * interval '1 millisecond')
             RETURNING id",
        )
        .bind(quien.bodega)
        .bind(quien.usuario)
        .bind(quien.dispositivo)
        .bind(vec![n; 32])
        .bind(modelo)
        .bind(entro)
        .bind(usado)
        .fetch_one(&self.admin)
        .await
        .unwrap()
        .get(0)
    }

    /// Cierra la sesión con la huella `[n; 32]`, a esa hora y por ese motivo.
    pub async fn cerrar_en(&self, n: u8, motivo: &str, en: i64) {
        let cerradas = sqlx::query(
            "UPDATE sesiones SET motivo_cierre = $2,
                    cerrada_en = timestamptz 'epoch' + $3 * interval '1 millisecond'
              WHERE huella = $1",
        )
        .bind(vec![n; 32])
        .bind(motivo)
        .bind(en)
        .execute(&self.admin)
        .await
        .unwrap();
        assert_eq!(cerradas.rows_affected(), 1, "{n}");
    }

    /// El identificador de la sesión con esa huella.
    pub async fn sesion_de(&self, huella: &Huella) -> Uuid {
        sqlx::query("SELECT id FROM sesiones WHERE huella = $1")
            .bind(&huella[..])
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }

    /// Por qué se cerró cada sesión de la bodega: `primer byte de la huella|motivo`, con `-` si
    /// sigue abierta.
    pub async fn motivos(&self, bodega: Uuid) -> Vec<String> {
        self.textos(&format!(
            "SELECT encode(substr(huella, 1, 1), 'hex') || '|' || coalesce(motivo_cierre, '-')
               FROM sesiones WHERE bodega_id = '{bodega}' ORDER BY 1"
        ))
        .await
    }
}
