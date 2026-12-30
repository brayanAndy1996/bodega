//! Spec 023, CA-8: un pedido que guarda algo y que hace fila mientras le quitan el acceso a quien lo hizo. O
//! entró antes, o es 401 con su motivo y no cambia nada. Cien rondas por cada ruta que escribe, la mitad en cada
//! orden, con el candado de la bodega tomado a propósito: el cruce no depende de la máquina.
//!
//! A María la quita el dueño; al dueño, el administrador, que libera su número. Una ruta nueva que escribe hace
//! fallar [`ca_08_toda_ruta_que_escribe_tiene_su_fila`] hasta que tenga aquí la suya.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};

use axum::Router;
use comun::fotos::{Disco, Paso, Vez, foto_id, jpeg, poniendo, ruta_foto};
use comun::panel::{DEL_PANEL, bodega_id, celular_de, inventada, ruta_bodega};
use comun::pin::{
    CODIGO_DE_PIN_ERRADO, OLVIDADO, OTRO_PIN, PIN_NUEVO, RelojDetenido, con_codigo, fuera,
    tras_un_candado,
};
use comun::vendedores::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const RONDAS: u32 = 100;

/// El producto común, el que tiene foto y el que la recibe.
const LECHE: u32 = 1;
const CON_FOTO: u32 = 2;
const SIN_FOTO: u32 = 3;
const FOTO: u32 = 1;
const FOTO_NUEVA: u32 = 2;
/// La venta que se anula, el fiado de la clienta y lo que ya pagó.
const VENTA: u32 = 1;
const FIADO: u32 = 2;
const CLIENTA: u32 = 1;
const PAGO: u32 = 1;
/// Una venta que el dueño tiene por revisar.
const MARCADA: u32 = 3;
/// El celular del dueño, el de María y otro del dueño.
const DEL_DUENO_SU_APARATO: u32 = 1;
const EL_DE_MARIA: u32 = 2;
const OTRO_DEL_DUENO: u32 = 3;

/// Hacer una imagen tarda más que toda una ronda: las dos se hacen una vez.
static LA_FOTO: LazyLock<Vec<u8>> = LazyLock::new(|| jpeg(FOTO));
static LA_NUEVA: LazyLock<Vec<u8>> = LazyLock::new(|| jpeg(FOTO_NUEVA));

fn gasto_id(n: u32) -> String {
    format!("9a57a000-0000-4000-8000-{n:012}")
}

/// Quién pierde el acceso, y quién se lo quita.
#[derive(Clone, Copy, PartialEq)]
enum Sale {
    /// La quita el dueño.
    Maria,
    /// El administrador libera su número.
    Dueno,
}

/// El celular de María en la bodega de esa ronda: un número entra a una sola.
fn celular_de_maria(n: u32) -> String {
    format!("9001{n:05}")
}

struct Ronda {
    n: u32,
    dueno: String,
    maria: String,
}

/// La bodega de esa ronda, puesta en la base: con todo lo que cada operación necesita para salir bien.
async fn ronda(prueba: &Prueba, disco: &Disco, n: u32) -> Ronda {
    let bodega = bodega_id(n);
    prueba.sembrar(&inventada(n)).await;
    prueba.desde_hace(&bodega, "90 days").await;
    prueba.al_dia(&bodega).await;
    prueba
        .con_vendedor(n, n, ("María", &celular_de_maria(n)))
        .await;
    let abre =
        |celular: String, a: u32| async move { prueba.abierta_en(&celular, a, 10 * n + a).await };
    let dueno = abre(celular_de(n), DEL_DUENO_SU_APARATO).await;
    let maria = abre(celular_de_maria(n), EL_DE_MARIA).await;
    abre(celular_de(n), OTRO_DEL_DUENO).await;
    for (p, codigo, nombre) in [
        (LECHE, "96385074", "Leche"),
        (CON_FOTO, "2413860000017", "Galleta inventada"),
        (SIN_FOTO, "2413860000024", "Fideo inventado"),
    ] {
        prueba
            .producto(&bodega, &id(p), codigo, nombre, "unidad", 450)
            .await;
        prueba
            .mover(&bodega, &id(p), "correccion", "conteo", 24)
            .await;
    }
    prueba
        .foto_puesta(&bodega, &id(CON_FOTO), &foto_id(FOTO))
        .await;
    disco.sembrar(&bodega, &foto_id(FOTO), &LA_FOTO);
    prueba
        .cliente(&bodega, CLIENTA, "Clienta inventada", None)
        .await;
    let hora = reloj() - 60 * MINUTO;
    // Dos fiados: uno se anula y el otro se debe.
    for v in [VENTA, FIADO] {
        prueba.fiado(&bodega, CLIENTA, v, 5_000, hora).await;
    }
    prueba
        .pago(&bodega, CLIENTA, PAGO, (1_000, 0), "efectivo", hora)
        .await;
    prueba
        .sql(&format!(
            "INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id)
             SELECT bodega_id, '{}', 'Luz', 8640, (now() AT TIME ZONE 'America/Lima')::date, id
               FROM usuarios WHERE bodega_id = '{bodega}' AND rol = 'dueno'",
            gasto_id(1)
        ))
        .await;
    Ronda { n, dueno, maria }
}

/// El pedido de esa operación, que en una bodega de [`ronda`] sale bien.
async fn encargo(prueba: &Prueba, app: &Router, ronda: &Ronda, operacion: &str) -> Encargo {
    let put = |ruta: String, cuerpo: Value| Encargo::json("PUT", ruta, cuerpo);
    match operacion {
        "guardar_producto" => put(
            format!("/v1/productos/{}", id(10)),
            datos(None, "Atún inventado", 700),
        ),
        "guardar_producto_dueno" => put(
            ruta_dueno(11),
            json!({ "datos": datos(None, "Sal inventada", 120), "costo": 80 }),
        ),
        "poner_foto" => Encargo {
            metodo: "PUT",
            ruta: ruta_foto(&id(SIN_FOTO), &foto_id(FOTO_NUEVA)),
            cuerpo: Carga::Foto(LA_NUEVA.clone()),
        },
        "quitar_foto" => Encargo::sin_cuerpo("DELETE", ruta_foto(&id(CON_FOTO), &foto_id(FOTO))),
        "recibir_mercaderia" => put(ruta_llegada(1), llegada(LECHE, 5)),
        "recibir_mercaderia_dueno" => put(
            ruta_compra(2),
            compra(llegada(LECHE, 5), Some(1_000), Some("Proveedor inventado")),
        ),
        "corregir_stock" => put(
            ruta_correccion(1),
            correccion(SIN_FOTO, 24, 20, Some("conteo")),
        ),
        "crear_cliente" => put(ruta_cliente(2), datos_de_cliente("Cliente nuevo", None)),
        "corregir_cliente" => put(
            ruta_cliente_dueno(CLIENTA),
            con(datos_de_cliente("Clienta corregida", None), "edicion", 1),
        ),
        "registrar_pago" => put(ruta_pago(CLIENTA, 2), datos_de_pago(500, "efectivo")),
        "anular_pago" => put(ruta_anular_pago(PAGO), json!({})),
        "anular_venta" => put(ruta_anulacion(VENTA), json!({ "hora": reloj() })),
        "anotar_gasto" => {
            let hoy = "SELECT (now() AT TIME ZONE 'America/Lima')::date::text";
            let hoy = prueba.filas(hoy).await.remove(0);
            put(
                format!("/v1/dueno/gastos/{}", gasto_id(2)),
                json!({ "concepto": "Agua", "monto": 2_000, "fecha": hoy }),
            )
        }
        "quitar_gasto" => put(
            format!("/v1/dueno/gastos/{}/anulacion", gasto_id(1)),
            json!({}),
        ),
        "revisar_ventas_marcadas" => {
            // Una con otro precio: el dueño la tiene por revisar.
            let rara = venta(&[linea(LECHE, 1, 400)], yape(), 400);
            vender(app, &ronda.maria, MARCADA, rara).await.json(201);
            let marcadas = ver_marcadas(app, &ronda.dueno, None).await.json(200);
            put(
                "/v1/dueno/ventas-marcadas/revision".to_owned(),
                json!({ "hasta": marcadas["hasta"] }),
            )
        }
        "cerrar_celular" => {
            let otro = format!(
                "SELECT id::text FROM sesiones WHERE bodega_id = '{}' AND dispositivo = '{}'",
                bodega_id(ronda.n),
                aparato(OTRO_DEL_DUENO)
            );
            let otro = prueba.filas(&otro).await.remove(0);
            Encargo::sin_cuerpo("DELETE", ruta_celular(&otro))
        }
        "cambiar_pin" => put(
            "/v1/pin".to_owned(),
            json!({ "actual": PIN, "nuevo": PIN_NUEVO }),
        ),
        "agregar_vendedor" => put(
            ruta_vendedor(5_000),
            datos_de_vendedor("Rosa", &format!("9002{:05}", ronda.n), PIN),
        ),
        "dar_codigo_a_vendedor" => {
            Encargo::json("POST", ruta_codigo_de(ronda.n), json!({ "pin": PIN }))
        }
        "quitar_vendedor" => Encargo::sin_cuerpo("DELETE", ruta_vendedor(ronda.n)),
        "completar_compra" | "anular_compra" => {
            // La que anotó María, sin lo pagado.
            recibir(app, &ronda.maria, 7, llegada(LECHE, 10))
                .await
                .json(201);
            let compra = format!("/v1/dueno/compras/{}", llegada_id(7));
            if operacion == "completar_compra" {
                put(format!("{compra}/pagado"), json!({ "pagado": 4_200 }))
            } else {
                put(format!("{compra}/anulacion"), json!({}))
            }
        }
        otra => panic!("{otra}: di aquí un pedido que salga bien"),
    }
}

/// Todo lo guardado de la bodega `n`, menos lo que cambia al quitarle el acceso a alguien: si está activa, sus
/// sesiones, su código y lo que se anota de eso. Una tabla nueva entra sola. Va en una sola consulta: se mira
/// muchas veces.
async fn lo_guardado(prueba: &Prueba, n: u32) -> Vec<String> {
    let tablas = prueba
        .filas(
            "SELECT c.table_name::text
               FROM information_schema.columns c JOIN information_schema.tables t
                    USING (table_schema, table_name)
              WHERE c.table_schema = 'public' AND c.column_name = 'bodega_id'
                AND t.table_type = 'BASE TABLE'
                AND c.table_name NOT IN ('usuarios', 'sesiones', 'codigos_de_pin', 'bitacora',
                                         'bitacora_admin')
              ORDER BY 1",
        )
        .await;
    let bodega = bodega_id(n);
    let mut partes: Vec<String> = tablas
        .iter()
        .map(|t| format!("SELECT '{t} ' || t::text FROM {t} t WHERE bodega_id = '{bodega}'"))
        .collect();
    partes.push(format!(
        "SELECT 'bodegas ' || b::text FROM bodegas b WHERE id = '{bodega}'"
    ));
    partes.push(format!(
        "SELECT concat_ws('|', 'usuarios', id, celular, rol, pin_hash, nombre) FROM usuarios
          WHERE bodega_id = '{bodega}'"
    ));
    partes.push(format!(
        "SELECT concat_ws('|', 'bitacora', accion, usuario_id, objeto, antes, despues) FROM bitacora
          WHERE bodega_id = '{bodega}'"
    ));
    let consulta = format!(
        "SELECT * FROM ({}) t ORDER BY 1",
        partes.join(" UNION ALL ")
    );
    prueba.filas(&consulta).await
}

/// Cien rondas de `operacion` contra quitarle el acceso a quien la pide.
async fn cien_rondas(prueba: &Prueba, operacion: &str, sale: Sale) {
    let disco = Disco::nuevo();
    let servidores = [prueba.con_disco(&disco), prueba.con_disco(&disco)];
    let candados = fuera(prueba).await;
    let admin = prueba.con_administrador().await;
    for n in 1..=RONDAS {
        let quitan_antes = n % 2 == 0;
        // Liberar tiene un tope al día por administrador.
        prueba.olvidar_intentos().await;
        let ronda = ronda(prueba, &disco, n).await;
        let guarda = encargo(prueba, &servidores[0], &ronda, operacion).await;
        let (token, quita, mensaje, fila) = match sale {
            Sale::Maria => (
                &ronda.maria,
                (
                    Some(ronda.dueno.clone()),
                    Encargo::sin_cuerpo("DELETE", ruta_vendedor(n)),
                ),
                RETIRADO,
                "bitacora|vendedor_quitado|",
            ),
            Sale::Dueno => (
                &ronda.dueno,
                (
                    Some(admin.clone()),
                    Encargo::sin_cuerpo("PUT", format!("{}/liberacion", ruta_bodega(n))),
                ),
                CERRADA_POR_NUMERO_LIBERADO,
                // Eso se anota aparte, donde escribe el administrador.
                "ninguna",
            ),
        };
        let sin_lo_de_quitar = async || {
            let mut filas = lo_guardado(prueba, n).await;
            filas.retain(|f| !f.starts_with(fila));
            filas
        };
        let antes = sin_lo_de_quitar().await;
        let pide = (servidores[0].clone(), Some(token.clone()), guarda.clone());
        let quita = (servidores[1].clone(), quita.0, quita.1);
        let en_orden = if quitan_antes {
            [quita, pide]
        } else {
            [pide, quita]
        };
        let (mut respuestas, cruzados) = uno_tras_otro(prueba, &candados, &[n], en_orden).await;
        if quitan_antes {
            respuestas.reverse();
        }
        let [guardado, quitado] = respuestas;
        let caso = format!("{operacion}, ronda {n}, quitan antes: {quitan_antes}");
        assert!(cruzados, "{caso}: no se cruzaron");
        assert_eq!(quitado.estado, 200, "{caso}: {}", quitado.texto);
        let cambio = sin_lo_de_quitar().await != antes;
        // Poner una foto toma el candado dos veces: puede llegar a la primera y perder en la segunda.
        let pudo_perder = quitan_antes || operacion == "poner_foto";
        if pudo_perder && guardado.estado == 401 {
            assert_eq!(guardado.par(), mensaje, "{caso}");
            assert!(!cambio, "{caso}: dijo 401 y guardó algo");
        } else {
            assert!(!quitan_antes, "{caso}: guardó, y dio {}", guardado.texto);
            let bien = matches!(guardado.estado, 200 | 201 | 204);
            assert!(bien, "{caso}: {} {}", guardado.estado, guardado.texto);
            assert!(cambio, "{caso}: dijo que sí y no guardó nada");
        }
        // Y ya no puede nada, ni quedó algo abierto suyo.
        assert_eq!(listar(&servidores[0], token).await.par(), mensaje, "{caso}");
        let abiertas = format!(
            "SELECT count(*)::text FROM sesiones s JOIN usuarios u
                 ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
              WHERE s.bodega_id = '{}' AND s.cerrada_en IS NULL AND NOT u.activo",
            bodega_id(n)
        );
        assert_eq!(prueba.filas(&abiertas).await, ["0"], "{caso}");
    }
}

macro_rules! por_cada_operacion {
    ($lista:ident, $sale:expr, [$($prueba:ident => $operacion:literal),+ $(,)?]) => {
        const $lista: &[&str] = &[$($operacion),+];
        $(
            #[sqlx::test(migrator = "datos::MIGRADOR")]
            async fn $prueba(_: PgPoolOptions, conexion: PgConnectOptions) {
                let prueba = Prueba::nueva(conexion);
                cien_rondas(&prueba, $operacion, $sale).await;
            }
        )+
    };
}

por_cada_operacion!(QUITANDO, Sale::Maria, [
    ca_08_quitar_y_guardar_producto => "guardar_producto",
    ca_08_quitar_y_poner_foto => "poner_foto",
    ca_08_quitar_y_quitar_foto => "quitar_foto",
    ca_08_quitar_y_recibir_mercaderia => "recibir_mercaderia",
    ca_08_quitar_y_corregir_stock => "corregir_stock",
    ca_08_quitar_y_crear_cliente => "crear_cliente",
    ca_08_quitar_y_registrar_pago => "registrar_pago",
    ca_08_quitar_y_anular_venta => "anular_venta",
    ca_08_quitar_y_cambiar_pin => "cambiar_pin",
]);

// `cerrar_celular` y `cambiar_pin` pasan hoy: ya miraban la sesión con el candado, desde la 013 y la 003.
por_cada_operacion!(LIBERANDO, Sale::Dueno, [
    ca_08_liberar_y_guardar_producto => "guardar_producto",
    ca_08_liberar_y_guardar_producto_dueno => "guardar_producto_dueno",
    ca_08_liberar_y_poner_foto => "poner_foto",
    ca_08_liberar_y_quitar_foto => "quitar_foto",
    ca_08_liberar_y_recibir_mercaderia => "recibir_mercaderia",
    ca_08_liberar_y_recibir_mercaderia_dueno => "recibir_mercaderia_dueno",
    ca_08_liberar_y_corregir_stock => "corregir_stock",
    ca_08_liberar_y_crear_cliente => "crear_cliente",
    ca_08_liberar_y_corregir_cliente => "corregir_cliente",
    ca_08_liberar_y_registrar_pago => "registrar_pago",
    ca_08_liberar_y_anular_pago => "anular_pago",
    ca_08_liberar_y_anular_venta => "anular_venta",
    ca_08_liberar_y_anotar_gasto => "anotar_gasto",
    ca_08_liberar_y_quitar_gasto => "quitar_gasto",
    ca_08_liberar_y_revisar_ventas_marcadas => "revisar_ventas_marcadas",
    ca_08_liberar_y_cerrar_celular => "cerrar_celular",
    ca_08_liberar_y_cambiar_pin => "cambiar_pin",
    ca_08_liberar_y_agregar_vendedor => "agregar_vendedor",
    ca_08_liberar_y_dar_codigo_a_vendedor => "dar_codigo_a_vendedor",
    ca_08_liberar_y_quitar_vendedor => "quitar_vendedor",
    // Hasta B2c. Lo demás de compras es de T4c.
    ca_08_liberar_y_completar_compra => "completar_compra",
    ca_08_liberar_y_anular_compra => "anular_compra",
]);

/// Lo que escribe y no está en las listas de arriba, con su razón.
const APARTE: [&str; 6] = [
    // Una venta que ya ocurrió entra igual: `ca_08_vender_no_lo_mira`.
    "vender",
    // Cada una con su prueba, aquí abajo.
    "ingresar",
    "crear_pin_con_codigo",
    "salir",
    // Crea otra bodega: no hay acceso que perder.
    "registrar_bodega",
    // No guarda nada.
    "crear_etiquetas",
];

/// Pasa hoy, y tiene que seguir pasando: es la que obliga a que una ruta nueva que escribe tenga sus rondas.
#[test]
fn ca_08_toda_ruta_que_escribe_tiene_su_fila() {
    let contrato = contrato();
    let que = |aparte: bool, solo_de_todos: bool| -> BTreeSet<&str> {
        operaciones(&contrato)
            .into_iter()
            .filter(|(metodo, ruta, _)| {
                metodo != "GET"
                    && !ruta.starts_with(DEL_PANEL)
                    && !(solo_de_todos && ruta.starts_with(DEL_DUENO))
            })
            .map(|(_, _, operacion)| operacion["operationId"].as_str().unwrap())
            .filter(|operacion| APARTE.contains(operacion) == aparte)
            .collect()
    };
    let hay = |lista: &[&'static str]| lista.iter().copied().collect::<BTreeSet<_>>();
    assert_eq!(que(false, true), hay(QUITANDO), "contra quitar");
    assert_eq!(que(false, false), hay(LIBERANDO), "contra liberar");
    assert_eq!(que(true, true), hay(&APARTE), "aparte");
}

// --- Lo que va aparte ---

/// Un servidor de cada lado, con lo que hace falta para cruzarlos.
async fn dos_servidores(prueba: &Prueba) -> (Arc<Disco>, [Router; 2], PgPool) {
    let disco = Disco::nuevo();
    let servidores = [prueba.con_disco(&disco), prueba.con_disco(&disco)];
    (disco, servidores, fuera(prueba).await)
}

/// Vender no mira si la persona sigue: lo que ya hacía fila entra una vez y a nombre de María, llegue antes o
/// después de que la quiten; y repetirlo da 200.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_vender_no_lo_mira(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (disco, servidores, candados) = dos_servidores(&prueba).await;
    for n in 1..=RONDAS {
        let ronda = ronda(&prueba, &disco, n).await;
        let una = venta(&[linea(LECHE, 1, 450)], yape(), 450);
        let vende = (
            servidores[0].clone(),
            Some(ronda.maria.clone()),
            Encargo::json("PUT", ruta_venta(10), una.clone()),
        );
        let quita = (
            servidores[1].clone(),
            Some(ronda.dueno.clone()),
            Encargo::sin_cuerpo("DELETE", ruta_vendedor(n)),
        );
        let quitan_antes = n % 2 == 0;
        let en_orden = if quitan_antes {
            [quita, vende]
        } else {
            [vende, quita]
        };
        let (mut respuestas, cruzados) = uno_tras_otro(&prueba, &candados, &[n], en_orden).await;
        if quitan_antes {
            respuestas.reverse();
        }
        let [vendida, quitada] = respuestas;
        assert!(cruzados, "ronda {n}");
        quitada.json(200);
        assert_eq!(vendida.json(201)["total"], 450, "ronda {n}");
        let repetida = vender(&servidores[0], &ronda.maria, 10, una).await;
        entregada(&repetida, 200, 10, 450);
        let quedo = format!(
            "SELECT u.celular || '|' || p.stock FROM ventas v
               JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
               JOIN productos p ON p.bodega_id = v.bodega_id AND p.id = '{}'
              WHERE v.bodega_id = '{}' AND v.id = '{}'",
            id(LECHE),
            bodega_id(n),
            venta_id(10)
        );
        let esperado = format!("{}|23", celular_de_maria(n));
        assert_eq!(prueba.filas(&quedo).await, [esperado], "ronda {n}");
    }
}

/// Lo que abre una sesión, contra perder el acceso: entre como entre, no queda nadie adentro.
async fn nadie_queda_adentro(
    prueba: &Prueba,
    pide: impl Fn(u32) -> Encargo,
    rechazo: comun::Fallo,
    con_su_codigo: bool,
) {
    let (disco, servidores, candados) = dos_servidores(prueba).await;
    for n in 1..=RONDAS {
        prueba.olvidar_intentos().await;
        let ronda = ronda(prueba, &disco, n).await;
        if con_su_codigo {
            prueba
                .codigo_puesto(&celular_de_maria(n), comun::pin::CODIGO)
                .await;
        }
        let quitan_antes = n % 2 == 0;
        let entra = (servidores[0].clone(), None, pide(n));
        let quita = (
            servidores[1].clone(),
            Some(ronda.dueno.clone()),
            Encargo::sin_cuerpo("DELETE", ruta_vendedor(n)),
        );
        let en_orden = if quitan_antes {
            [quita, entra]
        } else {
            [entra, quita]
        };
        let (mut respuestas, cruzados) = uno_tras_otro(prueba, &candados, &[n], en_orden).await;
        if quitan_antes {
            respuestas.reverse();
        }
        let [entro, quitada] = respuestas;
        assert!(cruzados, "ronda {n}");
        assert_eq!(quitada.json(200)["estado"], "sin_acceso", "ronda {n}");
        if quitan_antes {
            assert_eq!(entro.par(), rechazo, "ronda {n}");
        } else {
            let r = listar(&servidores[0], &entro.token(201)).await;
            assert_eq!(r.par(), RETIRADO, "ronda {n}");
        }
        let suyas = prueba.sesiones_de(&celular_de_maria(n)).await;
        assert!(suyas.iter().all(|s| s.ends_with("|t")), "{n}: {suyas:?}");
        assert!(!suyas.iter().any(|s| s.contains("|-|")), "{n}: {suyas:?}");
        let quedo = prueba.acceso_de(n).await;
        assert_eq!(quedo, "f|f|t|f", "ronda {n}: ni acceso ni código");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_ingresar_mientras_la_quitan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let pide = |n| {
        let cuerpo = json!({
            "celular": celular_de_maria(n), "pin": PIN, "dispositivo": aparato(4),
        });
        Encargo::json("POST", "/v1/sesiones".to_owned(), cuerpo)
    };
    let prueba = Prueba::nueva(conexion);
    nadie_queda_adentro(&prueba, pide, CREDENCIALES_INVALIDAS, false).await;
}

/// Así se detenía a veces, con la máquina cargada: la limpieza automática de PostgreSQL tenía tomada la tabla de los
/// intentos, y el ingreso esperaba ahí, no en el candado de la bodega. Eso no cuenta como haber llegado: si contara,
/// «quitar» se le adelantaría, y el 401 parecería un error del servidor.
///
/// Prueba el montaje, no al servidor. Aquí la tabla la toma otra conexión, con otro rol que el de la prueba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_esperar_otra_cosa_no_es_haber_llegado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (disco, [app, _], candados) = dos_servidores(&prueba).await;
    ronda(&prueba, &disco, 1).await;
    let limpieza = PgPool::connect(&prueba.url("mb_plataforma")).await.unwrap();
    let mut tabla = limpieza.begin().await.unwrap();
    sqlx::raw_sql("LOCK TABLE intentos_ingreso IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *tabla)
        .await
        .unwrap();
    let mut candado = candados.begin().await.unwrap();
    sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let mut reloj = RelojDetenido::nuevo();
    let ingreso = json!({
        "celular": celular_de_maria(1), "pin": PIN, "dispositivo": aparato(4),
    });
    let entra = [tokio::spawn(async move {
        pedir(&app, "POST", "/v1/sesiones", None, Some(ingreso)).await
    })];
    let en_la_tabla = "SELECT count(*)::text FROM pg_stat_activity
                        WHERE datname = current_database() AND wait_event = 'relation'";
    while prueba.filas(en_la_tabla).await != ["1"] {
        reloj.vuelta(&prueba).await;
    }
    assert_eq!(
        tras_un_candado(&prueba, "mb_%").await,
        0,
        "sigue en la tabla"
    );
    tabla.rollback().await.unwrap();
    assert!(reloj.se_detienen_de("mb_%", &prueba, 1, &entra).await);
    assert_eq!(tras_un_candado(&prueba, "mb_%").await, 1);
    candado.rollback().await.unwrap();
    let [r] = reloj
        .hasta_el_ultimo(&prueba, entra.into())
        .await
        .try_into()
        .ok()
        .unwrap();
    r.token(201);
}

/// «Usar un código mientras lo quitan», de los ataques de la spec.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_usar_su_codigo_mientras_la_quitan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let pide = |n| {
        let cuerpo = con_codigo(&celular_de_maria(n), comun::pin::CODIGO, OTRO_PIN, 4);
        Encargo::json("POST", OLVIDADO.to_owned(), cuerpo)
    };
    let prueba = Prueba::nueva(conexion);
    nadie_queda_adentro(&prueba, pide, CODIGO_DE_PIN_ERRADO, true).await;
}

/// «Salir» toca varias filas de `sesiones`, y quitar también: ninguno se traba, y quede como quede, no queda
/// nada abierto en ese celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_salir_mientras_la_quitan(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (disco, servidores, candados) = dos_servidores(&prueba).await;
    for n in 1..=RONDAS {
        let ronda = ronda(&prueba, &disco, n).await;
        // Otra suya en ese celular y una del dueño: «Salir» las cierra todas.
        prueba
            .abierta_en(&celular_de_maria(n), EL_DE_MARIA, 10 * n + 4)
            .await;
        prueba
            .abierta_en(&celular_de(n), EL_DE_MARIA, 10 * n + 5)
            .await;
        let quitan_antes = n % 2 == 0;
        let sale = (
            servidores[0].clone(),
            Some(ronda.maria.clone()),
            Encargo::sin_cuerpo("DELETE", "/v1/sesiones/actual?todas=si".to_owned()),
        );
        let quita = (
            servidores[1].clone(),
            Some(ronda.dueno.clone()),
            Encargo::sin_cuerpo("DELETE", ruta_vendedor(n)),
        );
        let en_orden = if quitan_antes {
            [quita, sale]
        } else {
            [sale, quita]
        };
        let (mut respuestas, cruzados) = uno_tras_otro(&prueba, &candados, &[n], en_orden).await;
        if quitan_antes {
            respuestas.reverse();
        }
        let [salio, quitada] = respuestas;
        assert!(cruzados, "ronda {n}");
        quitada.json(200);
        // Quien salió ya no quería nada de ahí: que la hayan quitado antes no es un error suyo.
        let bien = salio.par() == (204, "") || (quitan_antes && salio.par() == RETIRADO);
        assert!(bien, "ronda {n}: {} {}", salio.estado, salio.texto);
        let abiertas = format!(
            "SELECT count(*)::text FROM sesiones s JOIN usuarios u
                 ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
              WHERE s.bodega_id = '{}' AND s.cerrada_en IS NULL AND u.rol = 'vendedor'",
            bodega_id(n)
        );
        assert_eq!(prueba.filas(&abiertas).await, ["0"], "ronda {n}");
    }
}

/// Una foto mira a la persona al tomar su turno y otra vez con el candado, las dos veces: si la quitan mientras
/// se escribe el archivo, el producto se queda como estaba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_una_foto_a_medio_poner_mientras_la_quitan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (disco, [app, otra], _) = dos_servidores(&prueba).await;
    for (n, (producto, antes)) in (1..).zip([
        (SIN_FOTO, None),
        (SIN_FOTO, None),
        (CON_FOTO, Some(FOTO)),
        (CON_FOTO, Some(FOTO)),
    ]) {
        let ronda = ronda(&prueba, &disco, n).await;
        let hielo = if n % 2 == 0 {
            disco.congela_al_terminar(Paso::Guardar, Vez::La(1))
        } else {
            disco.congela(Paso::Guardar, Vez::La(1))
        };
        let van = disco.van(Paso::Guardar);
        let como_estaba = lo_guardado(&prueba, n).await;
        let pidiendo = poniendo(
            &app,
            &ronda.maria,
            (producto, FOTO_NUEVA, antes),
            LA_NUEVA.clone(),
        );
        disco.llegan(Paso::Guardar, van + 1).await;
        // El archivo se escribe sin el candado: quitarla no espera al disco.
        let quitada = quitar(&otra, &ronda.dueno, n).await;
        drop(hielo);
        let r = pidiendo.await.unwrap();
        disco.quieto().await;
        assert_eq!(quitada.json(200)["estado"], "sin_acceso", "{n}");
        assert_eq!(r.par(), RETIRADO, "{n}");
        let mut quedo = lo_guardado(&prueba, n).await;
        quedo.retain(|f| !f.starts_with("bitacora|vendedor_quitado|"));
        assert_eq!(quedo, como_estaba, "{n}");
        // La que ya había sigue en su sitio.
        assert!(disco.hay(&bodega_id(n)).contains(&foto_id(FOTO)), "{n}");
    }
}

/// Un servidor con una sola conexión de cada rol. Buscar por qué ya no puede, u otra cosa, con una transacción
/// abierta, pediría otra que no hay, y muchos a la vez agotarían las de verdad: todo tiene que salir igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_alcanza_con_una_conexion_de_cada_rol(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    let (disco, [app, _], candados) = dos_servidores(&prueba).await;
    let admin = prueba.con_administrador().await;
    let grupo = |rol| {
        PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.clone().username(rol))
    };
    let base = datos::Base::desde_grupos(grupo("mb_tienda"), grupo("mb_plataforma"));
    let justo = servidor::rutas(base, ajustes(CLAVE)).unwrap();
    for (n, sale) in [(1, Sale::Maria), (2, Sale::Dueno)] {
        let ronda = ronda(&prueba, &disco, n).await;
        // Todo lo de vendedores, de corrido.
        dar_codigo(&justo, &ronda.dueno, n).await.json(201);
        ver_vendedores(&justo, &ronda.dueno).await.json(200);
        let nadie = quitar(&justo, &ronda.dueno, 9_999).await;
        assert_eq!(nadie.par(), VENDEDOR_NO_EXISTE);
        // Y quien pierde el acceso mientras hace fila, en una ruta de la tienda y en una de la cuenta.
        let (token, mensaje, quita) = match sale {
            Sale::Maria => (
                &ronda.maria,
                RETIRADO,
                (
                    Some(ronda.dueno.clone()),
                    Encargo::sin_cuerpo("DELETE", ruta_vendedor(n)),
                ),
            ),
            Sale::Dueno => (
                &ronda.dueno,
                CERRADA_POR_NUMERO_LIBERADO,
                (
                    Some(admin.clone()),
                    Encargo::sin_cuerpo("PUT", format!("{}/liberacion", ruta_bodega(n))),
                ),
            ),
        };
        let guarda = if sale == Sale::Maria {
            encargo(&prueba, &app, &ronda, "crear_cliente").await
        } else {
            encargo(&prueba, &app, &ronda, "quitar_vendedor").await
        };
        let pedidos = [
            (app.clone(), quita.0, quita.1),
            (justo.clone(), Some(token.clone()), guarda),
        ];
        let ([quitado, guardado], cruzados) =
            uno_tras_otro(&prueba, &candados, &[n], pedidos).await;
        assert!(cruzados, "{n}");
        quitado.json(200);
        assert_eq!(guardado.par(), mensaje, "{n}");
    }
}
