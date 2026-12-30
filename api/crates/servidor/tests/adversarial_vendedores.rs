//! Spec 023, ataque a los vendedores (A1). Las metas: que un vendedor vea un costo, que alguien entre o guarde
//! después de quitarlo, que se dé acceso con el celular del dueño, dejar fuera al dueño, y perder una venta o
//! cambiarla de nombre.
//!
//! La bodega 1 es la de los ejemplos; María es su vendedora 1, y Rosa, la 2.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::solo_ver::SOLO_VER;
use comun::vendedores::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const DUENO: &str = "900000001";
const M: (&str, &str) = ("María", MARIA);
const R: (&str, &str) = ("Rosa", ROSA);
const HORA: i64 = 60 * MINUTO;
const LECHE: u32 = 1;

/// La bodega 1, de hace 90 días y en Negocio, con María, Rosa y 24 leches, que costaron. Da el servidor y el
/// token del dueño, que está en el celular 1.
async fn bodega(prueba: &Prueba) -> (Router, String) {
    let dueno = prueba.bodega_al_dia(1).await;
    prueba.con_vendedor(1, 1, M).await;
    prueba.con_vendedor(1, 2, R).await;
    let suya = bodega_id(1);
    prueba
        .producto(&suya, &id(LECHE), "96385074", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(&suya, &id(LECHE), "correccion", "conteo", 24)
        .await;
    prueba.costo(&suya, &id(LECHE), 3_800, 10).await;
    prueba.anotado_a_las(reloj() - 89 * DIA).await;
    (prueba.servidor(CLAVE), dueno)
}

fn una_leche(hora: i64) -> Value {
    hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 450), hora)
}

/// Quién quedó como que hizo la venta `v`, y con qué marcas.
async fn quien_y_marcas(prueba: &Prueba, v: u32) -> (String, String) {
    let quedo = prueba.quedo(v).await.unwrap();
    (quedo.persona, quedo.marcas.join(","))
}

/// Hace como si lo que ya pasó con las sesiones de esa persona hubiera sido ese tiempo antes.
async fn hace_ese_tiempo(prueba: &Prueba, celular: &str, ms: i64) {
    prueba
        .sql(&format!(
            "UPDATE sesiones s SET cerrada_en = cerrada_en - {ms} * interval '1 ms',
                    apartada_en = apartada_en - {ms} * interval '1 ms'
               FROM usuarios u
              WHERE u.bodega_id = s.bodega_id AND u.id = s.usuario_id AND u.celular = '{celular}'"
        ))
        .await;
}

// --- Dejar fuera al dueño ---

/// Una vendedora que entra pidiendo cerrar un celular, o todos los demás, no saca al dueño ni ve qué celulares
/// tiene, haya o no lugar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_vendedora_no_saca_al_dueno_al_entrar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let del_dueno = ver_celulares(&app, &dueno).await.json(200)["celulares"][0]["id"].clone();
    let intentos = [
        json!({ "cerrar": del_dueno }),
        json!({ "cerrar_los_demas": true }),
        json!({ "cerrar": del_dueno, "cerrar_los_demas": true }),
    ];
    for (a, extra) in (2..).zip(&intentos) {
        let r = entrar_con(&app, (MARIA, PIN), a, extra.clone()).await;
        r.token(201);
        listar(&app, &dueno).await.json(200);
    }
    prueba.abierta_en(DUENO, 5, 50).await;
    for extra in &intentos {
        let r = entrar_con(&app, (MARIA, PIN), 9, extra.clone()).await;
        assert_eq!(tope(&r), json!([]), "{extra}");
    }
    assert_eq!(prueba.sin_cerrar().await.len(), 5);
    // Y él, con la bodega llena de los celulares de ella, entra desde uno nuevo.
    entrar_cerrando(&app, DUENO, 8).await.token(201);
}

/// Con el celular abierto del dueño y sin su PIN: pedidos de código que se cortan antes de la respuesta, como al
/// apagar los datos. Ninguno creó un código, así que no le gastan los 20 del día.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cortar_pedidos_de_codigo_no_gasta_los_del_dia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let candados = fuera(&prueba).await;
    for n in 0..25 {
        let mut candado = candados.begin().await.unwrap();
        sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
            .execute(&mut *candado)
            .await
            .unwrap();
        let pedido = {
            let (app, dueno) = (app.clone(), dueno.clone());
            tokio::spawn(async move { dar_codigo(&app, &dueno, 99).await })
        };
        let pedidos = [pedido];
        let mut reloj = RelojDetenido::nuevo();
        let espera = reloj.se_detienen_de("mb_%", &prueba, 1, &pedidos).await;
        assert!(espera, "{n}");
        for pedido in pedidos {
            pedido.abort();
            assert!(pedido.await.is_err(), "{n}: contestó antes de cortarse");
        }
        candado.rollback().await.unwrap();
        drop(reloj);
        // Lo que ya había empezado termina solo.
        prueba.quedan_contados(0).await;
    }
    dar_codigo(&app, &dueno, 1).await.json(201);
}

/// Un vendedor agrega el número o el identificador del dueño: su PIN y su acceso quedan igual, y no hay ningún
/// código que sirva para su cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_dueno_no_puede_quedar_como_vendedor(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let suyo = prueba
        .filas("SELECT id::text FROM usuarios WHERE rol = 'dueno'")
        .await
        .remove(0);
    let antes = prueba.personas(1).await;
    let ruta = format!("{VENDEDORES}/{suyo}");
    let codigos = format!("{ruta}/codigos-de-pin");
    for nombre in ["Rosa", "Vendedor"] {
        for celular in [DUENO, "+51 900 000 001", NADIE] {
            let cuerpo = datos_de_vendedor(nombre, celular, PIN);
            let r = pedir(&app, "PUT", &ruta, Some(&dueno), Some(cuerpo)).await;
            assert_eq!(r.estado, 409, "{}", r.texto);
        }
    }
    let r = pedir(
        &app,
        "POST",
        &codigos,
        Some(&dueno),
        Some(json!({ "pin": PIN })),
    )
    .await;
    assert_eq!(r.par(), VENDEDOR_NO_EXISTE);
    let r = pedir(&app, "DELETE", &ruta, Some(&dueno), None).await;
    assert_eq!(r.par(), VENDEDOR_NO_EXISTE);
    let r = agregar(&app, &dueno, 9, ("Dueño", DUENO)).await;
    assert_eq!(r.par(), NUMERO_DE_OTRA_CUENTA);
    assert_eq!(prueba.personas(1).await, antes);
    assert!(prueba.codigos().await.is_empty());
    entrar_con(&app, (DUENO, PIN), 1, json!({}))
        .await
        .token(201);
}

// --- Entrar o guardar después de que lo quiten ---

/// El dueño cambia su PIN porque alguien lo sabía, y un pedido de código con el PIN de antes esperaba su turno:
/// no da ningún acceso. En el otro orden, sí: todavía era su PIN.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn con_el_pin_de_antes_no_se_da_acceso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let candados = fuera(&prueba).await;
    let mut mal = Vec::new();
    for n in 11..=16 {
        let dueno = prueba.bodega_al_dia(n).await;
        let del_celular = format!("9003{n:05}");
        prueba.con_vendedor(n, n, ("María", &del_celular)).await;
        let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
        quitar(&servidores[0], &dueno, n).await.json(200);
        let cambia = Encargo::json(
            "PUT",
            "/v1/pin".to_owned(),
            json!({ "actual": PIN, "nuevo": PIN_NUEVO }),
        );
        // Devolver el acceso a María, o agregar a otra.
        let pide = if n % 2 == 0 {
            Encargo::json("POST", ruta_codigo_de(n), json!({ "pin": PIN }))
        } else {
            let otra = format!("9004{n:05}");
            Encargo::json(
                "PUT",
                ruta_vendedor(900 + n),
                datos_de_vendedor("Prima", &otra, PIN),
            )
        };
        let [a, b] = servidores;
        let pedidos = [
            (a, Some(dueno.clone()), cambia),
            (b, Some(dueno.clone()), pide),
        ];
        let ([cambio, codigo], cruzados) = uno_tras_otro(&prueba, &candados, &[n], pedidos).await;
        assert!(cruzados, "{n}: no se cruzaron");
        assert!(cambio.estado < 300, "{n}: {}", cambio.texto);
        if codigo.par() != PIN_ACTUAL_ERRADO {
            mal.push(format!("{n}: {} {}", codigo.estado, codigo.texto));
        }
        // Y no gastó ninguno de los 20.
        prueba.quedan_contados(0).await;
    }
    assert!(mal.is_empty(), "{mal:#?}");
}

/// Quitada, vuelve por la puerta de al lado: su número, visto desde afuera, es igual al de alguien sin cuenta. Lo
/// mismo con quien todavía no crea su PIN y con quien salió porque la bodega bajó de plan, hasta que se bloquea.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ningun_numero_de_vendedor_se_distingue_de_uno_sin_cuenta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let nuevo = "900000021";
    let vencido = "900000022";
    let por_el_plan = "900000023";
    prueba.por_entrar(1, 4, ("Luz", vencido)).await;
    prueba.con_vendedor(1, 5, ("Ana", por_el_plan)).await;
    agregar(&app, &dueno, 3, ("Eva", nuevo)).await.json(201);
    prueba.codigo_puesto(vencido, CODIGO).await;
    prueba
        .sql(&format!(
            "UPDATE codigos_de_pin SET creado_en = now() - interval '25 hours'
              WHERE usuario_id = '{}'",
            vendedor_id(4)
        ))
        .await;
    quitar(&app, &dueno, 1).await.json(200);
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false, por_plan = true WHERE id = '{}'",
            vendedor_id(5)
        ))
        .await;

    let mut visto = Vec::new();
    for (i, celular) in [NADIE, MARIA, nuevo, vencido, por_el_plan]
        .into_iter()
        .enumerate()
    {
        let suya = desde(&app, &format!("203.0.113.{}", i + 1));
        let a = 60 + u32::try_from(i).unwrap();
        let mut que = Vec::new();
        // Con el PIN de María, que es el bueno, y después con otro; al final, un código que venció o no es suyo.
        for pin in [PIN, OTRO_PIN, PIN, OTRO_PIN, PIN, PIN, OTRO_PIN] {
            let r = entrar_con(&suya, (celular, pin), a, json!({})).await;
            let mut cuerpo: Value = serde_json::from_str(&r.texto).unwrap();
            cuerpo.as_object_mut().unwrap().remove("espera");
            que.push(format!("{} {cuerpo}", r.estado));
        }
        let r = usar(&suya, con_codigo(celular, CODIGO, PIN_NUEVO, a + 10)).await;
        que.push(format!("{} {}", r.estado, r.texto));
        visto.push(que);
    }
    for (i, que) in visto.iter().enumerate() {
        assert_eq!(que, &visto[0], "caso {i}");
    }
    assert!(visto[0][0].starts_with("401"), "{:?}", visto[0]);
}

/// «Salir» con el token de una vendedora que ya no tiene acceso no cierra al dueño, que entró después en ese
/// celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn salir_con_un_token_quitado_no_cierra_al_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let maria = prueba.abierta_en(MARIA, 2, 12).await;
    quitar(&app, &dueno, 1).await.json(200);
    let del_dueno = prueba.abierta_en(DUENO, 2, 15).await;
    salir_del_celular(&app, &maria).await;
    listar(&app, &del_dueno).await.json(200);
}

// --- Perder una venta o cambiarla de nombre ---

/// Quitar y cambiar de plan, en los dos órdenes y de ida y vuelta: cada venta entra una vez, a su nombre, y la
/// marca depende de si la quitaron, no del plan.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn quitar_y_cambiar_de_plan_en_cualquier_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let admin = prueba.con_administrador().await;
    let maria = prueba.abierta_en(MARIA, 2, 12).await;
    let rosa = prueba.abierta_en(ROSA, 3, 13).await;
    let ya = reloj();
    let mut v = 0;
    let mut entra = async |token: &str, hace: i64, quien: &str, marcada: bool, caso: &str| {
        v += 1;
        for estado in [201, 200] {
            let r = vender(&app, token, v, una_leche(ya - hace)).await;
            assert_eq!(r.estado, estado, "{caso}: {}", r.texto);
        }
        let marca = if marcada { "tras_un_cierre" } else { "" };
        assert_eq!(
            quien_y_marcas(&prueba, v).await,
            (quien.to_owned(), marca.to_owned()),
            "{caso}"
        );
    };
    // A Rosa la quita y después baja de plan: bajar no le borra la marca. A María la saca el plan.
    quitar(&app, &dueno, 2).await.json(200);
    activar_un_mes(&app, &admin, (1, 1), "basico")
        .await
        .json(200);
    hace_ese_tiempo(&prueba, MARIA, DIA).await;
    hace_ese_tiempo(&prueba, ROSA, DIA).await;
    assert_eq!(prueba.acceso_de(2).await, "f|f|t|f");
    entra(&rosa, 5 * DIA, ROSA, true, "quitada y después Básico").await;
    entra(&maria, 5 * DIA, MARIA, false, "por el plan, de antes").await;
    entra(&maria, 2 * HORA, MARIA, true, "por el plan, de después").await;

    // Vuelve a Negocio y le da un código: lo de su celular de antes sigue igual, con el mismo token.
    activar_un_mes(&app, &admin, (1, 2), "negocio")
        .await
        .json(200);
    dar_codigo(&app, &dueno, 1).await.json(201);
    entra(&maria, 5 * DIA, MARIA, false, "devuelta, de antes").await;
    entra(&maria, 2 * HORA, MARIA, true, "devuelta, de después").await;
    let nueva = entrar_con(&app, (MARIA, PIN), 2, json!({}))
        .await
        .token(201);
    entra(&nueva, 0, MARIA, false, "con su sesión nueva").await;

    // La quita en Negocio, baja, y la quita otra vez en Básico: todo marcado, de los dos tokens.
    quitar(&app, &dueno, 1).await.json(200);
    entra(&maria, 5 * DIA, MARIA, true, "quitada, token viejo").await;
    entra(&nueva, 0, MARIA, true, "quitada, token nuevo").await;
    activar_un_mes(&app, &admin, (1, 3), "basico")
        .await
        .json(200);
    quitar(&app, &dueno, 1).await.json(200);
    entra(&nueva, 0, MARIA, true, "quitada y después Básico").await;

    // Y otra vez adentro: nada revive, y lo de los tokens de antes sigue marcado.
    deshacer(&app, &admin, (1, 3)).await.json(200);
    dar_codigo(&app, &dueno, 1).await.json(201);
    for token in [&maria, &nueva] {
        assert_eq!(listar(&app, token).await.estado, 401);
        entra(token, 5 * DIA, MARIA, true, "devuelta tras quitarla").await;
    }
}

// --- Que un vendedor vea un costo ---

/// Las direcciones del dueño escritas de otra forma, y pedidas con `HEAD`: ninguna le contesta algo a una
/// vendedora, y ninguna le enseña un costo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ninguna_direccion_disfrazada_ensena_un_costo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let maria = prueba.abierta_en(MARIA, 2, 12).await;
    let contrato = contrato();
    let rutas: Vec<String> = operaciones(&contrato)
        .into_iter()
        .filter(|(metodo, ruta, _)| metodo == "GET" && ruta.starts_with(DEL_DUENO))
        .map(|(_, ruta, _)| {
            let mut ruta = ruta;
            while let (Some(a), Some(b)) = (ruta.find('{'), ruta.find('}')) {
                ruta.replace_range(a..=b, &id(LECHE));
            }
            ruta
        })
        .collect();
    assert!(rutas.len() > 5, "{rutas:?}");
    let mut contesta_al_dueno = 0;
    for ruta in &rutas {
        let resto = ruta.strip_prefix(DEL_DUENO).unwrap();
        let formas = [
            ruta.clone(),
            format!("{ruta}/"),
            format!("{ruta}?rol=dueno"),
            format!("/v1/Dueno/{resto}"),
            format!("/v1/DUENO/{resto}"),
            format!("/v1/%64ueno/{resto}"),
            format!("/v1//dueno/{resto}"),
            format!("/v1/./dueno/{resto}"),
            format!("/v1/productos/../dueno/{resto}"),
            format!("/v1/dueno%2F{resto}"),
        ];
        for forma in &formas {
            for metodo in ["GET", "HEAD"] {
                let r = pedir(&app, metodo, forma, Some(&maria), None).await;
                assert!(
                    matches!(r.estado, 400 | 403 | 404 | 405),
                    "{metodo} {forma}: {} {}",
                    r.estado,
                    r.texto
                );
                assert!(!r.texto.contains("380"), "{metodo} {forma}: {}", r.texto);
            }
        }
        let r = pedir(&app, "GET", ruta, Some(&dueno), None).await;
        contesta_al_dueno += usize::from(r.estado == 200);
    }
    assert!(contesta_al_dueno > 3, "{contesta_al_dueno}");
}

// --- Mirando el código ---

/// Alguien con el celular abierto del dueño y sin su PIN manda 25 pedidos juntos, y hacen fila. El dueño, desde
/// otro celular y con su PIN, recibe su código, y los errados no le gastaron ninguno: le quedan los otros 19.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pines_errados_en_fila_no_ocupan_los_codigos_del_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, robada) = bodega(&prueba).await;
    let otro_servidor = prueba.servidor(CLAVE);
    let suya = prueba.abierta_en(DUENO, 3, 30).await;
    // Uno, para que exista la cuenta de errores de ese celular: se toma desde fuera, y el primero se detiene ahí
    // con los demás detrás.
    let r = dar_codigo_con(&app, &robada, 1, OTRO_PIN).await;
    assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
    prueba.quedan_contados(1).await;
    let candados = fuera(&prueba).await;
    let mut fila = candados.begin().await.unwrap();
    let tomadas =
        sqlx::query("SELECT 1 FROM intentos_ingreso WHERE cardinality(fallos) = 1 FOR UPDATE")
            .fetch_all(&mut *fila)
            .await
            .unwrap();
    assert_eq!(tomadas.len(), 1);

    let mut reloj = RelojDetenido::nuevo();
    let errados: Vec<_> = (0..25)
        .map(|_| {
            let (app, robada) = (app.clone(), robada.clone());
            tokio::spawn(async move { dar_codigo_con(&app, &robada, 1, OTRO_PIN).await })
        })
        .collect();
    let detenido = reloj.se_detienen_de("mb_%", &prueba, 1, &errados).await;
    assert!(detenido, "ninguno llegó a contar su error");
    let bueno = {
        let (app, suya) = (otro_servidor.clone(), suya.clone());
        tokio::spawn(async move { dar_codigo(&app, &suya, 1).await })
    };
    while !bueno.is_finished() {
        reloj.vuelta(&prueba).await;
    }
    assert!(errados.iter().all(|p| !p.is_finished()), "siguen en fila");
    fila.rollback().await.unwrap();
    let errados = reloj.hasta_el_ultimo(&prueba, errados).await;
    let bueno = bueno.await.unwrap();
    assert_eq!(bueno.estado, 201, "{}", bueno.texto);
    // Cuatro errados más hasta el bloqueo, y los otros 21 ni se comparan. Ninguno habla de códigos.
    let comparados = errados.iter().filter(|r| r.par() == PIN_ACTUAL_ERRADO);
    assert_eq!(comparados.count(), 4);
    for r in errados.iter().filter(|r| r.par() != PIN_ACTUAL_ERRADO) {
        r.espera(DEMASIADOS_INTENTOS);
    }
    for n in 2..=20 {
        let r = dar_codigo(&otro_servidor, &suya, 1).await;
        assert_eq!(r.estado, 201, "el código {n}: {}", r.texto);
    }
    let r = dar_codigo(&otro_servidor, &suya, 1).await;
    r.espera(DEMASIADOS_CODIGOS);
}

/// Números de toda clase, vistos desde la bodega 1: de un dueño, de una vendedora con PIN, de dos sin PIN (con un
/// código que sirve y con uno que venció), y dos sin cuenta.
struct Ajenos {
    numeros: Vec<String>,
    /// Los vendedores sin acceso de la 1 que tuvieron cada número.
    antes: Vec<u32>,
}

async fn con_ajenos(prueba: &Prueba) -> Ajenos {
    prueba.bodega_al_dia(3).await;
    let numeros: Vec<String> = (0..5).map(|n| format!("90050000{n}")).collect();
    let numeros = [vec![celular_de(3)], numeros].concat();
    let antes: Vec<u32> = (50..).take(numeros.len()).collect();
    for (n, celular) in antes.iter().zip(&numeros) {
        // Sin acceso en la 1 antes de que lo tenga otra cuenta.
        prueba
            .sql(&format!(
                "INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash, nombre, activo)
                 VALUES ('{}', '{}', '{celular}', 'vendedor', '{HASH_DE_PIN}', 'Luz', false)",
                bodega_id(1),
                vendedor_id(*n)
            ))
            .await;
    }
    prueba.con_vendedor(3, 31, ("Ana", &numeros[1])).await;
    prueba.por_entrar(3, 32, ("Eva", &numeros[2])).await;
    prueba.por_entrar(3, 33, ("Bety", &numeros[3])).await;
    prueba.codigo_puesto(&numeros[3], CODIGO).await;
    prueba.creado_hace("25 hours").await;
    prueba.codigo_puesto(&numeros[2], CODIGO).await;
    // Los dos últimos no tienen cuenta.
    Ajenos { numeros, antes }
}

/// Todos los números, agregándolos y devolviéndole el acceso a quien lo tuvo, reciben `esperado`; y no queda nada
/// que los distinga: ni una fila, ni la bitácora, ni un código contado.
async fn no_se_distinguen(prueba: &Prueba, app: &Router, dueno: &str, a: &Ajenos, esperado: Fallo) {
    prueba.olvidar_intentos().await;
    let antes = prueba.foto_sin_intentos().await;
    // Más de 20 en total: si alguno contara, al final daría 429.
    for vuelta in 0..3 {
        for (i, celular) in a.numeros.iter().enumerate() {
            let caso = format!("vuelta {vuelta}, número {i}");
            let n = 100 + u32::try_from(i).unwrap();
            let r = agregar(app, dueno, n, ("Luz", celular)).await;
            assert_eq!(r.par(), esperado, "agregar, {caso}");
            prueba.quedan_contados(0).await;
            let r = dar_codigo(app, dueno, a.antes[i]).await;
            assert_eq!(r.par(), esperado, "devolver, {caso}");
            prueba.quedan_contados(0).await;
            assert_eq!(prueba.foto_sin_intentos().await, antes, "{caso}");
        }
    }
}

/// Con la prueba gratis vencida no se averigua qué números tienen cuenta: con ella o sin ella, la misma respuesta,
/// y nada distinto queda contado ni guardado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn en_solo_ver_tampoco_se_averiguan_numeros(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let ajenos = con_ajenos(&prueba).await;
    prueba.vencer_hace(&bodega_id(1), DIA).await;
    no_se_distinguen(&prueba, &app, &dueno, &ajenos, SOLO_VER).await;
}

/// Lo mismo con los 10 vendedores puestos, y en Básico: ninguno de los dos llega a decir algo del número.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn con_el_tope_lleno_o_en_basico_no_se_averiguan_numeros(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    let ajenos = con_ajenos(&prueba).await;
    for n in 3..=10 {
        let celular = format!("9006{n:05}");
        prueba.con_vendedor(1, n, ("Otro", &celular)).await;
    }
    no_se_distinguen(&prueba, &app, &dueno, &ajenos, TOPE_DE_VENDEDORES).await;
    let suya = bodega_id(1);
    prueba
        .sql(&format!("UPDATE usuarios SET activo = false, por_plan = true WHERE bodega_id = '{suya}' AND rol = 'vendedor' AND activo"))
        .await;
    prueba
        .sql(&format!(
            "UPDATE bodegas SET plan = 'basico' WHERE id = '{suya}'"
        ))
        .await;
    no_se_distinguen(&prueba, &app, &dueno, &ajenos, PLAN_SIN_VENDEDORES).await;
}

/// Con su PIN y a la vez, en dos servidores: códigos para María y números ajenos. Entre los dos cuentan 20, ni uno
/// más; y los que fallan por otra cosa no le quitan ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn a_la_vez_tampoco_se_pasa_de_veinte(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    prueba.bodega_al_dia(3).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    // Ya van 10 de los 20.
    for _ in 0..10 {
        dar_codigo(&servidores[0], &dueno, 1).await.json(201);
    }
    let mut reloj = RelojDetenido::nuevo();
    let mut pedidos = Vec::new();
    for n in 0..24u32 {
        let (app, dueno) = (servidores[(n % 2) as usize].clone(), dueno.clone());
        pedidos.push(tokio::spawn(async move {
            if n % 4 < 2 {
                dar_codigo(&app, &dueno, 1).await
            } else {
                agregar(&app, &dueno, 60, ("Luz", &celular_de(3))).await
            }
        }));
        reloj.vuelta(&prueba).await;
    }
    let respuestas = reloj.hasta_el_ultimo(&prueba, pedidos).await;
    let cuentan = respuestas
        .iter()
        .filter(|r| r.estado == 201 || r.par() == NUMERO_DE_OTRA_CUENTA)
        .count();
    assert_eq!(cuentan, 10, "{:?}", estados(&respuestas));
    for r in respuestas
        .iter()
        .filter(|r| r.estado != 201 && r.par() != NUMERO_DE_OTRA_CUENTA)
    {
        r.espera(DEMASIADOS_CODIGOS);
    }
    let creados = "SELECT count(*)::text FROM bitacora WHERE accion = 'vendedor_con_codigo'";
    let creados: usize = prueba.filas(creados).await[0].parse().unwrap();
    let buenos = respuestas.iter().filter(|r| r.estado == 201).count();
    assert_eq!(creados, 10 + buenos);
}

/// La base se cae a la mitad, con el PIN ya comparado y el código ya contado: no queda ningún acceso, y el código
/// contado se devuelve cuando la base vuelve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn si_falla_al_guardar_se_devuelve_el_codigo_contado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = bodega(&prueba).await;
    quitar(&app, &dueno, 1).await.json(200);
    romper(&prueba, "codigos_de_pin").await;
    let antes = prueba.foto_sin_intentos().await;
    for _ in 0..3 {
        assert_eq!(dar_codigo(&app, &dueno, 1).await.par(), NO_DISPONIBLE);
        let r = agregar(&app, &dueno, 70, ("Luz", NADIE)).await;
        assert_eq!(r.par(), NO_DISPONIBLE);
    }
    prueba.quedan_contados(0).await;
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    reparar(&prueba, "codigos_de_pin").await;
    for n in 1..=20 {
        let r = dar_codigo(&app, &dueno, 1).await;
        assert_eq!(r.estado, 201, "el código {n}: {}", r.texto);
    }
}

/// Tres bodegas se quitan números entre sí a la vez, mientras una da un código y alguien usa el suyo justo al
/// vencer: nadie se traba y cada número queda, como mucho, en una cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn numeros_cruzados_entre_bodegas_no_se_traban(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let mut duenos = Vec::new();
    for n in [21, 22, 23] {
        duenos.push(prueba.bodega_al_dia(n).await);
    }
    let candados = fuera(&prueba).await;
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    for ronda in 0..12u32 {
        prueba.olvidar_intentos().await;
        prueba
            .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
            .await;
        let [a, b] = [1, 2].map(|k| format!("90{k}{:06}", 700 + ronda));
        let base = 10 * ronda;
        // `a` y `b` los ocupan la 21 y la 22, con un código que vence en este instante. La 23 tuvo a los dos.
        prueba.por_entrar(21, base + 1, ("Ana", &a)).await;
        prueba.por_entrar(22, base + 2, ("Bety", &b)).await;
        for celular in [&a, &b] {
            prueba.codigo_puesto(celular, CODIGO).await;
        }
        let falta = if ronda % 2 == 0 {
            "1 minute"
        } else {
            "-1 minutes"
        };
        prueba
            .sql(&format!(
                "UPDATE codigos_de_pin SET creado_en = now() - interval '24 hours' + interval '{falta}'"
            ))
            .await;
        let pon = |bodega: usize, n: u32, celular: &str| {
            (
                "PUT",
                ruta_vendedor(n),
                Some(duenos[bodega].clone()),
                Some(datos_de_vendedor("Otra", celular, PIN)),
            )
        };
        let mandados: Vec<Mandado> = vec![
            pon(0, base + 3, &b),
            pon(1, base + 4, &a),
            pon(2, base + 5, &a),
            pon(2, base + 6, &b),
            (
                "POST",
                ruta_codigo_de(base + 1),
                Some(duenos[0].clone()),
                Some(json!({ "pin": PIN })),
            ),
            (
                "POST",
                OLVIDADO.to_owned(),
                None,
                Some(con_codigo(&b, CODIGO, PIN_NUEVO, 40)),
            ),
        ];
        let (respuestas, _) = cruzar(&prueba, &candados, &servidores, mandados, 3).await;
        for r in &respuestas {
            assert!(r.estado < 500, "ronda {ronda}: {} {}", r.estado, r.texto);
        }
        let repetidos = prueba
            .filas(
                "SELECT celular || ' ' || count(*) FROM usuarios WHERE activo
                  GROUP BY celular HAVING count(*) > 1",
            )
            .await;
        assert!(repetidos.is_empty(), "ronda {ronda}: {repetidos:?}");
        // Quien ya creó su PIN no pierde su lugar.
        if respuestas[5].estado == 201 {
            assert_eq!(prueba.acceso_de(base + 2).await, "t|f|t|f", "ronda {ronda}");
        }
    }
}

/// Una bodega agrega el número de alguien que no lo sabe y usa ella misma el código, que se le muestra a ella. Desde
/// ahí esa persona no puede registrarse, y el panel no encuentra quién lo tiene para liberarlo.
///
/// Así es hoy: `valores.md` dice que «un PIN creado prueba que aceptó». Está en `HALLAZGOS.md`; si se decide otra
/// cosa, esta prueba cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn hoy_un_numero_ajeno_ocupado_con_su_pin_no_se_recupera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, _) = bodega(&prueba).await;
    let intruso = prueba.bodega_al_dia(3).await;
    let admin = prueba.con_administrador().await;
    let (codigo, _) = con_su_codigo(&agregar(&app, &intruso, 9, ("Otra", NADIE)).await);
    usar(&app, con_codigo(NADIE, &codigo, OTRO_PIN, 30))
        .await
        .token(201);
    prueba.pasan("48 hours").await;
    prueba.creado_hace("48 hours").await;
    let r = registrar(&app, &bodega_id(7), registro("La de ella", NADIE, PIN)).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO);
    let r = buscar(
        &app,
        &admin,
        json!({ "filtro": "todas", "texto": NADIE, "siguiente": null }),
    )
    .await;
    assert!(cuales_bodegas(&r).is_empty(), "{}", r.texto);
}
