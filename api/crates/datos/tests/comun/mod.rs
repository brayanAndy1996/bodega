//! Lo que comparten las pruebas de `datos` que necesitan PostgreSQL: dos bodegas inventadas,
//! los dos roles del servidor y `mb_migra`, que ve todo.
#![allow(dead_code)]

use std::time::Duration;

use datos::{Alta, Base, Huella, Quien, ResultadoAlta};
use dominio::acceso::{Celular, NombreBodega};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};
use tokio::task::JoinHandle;
use uuid::Uuid;

pub const A: Uuid = Uuid::from_u128(0xA);
pub const B: Uuid = Uuid::from_u128(0xB);
pub const DUENO_A: Uuid = Uuid::from_u128(0xA1);
pub const DUENO_B: Uuid = Uuid::from_u128(0xB1);
pub const DISPOSITIVO: Uuid = Uuid::from_u128(0xD);
pub const OTRO_DISPOSITIVO: Uuid = Uuid::from_u128(0xE);
pub const CELULAR_A: &str = "900480317";
pub const CELULAR_B: &str = "900480318";
pub const HUELLA_A: Huella = [0xA; 32];
pub const HUELLA_B: Huella = [0xB; 32];
pub const PIN_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$inventado";
pub const PIN_NUEVO: &str = "$argon2id$v=19$m=19456,t=2,p=1$otroinventado";

/// El dueño de A, desde el celular con el que se siembra su sesión.
pub const QUIEN_A: Quien = Quien {
    bodega: A,
    usuario: DUENO_A,
    dispositivo: DISPOSITIVO,
};

pub struct Prueba {
    pub base: Base,
    pub tienda: PgPool,
    pub plataforma: PgPool,
    pub admin: PgPool,
    conexion: PgConnectOptions,
}

pub fn preparar(conexion: PgConnectOptions) -> Prueba {
    let grupo = |maximo, opciones| {
        PgPoolOptions::new()
            .max_connections(maximo)
            .connect_lazy_with(opciones)
    };
    let tienda = grupo(2, conexion.clone().username("mb_tienda"));
    let plataforma = grupo(8, conexion.clone().username("mb_plataforma"));
    Prueba {
        base: Base::desde_grupos(tienda.clone(), plataforma.clone()),
        tienda,
        plataforma,
        admin: grupo(1, conexion.clone()),
        conexion,
    }
}

impl Prueba {
    pub async fn sql(&self, orden: &str) {
        sqlx::raw_sql(AssertSqlSafe(orden.to_owned()))
            .execute(&self.admin)
            .await
            .unwrap();
    }

    pub async fn texto(&self, consulta: &str) -> String {
        sqlx::query(AssertSqlSafe(consulta.to_owned()))
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }

    pub async fn textos(&self, consulta: &str) -> Vec<String> {
        sqlx::query(AssertSqlSafe(consulta.to_owned()))
            .fetch_all(&self.admin)
            .await
            .unwrap()
            .iter()
            .map(|fila| fila.get(0))
            .collect()
    }

    /// Las bodegas A y B, cada una con su dueño y una sesión.
    pub async fn sembrar(&self) {
        for (bodega, nombre, dueno, celular, huella) in [
            (A, "Bodega inventada A", DUENO_A, CELULAR_A, HUELLA_A),
            (B, "Bodega inventada B", DUENO_B, CELULAR_B, HUELLA_B),
        ] {
            sqlx::query("INSERT INTO bodegas (id, nombre) VALUES ($1, $2)")
                .bind(bodega)
                .bind(nombre)
                .execute(&self.admin)
                .await
                .unwrap();
            self.sembrar_persona(bodega, dueno, celular, "dueno").await;
            self.sembrar_sesion(bodega, dueno, DISPOSITIVO, &huella)
                .await;
        }
    }

    pub async fn sembrar_persona(&self, bodega: Uuid, id: Uuid, celular: &str, rol: &str) {
        sqlx::query(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(bodega)
        .bind(id)
        .bind(celular)
        .bind(rol)
        .bind(PIN_HASH)
        .execute(&self.admin)
        .await
        .unwrap();
    }

    pub async fn sembrar_sesion(
        &self,
        bodega: Uuid,
        usuario: Uuid,
        dispositivo: Uuid,
        huella: &Huella,
    ) {
        sqlx::query(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(bodega)
        .bind(usuario)
        .bind(dispositivo)
        .bind(&huella[..])
        .execute(&self.admin)
        .await
        .unwrap();
    }

    /// Un producto a 380 céntimos. Su código son 13 cifras con `id`, y su versión es `id`.
    pub async fn sembrar_producto(&self, bodega: Uuid, id: u128, nombre: &str, vende: &str) {
        sqlx::query(
            "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
             VALUES ($1, $2, $3, $4, 380, $5, $6)",
        )
        .bind(bodega)
        .bind(Uuid::from_u128(id))
        .bind(nombre)
        .bind(vende)
        .bind(format!("{id:013}"))
        .bind(i64::try_from(id).unwrap())
        .execute(&self.admin)
        .await
        .unwrap();
    }

    /// Todo lo guardado, como texto.
    pub async fn foto(&self) -> Vec<String> {
        self.textos(
            "SELECT 'bodegas' || t::text FROM bodegas t
             UNION ALL SELECT 'usuarios' || t::text FROM usuarios t
             UNION ALL SELECT 'sesiones' || t::text FROM sesiones t
             UNION ALL SELECT 'productos' || t::text FROM productos t
             UNION ALL SELECT 'bitacora' || t::text FROM bitacora t
             UNION ALL SELECT 'intentos' || t::text FROM intentos_ingreso t
             ORDER BY 1",
        )
        .await
    }

    /// Versión física de la fila de una sesión: cambia con cualquier escritura.
    pub async fn escritura_de(&self, huella: &Huella) -> String {
        sqlx::query("SELECT xmin::text || ' ' || usada_en::text FROM sesiones WHERE huella = $1")
            .bind(&huella[..])
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }

    /// La bitácora: `bodega|usuario|dispositivo|acción|objeto|antes|después`, con el final de
    /// cada identificador y `-` donde está vacío.
    pub async fn bitacora(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(usuario_id::text, 2),
                              coalesce(right(dispositivo::text, 1), '-'), accion,
                              coalesce(right(objeto::text, 2), '-'),
                              coalesce(antes::text, '-'), coalesce(despues::text, '-'))
               FROM bitacora ORDER BY 1",
        )
        .await
    }

    /// Primer byte, en hexadecimal, de cada sesión que cumple la condición.
    pub async fn sesiones(&self, condicion: &str) -> Vec<String> {
        self.textos(&format!(
            "SELECT encode(substr(huella, 1, 1), 'hex') FROM sesiones WHERE {condicion} ORDER BY 1"
        ))
        .await
    }

    /// Otra [`Base`] con sitio para `cuantas` transacciones de tienda abiertas a la vez.
    pub fn base_ancha(&self, cuantas: u32) -> Base {
        let tienda = PgPoolOptions::new()
            .max_connections(cuantas)
            .connect_lazy_with(self.conexion.clone().username("mb_tienda"));
        Base::desde_grupos(tienda, self.plataforma.clone())
    }

    /// Una conexión aparte, para dejar algo bloqueado mientras corre lo que se prueba.
    pub async fn directa(&self, rol: &str) -> PgConnection {
        PgConnection::connect_with(&self.conexion.clone().username(rol))
            .await
            .unwrap()
    }

    /// Vuelve cuando `tarea` terminó o cuando hay `cuantas` consultas esperando un candado.
    pub async fn hasta_que_espere<T>(&self, tarea: &JoinHandle<T>, cuantas: i64) {
        let consulta = "SELECT count(*) FROM pg_stat_activity
                         WHERE datname = current_database() AND wait_event_type = 'Lock'";
        for _ in 0..3000 {
            let esperando: i64 = sqlx::query(consulta)
                .fetch_one(&self.admin)
                .await
                .unwrap()
                .get(0);
            if tarea.is_finished() || esperando >= cuantas {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("en 30 segundos ni terminó ni se quedó esperando");
    }
}

pub fn celular(texto: &str) -> Celular {
    Celular::leer(texto).unwrap()
}

pub async fn alta(
    base: &Base,
    bodega: Uuid,
    nombre: &str,
    celular: &str,
    huella: Huella,
) -> Result<ResultadoAlta, datos::Error> {
    base.dar_de_alta(Alta {
        bodega,
        nombre: &NombreBodega::leer(nombre).unwrap(),
        celular: &Celular::leer(celular).unwrap(),
        pin_hash: PIN_HASH,
        dispositivo: DISPOSITIVO,
        huella: &huella,
    })
    .await
}

pub fn sin_permiso<T>(resultado: Result<T, sqlx::Error>) -> bool {
    matches!(resultado, Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501"))
}
