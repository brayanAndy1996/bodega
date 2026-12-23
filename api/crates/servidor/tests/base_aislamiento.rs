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
    llegada: &'static str,
    correccion: &'static str,
    venta: &'static str,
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
    llegada: "11e6ada0-0000-4000-8000-00000000000a",
    correccion: "c0221660-0000-4000-8000-00000000000a",
    venta: "7e47a000-0000-4000-8000-00000000000a",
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
    llegada: "11e6ada0-0000-4000-8000-00000000000b",
    correccion: "c0221660-0000-4000-8000-00000000000b",
    venta: "7e47a000-0000-4000-8000-00000000000b",
};

/// El que crea A en la prueba, y otro que intenta crear con el código de B.
const NUEVO_DE_A: &str = "94094c70-0000-4000-8000-00000000000c";
const OTRO_DE_A: &str = "94094c70-0000-4000-8000-00000000000d";
/// El que crea A con su costo, y la llegada que anota por la ruta del dueño.
const CON_COSTO_DE_A: &str = "94094c70-0000-4000-8000-00000000000e";
const OTRA_LLEGADA_DE_A: &str = "11e6ada0-0000-4000-8000-00000000000d";
const OTRA_CORRECCION_DE_A: &str = "c0221660-0000-4000-8000-00000000000d";
const COMPRA_DE_A: &str = "11e6ada0-0000-4000-8000-00000000000c";
const OTRA_VENTA_DE_A: &str = "7e47a000-0000-4000-8000-00000000000d";

/// Lo que solo sabe el dueño de B: ni su monto ni su proveedor salen de su bodega.
const PAGADO_DE_B: &str = "7319083";
const PROVEEDOR_DE_B: &str = "Proveedor ajeno";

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

fn datos_de_producto(codigo: Value, edicion: Value) -> Value {
    json!({
        "codigo": codigo, "nombre": "Producto inventado", "se_vende_por": "unidad",
        "precio": 100, "edicion": edicion,
    })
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
            // Un dato de más en el cuerpo se rechaza: los de B que sobran van en la dirección.
            let guardar = |producto: &str, codigo: Value, edicion: Value| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/productos/{producto}?bodega_id={}", B.id),
                cuerpo: Some(datos_de_producto(codigo, edicion)),
            };
            let mut con_bodega = guardar(OTRO_DE_A, Value::Null, Value::Null);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (guardar(NUEVO_DE_A, Value::Null, Value::Null), 201),
                ajenos: vec![
                    ("producto_id", guardar(B.producto, Value::Null, json!(1))),
                    ("codigo", guardar(OTRO_DE_A, json!(B.codigo), Value::Null)),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        "guardar_producto_dueno" => {
            let guardar = |producto: &str, codigo: Value, edicion: Value| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/dueno/productos/{producto}?bodega_id={}", B.id),
                cuerpo: Some(json!({ "datos": datos_de_producto(codigo, edicion), "costo": 55 })),
            };
            let mut con_bodega = guardar(OTRO_DE_A, Value::Null, Value::Null);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (guardar(CON_COSTO_DE_A, Value::Null, Value::Null), 201),
                ajenos: vec![
                    ("producto_id", guardar(B.producto, Value::Null, json!(1))),
                    ("codigo", guardar(OTRO_DE_A, json!(B.codigo), Value::Null)),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        "ver_producto_dueno" => {
            let ver = |producto: &str| Pedido {
                metodo: "GET",
                ruta: format!("/v1/dueno/productos/{producto}?bodega_id={}", B.id),
                cuerpo: None,
            };
            Caso {
                propio: (ver(A.producto), 200),
                ajenos: vec![("producto_id", ver(B.producto))],
            }
        }
        // El identificador de una llegada o de una corrección es de cada bodega: con el de B y un
        // producto propio se anota una nueva (se comprueba al final).
        "recibir_mercaderia" | "recibir_mercaderia_dueno" => {
            let dueno = operacion == "recibir_mercaderia_dueno";
            let recibir = |llegada: &str, producto: &str, cantidad: i64| {
                let datos = json!({
                    "producto_id": producto, "se_vende_por": "kilo", "cantidad": cantidad,
                });
                let (ruta, cuerpo) = if dueno {
                    let pagado = PAGADO_DE_B.parse().ok();
                    let cuerpo = compra(datos, pagado, Some("Proveedor de A"));
                    ("dueno/llegadas", cuerpo)
                } else {
                    ("llegadas", datos)
                };
                Pedido {
                    metodo: "PUT",
                    ruta: format!("/v1/{ruta}/{llegada}?bodega_id={}", B.id),
                    cuerpo: Some(cuerpo),
                }
            };
            let propia = if dueno { COMPRA_DE_A } else { A.llegada };
            // La misma llegada de B, tal como se anotó: no puede decir «ya estaba».
            let mut la_de_b = recibir(B.llegada, B.producto, 24_000);
            if dueno {
                la_de_b.cuerpo = la_de_b.cuerpo.map(|c| con(c, "proveedor", PROVEEDOR_DE_B));
            }
            let mut mia = recibir(propia, A.producto, 1_000);
            if dueno {
                mia.cuerpo = mia.cuerpo.map(|c| con(c, "pagado", 4_200));
            }
            Caso {
                propio: (mia, 201),
                ajenos: vec![
                    ("llegada_id", la_de_b),
                    ("producto_id", recibir(OTRA_LLEGADA_DE_A, B.producto, 1_000)),
                ],
            }
        }
        "corregir_stock" => {
            let corregir = |correccion: &str, producto: &str, habia: i64, hay: i64| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/correcciones/{correccion}?bodega_id={}", B.id),
                cuerpo: Some(json!({
                    "producto_id": producto, "se_vende_por": "kilo", "habia": habia, "hay": hay,
                    "motivo": "conteo",
                })),
            };
            Caso {
                propio: (corregir(A.correccion, A.producto, 0, 2_500), 201),
                ajenos: vec![
                    (
                        "correccion_id",
                        corregir(B.correccion, B.producto, 24_000, 23_500),
                    ),
                    (
                        "producto_id",
                        corregir(OTRA_CORRECCION_DE_A, B.producto, 23_500, 1_000),
                    ),
                ],
            }
        }
        // Como el de una llegada, el identificador de una venta es de cada bodega.
        "vender" => {
            let vender_lineas = |id: &str, lineas: &[Value]| {
                let total = 200 * i64::try_from(lineas.len()).unwrap();
                Pedido {
                    metodo: "PUT",
                    ruta: format!("/v1/ventas/{id}?bodega_id={}", B.id),
                    cuerpo: Some(venta(lineas, efectivo(1_000), total)),
                }
            };
            let vender = |id: &str, productos: &[&str]| {
                let lineas: Vec<Value> = productos
                    .iter()
                    .map(|producto| con(linea(1, 2, 100), "producto_id", *producto))
                    .collect();
                vender_lineas(id, &lineas)
            };
            // S/ 2.00 de cada uno, por peso y por monto: los dos van por kilo.
            let peso = |producto: &str| con(por_peso(1, 526, 380), "producto_id", producto);
            let monto = |producto: &str| con(por_monto(1, 200, 380), "producto_id", producto);
            let mut con_bodega = vender(OTRA_VENTA_DE_A, &[A.producto]);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                // El que A creó por su ruta, que va antes que esta en el contrato.
                propio: (vender(A.venta, &[NUEVO_DE_A]), 201),
                ajenos: vec![
                    // La misma venta de B: no puede decir «ya estaba».
                    ("venta_id", vender(B.venta, &[B.producto])),
                    ("producto_id", vender(OTRA_VENTA_DE_A, &[B.producto])),
                    (
                        "producto_id",
                        vender(OTRA_VENTA_DE_A, &[A.producto, B.producto]),
                    ),
                    (
                        "producto_id",
                        vender_lineas(OTRA_VENTA_DE_A, &[peso(B.producto)]),
                    ),
                    (
                        "producto_id",
                        vender_lineas(OTRA_VENTA_DE_A, &[monto(B.producto)]),
                    ),
                    (
                        "producto_id",
                        vender_lineas(
                            OTRA_VENTA_DE_A,
                            &[otro_monto(200), monto(A.producto), peso(B.producto)],
                        ),
                    ),
                    // Con el identificador de la venta de B, tampoco.
                    ("venta_id", vender_lineas(B.venta, &[peso(B.producto)])),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        // Otro parámetro no hace nada: el de B sobra.
        "listar_ventas" => {
            let listar = |despues_de: &str| Pedido {
                metodo: "GET",
                ruta: format!("/v1/ventas?despues_de={despues_de}&bodega_id={}", B.id),
                cuerpo: None,
            };
            Caso {
                propio: (listar(A.venta), 200),
                ajenos: vec![("despues_de", listar(B.venta))],
            }
        }
        "ver_venta" => {
            let ver = |id: &str| Pedido {
                metodo: "GET",
                ruta: format!("/v1/ventas/{id}?bodega_id={}", B.id),
                cuerpo: None,
            };
            Caso {
                propio: (ver(A.venta), 200),
                ajenos: vec![("venta_id", ver(B.venta))],
            }
        }
        "anular_venta" => {
            let anular = |id: &str| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/ventas/{id}/anulacion?bodega_id={}", B.id),
                cuerpo: Some(json!({ "hora": reloj() })),
            };
            let mut con_bodega = anular(A.venta);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (anular(A.venta), 201),
                ajenos: vec![("venta_id", anular(B.venta)), ("bodega_id", con_bodega)],
            }
        }
        _ => return None,
    };
    Some(caso)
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
    contrato["paths"]["/v1/ventas/{venta_id}"]["delete"] = json!({ "operationId": "borrar_venta" });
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
            "DELETE /v1/ventas/{venta_id}: sin caso",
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
    // B anotó su yuca por las rutas: 24 kilos con su costo, después contó y al final vendió.
    let llegada_de_b = caso("recibir_mercaderia_dueno").unwrap().ajenos.remove(0).1;
    let correccion_de_b = caso("corregir_stock").unwrap().ajenos.remove(0).1;
    let venta_de_b = caso("vender").unwrap().ajenos.remove(0).1;
    for pedido in [llegada_de_b, correccion_de_b, venta_de_b] {
        let respuesta = poner(&app, &tokens[1], &pedido.ruta, pedido.cuerpo.unwrap()).await;
        respuesta.json(201);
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
        B.llegada,
        B.correccion,
        B.venta,
        PAGADO_DE_B,
        PROVEEDOR_DE_B,
        &dueno_b,
        &tokens[1],
    ];
    let filas_de_b = prueba.foto(Some(B.id)).await;
    assert_eq!(
        filas_de_b.len(),
        13,
        "bodega, dueño, sesión, producto, 2 del libro, costo, compra, 3 de bitácora, venta y línea"
    );

    let contrato = contrato();
    // Ver la venta de A y anularla van después de venderla. Cambiar el PIN va al final: cierra sus
    // otras sesiones, y las demás rutas usan el PIN de siempre.
    let mut operaciones = operaciones(&contrato);
    operaciones.sort_by_key(
        |(_, _, operacion)| match operacion["operationId"].as_str() {
            Some("cambiar_pin") => 2,
            Some("listar_ventas" | "ver_venta" | "anular_venta") => 1,
            _ => 0,
        },
    );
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
    // Lo mismo con los de su llegada, su corrección y su venta: en A son nuevos.
    let suyo = |hay: i64| {
        json!({
            "producto_id": B.producto, "se_vende_por": "unidad", "habia": 5, "hay": hay,
            "motivo": "conteo",
        })
    };
    let llega = json!({ "producto_id": B.producto, "se_vende_por": "unidad", "cantidad": 5 });
    for (ruta, cuerpo) in [
        (
            format!("/v1/dueno/llegadas/{}", B.llegada),
            compra(llega, None, None),
        ),
        (format!("/v1/correcciones/{}", B.correccion), suyo(4)),
        (
            format!("/v1/ventas/{}", B.venta),
            venta(
                &[con(linea(1, 1, 280), "producto_id", B.producto)],
                yape(),
                280,
            ),
        ),
        // Y anular la suya no toca la de B, que tiene el mismo identificador.
        (
            format!("/v1/ventas/{}/anulacion", B.venta),
            json!({ "hora": reloj() }),
        ),
    ] {
        let respuesta = poner(&app, &token_de_a, &ruta, cuerpo).await;
        respuesta.json(201);
        for dato in de_b {
            assert!(
                [B.producto, B.venta].contains(&dato) || !respuesta.texto.contains(dato),
                "{ruta}, {dato}: {}",
                respuesta.texto
            );
        }
    }
    assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b);

    // Cada una ve lo suyo, y B sigue con su sesión.
    let sembrado = |bodega: &Bodega, stock: i64, version: i64| {
        json!({
            "id": bodega.producto, "codigo": bodega.codigo, "nombre": bodega.nombre_producto,
            "se_vende_por": "kilo", "precio": 380, "stock": stock, "contado": true,
            "version": version, "edicion": 1,
        })
    };
    let creado = |id: &str, codigo: &str, nombre: &str, precio: i64, version: i64| {
        json!({
            "id": id, "codigo": codigo, "nombre": nombre, "se_vende_por": "unidad",
            "precio": precio, "stock": 0, "contado": false, "version": version, "edicion": 1,
        })
    };
    // En el orden del contrato: contó 2.5 kg, compró 1 kg, creó uno con costo, recibió 1 kg,
    // creó otro, vendió 2 de ese y los devolvió al anular. Del fideo vendió 1 y también la anuló.
    let mut fideo = creado(B.producto, "2413860000031", "Fideo inventado", 280, 13);
    fideo["stock"] = json!(4);
    fideo["contado"] = json!(true);
    let vendido = creado(NUEVO_DE_A, "2413860000024", "Producto inventado", 100, 8);
    let de_a = [
        creado(
            CON_COSTO_DE_A,
            "2413860000017",
            "Producto inventado",
            100,
            4,
        ),
        sembrado(&A, 4_500, 5),
        vendido,
        fideo,
    ];
    assert_eq!(
        listar(&app, &token_de_a).await.json(200),
        json!({ "productos": de_a, "hay_mas": false })
    );
    assert_eq!(
        listar(&app, &tokens[1]).await.json(200),
        json!({ "productos": [sembrado(&B, 23_500, 3)], "hay_mas": false })
    );
}
