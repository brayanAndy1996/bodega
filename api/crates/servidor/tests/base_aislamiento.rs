//! CA-8 de la spec 002: ninguna ruta entrega ni cambia datos de otra bodega.
//!
//! Recorre `cliente/openapi.json`. Una ruta nueva, o un identificador nuevo en una ruta que ya
//! existe, hace fallar la prueba hasta que tenga su caso en [`caso`].
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;

use axum::Router;
use comun::fotos::{Disco, es_la, foto_id, jpeg, mandar, ruta_foto, ver_en};
use comun::panel::{
    BUSCAR, CLAVE_ERRADA, DEL_PANEL, EJEMPLO, INGRESO, SALIDA, SIN_SESION_DEL_PANEL, activacion_id,
    datos_de_activacion, ingreso_del_panel,
};
use comun::pin::{AYUDA, OLVIDADO, con_codigo};
use comun::vendedores::{VENDEDORES, datos_de_vendedor};
use comun::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Las únicas rutas que se usan sin haber entrado.
const ABIERTAS: [&str; 6] = [
    "salud",
    "registrar_bodega",
    "ingresar",
    "ayuda",
    "crear_pin_con_codigo",
    "panel_ingresar",
];

struct Pedido {
    metodo: &'static str,
    ruta: String,
    cuerpo: Option<Value>,
}

impl Pedido {
    /// La foto no va en JSON: su pedido no dice `cuerpo`, y aquí se le pone una que sirve. Liberar un
    /// número tampoco lo dice, porque no lleva.
    async fn enviar(self, app: &Router, token: Option<&str>) -> Respuesta {
        if self.metodo == "PUT" && self.cuerpo.is_none() && self.ruta.contains("/foto/") {
            return mandar(app, "PUT", &self.ruta, token, jpeg(FOTO_DE_A)).await;
        }
        pedir(app, self.metodo, &self.ruta, token, self.cuerpo).await
    }
}

/// Cómo se prueba una operación.
struct Caso {
    /// Un pedido que a la bodega A le sale bien, con su estado. Lleva datos de B donde el
    /// servidor debe pasarlos por alto. En el panel ninguna sesión de bodega sirve: su estado es 401.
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
    cliente: &'static str,
    nombre_cliente: &'static str,
    celular_cliente: &'static str,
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
    cliente: "c11e27e0-0000-4000-8000-00000000000a",
    nombre_cliente: "Clienta de A",
    celular_cliente: "900480370",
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
    cliente: "c11e27e0-0000-4000-8000-000000000011",
    nombre_cliente: "Persona ajena",
    celular_cliente: "900480371",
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

/// La venta que B le fió a su cliente, y su fila en la cuenta. [`Prueba::fiado`] les pone el número.
const FIADO_DE_B: u32 = 77;
/// El cliente de B, con el número de `comun`.
const CLIENTE_DE_B: u32 = 11;

/// El de A que ya debía S/ 5.00 antes de empezar, y el pago que se le anota.
const DEUDOR_DE_A: u32 = 12;
const FIADO_DE_A: u32 = 78;
const PAGO_DE_A: u32 = 1;
/// Lo que el cliente de B pagó.
const PAGO_DE_B: u32 = 77;

/// El celular abierto de B, como lo nombra la lista, y su modelo.
const ABIERTO_DE_B: &str = "5e510000-0000-4000-8000-00000000000b";
const MODELO_DE_B: &str = "Marca ajena 7";
/// Dos de A: el que cierra desde la lista y el que cierra al ingresar.
const ABIERTO_DE_A: &str = "5e510000-0000-4000-8000-00000000000a";
const OTRO_ABIERTO_DE_A: &str = "5e510000-0000-4000-8000-00000000000c";

/// Crear con el identificador de B sale bien: en A es uno nuevo, igual que el de una llegada. No cabe
/// entre los ajenos, que no pueden salir bien, y se comprueba al final de la prueba.
const NUEVO_AL_FINAL: [(&str, &str); 4] = [
    ("crear_cliente", "cliente_id"),
    ("poner_foto", "foto_id"),
    ("anotar_gasto", "gasto_id"),
    ("agregar_vendedor", "vendedor_id"),
];

/// La vendedora de A que ya tiene acceso, la que agrega en la prueba, y el de B (spec 023).
const VENDEDORA_DE_A: &str = "5e4dedae-0000-4000-8000-00000000000a";
const CELULAR_DE_SU_VENDEDORA: &str = "900480360";
const NUEVA_DE_A: &str = "5e4dedae-0000-4000-8000-00000000000c";
const CELULAR_DE_LA_NUEVA: &str = "900480362";
const VENDEDOR_DE_B: &str = "5e4dedae-0000-4000-8000-00000000000b";
const NOMBRE_DEL_DE_B: &str = "Vendedor ajeno";
const CELULAR_DEL_DE_B: &str = "900480361";

/// El gasto que anota A, y el de B, que ya está en la base.
const GASTO_DE_A: &str = "9a570000-0000-4000-8000-00000000000a";
const GASTO_DE_B: &str = "9a570000-0000-4000-8000-00000000000b";
const CONCEPTO_DE_B: &str = "Flete ajeno";
const MONTO_DE_B: &str = "5281947";

/// La foto que A le pone a su producto, y la que ya tiene el de B (spec 019).
const FOTO_DE_A: u32 = 1;
const FOTO_DE_B: u32 = 2;

/// Lo que el administrador anotó que B pagó por su plan (spec 020).
const PAGO_DEL_PLAN_DE_B: u32 = 77;

/// El día de hoy en Lima, como «2026-12-22»: es cinco horas menos que UTC todo el año.
fn hoy_en_lima() -> String {
    let dias = (reloj() / 1_000 - 5 * 3_600).div_euclid(86_400);
    // De días desde 1970 a año, mes y día, contando los años desde marzo.
    let z = dias + 719_468;
    let (era, de_era) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let anio_de_era = (de_era - de_era / 1_460 + de_era / 36_524 - de_era / 146_096) / 365;
    let del_anio = de_era - (365 * anio_de_era + anio_de_era / 4 - anio_de_era / 100);
    let desde_marzo = (5 * del_anio + 2) / 153;
    let dia = del_anio - (153 * desde_marzo + 2) / 5 + 1;
    let mes = (desde_marzo + 2) % 12 + 1;
    let anio = era * 400 + anio_de_era + i64::from(mes <= 2);
    format!("{anio:04}-{mes:02}-{dia:02}")
}

fn datos_de_gasto() -> Value {
    json!({ "concepto": "Luz", "monto": 8_640, "fecha": hoy_en_lima() })
}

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

/// Los códigos que el administrador les dio a A y a B (spec 021), y el PIN que A crea con el suyo.
const CODIGO_DE_A: &str = "480216480216";
const CODIGO_DE_B: &str = "480217480217";
const PIN_CREADO: &str = "480220";

fn crear_pin_como(celular: &str, codigo: &str) -> Pedido {
    let mut cuerpo = con_codigo(celular, codigo, PIN_CREADO, 1);
    // El dispositivo de B no da acceso a nada, como al ingresar. La bodega de B sobra.
    cuerpo["dispositivo"] = json!(B.dispositivo);
    Pedido {
        metodo: "POST",
        ruta: format!("{OLVIDADO}?bodega_id={}", B.id),
        cuerpo: Some(cuerpo),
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
        // A tiene sus cinco lugares llenos: entrar en otro celular pide cerrar uno suyo, y el de B no
        // sirve para eso.
        "ingresar" => {
            let cerrando = |cual: &str| {
                let mut pedido = ingresar_como(A.celular, A.pin);
                pedido.cuerpo = pedido.cuerpo.map(|c| con(c, "cerrar", cual));
                pedido
            };
            let mut de_b_cerrando = ingresar_como(B.celular, A.pin);
            de_b_cerrando.cuerpo = de_b_cerrando.cuerpo.map(|c| con(c, "cerrar", ABIERTO_DE_B));
            Caso {
                propio: (cerrando(OTRO_ABIERTO_DE_A), 201),
                ajenos: vec![
                    ("celular", ingresar_como(B.celular, A.pin)),
                    ("celular", de_b_cerrando),
                    ("cerrar", cerrando(ABIERTO_DE_B)),
                ],
            }
        }
        "ayuda" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: AYUDA.to_owned(),
                    cuerpo: None,
                },
                200,
            ),
            ajenos: vec![],
        },
        "crear_pin_con_codigo" => Caso {
            propio: (crear_pin_como(A.celular, CODIGO_DE_A), 201),
            ajenos: vec![
                ("celular", crear_pin_como(B.celular, CODIGO_DE_A)),
                ("codigo", crear_pin_como(A.celular, CODIGO_DE_B)),
            ],
        },
        // 022: el plan de A, aunque el pedido nombre a B.
        "ver_suscripcion" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: format!("/v1/dueno/suscripcion?bodega_id={}", B.id),
                    cuerpo: Some(json!({ "bodega_id": B.id })),
                },
                200,
            ),
            ajenos: vec![],
        },
        "ver_vendedores" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: format!("{VENDEDORES}?bodega_id={}", B.id),
                    cuerpo: Some(json!({ "bodega_id": B.id })),
                },
                200,
            ),
            ajenos: vec![],
        },
        // El identificador de B es en A el de otra persona, y se comprueba al final. Su número, no: entra a su
        // cuenta, sea del dueño o de su vendedor.
        "agregar_vendedor" => {
            let agregar = |celular: &str, pin: &str| Pedido {
                metodo: "PUT",
                ruta: format!("{VENDEDORES}/{NUEVA_DE_A}?bodega_id={}", B.id),
                cuerpo: Some(datos_de_vendedor("Nueva de A", celular, pin)),
            };
            let mut con_bodega = agregar(CELULAR_DE_LA_NUEVA, A.pin);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (agregar(CELULAR_DE_LA_NUEVA, A.pin), 201),
                ajenos: vec![
                    ("celular", agregar(B.celular, A.pin)),
                    ("celular", agregar(CELULAR_DEL_DE_B, A.pin)),
                    ("pin", agregar(CELULAR_DE_LA_NUEVA, B.pin)),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        "dar_codigo_a_vendedor" => {
            let dar = |vendedor: &str, pin: &str| Pedido {
                metodo: "POST",
                ruta: format!("{VENDEDORES}/{vendedor}/codigos-de-pin?bodega_id={}", B.id),
                cuerpo: Some(json!({ "pin": pin })),
            };
            Caso {
                propio: (dar(VENDEDORA_DE_A, A.pin), 201),
                ajenos: vec![
                    ("vendedor_id", dar(VENDEDOR_DE_B, A.pin)),
                    ("pin", dar(VENDEDORA_DE_A, B.pin)),
                ],
            }
        }
        "quitar_vendedor" => {
            let quitar = |vendedor: &str| Pedido {
                metodo: "DELETE",
                ruta: format!("{VENDEDORES}/{vendedor}?bodega_id={}", B.id),
                cuerpo: Some(json!({ "bodega_id": B.id })),
            };
            Caso {
                propio: (quitar(VENDEDORA_DE_A), 200),
                ajenos: vec![("vendedor_id", quitar(VENDEDOR_DE_B))],
            }
        }
        // La que A anotó sin decir cuánto pagó, y la que anotó con lo pagado. La de B es su llegada.
        "completar_compra" => {
            let completar = |compra: &str| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/dueno/compras/{compra}/pagado?bodega_id={}", B.id),
                cuerpo: Some(json!({ "pagado": 4_200 })),
            };
            Caso {
                propio: (completar(A.llegada), 201),
                ajenos: vec![("compra_id", completar(B.llegada))],
            }
        }
        "anular_compra" => {
            let anular = |compra: &str| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/dueno/compras/{compra}/anulacion?bodega_id={}", B.id),
                cuerpo: Some(json!({})),
            };
            Caso {
                propio: (anular(COMPRA_DE_A), 201),
                ajenos: vec![("compra_id", anular(B.llegada))],
            }
        }
        "ver_celulares" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: format!("/v1/dueno/celulares?bodega_id={}", B.id),
                    cuerpo: Some(json!({ "bodega_id": B.id })),
                },
                200,
            ),
            ajenos: vec![],
        },
        "cerrar_celular" => {
            let cerrar = |celular: &str| Pedido {
                metodo: "DELETE",
                ruta: format!("/v1/dueno/celulares/{celular}?bodega_id={}", B.id),
                cuerpo: Some(json!({ "bodega_id": B.id })),
            };
            Caso {
                propio: (cerrar(ABIERTO_DE_A), 200),
                ajenos: vec![
                    ("celular_id", cerrar(ABIERTO_DE_B)),
                    // Copiar su `dispositivo` tampoco sirve.
                    ("celular_id", cerrar(B.dispositivo)),
                ],
            }
        }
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
            // Lo mismo, fiado al cliente de B.
            let fiar_al_de_b = |venta: &str, producto: &str| {
                let mut pedido = vender_lineas(venta, &[peso(producto)]);
                pedido.cuerpo = pedido.cuerpo.map(|c| con(c, "pago", fiado(CLIENTE_DE_B)));
                pedido
            };
            let del_fiado = venta_id(FIADO_DE_B);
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
                    ("cliente_id", fiar_al_de_b(OTRA_VENTA_DE_A, A.producto)),
                    ("cliente_id", fiar_al_de_b(OTRA_VENTA_DE_A, B.producto)),
                    ("cliente_id", fiar_al_de_b(&del_fiado, A.producto)),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        "listar_clientes" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: format!("/v1/clientes?bodega_id={}&cliente_id={}", B.id, B.cliente),
                    cuerpo: Some(json!({ "bodega_id": B.id })),
                },
                200,
            ),
            ajenos: vec![],
        },
        "crear_cliente" => {
            let crear = || Pedido {
                metodo: "PUT",
                ruta: format!("/v1/clientes/{}?bodega_id={}", A.cliente, B.id),
                cuerpo: Some(datos_de_cliente(A.nombre_cliente, Some(A.celular_cliente))),
            };
            let mut con_bodega = crear();
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (crear(), 201),
                ajenos: vec![("bodega_id", con_bodega)],
            }
        }
        "corregir_cliente" => {
            let corregir = |cliente: &str| {
                let datos = datos_de_cliente("Corregida por A", None);
                Pedido {
                    metodo: "PUT",
                    ruta: format!("/v1/dueno/clientes/{cliente}?bodega_id={}", B.id),
                    cuerpo: Some(con(datos, "edicion", 1)),
                }
            };
            // Tal como está en B: no puede decir «ya está así».
            let mut como_esta = corregir(B.cliente);
            let suyo = datos_de_cliente(B.nombre_cliente, Some(B.celular_cliente));
            como_esta.cuerpo = Some(con(suyo, "edicion", 1));
            let mut con_bodega = corregir(A.cliente);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (corregir(A.cliente), 200),
                ajenos: vec![
                    ("cliente_id", corregir(B.cliente)),
                    ("cliente_id", como_esta),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        "ver_cuenta" => {
            let ver = |cliente: &str, consulta: String| Pedido {
                metodo: "GET",
                ruta: format!("/v1/clientes/{cliente}/cuenta?bodega_id={}{consulta}", B.id),
                cuerpo: None,
            };
            let despues_de = || format!("&despues_de={}", movimiento_id(FIADO_DE_B));
            Caso {
                propio: (ver(A.cliente, String::new()), 200),
                ajenos: vec![
                    ("cliente_id", ver(B.cliente, String::new())),
                    ("cliente_id", ver(B.cliente, despues_de())),
                    // La cuenta es propia y el movimiento es de la de B.
                    ("despues_de", ver(A.cliente, despues_de())),
                ],
            }
        }
        // Como el de una venta, el identificador de un pago es de cada bodega: con el de B y un cliente
        // propio se anota uno nuevo (se comprueba al final).
        "registrar_pago" => {
            let pagar = |cliente: u32, pago: u32, monto: i64, medio: &str| Pedido {
                metodo: "PUT",
                ruta: format!("{}?bodega_id={}", ruta_pago(cliente, pago), B.id),
                cuerpo: Some(datos_de_pago(monto, medio)),
            };
            let mut con_bodega = pagar(DEUDOR_DE_A, 2, 100, "yape_plin");
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (pagar(DEUDOR_DE_A, PAGO_DE_A, 200, "efectivo"), 201),
                ajenos: vec![
                    ("cliente_id", pagar(CLIENTE_DE_B, 2, 100, "yape_plin")),
                    // Más de lo que debe: no puede decir cuánto.
                    (
                        "cliente_id",
                        pagar(CLIENTE_DE_B, 2, 9_000_000_000, "tarjeta"),
                    ),
                    // El mismo pago de B: no puede decir «ya estaba».
                    (
                        "pago_id",
                        pagar(CLIENTE_DE_B, PAGO_DE_B, 1_726_004, "yape_plin"),
                    ),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        "anular_pago" => {
            let anular = |pago: &str| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/dueno/pagos/{pago}/anulacion?bodega_id={}", B.id),
                cuerpo: Some(json!({})),
            };
            let propio = pago_id(PAGO_DE_A);
            let mut con_bodega = anular(&propio);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (anular(&propio), 201),
                ajenos: vec![
                    ("pago_id", anular(&pago_id(PAGO_DE_B))),
                    ("pago_id", anular(&movimiento_id(FIADO_DE_B))),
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
        "ver_ventas_marcadas" => {
            let ver = |despues_de: &str| Pedido {
                metodo: "GET",
                ruta: format!(
                    "/v1/dueno/ventas-marcadas?despues_de={despues_de}&bodega_id={}",
                    B.id
                ),
                cuerpo: None,
            };
            Caso {
                propio: (ver(A.venta), 200),
                ajenos: vec![
                    // Está marcada: vendió por unidad algo que va por kilo.
                    ("despues_de", ver(B.venta)),
                    ("despues_de", ver(&venta_id(FIADO_DE_B))),
                ],
            }
        }
        "revisar_ventas_marcadas" => {
            let revisar = |cuerpo: Value| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/dueno/ventas-marcadas/revision?bodega_id={}", B.id),
                cuerpo: Some(cuerpo),
            };
            let hasta = json!({ "hasta": i64::MAX });
            Caso {
                propio: (revisar(hasta.clone()), 200),
                ajenos: vec![("bodega_id", revisar(con(hasta, "bodega_id", B.id)))],
            }
        }
        // Un parámetro no hace nada: lo de B sobra, y sus cifras no entran en las de A.
        "ver_resumen" | "ver_resumen_dueno" => {
            let ruta = if operacion == "ver_resumen_dueno" {
                "/v1/dueno/resumen"
            } else {
                "/v1/resumen"
            };
            Caso {
                propio: (
                    Pedido {
                        metodo: "GET",
                        ruta: format!("{ruta}?bodega_id={}", B.id),
                        cuerpo: Some(json!({ "bodega_id": B.id })),
                    },
                    200,
                ),
                ajenos: vec![],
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
                ajenos: vec![
                    ("venta_id", anular(B.venta)),
                    // La fiada: ni su total ni a quién.
                    ("venta_id", anular(&venta_id(FIADO_DE_B))),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        // La compra y el gasto de B no sirven para seguir una lista de A.
        "ver_gastos" | "ver_compras" => {
            let (ruta, ajeno) = if operacion == "ver_gastos" {
                ("/v1/dueno/gastos", GASTO_DE_B)
            } else {
                ("/v1/dueno/compras", B.llegada)
            };
            let ver = |consulta: String| Pedido {
                metodo: "GET",
                ruta: format!("{ruta}?bodega_id={}{consulta}", B.id),
                cuerpo: None,
            };
            Caso {
                propio: (ver(String::new()), 200),
                ajenos: vec![("despues_de", ver(format!("&despues_de={ajeno}")))],
            }
        }
        // Como el de una llegada, el identificador de un gasto es de cada bodega: con el de B se anota
        // uno nuevo (se comprueba al final).
        "anotar_gasto" => {
            let anotar = || Pedido {
                metodo: "PUT",
                ruta: format!("/v1/dueno/gastos/{GASTO_DE_A}?bodega_id={}", B.id),
                cuerpo: Some(datos_de_gasto()),
            };
            let mut con_bodega = anotar();
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (anotar(), 201),
                ajenos: vec![("bodega_id", con_bodega)],
            }
        }
        "quitar_gasto" => {
            let quitar = |gasto: &str| Pedido {
                metodo: "PUT",
                ruta: format!("/v1/dueno/gastos/{gasto}/anulacion?bodega_id={}", B.id),
                cuerpo: Some(json!({})),
            };
            let mut con_bodega = quitar(GASTO_DE_A);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (quitar(GASTO_DE_A), 200),
                ajenos: vec![("gasto_id", quitar(GASTO_DE_B)), ("bodega_id", con_bodega)],
            }
        }
        // 018: un producto de B no entra en las etiquetas de A, ni solo ni junto a uno de A.
        "crear_etiquetas" => {
            let pedir_de = |productos: &[&str]| {
                let etiquetas: Vec<Value> = productos
                    .iter()
                    .map(|producto| json!({ "producto_id": producto, "cuantas": 1 }))
                    .collect();
                Pedido {
                    metodo: "POST",
                    ruta: format!("/v1/etiquetas?bodega_id={}", B.id),
                    cuerpo: Some(json!({ "tamano": "a4", "etiquetas": etiquetas })),
                }
            };
            let mut con_bodega = pedir_de(&[A.producto]);
            con_bodega.cuerpo = con_bodega.cuerpo.map(|c| con(c, "bodega_id", B.id));
            Caso {
                propio: (pedir_de(&[A.producto]), 200),
                ajenos: vec![
                    ("producto_id", pedir_de(&[B.producto])),
                    ("producto_id", pedir_de(&[A.producto, B.producto])),
                    ("bodega_id", con_bodega),
                ],
            }
        }
        // 018: no lee datos de ninguna bodega, así que no tiene ajenos.
        "buscar_nombre" => Caso {
            propio: (
                Pedido {
                    metodo: "GET",
                    ruta: format!("/v1/nombres/7750000000014?bodega_id={}", B.id),
                    cuerpo: None,
                },
                200,
            ),
            ajenos: vec![],
        },
        // 019: ni ver, ni quitar, ni ponerle una al producto de B.
        "ver_foto" => {
            let ver = |foto: u32| Pedido {
                metodo: "GET",
                ruta: format!("/v1/fotos/{}?bodega_id={}", foto_id(foto), B.id),
                cuerpo: None,
            };
            Caso {
                propio: (ver(FOTO_DE_A), 200),
                ajenos: vec![("foto_id", ver(FOTO_DE_B))],
            }
        }
        "poner_foto" => {
            let poner = |producto: &str, foto: u32, antes: &str| Pedido {
                metodo: "PUT",
                ruta: format!(
                    "{}?bodega_id={}{antes}",
                    ruta_foto(producto, &foto_id(foto)),
                    B.id
                ),
                cuerpo: None,
            };
            let de_b = format!("&antes={}", foto_id(FOTO_DE_B));
            Caso {
                propio: (poner(A.producto, FOTO_DE_A, ""), 200),
                ajenos: vec![
                    ("producto_id", poner(B.producto, FOTO_DE_A, "")),
                    ("producto_id", poner(B.producto, FOTO_DE_A, &de_b)),
                    ("producto_id", poner(B.producto, FOTO_DE_B, "")),
                    ("antes", poner(A.producto, FOTO_DE_A, &de_b)),
                ],
            }
        }
        "quitar_foto" => {
            let quitar = |producto: &str, foto: u32| Pedido {
                metodo: "DELETE",
                ruta: format!("{}?bodega_id={}", ruta_foto(producto, &foto_id(foto)), B.id),
                cuerpo: None,
            };
            Caso {
                propio: (quitar(A.producto, FOTO_DE_A), 200),
                ajenos: vec![
                    ("producto_id", quitar(B.producto, FOTO_DE_B)),
                    ("foto_id", quitar(A.producto, FOTO_DE_B)),
                ],
            }
        }
        // El panel tiene su propia sesión (spec 020): con la de A, ni lo suyo ni lo de B.
        "panel_ingresar" => Caso {
            propio: (
                Pedido {
                    metodo: "POST",
                    ruta: INGRESO.to_owned(),
                    cuerpo: Some(ingreso_del_panel(EJEMPLO, CLAVE_ERRADA, "000000")),
                },
                401,
            ),
            ajenos: vec![],
        },
        "panel_salir" => Caso {
            propio: (
                Pedido {
                    metodo: "DELETE",
                    ruta: SALIDA.to_owned(),
                    cuerpo: None,
                },
                401,
            ),
            ajenos: vec![],
        },
        "panel_buscar_bodegas" => Caso {
            propio: (
                Pedido {
                    metodo: "POST",
                    ruta: BUSCAR.to_owned(),
                    cuerpo: Some(json!({ "filtro": "todas", "texto": B.nombre })),
                },
                401,
            ),
            ajenos: vec![],
        },
        "panel_ver_bodega" => {
            let ver = |bodega: &str| Pedido {
                metodo: "GET",
                ruta: format!("{DEL_PANEL}bodegas/{bodega}"),
                cuerpo: None,
            };
            Caso {
                propio: (ver(A.id), 401),
                ajenos: vec![("bodega_id", ver(B.id))],
            }
        }
        "panel_activar" | "panel_deshacer" => {
            let activar = operacion == "panel_activar";
            let mover = |bodega: &str, activacion: u32| Pedido {
                metodo: if activar { "PUT" } else { "DELETE" },
                ruta: format!(
                    "{DEL_PANEL}bodegas/{bodega}/activaciones/{}",
                    activacion_id(activacion)
                ),
                cuerpo: activar.then(|| datos_de_activacion("negocio", 12, 0, "2028-01-06")),
            };
            Caso {
                propio: (mover(A.id, 1), 401),
                ajenos: vec![
                    ("bodega_id", mover(B.id, 1)),
                    ("activacion_id", mover(A.id, PAGO_DEL_PLAN_DE_B)),
                    ("activacion_id", mover(B.id, PAGO_DEL_PLAN_DE_B)),
                ],
            }
        }
        "panel_crear_codigo_de_pin" | "panel_liberar_numero" => {
            let crea = operacion == "panel_crear_codigo_de_pin";
            let pedir = |bodega: &str| Pedido {
                metodo: if crea { "POST" } else { "PUT" },
                ruta: format!(
                    "{DEL_PANEL}bodegas/{bodega}/{}",
                    if crea { "codigos-de-pin" } else { "liberacion" }
                ),
                cuerpo: None,
            };
            Caso {
                propio: (pedir(A.id), 401),
                ajenos: vec![("bodega_id", pedir(B.id))],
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
            let al_final = operacion["operationId"].as_str().unwrap();
            let al_final = NUEVO_AL_FINAL.contains(&(al_final, &campo));
            if !al_final && !caso.ajenos.iter().any(|(cubierto, _)| *cubierto == campo) {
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
async fn ca_08_sin_token_solo_hay_seis_rutas(_: PgPoolOptions, conexion: PgConnectOptions) {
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
        let respuesta = pedido.enviar(&app, None).await;
        let esperado = if ruta.starts_with(DEL_PANEL) {
            SIN_SESION_DEL_PANEL
        } else {
            SESION_CERRADA
        };
        assert_eq!(respuesta.par(), esperado, "{metodo} {ruta}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_con_la_sesion_de_a_no_se_toca_nada_de_b(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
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
    // Y le fió a una persona: puesto en la base, para saber qué identificador tiene cada fila.
    prueba
        .cliente(
            B.id,
            CLIENTE_DE_B,
            B.nombre_cliente,
            Some(B.celular_cliente),
        )
        .await;
    prueba
        .fiado(B.id, CLIENTE_DE_B, FIADO_DE_B, 6_143_907, reloj() - 1_000)
        .await;
    // Que le pagó una parte: S/ 17 260.04.
    prueba
        .pago(
            B.id,
            CLIENTE_DE_B,
            PAGO_DE_B,
            (1_726_004, 0),
            "yape_plin",
            reloj() - 500,
        )
        .await;
    // Su celular tiene un modelo que se reconoce. A tiene seis: cierra uno desde la lista antes de
    // ingresar, y ahí le quedan los cinco llenos.
    prueba
        .sql(&format!(
            "UPDATE sesiones SET id = '{ABIERTO_DE_B}', modelo = '{MODELO_DE_B}'
              WHERE bodega_id = '{}';
             INSERT INTO sesiones (bodega_id, id, usuario_id, dispositivo, huella)
             SELECT u.bodega_id, s.id::uuid, u.id, gen_random_uuid(), sha256(s.id::bytea)
               FROM usuarios u, (VALUES ('{ABIERTO_DE_A}'), ('{OTRO_ABIERTO_DE_A}'),
                                        ('5e510000-0000-4000-8000-00000000000d'),
                                        ('5e510000-0000-4000-8000-00000000000e'),
                                        ('5e510000-0000-4000-8000-00000000000f')) AS s (id)
              WHERE u.bodega_id = '{}'",
            B.id, A.id
        ))
        .await;
    let (fiado_de_b, en_su_cuenta) = (venta_id(FIADO_DE_B), movimiento_id(FIADO_DE_B));
    let pago_de_b = pago_id(PAGO_DE_B);
    // A también tiene a quien cobrarle.
    prueba.cliente(A.id, DEUDOR_DE_A, "Deudor de A", None).await;
    prueba
        .fiado(A.id, DEUDOR_DE_A, FIADO_DE_A, 500, reloj() - 1_000)
        .await;
    // Y anotó un gasto.
    prueba
        .sql(&format!(
            "INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id)
             SELECT bodega_id, '{GASTO_DE_B}', '{CONCEPTO_DE_B}', {MONTO_DE_B},
                    (now() AT TIME ZONE 'America/Lima')::date, id
               FROM usuarios WHERE bodega_id = '{}'",
            B.id
        ))
        .await;
    // El administrador le anotó un pago: S/ 48.17 por un mes.
    prueba.administrador(EJEMPLO).await;
    prueba
        .sql(&format!(
            "INSERT INTO pagos_suscripcion (bodega_id, id, administrador_id, meses, monto, plan, hasta)
             SELECT '{}', '{}', id, 1, 4817, 'negocio', now() + interval '40 days'
               FROM administradores",
            B.id,
            activacion_id(PAGO_DEL_PLAN_DE_B)
        ))
        .await;
    // Cada una tiene quien le ayude, con su PIN.
    for (bodega, id, nombre, celular) in [
        (
            &A,
            VENDEDORA_DE_A,
            "Vendedora de A",
            CELULAR_DE_SU_VENDEDORA,
        ),
        (&B, VENDEDOR_DE_B, NOMBRE_DEL_DE_B, CELULAR_DEL_DE_B),
    ] {
        prueba
            .sql(&format!(
                "INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash, nombre)
                 VALUES ('{}', '{id}', '{celular}', 'vendedor', '{HASH_DE_PIN}', '{nombre}')",
                bodega.id
            ))
            .await;
    }
    // A los dos les dio un código para crear su PIN.
    prueba.codigo_puesto(A.celular, CODIGO_DE_A).await;
    prueba.codigo_puesto(B.celular, CODIGO_DE_B).await;
    // Su yuca tiene foto.
    let foto_de_b = foto_id(FOTO_DE_B);
    prueba.foto_puesta(B.id, B.producto, &foto_de_b).await;
    disco.sembrar(B.id, &foto_de_b, &jpeg(FOTO_DE_B));
    let mut token_de_a = tokens[0].clone();
    let consulta = format!(
        "SELECT id::text FROM usuarios WHERE bodega_id = '{}' AND rol = 'dueno'",
        B.id
    );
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
        B.cliente,
        B.nombre_cliente,
        B.celular_cliente,
        "6143907",
        "1726004",
        "4417903",
        &fiado_de_b,
        &en_su_cuenta,
        &pago_de_b,
        &dueno_b,
        &tokens[1],
        ABIERTO_DE_B,
        MODELO_DE_B,
        GASTO_DE_B,
        CONCEPTO_DE_B,
        MONTO_DE_B,
        &foto_de_b,
        CODIGO_DE_B,
        VENDEDOR_DE_B,
        NOMBRE_DEL_DE_B,
        CELULAR_DEL_DE_B,
    ];
    let filas_de_b = prueba.foto(Some(B.id)).await;
    assert_eq!(
        filas_de_b.len(),
        22,
        "bodega, dueño, vendedor, sesión, producto, 2 del libro, costo, compra, 3 de bitácora, venta y línea; \
         cliente, su fiado con su línea y su fila en la cuenta, su pago, su gasto, el pago de su plan y \
         su código"
    );

    let contrato = contrato();
    // Ver la venta de A y anularla van después de venderla, y anular el pago, después de anotarlo. Completar una
    // compra y anular otra, después de las dos llegadas.
    // Revisar va después; luego se pone una foto, se ve y se quita. Cambiar el PIN y crear otro con el
    // código, al final: cierran sus otras sesiones, y las demás rutas usan el PIN de siempre.
    let mut operaciones = operaciones(&contrato);
    operaciones.sort_by_key(
        |(_, _, operacion)| match operacion["operationId"].as_str() {
            Some("crear_pin_con_codigo") => 7,
            Some("cambiar_pin") => 6,
            Some("quitar_foto") => 5,
            Some("ver_foto") => 4,
            Some("poner_foto") => 3,
            Some("revisar_ventas_marcadas") => 2,
            Some(
                "listar_ventas"
                | "ver_ventas_marcadas"
                | "ver_venta"
                | "anular_venta"
                | "registrar_pago"
                | "anular_pago"
                | "quitar_gasto"
                | "completar_compra"
                | "anular_compra",
            ) => 1,
            _ => 0,
        },
    );
    for (n, (metodo, ruta, operacion)) in operaciones.into_iter().enumerate() {
        let nombre = operacion["operationId"].as_str().unwrap();
        let caso = caso(nombre).unwrap();
        // Una sesión de A por ruta, todas del celular de su registro: «Salir» cierra la suya, y
        // cerrar un celular cierra todas las de ese.
        let token = format!("{n:064x}");
        let huella = Sha256::digest(&token);
        sqlx::query(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             SELECT bodega_id, id, $3::uuid, $1 FROM usuarios WHERE celular = $2",
        )
        .bind(&huella[..])
        .bind(A.celular)
        .bind(A.dispositivo)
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
            let respuesta = pedido.enviar(&app, Some(&token)).await;
            match estado {
                Some(estado) => assert_eq!(respuesta.estado, estado, "{titulo}"),
                // Un 5xx sería un fallo, no un rechazo.
                None => assert!((400..500).contains(&respuesta.estado), "{titulo}"),
            }
            for dato in de_b {
                assert!(!respuesta.texto.contains(dato), "{titulo}: {dato}");
            }
            assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b, "{titulo}");
            assert_eq!(disco.hay(B.id), [foto_de_b.as_str()], "{titulo}");
            if nombre == "crear_pin_con_codigo" && estado.is_some() {
                // La única sesión de A que sigue abierta, también tras cambiar el PIN.
                token_de_a = respuesta.token(201);
            }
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
        // Es otra compra: completarla no escribe el monto de la de B.
        (
            format!("/v1/dueno/compras/{}/pagado", B.llegada),
            json!({ "pagado": 1_500 }),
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
        // Ya contaron el fideo después: no se resta.
        (
            format!("/v1/dueno/compras/{}/anulacion", B.llegada),
            json!({}),
        ),
    ] {
        let respuesta = poner(&app, &token_de_a, &ruta, cuerpo).await;
        respuesta.json(201);
        for dato in de_b {
            assert!(
                [B.producto, B.venta, B.llegada].contains(&dato) || !respuesta.texto.contains(dato),
                "{ruta}, {dato}: {}",
                respuesta.texto
            );
        }
    }
    assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b);

    // Con el identificador del vendedor de B, A agrega a otra persona, y quitarla no toca al de B. El PIN de A ya es
    // el que creó con su código.
    let ruta = format!("{VENDEDORES}/{VENDEDOR_DE_B}");
    let cuerpo = datos_de_vendedor("Otra de A", "900480363", PIN_CREADO);
    let agregada = poner(&app, &token_de_a, &ruta, cuerpo).await;
    assert_eq!(agregada.json(201)["vendedor"]["nombre"], "Otra de A");
    let quitada = pedir(&app, "DELETE", &ruta, Some(&token_de_a), None).await;
    assert_eq!(quitada.json(200)["estado"], "sin_acceso");
    for respuesta in [agregada, quitada] {
        for dato in de_b {
            assert!(
                dato == VENDEDOR_DE_B || !respuesta.texto.contains(dato),
                "{dato}: {}",
                respuesta.texto
            );
        }
    }
    assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b);

    // Con el identificador del gasto de B se anota uno de A, y el de B no cambia.
    let ruta = format!("/v1/dueno/gastos/{GASTO_DE_B}");
    let respuesta = poner(&app, &token_de_a, &ruta, datos_de_gasto()).await;
    assert_eq!(respuesta.json(201)["concepto"], "Luz");
    for dato in de_b {
        assert!(
            dato == GASTO_DE_B || !respuesta.texto.contains(dato),
            "{dato}: {}",
            respuesta.texto
        );
    }
    assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b);

    // Con el de la foto de B, A pone la suya: son dos archivos, y cada una ve el de su bodega.
    let de_a = jpeg(FOTO_DE_A);
    let respuesta = mandar(
        &app,
        "PUT",
        &ruta_foto(A.producto, &foto_de_b),
        Some(&token_de_a),
        de_a,
    )
    .await;
    assert_eq!(respuesta.json(200)["foto"], foto_de_b);
    let ruta = format!("/v1/fotos/{foto_de_b}");
    es_la(FOTO_DE_A, ver_en(&app, &token_de_a, &ruta).await.jpeg());
    assert_eq!(
        ver_en(&app, &tokens[1], &ruta).await.jpeg(),
        jpeg(FOTO_DE_B)
    );
    assert_eq!(disco.hay(B.id), [foto_de_b.as_str()]);
    assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b);

    // Y el del cliente de B: en A es otra persona, con su propia deuda y su propia cuenta.
    let suya = datos_de_cliente("Doña Rosa", None);
    let creada = crear_cliente(&app, &token_de_a, CLIENTE_DE_B, suya).await;
    let sol = venta(&[otro_monto(100)], fiado(CLIENTE_DE_B), 100);
    let fiada = vender(&app, &token_de_a, FIADO_DE_B, sol).await;
    assert_eq!(fiada.json(201)["cliente"]["deuda"], 100);
    // Con el identificador del pago de B paga una parte: es otro pago, y anularlo no toca el de B.
    let pagada = pagar(&app, &token_de_a, CLIENTE_DE_B, PAGO_DE_B, 40, "yape_plin").await;
    assert_eq!(pagada.json(201)["cliente"]["deuda"], 60);
    let sin_pago = anular_pago(&app, &token_de_a, PAGO_DE_B).await;
    assert_eq!(sin_pago.json(201)["cliente"]["deuda"], 100);
    let cuenta = ver_cuenta(&app, &token_de_a, CLIENTE_DE_B, None).await;
    assert_eq!(cuenta.json(200)["cliente"]["nombre"], "Doña Rosa");
    let movimientos = &cuenta.json(200)["movimientos"];
    assert_eq!(movimientos.as_array().unwrap().len(), 2);
    let bajados = listar_clientes(&app, &token_de_a, 0).await;
    assert_eq!(creada.json(201)["edicion"], 1);
    for respuesta in [creada, fiada, pagada, sin_pago, cuenta, bajados] {
        for dato in de_b {
            assert!(
                [B.cliente, &fiado_de_b, &pago_de_b].contains(&dato)
                    || !respuesta.texto.contains(dato),
                "{dato}: {}",
                respuesta.texto
            );
        }
    }
    assert_eq!(prueba.foto(Some(B.id)).await, filas_de_b);
    let de_quien = |cliente: &Value| (cliente["nombre"].clone(), cliente["deuda"].clone());
    let bajan = async |token: &str| {
        let lista = listar_clientes(&app, token, 0).await.json(200);
        let clientes = lista["clientes"].as_array().unwrap().clone();
        clientes.iter().map(de_quien).collect::<Vec<_>>()
    };
    assert_eq!(
        bajan(&token_de_a).await,
        [
            (json!("Corregida por A"), json!(0)),
            (json!("Deudor de A"), json!(500)),
            (json!("Doña Rosa"), json!(100)),
        ]
    );
    assert_eq!(
        bajan(&tokens[1]).await,
        [(json!(B.nombre_cliente), json!(4_417_903))]
    );

    // Cada una ve lo suyo, y B sigue con su sesión. Anotar y quitar un gasto también suben la versión
    // de la bodega, como todo lo que se guarda.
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
    // Ya tenía un deudor y su fiado. En el orden del contrato: creó un cliente, contó 2.5 kg, corrigió al
    // cliente, compró 1 kg, creó uno con costo, recibió 1 kg, creó otro, vendió 2 de ese, anuló la compra de
    // 1 kg y completó la llegada, anotó un pago y lo anuló, devolvió los 2 al anular y revisó. Puso una foto y la
    // quitó. Del fideo completó lo que llegó, vendió 1 y también la anuló, y anuló la compra, que ya no se resta
    // porque lo contaron después; anotó un gasto, y al arroz le puso otra foto.
    let mut fideo = creado(B.producto, "2413860000031", "Fideo inventado", 280, 27);
    fideo["stock"] = json!(4);
    fideo["contado"] = json!(true);
    let vendido = creado(NUEVO_DE_A, "2413860000024", "Producto inventado", 100, 18);
    let con_foto = |producto: Value| con(producto, "foto", foto_de_b.clone());
    let de_a = [
        creado(
            CON_COSTO_DE_A,
            "2413860000017",
            "Producto inventado",
            100,
            9,
        ),
        vendido,
        fideo,
        con_foto(sembrado(&A, 3_500, 30)),
    ];
    assert_eq!(
        listar(&app, &token_de_a).await.json(200),
        json!({ "productos": de_a, "hay_mas": false, "solo_ver": false })
    );
    assert_eq!(
        listar(&app, &tokens[1]).await.json(200),
        json!({ "productos": [con_foto(sembrado(&B, 23_500, 8))], "hay_mas": false, "solo_ver": false })
    );
}
