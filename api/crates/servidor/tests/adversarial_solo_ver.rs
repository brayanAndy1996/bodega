//! Ataques a «Solo ver» (spec 022, A1): anotar algo sin plan, perder o repetir una venta que ocurrió, y
//! que se sepa de más. No repite lo de `base_solo_ver.rs` ni `base_solo_ver_ventas.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;

use axum::Router;
use comun::fotos::*;
use comun::panel::*;
use comun::solo_ver::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900000007";
const HORA: i64 = 60 * MINUTO;

fn ruta_gasto(n: u32) -> String {
    format!("/v1/dueno/gastos/9a57a000-0000-4000-8000-{n:012}")
}

/// «Otro monto» de S/ 1.00, por Yape.
fn una() -> Value {
    venta(&[otro_monto(100)], yape(), 100)
}

async fn hoy_en_lima(prueba: &Prueba) -> String {
    prueba
        .filas("SELECT (now() AT TIME ZONE 'America/Lima')::date::text")
        .await
        .remove(0)
}

/// Un pedido, con JSON o con una imagen.
#[derive(Clone)]
struct Pedido {
    metodo: &'static str,
    ruta: String,
    cuerpo: Option<Value>,
    foto: Option<u32>,
}

fn put(ruta: String, cuerpo: Value) -> Pedido {
    Pedido {
        metodo: "PUT",
        ruta,
        cuerpo: Some(cuerpo),
        foto: None,
    }
}

impl Pedido {
    async fn va(&self, app: &Router, token: &str) -> Respuesta {
        match self.foto {
            Some(n) => mandar(app, self.metodo, &self.ruta, Some(token), jpeg(n)).await,
            None => {
                pedir(
                    app,
                    self.metodo,
                    &self.ruta,
                    Some(token),
                    self.cuerpo.clone(),
                )
                .await
            }
        }
    }
}

fn poniendo_la(producto: u32, foto: u32, antes: Option<u32>) -> Pedido {
    Pedido {
        metodo: "PUT",
        ruta: ruta_poner(producto, foto, antes),
        cuerpo: None,
        foto: Some(foto),
    }
}

/// Lo que una bodega al día fue haciendo con las 14 operaciones, y vender, en orden: crear, cambiar,
/// deshacer y volver a hacer.
fn la_historia(hoy: &str) -> Vec<Pedido> {
    let gasto =
        |concepto: &str, monto: i64| json!({ "concepto": concepto, "monto": monto, "fecha": hoy });
    let leche_a = |precio: i64| datos(Some("7751271021975"), "Leche inventada", precio);
    vec![
        put(
            format!("/v1/productos/{}", id(1)),
            con(leche_a(450), "stock", 100),
        ),
        put(
            format!("/v1/productos/{}", id(1)),
            con(leche_a(500), "edicion", 1),
        ),
        put(
            ruta_dueno(2),
            json!({ "datos": con(datos(None, "Sal inventada", 120), "stock", 10), "costo": 80 }),
        ),
        poniendo_la(1, 1, None),
        poniendo_la(1, 2, Some(1)),
        poniendo_la(2, 3, None),
        Pedido {
            metodo: "DELETE",
            ruta: ruta_foto(&id(2), &foto_id(3)),
            cuerpo: None,
            foto: None,
        },
        put(ruta_llegada(1), llegada(1, 5)),
        put(ruta_compra(2), compra(llegada(1, 5), Some(1_000), None)),
        put(ruta_correccion(1), correccion(1, 110, 90, Some("conteo"))),
        put(ruta_cliente(1), datos_de_cliente("Clienta inventada", None)),
        put(
            ruta_cliente_dueno(1),
            con(datos_de_cliente("Clienta corregida", None), "edicion", 1),
        ),
        put(ruta_venta(1), venta(&[otro_monto(5_000)], fiado(1), 5_000)),
        put(ruta_venta(2), venta(&[linea(1, 2, 500)], yape(), 1_000)),
        put(ruta_pago(1, 1), datos_de_pago(1_000, "efectivo")),
        put(ruta_pago(1, 2), datos_de_pago(500, "yape_plin")),
        put(ruta_anular_pago(1), json!({})),
        put(ruta_anulacion(2), json!({ "hora": reloj() })),
        put(ruta_gasto(1), gasto("Luz", 8_640)),
        put(ruta_gasto(2), gasto("Agua", 2_000)),
        put(format!("{}/anulacion", ruta_gasto(1)), json!({})),
    ]
}

/// Los mismos pedidos con otros datos y el mismo identificador: el que quiere cambiar algo por debajo.
fn torcidos(hoy: &str) -> Vec<Pedido> {
    let leche_a = |precio: i64| datos(Some("7751271021975"), "Leche inventada", precio);
    vec![
        put(
            format!("/v1/productos/{}", id(1)),
            con(leche_a(999), "edicion", 1),
        ),
        put(
            format!("/v1/productos/{}", id(1)),
            con(leche_a(999), "edicion", 2),
        ),
        put(
            ruta_dueno(2),
            json!({
                "datos": con(datos(None, "Sal inventada", 120), "edicion", 1), "costo": 90,
                "costo_visto": { "pagado": 80, "cantidad": 1 },
            }),
        ),
        // Otra imagen con el identificador de la que ya tiene.
        Pedido {
            foto: Some(9),
            ..poniendo_la(1, 2, None)
        },
        put(ruta_llegada(1), llegada(1, 50)),
        put(ruta_llegada(2), llegada(1, 5)),
        put(ruta_compra(1), compra(llegada(1, 5), Some(900), None)),
        put(ruta_correccion(1), correccion(1, 90, 5, Some("conteo"))),
        put(ruta_cliente(1), datos_de_cliente("Otra inventada", None)),
        put(
            ruta_cliente_dueno(1),
            con(datos_de_cliente("Otra corregida", None), "edicion", 2),
        ),
        put(ruta_venta(1), venta(&[otro_monto(100)], yape(), 100)),
        put(ruta_pago(1, 1), datos_de_pago(4_000, "efectivo")),
        put(ruta_anulacion(1), json!({ "hora": reloj() })),
        put(
            ruta_gasto(1),
            json!({ "concepto": "Luz", "monto": 1, "fecha": hoy }),
        ),
    ]
}

/// Repetir todo lo que la bodega hizo, tal cual o con otros datos, hacia adelante y hacia atrás, no
/// cambia ninguna fila ni archivo: ni revive lo quitado, ni vuelve a un precio de antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn repetir_todo_lo_viejo_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
    let dueno = prueba.bodega_al_dia(1).await;
    let hoy = hoy_en_lima(&prueba).await;
    let historia = la_historia(&hoy);
    for pedido in &historia {
        let r = pedido.va(&app, &dueno).await;
        assert!(
            r.estado == 200 || r.estado == 201,
            "{} {}: {} {}",
            pedido.metodo,
            pedido.ruta,
            r.estado,
            r.texto
        );
    }
    prueba.vencer_hace(&bodega_id(1), HORA).await;
    disco.quieto().await;
    let antes = (prueba.sin_sesiones().await, disco.todo());

    let torcidos = torcidos(&hoy);
    let todos = historia
        .iter()
        .chain(&torcidos)
        .chain(historia.iter().rev())
        .chain(torcidos.iter().rev());
    for pedido in todos {
        let r = pedido.va(&app, &dueno).await;
        assert!(
            [200, 403, 404, 409].contains(&r.estado),
            "{} {}: {} {}",
            pedido.metodo,
            pedido.ruta,
            r.estado,
            r.texto
        );
        disco.quieto().await;
        assert_eq!(
            antes,
            (prueba.sin_sesiones().await, disco.todo()),
            "{} {} cambió algo, con {}",
            pedido.metodo,
            pedido.ruta,
            r.estado
        );
    }
}

/// Lo que entró un instante antes de vencer y cuya respuesta se perdió se contesta igual que si siguiera al
/// día: con cada una de las 14 operaciones y con vender. Un 403 haría creer que no entró.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_entro_se_contesta_igual_ya_vencida(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
    let dueno = prueba.bodega_al_dia(1).await;
    let mut distintas = Vec::new();
    for pedido in la_historia(&hoy_en_lima(&prueba).await) {
        pedido.va(&app, &dueno).await;
        prueba.vencer_hace(&bodega_id(1), HORA).await;
        let vencida = pedido.va(&app, &dueno).await;
        prueba.al_dia(&bodega_id(1)).await;
        let al_dia = pedido.va(&app, &dueno).await;
        if vencida.par() != al_dia.par() {
            distintas.push(format!(
                "{} {}: al día {}, vencida {} {}",
                pedido.metodo, pedido.ruta, al_dia.estado, vencida.estado, vencida.texto
            ));
        }
    }
    assert_eq!(distintas, Vec::<String>::new());
}

/// Lo que no mira el plan (registrar, entrar, cambiar el PIN y crearlo con un código) tampoco lo
/// alarga: después de todo eso, la bodega sigue vencida desde el mismo instante.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ninguna_ruta_de_la_cuenta_regala_plazo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    registrar(&app, BODEGA, registro_ca_01()).await.json(201);
    let admin = prueba.con_administrador().await;
    prueba.vencer_hace(BODEGA, 2 * DIA).await;
    let plazo =
        "SELECT concat_ws('|', plan, prueba_hasta, pago_hasta, suscripcion_en, solo_ver_desde)
                   FROM bodegas";
    let antes = prueba.filas(plazo).await;

    // Repetir el registro, con y sin los mismos datos.
    let otra_vez = registrar(&app, BODEGA, registro_ca_01()).await;
    assert!(otra_vez.estado == 200, "{}", otra_vez.texto);
    let otro = registrar(&app, BODEGA, registro("Otra inventada", CELULAR, PIN)).await;
    assert!(otro.estado < 500, "{}", otro.texto);
    let mut token = ingresar(&app, CELULAR, PIN).await.token(201);
    cambiar_pin(&app, &token, PIN, "702945").await;
    let codigo = pedir(
        &app,
        "POST",
        &format!("/v1/panel/bodegas/{BODEGA}/codigos-de-pin"),
        Some(&admin),
        None,
    )
    .await;
    assert!(
        codigo.estado == 200 || codigo.estado == 201,
        "{}",
        codigo.texto
    );
    let codigo = serde_json::from_str::<Value>(&codigo.texto).unwrap()["codigo"]
        .as_str()
        .unwrap()
        .to_owned();
    let nuevo = json!({
        "celular": CELULAR, "codigo": codigo, "nuevo": "813056", "dispositivo": DISPOSITIVO,
    });
    let olvidado = pedir(&app, "POST", "/v1/pin/olvidado", None, Some(nuevo)).await;
    assert!(
        olvidado.estado == 200 || olvidado.estado == 201,
        "{}",
        olvidado.texto
    );
    if let Ok(otro) = serde_json::from_str::<Value>(&olvidado.texto)
        && let Some(otro) = otro["token"].as_str()
    {
        otro.clone_into(&mut token);
    }

    assert_eq!(antes, prueba.filas(plazo).await);
    assert_eq!(listar(&app, &token).await.json(200)["solo_ver"], true);
    let nuevo = guardar(&app, &token, &id(1), leche()).await;
    assert_eq!(nuevo.par(), SOLO_VER);
}

/// La foto que ya se estaba escribiendo cuando se vence: no entra, y el producto sigue con la suya. El
/// archivo que alcanzó a escribirse no lo ve nadie, y al activar lo quita el siguiente «poner».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_foto_a_medio_poner_mientras_vence(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let disco = Disco::nuevo();
    let app = prueba.con_disco(&disco);
    let dueno = prueba.bodega_al_dia(1).await;
    let bodega = bodega_id(1);
    for n in [1, 2] {
        let nuevo = datos(None, "Producto inventado", 300);
        guardar(&app, &dueno, &id(n), nuevo).await.json(201);
    }
    poner_foto(&app, &dueno, 1, 1, None, &jpeg(1))
        .await
        .json(200);
    disco.quieto().await;

    // Cambiar la foto que hay, y poner una donde no había; detenida antes y después de escribir.
    for (n, (producto, antes)) in [(1, Some(1)), (2, None)].into_iter().enumerate() {
        for al_terminar in [false, true] {
            prueba.al_dia(&bodega).await;
            let como_estaba = (prueba.en_uso(&bodega).await, disco.todo());
            let hielo = if al_terminar {
                disco.congela_al_terminar(Paso::Guardar, Vez::La(1))
            } else {
                disco.congela(Paso::Guardar, Vez::La(1))
            };
            let van = disco.van(Paso::Guardar);
            let foto = 10 + 2 * u32::try_from(n).unwrap() + u32::from(al_terminar);
            let pidiendo = poniendo(&app, &dueno, (producto, foto, antes), jpeg(foto));
            disco.llegan(Paso::Guardar, van + 1).await;
            // La base no deja vencerla mientras el pedido tenga su turno: si lo tiene, se vence apenas lo
            // suelte.
            let vence = prueba.vencer_hace(&bodega, 1_000);
            let soltar = async {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                drop(hielo);
            };
            let ((), ()) = tokio::join!(vence, soltar);
            let r = pidiendo.await.unwrap();
            disco.quieto().await;
            assert_eq!(r.par(), SOLO_VER, "producto {producto}, {al_terminar}");
            let (en_uso, fotos) = como_estaba;
            assert_eq!(prueba.en_uso(&bodega).await, en_uso);
            let suyas = |(_, foto): &(_, sqlx::types::Uuid)| en_uso.contains(&foto.to_string());
            for (nombre, imagen) in fotos.iter().filter(|(nombre, _)| suyas(nombre)) {
                assert!(disco.todo().get(nombre) == Some(imagen), "perdió la suya");
            }
            let sobra = ver_foto(&app, &dueno, foto).await;
            assert_eq!(sobra.estado, 404, "se ve una foto que no entró");
        }
    }

    prueba.al_dia(&bodega).await;
    poner_foto(&app, &dueno, 2, 30, None, &jpeg(30))
        .await
        .json(200);
    disco.quieto().await;
    assert_eq!(disco.hay(&bodega), prueba.en_uso(&bodega).await);
}

/// Lo aceptado en el ADR 0016: una app alterada que dice haber vendido antes de vencer vende sin marca,
/// aunque lleve 25 días en «Solo ver»; no se distingue de quien de verdad estuvo días sin señal. Solo le
/// sirve para vender: con ese mismo token no anota nada más, y la que dice la hora de verdad lleva su marca
/// o, pasados los 3 días, no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn mentir_la_hora_solo_sirve_para_vender(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let dueno = prueba.bodega_al_dia(1).await;
    guardar(&app, &dueno, &id(1), con(leche(), "stock", 100))
        .await
        .json(201);
    crear_cliente(&app, &dueno, 1, datos_de_cliente("Clienta inventada", None))
        .await
        .json(201);
    prueba.vencer_hace(&bodega_id(1), 25 * DIA).await;
    let vencio = reloj() - 25 * DIA;

    let fiada = venta(&[linea(1, 2, 450)], fiado(1), 900);
    for v in 1..=10 {
        let mentida = hecha_a_las(fiada.clone(), vencio - HORA);
        vender(&app, &dueno, v, mentida).await.json(201);
        assert_eq!(prueba.marcas_de(v).await.as_deref(), Some(""), "venta {v}");
    }

    // La clienta debe S/ 90.00 y hay ventas que anular: nada de esto falla por otro motivo.
    let hoy = hoy_en_lima(&prueba).await;
    let antes = prueba.sin_sesiones().await;
    let nuevo = datos(None, "Atún inventado", 700);
    let editada = con(leche(), "edicion", 1);
    let otra_clienta = datos_de_cliente("Otra inventada", None);
    for pedido in [
        put(format!("/v1/productos/{}", id(10)), nuevo),
        put(
            format!("/v1/productos/{}", id(1)),
            con(editada, "precio", 500),
        ),
        put(ruta_llegada(1), llegada(1, 5)),
        put(ruta_compra(2), compra(llegada(1, 5), Some(1_000), None)),
        put(ruta_cliente(2), otra_clienta.clone()),
        put(ruta_cliente_dueno(1), con(otra_clienta, "edicion", 1)),
        put(ruta_pago(1, 1), datos_de_pago(500, "efectivo")),
        put(ruta_anulacion(1), json!({ "hora": vencio - HORA })),
        put(
            ruta_gasto(1),
            json!({ "concepto": "Luz", "monto": 100, "fecha": hoy }),
        ),
    ] {
        let r = pedido.va(&app, &dueno).await;
        assert_eq!(r.par(), SOLO_VER, "{}", pedido.ruta);
    }
    assert_eq!(antes, prueba.sin_sesiones().await);

    let de_verdad = hecha_a_las(fiada.clone(), vencio + 2 * DIA);
    vender(&app, &dueno, 11, de_verdad).await.json(201);
    assert_eq!(prueba.marcas_de(11).await.as_deref(), Some("en_solo_ver"));
    let de_hoy = vender(&app, &dueno, 12, hecha_a_las(fiada, reloj())).await;
    assert_eq!(de_hoy.par(), TARDE_EN_SOLO_VER);
}

/// Deshacer un pago mientras llegan a la vez cuatro ventas y todo lo que en «Solo ver» no se anota, por
/// dos servidores: nada da un 5xx, las ventas entran todas y una vez, y lo demás queda o no queda según
/// lo que se contestó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn deshacer_en_medio_no_pierde_ni_repite(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    let fuera = PgPoolOptions::new().connect_lazy_with(conexion);
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let app = &servidores[0];
    let dueno = prueba.bodega_al_dia(1).await;
    let admin = prueba.con_administrador().await;
    let bodega = bodega_id(1);
    let hoy = hoy_en_lima(&prueba).await;
    crear_cliente(app, &dueno, 1, datos_de_cliente("Clienta inventada", None))
        .await
        .json(201);
    vender(
        app,
        &dueno,
        900,
        venta(&[otro_monto(90_000)], fiado(1), 90_000),
    )
    .await
    .json(201);
    prueba.vencer_hace(&bodega, HORA).await;

    let (mut deshecho_antes, mut deshecho_despues) = (0, 0);
    for ronda in 1..=16_u32 {
        activar_un_mes(app, &admin, (1, ronda), "negocio")
            .await
            .json(200);
        let quien = Some(dueno.clone());
        let mut mandados: Vec<Mandado> = (0..4)
            .map(|v| {
                (
                    "PUT",
                    ruta_venta(ronda * 10 + v),
                    quien.clone(),
                    Some(una()),
                )
            })
            .collect();
        let gasto = json!({ "concepto": "Luz", "monto": 100, "fecha": hoy });
        mandados.push(("PUT", ruta_gasto(ronda), quien.clone(), Some(gasto)));
        let pago = Some(datos_de_pago(100, "efectivo"));
        mandados.push(("PUT", ruta_pago(1, ronda), quien.clone(), pago));
        let cliente = Some(datos_de_cliente(&format!("Cliente {ronda}"), None));
        mandados.push(("PUT", ruta_cliente(ronda + 1), quien, cliente));
        let undo = (
            "DELETE",
            ruta_activacion(1, ronda),
            Some(admin.clone()),
            None,
        );
        // Un puesto distinto en la fila cada ronda.
        let lugar = usize::try_from(ronda).unwrap() % (mandados.len() + 1);
        mandados.insert(lugar, undo);
        let (respuestas, _) = cruzar(&prueba, &fuera, &servidores, mandados.clone(), 2).await;

        for ((_, ruta, ..), r) in mandados.iter().zip(&respuestas) {
            if ruta.contains("/ventas/") {
                assert_eq!(r.estado, 201, "ronda {ronda}, {ruta}: {}", r.texto);
            } else if ruta.contains("/activaciones/") {
                assert_eq!(r.estado, 200, "ronda {ronda}: {}", r.texto);
            } else if r.estado == 201 {
                deshecho_despues += 1;
            } else {
                assert_eq!(r.par(), SOLO_VER, "ronda {ronda}, {ruta}");
                deshecho_antes += 1;
            }
        }
        // Lo que contestó es lo que quedó; repetido ya en «Solo ver», 200 si estaba y 403 si no.
        for ((metodo, ruta, token, cuerpo), r) in mandados.iter().zip(&respuestas) {
            if ruta.contains("/activaciones/") {
                continue;
            }
            let otra = pedir(app, metodo, ruta, token.as_deref(), cuerpo.clone()).await;
            let espera = if r.estado == 201 { 200 } else { 403 };
            assert_eq!(otra.estado, espera, "ronda {ronda}, {ruta}: {}", otra.texto);
        }
    }
    assert_eq!(
        prueba
            .filas("SELECT count(*) || '|' || count(DISTINCT id) FROM ventas")
            .await,
        ["65|65"]
    );
    assert_eq!(deshecho_antes + deshecho_despues, 48);
}

/// Lo que un vendedor puede leer no dice nada del plan, vencida o no, y con la suya vencida la otra
/// bodega ni se entera. Pedir el plan de otra bodega por la consulta da el propio.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_vendedor_ni_otra_bodega_se_enteran_del_plan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let dueno = prueba.bodega_al_dia(1).await;
    let dueno_b = prueba.bodega_al_dia(2).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, &aparato(50), 50).await;
    guardar(&app, &dueno, &id(1), leche()).await.json(201);
    crear_cliente(&app, &dueno, 1, datos_de_cliente("Clienta inventada", None))
        .await
        .json(201);
    vender(&app, &dueno, 1, una()).await.json(201);
    prueba.vencer_hace(&bodega_id(1), DIA).await;

    let contrato = contrato();
    let solo_leen: BTreeSet<String> = operaciones(&contrato)
        .into_iter()
        .filter(|(metodo, ruta, _)| metodo.eq_ignore_ascii_case("get") && !ruta.contains("/panel/"))
        .map(|(_, ruta, _)| ruta)
        .collect();
    assert!(solo_leen.len() > 10, "{solo_leen:?}");
    for ruta in &solo_leen {
        let ruta = ruta
            .replace("{cliente_id}", &cliente_id(1))
            .replace("{producto_id}", &id(1))
            .replace("{venta_id}", &venta_id(1))
            .replace("{foto_id}", &foto_id(1))
            .replace("{codigo}", "7751271021975");
        let ruta = format!("{ruta}?bodega_id={}", bodega_id(2));
        for token in [&vendedor, &dueno] {
            let r = pedir(&app, "GET", &ruta, Some(token), None).await;
            assert!(r.estado < 500, "{ruta}: {}", r.texto);
            // Ni la fecha de la otra bodega, que tiene 10 días por delante, ni su nombre de plan.
            if token == &vendedor {
                for palabra in ["ultimo_dia", "vende_hasta", "negocio", "gracia", "quedan"] {
                    assert!(!r.texto.contains(palabra), "{ruta}: {}", r.texto);
                }
            }
        }
    }
    let mio = pedir(
        &app,
        "GET",
        &format!("/v1/dueno/suscripcion?bodega_id={}", bodega_id(2)),
        Some(&dueno),
        None,
    )
    .await;
    assert_eq!(mio.json(200)["estado"], "solo_ver");
    // B, con el token de A cerrado o con el suyo, sigue como siempre.
    assert_eq!(listar(&app, &dueno_b).await.json(200)["solo_ver"], false);
    guardar(&app, &dueno_b, &id(1), leche()).await.json(201);
    prueba.cerrar_token(&dueno, "salida").await;
    let cerrado = pedir(&app, "GET", "/v1/dueno/suscripcion", Some(&dueno), None).await;
    assert_eq!(cerrado.par(), SESION_CERRADA);
}

/// Con el programa de verdad: un 403, un 422, un 429 y «Mi plan» no dejan en los registros el token, el
/// celular, los nombres ni la bodega; y ninguno es un aviso de falla.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn nada_queda_en_los_registros(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let dueno = prueba.bodega_al_dia(1).await;
    prueba
        .cliente(&bodega_id(1), 1, "Clienta Inventada", Some("900000321"))
        .await;
    prueba.vencer_hace(&bodega_id(1), 5 * DIA).await;
    let clave = archivo_de_clave("adversarial-solo-ver", CLAVE);
    let mut programa = Programa::arrancar(
        "adversarial-solo-ver",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave)],
    );
    programa.esperar_que_escuche();
    let va = |metodo: &str, ruta: &str, cuerpo: Option<Value>| {
        programa.pedir(metodo, ruta, Some(&dueno), cuerpo)
    };

    let cliente = datos_de_cliente("Cliente Reservado", Some("900000322"));
    assert_eq!(va("PUT", &ruta_cliente(2), Some(cliente)).par(), SOLO_VER);
    let pago = datos_de_pago(100, "efectivo");
    assert!([403, 409].contains(&va("PUT", &ruta_pago(1, 1), Some(pago)).estado));
    let fiada = venta(&[otro_monto(100)], fiado(1), 100);
    assert_eq!(
        va("PUT", &ruta_venta(1), Some(fiada.clone())).par(),
        TARDE_EN_SOLO_VER
    );
    // Hecha a los 2 días, y con el tope lleno.
    let a_tiempo = hecha_a_las(fiada, reloj() - 3 * DIA);
    va("PUT", &ruta_venta(2), Some(a_tiempo.clone())).json(201);
    prueba
        .sql(&format!(
            "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo,
                                 total, total_declarado, hora_celular, reloj_celular, recibida_en, hora,
                                 marcas, version)
             SELECT bodega_id, gen_random_uuid(), usuario_id, dispositivo, 'yape_plin', 100, 0, 100,
                    100, hora, hora, recibida_en, hora, '{{en_solo_ver}}', version
               FROM ventas, generate_series(1, 2499) WHERE id = '{}';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', 100 FROM ventas
              WHERE medio = 'yape_plin'",
            venta_id(2)
        ))
        .await;
    let llena = va("PUT", &ruta_venta(3), Some(a_tiempo));
    assert_eq!(llena.par(), VENTAS_EN_ESPERA);
    let plan = va("GET", "/v1/dueno/suscripcion", None);
    assert_eq!(plan.json(200)["estado"], "solo_ver");

    let registro = programa.registro();
    for secreto in [
        dueno.as_str(),
        &celular_de(1),
        "900000321",
        "900000322",
        "Clienta",
        "Reservado",
        "Bodega inventada",
        "negocio",
    ] {
        assert!(!registro.contains(secreto), "«{secreto}» en: {registro}");
    }
    assert!(!registro.contains("ERROR"), "{registro}");
}
