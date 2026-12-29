//! Escenarios de la spec 003: cada uno junta varios criterios, como en un día real.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::ops::RangeInclusive;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use datos::Base;
use secrecy::SecretString;
use serde_json::{Value, json};
use servidor::{Ajustes, Extremo};
use sqlx::postgres::{PgPool, PgPoolOptions};
use tokio::task::JoinSet;
use tower::ServiceExt;
use uuid::Uuid;

use comun::{Prueba, sin_vecinos};

mod comun;

const CLAVE: &str = "clave-inventada-para-los-escenarios";

/// Desde dónde llega un pedido: el otro extremo del socket y sus líneas de `X-Forwarded-For`.
#[derive(Clone)]
struct Desde {
    extremo: IpAddr,
    cabeceras: Vec<String>,
}

fn red(direccion: &str) -> Desde {
    Desde {
        extremo: direccion.parse().unwrap(),
        cabeceras: vec![],
    }
}

/// Una conexión distinta por cada `n`, para que no se llene el tope por conexión.
fn otra_red(n: u32) -> Desde {
    red(&format!("198.18.{}.{}", n / 200, n % 200 + 1))
}

struct Respuesta {
    estado: u16,
    cuerpo: Value,
}

impl Respuesta {
    fn codigo(&self) -> &str {
        self.cuerpo["codigo"].as_str().unwrap_or("")
    }

    /// Estado y código exactos, sin `espera_segundos`.
    #[track_caller]
    fn es(&self, estado: u16, codigo: &str) {
        assert_eq!((self.estado, self.codigo()), (estado, codigo));
        assert!(self.cuerpo.get("espera_segundos").is_none());
    }

    /// Un 429 con ese código y una espera dentro del rango.
    #[track_caller]
    fn frenado(&self, codigo: &str, espera: RangeInclusive<u64>) {
        assert_eq!((self.estado, self.codigo()), (429, codigo));
        let segundos = self.cuerpo["espera_segundos"].as_u64().unwrap();
        assert!(espera.contains(&segundos), "espera de {segundos} segundos");
    }

    #[track_caller]
    fn token(&self, estado: u16) -> String {
        assert_eq!((self.estado, self.codigo()), (estado, ""));
        self.cuerpo["token"].as_str().unwrap().to_owned()
    }
}

/// Un pedido listo para enviar. Es dueño de todo, para poder correr varios a la vez.
async fn enviar(
    rutas: Router,
    metodo: &'static str,
    ruta: String,
    desde: Desde,
    token: Option<String>,
    cuerpo: Value,
) -> Respuesta {
    let mut pedido = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json")
        .extension(Extremo(desde.extremo));
    for linea in desde.cabeceras {
        pedido = pedido.header("x-forwarded-for", linea);
    }
    if let Some(token) = token {
        pedido = pedido.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let pedido = pedido.body(Body::from(cuerpo.to_string())).unwrap();
    let respuesta = rutas.oneshot(pedido).await.unwrap();
    let estado = respuesta.status().as_u16();
    let bytes = to_bytes(respuesta.into_body(), 64 * 1024).await.unwrap();
    let cuerpo = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Respuesta { estado, cuerpo }
}

fn ingreso(celular: &str, pin: &str, dispositivo: Uuid, pase: Option<&str>) -> Value {
    json!({ "celular": celular, "pin": pin, "dispositivo": dispositivo, "pase": pase })
}

fn registro(nombre: &str, celular: &str, pin: &str, dispositivo: Uuid) -> Value {
    json!({ "nombre": nombre, "celular": celular, "pin": pin, "dispositivo": dispositivo })
}

fn id(n: u128) -> Uuid {
    Uuid::from_u128(0x0003_0000_0000_4000_8000_0000_0000_0000 + n)
}

/// Un celular que nunca entró.
fn nuevo() -> Uuid {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SIGUIENTE: AtomicU32 = AtomicU32::new(0x10_0000);
    id(u128::from(SIGUIENTE.fetch_add(1, Ordering::Relaxed)))
}

struct Mundo {
    admin: PgPool,
    base: Base,
    proxy: Option<IpAddr>,
    rutas: Router,
    /// Comprueba los saldos al terminar.
    _prueba: Prueba,
}

impl Mundo {
    fn nuevo(admin: PgPool, proxy: Option<&str>) -> Self {
        let rol = |nombre: &str| {
            PgPoolOptions::new()
                .max_connections(6)
                .connect_lazy_with((*admin.connect_options()).clone().username(nombre))
        };
        let base = Base::desde_grupos(rol("mb_tienda"), rol("mb_plataforma"));
        let proxy = proxy.map(|p| p.parse().unwrap());
        let rutas = Self::arrancar(&base, proxy);
        Self {
            _prueba: Prueba::nueva((*admin.connect_options()).clone()),
            admin,
            base,
            proxy,
            rutas,
        }
    }

    fn arrancar(base: &Base, proxy: Option<IpAddr>) -> Router {
        let ajustes = Ajustes {
            clave_pin: SecretString::from(CLAVE.to_owned()),
            proxy,
            nombres: None,
            archivos: comun::fotos::Disco::nuevo(),
            contacto: None,
        };
        servidor::rutas(base.clone(), ajustes).unwrap()
    }

    /// Otro servidor sobre la misma base: lo que había en memoria se pierde.
    fn reiniciar(&mut self) {
        self.rutas = Self::arrancar(&self.base, self.proxy);
    }

    async fn ingresar(&self, desde: &Desde, cuerpo: Value) -> Respuesta {
        let ruta = "/v1/sesiones".to_owned();
        enviar(
            self.rutas.clone(),
            "POST",
            ruta,
            desde.clone(),
            None,
            cuerpo,
        )
        .await
    }

    async fn registrar(&self, desde: &Desde, bodega: Uuid, cuerpo: Value) -> Respuesta {
        let ruta = format!("/v1/bodegas/{bodega}");
        enviar(self.rutas.clone(), "PUT", ruta, desde.clone(), None, cuerpo).await
    }

    async fn cambiar_pin(
        &self,
        desde: &Desde,
        token: &str,
        actual: &str,
        nuevo: &str,
    ) -> Respuesta {
        let cuerpo = json!({ "actual": actual, "nuevo": nuevo });
        self.con_sesion("PUT", "/v1/pin", desde, token, cuerpo)
            .await
    }

    async fn con_sesion(
        &self,
        metodo: &'static str,
        ruta: &str,
        desde: &Desde,
        token: &str,
        cuerpo: Value,
    ) -> Respuesta {
        let token = Some(token.to_owned());
        let rutas = self.rutas.clone();
        enviar(rutas, metodo, ruta.to_owned(), desde.clone(), token, cuerpo).await
    }

    /// El estado de `GET /v1/productos`: 200 si la sesión sirve, 401 si no.
    async fn mirar(&self, token: &str) -> u16 {
        let desde = red("192.0.2.200");
        self.con_sesion("GET", "/v1/productos", &desde, token, Value::Null)
            .await
            .estado
    }

    async fn salir(&self, token: &str) -> u16 {
        let desde = red("192.0.2.200");
        self.con_sesion("DELETE", "/v1/sesiones/actual", &desde, token, Value::Null)
            .await
            .estado
    }

    /// Cuántos intentos hay contados, en total.
    async fn contados(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT coalesce(sum(cardinality(fallos)), 0)::bigint FROM intentos_ingreso",
        )
        .fetch_one(&self.admin)
        .await
        .unwrap()
    }

    /// Envía un pedido y cuelga apenas se cuenta, sin esperar la respuesta.
    async fn cortar(
        &self,
        metodo: &'static str,
        ruta: &str,
        desde: &Desde,
        token: Option<&str>,
        cuerpo: Value,
    ) {
        let antes = self.contados().await;
        let tarea = tokio::spawn(enviar(
            self.rutas.clone(),
            metodo,
            ruta.to_owned(),
            desde.clone(),
            token.map(str::to_owned),
            cuerpo,
        ));
        while !tarea.is_finished() && self.contados().await == antes {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        tarea.abort();
        let _ = tarea.await;
    }

    /// Hace como que pasaron esos segundos para todos los topes.
    async fn adelantar(&self, segundos: i32) {
        // Sin nadie más escribiendo ahí: el servidor toma las filas por orden de clave, y esta orden no.
        let mut tx = self.admin.begin().await.unwrap();
        sqlx::query("LOCK TABLE intentos_ingreso IN SHARE ROW EXCLUSIVE MODE")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query(
            "UPDATE intentos_ingreso SET
                fallos = ARRAY(SELECT f - make_interval(secs => $1)
                                 FROM unnest(fallos) WITH ORDINALITY AS t(f, n) ORDER BY n),
                bloqueado_hasta = bloqueado_hasta - make_interval(secs => $1)",
        )
        .bind(segundos)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    async fn hay_bodega(&self, bodega: Uuid) -> bool {
        sqlx::query_scalar("SELECT EXISTS (SELECT FROM bodegas WHERE id = $1)")
            .bind(bodega)
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    /// Toda la bitácora de una bodega: cuántas filas hay de cada persona, acción y celular.
    async fn bitacora(&self, bodega: Uuid) -> BTreeMap<(String, String, Option<Uuid>), i64> {
        let filas: Vec<(String, String, Option<Uuid>, i64)> = sqlx::query_as(
            "SELECT u.celular, b.accion, b.dispositivo, count(*)
               FROM bitacora b
               JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
              WHERE b.bodega_id = $1 AND b.objeto IS NULL AND b.antes IS NULL AND b.despues IS NULL
              GROUP BY 1, 2, 3",
        )
        .bind(bodega)
        .fetch_all(&self.admin)
        .await
        .unwrap();
        filas
            .into_iter()
            .map(|(c, a, d, n)| ((c, a, d), n))
            .collect()
    }

    /// Ni los intentos ni la bitácora llevan nada que diga quién es alguien (CA-15).
    async fn no_guarda(&self, secretos: &[&str]) {
        let filas: Vec<String> = sqlx::query_scalar(
            "SELECT t::text FROM intentos_ingreso t UNION ALL SELECT t::text FROM bitacora t",
        )
        .fetch_all(&self.admin)
        .await
        .unwrap();
        assert!(!filas.is_empty());
        for secreto in secretos {
            assert!(!filas.iter().any(|fila| fila.contains(secreto)));
        }
    }
}

fn anotado(
    filas: &[(&str, &str, Option<Uuid>, i64)],
) -> BTreeMap<(String, String, Option<Uuid>), i64> {
    filas
        .iter()
        .map(|&(celular, accion, d, n)| ((celular.to_owned(), accion.to_owned(), d), n))
        .collect()
}

/// CA-1, CA-3, CA-11, CA-12, CA-14: la dueña y su vendedor usan el mismo celular del mostrador.
/// Los topes, los pases y el cambio de PIN son de cada persona, no de la bodega ni del aparato.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_duena_y_el_vendedor_comparten_el_celular_del_mostrador(admin: PgPool) {
    const ROSA: &str = "900480526";
    const PIN_ROSA: &str = "739154";
    const BETO: &str = "900480633";
    const PIN_BETO: &str = "608271";
    const TEO: &str = "900480744";
    let m = Mundo::nuevo(admin, None);
    let tienda = red("203.0.113.10");
    let (mostrador, casa) = (id(1), id(2));
    let (bodega, ajena) = (id(101), id(102));

    let pedido = registro("Bodega Inventada", ROSA, PIN_ROSA, mostrador);
    let rosa = m.registrar(&tienda, bodega, pedido).await.token(201);
    // Beto entra a la bodega de Rosa con el PIN de una cuenta de relleno: aún no hay ruta para él.
    let pedido = registro("Bodega de Relleno", TEO, PIN_BETO, id(3));
    m.registrar(&tienda, ajena, pedido).await.token(201);
    sqlx::query(
        "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash)
         SELECT $1, $2, 'vendedor', pin_hash FROM usuarios WHERE celular = $3",
    )
    .bind(bodega)
    .bind(BETO)
    .bind(TEO)
    .execute(&m.admin)
    .await
    .unwrap();

    let entra = |celular: &str, pin: &str, pase: Option<&str>| {
        m.ingresar(&tienda, ingreso(celular, pin, mostrador, pase))
    };
    let beto = entra(BETO, PIN_BETO, None).await.token(201);

    // El token de Rosa no hace conocido a Beto, aunque sean la misma bodega y el mismo aparato.
    for _ in 0..5 {
        let r = entra(BETO, "111222", Some(&rosa)).await;
        r.es(401, "credenciales_invalidas");
    }
    let r = entra(BETO, PIN_BETO, Some(&rosa)).await;
    r.frenado("demasiados_intentos", 1..=900);
    entra(BETO, PIN_BETO, Some(&beto)).await.token(201);

    // Beto se bloquea en el mostrador; Rosa, en ese mismo aparato, no.
    for _ in 0..5 {
        let r = entra(BETO, "111222", Some(&beto)).await;
        r.es(401, "credenciales_invalidas");
    }
    let r = entra(BETO, PIN_BETO, Some(&beto)).await;
    r.frenado("demasiados_intentos", 1..=900);
    let r = m.cambiar_pin(&tienda, &rosa, "111222", "250917").await;
    r.es(403, "pin_actual_errado");
    entra(ROSA, PIN_ROSA, Some(&rosa)).await.token(201);
    m.adelantar(901).await;

    let pedido = ingreso(BETO, PIN_BETO, casa, None);
    let beto_casa = m.ingresar(&otra_red(1), pedido).await.token(201);

    // Si no se puede anotar, no pasa nada de nada.
    sqlx::query(
        "CREATE FUNCTION se_rompe() RETURNS trigger LANGUAGE plpgsql AS
         $$ BEGIN RAISE EXCEPTION 'rota a propósito'; END $$",
    )
    .execute(&m.admin)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER se_rompe BEFORE INSERT ON bitacora FOR EACH ROW EXECUTE FUNCTION se_rompe()",
    )
    .execute(&m.admin)
    .await
    .unwrap();
    let r = m.cambiar_pin(&tienda, &beto, PIN_BETO, "480526").await;
    r.es(503, "no_disponible");
    assert_eq!(m.salir(&beto_casa).await, 503);
    let r = entra(BETO, PIN_BETO, Some(&beto)).await;
    r.es(503, "no_disponible");
    sqlx::query("DROP TRIGGER se_rompe ON bitacora")
        .execute(&m.admin)
        .await
        .unwrap();
    assert_eq!(m.mirar(&beto_casa).await, 200);
    entra(BETO, PIN_BETO, Some(&beto)).await.token(201);

    // Fácil es el celular propio, no el de otra persona de la bodega.
    let r = m.cambiar_pin(&tienda, &beto, PIN_BETO, "480633").await;
    r.es(422, "pin_facil");
    let r = m.cambiar_pin(&tienda, &beto, PIN_BETO, "480526").await;
    assert_eq!(r.estado, 204);

    // Se cierran las de Beto y ninguna de Rosa, que sigue siendo conocida.
    assert_eq!(m.mirar(&beto).await, 200);
    assert_eq!(m.mirar(&beto_casa).await, 401);
    assert_eq!(m.mirar(&rosa).await, 200);
    for n in 0..5 {
        let r = m
            .ingresar(&otra_red(2), ingreso(ROSA, "111222", id(50 + n), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    entra(ROSA, PIN_ROSA, Some(&rosa)).await.token(201);
    let r = entra(BETO, PIN_BETO, Some(&beto)).await;
    r.es(401, "credenciales_invalidas");
    entra(BETO, "480526", Some(&beto)).await.token(201);

    assert_eq!(
        m.bitacora(bodega).await,
        anotado(&[
            (ROSA, "bodega_registrada", Some(mostrador), 1),
            (ROSA, "ingreso", Some(mostrador), 2),
            (ROSA, "ingreso_bloqueado", None, 1),
            (BETO, "ingreso", Some(mostrador), 4),
            (BETO, "ingreso", Some(casa), 1),
            (BETO, "ingreso_bloqueado", None, 1),
            (BETO, "ingreso_bloqueado", Some(mostrador), 1),
            (BETO, "pin_cambiado", Some(mostrador), 1),
        ])
    );
    m.no_guarda(&[ROSA, BETO, &rosa, &beto, "203.0.113", "Inventada"])
        .await;
}

/// CA-1, CA-2, CA-3, CA-14: tres días de alguien probando el PIN de Rosa mientras ella y su
/// familia entran desde celulares nuevos y conocidos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn tres_dias_de_ataque_al_numero_de_rosa(admin: PgPool) {
    const ROSA: &str = "900481317";
    const PIN: &str = "461830";
    const FORMAS: [&str; 5] = [
        "+51 900 481 317",
        "900481317",
        "51900481317",
        "900-481-317",
        "(900) 481.317",
    ];
    let m = Mundo::nuevo(admin, None);
    let casa = red("203.0.113.20");
    let bodega = id(201);
    let (suyo, segundo, tercero, cuarto) = (id(11), id(12), id(13), id(14));
    let pedido = registro("Bodega Inventada", ROSA, PIN, suyo);
    let pase = m.registrar(&casa, bodega, pedido).await.token(201);

    // Cada intento viene de otra conexión, otro aparato y escrito de otra forma.
    let mut n = 0;
    let mut desconocido = |pin: &'static str, dispositivo: Uuid| {
        n += 1;
        let forma = FORMAS[n as usize % FORMAS.len()];
        let (m, desde) = (&m, otra_red(n));
        async move {
            let pedido = ingreso(forma, pin, dispositivo, None);
            m.ingresar(&desde, pedido).await
        }
    };

    // Un acierto en un celular nuevo no le regala intentos a quien adivina.
    for _ in 0..4 {
        let r = desconocido("135790", nuevo()).await;
        r.es(401, "credenciales_invalidas");
    }
    let pase_2 = desconocido(PIN, segundo).await.token(201);
    let r = desconocido("135790", nuevo()).await;
    r.es(401, "credenciales_invalidas");
    for _ in 0..8 {
        // Copiar el identificador del celular de Rosa no sirve.
        let r = desconocido(PIN, suyo).await;
        r.frenado("demasiados_intentos", 1..=900);
    }
    let r = m
        .ingresar(&casa, ingreso(ROSA, PIN, suyo, Some(&pase)))
        .await;
    r.token(201);
    let r = m
        .ingresar(&casa, ingreso(ROSA, PIN, segundo, Some(&pase_2)))
        .await;
    r.token(201);

    // Pasan 15 minutos: van 5 en el día. El acierto que cae décimo tampoco bloquea.
    m.adelantar(901).await;
    for _ in 0..4 {
        let r = desconocido("135790", nuevo()).await;
        r.es(401, "credenciales_invalidas");
    }
    desconocido(PIN, tercero).await.token(201);
    let r = desconocido("135790", nuevo()).await;
    r.es(401, "credenciales_invalidas");
    let r = desconocido(PIN, nuevo()).await;
    r.frenado("demasiados_intentos", 86_300..=86_400);
    m.adelantar(901).await;
    let r = desconocido(PIN, nuevo()).await;
    r.frenado("demasiados_intentos", 85_400..=85_500);
    let r = m
        .ingresar(&casa, ingreso(ROSA, PIN, suyo, Some(&pase)))
        .await;
    r.token(201);

    // Vence el bloqueo largo y todo empieza de cero. Los de hace más de un día se olvidan.
    m.adelantar(85_500).await;
    for _ in 0..4 {
        let r = desconocido("135790", nuevo()).await;
        r.es(401, "credenciales_invalidas");
    }
    m.adelantar(86_401).await;
    for _ in 0..4 {
        let r = desconocido("135790", nuevo()).await;
        r.es(401, "credenciales_invalidas");
    }
    desconocido(PIN, cuarto).await.token(201);
    let r = desconocido("135790", nuevo()).await;
    r.es(401, "credenciales_invalidas");
    let r = desconocido(PIN, nuevo()).await;
    r.frenado("demasiados_intentos", 1..=900);

    assert_eq!(
        m.bitacora(bodega).await,
        anotado(&[
            (ROSA, "bodega_registrada", Some(suyo), 1),
            (ROSA, "ingreso", Some(suyo), 2),
            (ROSA, "ingreso", Some(segundo), 2),
            (ROSA, "ingreso", Some(tercero), 1),
            (ROSA, "ingreso", Some(cuarto), 1),
            (ROSA, "ingreso_bloqueado", None, 3),
        ])
    );
    m.no_guarda(&[ROSA, &pase, "198.18"]).await;
}

/// CA-5 a CA-9: un barrio entero sale por la misma conexión, detrás del proxy. Solo gastan su
/// cupo los errores que de verdad se comprobaron, y solo lo sufren los celulares nuevos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_wifi_del_barrio(admin: PgPool) {
    const PROXY: &str = "10.9.0.2";
    const ROSA: &str = "900482118";
    const PIN_ROSA: &str = "572906";
    const LUIS: &str = "900482229";
    const PIN_LUIS: &str = "804615";
    let m = Mundo::nuevo(admin, Some(PROXY));
    let por_proxy = |lineas: &[&str]| Desde {
        extremo: PROXY.parse().unwrap(),
        cabeceras: lineas.iter().map(|&l| l.to_owned()).collect(),
    };
    // Cada celular tiene su IPv6 dentro del mismo /64, y delante alguien puso lo que quiso.
    let barrio = |n: u32| {
        por_proxy(&[&format!(
            "192.0.2.{}, 2001:db8:5:7:{n:x}::{n:x}",
            n % 250 + 1
        )])
    };
    let otra = por_proxy(&["2001:db8:5:7::9, 198.51.100.77"]);
    let (suyo, de_luis) = (id(21), id(22));
    let (bodega, bodega_luis) = (id(301), id(302));
    let el_registro = registro("Bodega Inventada", ROSA, PIN_ROSA, suyo);
    let r = m.registrar(&barrio(1), bodega, el_registro.clone()).await;
    let pase = r.token(201);
    let pedido = registro("Bodega de Relleno", LUIS, PIN_LUIS, de_luis);
    m.registrar(&otra, bodega_luis, pedido).await.token(201);

    // Error 1 de la conexión, diez minutos antes que los demás.
    let r = m
        .ingresar(&barrio(2), ingreso(LUIS, "135790", nuevo(), None))
        .await;
    r.es(401, "credenciales_invalidas");
    m.adelantar(600).await;

    // Nada de esto gasta: errores de un conocido, aciertos de celulares nuevos, datos mal
    // escritos, un registro repetido y uno nuevo.
    for _ in 0..4 {
        let r = m
            .ingresar(&barrio(3), ingreso(ROSA, "135790", suyo, Some(&pase)))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    let r = m
        .ingresar(&barrio(3), ingreso(ROSA, PIN_ROSA, suyo, Some(&pase)))
        .await;
    r.token(201);
    // Son 31 entre ocho personas: ninguna llega a su tope de 30 ingresos en un día (CA-21), y cada
    // bodega tiene cinco celulares como máximo, con el de su registro (013).
    let mut familias = vec![(ROSA.to_owned(), PIN_ROSA), (LUIS.to_owned(), PIN_LUIS)];
    for n in 0..6 {
        let celular = format!("9004822{n:02}");
        let pedido = registro("Bodega del Barrio", &celular, PIN_ROSA, nuevo());
        let r = m
            .registrar(&otra_red(n), id(330 + u128::from(n)), pedido)
            .await;
        r.token(201);
        familias.push((celular, PIN_ROSA));
    }
    for n in 0..31 {
        let (celular, pin) = &familias[n as usize % 8];
        let r = m
            .ingresar(&barrio(n), ingreso(celular, pin, nuevo(), None))
            .await;
        r.token(201);
    }
    for n in 0..3 {
        let pedido = registro("Bodega Fácil", "900482777", "123456", nuevo());
        let r = m.registrar(&barrio(n), id(310), pedido).await;
        r.es(422, "pin_facil");
        let r = m
            .ingresar(&barrio(n), ingreso(ROSA, "12345", nuevo(), None))
            .await;
        r.es(422, "pin_invalido");
    }
    let r = m.registrar(&barrio(4), bodega, el_registro).await;
    r.token(200);
    let pedido = registro("Bodega Vecina", "900482330", "915027", nuevo());
    m.registrar(&barrio(5), id(303), pedido).await.token(201);

    // Errores 2 a 5; los 40 siguientes se rechazan por el número y no cuentan para la conexión.
    for _ in 0..4 {
        let r = m
            .ingresar(&barrio(6), ingreso(LUIS, "135790", nuevo(), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    for n in 0..40 {
        let r = m
            .ingresar(&barrio(n), ingreso(LUIS, "135790", nuevo(), None))
            .await;
        r.frenado("demasiados_intentos", 1..=900);
    }
    // 6 y 7: averiguar qué números tienen cuenta también cuenta.
    for n in 0..2 {
        let pedido = registro("Bodega Copiona", ROSA, "915027", nuevo());
        let r = m
            .registrar(&barrio(n), id(320 + u128::from(n)), pedido)
            .await;
        r.es(409, "celular_registrado");
    }
    // 8 a 30.
    for n in 0..23 {
        let celular = format!("9004830{n:02}");
        let r = m
            .ingresar(&barrio(n), ingreso(&celular, "135790", nuevo(), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }

    // La conexión está llena. Lo rechazado aquí no toca la cuenta del número.
    const LIBRE: &str = "900484555";
    for n in 0..6 {
        let r = m
            .ingresar(&barrio(n), ingreso(LIBRE, "135790", nuevo(), None))
            .await;
        r.frenado("conexion_frenada", 2_800..=3_001);
    }
    let pedido = registro("Bodega Tardía", LIBRE, "915027", nuevo());
    let r = m.registrar(&barrio(7), id(304), pedido).await;
    r.frenado("conexion_frenada", 2_800..=3_001);
    assert!(!m.hay_bodega(id(304)).await);
    for _ in 0..5 {
        let r = m
            .ingresar(&otra, ingreso(LIBRE, "135790", nuevo(), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    let r = m
        .ingresar(&otra, ingreso(LIBRE, "135790", nuevo(), None))
        .await;
    r.frenado("demasiados_intentos", 1..=900);
    // Con los dos llenos se informa el del número.
    let r = m
        .ingresar(&barrio(8), ingreso(LUIS, PIN_LUIS, nuevo(), None))
        .await;
    r.frenado("demasiados_intentos", 1..=900);

    // Rosa, desde ahí mismo, entra y cambia su PIN.
    let r = m
        .ingresar(&barrio(9), ingreso(ROSA, PIN_ROSA, suyo, Some(&pase)))
        .await;
    let sesion = r.token(201);
    let r = m.cambiar_pin(&barrio(9), &sesion, PIN_ROSA, "318642").await;
    assert_eq!(r.estado, 204);

    // Quién es la conexión: la última dirección que puso el proxy, y nada más.
    let vecinas = [
        por_proxy(&["2001:db8:5:8::9"]),
        por_proxy(&["2001:db8:5:7::9, no-es-una-direccion"]),
        por_proxy(&["2001:db8:5:7::9", "198.51.100.78"]),
        por_proxy(&[]),
        Desde {
            extremo: "10.9.0.3".parse().unwrap(),
            cabeceras: vec!["2001:db8:5:7::9".to_owned()],
        },
    ];
    for (n, desde) in vecinas.iter().enumerate() {
        let celular = format!("9004840{n:02}");
        let r = m
            .ingresar(desde, ingreso(&celular, "135790", nuevo(), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    let dos_lineas = por_proxy(&["198.51.100.79", "2001:db8:5:7:ffff:ffff:ffff:ffff"]);
    let r = m
        .ingresar(&dos_lineas, ingreso("900484100", "135790", nuevo(), None))
        .await;
    r.frenado("conexion_frenada", 2_800..=3_001);

    // Al cumplir una hora el error más viejo se acepta uno, no treinta.
    m.adelantar(3_001).await;
    let r = m
        .ingresar(&barrio(1), ingreso("900484101", "135790", nuevo(), None))
        .await;
    r.es(401, "credenciales_invalidas");
    let r = m
        .ingresar(&barrio(2), ingreso("900484102", "135790", nuevo(), None))
        .await;
    r.frenado("conexion_frenada", 400..=600);
    m.no_guarda(&[ROSA, LUIS, "2001:db8", "198.51.100"]).await;
}

/// CA-2, CA-6, CA-8, CA-14: el número ya estaba atacado cuando Rosa crea su bodega, y su app
/// repite el registro porque se le cortó la señal.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn registrarse_con_un_numero_ya_atacado(admin: PgPool) {
    const ROSA: &str = "900485442";
    const PIN: &str = "283916";
    let m = Mundo::nuevo(admin, None);
    let (tienda, atacante) = (red("203.0.113.40"), red("203.0.113.41"));
    let (bodega, suyo) = (id(401), id(41));
    for _ in 0..5 {
        let r = m
            .ingresar(&atacante, ingreso(ROSA, "135790", nuevo(), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    let r = m
        .ingresar(&atacante, ingreso(ROSA, "135790", nuevo(), None))
        .await;
    r.frenado("demasiados_intentos", 1..=900);

    let pedido = registro("Bodega Inventada", ROSA, PIN, suyo);
    let r = m.registrar(&tienda, bodega, pedido.clone()).await;
    let perdido = r.token(201);
    // Repetirlo compara el PIN: espera al número, pero no gasta el cupo de la tienda.
    for _ in 0..12 {
        let r = m.registrar(&tienda, bodega, pedido.clone()).await;
        r.frenado("demasiados_intentos", 1..=900);
    }
    m.adelantar(901).await;
    let r = m.registrar(&tienda, bodega, pedido.clone()).await;
    let pase = r.token(200);

    // Por las dos puertas se llega al mismo tope, y con los de antes del registro van diez.
    let ajeno = registro("Bodega Inventada", ROSA, "135790", nuevo());
    for _ in 0..2 {
        let r = m.registrar(&atacante, bodega, ajeno.clone()).await;
        r.es(409, "celular_registrado");
        let r = m
            .ingresar(&atacante, ingreso(ROSA, "135790", nuevo(), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    let r = m.registrar(&atacante, bodega, ajeno.clone()).await;
    r.es(409, "celular_registrado");
    let r = m.registrar(&atacante, bodega, pedido.clone()).await;
    r.frenado("demasiados_intentos", 86_300..=86_400);
    let r = m
        .ingresar(&atacante, ingreso(ROSA, PIN, nuevo(), None))
        .await;
    r.frenado("demasiados_intentos", 86_300..=86_400);
    for token in [&perdido, &pase] {
        let r = m
            .ingresar(&tienda, ingreso(ROSA, PIN, suyo, Some(token)))
            .await;
        r.token(201);
    }

    // Un número ocupado no gasta el cupo de registros: quedan nueve justos.
    for n in 0..3 {
        let pedido = registro("Bodega Copiona", ROSA, "915027", nuevo());
        let r = m.registrar(&tienda, id(410 + n), pedido).await;
        r.es(409, "celular_registrado");
    }
    let el_de = |n: u128| {
        registro(
            "Bodega Vecina",
            &format!("9004860{n:02}"),
            "915027",
            id(60 + n),
        )
    };
    for n in 0..9 {
        let r = m.registrar(&tienda, id(420 + n), el_de(n)).await;
        r.token(201);
    }
    let mut disfrazada = tienda.clone();
    disfrazada.cabeceras = vec!["192.0.2.77".to_owned()];
    let r = m.registrar(&disfrazada, id(440), el_de(20)).await;
    r.frenado("registros_frenados", 85_300..=85_500);
    assert!(!m.hay_bodega(id(440)).await);
    let r = m.registrar(&tienda, id(420), el_de(0)).await;
    r.frenado("registros_frenados", 85_300..=85_500);
    // Entrar y registrar son cupos distintos, y otra conexión tiene el suyo.
    let r = m
        .ingresar(&tienda, ingreso("900486000", "915027", nuevo(), None))
        .await;
    r.token(201);
    let r = m.registrar(&otra_red(1), id(441), el_de(21)).await;
    r.token(201);

    // Con 27 errores más se llenan los dos: al registrar se informa el de registros.
    for n in 0..27 {
        let celular = format!("9004870{n:02}");
        let r = m
            .ingresar(&tienda, ingreso(&celular, "135790", nuevo(), None))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    let r = m
        .ingresar(&tienda, ingreso("900487050", "135790", nuevo(), None))
        .await;
    r.frenado("conexion_frenada", 3_400..=3_600);
    let r = m.registrar(&tienda, id(440), el_de(20)).await;
    r.frenado("registros_frenados", 85_200..=85_500);

    // Un día después del primero se libera un lugar, no diez.
    m.adelantar(85_500).await;
    m.registrar(&tienda, id(440), el_de(20)).await.token(201);
    let r = m.registrar(&tienda, id(442), el_de(22)).await;
    r.frenado("registros_frenados", 700..=900);

    assert_eq!(
        m.bitacora(bodega).await,
        anotado(&[
            (ROSA, "bodega_registrada", Some(suyo), 1),
            (ROSA, "ingreso", Some(suyo), 3),
            (ROSA, "ingreso_bloqueado", None, 1),
        ])
    );
    m.no_guarda(&[ROSA, &pase, "203.0.113", "Inventada"]).await;
}

/// CA-1, CA-3, CA-4, CA-11, CA-12, CA-14: a Rosa le roban un celular con la sesión abierta y
/// ella cambia su PIN desde el otro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn roban_un_celular_con_la_sesion_abierta(admin: PgPool) {
    const ROSA: &str = "900488604";
    const PIN: &str = "640283";
    const PIN_NUEVO: &str = "917435";
    let mut m = Mundo::nuevo(admin, None);
    let (calle, casa) = (red("203.0.113.50"), red("203.0.113.51"));
    let (robado, suyo, tablet, bodega) = (id(51), id(52), id(53), id(501));
    let pedido = registro("Bodega Inventada", ROSA, PIN, robado);
    let sesion_robada = m.registrar(&casa, bodega, pedido).await.token(201);
    let r = m.ingresar(&casa, ingreso(ROSA, PIN, suyo, None)).await;
    let vieja = r.token(201);
    assert_eq!(m.salir(&vieja).await, 204);
    let r = m
        .ingresar(&casa, ingreso(ROSA, PIN, suyo, Some(&vieja)))
        .await;
    let actual = r.token(201);

    // Cinco errores en total: dos al cambiar el PIN, uno que cuelga y dos al ingresar diciendo
    // que es otro aparato. Lo que da 422 no gasta.
    for _ in 0..2 {
        let r = m
            .cambiar_pin(&calle, &sesion_robada, "135790", PIN_NUEVO)
            .await;
        r.es(403, "pin_actual_errado");
    }
    let cuerpo = json!({ "actual": "135791", "nuevo": PIN_NUEVO });
    m.cortar("PUT", "/v1/pin", &calle, Some(&sesion_robada), cuerpo)
        .await;
    for (anterior, siguiente, codigo) in [
        ("135790", "135790", "pin_igual"),
        ("135790", "488604", "pin_facil"),
        ("123456", "123456", "pin_igual"),
        ("135790", "91743", "pin_invalido"),
        ("13579a", "123456", "pin_invalido"),
    ] {
        let r = m
            .cambiar_pin(&calle, &sesion_robada, anterior, siguiente)
            .await;
        r.es(422, codigo);
    }
    for _ in 0..2 {
        let pedido = ingreso(ROSA, "135790", nuevo(), Some(&sesion_robada));
        let r = m.ingresar(&calle, pedido).await;
        r.es(401, "credenciales_invalidas");
    }
    // Ni acertando, ni cambiando de puerta, ni esperando a que el servidor reinicie.
    for _ in 0..2 {
        let r = m.cambiar_pin(&calle, &sesion_robada, PIN, PIN_NUEVO).await;
        r.frenado("demasiados_intentos", 1..=900);
        let pedido = ingreso(ROSA, PIN, nuevo(), Some(&sesion_robada));
        let r = m.ingresar(&calle, pedido).await;
        r.frenado("demasiados_intentos", 1..=900);
        m.reiniciar();
    }
    let r = m.cambiar_pin(&calle, &sesion_robada, PIN, PIN).await;
    r.es(422, "pin_igual");
    assert_eq!(m.mirar(&sesion_robada).await, 200);
    // Los errores de un conocido no bloquean el número para una tableta nueva.
    let r = m.ingresar(&casa, ingreso(ROSA, PIN, tablet, None)).await;
    let en_tablet = r.token(201);

    let r = m.cambiar_pin(&casa, &actual, PIN, PIN_NUEVO).await;
    assert_eq!(r.estado, 204);
    assert_eq!(m.mirar(&actual).await, 200);
    assert_eq!(m.mirar(&en_tablet).await, 401);
    assert_eq!(m.mirar(&sesion_robada).await, 401);
    assert_eq!(m.salir(&sesion_robada).await, 401);
    let r = m.cambiar_pin(&calle, &sesion_robada, PIN, "250917").await;
    r.es(401, "sesion_cerrada");
    let r = m
        .con_sesion("PUT", "/v1/pin", &calle, &sesion_robada, json!({}))
        .await;
    r.es(400, "pedido_invalido");

    // Los demás tokens ya no prueban nada, tampoco el que se había cerrado con «Salir» en el
    // mismo celular que cambió el PIN: todos caen en la cuenta del número.
    for pase in [&sesion_robada, &vieja, &en_tablet, &sesion_robada, &vieja] {
        let r = m
            .ingresar(&calle, ingreso(ROSA, PIN, suyo, Some(pase)))
            .await;
        r.es(401, "credenciales_invalidas");
    }
    for pase in [&sesion_robada, &vieja, &en_tablet] {
        let pedido = ingreso(ROSA, PIN_NUEVO, suyo, Some(pase));
        let r = m.ingresar(&calle, pedido).await;
        r.frenado("demasiados_intentos", 1..=900);
    }
    // El que lo cambió sale tocando dos veces y vuelve a entrar.
    let (una, dos) = tokio::join!(m.salir(&actual), m.salir(&actual));
    assert!(una == 204 || dos == 204);
    assert!([una, dos].iter().all(|e| [204, 401].contains(e)));
    let pedido = ingreso(ROSA, PIN_NUEVO, suyo, Some(&actual));
    m.ingresar(&calle, pedido).await.token(201);

    assert_eq!(
        m.bitacora(bodega).await,
        anotado(&[
            (ROSA, "bodega_registrada", Some(robado), 1),
            (ROSA, "ingreso", Some(suyo), 3),
            (ROSA, "ingreso", Some(tablet), 1),
            (ROSA, "ingreso_bloqueado", Some(robado), 1),
            (ROSA, "ingreso_bloqueado", None, 1),
            (ROSA, "pin_cambiado", Some(suyo), 1),
            (ROSA, "salida", Some(suyo), 2),
        ])
    );
    m.no_guarda(&[ROSA, &sesion_robada, &actual, "203.0.113"])
        .await;
}

/// CA-2, CA-3, CA-4, CA-14: el número pasa a otra persona y toda su familia entra a la vez,
/// mientras el dueño anterior insiste con su celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_numero_que_cambia_de_manos(admin: PgPool) {
    let _turno = sin_vecinos();
    const NUMERO: &str = "900489775";
    const PIN_ANTES: &str = "150738";
    const PIN_LUIS: &str = "862041";
    const FORMAS: [&str; 4] = [
        "+51 900 489 775",
        "900 489 775",
        "51900489775",
        "900-489-775",
    ];
    let mut m = Mundo::nuevo(admin, None);
    let (vieja, bodega) = (id(601), id(602));
    let (anterior, de_luis) = (id(71), id(72));
    let pedido = registro("Bodega Anterior", NUMERO, PIN_ANTES, anterior);
    let pase_viejo = m.registrar(&otra_red(1), vieja, pedido).await.token(201);
    sqlx::query("UPDATE usuarios SET activo = false WHERE bodega_id = $1")
        .bind(vieja)
        .execute(&m.admin)
        .await
        .unwrap();
    assert_eq!(m.mirar(&pase_viejo).await, 401);
    let pedido = registro("Bodega Inventada", NUMERO, PIN_LUIS, de_luis);
    let pase = m.registrar(&otra_red(2), bodega, pedido).await.token(201);

    // Cuatro errores, uno de ellos cortado a la mitad: el pase de antes no es de esta cuenta.
    for (n, forma) in FORMAS.iter().take(3).enumerate() {
        let token = (n < 2).then_some(pase_viejo.as_str());
        let pedido = ingreso(forma, PIN_ANTES, anterior, token);
        let r = m.ingresar(&otra_red(3), pedido).await;
        r.es(401, "credenciales_invalidas");
    }
    let pedido = ingreso(NUMERO, PIN_ANTES, anterior, Some(&pase_viejo));
    m.cortar("POST", "/v1/sesiones", &otra_red(3), None, pedido)
        .await;

    // Ocho aciertos a la vez con un solo intento libre: entran los ocho. Son de tres celulares: con el
    // del registro y el que entra al final, los cinco que permite el plan (013).
    let mut familia = JoinSet::new();
    for n in 0..8_u32 {
        let pedido = ingreso(
            FORMAS[n as usize % 4],
            PIN_LUIS,
            id(80 + u128::from(n % 3)),
            None,
        );
        let ruta = "/v1/sesiones".to_owned();
        let rutas = m.rutas.clone();
        familia.spawn(enviar(rutas, "POST", ruta, otra_red(10 + n), None, pedido));
    }
    let mut pase_hija = String::new();
    while let Some(r) = familia.join_next().await {
        pase_hija = r.unwrap().token(201);
    }

    // El intento libre sigue siendo uno.
    let pedido = ingreso(FORMAS[3], PIN_ANTES, anterior, Some(&pase_viejo));
    let r = m.ingresar(&otra_red(4), pedido).await;
    r.es(401, "credenciales_invalidas");
    m.reiniciar();
    let pedido = ingreso(NUMERO, PIN_LUIS, anterior, Some(&pase_viejo));
    let r = m.ingresar(&otra_red(5), pedido).await;
    r.frenado("demasiados_intentos", 1..=900);

    // Un celular conocido que dice ser doce distintos a la vez sigue siendo uno.
    let mut conocidos = JoinSet::new();
    for n in 0..12_u32 {
        let pedido = ingreso(NUMERO, PIN_ANTES, nuevo(), Some(&pase));
        let ruta = "/v1/sesiones".to_owned();
        let rutas = m.rutas.clone();
        conocidos.spawn(enviar(rutas, "POST", ruta, otra_red(30 + n), None, pedido));
    }
    let mut estados = BTreeMap::new();
    while let Some(r) = conocidos.join_next().await {
        *estados.entry(r.unwrap().estado).or_insert(0) += 1;
    }
    assert_eq!(estados, BTreeMap::from([(401, 5), (429, 7)]));
    let pedido = ingreso(NUMERO, PIN_LUIS, id(90), Some(&pase_hija));
    m.ingresar(&otra_red(5), pedido).await.token(201);

    // La bodega de antes no se entera de nada.
    assert_eq!(
        m.bitacora(vieja).await,
        anotado(&[(NUMERO, "bodega_registrada", Some(anterior), 1)])
    );
    let mut esperado = anotado(&[
        (NUMERO, "bodega_registrada", Some(de_luis), 1),
        (NUMERO, "ingreso", Some(id(90)), 1),
        (NUMERO, "ingreso_bloqueado", None, 1),
        (NUMERO, "ingreso_bloqueado", Some(de_luis), 1),
    ]);
    for (n, veces) in [(0, 3), (1, 3), (2, 2)] {
        esperado.insert(
            (NUMERO.to_owned(), "ingreso".to_owned(), Some(id(80 + n))),
            veces,
        );
    }
    assert_eq!(m.bitacora(bodega).await, esperado);
    m.no_guarda(&[NUMERO, &pase, &pase_viejo, "198.18"]).await;
}
