//! Montaje de las pruebas del PIN olvidado (spec 021): los errores, crear y usar un código, liberar un
//! número y entrar cerrando los demás.
//!
//! Las 24 horas no se esperan: se mueve la hora guardada ([`Prueba::creado_hace`]).

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use axum::Router;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinHandle;

use super::panel::{Sembrada, bodega_id, celular_de, inventada, ruta_bodega};
use super::{CLAVE, Fallo, Mandado, PIN, Prueba, Respuesta, aparato, con, pedir};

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

/// Mientras existe, no pasa el tiempo para el servidor de la prueba: ningún plazo vence, por lenta que sea la
/// máquina. Con PostgreSQL se habla igual, pero no se puede dormir: quien espere algo le pregunta a la base.
///
/// Lo que detiene el reloj es un hilo ocupado: sin él, tokio adelantaría la hora al no tener qué hacer. Vale
/// en el reactor de un solo hilo de `sqlx::test`.
pub struct RelojDetenido {
    suelta: Option<Sender<()>>,
    /// Horas de verdad: cuándo se detuvo, y la última vez que se empujó.
    inicio: Instant,
    empujon: Instant,
}

impl RelojDetenido {
    pub fn nuevo() -> Self {
        tokio::time::pause();
        let (suelta, espera) = channel::<()>();
        // Termina al soltar `suelta`.
        tokio::task::spawn_blocking(move || espera.recv());
        Self {
            suelta: Some(suelta),
            inicio: Instant::now(),
            empujon: Instant::now(),
        }
    }

    /// Una vuelta de quien espera algo. Le pregunta algo a la base, para que los demás avancen. Si a
    /// PostgreSQL no le quedan conexiones, el servidor duerme un poco antes de probar otra vez: por eso, cada
    /// segundo de verdad el reloj avanza 15 milésimas. En los 2 minutos que se espera como máximo no llega a
    /// los 2.5 segundos de ningún plazo.
    pub async fn vuelta(&mut self, prueba: &Prueba) {
        prueba.filas("SELECT ''").await;
        assert!(
            self.inicio.elapsed() < Duration::from_secs(120),
            "nadie avanza"
        );
        if self.empujon.elapsed() > Duration::from_secs(1) {
            tokio::time::advance(Duration::from_millis(15)).await;
            self.empujon = Instant::now();
        }
    }

    /// Espera a que todos los `pedidos` estén detenidos en un candado de la base, `cuantos` a la vez, o a que
    /// no puedan estarlo porque alguno terminó. Da `true` en el primer caso.
    pub async fn se_detienen<T>(
        &mut self,
        prueba: &Prueba,
        cuantos: usize,
        pedidos: &[JoinHandle<T>],
    ) -> bool {
        self.se_detienen_de("mb_plataforma", prueba, cuantos, pedidos)
            .await
    }

    /// Lo mismo, con los que esperan con ese rol. `mb_%`: con cualquiera de los del servidor.
    pub async fn se_detienen_de<T>(
        &mut self,
        rol: &str,
        prueba: &Prueba,
        cuantos: usize,
        pedidos: &[JoinHandle<T>],
    ) -> bool {
        loop {
            // Primero estos: uno que terminó ya no está detenido.
            let terminados = pedidos.iter().filter(|p| p.is_finished()).count();
            let hay = tras_un_candado(prueba, rol).await;
            if hay >= cuantos {
                return true;
            }
            if hay + terminados >= cuantos {
                return false;
            }
            self.vuelta(prueba).await;
        }
    }

    /// Lo que responden todos, en su orden. El reloj sigue detenido hasta que termina el último.
    pub async fn hasta_el_ultimo<T>(
        mut self,
        prueba: &Prueba,
        pedidos: Vec<JoinHandle<T>>,
    ) -> Vec<T> {
        while !pedidos.iter().all(JoinHandle::is_finished) {
            self.vuelta(prueba).await;
        }
        drop(self);
        let mut respuestas = Vec::new();
        for pedido in pedidos {
            respuestas.push(pedido.await.unwrap());
        }
        respuestas
    }
}

impl Drop for RelojDetenido {
    fn drop(&mut self) {
        // Antes que el hilo: si no, la hora saltaría.
        if !std::thread::panicking() {
            tokio::time::resume();
        }
        self.suelta.take();
    }
}

/// Cuántos del servidor, con ese rol, esperan un candado que tomó la prueba, que entra como `mb_migra`, directamente
/// o detrás de otro que lo espera.
///
/// No basta con que esperen algo: la limpieza automática de PostgreSQL toma un momento una tabla entera al
/// achicarla, y quien va a escribir ahí se detiene mucho antes de llegar al candado.
pub async fn tras_un_candado(prueba: &Prueba, rol: &str) -> usize {
    let detenidos = format!(
        "WITH RECURSIVE fila AS (
             SELECT pid FROM pg_stat_activity
              WHERE datname = current_database() AND usename = 'mb_migra'
             UNION
             SELECT a.pid FROM fila f, pg_stat_activity a
              WHERE a.datname = current_database() AND a.wait_event_type = 'Lock'
                AND f.pid = ANY (pg_blocking_pids(a.pid)))
         SELECT count(*)::text FROM fila JOIN pg_stat_activity a USING (pid)
          WHERE a.usename LIKE '{rol}' AND a.usename <> 'mb_migra'"
    );
    prueba.filas(&detenidos).await[0].parse().unwrap()
}

/// Toma desde fuera el candado de la bodega `n` y manda los dos pedidos en ese orden: el segundo sale
/// cuando el primero ya está detenido en él. Al soltarlo pasan como llegaron. Dice si se cruzaron:
/// no, si alguno terminó sin llegar al candado.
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
    let mut reloj = RelojDetenido::nuevo();
    let (mut juntos, mut cruzados) = (Vec::new(), true);
    for (app, (metodo, ruta, token, cuerpo)) in pedidos {
        juntos.push(tokio::spawn(async move {
            pedir(&app, metodo, &ruta, token.as_deref(), cuerpo).await
        }));
        cruzados &= reloj.se_detienen(prueba, juntos.len(), &juntos).await;
    }
    candado.rollback().await.unwrap();
    let respuestas = reloj.hasta_el_ultimo(prueba, juntos).await;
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

/// Un paso entre el servidor y la base que cuenta las veces que se le pregunta algo.
pub async fn paso_que_cuenta(destino: u16) -> (u16, Arc<AtomicUsize>) {
    let escucha = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let puerto = escucha.local_addr().unwrap().port();
    let preguntas = Arc::new(AtomicUsize::new(0));
    let cuenta = Arc::clone(&preguntas);
    tokio::spawn(async move {
        loop {
            let (de_aqui, _) = escucha.accept().await.unwrap();
            let de_alla = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, destino))
                .await
                .unwrap();
            let (mut lee, mut escribe) = de_aqui.into_split();
            let (mut responde, mut pregunta) = de_alla.into_split();
            let cuenta = Arc::clone(&cuenta);
            tokio::spawn(async move { tokio::io::copy(&mut responde, &mut escribe).await });
            tokio::spawn(async move {
                let mut trozo = [0; 8192];
                while let Ok(n @ 1..) = lee.read(&mut trozo).await {
                    cuenta.fetch_add(1, Ordering::SeqCst);
                    if pregunta.write_all(&trozo[..n]).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    (puerto, preguntas)
}
