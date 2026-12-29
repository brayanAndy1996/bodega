//! Montaje de las pruebas del PIN olvidado (spec 021): los errores, crear y usar un código, liberar un
//! número y entrar cerrando los demás.
//!
//! Las 24 horas no se esperan: se mueve la hora guardada ([`Prueba::creado_hace`]).

use axum::Router;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::panel::{Sembrada, bodega_id, celular_de, inventada, ruta_bodega};
use super::{CLAVE, Fallo, Mandado, PIN, Prueba, Respuesta, aparato, con, esperan, pedir};

pub const OLVIDADO: &str = "/v1/pin/olvidado";
pub const AYUDA: &str = "/v1/ayuda";

/// El PIN que se crea con el código, y otro más.
pub const PIN_NUEVO: &str = "702945";
pub const OTRO_PIN: &str = "702946";
/// Doce cifras que no son el código de nadie, salvo que la prueba lo ponga.
pub const CODIGO: &str = "123456789012";

/// Copiado de `contrato/valores.md`.
pub const CODIGO_DE_PIN_ERRADO: Fallo = (
    401,
    r#"{"codigo":"codigo_de_pin_errado","mensaje":"Ese código no sirve: está mal escrito, venció o ya se usó. Si ya creaste tu PIN nuevo, entra con él."}"#,
);

pub const UN_DIA_EN_MS: i64 = 24 * 60 * 60 * 1_000;

/// Dónde se crea el código de la bodega `n`, y dónde se libera su número.
pub fn ruta_codigos(n: u32) -> String {
    format!("{}/codigos-de-pin", ruta_bodega(n))
}

pub fn ruta_liberacion(n: u32) -> String {
    format!("{}/liberacion", ruta_bodega(n))
}

/// Como lo manda el panel: sin cuerpo.
pub async fn crear_codigo(app: &Router, admin: &str, n: u32) -> Respuesta {
    pedir(app, "POST", &ruta_codigos(n), Some(admin), None).await
}

/// Las 12 cifras de una respuesta buena.
#[track_caller]
pub fn las_cifras(respuesta: &Respuesta) -> String {
    respuesta.json(201)["codigo"].as_str().unwrap().to_owned()
}

pub async fn liberar(app: &Router, admin: &str, n: u32) -> Respuesta {
    pedir(app, "PUT", &ruta_liberacion(n), Some(admin), None).await
}

/// El cuerpo de `POST /v1/pin/olvidado`, desde el celular número `a`.
pub fn con_codigo(celular: &str, codigo: &str, nuevo: &str, a: u32) -> Value {
    json!({ "celular": celular, "codigo": codigo, "nuevo": nuevo, "dispositivo": aparato(a) })
}

pub async fn usar(app: &Router, cuerpo: Value) -> Respuesta {
    pedir(app, "POST", OLVIDADO, None, Some(cuerpo)).await
}

/// Entra con ese PIN desde el celular número `a`, con esos campos de más.
pub async fn entrar_con(
    app: &Router,
    (celular, pin): (&str, &str),
    a: u32,
    extra: Value,
) -> Respuesta {
    let mut cuerpo = json!({ "celular": celular, "pin": pin, "dispositivo": aparato(a) });
    for (campo, valor) in extra.as_object().unwrap() {
        cuerpo[campo] = valor.clone();
    }
    pedir(app, "POST", "/v1/sesiones", None, Some(cuerpo)).await
}

/// El dueño entra con [`PIN`] y cierra los demás.
pub async fn entrar_cerrando(app: &Router, celular: &str, a: u32) -> Respuesta {
    let extra = json!({ "cerrar_los_demas": true });
    entrar_con(app, (celular, PIN), a, extra).await
}

/// Para tomar candados: `prueba.admin` tiene una sola conexión, y con ella se mira quién espera.
pub async fn fuera(prueba: &Prueba) -> PgPool {
    PgPool::connect(&prueba.url("mb_migra")).await.unwrap()
}

impl Prueba {
    /// La bodega `n`, en Negocio, con su dueño, cuyo celular es [`celular_de`] y cuyo PIN es [`PIN`].
    pub async fn con_dueno(&self, n: u32) {
        self.sembrar(&inventada(n)).await;
    }

    pub async fn con_dueno_en_basico(&self, n: u32) {
        let basico = Sembrada {
            plan: "basico",
            ..inventada(n)
        };
        self.sembrar(&basico).await;
    }

    /// Le pone ese código a la persona activa de ese celular, como lo guardaría el servidor
    /// (`valores.md`, «El código»), en lugar del que tuviera.
    pub async fn codigo_puesto(&self, celular: &str, codigo: &str) {
        self.sql(&format!(
            "INSERT INTO codigos_de_pin (bodega_id, usuario_id, huella)
             SELECT bodega_id, id,
                    sha256(convert_to('{CLAVE}|codigo_de_pin|' || id || '|{codigo}', 'UTF8'))
               FROM usuarios WHERE celular = '{celular}' AND activo
             ON CONFLICT (bodega_id, usuario_id)
                DO UPDATE SET huella = excluded.huella, creado_en = now()"
        ))
        .await;
    }

    /// Hace como si los códigos se hubieran creado hace ese tiempo.
    pub async fn creado_hace(&self, tiempo: &str) {
        self.sql(&format!(
            "UPDATE codigos_de_pin SET creado_en = now() - interval '{tiempo}'"
        ))
        .await;
    }

    /// Cuándo se creó cada código, en milisegundos desde 1970, y de qué celular: `celular|creado`.
    pub async fn codigos(&self) -> Vec<String> {
        self.filas(
            "SELECT u.celular || '|' || floor(extract(epoch FROM c.creado_en) * 1000)::bigint
               FROM codigos_de_pin c
               JOIN usuarios u ON u.bodega_id = c.bodega_id AND u.id = c.usuario_id ORDER BY 1",
        )
        .await
    }

    /// Las personas de la bodega `n`, como `celular|rol|activo`.
    pub async fn personas(&self, n: u32) -> Vec<String> {
        self.filas(&format!(
            "SELECT concat_ws('|', celular, rol, activo) FROM usuarios WHERE bodega_id = '{}' ORDER BY 1",
            bodega_id(n)
        ))
        .await
    }

    /// Las filas de `accion` en la bitácora de las bodegas: `celular|número del celular`.
    pub async fn anotaron(&self, accion: &str) -> Vec<String> {
        self.filas(&format!(
            "SELECT u.celular || '|' || right(b.dispositivo::text, 12)::bigint
               FROM bitacora b JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
              WHERE b.accion = '{accion}' ORDER BY b.ctid"
        ))
        .await
    }

    /// Una sesión abierta de esa persona en el celular `n`, cuyo token es `n` en hexadecimal.
    pub async fn abierta(&self, celular: &str, n: u32) -> String {
        self.sesion(celular, &aparato(n), n).await
    }
}

/// Toma desde fuera el candado de la bodega `n` y manda los dos pedidos en ese orden: el segundo sale
/// cuando el primero ya está detenido en él. Al soltarlo pasan como llegaron. Dice si se cruzaron: en
/// una máquina muy lenta, el segundo puede no llegar a tiempo.
///
/// Van a dos servidores que comparten la base: en uno solo harían fila antes de llegar a ella.
pub async fn en_ese_orden(
    prueba: &Prueba,
    candados: &PgPool,
    n: u32,
    pedidos: [(Router, Mandado); 2],
) -> ([Respuesta; 2], bool) {
    let mut candado = candados.begin().await.unwrap();
    let toma = format!(
        "SELECT id FROM bodegas WHERE id = '{}' FOR UPDATE",
        bodega_id(n)
    );
    sqlx::raw_sql(sqlx::AssertSqlSafe(toma))
        .execute(&mut *candado)
        .await
        .unwrap();
    let (mut juntos, mut cruzados) = (Vec::new(), true);
    for (app, (metodo, ruta, token, cuerpo)) in pedidos {
        juntos.push(tokio::spawn(async move {
            pedir(&app, metodo, &ruta, token.as_deref(), cuerpo).await
        }));
        cruzados &= esperan(prueba, "mb_plataforma", juntos.len(), &juntos).await;
    }
    candado.rollback().await.unwrap();
    let mut respuestas = Vec::new();
    for pedido in juntos {
        respuestas.push(pedido.await.unwrap());
    }
    (respuestas.try_into().ok().unwrap(), cruzados)
}

/// El celular del dueño de la bodega `n` y `PIN_NUEVO`, con ese código y desde el celular `a`.
pub fn del_dueno(n: u32, codigo: &str, a: u32) -> Value {
    con_codigo(&celular_de(n), codigo, PIN_NUEVO, a)
}

/// [`del_dueno`] con otro PIN.
pub fn con_otro_pin(cuerpo: Value, pin: &str) -> Value {
    con(cuerpo, "nuevo", pin)
}
