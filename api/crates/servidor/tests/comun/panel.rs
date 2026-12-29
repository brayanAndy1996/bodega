//! Montaje de las pruebas del panel (spec 020): los errores, la cuenta del administrador con una
//! terminal simulada, sus sesiones, las bodegas con su plazo, el reloj de la base y los pedidos.
//!
//! La hora no se espera: la de los códigos se le pasa a la orden, o se calcula para el que toca, y la
//! de la base la pone [`Prueba::son_las`].

use std::cell::Cell;
use std::collections::VecDeque;
use std::io::{self, BufRead, Read, Write};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, header};
use secrecy::SecretString;
use serde_json::{Value, json};
use servidor::{NoSeGuardo, crear_administrador};
use sqlx::Row;
use totp_rs::Builder;
use tower::ServiceExt;

use super::{CLAVE, Fallo, Freno, HASH_DE_PIN, Prueba, Respuesta, ajustes, desde, pedir};

/// El usuario de los ejemplos, y otro administrador.
pub const EJEMPLO: &str = "ejemplo";
pub const OTRO: &str = "ejemplo2";

pub const INGRESO: &str = "/v1/panel/sesiones";
pub const SALIDA: &str = "/v1/panel/sesiones/actual";
pub const BUSCAR: &str = "/v1/panel/bodegas/buscar";
/// Todas las rutas del panel empiezan así.
pub const DEL_PANEL: &str = "/v1/panel/";

// --- Errores, copiados de `contrato/valores.md` ---

pub const CREDENCIALES_DEL_PANEL: Fallo = (
    401,
    r#"{"codigo":"credenciales_invalidas","mensaje":"El usuario, la contraseña o el código no son correctos. Cada código sirve una sola vez: espera el siguiente."}"#,
);
pub const SIN_SESION_DEL_PANEL: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Vuelve a entrar con tu usuario, tu contraseña y tu código."}"#,
);
pub const CONEXION_FRENADA_EN_EL_PANEL: Freno = (
    "conexion_frenada",
    "Hay muchos errores desde tu internet. Por seguridad, hay que esperar.",
);
pub const CODIGOS_BLOQUEADOS: Freno = (
    "demasiados_intentos",
    "El código se escribió mal varias veces. Si no fuiste tú, alguien sabe tu contraseña: crea otra desde el servidor.",
);
pub const BODEGA_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"bodega_no_existe","mensaje":"Esa bodega ya no está."}"#,
);
pub const ACTIVACION_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"activacion_no_existe","mensaje":"Ese pago no está en esta bodega."}"#,
);
pub const BODEGA_CAMBIADA: Fallo = (
    409,
    r#"{"codigo":"bodega_cambiada","mensaje":"Esta bodega cambió mientras la mirabas. Revisa cómo está y hazlo otra vez si hace falta."}"#,
);
pub const ACTIVACION_YA_GUARDADA: Fallo = (
    409,
    r#"{"codigo":"activacion_ya_guardada","mensaje":"Este pago ya se había guardado con otros datos. Vale el primero."}"#,
);
pub const MESES_INVALIDOS: Fallo = (
    422,
    r#"{"codigo":"meses_invalidos","mensaje":"Elige de 1 a 12 meses. Una bodega no puede quedar pagada a más de 24 meses de hoy."}"#,
);
pub const MONTO_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"monto_invalido","mensaje":"El monto va de S/ 0.00 a S/ 99999.99."}"#,
);
/// Los de la spec 021.
pub const BODEGA_SIN_DUENO: Fallo = (
    409,
    r#"{"codigo":"bodega_sin_dueno","mensaje":"El número de esta bodega se liberó. Nadie entra con ella."}"#,
);
pub const BODEGA_ACTIVADA: Fallo = (
    409,
    r#"{"codigo":"bodega_activada","mensaje":"Esta bodega ya tuvo un pago anotado. Su número no se puede liberar."}"#,
);
pub const DEMASIADOS_CODIGOS: Freno = (
    "demasiados_codigos",
    "Hoy se crearon 20 códigos. Por seguridad, hay que esperar.",
);
/// El mismo código, al liberar.
pub const DEMASIADOS_NUMEROS: Freno = (
    "demasiados_codigos",
    "Hoy se liberaron 20 números. Por seguridad, hay que esperar.",
);

/// Lo que dice la orden (`valores.md`, «La cuenta del administrador»).
pub const USUARIO_INVALIDO: &str =
    "El usuario lleva de 3 a 20 letras minúsculas o números, sin espacios ni tildes.";
pub const YA_EXISTE: &str = "Ese usuario ya existe. Al terminar, su contraseña y su app de códigos de antes dejan de servir, y se cierran sus sesiones.";
pub const LISTO: &str = "Listo. Ya puedes entrar al panel.";
pub const NO_SE_GUARDO: &str = "No se guardó nada. Corre la orden otra vez.";

// --- Los códigos ---

/// Lo que dura cada código.
const PASO: u64 = 30;

/// Segundos desde 1970, ahora.
pub fn ahora() -> u64 {
    let desde_1970 = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    desde_1970.as_secs()
}

/// El código que muestra una app con esa clave a esa hora.
pub fn codigo_a_las(semilla: &[u8; 20], hora: u64) -> String {
    let app = Builder::new().with_secret(*semilla).build().unwrap();
    app.generate(hora).to_string()
}

/// Uno de 6 cifras que no vale ni ahora ni en los próximos minutos.
pub fn codigo_malo(semilla: &[u8; 20], hora: u64) -> String {
    otros_malos(semilla, hora, 1).remove(0)
}

/// Lo mismo, `cuantos` y todos distintos.
pub fn otros_malos(semilla: &[u8; 20], hora: u64, cuantos: usize) -> Vec<String> {
    let desde = hora.saturating_sub(2 * PASO);
    let valen: Vec<String> = (0..20)
        .map(|n| codigo_a_las(semilla, desde + n * PASO))
        .collect();
    (0..)
        .map(|n: u32| format!("{n:06}"))
        .filter(|codigo| !valen.contains(codigo))
        .take(cuantos)
        .collect()
}

/// Los 20 bytes que dice esa clave en base32, escrita en grupos de cuatro.
pub fn de_base32(texto: &str) -> [u8; 20] {
    let mut bits = 0_u128;
    let mut bytes = Vec::new();
    let mut van = 0;
    for letra in texto.bytes().filter(|letra| *letra != b' ') {
        let valor = match letra {
            b'A'..=b'Z' => letra - b'A',
            b'2'..=b'7' => letra - b'2' + 26,
            otra => panic!("no es base32: {}", char::from(otra)),
        };
        bits = bits << 5 | u128::from(valor);
        van += 5;
        if van == 40 {
            bytes.extend_from_slice(&bits.to_be_bytes()[11..]);
            (bits, van) = (0, 0);
        }
    }
    bytes.try_into().unwrap()
}

// --- La orden, con una terminal simulada ---

/// Lo que hace la persona cuando la orden espera un código. Al acabarse, no hay nadie que escriba.
#[derive(Clone, Copy, Debug)]
pub enum Tecla {
    /// El código que muestra su app, tantos pasos de 30 segundos después (o antes) de la hora.
    Codigo(i64),
    /// Seis cifras que no son el código.
    Malo,
    /// Lo que sea.
    Texto(&'static str),
    /// La terminal falla al leer.
    Falla,
}

/// Lo que la orden escribió.
#[derive(Clone, Default)]
pub struct Pantalla(Arc<Mutex<Vec<u8>>>);

impl Pantalla {
    pub fn texto(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    /// La contraseña que muestra, con sus guiones.
    pub fn clave(&self) -> String {
        clave_en(&self.texto())
    }

    /// La clave de la app de códigos que muestra.
    pub fn semilla(&self) -> [u8; 20] {
        semilla_en(&self.texto())
    }
}

/// La contraseña que dice ese texto, con sus guiones.
pub fn clave_en(texto: &str) -> String {
    let linea = texto.lines().find_map(|l| l.strip_prefix("Contraseña:"));
    linea.expect("no mostró la contraseña").trim().to_owned()
}

/// La clave de la app de códigos como se lee en ese texto, en grupos de cuatro.
pub fn llave_en(texto: &str) -> String {
    let mut lineas = texto.lines();
    lineas
        .find(|linea| linea.starts_with("Clave para tu app de códigos"))
        .expect("no mostró la clave de los códigos");
    lineas.next().unwrap().trim().to_owned()
}

pub fn semilla_en(texto: &str) -> [u8; 20] {
    de_base32(&llave_en(texto))
}

struct Papel {
    pantalla: Pantalla,
    /// Cuántas veces se puede escribir antes de que la terminal falle.
    quedan: Option<usize>,
}

impl Write for Papel {
    fn write(&mut self, trozo: &[u8]) -> io::Result<usize> {
        if let Some(quedan) = &mut self.quedan {
            *quedan = quedan
                .checked_sub(1)
                .ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?;
        }
        self.pantalla.0.lock().unwrap().extend_from_slice(trozo);
        Ok(trozo.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Teclado {
    pantalla: Pantalla,
    teclas: VecDeque<Tecla>,
    hora: u64,
    /// La línea que se está leyendo, y cuánto se leyó de ella.
    linea: Vec<u8>,
    leido: usize,
    /// Cuántas líneas se entregaron.
    entregadas: Rc<Cell<usize>>,
}

impl BufRead for Teclado {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.leido == self.linea.len() {
            let Some(tecla) = self.teclas.pop_front() else {
                return Ok(&[]);
            };
            self.linea = match tecla {
                Tecla::Codigo(pasos) => {
                    let hora = self.hora.checked_add_signed(pasos * 30).unwrap();
                    codigo_a_las(&self.pantalla.semilla(), hora)
                }
                Tecla::Malo => codigo_malo(&self.pantalla.semilla(), self.hora),
                Tecla::Texto(texto) => texto.to_owned(),
                Tecla::Falla => return Err(io::ErrorKind::Other.into()),
            }
            .into_bytes();
            self.linea.push(b'\n');
            self.leido = 0;
            self.entregadas.set(self.entregadas.get() + 1);
        }
        Ok(&self.linea[self.leido..])
    }

    fn consume(&mut self, cuanto: usize) {
        self.leido += cuanto;
    }
}

impl Read for Teclado {
    fn read(&mut self, donde: &mut [u8]) -> io::Result<usize> {
        let hay = self.fill_buf()?;
        let cuanto = hay.len().min(donde.len());
        donde[..cuanto].copy_from_slice(&hay[..cuanto]);
        self.consume(cuanto);
        Ok(cuanto)
    }
}

/// Cómo corre la orden.
pub struct Orden<'a> {
    pub usuario: &'a str,
    pub clave: &'a str,
    pub base: String,
    pub teclas: &'a [Tecla],
    /// Segundos desde 1970.
    pub hora: u64,
    /// Cuántas veces escribe antes de que la terminal falle.
    pub escribe: Option<usize>,
}

pub struct Corrida {
    pub resultado: Result<(), NoSeGuardo>,
    pub pantalla: Pantalla,
    /// Cuántas líneas leyó.
    pub leidas: usize,
}

impl Orden<'_> {
    pub async fn correr(self) -> Corrida {
        let pantalla = Pantalla::default();
        let entregadas = Rc::new(Cell::new(0));
        let teclado = Teclado {
            pantalla: pantalla.clone(),
            teclas: self.teclas.iter().copied().collect(),
            hora: self.hora,
            linea: vec![],
            leido: 0,
            entregadas: Rc::clone(&entregadas),
        };
        let papel = Papel {
            pantalla: pantalla.clone(),
            quedan: self.escribe,
        };
        let hora = self.hora;
        let resultado = crear_administrador(
            self.usuario,
            SecretString::from(self.clave.to_owned()),
            &SecretString::from(self.base),
            teclado,
            papel,
            move || hora,
        )
        .await;
        Corrida {
            resultado,
            pantalla,
            leidas: entregadas.get(),
        }
    }
}

/// Un administrador que puede entrar: lo que la orden le mostró.
#[derive(Clone)]
pub struct Cuenta {
    pub usuario: String,
    pub clave: String,
    pub semilla: [u8; 20],
}

impl Cuenta {
    /// El código de ahora.
    pub fn codigo(&self) -> String {
        codigo_a_las(&self.semilla, ahora())
    }

    /// El del paso que sigue, que ya vale. Si mientras tanto cambia el paso, pasa a ser el de ahora.
    pub fn codigo_que_sigue(&self) -> String {
        codigo_a_las(&self.semilla, ahora() + PASO)
    }

    pub fn codigo_malo(&self) -> String {
        codigo_malo(&self.semilla, ahora())
    }

    pub fn ingreso(&self, codigo: &str) -> Value {
        ingreso_del_panel(&self.usuario, &self.clave, codigo)
    }

    /// Entra con ese código.
    pub async fn entra(&self, app: &Router, codigo: &str) -> Respuesta {
        entrar_al_panel(app, self.ingreso(codigo)).await
    }
}

/// El mismo servidor desde la conexión número `n`.
pub fn desde_otra(app: &Router, n: usize) -> Router {
    desde(app, &format!("198.51.{}.{}", 100 + n / 200, n % 200))
}

/// Una contraseña con la forma de las de verdad, que no es de nadie.
pub const CLAVE_ERRADA: &str = "aaaaa-aaaaa-aaaaa-aaaaa";

pub fn ingreso_del_panel(usuario: &str, clave: &str, codigo: &str) -> Value {
    json!({ "usuario": usuario, "clave": clave, "codigo": codigo })
}

pub async fn entrar_al_panel(app: &Router, cuerpo: Value) -> Respuesta {
    pedir(app, "POST", INGRESO, None, Some(cuerpo)).await
}

// --- Identificadores ---

/// La bodega número `n`.
pub fn bodega_id(n: u32) -> String {
    format!("0b0de6a0-0000-4000-8000-{n:012}")
}

pub fn activacion_id(n: u32) -> String {
    format!("ac71a000-0000-4000-8000-{n:012}")
}

pub fn ruta_bodega(n: u32) -> String {
    format!("/v1/panel/bodegas/{}", bodega_id(n))
}

/// La activación `a` de la bodega `n`.
pub fn ruta_activacion(n: u32, a: u32) -> String {
    format!("{}/activaciones/{}", ruta_bodega(n), activacion_id(a))
}

/// El celular del dueño de la bodega `n`: 900 000 001, 900 000 002…
pub fn celular_de(n: u32) -> String {
    format!("900{n:06}")
}

// --- Las bodegas ---

/// Una bodega por poner en la base. Los días son los últimos cubiertos, enteros, como «2027-02-06».
#[derive(Clone, Copy)]
pub struct Sembrada<'a> {
    pub n: u32,
    pub nombre: &'a str,
    pub plan: &'a str,
    pub prueba: &'a str,
    pub pagado: Option<&'a str>,
    /// El día en que se registró, a las 10:00.
    pub registrada: &'a str,
}

/// La de «Fechas al activar»: registrada el 2026-12-22, con prueba hasta el 2027-01-06.
pub fn inventada(n: u32) -> Sembrada<'static> {
    Sembrada {
        n,
        nombre: "Bodega inventada",
        plan: "negocio",
        prueba: "2027-01-06",
        pagado: None,
        registrada: "2026-12-22",
    }
}

impl Sembrada<'_> {
    /// Como la dice el panel, en ese estado.
    pub fn se_ve(&self, estado: &str, ultimo_dia: &str) -> Value {
        json!({
            "id": bodega_id(self.n), "nombre": self.nombre, "celular": celular_de(self.n),
            "plan": self.plan, "estado": estado, "ultimo_dia": ultimo_dia,
            "registrada": self.registrada,
        })
    }
}

/// Las 00:00 de Lima del día que sigue a ese: lo que guarda la base si es el último cubierto.
fn al_terminar(dia: &str) -> String {
    format!("((date '{dia}' + 1)::timestamp AT TIME ZONE 'America/Lima')")
}

impl Prueba {
    /// La dirección con que corre la orden.
    pub fn base_de_la_orden(&self) -> String {
        self.url("mb_migra")
    }

    /// Corre la orden a esa hora, con lo que escribe la persona.
    pub async fn orden(&self, usuario: &str, teclas: &[Tecla], hora: u64) -> Corrida {
        let orden = Orden {
            usuario,
            clave: CLAVE,
            base: self.base_de_la_orden(),
            teclas,
            hora,
            escribe: None,
        };
        orden.correr().await
    }

    /// Un administrador creado con la orden, hace una hora: ninguno de los códigos de ahora se usó.
    pub async fn crea_al_administrador(&self, usuario: &str) -> Cuenta {
        let corrida = self
            .orden(usuario, &[Tecla::Codigo(0)], ahora() - 3_600)
            .await;
        assert_eq!(corrida.resultado, Ok(()), "la orden no terminó bien");
        Cuenta {
            usuario: usuario.to_owned(),
            clave: corrida.pantalla.clave(),
            semilla: corrida.pantalla.semilla(),
        }
    }

    /// Hace como si nadie hubiera usado todavía ningún código: así no se espera al siguiente.
    pub async fn codigos_sin_usar(&self) {
        self.sql("UPDATE administradores SET ultimo_paso = 0").await;
    }

    /// Un administrador puesto en la base, con el que no se puede entrar: para lo que no prueba el
    /// ingreso.
    pub async fn administrador(&self, usuario: &str) {
        self.sql(&format!(
            "INSERT INTO administradores (usuario, clave_hash, sal, ultimo_paso)
             VALUES ('{usuario}', '{HASH_DE_PIN}', decode(repeat('00', 16), 'hex'), 0)"
        ))
        .await;
    }

    /// Una sesión abierta de ese administrador, que empieza ahora. Da su token.
    pub async fn sesion_del_panel(&self, usuario: &str, n: u32) -> String {
        let token = format!("ad{n:062x}");
        self.sql(&format!(
            "INSERT INTO sesiones_admin (huella, administrador_id)
             SELECT sha256('{token}'), id FROM administradores WHERE usuario = '{usuario}'"
        ))
        .await;
        token
    }

    /// El administrador `ejemplo` con una sesión abierta.
    pub async fn con_administrador(&self) -> String {
        self.administrador(EJEMPLO).await;
        self.sesion_del_panel(EJEMPLO, 1).await
    }

    /// Cambia algo de esa sesión del panel, como `usada_en = now() - interval '29 minutes'`.
    pub async fn sesion_con(&self, token: &str, cambio: &str) {
        self.sql(&format!(
            "UPDATE sesiones_admin SET {cambio} WHERE huella = sha256('{token}')"
        ))
        .await;
    }

    /// Hace como si esa sesión del panel no se usara desde hace 20 minutos: el próximo pedido con ella
    /// lo anota, y [`Prueba::la_miraron`] lo ve.
    pub async fn sin_mirar(&self, token: &str) {
        self.sesion_con(token, "usada_en = now() - interval '20 minutes'")
            .await;
    }

    /// Espera a que un pedido con esa sesión, que antes pasó por [`Prueba::sin_mirar`], ya la haya
    /// mirado y siga: así se sabe que está esperando su turno.
    pub async fn la_miraron(&self, token: &str) {
        let reciente = format!(
            "SELECT (usada_en > now() - interval '1 minute')::text FROM sesiones_admin
              WHERE huella = sha256('{token}')"
        );
        let inicio = Instant::now();
        while self.filas(&reciente).await != ["true"] {
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "no miró su sesión"
            );
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        // Lo que sigue tras la respuesta de la base ocurre en una vuelta: se le dan varias.
        for _ in 0..5 {
            self.filas(&reciente).await;
        }
    }

    pub async fn sembrar(&self, sembrada: &Sembrada<'_>) {
        let Sembrada {
            n,
            nombre,
            plan,
            prueba,
            pagado,
            registrada,
        } = sembrada;
        let bodega = bodega_id(*n);
        self.sql(&format!(
            "INSERT INTO bodegas (id, nombre, plan, prueba_hasta, pago_hasta, creada_en)
             VALUES ('{bodega}', $nombre${nombre}$nombre$, '{plan}', {prueba}, {pagado},
                     (date '{registrada}' + time '10:00') AT TIME ZONE 'America/Lima');
             INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
             VALUES ('{bodega}', '{celular}', 'dueno', '{HASH_DE_PIN}')",
            prueba = al_terminar(prueba),
            pagado = pagado.map_or("NULL".to_owned(), al_terminar),
            celular = celular_de(*n),
        ))
        .await;
    }

    /// Un servidor cuya base cree que es la hora de [`Prueba::son_las`]. Vale para lo que pregunta la
    /// hora con `now()`, como todo `datos`; los valores por defecto de las tablas siguen con la de
    /// verdad. Solo se usa con sesiones puestas en la base.
    pub async fn servidor_con_reloj(&self) -> Router {
        self.sql(
            "CREATE SCHEMA reloj;
             GRANT USAGE ON SCHEMA reloj TO mb_tienda, mb_plataforma",
        )
        .await;
        let conexion = self
            .conexion
            .clone()
            .options([("search_path", "reloj,pg_catalog,public")]);
        Self::servidor_de(&conexion, ajustes(CLAVE))
    }

    /// Pone la hora de Lima, como «2027-02-01 12:00:00», para [`Prueba::servidor_con_reloj`]. Las
    /// sesiones del panel quedan recién abiertas.
    pub async fn son_las(&self, hora: &str) {
        self.sql(&format!(
            "CREATE OR REPLACE FUNCTION reloj.now() RETURNS timestamptz LANGUAGE sql STABLE
                 AS $$ SELECT timestamptz '{hora}-05' $$;
             UPDATE sesiones_admin SET creada_en = reloj.now(), usada_en = reloj.now()"
        ))
        .await;
    }

    /// `plan|último día pagado` de la bodega `n`, como quedó en la base. El último día sale de restarle
    /// uno al que guarda, que tiene que ser a las 00:00 de Lima.
    pub async fn suscripcion(&self, n: u32) -> String {
        let consulta = format!(
            "SELECT plan || '|' || coalesce(
                        to_char((pago_hasta AT TIME ZONE 'America/Lima') - interval '1 day',
                                'YYYY-MM-DD HH24:MI:SS'), '-')
               FROM bodegas WHERE id = '{}'",
            bodega_id(n)
        );
        let como_esta = self.filas(&consulta).await.remove(0);
        como_esta.trim_end_matches(" 00:00:00").to_owned()
    }

    /// El libro, en su orden: `bodega|activación|meses|monto|plan|deshace`. Lo vacío va como `-`, y el
    /// identificador de una fila que deshace, que lo pone el servidor, también.
    pub async fn libro_de_pagos(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', right(bodega_id::text, 4)::int,
                              CASE WHEN deshace IS NULL THEN right(id::text, 4)::int::text ELSE '-' END,
                              coalesce(meses::text, '-'), coalesce(monto::text, '-'), plan,
                              coalesce(right(deshace::text, 4)::int::text, '-'))
               FROM pagos_suscripcion ORDER BY numero",
        )
        .await
    }

    /// Lo anotado de los administradores, como se fue escribiendo:
    /// `usuario|acción|bodega|pago|antes|después`.
    pub async fn bitacora_del_panel(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', a.usuario, b.accion, coalesce(right(b.bodega_id::text, 4), '-'),
                              coalesce(right(b.objeto::text, 4), '-'), coalesce(b.antes::text, '-'),
                              coalesce(b.despues::text, '-'))
               FROM bitacora_admin b JOIN administradores a ON a.id = b.administrador_id
              ORDER BY b.ctid",
        )
        .await
    }

    /// El día de Lima en que se anotó esa activación, según la base.
    pub async fn dia_del_pago(&self, a: u32) -> String {
        let consulta = format!(
            "SELECT to_char(en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD') FROM pagos_suscripcion
              WHERE id = '{}'",
            activacion_id(a)
        );
        self.filas(&consulta).await.remove(0)
    }

    /// Cuántas sesiones del panel hay sin cerrar.
    pub async fn sesiones_del_panel_abiertas(&self) -> i64 {
        let fila = sqlx::query("SELECT count(*) FROM sesiones_admin WHERE cerrada_en IS NULL")
            .fetch_one(&self.admin)
            .await
            .unwrap();
        fila.get(0)
    }
}

// --- Pedidos ---

pub async fn buscar(app: &Router, token: &str, cuerpo: Value) -> Respuesta {
    pedir(app, "POST", BUSCAR, Some(token), Some(cuerpo)).await
}

/// Los números de las bodegas de una lista, en su orden.
#[track_caller]
pub fn cuales_bodegas(respuesta: &Respuesta) -> Vec<u32> {
    let lista = respuesta.json(200);
    let bodegas = lista["bodegas"].as_array().unwrap().iter();
    bodegas
        .map(|b| b["id"].as_str().unwrap()[24..].parse().unwrap())
        .collect()
}

pub async fn ver_bodega(app: &Router, token: &str, n: u32) -> Respuesta {
    pedir(app, "GET", &ruta_bodega(n), Some(token), None).await
}

/// El cuerpo de una activación.
pub fn datos_de_activacion(plan: &str, meses: i64, monto: i64, ultimo_dia: &str) -> Value {
    json!({ "plan": plan, "meses": meses, "monto": monto, "ultimo_dia": ultimo_dia })
}

/// La activación `a` de la bodega `n`.
pub async fn activar(app: &Router, token: &str, (n, a): (u32, u32), cuerpo: Value) -> Respuesta {
    let ruta = ruta_activacion(n, a);
    pedir(app, "PUT", &ruta, Some(token), Some(cuerpo)).await
}

/// Lo que hace el panel: mira la bodega y la activa por un mes, a S/ 30.00.
pub async fn activar_un_mes(
    app: &Router,
    token: &str,
    (n, a): (u32, u32),
    plan: &str,
) -> Respuesta {
    let vista = ver_bodega(app, token, n).await.json(200);
    let ultimo = vista["si_activas"][0].as_str().unwrap();
    let cuerpo = datos_de_activacion(plan, 1, 3_000, ultimo);
    activar(app, token, (n, a), cuerpo).await
}

pub async fn deshacer(app: &Router, token: &str, (n, a): (u32, u32)) -> Respuesta {
    pedir(app, "DELETE", &ruta_activacion(n, a), Some(token), None).await
}

pub async fn salir_del_panel(app: &Router, token: &str) -> Respuesta {
    pedir(app, "DELETE", SALIDA, Some(token), None).await
}

/// Como [`pedir`], con las cabeceras de la respuesta.
pub async fn pedir_con_cabeceras(
    app: &Router,
    metodo: &str,
    ruta: &str,
    token: Option<&str>,
    cuerpo: Option<String>,
) -> (Respuesta, HeaderMap) {
    let mut pedido = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::ORIGIN, "https://otra-pagina.example");
    if let Some(token) = token {
        pedido = pedido.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if cuerpo.is_some() {
        pedido = pedido.header(header::CONTENT_TYPE, "application/json");
    }
    let pedido = pedido.body(Body::from(cuerpo.unwrap_or_default())).unwrap();
    let respuesta = app.clone().oneshot(pedido).await.unwrap();
    let estado = respuesta.status().as_u16();
    let cabeceras = respuesta.headers().clone();
    let cuerpo = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    let texto = String::from_utf8(cuerpo.to_vec()).unwrap();
    (Respuesta { estado, texto }, cabeceras)
}

// --- La orden, con el programa de verdad ---

/// `servidor administrador …` corriendo aparte. Al soltarlo se detiene.
pub struct EnTerminal {
    hijo: Child,
    /// Lo que ya mostró.
    pub pantalla: String,
}

impl Drop for EnTerminal {
    fn drop(&mut self) {
        // Si ya terminó solo, no hay nada que detener.
        let _ = self.hijo.kill();
        let _ = self.hijo.wait();
    }
}

impl EnTerminal {
    pub fn arrancar(argumentos: &[&str], entorno: &[(&str, &str)]) -> Self {
        let hijo = Command::new(env!("CARGO_BIN_EXE_servidor"))
            .args(argumentos)
            .env_remove("CLAVE_PIN_ARCHIVO")
            .env_remove("DATABASE_URL_MIGRA")
            .envs(entorno.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        Self {
            hijo,
            pantalla: String::new(),
        }
    }

    pub fn proceso(&self) -> u32 {
        self.hijo.id()
    }

    /// Lee lo que muestra hasta que pide el código, con o sin salto de línea al final. Si termina
    /// antes, da lo que alcanzó a mostrar.
    pub fn hasta_que_pide_el_codigo(&mut self) {
        let salida = self.hijo.stdout.as_mut().unwrap();
        let mut bytes = Vec::new();
        let mut uno = [0];
        while let Ok(1) = salida.read(&mut uno) {
            bytes.push(uno[0]);
            if bytes.ends_with("que ves:".as_bytes()) {
                break;
            }
        }
        self.pantalla = String::from_utf8(bytes).unwrap();
    }

    pub fn escribe(&mut self, linea: &str) {
        let entrada = self.hijo.stdin.as_mut().unwrap();
        // Si ya terminó, no hay quien lea: lo dirá su salida.
        let _ = entrada.write_all(format!("{linea}\n").as_bytes());
        let _ = entrada.flush();
    }

    /// Cierra el teclado y espera a que termine. Da si terminó bien, todo lo que mostró y lo que fue a
    /// los registros.
    pub fn termina(mut self) -> (bool, String, String) {
        drop(self.hijo.stdin.take());
        let mut registro = String::new();
        let mut resto = String::new();
        let mut salida = self.hijo.stdout.take().unwrap();
        let mut errores = self.hijo.stderr.take().unwrap();
        salida.read_to_string(&mut resto).unwrap();
        errores.read_to_string(&mut registro).unwrap();
        let estado = self.hijo.wait().unwrap();
        let mostro = std::mem::take(&mut self.pantalla) + &resto;
        (estado.success(), mostro, registro)
    }

    /// Lo corta como `kill -9`.
    pub fn mata(&mut self) {
        self.hijo.kill().unwrap();
        self.hijo.wait().unwrap();
    }
}
