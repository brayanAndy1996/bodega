//! CA-8 de la spec 002: ninguna ruta entrega ni cambia datos de otra bodega.
//!
//! Recorre `cliente/openapi.json`. Una ruta nueva, o un identificador nuevo en una ruta que ya
//! existe, hace fallar la prueba hasta que tenga su caso en [`caso`].
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;

use comun::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Las únicas rutas que se usan sin haber entrado.
const ABIERTAS: [&str; 3] = ["salud", "registrar_bodega", "ingresar"];
const METODOS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

struct Pedido {
    metodo: &'static str,
    ruta: String,
    cuerpo: Option<Value>,
}

/// Cómo se prueba una operación.
struct Caso {
    /// Un pedido que a la bodega A le sale bien, con su estado. Lleva datos de B donde el
    /// servidor debe pasarlos por alto.
    propio: (Pedido, u16),
    /// Pedidos con un dato de B, y el campo que lo lleva. Ninguno puede dar 2xx.
    ajenos: Vec<(&'static str, Pedido)>,
}

struct Bodega {
    id: &'static str,
    nombre: &'static str,
    celular: &'static str,
    pin: &'static str,
    dispositivo: &'static str,
    producto: &'static str,
    nombre_producto: &'static str,
    codigo: &'static str,
}

const A: Bodega = Bodega {
    id: "0b0de6a0-0000-4000-8000-00000000000a",
    nombre: "Bodega inventada A",
    celular: "900480317",
    pin: "480216",
    dispositivo: "d1590517-0000-4000-8000-00000000000a",
    producto: "94094c70-0000-4000-8000-00000000000a",
    nombre_producto: "Arroz inventado",
    codigo: "96385074",
};
const B: Bodega = Bodega {
    id: "0b0de6a0-0000-4000-8000-00000000000b",
    nombre: "Bodega ajena B",
    celular: "900480318",
    pin: "480217",
    dispositivo: "d1590517-0000-4000-8000-00000000000b",
    producto: "94094c70-0000-4000-8000-00000000000b",
    nombre_producto: "Yuca ajena",
    codigo: "2413870000014",
};

/// El que crea A en la prueba, y otro que intenta crear con el código de B.
const NUEVO_DE_A: &str = "94094c70-0000-4000-8000-00000000000c";
const OTRO_DE_A: &str = "94094c70-0000-4000-8000-00000000000d";

fn registrar_como(bodega: &str, celular: &str, pin: &str) -> Pedido {
    Pedido {
        metodo: "PUT",
        ruta: format!("/v1/bodegas/{bodega}"),
        cuerpo: Some(json!({
            "nombre": A.nombre, "celular": celular, "pin": pin, "dispositivo": A.dispositivo,
        })),
    }
}

fn ingresar_como(celular: &str, pin: &str) -> Pedido {
    Pedido {
        metodo: "POST",
        ruta: "/v1/sesiones".to_owned(),
        // El dispositivo de B no da acceso a nada: es la excepción de CA-8.
        cuerpo: Some(json!({ "celular": celular, "pin": pin, "dispositivo": B.dispositivo })),
    }
}

/// El caso de cada operación. Toda ruta nueva agrega aquí el suyo.
fn caso(operacion: &str) -> Option<Caso> {
    let nueva = "0b0de6a0-0000-4000-8000-00000000000c";
    let caso = match operacion {
        "salud" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: "/v1/salud".to_owned(),
                    cuerpo: None,
                },
                200,
            ),
            ajenos: vec![],
        },
        "registrar_bodega" => Caso {
            propio: (registrar_como(A.id, A.celular, A.pin), 200),
            ajenos: vec![
                ("bodega_id", registrar_como(B.id, A.celular, A.pin)),
                ("bodega_id", registrar_como(B.id, "900480319", A.pin)),
                ("bodega_id", registrar_como(B.id, B.celular, A.pin)),
                ("celular", registrar_como(A.id, B.celular, A.pin)),
                ("celular", registrar_como(nueva, B.celular, A.pin)),
            ],
        },
        "ingresar" => Caso {
            propio: (ingresar_como(A.celular, A.pin), 201),
            ajenos: vec![("celular", ingresar_como(B.celular, A.pin))],
        },
        "salir" => Caso {
            propio: (
                Pedido {
                    metodo: "DELETE",
                    ruta: format!("/v1/sesiones/actual?bodega_id={}", B.id),
                    cuerpo: Some(json!({ "bodega_id": B.id })),
                },
                204,
            ),
            ajenos: vec![],
        },
        "cambiar_pin" => Caso {
            // Los datos de B sobran: solo cambia el PIN de quien trae la sesión.
            propio: (
                Pedido {
                    metodo: "PUT",
                    ruta: format!("/v1/pin?bodega_id={}", B.id),
                    cuerpo: Some(json!({
                        "actual": A.pin, "nuevo": "480219", "bodega_id": B.id,
                        "celular": B.celular, "dispositivo": B.dispositivo,
                    })),
                },
                204,
            ),
            ajenos: vec![(
                "actual",
                Pedido {
                    metodo: "PUT",
                    ruta: format!("/v1/pin?bodega_id={}", B.id),
                    cuerpo: Some(json!({
                        "actual": B.pin, "nuevo": "480219", "bodega_id": B.id,
                        "celular": B.celular, "dispositivo": B.dispositivo,
                    })),
                },
            )],
        },
        "listar_productos" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: format!("/v1/productos?bodega_id={}", B.id),
                    cuerpo: Some(json!({ "bodega_id": B.id })),
                },
                200,
            ),
            ajenos: vec![],
        },
        "guardar_producto" => {
            let guardar = |producto: &str, codigo: Value, edicion: Value| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/productos/{producto}?bodega_id={}", B.id),
                cuerpo: Some(json!({
                    "codigo": codigo, "nombre": "Producto inventado", "se_vende_por": "unidad",
                    "precio": 100, "edicion": edicion, "bodega_id": B.id,
                })),
            };
            Caso {
                propio: (guardar(NUEVO_DE_A, Value::Null, Value::Null), 201),
                ajenos: vec![
                    ("producto_id", guardar(B.producto, Value::Null, json!(1))),
                    ("codigo", guardar(OTRO_DE_A, json!(B.codigo), Value::Null)),
                ],
            }
        }
        _ => return None,
    };
    Some(caso)
}

/// `(método, ruta, operación)` de todo el contrato.
fn operaciones(openapi: &Value) -> Vec<(String, String, &Value)> {
    let mut lista = Vec::new();
    for (ruta, metodos) in openapi["paths"].as_object().unwrap() {
        for (metodo, operacion) in metodos.as_object().unwrap() {
            if METODOS.contains(&metodo.as_str()) {
                lista.push((metodo.to_uppercase(), ruta.clone(), operacion));
            }
        }
    }
    lista
}

/// Los campos con formato de identificador dentro de un esquema.
fn identificadores_de(
    openapi: &Value,
    nombre: &str,
    esquema: &Value,
    hallados: &mut BTreeSet<String>,
) {
    if let Some(referencia) = esquema["$ref"].as_str() {
        let destino = openapi.pointer(referencia.trim_start_matches('#')).unwrap();
        identificadores_de(openapi, nombre, destino, hallados);
    }
    if esquema["format"] == "uuid" {
        hallados.insert(nombre.to_owned());
    }
    for (campo, propio) in esquema["properties"].as_object().into_iter().flatten() {
        identificadores_de(openapi, campo, propio, hallados);
    }
    if esquema["items"].is_object() {
        identificadores_de(openapi, nombre, &esquema["items"], hallados);
    }
    for variantes in ["oneOf", "anyOf", "allOf"] {
        for variante in esquema[variantes].as_array().into_iter().flatten() {
            identificadores_de(openapi, nombre, variante, hallados);
        }
    }
}

/// Los identificadores que recibe una operación, en la dirección y en el cuerpo.
fn identificadores(openapi: &Value, operacion: &Value) -> BTreeSet<String> {
    let mut hallados = BTreeSet::new();
    for parametro in operacion["parameters"].as_array().into_iter().flatten() {
        let nombre = parametro["name"].as_str().unwrap();
        identificadores_de(openapi, nombre, &parametro["schema"], &mut hallados);
    }
    for contenido in operacion["requestBody"]["content"]
        .as_object()
        .into_iter()
        .flatten()
    {
        identificadores_de(openapi, "cuerpo", &contenido.1["schema"], &mut hallados);
    }
    hallados.remove("dispositivo");
    hallados
}

/// Si una dirección corresponde a una plantilla como `/v1/bodegas/{bodega_id}`.
fn calza(plantilla: &str, ruta: &str) -> bool {
    let camino = ruta.split('?').next().unwrap();
    let (plantilla, camino): (Vec<_>, Vec<_>) =
        (plantilla.split('/').collect(), camino.split('/').collect());
    plantilla.len() == camino.len()
        && plantilla
            .iter()
            .zip(&camino)
            .all(|(p, c)| p == c || (p.starts_with('{') && !c.is_empty()))
}

/// Qué le falta a [`caso`] para cubrir el contrato.
fn faltantes(openapi: &Value) -> Vec<String> {
    let mut faltan = Vec::new();
    for (metodo, ruta, operacion) in operaciones(openapi) {
        let Some(caso) = operacion["operationId"].as_str().and_then(caso) else {
            faltan.push(format!("{metodo} {ruta}: sin caso"));
            continue;
        };
        let pedidos = caso.ajenos.iter().map(|(_, pedido)| pedido);
        for pedido in pedidos.chain([&caso.propio.0]) {
            if pedido.metodo != metodo || !calza(&ruta, &pedido.ruta) {
                faltan.push(format!("{metodo} {ruta}: su caso prueba otra ruta"));
            }
        }
        for campo in identificadores(openapi, operacion) {
            if !caso.ajenos.iter().any(|(cubierto, _)| *cubierto == campo) {
                faltan.push(format!("{metodo} {ruta}: sin caso para {campo}"));
            }
        }
    }
    faltan
}

fn contrato() -> Value {
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../cliente/openapi.json");
    let texto = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("{ruta}: {e}"));
    let contrato: Value = serde_json::from_str(&texto).unwrap();
    // Un archivo atrasado escondería las rutas nuevas del servidor.
    let del_servidor: Value = serde_json::from_str(&servidor::openapi().unwrap()).unwrap();
    assert_eq!(
        contrato["paths"], del_servidor["paths"],
        "cliente/openapi.json está atrasado: corre infra/ci/generados.sh"
    );
    contrato
}

#[test]
fn ca_08_toda_ruta_del_contrato_tiene_su_caso() {
    let contrato = contrato();
    assert!(!operaciones(&contrato).is_empty());
    assert_eq!(faltantes(&contrato), Vec::<String>::new());
}

#[test]
fn ca_08_una_ruta_o_un_identificador_nuevos_se_denuncian() {
    let mut contrato = contrato();
    let id = json!({ "type": "string", "format": "uuid" });
    contrato["paths"]["/v1/ventas/{venta_id}"] = json!({ "get": { "operationId": "ver_venta" } });
    contrato["paths"]["/v1/productos"]["get"]["parameters"] =
        json!([{ "name": "proveedor_id", "in": "query", "schema": id }]);
    contrato["components"]["schemas"]["Ingreso"]["properties"]["lineas"] = json!({
        "type": "array",
        "items": { "type": "object", "properties": { "producto_id": id } }
    });
    assert_eq!(
        faltantes(&contrato),
        [
            "GET /v1/productos: sin caso para proveedor_id",
            "POST /v1/sesiones: sin caso para producto_id",
            "GET /v1/ventas/{venta_id}: sin caso",
        ]
    );
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_sin_token_solo_hay_tres_rutas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let contrato = contrato();
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        let nombre = operacion["operationId"].as_str().unwrap();
        let abierta = ABIERTAS.contains(&nombre);
        // La app sabe por el contrato qué rutas llevan token.
        assert_eq!(operacion["security"].is_null(), abierta, "{metodo} {ruta}");
        if abierta {
            continue;
        }
        let (pedido, _) = caso(nombre).unwrap().propio;
        let respuesta = pedir(&app, pedido.metodo, &pedido.ruta, None, pedido.cuerpo).await;
        assert_eq!(respuesta.par(), SESION_CERRADA, "{metodo} {ruta}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_con_la_sesion_de_a_no_se_toca_nada_de_b(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let mut tokens = Vec::new();
    for bodega in [&A, &B] {
        let cuerpo = json!({
            "nombre": bodega.nombre, "celular": bodega.celular, "pin": bodega.pin,
            "dispositivo": bodega.dispositivo,
        });
        tokens.push(registrar(&app, bodega.id, cuerpo).await.token(201));
        prueba
            .producto(
                bodega.id,
                bodega.producto,
                bodega.codigo,
                bodega.nombre_producto,
                "kilo",
                380,
            )
            .await;
    }
    let mut token_de_a = tokens[0].clone();
    let consulta = format!("SELECT id::text FROM usuarios WHERE bodega_id = '{}'", B.id);
    let dueno_b = prueba.filas(&consulta).await.remove(0);
    let de_b = [
        B.id,
        B.nombre,
        B.celular,
        B.dispositivo,
        B.producto,
        B.nombre_producto,
        B.codigo,
        &dueno_b,
        &tokens[1],
    ];
    let filas_de_b = prueba.foto(Some(B.id)).await;
    assert_eq!(
        filas_de_b.len(),
        5,
        "bodega, dueño, sesión, producto y bitácora"
    );

    let contrato = contrato();
    // Cambiar el PIN de A va al final: cierra sus otras sesiones, y las demás rutas usan el PIN
    // de siempre.
    let mut operaciones = operaciones(&contrato);
    operaciones.sort_by_key(|(_, _, operacion)| operacion["operationId"] == "cambiar_pin");
    for (n, (metodo, ruta, operacion)) in operaciones.into_iter().enumerate() {
        let nombre = operacion["operationId"].as_str().unwrap();
        let caso = caso(nombre).unwrap();
        // Una sesión de A por ruta: «Salir» cierra la suya.
        let token = format!("{n:064x}");
        let huella = Sha256::digest(&token);
        sqlx::query(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             SELECT bodega_id, id, gen_random_uuid(), $1 FROM usuarios WHERE celular = $2",
        )
        .bind(&huella[..])
        .bind(A.celular)
        .execute(&prueba.admin)
        .await
        .unwrap();

        let ajenos = caso.ajenos.into_iter().map(|(campo, p)| (campo, p, None));
        let (propio, estado) = caso.propio;
        for (campo, pedido, estado) in ajenos.chain([("propio", propio, Some(estado))]) {
            let titulo = format!(
                "{metodo} {ruta}, {campo}: {} {:?}",
                pedido.ruta, pedido.cuerpo
            );
            let respuesta = pedir(
                &app,
                pedido.metodo,
                &pedido.ruta,
                Some(&token),
                pedido.cuerpo,
            )
            .await;
            match estado {
                Some(estado) => assert_eq!(respuesta.estado, estado, "{titulo}"),
                // Un 5xx sería un fallo, no un rechazo.
                None => assert!((400..500).contains(&respuesta.estado), "{titulo}"),
            }
            for dato in de_b {
                assert!(!respuesta.texto.contains(dato), "{titulo}: {dato}");
            }
            assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b, "{titulo}");
        }
        if nombre == "cambiar_pin" {
            // La única sesión de A que sigue abierta.
            token_de_a = token;
        }
    }

    // Sin `edicion`, el identificador de un producto de B es en A uno nuevo, y B no cambia.
    let cuerpo = datos(None, "Fideo inventado", 280);
    let respuesta = guardar(&app, &token_de_a, B.producto, cuerpo).await;
    let creado = respuesta.json(201);
    assert_eq!(creado["id"], B.producto);
    assert_eq!(creado["nombre"], "Fideo inventado");
    for dato in de_b {
        assert!(
            dato == B.producto || !respuesta.texto.contains(dato),
            "{dato}: {}",
            respuesta.texto
        );
    }
    assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b);

    // Cada una ve lo suyo, y B sigue con su sesión.
    let sembrado = |bodega: &Bodega| {
        json!({
            "id": bodega.producto, "codigo": bodega.codigo, "nombre": bodega.nombre_producto,
            "se_vende_por": "kilo", "precio": 380, "version": 1, "edicion": 1,
        })
    };
    let de_a = [
        sembrado(&A),
        json!({
            "id": NUEVO_DE_A, "codigo": "2413860000017", "nombre": "Producto inventado",
            "se_vende_por": "unidad", "precio": 100, "version": 2, "edicion": 1,
        }),
        json!({
            "id": B.producto, "codigo": "2413860000024", "nombre": "Fideo inventado",
            "se_vende_por": "unidad", "precio": 280, "version": 3, "edicion": 1,
        }),
    ];
    assert_eq!(
        listar(&app, &token_de_a).await.json(200),
        json!({ "productos": de_a, "hay_mas": false })
    );
    assert_eq!(
        listar(&app, &tokens[1]).await.json(200),
        json!({ "productos": [sembrado(&B)], "hay_mas": false })
    );
}
