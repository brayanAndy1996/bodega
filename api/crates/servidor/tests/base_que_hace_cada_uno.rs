//! Spec 023, CA-4: «Qué hace cada uno». Recorre `cliente/openapi.json` con los dos roles y con dos bodegas
//! iguales, una con costos y otra sin ninguno: lo de `/v1/dueno/` es solo del dueño, lo demás es de los dos, y lo
//! que recibe un vendedor es idéntico en las dos.
//!
//! Una operación nueva hace fallar la prueba hasta que tenga su pedido en [`encargos`].
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;

use axum::Router;
use comun::fotos::{Disco, foto_id, jpeg, ruta_foto};
use comun::panel::{DEL_PANEL, SIN_SESION_DEL_PANEL, bodega_id, celular_de};
use comun::pin::{CODIGO, OLVIDADO, OTRO_PIN, PIN_NUEVO, con_codigo};
use comun::vendedores::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// La bodega que tiene costos, gastos y compras, y la que no.
const CON_COSTOS: u32 = 1;
const SIN_COSTOS: u32 = 3;
/// Lo que solo sabe el dueño de la primera.
const PAGADO: i64 = 73_190;
const PROVEEDOR: &str = "Proveedor secreto";
const GASTO: i64 = 52_819;

/// Las que se hacen sin sesión: no hay un rol que mirar. Lo que contestan al que entra está aparte.
const SIN_SESION: [&str; 5] = [
    "salud",
    "ayuda",
    "ingresar",
    "registrar_bodega",
    "crear_pin_con_codigo",
];
/// Estas cierran o cambian la cuenta de quien pide: van al final, cada una con su propia sesión.
const DE_SU_CUENTA: [&str; 2] = ["salir", "cambiar_pin"];
/// De T4c y B2c.
const DE_COMPRAS: [&str; 2] = ["completar_compra", "anular_compra"];

fn gasto_id(n: u32) -> String {
    format!("9a57a000-0000-4000-8000-{n:012}")
}

struct Tienda {
    n: u32,
    dueno: String,
    maria: String,
}

fn celular_de_maria(n: u32) -> String {
    format!("9001{n:05}")
}

/// Una bodega con su dueño y su vendedora, y dos juegos de todo lo que hace falta para cada operación: el 10, que
/// usa ella, y el 20, que usa él. Las dos se hacen con los mismos pasos y los mismos identificadores; solo una
/// escribe lo que pagó.
async fn tienda(prueba: &Prueba, app: &Router, n: u32) -> Tienda {
    let dueno = prueba.bodega_al_dia(n).await;
    let maria = celular_de_maria(n);
    prueba.con_vendedor(n, 1, ("María", &maria)).await;
    prueba
        .con_vendedor(n, 2, ("Ana", &format!("9002{n:05}")))
        .await;
    prueba
        .con_vendedor(n, 3, ("Luz", &format!("9003{n:05}")))
        .await;
    let maria = prueba.abierta_en(&maria, 50, 1_000 + n).await;
    let otro = Abierta {
        n: 100 + n,
        celular: &celular_de(n),
        aparato: 60,
        modelo: None,
        entro: reloj() - DIA,
        usado: reloj() - MINUTO,
    };
    prueba.abrir(&otro).await;
    let con_costos = n == CON_COSTOS;
    let costo = con_costos.then_some(PAGADO);
    let proveedor = con_costos.then_some(PROVEEDOR);
    for juego in [10, 20] {
        for (de_mas, codigo, nombre) in [
            (0, Some("96385074"), "Leche"),
            (1, None, "Galleta"),
            (2, Some("7751271021975"), "Fideo"),
        ] {
            let codigo = codigo.filter(|_| juego == 10);
            let nuevo = con(
                datos(codigo, &format!("{nombre} {juego}"), 450),
                "stock",
                24,
            );
            guardar_con_costo(app, &dueno, juego + de_mas, nuevo, costo)
                .await
                .json(201);
        }
        let llega = compra(llegada(juego, 6), costo, proveedor);
        comprar(app, &dueno, juego, llega).await.json(201);
        // Una de María, sin decir cuánto costó.
        recibir(app, &maria, juego + 1, llegada(juego, 6))
            .await
            .json(201);
        let foto = ruta_foto(&id(juego + 1), &foto_id(juego));
        fotos::mandar(app, "PUT", &foto, Some(&dueno), jpeg(1))
            .await
            .json(200);
        let clienta = datos_de_cliente(&format!("Clienta {juego}"), Some("900480370"));
        crear_cliente(app, &dueno, juego, clienta).await.json(201);
        for v in [juego, juego + 1] {
            let una = venta(&[linea(juego, 2, 450)], fiado(juego), 900);
            vender(app, &dueno, v, una).await.json(201);
        }
        pagar(app, &dueno, juego, juego, 300, "efectivo")
            .await
            .json(201);
        // La que no tiene gastos anota y quita otra cosa: la versión de las dos tiene que ser la misma.
        if con_costos {
            let gasto = json!({ "concepto": "Luz", "monto": GASTO, "fecha": hoy(prueba).await });
            let ruta = format!("/v1/dueno/gastos/{}", gasto_id(juego));
            poner(app, &dueno, &ruta, gasto).await.json(201);
        } else {
            prueba
                .sql(&format!(
                    "UPDATE bodegas SET version = version + 1 WHERE id = '{}'",
                    bodega_id(n)
                ))
                .await;
        }
    }
    Tienda { n, dueno, maria }
}

async fn hoy(prueba: &Prueba) -> String {
    let hoy = "SELECT (now() AT TIME ZONE 'America/Lima')::date::text";
    prueba.filas(hoy).await.remove(0)
}

/// Lo que se pide de cada operación con ese juego. El primero sale bien; los demás son los errores que llevan un
/// producto o un cliente adentro, donde también podría irse un costo.
fn encargos(operacion: &str, juego: u32, hoy: &str) -> Vec<Encargo> {
    let ver = |ruta: String| vec![Encargo::sin_cuerpo("GET", ruta)];
    let put = |ruta: String, cuerpo: Value| Encargo::json("PUT", ruta, cuerpo);
    let nuevo = |mas: u32| juego + 5 + mas;
    let en_kilos = |cuerpo: Value| con(cuerpo, "se_vende_por", "kilo");
    match operacion {
        "listar_productos" => ver("/v1/productos".to_owned()),
        "listar_clientes" => ver("/v1/clientes?desde=0".to_owned()),
        "ver_cuenta" => ver(format!("{}/cuenta", ruta_cliente(juego))),
        "ver_foto" => ver(format!("/v1/fotos/{}", foto_id(juego))),
        "listar_ventas" => ver("/v1/ventas".to_owned()),
        "ver_venta" => ver(ruta_venta(juego)),
        "buscar_nombre" => ver("/v1/nombres/7750000000014".to_owned()),
        "ver_resumen" => ver("/v1/resumen".to_owned()),
        "ver_resumen_dueno" => ver("/v1/dueno/resumen".to_owned()),
        "ver_producto_dueno" => ver(ruta_dueno(juego)),
        "ver_celulares" => ver("/v1/dueno/celulares".to_owned()),
        "ver_gastos" => ver("/v1/dueno/gastos".to_owned()),
        "ver_compras" => ver("/v1/dueno/compras".to_owned()),
        "ver_suscripcion" => ver("/v1/dueno/suscripcion".to_owned()),
        "ver_ventas_marcadas" => ver("/v1/dueno/ventas-marcadas".to_owned()),
        "ver_vendedores" => ver(VENDEDORES.to_owned()),
        "guardar_producto" => {
            let ruta = |n| format!("/v1/productos/{}", id(n));
            let repetido = datos(Some("96385074"), "Otra leche", 500);
            let cambiado = con(datos(Some("96385074"), "Leche", 500), "edicion", 99);
            let precio = |edicion: i64| {
                let codigo = (juego == 10).then_some("7751271021975");
                con(
                    datos(codigo, &format!("Fideo {juego}"), 480),
                    "edicion",
                    edicion,
                )
            };
            let mut pide = vec![
                put(ruta(nuevo(0)), datos(None, "Atún inventado", 700)),
                put(ruta(nuevo(1)), repetido),
                put(ruta(10), cambiado),
            ];
            if juego == 10 {
                pide.push(put(ruta(12), precio(1)));
            }
            pide
        }
        "poner_foto" => {
            let foto = |producto: u32, foto: u32, antes: &str| Encargo {
                metodo: "PUT",
                ruta: format!("{}{antes}", ruta_foto(&id(producto), &foto_id(foto))),
                cuerpo: Carga::Foto(jpeg(foto)),
            };
            vec![
                foto(juego + 2, juego + 1, ""),
                foto(juego + 1, juego + 2, ""),
            ]
        }
        "quitar_foto" => [juego + 5, juego]
            .map(|foto| Encargo::sin_cuerpo("DELETE", ruta_foto(&id(juego + 1), &foto_id(foto))))
            .into_iter()
            .rev()
            .collect(),
        "recibir_mercaderia" => vec![
            put(
                ruta_llegada(nuevo(0)),
                con(llegada(juego, 5), "precio", 460),
            ),
            put(ruta_llegada(nuevo(0)), llegada(juego, 7)),
            put(ruta_llegada(nuevo(1)), en_kilos(llegada(juego, 5))),
            put(ruta_llegada(nuevo(1)), llegada(99, 5)),
        ],
        "corregir_stock" => vec![
            put(
                ruta_correccion(nuevo(0)),
                correccion(juego + 1, 24, 20, Some("conteo")),
            ),
            put(
                ruta_correccion(nuevo(1)),
                correccion(juego + 1, 24, 19, Some("conteo")),
            ),
            put(
                ruta_correccion(nuevo(1)),
                en_kilos(correccion(juego + 1, 20, 19, Some("conteo"))),
            ),
        ],
        "vender" => {
            let una = |n: i64| venta(&[linea(juego, n, 450)], yape(), n * 450);
            vec![
                put(ruta_venta(nuevo(0)), una(1)),
                put(ruta_venta(nuevo(0)), una(2)),
            ]
        }
        "anular_venta" => {
            // La misma hora las dos veces: si no, la segunda sería otra anulación.
            let cuerpo = json!({ "hora": reloj() });
            vec![
                put(ruta_anulacion(juego + 1), cuerpo),
                put(ruta_anulacion(99), json!({ "hora": reloj() })),
            ]
        }
        "crear_cliente" => vec![
            put(ruta_cliente(nuevo(0)), datos_de_cliente("Otra", None)),
            put(ruta_cliente(juego), datos_de_cliente("Otra", None)),
        ],
        "registrar_pago" => vec![
            put(ruta_pago(juego, nuevo(0)), datos_de_pago(100, "yape_plin")),
            put(
                ruta_pago(juego, nuevo(1)),
                datos_de_pago(900_000, "yape_plin"),
            ),
            put(ruta_pago(juego, juego), datos_de_pago(200, "efectivo")),
        ],
        "crear_etiquetas" => vec![Encargo::json(
            "POST",
            "/v1/etiquetas".to_owned(),
            json!({ "tamano": "a4", "etiquetas": [{ "producto_id": id(juego), "cuantas": 1 }] }),
        )],
        "guardar_producto_dueno" => vec![put(
            ruta_dueno(nuevo(2)),
            json!({ "datos": datos(None, "Sal inventada", 120), "costo": 80 }),
        )],
        "recibir_mercaderia_dueno" => vec![put(
            ruta_compra(nuevo(2)),
            compra(llegada(juego, 5), Some(PAGADO), Some(PROVEEDOR)),
        )],
        "corregir_cliente" => vec![put(
            ruta_cliente_dueno(juego),
            con(datos_de_cliente("Corregida", None), "edicion", 1),
        )],
        "anular_pago" => vec![put(ruta_anular_pago(juego), json!({}))],
        "anotar_gasto" => vec![put(
            format!("/v1/dueno/gastos/{}", gasto_id(nuevo(0))),
            json!({ "concepto": "Agua", "monto": 2_000, "fecha": hoy }),
        )],
        "quitar_gasto" => vec![put(
            format!("/v1/dueno/gastos/{}/anulacion", gasto_id(juego)),
            json!({}),
        )],
        "revisar_ventas_marcadas" => vec![put(
            "/v1/dueno/ventas-marcadas/revision".to_owned(),
            json!({ "hasta": 0 }),
        )],
        "cerrar_celular" => vec![Encargo::sin_cuerpo(
            "DELETE",
            ruta_celular(&sesion_id(100 + CON_COSTOS)),
        )],
        "agregar_vendedor" => vec![put(
            ruta_vendedor(nuevo(0)),
            datos_de_vendedor("Prima", "900000098", PIN),
        )],
        // A Ana, y a Luz la quita: María sigue pidiendo.
        "dar_codigo_a_vendedor" => {
            vec![Encargo::json(
                "POST",
                ruta_codigo_de(2),
                json!({ "pin": PIN }),
            )]
        }
        "quitar_vendedor" => vec![Encargo::sin_cuerpo("DELETE", ruta_vendedor(3))],
        "completar_compra" => vec![put(
            format!("/v1/dueno/compras/{}/pagado", llegada_id(juego + 1)),
            json!({ "pagado": 4_200 }),
        )],
        "anular_compra" => vec![put(
            format!("/v1/dueno/compras/{}/anulacion", llegada_id(juego)),
            json!({}),
        )],
        "salir" => vec![Encargo::sin_cuerpo(
            "DELETE",
            "/v1/sesiones/actual".to_owned(),
        )],
        "cambiar_pin" => vec![put(
            "/v1/pin".to_owned(),
            json!({ "actual": PIN, "nuevo": PIN_NUEVO }),
        )],
        otra => panic!("{otra}: di aquí qué se pide, y si es del dueño o de los dos"),
    }
}

/// Lo que cambia de una bodega a otra aunque hagan lo mismo: su identificador, los que pone la base, los códigos
/// que inventa el servidor, que empiezan en 24, los tokens y las horas. Los de la prueba se reconocen por el medio, y se comparan.
fn igualar(valor: &mut Value, bodega: &str) {
    match valor {
        Value::String(texto) => {
            if texto.len() == 64 && texto.bytes().all(|b| b.is_ascii_hexdigit()) {
                "un token".clone_into(texto);
            } else if texto == bodega {
                "la bodega".clone_into(texto);
            } else if texto.len() == 13 && texto.starts_with("24") {
                "un código inventado".clone_into(texto);
            } else if texto.parse::<sqlx::types::Uuid>().is_ok()
                && !texto.contains("-0000-4000-8000-")
            {
                "lo puso la base".clone_into(texto);
            }
        }
        Value::Number(numero) if numero.as_i64().is_some_and(|n| n > 1_600_000_000_000) => {
            *valor = json!("una hora");
        }
        Value::Array(dentro) => dentro.iter_mut().for_each(|v| igualar(v, bodega)),
        Value::Object(dentro) => dentro.values_mut().for_each(|v| igualar(v, bodega)),
        _ => {}
    }
}

/// Lo que se compara: el estado y el cuerpo. Una foto va tal cual. Un PDF no sale igual dos veces, porque ordena sus
/// letras al azar: qué dice una etiqueta, que no lleva costos, está en `base_etiquetas.rs`.
fn lo_que_recibe(respuesta: &Respuesta, n: u32) -> (u16, String) {
    let texto = match serde_json::from_str::<Value>(&respuesta.texto) {
        Ok(mut cuerpo) => {
            igualar(&mut cuerpo, &bodega_id(n));
            serde_json::to_string_pretty(&cuerpo).unwrap()
        }
        Err(_) if respuesta.texto.starts_with("%PDF-") => "un PDF".to_owned(),
        Err(_) => respuesta.texto.clone(),
    };
    (respuesta.estado, texto)
}

/// Las operaciones con sesión, en un orden en el que ninguna le quita a otra lo que necesita: primero lo que se
/// lee, y las que quitan, al final.
fn en_orden(contrato: &Value) -> Vec<(String, String)> {
    let mut lista: Vec<(String, String)> = operaciones(contrato)
        .into_iter()
        .map(|(_, ruta, o)| (ruta, o["operationId"].as_str().unwrap().to_owned()))
        .filter(|(_, o)| !SIN_SESION.contains(&&**o) && !DE_SU_CUENTA.contains(&&**o))
        .collect();
    lista.sort_by_key(|(_, o)| {
        let quita = o.starts_with("quitar") || o.starts_with("anular") || o == "cerrar_celular";
        (!(o.starts_with("ver") || o.starts_with("listar")), quita)
    });
    lista
}

async fn sin_usos(prueba: &Prueba) -> Vec<String> {
    let mut foto = prueba.foto(None).await;
    foto.retain(|fila| !fila.starts_with("sesiones "));
    foto
}

/// María, en las dos bodegas. Lo del dueño: 403, sin cambiar nada. Lo demás le sale bien, y es idéntico tenga o no
/// costos la bodega, también al repetirlo y en los errores que llevan un producto.
///
/// Pasa hoy: el rol se mira desde la 005. Se queda porque desde esta spec hay vendedores de verdad, y porque hace
/// fallar a cualquier ruta nueva hasta decir de quién es.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_lo_que_recibe_un_vendedor_es_igual_con_y_sin_costos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.con_disco(&Disco::nuevo());
    let una = tienda(&prueba, &app, CON_COSTOS).await;
    let otra = tienda(&prueba, &app, SIN_COSTOS).await;
    // Son distintas de verdad: el dueño sí lo ve.
    let gana =
        async |t: &Tienda| ver_con_costo(&app, &t.dueno, 10).await.json(200)["costo"].clone();
    assert_eq!(gana(&una).await["pagado"], PAGADO);
    assert_eq!(gana(&otra).await, Value::Null);
    let hoy = hoy(&prueba).await;

    let contrato = contrato();
    let (mut del_dueno, mut de_los_dos) = (BTreeSet::new(), BTreeSet::new());
    for (ruta, operacion) in en_orden(&contrato) {
        if ruta.starts_with(DEL_PANEL) {
            continue;
        }
        let solo_dueno = ruta.starts_with(DEL_DUENO);
        let antes = solo_dueno.then_some(sin_usos(&prueba).await);
        for (cual, encargo) in encargos(&operacion, 10, &hoy).iter().enumerate() {
            for vez in 1..=2 {
                let r = encargo.enviar(&app, Some(&una.maria)).await;
                let s = encargo.enviar(&app, Some(&otra.maria)).await;
                let caso = format!("{operacion}, pedido {cual}, vez {vez}");
                assert_eq!(
                    lo_que_recibe(&r, una.n),
                    lo_que_recibe(&s, otra.n),
                    "{caso}"
                );
                if solo_dueno {
                    assert_eq!(r.par(), SOLO_DUENO, "{caso}");
                } else if cual == 0 {
                    assert!(r.estado < 300, "{caso}: {} {}", r.estado, r.texto);
                } else if vez == 1 && !["guardar_producto", "quitar_foto"].contains(&&*operacion) {
                    // Es un error de verdad, y no otro que salió bien.
                    assert!((400..500).contains(&r.estado), "{caso}: {}", r.texto);
                }
                for secreto in [&PAGADO.to_string(), PROVEEDOR, &GASTO.to_string()] {
                    assert!(!r.texto.contains(secreto), "{caso}: {}", r.texto);
                }
            }
        }
        if let Some(antes) = antes {
            assert_eq!(sin_usos(&prueba).await, antes, "{operacion} cambió algo");
            del_dueno.insert(operacion);
        } else {
            de_los_dos.insert(operacion);
        }
    }
    // «Qué hace cada uno», con los nombres del contrato.
    let hay =
        |lista: &[&str]| -> BTreeSet<String> { lista.iter().map(|o| (*o).to_owned()).collect() };
    assert_eq!(
        de_los_dos,
        hay(&[
            "anular_venta",
            "buscar_nombre",
            "corregir_stock",
            "crear_cliente",
            "crear_etiquetas",
            "guardar_producto",
            "listar_clientes",
            "listar_productos",
            "listar_ventas",
            "poner_foto",
            "quitar_foto",
            "recibir_mercaderia",
            "registrar_pago",
            "vender",
            "ver_cuenta",
            "ver_foto",
            "ver_resumen",
            "ver_venta",
        ])
    );
    let mut suyas = hay(&[
        "agregar_vendedor",
        "anotar_gasto",
        "anular_pago",
        "cerrar_celular",
        "corregir_cliente",
        "dar_codigo_a_vendedor",
        "guardar_producto_dueno",
        "quitar_gasto",
        "quitar_vendedor",
        "recibir_mercaderia_dueno",
        "revisar_ventas_marcadas",
        "ver_celulares",
        "ver_compras",
        "ver_gastos",
        "ver_producto_dueno",
        "ver_resumen_dueno",
        "ver_suscripcion",
        "ver_vendedores",
        "ver_ventas_marcadas",
    ]);
    suyas.extend(hay(&DE_COMPRAS));
    assert_eq!(del_dueno, suyas);
}

/// Entrar, cambiar su PIN y salir son de los dos, y lo que contestan tampoco dice nada de costos. Con la sesión de
/// una bodega, de quien sea, no se entra al panel.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_su_cuenta_y_el_panel(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.con_disco(&Disco::nuevo());
    let una = tienda(&prueba, &app, CON_COSTOS).await;
    let otra = tienda(&prueba, &app, SIN_COSTOS).await;
    let hoy = hoy(&prueba).await;
    let contrato = contrato();
    let mut del_panel = 0;
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        if ruta.starts_with(DEL_PANEL) && !operacion["security"].is_null() {
            del_panel += 1;
            let ruta = ruta
                .replace("{bodega_id}", &bodega_id(una.n))
                .replace("{activacion_id}", &comun::panel::activacion_id(1));
            let esquema = &operacion["requestBody"]["content"]["application/json"]["schema"];
            let cuerpo = (!esquema.is_null()).then(|| ejemplo(&contrato, esquema, &id(1)));
            for token in [&una.dueno, &una.maria] {
                let r = pedir(&app, &metodo, &ruta, Some(token), cuerpo.clone()).await;
                assert_eq!(r.par(), SIN_SESION_DEL_PANEL, "{metodo} {ruta}");
            }
        }
    }
    assert!(del_panel >= 7, "{del_panel}");

    // Lo que contesta entrar, a ella en las dos bodegas; y a él, lo mismo con su rol.
    let mut dicho = Vec::new();
    for t in [&una, &otra] {
        for (celular, rol) in [
            (celular_de_maria(t.n), "vendedor"),
            (celular_de(t.n), "dueno"),
        ] {
            prueba.codigo_puesto(&celular, CODIGO).await;
            let ingreso = json!({ "celular": celular, "pin": PIN, "dispositivo": aparato(50) });
            let r = pedir(&app, "POST", "/v1/sesiones", None, Some(ingreso)).await;
            assert_eq!(r.json(201)["rol"], rol);
            let token = r.token(201);
            dicho.push((rol, lo_que_recibe(&r, t.n)));
            for operacion in ["cambiar_pin", "salir"] {
                let encargo = &encargos(operacion, 10, &hoy)[0];
                let r = encargo.enviar(&app, Some(&token)).await;
                assert_eq!(r.par(), (204, ""), "{operacion}, {rol}");
            }
            let cuerpo = con_codigo(&celular, CODIGO, OTRO_PIN, 50);
            let r = pedir(&app, "POST", OLVIDADO, None, Some(cuerpo)).await;
            assert_eq!(r.json(201)["rol"], rol);
            let mut creado = r.json(201);
            // Cuándo se creó el código cambia con cada uno.
            creado["restablecido"] = json!(null);
            igualar(&mut creado, &bodega_id(t.n));
            dicho.push((rol, (201, creado.to_string())));
        }
    }
    let (de_una, de_otra) = dicho.split_at(4);
    assert_eq!(de_una, de_otra);
    for (_, (_, texto)) in &dicho {
        assert!(!texto.contains("pagado") && !texto.contains(PROVEEDOR));
    }
}

/// El dueño puede todo, lo suyo y lo de los dos, menos esas operaciones.
async fn el_dueno_puede_todo(prueba: &Prueba, elige: impl Fn(&str) -> bool) -> usize {
    let app = prueba.con_disco(&Disco::nuevo());
    let una = tienda(prueba, &app, CON_COSTOS).await;
    let hoy = hoy(prueba).await;
    let contrato = contrato();
    let mut van = 0;
    for (ruta, operacion) in en_orden(&contrato) {
        if ruta.starts_with(DEL_PANEL) || !elige(&operacion) {
            continue;
        }
        let mut encargo = encargos(&operacion, 20, &hoy).remove(0);
        if operacion == "revisar_ventas_marcadas" {
            let marcadas = ver_marcadas(&app, &una.dueno, None).await.json(200);
            encargo.cuerpo = Carga::Json(json!({ "hasta": marcadas["hasta"] }));
        }
        let r = encargo.enviar(&app, Some(&una.dueno)).await;
        assert!(r.estado < 300, "{operacion}: {} {}", r.estado, r.texto);
        van += 1;
    }
    van
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_dueno_puede_todo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let van = el_dueno_puede_todo(&prueba, |o| !DE_COMPRAS.contains(&o)).await;
    assert!(van >= 37, "solo probó {van}");
}

/// Recién con B2c.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_dueno_completa_y_anula_compras(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let van = el_dueno_puede_todo(&prueba, |o| DE_COMPRAS.contains(&o)).await;
    assert_eq!(van, 2);
}

/// Nadie cambia de rol: ninguna operación lo recibe.
///
/// Pasa hoy, y está para que nadie agregue una después.
#[test]
fn ca_04_ningun_pedido_dice_un_rol() {
    let contrato = contrato();
    let mut piden = Vec::new();
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        let mut vistos = BTreeSet::new();
        let mut por_ver = vec![
            operacion["requestBody"].clone(),
            operacion["parameters"].clone(),
        ];
        while let Some(parte) = por_ver.pop() {
            if let Some(referencia) = parte["$ref"].as_str()
                && vistos.insert(referencia.to_owned())
            {
                let destino = referencia.trim_start_matches('#');
                por_ver.push(contrato.pointer(destino).unwrap().clone());
            }
            let nombrado = !parte["properties"]["rol"].is_null() || parte["name"] == "rol";
            if nombrado {
                piden.push(format!("{metodo} {ruta}"));
            }
            por_ver.extend(
                parte
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(_, v)| v.clone()),
            );
            por_ver.extend(parte.as_array().into_iter().flatten().cloned());
        }
    }
    assert_eq!(piden, Vec::<String>::new());
}
