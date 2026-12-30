//! Todo cuerpo de la API es un objeto con sus nombres (spec 005, CA-13; `contrato/valores.md`,
//! «Errores nuevos»). Recorre el contrato: una ruta nueva entra sola. Corre sin base, porque el 400
//! va antes que todo. También el tope de cada ruta: 32 KB para vender y 16 KB para las demás (spec
//! 006, `contrato/valores.md`, «Topes»). La foto no es JSON y tiene el suyo (spec 019).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::convert::Infallible;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::fotos::{PESO_MAXIMO, mandar as mandar_bytes, ruta_poner};
use comun::panel::{INGRESO, SIN_SESION_DEL_PANEL};
use comun::*;
use hyper::body::{Bytes, Frame};
use serde_json::{Value, json};

const ID: &str = "94094c70-0000-4000-8000-000000000001";

async fn mandar(app: &Router, metodo: &str, ruta: &str, cuerpo: String) -> Respuesta {
    let ruta: Vec<&str> = ruta
        .split('/')
        .map(|parte| if parte.starts_with('{') { ID } else { parte })
        .collect();
    let pedido = Request::builder()
        .method(metodo)
        .uri(ruta.join("/"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(cuerpo))
        .unwrap();
    enviar(app, pedido).await
}

/// Todas las formas de ordenar `valores`: el contrato no dice en qué orden los lee el servidor.
fn ordenes(valores: &[Value]) -> Vec<Vec<Value>> {
    if valores.is_empty() {
        return vec![vec![]];
    }
    let mut todos = Vec::new();
    for n in 0..valores.len() {
        let mut resto = valores.to_vec();
        let primero = resto.remove(n);
        for mut orden in ordenes(&resto) {
            orden.insert(0, primero.clone());
            todos.push(orden);
        }
    }
    todos
}

/// Un cuerpo que se entiende, con lo opcional en nulo. Si lleva un celular, no sirve: así se
/// responde 422 sin ir a la base.
fn cuerpo_de(contrato: &Value, esquema: &Value) -> serde_json::Map<String, Value> {
    let nombre = esquema["$ref"].as_str().unwrap().trim_start_matches('#');
    let campos = &contrato.pointer(nombre).unwrap()["properties"];
    let mut cuerpo = ejemplo(contrato, esquema, ID).as_object().unwrap().clone();
    // El de anular un pago va vacío: no tiene ninguno.
    for (campo, _) in campos.as_object().into_iter().flatten() {
        cuerpo.entry(campo.clone()).or_insert(Value::Null);
    }
    if let Some(celular) = cuerpo.get_mut("celular") {
        *celular = json!("1");
    }
    cuerpo
}

/// Se entendió, y se rechaza por otra razón: falta la sesión o algo no cumple. Para entrar al panel no hay
/// nada que revisar antes de la base, que aquí no está (spec 020).
#[track_caller]
fn se_entendio(metodo: &str, ruta: &str, respuesta: &Respuesta) {
    if ruta == INGRESO {
        assert_eq!(respuesta.par(), NO_DISPONIBLE, "{metodo} {ruta}");
    } else {
        let otra = matches!(respuesta.estado, 401 | 422);
        assert!(otra, "{metodo} {ruta}: {}", respuesta.texto);
    }
}

#[tokio::test]
async fn ca_13_un_cuerpo_que_no_es_un_objeto_da_400() {
    let app = sin_base();
    let contrato = contrato();
    let (mut con_cuerpo, mut aceptados) = (0, Vec::new());
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        let esquema = &operacion["requestBody"]["content"]["application/json"]["schema"];
        if esquema.is_null() {
            continue;
        }
        con_cuerpo += 1;
        let cuerpo = cuerpo_de(&contrato, esquema);
        // El objeto sí se entiende, también con espacios delante: se rechaza por otra razón.
        let objeto = Value::from(cuerpo.clone()).to_string();
        for objeto in [objeto.clone(), format!(" \r\n\t{objeto}\n")] {
            let respuesta = mandar(&app, &metodo, &ruta, objeto).await;
            se_entendio(&metodo, &ruta, &respuesta);
        }

        let valores: Vec<Value> = cuerpo.values().cloned().collect();
        let mut malos: Vec<String> = ordenes(&valores)
            .into_iter()
            .map(|orden| Value::from(orden).to_string())
            .collect();
        let con_espacios: Vec<String> = malos.iter().map(|m| format!(" \r\n\t{m}")).collect();
        malos.extend(con_espacios);
        malos.push(json!([cuerpo]).to_string());
        malos.push(Value::from(objeto).to_string());
        malos.extend(["[]", "null", "7", "2.5", "true", "\"texto\"", "\"\""].map(str::to_owned));
        for malo in malos {
            let respuesta = mandar(&app, &metodo, &ruta, malo.clone()).await;
            if respuesta.par() != PEDIDO_INVALIDO {
                aceptados.push(format!("{metodo} {ruta} {malo}: {}", respuesta.estado));
                break;
            }
        }
    }
    assert!(con_cuerpo >= 9, "solo encontró {con_cuerpo}");
    assert!(aceptados.is_empty(), "{aceptados:#?}");
}

/// Sin cuerpo, vacío o solo con espacios, diga o no que es JSON: el mismo 400 donde hace falta uno. Las dos
/// rutas del panel que no llevan pasan, y contestan que falta la sesión (spec 021, `plan.md`, «Ojo»).
#[tokio::test]
async fn ca_13_sin_cuerpo_es_400_solo_donde_hace_falta() {
    let app = sin_base();
    let contrato = contrato();
    let (mut con_cuerpo, mut sin_cuerpo, mut mal) = (0, Vec::new(), Vec::new());
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        let contenido = &operacion["requestBody"]["content"];
        let es_json = !contenido["application/json"].is_null();
        // La foto no es JSON: tiene su propia prueba.
        if !matches!(&*metodo, "POST" | "PUT") || (!es_json && !contenido.is_null()) {
            continue;
        }
        let camino: Vec<&str> = ruta
            .split('/')
            .map(|parte| if parte.starts_with('{') { ID } else { parte })
            .collect();
        let vacio = pedir(&app, &metodo, &camino.join("/"), None, None).await;
        let mut respuestas = vec![vacio, mandar(&app, &metodo, &ruta, String::new()).await];
        let esperado = if es_json {
            con_cuerpo += 1;
            respuestas.push(mandar(&app, &metodo, &ruta, " \r\n\t".to_owned()).await);
            PEDIDO_INVALIDO
        } else {
            sin_cuerpo.push(operacion["operationId"].as_str().unwrap().to_owned());
            SIN_SESION_DEL_PANEL
        };
        for r in respuestas {
            if r.par() != esperado {
                mal.push(format!("{metodo} {ruta}: {} {}", r.estado, r.texto));
            }
        }
    }
    assert!(con_cuerpo >= 20, "solo encontró {con_cuerpo}");
    assert_eq!(
        sin_cuerpo,
        ["panel_crear_codigo_de_pin", "panel_liberar_numero"]
    );
    assert!(mal.is_empty(), "{mal:#?}");
}

#[tokio::test]
async fn topes_solo_vender_llega_a_32_kb() {
    let app = sin_base();
    let contrato = contrato();
    let mut medidas = Vec::new();
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        let esquema = &operacion["requestBody"]["content"]["application/json"]["schema"];
        if esquema.is_null() {
            continue;
        }
        let vende = operacion["operationId"] == "vender";
        let tope = if vende { 32_768 } else { 16_384 };
        let cuerpo = Value::from(cuerpo_de(&contrato, esquema)).to_string();
        // Rellenado con espacios hasta ese peso: se cuentan bytes, y una tilde son dos. El que cabe se entiende, y
        // se rechaza por otra razón.
        let de_peso = |peso: usize| format!("{cuerpo}{}", " ".repeat(peso - cuerpo.len()));
        let justo = mandar(&app, &metodo, &ruta, de_peso(tope)).await;
        se_entendio(&metodo, &ruta, &justo);
        let de_mas = mandar(&app, &metodo, &ruta, de_peso(tope + 1)).await;
        assert_eq!(de_mas.par(), PEDIDO_INVALIDO, "{metodo} {ruta}");
        medidas.push(tope);
    }
    assert!(medidas.len() >= 9, "solo encontró {medidas:?}");
    assert_eq!(medidas.iter().filter(|tope| **tope == 32_768).count(), 1);
}

/// La foto pasa entera hasta su ruta, que primero mira la sesión: ni el tope de 16 KB ni la llave de
/// los demás cuerpos la alcanzan. Que pese de más es un 422, y va después (spec 019, «Orden al poner»).
#[tokio::test]
async fn topes_la_foto_no_pasa_por_los_de_los_demas() {
    let app = sin_base();
    let foto = [&[0xFF, 0xD8, 0xFF], vec![7; PESO_MAXIMO].as_slice()].concat();
    for peso in [0, 3, 16_384, 16_385, PESO_MAXIMO, PESO_MAXIMO + 1] {
        let cuerpo = foto[..peso].to_vec();
        let ruta = ruta_poner(1, 1, None);
        let respuesta = mandar_bytes(&app, "PUT", &ruta, None, cuerpo).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "{peso}");
    }
    // En las demás rutas no entra, tampoco en las que se le parecen.
    for ruta in [
        format!("/v1/productos/{ID}"),
        format!("/v1/dueno/productos/{ID}"),
        format!("/v1/ventas/{ID}"),
    ] {
        let respuesta = mandar_bytes(&app, "PUT", &ruta, None, foto[..1_000].to_vec()).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{ruta}");
    }
}

/// Un envío de ese tamaño, en trozos de 16 KB, que cuenta lo que se recibió de él.
struct Contado {
    quedan: usize,
    recibido: Arc<AtomicUsize>,
}

const TROZO: usize = 16 * 1024;

impl hyper::body::Body for Contado {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        let trozo = self.quedan.min(TROZO);
        if trozo == 0 {
            return Poll::Ready(None);
        }
        self.quedan -= trozo;
        self.recibido.fetch_add(trozo, Ordering::SeqCst);
        Poll::Ready(Some(Ok(Frame::data(Bytes::from(vec![7; trozo])))))
    }
}

/// De una foto que se rechaza se sigue recibiendo, para que a quien sube despacio le llegue la respuesta,
/// pero 1 MB como máximo: si no, cualquiera ocuparía la conexión con un envío sin fin (spec 019, «Topes»).
#[tokio::test]
async fn topes_de_una_foto_rechazada_se_recibe_1_mb() {
    const MEGA: usize = 1_048_576;
    let app = sin_base();
    for (envia, recibe) in [
        (0, 0),
        (TROZO, TROZO),
        (MEGA - TROZO, MEGA - TROZO),
        (MEGA, MEGA),
        (MEGA + TROZO, MEGA),
        (8 * MEGA, MEGA),
    ] {
        let recibido = Arc::new(AtomicUsize::new(0));
        let cuerpo = Body::new(Contado {
            quedan: envia,
            recibido: Arc::clone(&recibido),
        });
        // Sin sesión: se rechaza antes de recibir nada, y sin ir a la base.
        let respuesta = mandar_bytes(&app, "PUT", &ruta_poner(1, 1, None), None, cuerpo).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "de {envia}");
        assert_eq!(recibido.load(Ordering::SeqCst), recibe, "de {envia}");
    }
}

/// Spec 023, CA-13: un nombre de persona o un proveedor no llegan a un registro, a un error ni al mensaje de una
/// prueba por mostrar una respuesta con `Debug`. En las respuestas de verdad sí van.
#[test]
fn ca_13_el_debug_no_trae_nombres() {
    let id: uuid::Uuid = ID.parse().unwrap();
    let celular = contratos::CelularAbierto {
        id,
        modelo: Some("Marca inventada 7".to_owned()),
        entro: 1,
        usado: 2,
        este: false,
        persona: Some("María".to_owned()),
    };
    let compra = contratos::Compra {
        id,
        producto_id: id,
        nombre: "Leche inventada".to_owned(),
        se_vende_por: contratos::SeVendePor::Unidad,
        cantidad: 10,
        pagado: None,
        proveedor: Some("Distribuidora de Zutano".to_owned()),
        dia: "2026-12-22".to_owned(),
        anoto: Some("María".to_owned()),
    };
    let tope = contratos::TopeDeCelulares {
        codigo: contratos::CodigoError::TopeDeCelulares,
        mensaje: "Texto inventado".to_owned(),
        celulares: vec![celular.clone()],
    };
    for (que, mostrado, enviado) in [
        (
            "CelularAbierto",
            format!("{celular:?} {celular:#?}"),
            json!(celular),
        ),
        (
            "TopeDeCelulares",
            format!("{tope:?} {tope:#?}"),
            json!(tope),
        ),
        ("Compra", format!("{compra:?} {compra:#?}"), json!(compra)),
    ] {
        assert!(
            mostrado.contains(ID),
            "{que} tiene que decir cuál es: {mostrado}"
        );
        for secreto in ["María", "Zutano"] {
            assert!(!mostrado.contains(secreto), "{que}: {mostrado}");
        }
        assert!(enviado.to_string().contains("María"), "{que}: {enviado}");
    }
}
