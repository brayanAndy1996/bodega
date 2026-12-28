//! Todo cuerpo de la API es un objeto con sus nombres (spec 005, CA-13; `contrato/valores.md`,
//! «Errores nuevos»). Recorre el contrato: una ruta nueva entra sola. Corre sin base, porque el 400
//! va antes que todo. También el tope de cada ruta: 32 KB para vender y 16 KB para las demás (spec
//! 006, `contrato/valores.md`, «Topes»). La foto no es JSON y tiene el suyo (spec 019).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::fotos::{PESO_MAXIMO, mandar as mandar_bytes, ruta_poner};
use comun::*;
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
            let otra = matches!(respuesta.estado, 401 | 422);
            assert!(otra, "{metodo} {ruta}: {}", respuesta.texto);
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
        // Rellenado con espacios. El que cabe se entiende, y se rechaza por otra razón.
        let justo = mandar(&app, &metodo, &ruta, format!("{cuerpo:<tope$}")).await;
        let otra = matches!(justo.estado, 401 | 422);
        assert!(otra, "{metodo} {ruta} de {tope}: {}", justo.texto);
        let de_mas = mandar(&app, &metodo, &ruta, format!("{cuerpo:<0$}", tope + 1)).await;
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
