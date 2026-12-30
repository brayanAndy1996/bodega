//! «Mi plan» y «Solo ver» por la ruta (spec 022, CA-1 a CA-4). Las tablas y los textos son los de
//! `contrato/valores.md`. Cómo se vence una bodega y qué errores salen están en `comun/solo_ver.rs`;
//! las ventas que llegan, en `base_solo_ver_ventas.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use axum::Router;
use comun::compras::{lo_pagado, ruta_anular_compra, ruta_pagado};
use comun::fotos::{Disco, FOTO_CAMBIADA_AL_QUITAR, Paso, foto_id, jpeg, mandar, ruta_foto};
use comun::panel::{
    EJEMPLO, activar_un_mes, bodega_id, buscar, celular_de, deshacer, entrar_al_panel,
    salir_del_panel, ver_bodega,
};
use comun::pin::{AYUDA, OTRO_PIN, con_codigo, crear_codigo, las_cifras, liberar, usar};
use comun::solo_ver::*;
use comun::vendedores::{ROSA, VENDEDORES, dar_codigo, datos_de_vendedor, quitar, ruta_vendedor};
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900000007";

fn ruta_gasto(n: u32) -> String {
    format!("/v1/dueno/gastos/9a57a000-0000-4000-8000-{n:012}")
}

async fn ver_plan(app: &Router, token: &str) -> Respuesta {
    pedir(app, "GET", "/v1/dueno/suscripcion", Some(token), None).await
}

// --- CA-1 ---

/// Lo que ve el dueño de una bodega de cada plan, con sus campos y ninguno más.
#[allow(clippy::too_many_arguments)]
fn mi_plan(
    plan: &str,
    estado: &str,
    ultimo_dia: &str,
    vende_hasta: &str,
    quedan: Option<u32>,
    vende_hasta_hoy: bool,
    cambio_hoy: bool,
) -> Value {
    json!({
        "plan": plan, "estado": estado, "ultimo_dia": ultimo_dia, "vende_hasta": vende_hasta,
        "quedan": quedan, "vende_hasta_hoy": vende_hasta_hoy,
        "celulares": if plan == "negocio" { 5 } else { 1 }, "cambio_hoy": cambio_hoy,
    })
}

/// Pone el plan de la bodega 1 como lo dejaría el panel: los días son los últimos cubiertos.
async fn plan_puesto(
    prueba: &Prueba,
    plan: &str,
    prueba_hasta: &str,
    pagado: Option<&str>,
    movido: &str,
) {
    let fin = |dia: &str| format!("((date '{dia}' + 1)::timestamp AT TIME ZONE 'America/Lima')");
    prueba
        .sql(&format!(
            "UPDATE bodegas SET plan = '{plan}', prueba_hasta = {}, pago_hasta = {},
                    suscripcion_en = timestamptz '{movido}-05' WHERE id = '{}'",
            fin(prueba_hasta),
            pagado.map_or("NULL".to_owned(), fin),
            bodega_id(1),
        ))
        .await;
}

/// La hora de Lima que ve el servidor, con las sesiones recién usadas.
async fn son_las(prueba: &Prueba, hora: &str) {
    prueba.son_las(hora).await;
    prueba
        .sql("UPDATE sesiones SET creada_en = reloj.now(), usada_en = reloj.now()")
        .await;
}

/// Una bodega con su dueño (sesión 1) y un vendedor (sesión 2), y un servidor con reloj de mentira.
async fn con_reloj(prueba: &Prueba) -> (Router, String, String) {
    let app = prueba.servidor_con_reloj().await;
    let dueno = prueba.bodega_al_dia(1).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(50), 50).await;
    (app, dueno, vendedor)
}

/// La tabla de «`MiSuscripcion`», fila por fila, al empezar y al terminar el día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_mi_suscripcion_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    const PRUEBA: &str = "2027-01-06";
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_reloj(&prueba).await;
    // Hoy, plan, pagado hasta, estado, último día, vende hasta, quedan, si hoy es el último.
    for (hoy, plan, pagado, estado, ultimo, vende, quedan, ultimo_de_vender) in [
        (
            "2027-01-01",
            "negocio",
            None,
            "prueba",
            PRUEBA,
            "2027-01-11",
            Some(5),
            false,
        ),
        (
            "2027-01-06",
            "negocio",
            None,
            "prueba",
            PRUEBA,
            "2027-01-11",
            Some(0),
            false,
        ),
        (
            "2027-01-07",
            "negocio",
            None,
            "gracia",
            PRUEBA,
            "2027-01-11",
            None,
            false,
        ),
        (
            "2027-01-11",
            "negocio",
            None,
            "gracia",
            PRUEBA,
            "2027-01-11",
            None,
            true,
        ),
        (
            "2027-01-12",
            "negocio",
            None,
            "solo_ver",
            PRUEBA,
            "2027-01-11",
            None,
            false,
        ),
        (
            "2027-02-25",
            "negocio",
            Some("2027-02-28"),
            "activa",
            "2027-02-28",
            "2027-03-05",
            Some(3),
            false,
        ),
        // Básico: un celular.
        (
            "2027-02-25",
            "basico",
            Some("2027-02-28"),
            "activa",
            "2027-02-28",
            "2027-03-05",
            Some(3),
            false,
        ),
    ] {
        plan_puesto(&prueba, plan, PRUEBA, pagado, "2026-12-22 10:00:00").await;
        for hora in ["00:00:00", "23:59:59"] {
            son_las(&prueba, &format!("{hoy} {hora}")).await;
            let esperado = mi_plan(plan, estado, ultimo, vende, quedan, ultimo_de_vender, false);
            assert_eq!(
                ver_plan(&app, &dueno).await.json(200),
                esperado,
                "{hoy} {hora} {plan}"
            );
        }
    }
    // Solo el dueño, también en «Solo ver»; y sin sesión, nada.
    let respuesta = ver_plan(&app, &vendedor).await;
    assert_eq!(respuesta.par(), SOLO_DUENO);
    let respuesta = pedir(&app, "GET", "/v1/dueno/suscripcion", None, None).await;
    assert_eq!(respuesta.par(), SESION_CERRADA);
}

/// `cambio_hoy`: el plan se movió hoy, en la hora de Lima, y hay un pago que vale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cambio_hoy_a_medianoche(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_reloj(&prueba).await;
    son_las(&prueba, "2027-02-01 12:00:00").await;
    for (movido, pagado, cambio) in [
        ("2027-01-31 23:59:59", Some("2027-02-28"), false),
        ("2027-02-01 00:00:00", Some("2027-02-28"), true),
        // Movido hoy, sin un pago que valga: se deshizo, o nunca pagó.
        ("2027-02-01 00:00:00", None, false),
    ] {
        plan_puesto(&prueba, "negocio", "2027-02-01", pagado, movido).await;
        let visto = ver_plan(&app, &dueno).await.json(200);
        assert_eq!(visto["cambio_hoy"], cambio, "{movido} {pagado:?}");
    }
}

/// Activado desde el panel, «Mi plan» lo dice en el pedido siguiente, sin montos ni pagos; y cada
/// bodega ve solo lo suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_activar_se_ve_y_no_lleva_montos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    let una = prueba.bodega_al_dia(1).await;
    let otra = prueba.bodega_al_dia(2).await;
    let dia = |cuanto: &str| {
        format!("SELECT (((now() AT TIME ZONE 'America/Lima')::date {cuanto})::date)::text")
    };
    let fin_de_prueba = prueba.filas(&dia("+ 9")).await.remove(0);
    let gracia_de_prueba = prueba.filas(&dia("+ 14")).await.remove(0);
    let en_prueba = mi_plan(
        "negocio",
        "prueba",
        &fin_de_prueba,
        &gracia_de_prueba,
        Some(9),
        false,
        false,
    );
    assert_eq!(ver_plan(&app, &una).await.json(200), en_prueba);

    activar_un_mes(&app, &admin, (1, 1), "basico")
        .await
        .json(200);
    let visto = ver_plan(&app, &una).await.json(200);
    assert_eq!(
        (
            &visto["plan"],
            &visto["estado"],
            &visto["celulares"],
            &visto["cambio_hoy"]
        ),
        (&json!("basico"), &json!("activa"), &json!(1), &json!(true))
    );
    let campos: Vec<&String> = visto.as_object().unwrap().keys().collect();
    let mut esperados = en_prueba.as_object().unwrap().keys().collect::<Vec<_>>();
    esperados.sort();
    assert_eq!(campos, esperados, "ni montos, ni pagos, ni quién lo anotó");
    assert_eq!(ver_plan(&app, &otra).await.json(200), en_prueba);

    deshacer(&app, &admin, (1, 1)).await.json(200);
    let visto = ver_plan(&app, &una).await.json(200);
    assert_eq!(visto, en_prueba, "sin un pago que valga no dice que cambió");
}

/// `GET /v1/productos` dice a todos si la bodega está en «Solo ver», desde la medianoche exacta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_la_lista_dice_solo_ver_desde_la_medianoche(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_reloj(&prueba).await;
    let vecina = prueba.bodega_al_dia(2).await;
    plan_puesto(
        &prueba,
        "negocio",
        "2027-01-06",
        None,
        "2026-12-22 10:00:00",
    )
    .await;
    prueba
        .sql(&format!(
            "UPDATE bodegas SET prueba_hasta = timestamptz '2027-06-01 00:00:00-05' WHERE id = '{}'",
            bodega_id(2)
        ))
        .await;
    for (hora, solo_ver) in [
        ("2027-01-11 23:59:59", false),
        ("2027-01-12 00:00:00", true),
    ] {
        son_las(&prueba, hora).await;
        for token in [&dueno, &vendedor] {
            let lista = listar(&app, token).await.json(200);
            assert_eq!(lista["solo_ver"], solo_ver, "{hora}");
        }
        let lista = listar(&app, &vecina).await.json(200);
        assert_eq!(lista["solo_ver"], false, "{hora}");
    }
}

// --- CA-2 y CA-3 ---

#[derive(Clone, Copy, PartialEq)]
enum Clase {
    /// Solo lee.
    Lee,
    NoEntra,
    /// Vender: tiene su regla.
    Regla,
    /// Escribe y sigue igual en «Solo ver».
    Sigue,
}

/// La fila de «Qué se puede en «Solo ver»» en que está cada operación que escribe. Una nueva se
/// agrega aquí a mano: mientras no esté, [`sin_clasificar`] la denuncia.
fn fila_de(operacion: &str) -> Option<Clase> {
    Some(match operacion {
        "guardar_producto"
        | "guardar_producto_dueno"
        | "poner_foto"
        | "quitar_foto"
        | "recibir_mercaderia"
        | "recibir_mercaderia_dueno"
        | "corregir_stock"
        | "crear_cliente"
        | "corregir_cliente"
        | "registrar_pago"
        | "anular_pago"
        | "anular_venta"
        | "anotar_gasto"
        | "quitar_gasto"
        | "agregar_vendedor"
        | "completar_compra"
        | "anular_compra" => Clase::NoEntra,
        "vender" => Clase::Regla,
        "crear_etiquetas"
        | "revisar_ventas_marcadas"
        | "registrar_bodega"
        | "ingresar"
        | "salir"
        | "cambiar_pin"
        | "crear_pin_con_codigo"
        | "cerrar_celular"
        // A quien ya tiene acceso. Devolvérselo a quien no, tampoco entra: `base_vendedores.rs`.
        | "dar_codigo_a_vendedor"
        | "quitar_vendedor"
        | "panel_ingresar"
        | "panel_salir"
        | "panel_buscar_bodegas"
        | "panel_activar"
        | "panel_deshacer"
        | "panel_crear_codigo_de_pin"
        | "panel_liberar_numero" => Clase::Sigue,
        _ => return None,
    })
}

/// Cada operación del contrato con su clase. Un `GET` solo lee.
fn clasificadas(contrato: &Value) -> Vec<(String, Option<Clase>)> {
    operaciones(contrato)
        .into_iter()
        .map(|(metodo, _, operacion)| {
            let nombre = operacion["operationId"].as_str().unwrap().to_owned();
            let clase = if metodo == "GET" {
                Some(Clase::Lee)
            } else {
                fila_de(&nombre)
            };
            (nombre, clase)
        })
        .collect()
}

fn sin_clasificar(contrato: &Value) -> Vec<String> {
    clasificadas(contrato)
        .into_iter()
        .filter(|(_, clase)| clase.is_none())
        .map(|(nombre, _)| nombre)
        .collect()
}

#[derive(Clone)]
enum Cuerpo {
    Nada,
    Json(Value),
    Foto(Vec<u8>),
}

#[derive(Clone)]
struct Pedido {
    operacion: &'static str,
    metodo: &'static str,
    ruta: String,
    cuerpo: Cuerpo,
}

impl Pedido {
    async fn enviar(&self, app: &Router, token: &str) -> Respuesta {
        match &self.cuerpo {
            Cuerpo::Foto(jpeg) => {
                mandar(app, self.metodo, &self.ruta, Some(token), jpeg.clone()).await
            }
            Cuerpo::Json(json) => {
                pedir(
                    app,
                    self.metodo,
                    &self.ruta,
                    Some(token),
                    Some(json.clone()),
                )
                .await
            }
            Cuerpo::Nada => pedir(app, self.metodo, &self.ruta, Some(token), None).await,
        }
    }
}

struct Montada {
    prueba: Prueba,
    app: Router,
    disco: Arc<Disco>,
    bodega: String,
    dueno: String,
    vendedor: String,
    /// El día de Lima, según la base.
    hoy: String,
}

/// Una bodega al día con lo que cada operación necesita para salir bien: tres productos, uno con
/// foto, otro para corregir, un cliente que debe y ya pagó algo, dos ventas, dos llegadas sin lo pagado y un gasto.
async fn montada(prueba: Prueba) -> Montada {
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
    let dueno = prueba.bodega_al_dia(1).await;
    let bodega = bodega_id(1);
    prueba.vendedor(&bodega, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(50), 50).await;
    for (n, datos) in [
        (1, con(leche(), "stock", 100)),
        (2, con(datos(None, "Galleta inventada", 100), "stock", 20)),
        (3, datos(None, "Fideo inventado", 290)),
        (4, con(datos(None, "Avena inventada", 300), "stock", 10)),
    ] {
        guardar(&app, &dueno, &id(n), datos).await.json(201);
    }
    let ruta = ruta_foto(&id(2), &foto_id(1));
    mandar(&app, "PUT", &ruta, Some(&dueno), jpeg(1))
        .await
        .json(200);
    crear_cliente(&app, &dueno, 1, datos_de_cliente("Clienta inventada", None))
        .await
        .json(201);
    let una = venta(&[linea(1, 1, 450)], yape(), 450);
    vender(&app, &dueno, 1, una).await.json(201);
    let fiada = venta(&[otro_monto(5_000)], fiado(1), 5_000);
    vender(&app, &dueno, 2, fiada).await.json(201);
    pagar(&app, &dueno, 1, 1, 1_000, "efectivo").await.json(201);
    for l in [8, 9] {
        recibir(&app, &dueno, l, llegada(1, 5)).await.json(201);
    }
    let hoy = prueba
        .filas("SELECT (now() AT TIME ZONE 'America/Lima')::date::text")
        .await
        .remove(0);
    let gasto = json!({ "concepto": "Luz", "monto": 8_640, "fecha": hoy });
    poner(&app, &dueno, &ruta_gasto(1), gasto).await.json(201);
    Montada {
        prueba,
        app,
        disco,
        bodega,
        dueno,
        vendedor,
        hoy,
    }
}

/// Un pedido de cada operación que no entra, que con la bodega al día sale bien.
fn los_que_no_entran(hoy: &str) -> Vec<Pedido> {
    let put = |operacion, ruta: String, cuerpo: Value| Pedido {
        operacion,
        metodo: "PUT",
        ruta,
        cuerpo: Cuerpo::Json(cuerpo),
    };
    vec![
        put(
            "guardar_producto",
            format!("/v1/productos/{}", id(10)),
            datos(None, "Atún inventado", 700),
        ),
        put(
            "guardar_producto_dueno",
            ruta_dueno(11),
            json!({ "datos": datos(None, "Sal inventada", 120), "costo": 80 }),
        ),
        Pedido {
            operacion: "poner_foto",
            metodo: "PUT",
            ruta: ruta_foto(&id(3), &foto_id(3)),
            cuerpo: Cuerpo::Foto(jpeg(3)),
        },
        Pedido {
            operacion: "quitar_foto",
            metodo: "DELETE",
            ruta: ruta_foto(&id(2), &foto_id(1)),
            cuerpo: Cuerpo::Nada,
        },
        put("recibir_mercaderia", ruta_llegada(1), llegada(1, 5)),
        put(
            "recibir_mercaderia_dueno",
            ruta_compra(2),
            compra(llegada(1, 5), Some(1_000), None),
        ),
        put(
            "corregir_stock",
            ruta_correccion(1),
            correccion(4, 10, 8, Some("conteo")),
        ),
        put(
            "crear_cliente",
            ruta_cliente(2),
            datos_de_cliente("Cliente nuevo", None),
        ),
        put(
            "corregir_cliente",
            ruta_cliente_dueno(1),
            con(datos_de_cliente("Clienta corregida", None), "edicion", 1),
        ),
        put(
            "registrar_pago",
            ruta_pago(1, 2),
            datos_de_pago(500, "efectivo"),
        ),
        put("anular_pago", ruta_anular_pago(1), json!({})),
        put(
            "anular_venta",
            ruta_anulacion(1),
            json!({ "hora": reloj() }),
        ),
        put(
            "anotar_gasto",
            ruta_gasto(2),
            json!({ "concepto": "Agua", "monto": 2_000, "fecha": hoy }),
        ),
        put(
            "quitar_gasto",
            format!("{}/anulacion", ruta_gasto(1)),
            json!({}),
        ),
        put(
            "agregar_vendedor",
            ruta_vendedor(9),
            datos_de_vendedor("Rosa", ROSA, PIN),
        ),
        put("completar_compra", ruta_pagado(9), lo_pagado(4_200, None)),
        put("anular_compra", ruta_anular_compra(8), json!({})),
    ]
}

/// Con la bodega en «Solo ver»: lo que no entra no cambia ninguna fila ni archivo, lo repetido se
/// contesta como siempre y lo demás sigue. Recorre `openapi.json` (CA-3).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_en_solo_ver_no_se_guarda_nada_y_lo_demas_sigue(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let contrato = contrato();
    assert_eq!(sin_clasificar(&contrato), Vec::<String>::new(), "CA-3");
    // Una ruta nueva que escribe, sin fila, se denuncia.
    let mut con_otra = contrato.clone();
    con_otra["paths"]["/v1/inventada"] = json!({ "post": { "operationId": "inventada" } });
    assert_eq!(sin_clasificar(&con_otra), ["inventada"]);
    let de_clase = |clase: Clase| -> BTreeSet<String> {
        clasificadas(&contrato)
            .into_iter()
            .filter(|(_, suya)| *suya == Some(clase))
            .map(|(nombre, _)| nombre)
            .collect()
    };

    let m = montada(Prueba::nueva(conexion)).await;
    let Montada {
        prueba,
        app,
        disco,
        bodega,
        dueno,
        vendedor,
        hoy,
    } = &m;
    let pedidos = los_que_no_entran(hoy);
    let cubiertos: BTreeSet<String> = pedidos.iter().map(|p| p.operacion.to_owned()).collect();
    assert_eq!(
        cubiertos,
        de_clase(Clase::NoEntra),
        "cada una con su pedido"
    );
    assert_eq!(pedidos.len(), 17);

    // Sobra un archivo: tampoco se borra.
    disco.sembrar(bodega, &foto_id(99), &jpeg(99));
    prueba.vencer_hace(bodega, DIA).await;
    let mut entraron = Vec::new();
    for pedido in &pedidos {
        let del_dueno = pedido.ruta.starts_with("/v1/dueno/");
        for (quien, token, esperado) in [
            ("dueño", dueno, SOLO_VER),
            (
                "vendedor",
                vendedor,
                if del_dueno { SOLO_DUENO } else { SOLO_VER },
            ),
        ] {
            let antes = (sin_cuentas(prueba).await, disco.todo());
            let r = pedido.enviar(app, token).await;
            let cambio = antes != (sin_cuentas(prueba).await, disco.todo());
            if r.par() != esperado || cambio {
                let cambio = if cambio { ", y cambió algo" } else { "" };
                entraron.push(format!(
                    "{} ({quien}): {}{cambio}",
                    pedido.operacion, r.estado
                ));
            }
        }
    }
    assert_eq!(entraron, Vec::<String>::new(), "entraron en «Solo ver»");

    // Al día, los mismos pedidos salen bien: lo de arriba no era por estar mal hechos.
    prueba.al_dia(bodega).await;
    for pedido in &pedidos {
        let r = pedido.enviar(app, dueno).await;
        assert!(
            matches!(r.estado, 200 | 201),
            "{}: {} {}",
            pedido.operacion,
            r.estado,
            r.texto
        );
    }

    // Vencida otra vez, repetir lo que ya entró da 200 y no cambia nada. Agregar otra vez a la misma persona es
    // darle otro código, que también entra: 201, y cambia solo eso (spec 023).
    prueba.vencer_hace(bodega, DIA).await;
    let es_agregar = |p: &&Pedido| p.operacion == "agregar_vendedor";
    let agregar = pedidos.iter().find(es_agregar).unwrap();
    let personas = "SELECT u::text FROM usuarios u ORDER BY id";
    let habia = prueba.filas(personas).await;
    let r = agregar.enviar(app, dueno).await;
    assert_eq!(r.estado, 201, "{}", r.texto);
    assert_eq!(prueba.filas(personas).await, habia);
    let antes = (prueba.sin_sesiones().await, disco.todo());
    for pedido in pedidos.iter().filter(|p| !es_agregar(p)) {
        let r = pedido.enviar(app, dueno).await;
        assert_eq!(r.estado, 200, "{}: {}", pedido.operacion, r.texto);
    }
    assert_eq!(antes, (prueba.sin_sesiones().await, disco.todo()));

    lo_demas_sigue(&m, &de_clase).await;
}

/// Lo guardado, sin los topes: agregar a un vendedor cuenta el pedido y, si no entra, lo devuelve.
async fn sin_cuentas(prueba: &Prueba) -> Vec<String> {
    let mut foto = prueba.sin_sesiones().await;
    foto.retain(|fila| !fila.starts_with("intentos_ingreso "));
    foto
}

/// Todo lo que lee, vender y lo que sigue igual, con la bodega 1 en «Solo ver».
async fn lo_demas_sigue(m: &Montada, de_clase: &dyn Fn(Clase) -> BTreeSet<String>) {
    let Montada {
        prueba,
        app,
        dueno,
        vendedor,
        ..
    } = m;
    let celular = celular_de(1);

    let lista = listar(app, vendedor).await.json(200);
    assert_eq!(lista["solo_ver"], true);
    let lecturas: BTreeMap<&str, String> = [
        ("salud", "/v1/salud".to_owned()),
        ("ayuda", AYUDA.to_owned()),
        ("ver_celulares", "/v1/dueno/celulares".to_owned()),
        ("listar_productos", "/v1/productos".to_owned()),
        ("listar_clientes", "/v1/clientes?desde=0".to_owned()),
        ("ver_cuenta", format!("{}/cuenta", ruta_cliente(1))),
        ("ver_foto", format!("/v1/fotos/{}", foto_id(3))),
        ("ver_gastos", "/v1/dueno/gastos".to_owned()),
        ("ver_compras", "/v1/dueno/compras".to_owned()),
        ("listar_ventas", "/v1/ventas".to_owned()),
        ("ver_venta", ruta_venta(2)),
        (
            "ver_ventas_marcadas",
            "/v1/dueno/ventas-marcadas".to_owned(),
        ),
        ("buscar_nombre", "/v1/nombres/7750000000014".to_owned()),
        ("ver_resumen", "/v1/resumen".to_owned()),
        ("ver_resumen_dueno", "/v1/dueno/resumen".to_owned()),
        ("ver_producto_dueno", ruta_dueno(1)),
        ("ver_suscripcion", "/v1/dueno/suscripcion".to_owned()),
        ("ver_vendedores", VENDEDORES.to_owned()),
    ]
    .into();
    // La que falta es del panel: se mira más abajo, con su sesión.
    let mut vistas: BTreeSet<String> = lecturas.keys().map(|n| (*n).to_owned()).collect();
    vistas.insert("panel_ver_bodega".to_owned());
    assert_eq!(vistas, de_clase(Clase::Lee), "cada lectura con su pedido");
    let antes = prueba.sin_sesiones().await;
    for (nombre, ruta) in &lecturas {
        let r = pedir(app, "GET", ruta, Some(dueno), None).await;
        assert_eq!(r.estado, 200, "{nombre}: {}", r.texto);
    }
    assert_eq!(prueba.sin_sesiones().await, antes, "leer cambió algo");

    // Vender tiene su regla: entra, marcada, con dueño o vendedor.
    for (v, token) in [(20, dueno), (21, vendedor)] {
        let una = venta(&[linea(1, 1, 450)], yape(), 450);
        vender(app, token, v, una).await.json(201);
        assert_eq!(prueba.marcas_de(v).await.as_deref(), Some("en_solo_ver"));
    }

    let mut hechas = BTreeSet::new();
    let mut hecha = |nombre: &str, r: &Respuesta, estado: u16| {
        assert_eq!(r.estado, estado, "{nombre}: {}", r.texto);
        hechas.insert(nombre.to_owned());
    };
    let etiquetas = json!({
        "tamano": "a4", "etiquetas": [{ "producto_id": id(1), "cuantas": 1 }],
    });
    let r = pedir(app, "POST", "/v1/etiquetas", Some(dueno), Some(etiquetas)).await;
    hecha("crear_etiquetas", &r, 200);
    let marcadas = ver_marcadas(app, dueno, None).await.json(200);
    let r = revisar_marcadas(app, dueno, marcadas["hasta"].clone()).await;
    hecha("revisar_ventas_marcadas", &r, 200);
    assert_eq!(r.json(200)["nuevas"], 0);
    let otra = registro("Bodega inventada", &celular_de(4), PIN);
    let r = registrar(app, &bodega_id(4), otra).await;
    hecha("registrar_bodega", &r, 201);
    let r = ingresar(app, &celular, PIN).await;
    hecha("ingresar", &r, 201);
    let r = salir(app, &r.token(201)).await;
    hecha("salir", &r, 204);
    let suya = format!("SELECT id::text FROM sesiones WHERE huella = sha256('{vendedor}')");
    let suya = prueba.filas(&suya).await.remove(0);
    let ruta = format!("/v1/dueno/celulares/{suya}");
    let r = pedir(app, "DELETE", &ruta, Some(dueno), None).await;
    hecha("cerrar_celular", &r, 200);
    prueba.con_vendedor(1, 1, ("Luz", "900000012")).await;
    let r = dar_codigo(app, dueno, 1).await;
    hecha("dar_codigo_a_vendedor", &r, 201);
    let r = quitar(app, dueno, 1).await;
    hecha("quitar_vendedor", &r, 200);
    let r = cambiar_pin(app, dueno, PIN, "702945").await;
    hecha("cambiar_pin", &r, 204);

    // El panel entero.
    let admin = prueba.crea_al_administrador(EJEMPLO).await;
    let r = entrar_al_panel(app, admin.ingreso(&admin.codigo())).await;
    hecha("panel_ingresar", &r, 201);
    let panel = r.token(201);
    let r = buscar(
        app,
        &panel,
        json!({ "filtro": "todas", "texto": null, "siguiente": null }),
    )
    .await;
    hecha("panel_buscar_bodegas", &r, 200);
    ver_bodega(app, &panel, 1).await.json(200);
    let r = crear_codigo(app, &panel, 1).await;
    hecha("panel_crear_codigo_de_pin", &r, 201);
    let cuerpo = con_codigo(&celular, &las_cifras(&r), OTRO_PIN, 8);
    let r = usar(app, cuerpo).await;
    hecha("crear_pin_con_codigo", &r, 201);
    prueba.bodega_al_dia(3).await;
    prueba.vencer_hace(&bodega_id(3), DIA).await;
    let r = liberar(app, &panel, 3).await;
    hecha("panel_liberar_numero", &r, 200);
    let r = activar_un_mes(app, &panel, (1, 1), "negocio").await;
    hecha("panel_activar", &r, 200);
    let r = deshacer(app, &panel, (1, 1)).await;
    hecha("panel_deshacer", &r, 200);
    let r = salir_del_panel(app, &panel).await;
    hecha("panel_salir", &r, 204);
    assert_eq!(hechas, de_clase(Clase::Sigue), "cada una con su pedido");
}

/// El 403 `solo_ver` va al final: 400, 401, `solo_dueno`, 422, 404 y 409 salen como siempre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_403_va_despues_de_los_demas_errores(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let Montada {
        prueba,
        app,
        disco,
        bodega,
        dueno,
        vendedor,
        hoy,
    } = montada(Prueba::nueva(conexion)).await;
    prueba.vencer_hace(&bodega, DIA).await;
    let antes = (prueba.sin_sesiones().await, disco.todo());
    // Lo que está bien pedido sí llega al final.
    let gasto =
        |concepto: &str, monto: i64| json!({ "concepto": concepto, "monto": monto, "fecha": hoy });
    let r = poner(&app, &dueno, &ruta_gasto(5), gasto("Agua", 100)).await;
    assert_eq!(r.par(), SOLO_VER);

    let ruta = format!("/v1/productos/{}", id(10));
    let r = poner(&app, &dueno, &ruta, json!({ "nombre": 1 })).await;
    assert_eq!(r.par(), PEDIDO_INVALIDO);
    let cuerpo = Some(datos_de_cliente("Alguien", None));
    let r = pedir(&app, "PUT", &ruta_cliente(5), None, cuerpo).await;
    assert_eq!(r.par(), SESION_CERRADA);
    let r = poner(&app, &vendedor, &ruta_gasto(5), gasto("Agua", 100)).await;
    assert_eq!(r.par(), SOLO_DUENO);

    // 422
    let r = guardar(&app, &dueno, &id(10), datos(None, "Atún inventado", 0)).await;
    assert_eq!(r.par(), PRECIO_INVALIDO);
    let r = recibir(&app, &dueno, 5, llegada(1, 0)).await;
    assert_eq!(r.par(), CANTIDAD_INVALIDA);
    let r = crear_cliente(&app, &dueno, 5, datos_de_cliente("", None)).await;
    assert_eq!(r.par(), NOMBRE_DE_CLIENTE_INVALIDO);
    let r = pagar(&app, &dueno, 1, 5, 857, "efectivo").await;
    assert_eq!(r.par(), PAGO_INVALIDO);
    let r = poner(&app, &dueno, &ruta_gasto(5), gasto("Agua", 0)).await;
    assert_eq!(
        (r.estado, &r.json(422)["codigo"]),
        (422, &json!("gasto_invalido"))
    );

    // 404
    let r = recibir(&app, &dueno, 5, llegada(99, 1)).await;
    assert_eq!(r.par(), PRODUCTO_NO_EXISTE);
    let r = corregir(&app, &dueno, 5, correccion(99, 1, 2, None)).await;
    assert_eq!(r.par(), PRODUCTO_NO_EXISTE);
    let r = pagar(&app, &dueno, 99, 5, 500, "efectivo").await;
    assert_eq!(r.par(), CLIENTE_NO_EXISTE);
    let r = anular_pago(&app, &dueno, 99).await;
    assert_eq!(r.par(), PAGO_NO_EXISTE);
    let r = anular(&app, &dueno, 99).await;
    assert_eq!(r.par(), VENTA_NO_EXISTE);
    let ruta = format!("{}/anulacion", ruta_gasto(99));
    let r = poner(&app, &dueno, &ruta, json!({})).await;
    assert_eq!(r.json(404)["codigo"], "gasto_no_existe");
    let r = corregir_cliente(&app, &dueno, 99, datos_de_cliente("Nadie", None), 1).await;
    assert_eq!(r.par(), CLIENTE_NO_EXISTE);
    let ruta = ruta_foto(&id(99), &foto_id(5));
    let r = mandar(&app, "PUT", &ruta, Some(&dueno), jpeg(5)).await;
    assert_eq!(r.par(), PRODUCTO_NO_EXISTE);

    // 409
    let repetido = datos(Some("7751271021975"), "Otra leche", 500);
    let r409 = |r: &Respuesta, codigo: &str| {
        assert_eq!(r.json(409)["codigo"], codigo, "{}", r.texto);
    };
    r409(
        &guardar(&app, &dueno, &id(10), repetido).await,
        "codigo_repetido",
    );
    let cambiado = con(datos(Some("7751271021975"), "Leche", 999), "edicion", 99);
    r409(
        &guardar(&app, &dueno, &id(1), cambiado).await,
        "producto_cambiado",
    );
    r409(
        &recibir(&app, &dueno, 9, llegada(1, 6)).await,
        "ya_guardado",
    );
    let en_kilos = con(llegada(1, 5), "se_vende_por", "kilo");
    r409(&recibir(&app, &dueno, 5, en_kilos).await, "forma_cambiada");
    r409(
        &corregir(&app, &dueno, 5, correccion(4, 3, 2, None)).await,
        "stock_cambiado",
    );
    let otro_nombre = datos_de_cliente("Otra persona", None);
    r409(
        &crear_cliente(&app, &dueno, 1, otro_nombre.clone()).await,
        "cliente_ya_guardado",
    );
    r409(
        &corregir_cliente(&app, &dueno, 1, otro_nombre, 9).await,
        "cliente_cambiado",
    );
    r409(
        &pagar(&app, &dueno, 1, 1, 900, "efectivo").await,
        "pago_ya_guardado",
    );
    r409(
        &pagar(&app, &dueno, 1, 5, 999_990, "efectivo").await,
        "pago_mayor_que_la_deuda",
    );
    r409(
        &poner(&app, &dueno, &ruta_gasto(1), gasto("Luz", 1)).await,
        "gasto_ya_guardado",
    );
    let ruta = ruta_foto(&id(2), &foto_id(9));
    let r = pedir(&app, "DELETE", &ruta, Some(&dueno), None).await;
    r409(&r, FOTO_CAMBIADA_AL_QUITAR.0);
    let ruta = format!("{}?antes={}", ruta_foto(&id(2), &foto_id(5)), foto_id(9));
    let r = mandar(&app, "PUT", &ruta, Some(&dueno), jpeg(5)).await;
    r409(&r, "foto_cambiada");

    assert_eq!(antes, (prueba.sin_sesiones().await, disco.todo()));
}

/// Una foto en «Solo ver» no toca el disco, ni para escribir ni para borrar las que sobran. La que el
/// producto ya tiene da 200, y si faltaba su archivo se escribe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_una_foto_nueva_no_toca_el_disco(_: PgPoolOptions, conexion: PgConnectOptions) {
    let Montada {
        prueba,
        app,
        disco,
        bodega,
        dueno,
        ..
    } = montada(Prueba::nueva(conexion)).await;
    disco.sembrar(&bodega, &foto_id(99), &jpeg(99));
    prueba.vencer_hace(&bodega, DIA).await;
    let antes = (prueba.sin_sesiones().await, disco.todo());
    let escritas = disco.van(Paso::Guardar);

    // A uno sin foto y a uno que la cambia; también con el disco lleno.
    let nueva = ruta_foto(&id(3), &foto_id(5));
    let otra = format!("{}?antes={}", ruta_foto(&id(2), &foto_id(6)), foto_id(1));
    for libres in [100_000_000_000, 0] {
        disco.quedan_libres(libres);
        for ruta in [&nueva, &otra] {
            let r = mandar(&app, "PUT", ruta, Some(&dueno), jpeg(5)).await;
            assert_eq!(r.par(), SOLO_VER, "{libres} libres");
        }
    }
    assert_eq!(antes, (prueba.sin_sesiones().await, disco.todo()));
    assert_eq!(
        disco.van(Paso::Guardar),
        escritas,
        "escribió y después borró"
    );

    disco.quedan_libres(100_000_000_000);
    let suya = ruta_foto(&id(2), &foto_id(1));
    mandar(&app, "PUT", &suya, Some(&dueno), jpeg(1))
        .await
        .json(200);
    assert_eq!(antes.1, disco.todo());
    disco.perder(&bodega, &foto_id(1));
    mandar(&app, "PUT", &suya, Some(&dueno), jpeg(1))
        .await
        .json(200);
    assert!(
        disco.hay(&bodega).contains(&foto_id(1)),
        "se escribe otra vez"
    );
}

// --- CA-4 ---

/// Un pago de S/ 10.00 que entró antes de vencer, repetido después: 200, una sola vez. Uno nuevo: 403.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_el_pago_repetido_entra_una_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let dueno = prueba.bodega_al_dia(1).await;
    crear_cliente(&app, &dueno, 1, datos_de_cliente("Clienta inventada", None))
        .await
        .json(201);
    let fiada = venta(&[otro_monto(5_000)], fiado(1), 5_000);
    vender(&app, &dueno, 1, fiada).await.json(201);
    let primero = pagar(&app, &dueno, 1, 1, 1_000, "efectivo").await.json(201);
    assert_eq!(primero["cliente"]["deuda"], 4_000);

    prueba.vencer_hace(&bodega_id(1), DIA).await;
    let antes = prueba.sin_sesiones().await;
    for _ in 0..2 {
        let repetido = pagar(&app, &dueno, 1, 1, 1_000, "efectivo").await;
        assert_eq!(repetido.json(200), primero);
    }
    assert_eq!(prueba.sin_sesiones().await, antes);
    let nuevo = pagar(&app, &dueno, 1, 2, 1_000, "efectivo").await;
    assert_eq!(nuevo.par(), SOLO_VER);
    assert_eq!(prueba.sin_sesiones().await, antes);
    let cuenta = ver_cuenta(&app, &dueno, 1, None).await.json(200);
    assert_eq!(cuenta["cliente"]["deuda"], 4_000);
    let pagos = cuenta["movimientos"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["tipo"] == "pago")
        .count();
    assert_eq!(pagos, 1);
}
