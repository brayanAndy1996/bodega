//! Spec 021: liberar el número de una bodega que nunca pagó (`contrato/valores.md`, «Liberar» y «Qué pasa con
//! cada cosa»; CA-10, CA-11 y lo suyo de CA-12). Rosa reclama su número: quien lo usaba queda afuera, ella
//! empieza vacía, y nunca se libera una pagada.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const DUENO: &str = "900000001";
const VENDEDOR: &str = "900000005";
const LIBERADO: &str = "ejemplo|numero_liberado|0001|-|-|-";

/// La bodega 1, con su dueño, y el administrador adentro. Da el servidor y el token del panel.
async fn montar(prueba: &Prueba) -> (Router, String) {
    prueba.con_dueno(1).await;
    (prueba.servidor(CLAVE), prueba.con_administrador().await)
}

/// La foto sin cuándo se usó la sesión del panel.
async fn foto(prueba: &Prueba) -> Vec<String> {
    let mut foto = prueba.foto(None).await;
    foto.retain(|fila| !fila.starts_with("sesiones_admin "));
    foto
}

/// Una vista de la bodega, sin celular.
fn sin_celular(vista: &Value) -> Value {
    let mut vista = vista.clone();
    vista["bodega"]["celular"] = Value::Null;
    vista
}

// --- CA-10 ---

/// Las sesiones de todos dan 401 con su mensaje, aunque ya no estén activos; las que ya estaban cerradas, el
/// de siempre. Ninguno vuelve a entrar ni usa su código, y otra bodega ni se entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_quien_estaba_queda_afuera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    prueba.con_dueno(2).await;
    prueba.codigo_puesto(&celular_de(2), CODIGO).await;
    let de_la_vecina = prueba.abierta(&celular_de(2), 9).await;
    let abiertas = [
        prueba.abierta(DUENO, 1).await,
        prueba.abierta(DUENO, 2).await,
        prueba.abierta(VENDEDOR, 3).await,
    ];
    let mut cerradas = Vec::new();
    for (n, motivo) in [
        (4, "otro_celular"),
        (5, "cerrado_por_el_dueno"),
        (6, "salir"),
    ] {
        let token = prueba.abierta(DUENO, n).await;
        prueba.cerrar_token(&token, motivo).await;
        cerradas.push(token);
    }
    let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
    let antes = ver_bodega(&app, &admin, 1).await.json(200);
    let vecina = prueba.foto(Some(&bodega_id(2))).await;

    let r = liberar(&app, &admin, 1).await;
    assert_eq!(r.json(200), sin_celular(&antes));
    assert_eq!(ver_bodega(&app, &admin, 1).await.json(200), r.json(200));

    for token in &abiertas {
        for r in [listar(&app, token).await, salir(&app, token).await] {
            assert_eq!(r.par(), CERRADA_POR_NUMERO_LIBERADO);
        }
        let r = cambiar_pin(&app, token, PIN, PIN_NUEVO).await;
        assert_eq!(r.par(), CERRADA_POR_NUMERO_LIBERADO);
    }
    for token in &cerradas {
        assert_eq!(listar(&app, token).await.par(), SESION_CERRADA);
    }
    assert_eq!(
        prueba.motivos().await,
        [
            "1|numero_liberado",
            "2|numero_liberado",
            "3|numero_liberado",
            "4|otro_celular",
            "5|cerrado_por_el_dueno",
            "6|salir",
            "9|-",
        ]
    );
    for (celular, pase) in [(DUENO, &abiertas[0]), (VENDEDOR, &abiertas[2])] {
        let r = ingresar(&app, celular, PIN).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{celular}");
        let r = ingresar_con_pase(&app, celular, PIN, pase).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{celular}, con pase");
    }
    let r = usar(&app, del_dueno(1, &codigo, 1)).await;
    assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO);
    assert_eq!(
        prueba.personas(1).await,
        ["900000001|dueno|f", "900000005|vendedor|f"]
    );
    // En el panel sigue, sin celular.
    let lista = buscar(&app, &admin, json!({ "filtro": "todas" })).await;
    assert_eq!(cuales_bodegas(&lista).len(), 2);
    let lista = lista.json(200);
    let suyas = lista["bodegas"].as_array().unwrap();
    let suya = suyas.iter().find(|b| b["id"] == bodega_id(1)).unwrap();
    assert_eq!(suya["celular"], Value::Null);

    assert_eq!(prueba.foto(Some(&bodega_id(2))).await, vecina);
    assert_eq!(listar(&app, &de_la_vecina).await.estado, 200);
}

/// La dueña del número se registra y empieza vacía. Lo que él tenía por enviar entra después en la bodega de
/// antes, marcado, y ella no lo ve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_la_duena_empieza_vacia(_: PgPoolOptions, conexion: PgConnectOptions) {
    const LECHE: u32 = 1;
    const DE_ROSA: u32 = 50;
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let vieja = bodega_id(1);
    prueba
        .producto(&vieja, &id(LECHE), "96385074", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(&vieja, &id(LECHE), "correccion", "conteo", 24)
        .await;
    prueba.anotado_a_las(reloj() - 2 * DIA).await;
    prueba.cliente(&vieja, 1, "Cliente inventado", None).await;
    let intruso = prueba.abierta(DUENO, 1).await;
    let hora = reloj() - 60 * MINUTO;
    let una = || hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 450), hora);
    vender(&app, &intruso, 1, una()).await.json(201);

    let de_rosa = registro("Bodega de Rosa", DUENO, PIN_NUEVO);
    let de_rosa = con(de_rosa, "dispositivo", aparato(2));
    let r = registrar(&app, &bodega_id(DE_ROSA), de_rosa.clone()).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO);
    liberar(&app, &admin, 1).await.json(200);
    let rosa = registrar(&app, &bodega_id(DE_ROSA), de_rosa)
        .await
        .token(201);

    assert_eq!(listar(&app, &rosa).await.par(), SIN_PRODUCTOS);
    let vacia = async || {
        let dia = ventas_del_dia(&app, &rosa, "").await.json(200);
        assert_eq!(dia["ventas"], json!([]));
        let clientes = listar_clientes(&app, &rosa, 0).await.json(200);
        assert_eq!(clientes["clientes"], json!([]));
        let celulares = ver_celulares(&app, &rosa).await.json(200);
        assert_eq!(celulares["celulares"].as_array().unwrap().len(), 1);
    };
    vacia().await;
    let suyo = prueba.foto(Some(&bodega_id(DE_ROSA))).await;

    // Las que faltaban salen solas con el token de antes, una vez cada una.
    for estado in [201, 200] {
        for v in 2..=3 {
            let cuerpo = con(una(), "reloj", reloj());
            entregada(&vender(&app, &intruso, v, cuerpo).await, estado, v, 450);
        }
    }
    for v in 2..=3 {
        let quedo = prueba.quedo(v).await.unwrap();
        assert_eq!((quedo.hora, &*quedo.persona), (hora, DUENO), "{v}");
        assert_eq!(quedo.marcas, ["tras_un_cierre"], "{v}");
    }
    let de_quien =
        "SELECT right(bodega_id::text, 4) || '|' || count(*) FROM ventas GROUP BY bodega_id";
    assert_eq!(prueba.filas(de_quien).await, ["0001|3"]);
    let stock = "SELECT stock::text FROM productos";
    assert_eq!(prueba.filas(stock).await, ["21"]);
    // Y no recibe nada más: sigue afuera.
    assert_eq!(
        listar(&app, &intruso).await.par(),
        CERRADA_POR_NUMERO_LIBERADO
    );
    assert_eq!(prueba.foto(Some(&bodega_id(DE_ROSA))).await, suyo);
    vacia().await;

    // El PIN del número es el de ella, y su bodega tiene su propio código; la de antes, ninguno.
    let r = entrar_con(&app, (DUENO, PIN), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let codigo = las_cifras(&crear_codigo(&app, &admin, DE_ROSA).await);
    assert_eq!(crear_codigo(&app, &admin, 1).await.par(), BODEGA_SIN_DUENO);
    // Liberar otra vez la de antes no la toca.
    liberar(&app, &admin, 1).await.json(200);
    assert_eq!(listar(&app, &rosa).await.estado, 200);
    let cuerpo = con_codigo(DUENO, &codigo, OTRO_PIN, 2);
    let r = usar(&app, cuerpo).await.json(201);
    assert_eq!(
        r["bodega"],
        json!({ "id": bodega_id(DE_ROSA), "nombre": "Bodega de Rosa" })
    );
}

/// Repetirlo, seguido o cuatro veces a la vez, da 200 y no cambia ni anota nada más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_repetirlo_no_deja_otra_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    prueba.abierta(DUENO, 1).await;
    let candados = fuera(&prueba).await;
    let servidores: Vec<Router> = (0..4).map(|_| prueba.servidor(CLAVE)).collect();
    let pedidos = (0..4).map(|_| ("PUT", ruta_liberacion(1), Some(admin.clone()), None));
    let (respuestas, cruzados) =
        cruzar(&prueba, &candados, &servidores, pedidos.collect(), 1).await;
    assert!(cruzados, "no llegaron al candado");
    for r in &respuestas {
        assert_eq!(r.json(200)["bodega"]["celular"], Value::Null);
    }
    assert_eq!(prueba.bitacora_del_panel().await, [LIBERADO]);
    let antes = foto(&prueba).await;
    for _ in 0..2 {
        let r = liberar(&app, &admin, 1).await;
        assert_eq!(r.json(200), respuestas[0].json(200));
    }
    assert_eq!(foto(&prueba).await, antes);
}

/// Si queda alguien activo, aunque no sea el dueño, también lo saca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_saca_tambien_a_un_vendedor_solo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    prueba.vendedor(&bodega_id(1), VENDEDOR).await;
    let suya = prueba.abierta(VENDEDOR, 1).await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'dueno'")
        .await;
    liberar(&app, &admin, 1).await.json(200);
    assert_eq!(listar(&app, &suya).await.par(), CERRADA_POR_NUMERO_LIBERADO);
    assert_eq!(prueba.bitacora_del_panel().await, [LIBERADO]);
    // Una donde ya no había nadie: 200, sin nada que anotar.
    prueba.con_dueno(2).await;
    prueba.sql("UPDATE usuarios SET activo = false").await;
    let antes = foto(&prueba).await;
    liberar(&app, &admin, 2).await.json(200);
    assert_eq!(foto(&prueba).await, antes);
}

/// Usar un código mientras se libera: si el código llega antes, su sesión se cierra enseguida; si llega
/// después, ya no sirve. Nunca queda nadie adentro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_usar_un_codigo_mientras_se_libera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let admin = prueba.con_administrador().await;
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let candados = fuera(&prueba).await;
    // Cuántas veces se cruzaron en cada orden: tres de cada uno, y en una máquina lenta, más rondas.
    let mut cruces = [0; 2];
    for n in 1..=40 {
        if cruces.iter().all(|van| *van >= 3) {
            break;
        }
        prueba.con_dueno(n).await;
        prueba.codigo_puesto(&celular_de(n), CODIGO).await;
        let usa = (
            servidores[0].clone(),
            (
                "POST",
                OLVIDADO.to_owned(),
                None,
                Some(del_dueno(n, CODIGO, n)),
            ),
        );
        let libera = (
            servidores[1].clone(),
            ("PUT", ruta_liberacion(n), Some(admin.clone()), None),
        );
        let usa_antes = cruces[1] <= cruces[0];
        let en_orden = if usa_antes {
            [usa, libera]
        } else {
            [libera, usa]
        };
        let (mut respuestas, cruzados) = en_ese_orden(&prueba, &candados, n, en_orden).await;
        if !usa_antes {
            respuestas.reverse();
        }
        cruces[usize::from(usa_antes)] += usize::from(cruzados);
        let [usado, liberado] = respuestas;
        assert_eq!(liberado.json(200)["bodega"]["celular"], Value::Null, "{n}");
        if usado.estado == 201 {
            assert!(usa_antes || !cruzados, "{n}");
            let r = listar(&servidores[0], &usado.token(201)).await;
            assert_eq!(r.par(), CERRADA_POR_NUMERO_LIBERADO, "{n}");
        } else {
            assert!(!usa_antes || !cruzados, "{n}");
            assert_eq!(usado.par(), CODIGO_DE_PIN_ERRADO, "{n}");
        }
        assert_eq!(prueba.sin_cerrar().await, [0; 0], "{n}");
        assert_eq!(prueba.codigos().await, [""; 0], "{n}");
    }
    assert!(cruces.iter().all(|van| *van >= 1), "{cruces:?}");
}

/// Todo o nada: si la base falla a mitad, quien estaba sigue adentro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_si_la_base_falla_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let suya = prueba.abierta(DUENO, 1).await;
    let codigo = las_cifras(&crear_codigo(&app, &admin, 1).await);
    let antes = foto(&prueba).await;
    for (tabla, al_cambiar) in [
        ("usuarios", true),
        ("sesiones", true),
        ("bitacora_admin", false),
    ] {
        if al_cambiar {
            romper_cambios(&prueba, tabla).await;
        } else {
            romper(&prueba, tabla).await;
        }
        let r = liberar(&app, &admin, 1).await;
        assert_eq!(r.par(), NO_DISPONIBLE, "{tabla}");
        reparar(&prueba, tabla).await;
        assert_eq!(foto(&prueba).await, antes, "{tabla}");
    }
    assert_eq!(listar(&app, &suya).await.estado, 200);
    usar(&app, del_dueno(1, &codigo, 1)).await.token(201);
}

// --- CA-11 ---

/// Con algún pago anotado, aunque esté deshecho: 409, y todo sigue igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_con_un_pago_no_se_libera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    let suya = prueba.abierta(DUENO, 1).await;
    activar_un_mes(&app, &admin, (1, 1), "negocio")
        .await
        .json(200);
    for deshecho in [false, true] {
        if deshecho {
            deshacer(&app, &admin, (1, 1)).await.json(200);
        }
        let antes = foto(&prueba).await;
        let r = liberar(&app, &admin, 1).await;
        assert_eq!(r.par(), BODEGA_ACTIVADA, "deshecho: {deshecho}");
        assert_eq!(foto(&prueba).await, antes, "deshecho: {deshecho}");
        assert_eq!(listar(&app, &suya).await.estado, 200);
    }
    // El código, en cambio, sí se le puede dar.
    crear_codigo(&app, &admin, 1).await.json(201);
}

/// Una liberada no se activa, y no queda ningún pago.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_una_liberada_no_se_activa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, admin) = montar(&prueba).await;
    liberar(&app, &admin, 1).await.json(200);
    let antes = foto(&prueba).await;
    let r = activar_un_mes(&app, &admin, (1, 1), "negocio").await;
    assert_eq!(r.par(), BODEGA_SIN_DUENO);
    assert_eq!(foto(&prueba).await, antes);
    // Tampoco si solo queda un vendedor: sin dueño, nadie la paga.
    prueba.con_dueno(2).await;
    prueba.vendedor(&bodega_id(2), VENDEDOR).await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'dueno'")
        .await;
    let r = activar_un_mes(&app, &admin, (2, 2), "basico").await;
    assert_eq!(r.par(), BODEGA_SIN_DUENO);
    assert_eq!(prueba.libro_de_pagos().await, [""; 0]);
}

/// Cien rondas de liberar contra activar, la mitad en cada orden y cada una en su bodega: vale la que llega
/// primero, y nunca queda liberada y pagada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_11_cien_rondas_de_liberar_contra_activar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let admin = prueba.con_administrador().await;
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let candados = fuera(&prueba).await;
    let mut cruces = 0;
    for n in 1..=100 {
        prueba.con_dueno(n).await;
        let suya = prueba.abierta(&celular_de(n), n).await;
        let vista = ver_bodega(&servidores[0], &admin, n).await.json(200);
        let ultimo = vista["si_activas"][0].as_str().unwrap();
        let datos = datos_de_activacion("negocio", 1, 3_000, ultimo);
        let token = || Some(admin.clone());
        let libera = (
            servidores[0].clone(),
            ("PUT", ruta_liberacion(n), token(), None),
        );
        let activa = (
            servidores[1].clone(),
            ("PUT", ruta_activacion(n, n), token(), Some(datos)),
        );
        let libera_antes = n % 2 == 0;
        let en_orden = if libera_antes {
            [libera, activa]
        } else {
            [activa, libera]
        };
        let (mut respuestas, cruzados) = en_ese_orden(&prueba, &candados, n, en_orden).await;
        if !libera_antes {
            respuestas.reverse();
        }
        cruces += usize::from(cruzados);
        let [liberada, activada] = respuestas;
        let r = listar(&servidores[0], &suya).await;
        if liberada.estado == 200 {
            assert!(libera_antes || !cruzados, "{n}");
            assert_eq!(activada.par(), BODEGA_SIN_DUENO, "{n}");
            assert_eq!(r.par(), CERRADA_POR_NUMERO_LIBERADO, "{n}");
        } else {
            assert!(!libera_antes || !cruzados, "{n}");
            assert_eq!(liberada.par(), BODEGA_ACTIVADA, "{n}");
            activada.json(200);
            assert_eq!(r.estado, 200, "{n}: {}", r.texto);
        }
    }
    assert!(cruces >= 40, "solo se cruzaron {cruces} de 100");
    let liberada_y_pagada = "SELECT b.id::text FROM bodegas b
                              WHERE EXISTS (SELECT FROM pagos_suscripcion p WHERE p.bodega_id = b.id)
                                AND NOT EXISTS (SELECT FROM usuarios u
                                                 WHERE u.bodega_id = b.id AND u.activo)";
    assert_eq!(prueba.filas(liberada_y_pagada).await, [""; 0]);
}
