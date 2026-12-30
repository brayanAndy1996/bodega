//! Escenarios de la spec 013: cada uno junta varios criterios, como en los meses de una familia que
//! entra, sale, pierde un celular y cambia de plan, cada uno contra su propio servidor.
//!
//! Escritos desde `contrato/valores.md`, con datos inventados.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::{
    BODEGA, CELULAR, CLAVE, CREDENCIALES_INVALIDAS, Fallo, PIN, Prueba, Respuesta, SESION_CERRADA,
    SOLO_DUENO, cambiar_pin, efectivo, entregada, id, linea, pedir, registrar, salir, vender,
    venta, yape,
};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480713";
const PIN_NUEVO: &str = "739154";

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_DUENO: &str = "900480826";

const LO_CERRO_EL_DUENO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"El dueño cerró la sesión de este celular."}"#,
);
const ENTRARON_EN_OTRO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez."}"#,
);
const CELULAR_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"celular_no_existe","mensaje":"Ese celular ya no está en tu lista."}"#,
);
/// El de un registro repetido: sin lista.
const TOPE: Fallo = (
    409,
    r#"{"codigo":"tope_de_celulares","mensaje":"Tu bodega ya usa todos los celulares que permite su plan. Para entrar en este, hay que cerrar uno."}"#,
);

/// El `dispositivo` del celular `n`, que dice llamarse «Celular n».
fn aparato(n: u32) -> String {
    format!("d1590517-0000-4000-8000-{:012}", 1300 + n)
}

fn nombre(n: u32) -> String {
    format!("Celular {n}")
}

fn nombres(numeros: &[u32]) -> Vec<String> {
    numeros.iter().map(|&n| nombre(n)).collect()
}

/// Los nombres de esas filas, después de revisar que cada una traiga lo suyo y nada más.
#[track_caller]
fn modelos(celulares: &Value) -> Vec<String> {
    let filas = celulares.as_array().unwrap();
    for fila in filas {
        let mut campos: Vec<_> = fila.as_object().unwrap().keys().collect();
        campos.sort_unstable();
        assert_eq!(
            campos,
            ["entro", "este", "id", "modelo", "persona", "usado"]
        );
        assert!(fila["entro"].as_i64().unwrap() <= fila["usado"].as_i64().unwrap());
    }
    filas
        .iter()
        .map(|f| f["modelo"].as_str().unwrap().to_owned())
        .collect()
}

/// El `id` del celular `n` en esas filas.
#[track_caller]
fn el_id(celulares: &Value, n: u32) -> String {
    let fila = celulares
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["modelo"] == nombre(n));
    fila.unwrap()["id"].as_str().unwrap().to_owned()
}

/// Una bodega y su servidor.
struct Mundo {
    app: Router,
    prueba: Prueba,
}

impl Mundo {
    /// La bodega de siempre, con su dueño y un vendedor. El PIN de los dos es [`PIN`].
    async fn nuevo(conexion: PgConnectOptions) -> Self {
        let prueba = Prueba::nueva(conexion);
        prueba.cuenta(BODEGA, CELULAR).await;
        prueba.vendedor(BODEGA, VENDEDOR).await;
        Self {
            app: prueba.servidor(CLAVE),
            prueba,
        }
    }

    async fn pide_entrar(&self, quien: &str, pin: &str, n: u32, cerrar: Option<&str>) -> Respuesta {
        let mut cuerpo = json!({
            "celular": quien, "pin": pin, "dispositivo": aparato(n), "modelo": nombre(n),
        });
        if let Some(cual) = cerrar {
            cuerpo["cerrar"] = json!(cual);
        }
        pedir(&self.app, "POST", "/v1/sesiones", None, Some(cuerpo)).await
    }

    /// Entra en el celular `n` y da su token.
    async fn entra(&self, quien: &str, n: u32) -> String {
        self.pide_entrar(quien, PIN, n, None).await.token(201)
    }

    /// No entra por el tope, y nada cambia. Da los celulares que ofrece cerrar.
    async fn no_cabe(&self, quien: &str, pin: &str, n: u32, cerrar: Option<&str>) -> Value {
        let antes = self.prueba.foto_sin_intentos().await;
        let r = self.pide_entrar(quien, pin, n, cerrar).await.json(409);
        assert_eq!(self.prueba.foto_sin_intentos().await, antes, "algo cambió");
        let celulares = r["celulares"].clone();
        let mut error = r;
        error.as_object_mut().unwrap().remove("celulares");
        assert_eq!(error, serde_json::from_str::<Value>(TOPE.1).unwrap());
        modelos(&celulares);
        for fila in celulares.as_array().unwrap() {
            assert_eq!(fila["este"], false);
        }
        celulares
    }

    /// Registra la bodega desde el celular `n`; si ya estaba, es repetir el registro.
    async fn registra(&self, n: u32) -> Respuesta {
        let cuerpo = json!({
            "nombre": "Bodega inventada", "celular": CELULAR, "pin": PIN,
            "dispositivo": aparato(n), "modelo": nombre(n),
        });
        registrar(&self.app, BODEGA, cuerpo).await
    }

    /// Lo que ve el dueño: solo la primera fila es el suyo.
    async fn ve(&self, token: &str, tope: u32) -> Value {
        let r = pedir(&self.app, "GET", "/v1/dueno/celulares", Some(token), None).await;
        let r = r.json(200);
        assert_eq!(r["tope"], tope);
        for (i, fila) in r["celulares"].as_array().unwrap().iter().enumerate() {
            assert_eq!(fila["este"], i == 0, "{r}");
        }
        r["celulares"].clone()
    }

    async fn pide_cerrar(&self, token: &str, cual: &str) -> Respuesta {
        let ruta = format!("/v1/dueno/celulares/{cual}");
        pedir(&self.app, "DELETE", &ruta, Some(token), None).await
    }

    /// Cierra uno y da los que quedan.
    async fn cierra(&self, token: &str, cual: &str) -> Vec<String> {
        let r = self.pide_cerrar(token, cual).await.json(200);
        modelos(&r["celulares"])
    }

    async fn mira(&self, token: &str) -> Respuesta {
        pedir(&self.app, "GET", "/v1/productos", Some(token), None).await
    }

    async fn siguen_adentro(&self, tokens: &[&str]) {
        for token in tokens {
            self.mira(token).await.json(200);
        }
    }

    async fn afuera(&self, token: &str, mensaje: Fallo) {
        assert_eq!(self.mira(token).await.par(), mensaje);
    }

    async fn plan(&self, bodega: &str, plan: &str) {
        let orden = format!("UPDATE bodegas SET plan = '{plan}' WHERE id = '{bodega}'");
        self.prueba.sql(&orden).await;
    }

    async fn activo(&self, quien: &str, activo: bool) {
        let orden = format!("UPDATE usuarios SET activo = {activo} WHERE celular = '{quien}'");
        self.prueba.sql(&orden).await;
    }

    /// Hace como si pasara ese tiempo para las sesiones y para los topes.
    async fn pasan(&self, tiempo: &str) {
        self.prueba
            .sql(&format!(
                "UPDATE sesiones SET creada_en = creada_en - interval '{tiempo}',
                        usada_en = usada_en - interval '{tiempo}',
                        cerrada_en = cerrada_en - interval '{tiempo}'"
            ))
            .await;
        self.prueba.pasan(tiempo).await;
    }

    /// Los cierres anotados, `quién|desde cuál|qué cerró`, en orden.
    async fn cierres(&self) -> Vec<String> {
        self.prueba
            .filas(
                "SELECT concat_ws('|', u.celular, b.dispositivo, b.objeto)
                   FROM bitacora b
                   JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
                  WHERE b.accion = 'celular_cerrado' ORDER BY b.en",
            )
            .await
    }
}

fn cierre(desde: u32, cual: &str) -> String {
    format!("{CELULAR}|{}|{cual}", aparato(desde))
}

// --- Escenarios ---

/// Dueño y vendedor comparten el celular 2. Que uno salga no hace lugar mientras el otro siga, y
/// meses después cuenta el uso del celular, no el de cada persona (CA-1, CA-6, CA-10 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_celular_del_mostrador(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    let dueno_1 = casa.entra(CELULAR, 1).await;
    let dueno_2 = casa.entra(CELULAR, 2).await;
    let vende_2 = casa.entra(VENDEDOR, 2).await;
    let vende_3 = casa.entra(VENDEDOR, 3).await;
    let dueno_4 = casa.entra(CELULAR, 4).await;
    let vende_5 = casa.entra(VENDEDOR, 5).await;

    casa.pasan("3 hours").await;
    casa.siguen_adentro(&[&vende_3]).await;
    casa.siguen_adentro(&[&vende_2]).await;
    // Primero el que pregunta; después, los que se acaban de usar y los que entraron al final.
    let lista = casa.ve(&dueno_1, 5).await;
    assert_eq!(modelos(&lista), nombres(&[1, 2, 3, 5, 4]));

    let ofrece = casa.no_cabe(CELULAR, PIN, 6, None).await;
    let mut hay = modelos(&ofrece);
    hay.sort_unstable();
    assert_eq!(hay, nombres(&[1, 2, 3, 4, 5]));

    // El dueño sale del mostrador, pero el vendedor sigue ahí: no se hizo ningún lugar.
    assert_eq!(salir(&casa.app, &dueno_2).await.estado, 204);
    casa.afuera(&dueno_2, SESION_CERRADA).await;
    casa.siguen_adentro(&[&vende_2]).await;
    let ofrece = casa.no_cabe(VENDEDOR, PIN, 6, None).await;
    assert_eq!(ofrece, json!([]));
    // Y volver a entrar ahí tampoco ocupa otro.
    let dueno_2 = casa.entra(CELULAR, 2).await;

    // Ahora salen los dos. Lo ocupa el sexto, y el mostrador ya no cabe.
    assert_eq!(salir(&casa.app, &vende_2).await.estado, 204);
    casa.no_cabe(VENDEDOR, PIN, 6, None).await;
    assert_eq!(salir(&casa.app, &dueno_2).await.estado, 204);
    let vende_6 = casa.entra(VENDEDOR, 6).await;
    casa.no_cabe(CELULAR, PIN, 2, None).await;
    // Sale el 5 y vuelve el mostrador, con los dos.
    assert_eq!(salir(&casa.app, &vende_5).await.estado, 204);
    let dueno_2 = casa.entra(CELULAR, 2).await;
    let vende_2 = casa.entra(VENDEDOR, 2).await;

    // Dos meses después, el mostrador lo usa solo el vendedor. El 4 y el 6 quedan en un cajón.
    casa.pasan("60 days").await;
    casa.siguen_adentro(&[&vende_2]).await;
    casa.siguen_adentro(&[&vende_3]).await;
    casa.siguen_adentro(&[&dueno_1]).await;
    casa.pasan("31 days").await;
    let lista = casa.ve(&dueno_1, 5).await;
    assert_eq!(modelos(&lista), nombres(&[1, 3, 2]));
    for guardado in [&dueno_4, &vende_6, &dueno_2] {
        casa.afuera(guardado, SESION_CERRADA).await;
    }
    casa.siguen_adentro(&[&vende_2, &vende_3]).await;

    // Quedaron dos lugares, y el 4 llega tarde.
    casa.entra(VENDEDOR, 7).await;
    casa.entra(CELULAR, 8).await;
    casa.no_cabe(CELULAR, PIN, 4, None).await;
    let lista = casa.ve(&dueno_1, 5).await;
    assert_eq!(modelos(&lista), nombres(&[1, 8, 7, 3, 2]));
    assert_eq!(casa.cierres().await, Vec::<String>::new());
}

/// Con todo lleno, cambiar el PIN cierra solo las sesiones del dueño y hace lugar donde no quedó
/// nadie más; después entra cerrando el celular que compartía. Cada token recuerda por qué se cerró
/// él, no su celular (CA-1, CA-5, CA-7 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_pin_que_hizo_lugar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    let dueno_1 = casa.entra(CELULAR, 1).await;
    let dueno_2 = casa.entra(CELULAR, 2).await;
    let vende_2 = casa.entra(VENDEDOR, 2).await;
    let dueno_3 = casa.entra(CELULAR, 3).await;
    let vende_4 = casa.entra(VENDEDOR, 4).await;
    let vende_5 = casa.entra(VENDEDOR, 5).await;
    casa.no_cabe(CELULAR, PIN, 6, None).await;

    let r = cambiar_pin(&casa.app, &dueno_1, PIN, PIN_NUEVO).await;
    assert_eq!(r.estado, 204, "{}", r.texto);
    casa.afuera(&dueno_2, SESION_CERRADA).await;
    casa.afuera(&dueno_3, SESION_CERRADA).await;
    casa.siguen_adentro(&[&dueno_1, &vende_2, &vende_4, &vende_5])
        .await;
    let lista = casa.ve(&dueno_1, 5).await;
    assert_eq!(modelos(&lista), nombres(&[1, 5, 4, 2]));

    // Queda un lugar, y lo toma el vendedor. El 3 ya no cabe, y con el PIN viejo ni se entera.
    let vende_6 = casa.entra(VENDEDOR, 6).await;
    let r = casa.pide_entrar(CELULAR, PIN, 3, None).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let ofrece = casa.no_cabe(CELULAR, PIN_NUEVO, 3, None).await;
    assert_eq!(modelos(&ofrece), nombres(&[6, 5, 4, 2, 1]));

    // El vendedor no puede elegir, aunque sepa cuál. El PIN errado tampoco cierra nada.
    let el_2 = el_id(&ofrece, 2);
    let nada = casa.no_cabe(VENDEDOR, PIN, 3, Some(&el_2)).await;
    assert_eq!(nada, json!([]));
    let r = casa.pide_entrar(CELULAR, PIN, 3, Some(&el_2)).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    casa.siguen_adentro(&[&vende_2]).await;

    let r = casa.pide_entrar(CELULAR, PIN_NUEVO, 3, Some(&el_2)).await;
    let nuevo_3 = r.token(201);
    casa.afuera(&vende_2, LO_CERRO_EL_DUENO).await;
    // En ese mismo celular, la del dueño se había cerrado antes, por el PIN.
    casa.afuera(&dueno_2, SESION_CERRADA).await;
    let lista = casa.ve(&nuevo_3, 5).await;
    assert_eq!(modelos(&lista), nombres(&[3, 6, 5, 4, 1]));

    // El que salió no vuelve hasta que haya lugar, y el dueño cierra «otra vez» el mismo.
    casa.no_cabe(VENDEDOR, PIN, 2, None).await;
    let quedan = casa.cierra(&dueno_1, &el_2).await;
    assert_eq!(quedan, nombres(&[1, 3, 6, 5, 4]));
    assert_eq!(casa.cierres().await, [cierre(3, &el_2)]);
    let quedan = casa.cierra(&dueno_1, &el_id(&lista, 5)).await;
    assert_eq!(quedan, nombres(&[1, 3, 6, 4]));
    casa.afuera(&vende_5, LO_CERRO_EL_DUENO).await;
    let otra_vez_2 = casa.entra(VENDEDOR, 2).await;
    casa.siguen_adentro(&[&otra_vez_2, &vende_4, &vende_6, &nuevo_3])
        .await;
    // Volver a entrar no revive lo cerrado, ni le cambia el motivo.
    casa.afuera(&vende_2, LO_CERRO_EL_DUENO).await;
}

/// Se pierde el celular 3 con dos ventas sin enviar. Lo cierran con su identificador de antes, y él
/// entrega una con el token que tenía (spec 014); cambian el PIN, aparece, vuelve a entrar y entrega la
/// otra: cada venta queda una vez. Al final, el dueño cierra el que tiene en la mano (CA-7, CA-9, CA-12
/// y CA-13).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_celular_que_aparecio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    let prueba = &casa.prueba;
    prueba
        .producto(BODEGA, &id(1), "77500131", "Leche inventada", "unidad", 435)
        .await;
    prueba.mover(BODEGA, &id(1), "llegada", "", 20).await;
    let queda = async |token: &str| {
        let r = casa.mira(token).await.json(200);
        r["productos"][0]["stock"].as_i64().unwrap()
    };
    let dueno_1 = casa.entra(CELULAR, 1).await;
    let dueno_2 = casa.entra(CELULAR, 2).await;
    let dueno_3 = casa.entra(CELULAR, 3).await;
    let antes_3 = casa.entra(VENDEDOR, 3).await;
    let id_de_antes = el_id(&casa.ve(&dueno_2, 5).await, 3);
    let vende_3 = casa.entra(VENDEDOR, 3).await;
    assert_ne!(el_id(&casa.ve(&dueno_2, 5).await, 3), id_de_antes);

    let primera = venta(&[linea(1, 2, 435)], efectivo(1000), 870);
    let segunda = venta(&[linea(1, 3, 435)], yape(), 1305);
    let tercera = venta(&[linea(1, 1, 435)], yape(), 435);
    vender(&casa.app, &vende_3, 1, primera.clone())
        .await
        .json(201);

    let quedan = casa.cierra(&dueno_2, &id_de_antes).await;
    assert_eq!(quedan, nombres(&[2, 1]));
    for (token, estado) in [(&dueno_3, 201), (&antes_3, 200), (&vende_3, 200)] {
        casa.afuera(token, LO_CERRO_EL_DUENO).await;
        // Entrega una nueva y repite la que ya estaba, sin ver cuánto hay. Pero ni salir, ni cambiar
        // el PIN, ni cerrar a otro.
        for (v, cuerpo, estado, total) in [(1, &primera, 200, 870), (2, &segunda, estado, 1305)] {
            let r = vender(&casa.app, token, v, cuerpo.clone()).await;
            entregada(&r, estado, v, total);
        }
        let r = salir(&casa.app, token).await;
        assert_eq!(r.par(), LO_CERRO_EL_DUENO);
        let r = cambiar_pin(&casa.app, token, PIN, PIN_NUEVO).await;
        assert_eq!(r.par(), LO_CERRO_EL_DUENO);
        let r = casa.pide_cerrar(token, &id_de_antes).await;
        assert_eq!(r.par(), LO_CERRO_EL_DUENO);
    }
    assert_eq!(queda(&dueno_2).await, 15);

    // El consejo de la app: cambiar también el PIN. A cada uno se le dice lo suyo.
    let r = cambiar_pin(&casa.app, &dueno_2, PIN, PIN_NUEVO).await;
    assert_eq!(r.estado, 204, "{}", r.texto);
    casa.afuera(&dueno_1, SESION_CERRADA).await;
    casa.afuera(&dueno_3, LO_CERRO_EL_DUENO).await;
    // Y corta también esa entrega.
    let r = vender(&casa.app, &dueno_3, 3, tercera.clone()).await;
    assert_eq!(r.par(), LO_CERRO_EL_DUENO);
    assert_eq!(queda(&dueno_2).await, 15);

    // Estaba bajo el mostrador. El PIN del vendedor no cambió, y sale lo que faltaba enviar.
    let vende_3 = casa.entra(VENDEDOR, 3).await;
    for (v, cuerpo) in [(1, primera), (2, segunda)] {
        let r = vender(&casa.app, &vende_3, v, cuerpo).await;
        assert_eq!(r.estado, 200, "{}", r.texto);
    }
    vender(&casa.app, &vende_3, 3, tercera.clone())
        .await
        .json(201);
    let r = vender(&casa.app, &vende_3, 3, tercera).await;
    assert_eq!(r.estado, 200, "{}", r.texto);
    assert_eq!(queda(&vende_3).await, 14);

    let r = casa.pide_entrar(CELULAR, PIN, 3, None).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let r = casa.pide_entrar(CELULAR, PIN_NUEVO, 3, None).await;
    let dueno_3 = r.token(201);
    let lista = casa.ve(&dueno_3, 5).await;
    assert_eq!(modelos(&lista), nombres(&[3, 2]));

    // Cierra el suyo: contesta con los que quedan, ninguno es este, y salen los dos.
    let el_3 = el_id(&lista, 3);
    let r = casa.pide_cerrar(&dueno_3, &el_3).await.json(200);
    assert_eq!(modelos(&r["celulares"]), nombres(&[2]));
    assert_eq!(
        (&r["celulares"][0]["este"], &r["tope"]),
        (&json!(false), &json!(5))
    );
    casa.afuera(&dueno_3, LO_CERRO_EL_DUENO).await;
    casa.afuera(&vende_3, LO_CERRO_EL_DUENO).await;
    assert_eq!(
        casa.cierres().await,
        [cierre(2, &id_de_antes), cierre(3, &el_3)]
    );
    assert_eq!(queda(&dueno_2).await, 14);
}

/// De Negocio a Básico, de vuelta, y otra vez a Básico. Cambiar de plan no cierra a nadie, quien
/// entra saca a los demás celulares y no a quien comparte el suyo, y repetir el registro cumple el
/// mismo tope (CA-1, CA-3, CA-4, CA-5 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_mes_en_basico(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let casa = Mundo {
        app: prueba.servidor(CLAVE),
        prueba,
    };
    let dueno_1 = casa.registra(1).await.token(201);
    casa.prueba.vendedor(BODEGA, VENDEDOR).await;
    let dueno_2 = casa.entra(CELULAR, 2).await;
    let dueno_3 = casa.entra(CELULAR, 3).await;
    let vende_3 = casa.entra(VENDEDOR, 3).await;
    let vende_4 = casa.entra(VENDEDOR, 4).await;
    let vende_5 = casa.entra(VENDEDOR, 5).await;

    casa.plan(BODEGA, "basico").await;
    casa.siguen_adentro(&[&dueno_1, &dueno_2, &dueno_3, &vende_3, &vende_4, &vende_5])
        .await;
    let lista = casa.ve(&dueno_1, 1).await;
    assert_eq!(modelos(&lista), nombres(&[1, 5, 4, 3, 2]));
    let el_2 = el_id(&lista, 2);
    let quedan = casa.cierra(&dueno_1, &el_2).await;
    assert_eq!(quedan, nombres(&[1, 5, 4, 3]));

    // Un vendedor ya no entra en Básico, ni en el celular que comparte (spec 023). Entra el dueño: ahí siguen todos
    // los de antes.
    let r = casa.pide_entrar(VENDEDOR, PIN, 3, None).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let otra_vez_3 = casa.entra(CELULAR, 3).await;
    casa.siguen_adentro(&[&otra_vez_3, &vende_3, &dueno_3])
        .await;
    for token in [&dueno_1, &vende_4, &vende_5] {
        casa.afuera(token, ENTRARON_EN_OTRO).await;
    }
    casa.afuera(&dueno_2, LO_CERRO_EL_DUENO).await;
    assert_eq!(modelos(&casa.ve(&dueno_3, 1).await), nombres(&[3]));

    // De vuelta a Negocio nadie revive. Repetir el registro es otra forma de entrar.
    casa.plan(BODEGA, "negocio").await;
    casa.afuera(&dueno_1, ENTRARON_EN_OTRO).await;
    assert_eq!(modelos(&casa.ve(&dueno_3, 5).await), nombres(&[3]));
    let dueno_1 = casa.registra(1).await.token(200);
    let vende_4 = casa.entra(VENDEDOR, 4).await;
    let vende_5 = casa.entra(VENDEDOR, 5).await;
    let dueno_6 = casa.registra(6).await.token(200);
    let antes = casa.prueba.foto_sin_intentos().await;
    let r = casa.registra(7).await;
    assert_eq!(r.par(), TOPE);
    assert_eq!(casa.prueba.foto_sin_intentos().await, antes);
    let ofrece = casa.no_cabe(CELULAR, PIN, 7, None).await;
    assert_eq!(modelos(&ofrece), nombres(&[6, 5, 4, 1, 3]));
    // Desde uno que ya está, repetirlo sí entra.
    let otra_vez_6 = casa.registra(6).await.token(200);
    casa.siguen_adentro(&[
        &dueno_1,
        &dueno_3,
        &vende_4,
        &vende_5,
        &dueno_6,
        &otra_vez_6,
    ])
    .await;

    // Otra vez en Básico, el mismo registro ya no choca con nadie: los saca.
    casa.plan(BODEGA, "basico").await;
    let dueno_7 = casa.registra(7).await.token(200);
    for token in [
        &dueno_1,
        &dueno_3,
        &vende_3,
        &otra_vez_3,
        &vende_4,
        &vende_5,
        &dueno_6,
        &otra_vez_6,
    ] {
        casa.afuera(token, ENTRARON_EN_OTRO).await;
    }
    // Aquí elegir uno no hace falta: sale porque entró otro, no porque el dueño lo cerró.
    let el_7 = el_id(&casa.ve(&dueno_7, 1).await, 7);
    let r = casa.pide_entrar(CELULAR, PIN, 1, Some(&el_7)).await;
    let dueno_1 = r.token(201);
    casa.afuera(&dueno_7, ENTRARON_EN_OTRO).await;
    casa.afuera(&dueno_2, LO_CERRO_EL_DUENO).await;
    assert_eq!(modelos(&casa.ve(&dueno_1, 1).await), nombres(&[1]));
    assert_eq!(casa.cierres().await, [cierre(1, &el_2)]);
}

/// El vendedor se va, otros ocupan su lugar, y vuelve con sus sesiones sin cerrar: hay más celulares
/// que el tope. Nadie nuevo cabe sin que salga otro, y el dueño nunca queda afuera (CA-1, CA-5, CA-6,
/// CA-10 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_vendedor_que_se_fue_y_volvio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    let dueno_1 = casa.entra(CELULAR, 1).await;
    let dueno_2 = casa.entra(CELULAR, 2).await;
    let vende_2 = casa.entra(VENDEDOR, 2).await;
    let vende_3 = casa.entra(VENDEDOR, 3).await;
    let vende_4 = casa.entra(VENDEDOR, 4).await;
    let dueno_5 = casa.entra(CELULAR, 5).await;
    casa.no_cabe(CELULAR, PIN, 6, None).await;

    casa.activo(VENDEDOR, false).await;
    for token in [&vende_2, &vende_3, &vende_4] {
        casa.afuera(token, SESION_CERRADA).await;
    }
    // El 2 sigue, por el dueño.
    let lista = casa.ve(&dueno_1, 5).await;
    assert_eq!(modelos(&lista), nombres(&[1, 5, 2]));
    let dueno_6 = casa.entra(CELULAR, 6).await;
    let dueno_7 = casa.entra(CELULAR, 7).await;
    casa.no_cabe(CELULAR, PIN, 8, None).await;

    casa.activo(VENDEDOR, true).await;
    casa.siguen_adentro(&[&vende_2, &vende_3, &vende_4]).await;
    let lista = casa.ve(&dueno_1, 5).await;
    assert_eq!(modelos(&lista), nombres(&[1, 7, 6, 5, 4, 3, 2]));
    // Vuelve a entrar en uno de los suyos, y en otro no puede.
    casa.entra(VENDEDOR, 4).await;
    assert_eq!(casa.no_cabe(VENDEDOR, PIN, 8, None).await, json!([]));

    // Al dueño le basta elegir uno: siguen siendo siete.
    let ofrece = casa.no_cabe(CELULAR, PIN, 8, None).await;
    assert_eq!(modelos(&ofrece), nombres(&[4, 7, 6, 5, 3, 2, 1]));
    let el_3 = el_id(&ofrece, 3);
    let r = casa.pide_entrar(CELULAR, PIN, 8, Some(&el_3)).await;
    let dueno_8 = r.token(201);
    let lista = casa.ve(&dueno_8, 5).await;
    assert_eq!(modelos(&lista), nombres(&[8, 4, 7, 6, 5, 2, 1]));
    // Elegir uno que ya salió no hace lugar.
    casa.no_cabe(CELULAR, PIN, 9, Some(&el_3)).await;
    casa.afuera(&vende_3, LO_CERRO_EL_DUENO).await;

    // Se va del todo: a quien ya no trabaja ahí no se le cuenta quién lo cerró.
    casa.activo(VENDEDOR, false).await;
    casa.afuera(&vende_3, SESION_CERRADA).await;
    // Quedan seis. Cerrar uno todavía no alcanza para uno más; cerrar dos, sí.
    let quedan = casa.cierra(&dueno_1, &el_id(&lista, 7)).await;
    assert_eq!(quedan, nombres(&[1, 8, 6, 5, 2]));
    casa.no_cabe(CELULAR, PIN, 9, None).await;
    let quedan = casa.cierra(&dueno_1, &el_id(&lista, 6)).await;
    assert_eq!(quedan, nombres(&[1, 8, 5, 2]));
    let dueno_9 = casa.entra(CELULAR, 9).await;
    casa.siguen_adentro(&[&dueno_1, &dueno_2, &dueno_5, &dueno_8, &dueno_9])
        .await;
    for token in [&dueno_6, &dueno_7] {
        casa.afuera(token, LO_CERRO_EL_DUENO).await;
    }
    assert_eq!(
        casa.cierres().await,
        [
            cierre(8, &el_3),
            cierre(1, &el_id(&lista, 7)),
            cierre(1, &el_id(&lista, 6)),
        ]
    );
}

/// Un mismo celular, el 1, abierto en dos bodegas: una en Negocio y llena, la otra en Básico. Lo que
/// pasa en una no toca a la otra, aunque el `dispositivo` sea el mismo (CA-3, CA-5, CA-7 y CA-14).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_celular_en_dos_bodegas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    casa.prueba.cuenta(OTRA_BODEGA, OTRO_DUENO).await;
    casa.plan(OTRA_BODEGA, "basico").await;
    let mut tokens = Vec::new();
    for n in 1..=5 {
        tokens.push(casa.entra(CELULAR, n).await);
    }

    // El 1 está en la primera, y no cuenta en la otra; ni al revés.
    let otra_1 = casa.entra(OTRO_DUENO, 1).await;
    casa.siguen_adentro(&[&tokens[0], &tokens[4], &otra_1])
        .await;
    let de_la_otra = casa.ve(&otra_1, 1).await;
    assert_eq!(modelos(&de_la_otra), nombres(&[1]));
    let de_la_una = casa.ve(&tokens[1], 5).await;
    assert_eq!(modelos(&de_la_una), nombres(&[2, 5, 4, 3, 1]));
    // El mismo celular tiene otro identificador en cada una, y el de una no sirve en la otra.
    let (en_la_otra, en_la_una) = (el_id(&de_la_otra, 1), el_id(&de_la_una, 1));
    assert_ne!(en_la_otra, en_la_una);
    let antes = casa.prueba.foto_sin_intentos().await;
    for (token, cual) in [(&tokens[0], &en_la_otra), (&otra_1, &en_la_una)] {
        let r = casa.pide_cerrar(token, cual).await;
        assert_eq!(r.par(), CELULAR_NO_EXISTE);
    }
    assert_eq!(casa.prueba.foto_sin_intentos().await, antes);
    casa.no_cabe(CELULAR, PIN, 6, Some(&en_la_otra)).await;

    // A la vez: en una lo cierra el dueño, y en la otra entran con un celular de la primera.
    let (quedan, otra_2) = tokio::join!(
        casa.cierra(&tokens[1], &en_la_una),
        casa.entra(OTRO_DUENO, 2)
    );
    assert_eq!(quedan, nombres(&[2, 5, 4, 3]));
    casa.afuera(&tokens[0], LO_CERRO_EL_DUENO).await;
    casa.afuera(&otra_1, ENTRARON_EN_OTRO).await;
    casa.siguen_adentro(&[&tokens[1], &tokens[2], &tokens[3], &tokens[4], &otra_2])
        .await;

    // El 1 vuelve a la segunda y saca de ahí al 2, que sigue en la primera.
    let otra_1 = casa.entra(OTRO_DUENO, 1).await;
    casa.afuera(&otra_2, ENTRARON_EN_OTRO).await;
    casa.siguen_adentro(&[&tokens[1], &otra_1]).await;
    casa.afuera(&tokens[0], LO_CERRO_EL_DUENO).await;
    // En la primera hay un lugar, y solo uno.
    let una_6 = casa.entra(CELULAR, 6).await;
    casa.no_cabe(CELULAR, PIN, 1, None).await;
    assert_eq!(
        modelos(&casa.ve(&una_6, 5).await),
        nombres(&[6, 5, 4, 3, 2])
    );
    // El vendedor de la primera, desde el celular de la otra: tampoco cabe, ni ve la lista.
    let r = casa.no_cabe(VENDEDOR, PIN, 1, None).await;
    assert_eq!(r, json!([]));
    assert_eq!(casa.cierres().await, [cierre(2, &en_la_una)]);

    // Quien vende no ve ni cierra, aunque tenga el identificador correcto.
    casa.cierra(&una_6, &el_id(&de_la_una, 3)).await;
    let vende_1 = casa.entra(VENDEDOR, 1).await;
    let r = casa.pide_cerrar(&vende_1, &el_id(&de_la_una, 4)).await;
    assert_eq!(r.par(), SOLO_DUENO);
    casa.siguen_adentro(&[&tokens[3], &otra_1]).await;
}
