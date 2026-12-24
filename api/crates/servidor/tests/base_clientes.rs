//! Los clientes y su cuenta por la ruta, con la base en marcha (spec 010: CA-7 a CA-9, CA-13 y CA-14;
//! `contrato/valores.md`). Fiar está en `base_fiados.rs`, y lo que no llega a la base, en
//! `clientes.rs`. Los nombres y celulares son inventados.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NADA: [&str; 0] = [];

fn carmen() -> Value {
    datos_de_cliente("Sra. Carmen", Some("987654321"))
}

/// S/ 1.00 sin producto, fiado al cliente `n`.
fn un_sol(n: u32) -> Value {
    venta(&[otro_monto(100)], fiado(n), 100)
}

/// Una página de la lista, y si falta más.
async fn bajar(app: &Router, token: &str, desde: i64) -> (Vec<Value>, bool) {
    let cuerpo = listar_clientes(app, token, desde).await.json(200);
    let campos: Vec<&String> = cuerpo.as_object().unwrap().keys().collect();
    assert_eq!(campos, ["clientes", "hay_mas"]);
    (
        cuerpo["clientes"].as_array().unwrap().clone(),
        cuerpo["hay_mas"].as_bool().unwrap(),
    )
}

fn version(cliente: &Value) -> i64 {
    cliente["version"].as_i64().unwrap()
}

// --- CA-7: crear ---

/// La tabla «Crear un cliente»: lo que se escribe y lo que queda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_crear_guarda_lo_escrito_limpio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let cuarenta = "ñ".repeat(40);
    let con_marcas = format!("\u{200b}{cuarenta}\u{202e} ");
    let mut esperados = Vec::new();
    for (n, (nombre, celular, queda, queda_celular)) in (1..).zip([
        (
            "  Sra.  Carmen ",
            json!("+51 987-654-321"),
            "Sra. Carmen",
            Some("987654321"),
        ),
        ("A\u{202e}na", Value::Null, "Ana", None),
        (
            "Don Julio\tdel\n302",
            json!("912345678"),
            "Don Julio del 302",
            Some("912345678"),
        ),
        (
            &con_marcas,
            json!("51 912 345 679"),
            &cuarenta,
            Some("912345679"),
        ),
        ("7", json!("(912) 345.670"), "7", Some("912345670")),
        // Dos con el mismo nombre y el mismo celular existen: eso lo cuida la app.
        (
            "Sra. Carmen",
            json!("987654321"),
            "Sra. Carmen",
            Some("987654321"),
        ),
    ]) {
        let cuerpo = json!({ "nombre": nombre, "celular": celular });
        let creado = crear_cliente(&app, &token, n, cuerpo).await.json(201);
        let espera = sin_deuda(n, queda, queda_celular, i64::from(n));
        assert_eq!(creado, espera, "{n}");
        esperados.push(espera);
    }
    // Sin el campo, sin celular.
    let creado = crear_cliente(&app, &token, 7, json!({ "nombre": "Lucía" })).await;
    let lucia = sin_deuda(7, "Lucía", None, 7);
    assert_eq!(creado.json(201), lucia);
    esperados.push(lucia);
    assert_eq!(bajar(&app, &token, 0).await, (esperados, false));
    // Cada uno, una fila en la bitácora con su identificador y nada más.
    let filas: Vec<String> = (1..=7)
        .map(|n| format!("cliente_creado|{CELULAR}|0{n}|-|-"))
        .collect();
    assert_eq!(prueba.anotado(0).await, filas);
}

/// Lo que da 422 en las dos rutas, y en qué orden: primero el nombre. Nada se guarda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_que_no_sirve_da_422(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba
        .cliente(BODEGA, 1, "Sra. Carmen", Some("987654321"))
        .await;
    let foto = prueba.foto(None).await;
    let mut casos = Vec::new();
    for nombre in [
        "",
        "   ",
        "🙂",
        "...",
        "\u{200b}\u{202e}",
        "\u{3164}",
        "An\u{0}a",
        "An\u{7}a",
        &"a".repeat(41),
    ] {
        for celular in [Value::Null, json!("987654321"), json!("123")] {
            let cuerpo = json!({ "nombre": nombre, "celular": celular });
            casos.push((cuerpo, NOMBRE_DE_CLIENTE_INVALIDO));
        }
    }
    for celular in [
        "",
        " ",
        "123",
        "887654321",
        "98765432",
        "9876543210",
        "98765432a",
    ] {
        let cuerpo = json!({ "nombre": "Ana", "celular": celular });
        casos.push((cuerpo, CELULAR_INVALIDO));
    }
    for (cuerpo, espera) in casos {
        // En uno nuevo, en uno que ya está y en uno que no existe: antes que todo lo demás.
        for n in [1, 2] {
            let creado = crear_cliente(&app, &token, n, cuerpo.clone()).await;
            assert_eq!(creado.par(), espera, "crear {n}: {cuerpo}");
            let corregido = corregir_cliente(&app, &token, n, cuerpo.clone(), 9).await;
            assert_eq!(corregido.par(), espera, "corregir {n}: {cuerpo}");
        }
    }
    assert_eq!(prueba.foto(None).await, foto);
}

/// El mismo pedido otra vez, escrito igual o de otra forma, no crea otro; con otros datos, 409 con el
/// que quedó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_repetirlo_no_crea_otro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = tienda(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let creado = crear_cliente(&app, &vendedor, 1, carmen()).await.json(201);
    let foto = prueba.foto(None).await;
    let otra_forma = datos_de_cliente(" Sra.\u{200b}  Carmen", Some("+51 987 654 321"));
    for token in [&vendedor, &dueno] {
        for cuerpo in [carmen(), otra_forma.clone()] {
            let repetido = crear_cliente(&app, token, 1, cuerpo).await;
            assert_eq!(repetido.json(200), creado);
        }
        for cuerpo in [
            datos_de_cliente("Sra. Carmen", None),
            datos_de_cliente("Sra. Carmen", Some("987654322")),
            datos_de_cliente("sra. carmen", Some("987654321")),
            datos_de_cliente("Don Julio", Some("987654321")),
        ] {
            let otro = crear_cliente(&app, token, 1, cuerpo).await;
            choque_de_cliente(&otro, CLIENTE_YA_GUARDADO, &creado);
        }
    }
    assert_eq!(prueba.foto(None).await, foto);

    // Si ya lo corrigieron, el primer pedido choca, y va como está ahora. No se deshace nada.
    let corregido = corregir_cliente(
        &app,
        &dueno,
        1,
        datos_de_cliente("Sra. Carmen del 302", None),
        1,
    )
    .await
    .json(200);
    let foto = prueba.foto(None).await;
    let tarde = crear_cliente(&app, &vendedor, 1, carmen()).await;
    choque_de_cliente(&tarde, CLIENTE_YA_GUARDADO, &corregido);
    let como_esta = datos_de_cliente("Sra. Carmen del 302", None);
    let igual = crear_cliente(&app, &vendedor, 1, como_esta).await;
    assert_eq!(igual.json(200), corregido);
    assert_eq!(prueba.foto(None).await, foto);
}

/// Veinte veces a la vez el mismo, y dos celulares que crean a otra persona con el mismo identificador.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_crear_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let envios = (0..20)
        .map(|_| (token.as_str(), ruta_cliente(1), carmen()))
        .collect();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    let mut esperados = vec![200; 19];
    esperados.push(201);
    assert_eq!(estados(&respuestas), esperados);
    let creado = sin_deuda(1, "Sra. Carmen", Some("987654321"), 1);
    for respuesta in respuestas {
        assert_eq!(respuesta.json(respuesta.estado), creado);
    }

    let nombres = ["Don Julio", "Doña Rosa"];
    let envios = nombres
        .map(|nombre| {
            let cuerpo = datos_de_cliente(nombre, None);
            (token.as_str(), ruta_cliente(2), cuerpo)
        })
        .to_vec();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [201, 409]);
    let gano = usize::from(respuestas[0].estado == 409);
    let guardado = respuestas[gano].json(201);
    assert_eq!(guardado, sin_deuda(2, nombres[gano], None, 2));
    choque_de_cliente(&respuestas[1 - gano], CLIENTE_YA_GUARDADO, &guardado);

    // A la misma persona, cada celular con su identificador: son dos clientes.
    let envios = [3, 4]
        .map(|n| (token.as_str(), ruta_cliente(n), carmen()))
        .to_vec();
    assert_eq!(
        estados(&poner_a_la_vez(&prueba, &app, envios).await),
        [201, 201]
    );
    assert_eq!(prueba.deudas().await.len(), 4);
    assert_eq!(prueba.anotado(0).await.len(), 4);
}

// --- CA-7: corregir ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_corregir_cumple_su_tabla(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = tienda(&prueba).await;
    prueba
        .cliente(BODEGA, 1, "Sra. Carmen", Some("987654321"))
        .await;
    let hora = reloj() - 60_000;
    prueba.fiado(BODEGA, 1, 1, 1_250, hora).await;
    let antes = debe(
        &sin_deuda(1, "Sra. Carmen", Some("987654321"), 1),
        1_250,
        &json!(hora),
        2,
    );
    assert_eq!(bajar(&app, &dueno, 0).await, (vec![antes.clone()], false));
    let foto = prueba.foto(None).await;
    // Ya está así: 200, sin cambiar nada, con cualquier edición.
    for edicion in [1, 0, 7, -1] {
        let igual = corregir_cliente(&app, &dueno, 1, carmen(), edicion).await;
        assert_eq!(igual.json(200), antes, "{edicion}");
    }
    // Uno que no existe, con la edición que sea.
    let nadie = corregir_cliente(&app, &dueno, 9, carmen(), 1).await;
    assert_eq!(nadie.par(), CLIENTE_NO_EXISTE);
    // Una edición que no es la de ahora, más vieja o que nadie vio.
    let del_302 = || datos_de_cliente(" Sra. Carmen  del 302 ", Some("51987654322"));
    for edicion in [0, 2, -1, i64::from(i32::MAX)] {
        let choca = corregir_cliente(&app, &dueno, 1, del_302(), edicion).await;
        choque_de_cliente(&choca, CLIENTE_CAMBIADO, &antes);
    }
    assert_eq!(prueba.foto(None).await, foto);

    // Con la de ahora sí. No toca la deuda ni la última vez.
    let queda = |nombre: &str, celular: Option<&str>, version: i64, edicion: i64| {
        let cliente = sin_deuda(1, nombre, celular, 1);
        let cliente = debe(&cliente, 1_250, &json!(hora), version);
        con(cliente, "edicion", edicion)
    };
    let corregido = corregir_cliente(&app, &dueno, 1, del_302(), 1).await;
    let segunda = queda("Sra. Carmen del 302", Some("987654322"), 3, 2);
    assert_eq!(corregido.json(200), segunda);
    // Repetirlo es lo mismo, aunque su edición ya sea vieja.
    let repetido = corregir_cliente(&app, &dueno, 1, del_302(), 1).await;
    assert_eq!(repetido.json(200), segunda);
    // Quien veía la anterior no la pisa; si guarda otra vez viendo la que recibió, queda lo suyo. Sin
    // `celular`, se le quita.
    let sin_celular = || json!({ "nombre": "Carmencita" });
    let vieja = corregir_cliente(&app, &dueno, 1, sin_celular(), 1).await;
    choque_de_cliente(&vieja, CLIENTE_CAMBIADO, &segunda);
    let guarda = corregir_cliente(&app, &dueno, 1, sin_celular(), 2).await;
    let tercera = queda("Carmencita", None, 4, 3);
    assert_eq!(guarda.json(200), tercera);
    // Solo el celular también es corregir.
    let con_celular = datos_de_cliente("Carmencita", Some("912345678"));
    let guarda = corregir_cliente(&app, &dueno, 1, con_celular, 3).await;
    let cuarta = queda("Carmencita", Some("912345678"), 5, 4);
    assert_eq!(guarda.json(200), cuarta);
    assert_eq!(bajar(&app, &dueno, 4).await, (vec![cuarta], false));
    // Tres veces cambió: tres filas, sin nada de lo que decía.
    let fila = format!("cliente_corregido|{CELULAR}|01|-|-");
    assert_eq!(prueba.anotado(0).await, [&*fila, &fila, &fila]);
}

/// Un vendedor recibe 403 diga lo que diga, menos si no se entiende. Tampoco sabe si existe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_vendedor_no_corrige(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = tienda(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    let foto = prueba.foto(None).await;
    for (n, cuerpo, edicion) in [
        (1, carmen(), 1),
        (1, carmen(), 9),
        (1, datos_de_cliente("Sra. Carmen", None), 1),
        (9, carmen(), 1),
        (1, datos_de_cliente("", None), 1),
        (1, datos_de_cliente("Ana", Some("1")), 1),
    ] {
        let negado = corregir_cliente(&app, &vendedor, n, cuerpo.clone(), edicion).await;
        assert_eq!(negado.par(), SOLO_DUENO, "{n} {cuerpo}");
    }
    let sin_edicion = poner(&app, &vendedor, &ruta_cliente_dueno(1), carmen()).await;
    assert_eq!(sin_edicion.par(), PEDIDO_INVALIDO);
    assert_eq!(prueba.foto(None).await, foto);
    corregir_cliente(&app, &dueno, 1, carmen(), 1)
        .await
        .json(200);
}

/// Dos celulares corrigen a la misma persona a la vez viendo lo mismo: queda uno, y el otro lo sabe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_dos_corrigen_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, uno) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    let nombres = ["Carmen Rojas", "Carmen Salas"];
    let envios = [(&uno, nombres[0]), (&otro, nombres[1])]
        .map(|(token, nombre)| {
            let cuerpo = con(datos_de_cliente(nombre, None), "edicion", 1);
            (token.as_str(), ruta_cliente_dueno(1), cuerpo)
        })
        .to_vec();
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [200, 409]);
    let gano = usize::from(respuestas[0].estado == 409);
    let queda = con(sin_deuda(1, nombres[gano], None, 2), "edicion", 2);
    assert_eq!(respuestas[gano].json(200), queda);
    choque_de_cliente(&respuestas[1 - gano], CLIENTE_CAMBIADO, &queda);
    assert_eq!(bajar(&app, &uno, 0).await, (vec![queda], false));
}

/// Fiarle no sube `edicion`: quien lo estaba corrigiendo guarda sin ningún choque. Y se puede corregir
/// mientras le fían, en cualquier orden.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_corregir_mientras_le_fian(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    for (v, nombre, fia_primero) in [(1, "Carmen Rojas", true), (2, "Carmen Salas", false)] {
        let fia = (token.as_str(), ruta_venta(v), un_sol(1));
        let cuerpo = con(datos_de_cliente(nombre, None), "edicion", v);
        let corrige = (token.as_str(), ruta_cliente_dueno(1), cuerpo);
        let envios = if fia_primero {
            [fia, corrige]
        } else {
            [corrige, fia]
        };
        let respuestas = poner_en_orden(&prueba, &app, envios).await;
        let (fiada, corregido) = if fia_primero {
            (&respuestas[0], &respuestas[1])
        } else {
            (&respuestas[1], &respuestas[0])
        };
        let corregido = corregido.json(200);
        assert_eq!(corregido["nombre"], nombre);
        assert_eq!(corregido["edicion"], v + 1);
        assert_eq!(fiada.json(201)["cliente"]["deuda"], 100 * i64::from(v));
        // La venta que entró después de la corrección trae el nombre de ahora.
        if !fia_primero {
            assert_eq!(fiada.json(201)["cliente"]["nombre"], nombre);
        }
    }
    assert_eq!(prueba.deudas().await, ["01|200|5|3"]);
}

/// Si falla su fila en la bitácora, o la suya, no queda nada, y después entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_entero_o_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    let foto = prueba.foto(None).await;
    let guarda = async || {
        [
            crear_cliente(&app, &token, 2, carmen()).await,
            corregir_cliente(&app, &token, 1, carmen(), 1).await,
        ]
    };
    romper(&prueba, "bitacora").await;
    for respuesta in guarda().await {
        assert_eq!(respuesta.par(), NO_DISPONIBLE);
    }
    assert_eq!(prueba.foto(None).await, foto);
    reparar(&prueba, "bitacora").await;
    let [creado, corregido] = guarda().await;
    // Ni la versión quedó gastada.
    assert_eq!(
        creado.json(201),
        sin_deuda(2, "Sra. Carmen", Some("987654321"), 2)
    );
    assert_eq!(corregido.json(200)["version"], 3);
}

// --- CA-8 ---

/// Los cambios bajan por versión: crear, corregir y fiar mueven al cliente, y nada más lo mueve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_otro_celular_baja_la_deuda_nueva(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    // Ninguna venta es de antes que su bodega.
    prueba
        .sql("UPDATE bodegas SET creada_en = now() - interval '1 day'")
        .await;
    let vacia = pedir(&app, "GET", "/v1/clientes", Some(&otro), None).await;
    assert_eq!(vacia.par(), (200, r#"{"clientes":[],"hay_mas":false}"#));
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    prueba.cliente(BODEGA, 2, "Don Julio", None).await;
    let [carmen, julio] = [(1, "Sra. Carmen", 1), (2, "Don Julio", 2)]
        .map(|(n, nombre, version)| sin_deuda(n, nombre, None, version));
    let todos = vec![carmen.clone(), julio.clone()];
    assert_eq!(bajar(&app, &otro, 0).await, (todos, false));
    assert_eq!(bajar(&app, &otro, 1).await, (vec![julio], false));
    assert_eq!(bajar(&app, &otro, 2).await, (vec![], false));
    assert_eq!(bajar(&app, &otro, i64::MAX).await, (vec![], false));

    let sol = un_sol(1);
    let hora = &sol["hora"];
    let fiada = vender(&app, &token, 1, sol.clone()).await.json(201);
    let deudora = debe(&carmen, 100, hora, 3);
    assert_eq!(fiada["cliente"], deudora);
    assert_eq!(bajar(&app, &otro, 2).await, (vec![deudora], false));
    // Repetirla no hace bajar nada.
    vender(&app, &token, 1, sol).await.json(200);
    assert_eq!(bajar(&app, &otro, 3).await, (vec![], false));
    let corregido = corregir_cliente(&app, &token, 1, datos_de_cliente("Carmen", None), 1).await;
    let corregido = corregido.json(200);
    assert_eq!(bajar(&app, &otro, 3).await, (vec![corregido], false));
    // Una venta que no es fiada no mueve a nadie.
    let con_yape = venta(&[otro_monto(100)], yape(), 100);
    vender(&app, &token, 2, con_yape).await.json(201);
    assert_eq!(bajar(&app, &otro, 4).await, (vec![], false));
}

/// 450 clientes, con un empate que cruza el final de la primera página, mientras otro celular crea y
/// fía entre página y página: no se pierde ni se repite ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_de_200_en_200_mientras_otro_escribe(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    let otro = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    // Del 191 al 220 comparten versión. El identificador va al revés: no decide el orden.
    prueba
        .sql(&format!(
            "INSERT INTO clientes (bodega_id, id, nombre, version)
             SELECT '{BODEGA}', ('c11e27e0-0000-4000-8000-' || lpad((1000 - n)::text, 12, '0'))::uuid,
                    'Cliente ' || n, CASE WHEN n BETWEEN 191 AND 220 THEN 191 ELSE n END
               FROM generate_series(1, 450) n;
             UPDATE bodegas SET version = 450 WHERE id = '{BODEGA}'"
        ))
        .await;
    let (primera, mas) = bajar(&app, &token, 0).await;
    assert_eq!((primera.len(), mas), (220, true));
    let (justa, mas) = bajar(&app, &token, 250).await;
    assert_eq!((justa.len(), mas), (200, true), "de la 251 a la 450");
    let (resto, mas) = bajar(&app, &token, 251).await;
    assert_eq!((resto.len(), mas), (199, false));

    let (mut desde, mut paginas, mut v) = (0, 0, 0);
    let mut copias: BTreeMap<String, Value> = BTreeMap::new();
    let mut vistas = BTreeSet::new();
    loop {
        let (clientes, mas) = bajar(&app, &token, desde).await;
        assert!(clientes.is_sorted_by_key(version));
        for cliente in clientes {
            assert!(version(&cliente) > desde || desde == 0);
            let id = cliente["id"].as_str().unwrap().to_owned();
            let nueva = vistas.insert((id.clone(), version(&cliente)));
            assert!(nueva, "repetido: {cliente}");
            copias.insert(id, cliente);
        }
        desde = copias.values().map(version).max().unwrap_or(0);
        paginas += 1;
        if !mas {
            break;
        }
        // Entre las dos primeras páginas: a uno ya bajado y a otro que falta se les fía, y hay otro
        // nuevo.
        if paginas <= 2 {
            for n in [999, 551 + paginas] {
                v += 1;
                vender(&app, &otro, v, un_sol(n)).await.json(201);
            }
            crear_cliente(&app, &otro, 2_000 + paginas, carmen())
                .await
                .json(201);
        }
    }
    assert!(paginas >= 3, "{paginas}");
    assert_eq!(copias.len(), 452);
    let hay = prueba
        .filas("SELECT concat_ws('|', id, deuda, version) FROM clientes ORDER BY id")
        .await;
    let bajados: Vec<String> = copias
        .values()
        .map(|c| {
            format!(
                "{}|{}|{}",
                c["id"].as_str().unwrap(),
                c["deuda"],
                c["version"]
            )
        })
        .collect();
    assert_eq!(bajados, hay);
}

// --- CA-9 ---

async fn cuenta(app: &Router, token: &str, n: u32, despues_de: Option<&str>) -> Value {
    ver_cuenta(app, token, n, despues_de).await.json(200)
}

fn movimientos(pagina: &Value) -> &Vec<Value> {
    pagina["movimientos"].as_array().unwrap()
}

fn id_del_ultimo(pagina: &Value) -> &str {
    movimientos(pagina).last().unwrap()["id"].as_str().unwrap()
}

/// Los números de las ventas de una página, en su orden.
fn numeros(pagina: &Value) -> Vec<u32> {
    let de = |m: &Value| m["venta_id"].as_str().unwrap()[24..].parse().unwrap();
    movimientos(pagina).iter().map(de).collect()
}

/// Lo que dice una cuenta de uno, dos y ningún movimiento, y de quién no está.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_la_cuenta_dice_sus_movimientos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba
        .cliente(BODEGA, 1, "Sra. Carmen", Some("987654321"))
        .await;
    prueba.cliente(BODEGA, 2, "Don Julio", None).await;
    let carmen = sin_deuda(1, "Sra. Carmen", Some("987654321"), 1);
    assert_eq!(
        cuenta(&app, &token, 1, None).await,
        json!({ "cliente": carmen, "movimientos": [], "hay_mas": false })
    );
    let hora = reloj() - 60_000;
    // El segundo es más antiguo: va después, y la última vez no baja.
    prueba.fiado(BODEGA, 1, 1, 1_250, hora).await;
    prueba.fiado(BODEGA, 1, 2, 850, hora - 172_800_000).await;
    prueba.fiado(BODEGA, 2, 3, 300, hora + 1).await;
    let fila = |v: u32, cambio: i64, hora: i64| {
        json!({
            "id": movimiento_id(v), "tipo": "fiado", "hora": hora, "cambio": cambio,
            "venta_id": venta_id(v), "medio": null, "redondeo": 0, "anulado": null,
        })
    };
    let entera = json!({
        "cliente": debe(&carmen, 2_100, &json!(hora), 4),
        "movimientos": [fila(1, 1_250, hora), fila(2, 850, hora - 172_800_000)],
        "hay_mas": false,
    });
    assert_eq!(cuenta(&app, &token, 1, None).await, entera);
    // Otro parámetro no hace nada.
    let ruta = format!("{}/cuenta?orden=cambio&limite=1", ruta_cliente(1));
    let con_otro = pedir(&app, "GET", &ruta, Some(&token), None).await;
    assert_eq!(con_otro.json(200), entera);
    let sigue = cuenta(&app, &token, 1, Some(&movimiento_id(1))).await;
    assert_eq!(movimientos(&sigue), &[fila(2, 850, hora - 172_800_000)]);
    let nada = cuenta(&app, &token, 1, Some(&movimiento_id(2))).await;
    assert_eq!(nada["movimientos"], json!([]));
    assert_eq!(nada["hay_mas"], false);
    assert_eq!(nada["cliente"], entera["cliente"]);

    // Un cliente que no está o es ajeno, y un `despues_de` de otra cuenta, de otra bodega, que no
    // existe o que es de la venta: todos iguales.
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    prueba.cliente(OTRA_BODEGA, 5, "Doña Rosa", None).await;
    prueba.fiado(OTRA_BODEGA, 5, 50, 700, hora).await;
    for (n, despues_de) in [
        (9, None),
        (5, None),
        (5, Some(movimiento_id(50))),
        (9, Some(movimiento_id(1))),
        (1, Some(movimiento_id(3))),
        (1, Some(movimiento_id(50))),
        (1, Some(movimiento_id(9))),
        (1, Some(venta_id(1))),
        (1, Some(cliente_id(1))),
    ] {
        let respuesta = ver_cuenta(&app, &token, n, despues_de.as_deref()).await;
        assert_eq!(respuesta.par(), CLIENTE_NO_EXISTE, "{n} {despues_de:?}");
    }
}

/// 120 movimientos, 10 en el mismo instante a los dos lados del borde de la primera página: 50, 50 y
/// 20, cada uno una vez, aunque entre página y página lleguen ventas atrasadas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_ciento_veinte_en_tres_paginas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba
        .sql("UPDATE bodegas SET creada_en = now() - interval '90 days'")
        .await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    prueba.cliente(BODEGA, 2, "Don Julio", None).await;
    let ayer = reloj() - 86_400_000;
    // La `v` va un minuto después de la `v - 1`, menos de la 66 a la 75, que van juntas: en la cuenta
    // son de la 46 a la 55, y entre ellas manda el identificador.
    let hora = |v: u32| ayer + 60_000 * i64::from(if (66..=75).contains(&v) { 66 } else { v });
    // Llegan salteadas: 7 no divide a 121, así que pasa una vez por cada una. Cada una, por su número
    // de céntimos: suman 7 260.
    for k in 1..=120 {
        let v = k * 7 % 121;
        prueba.fiado(BODEGA, 1, v, i64::from(v), hora(v)).await;
    }
    // Lo de otra persona en los mismos instantes no se mezcla.
    for v in [201, 202] {
        prueba.fiado(BODEGA, 2, v, 100, hora(70)).await;
    }
    let paginas = async || {
        let mut paginas = vec![cuenta(&app, &token, 1, None).await];
        while paginas.last().unwrap()["hay_mas"] == true {
            let ultima = id_del_ultimo(paginas.last().unwrap()).to_owned();
            paginas.push(cuenta(&app, &token, 1, Some(&ultima)).await);
            assert!(paginas.len() <= 10, "no termina");
        }
        paginas
    };
    let vistas = paginas().await;
    let cuantos: Vec<usize> = vistas.iter().map(|p| movimientos(p).len()).collect();
    assert_eq!(cuantos, [50, 50, 20]);
    let vistos: Vec<u32> = vistas.iter().flat_map(numeros).collect();
    assert_eq!(vistos, (1..=120).rev().collect::<Vec<_>>());
    for pagina in &vistas {
        assert_eq!(pagina["cliente"]["deuda"], 7_260);
        assert_eq!(pagina["cliente"]["ultima_vez"], hora(120));
        for (v, m) in numeros(pagina).into_iter().zip(movimientos(pagina)) {
            assert_eq!((&m["cambio"], &m["hora"]), (&json!(v), &json!(hora(v))));
        }
    }

    // Con la primera página en la mano entran por la ruta tres atrasadas: una más nueva que todas,
    // otra en el instante del empate y otra que toca más abajo.
    let atrasada = |hora: i64| con(un_sol(1), "hora", hora);
    for (v, cuando) in [
        (500, hora(120) + 1_000),
        (501, hora(66)),
        (502, hora(30) + 1_000),
    ] {
        let fiada = vender(&app, &token, v, atrasada(cuando)).await.json(201);
        assert_eq!(fiada["cliente"]["ultima_vez"], hora(120) + 1_000);
    }
    // De la 70 a la 1, como si nada, y la que tocaba, en su sitio. La 501 lleva el identificador que
    // le puso la base: puede caer antes o después de donde se iba.
    let mut siguen = Vec::new();
    let mut ultima = movimiento_id(71);
    loop {
        let pagina = cuenta(&app, &token, 1, Some(&ultima)).await;
        assert_eq!(pagina["cliente"]["deuda"], 7_560);
        siguen.extend(numeros(&pagina));
        if pagina["hay_mas"] == false {
            break;
        }
        ultima = id_del_ultimo(&pagina).to_owned();
    }
    let mut esperados: Vec<u32> = (1..=70).rev().collect();
    esperados.insert(40, 502);
    let sin_la_501: Vec<u32> = siguen.iter().copied().filter(|v| *v != 501).collect();
    assert_eq!(sin_la_501, esperados);
    assert!(siguen.len() <= 72);
    // Desde el principio están las 123, cada una una vez, por hora y luego por identificador.
    let vistas = paginas().await;
    let vistos: BTreeSet<u32> = vistas.iter().flat_map(numeros).collect();
    let orden: Vec<(i64, String)> = vistas
        .iter()
        .flat_map(movimientos)
        .map(|m| {
            let id = m["id"].as_str().unwrap().to_owned();
            (m["hora"].as_i64().unwrap(), id)
        })
        .collect();
    assert_eq!((vistos.len(), orden.len()), (123, 123));
    assert!(orden.is_sorted_by(|a, b| a > b), "{orden:?}");
    assert_eq!(numeros(&vistas[0])[0], 500);
}

/// Con 50 justos no falta otra página; con 51, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_borde_de_una_pagina(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = tienda(&prueba).await;
    prueba.cliente(BODEGA, 1, "Sra. Carmen", None).await;
    // Todos en el mismo instante: solo manda el identificador.
    let hora = reloj() - 60_000;
    for v in 1..=50 {
        prueba.fiado(BODEGA, 1, v, 100, hora).await;
    }
    let pagina = cuenta(&app, &token, 1, None).await;
    assert_eq!(numeros(&pagina), (1..=50).rev().collect::<Vec<_>>());
    assert_eq!(pagina["hay_mas"], false);
    prueba.fiado(BODEGA, 1, 51, 100, hora).await;
    let pagina = cuenta(&app, &token, 1, None).await;
    assert_eq!(numeros(&pagina), (2..=51).rev().collect::<Vec<_>>());
    assert_eq!(pagina["hay_mas"], true);
    let pagina = cuenta(&app, &token, 1, Some(&movimiento_id(2))).await;
    assert_eq!(numeros(&pagina), [1]);
    assert_eq!(pagina["hay_mas"], false);
}

// --- CA-13 ---

const NOMBRE: &str = "Zenobia Quispe Inventada";
const SU_CELULAR: &str = "987123654";
const OTRO_NOMBRE: &str = "Eustaquia Mamani Inventada";
const SU_OTRO_CELULAR: &str = "987123655";

/// Con el programa de verdad y un cliente reconocible: se provoca cada error de las rutas nuevas y de
/// vender, y ni su nombre ni su celular salen en un mensaje, en lo que escribe el servidor ni en la
/// bitácora. Los de la base traen la fila entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_un_nombre_no_sale_de_su_tabla(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (_, dueno) = tienda(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let clave = archivo_de_clave("p010-registro.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "p010-registro",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave)],
    );
    programa.esperar_que_escuche();
    let zenobia = datos_de_cliente(NOMBRE, Some(SU_CELULAR));
    let eustaquia = datos_de_cliente(OTRO_NOMBRE, Some(SU_OTRO_CELULAR));
    let editar = |cuerpo: &Value, edicion: i64| con(cuerpo.clone(), "edicion", edicion);
    let secretos = [
        "Zenobia",
        "Quispe",
        "Eustaquia",
        "Mamani",
        "987123",
        "987 123",
        "987-123",
        &dueno,
        &vendedor,
    ];
    let limpio = |donde: &str, texto: &str| {
        for secreto in secretos {
            assert!(!texto.contains(secreto), "{donde}: {secreto}: {texto}");
        }
    };
    let mut vistos = BTreeSet::new();
    let mut manda =
        |metodo: &str, ruta: &str, token: Option<&str>, cuerpo: Option<Value>, estado| {
            let respuesta = programa.pedir(metodo, ruta, token, cuerpo).json(estado);
            if estado >= 400 {
                // El cliente de un 409 va aparte: es para quien lo está guardando.
                let mut error = respuesta.clone();
                let cliente = error.as_object_mut().unwrap().remove("cliente");
                assert_eq!(
                    cliente.is_some(),
                    respuesta["codigo"]
                        .as_str()
                        .unwrap()
                        .starts_with("cliente_")
                        && estado == 409
                );
                limpio(&format!("{metodo} {ruta}"), &error.to_string());
                vistos.insert(estado);
            }
        };
    let (suya, del_dueno) = (ruta_cliente(1), ruta_cliente_dueno(1));
    let su_cuenta = format!("{suya}/cuenta");
    let (yo, el_vendedor) = (Some(dueno.as_str()), Some(vendedor.as_str()));

    manda("PUT", &suya, yo, Some(zenobia.clone()), 201);
    manda("PUT", &suya, yo, Some(zenobia.clone()), 200);
    manda("PUT", &ruta_venta(1), yo, Some(un_sol(1)), 201);
    // Una con otro total se anota en el registro: solo las dos cifras.
    let otro_total = con(un_sol(1), "total", 130);
    manda("PUT", &ruta_venta(2), yo, Some(otro_total), 201);

    // 400: un dato de más, el nombre donde no va, y en la dirección.
    manda(
        "PUT",
        &suya,
        yo,
        Some(con(zenobia.clone(), "deuda", 0)),
        400,
    );
    let en_numero = con(zenobia.clone(), "celular", 987_123_654);
    manda("PUT", &suya, yo, Some(en_numero), 400);
    manda("PUT", &del_dueno, yo, Some(zenobia.clone()), 400);
    manda(
        "GET",
        &format!("/v1/clientes?desde={SU_CELULAR}a"),
        yo,
        None,
        400,
    );
    manda(
        "GET",
        &format!("/v1/clientes/{SU_CELULAR}/cuenta"),
        yo,
        None,
        400,
    );
    manda(
        "GET",
        &format!("{su_cuenta}?despues_de=Zenobia"),
        yo,
        None,
        400,
    );
    let con_nombre = con(un_sol(1), "pago", con(fiado(1), "nombre", NOMBRE));
    manda("PUT", &ruta_venta(3), yo, Some(con_nombre), 400);
    let por_celular = con(un_sol(1), "pago", con(fiado(1), "cliente_id", SU_CELULAR));
    manda("PUT", &ruta_venta(3), yo, Some(por_celular), 400);
    // 401, 403 y 404.
    manda("PUT", &suya, None, Some(zenobia.clone()), 401);
    manda("PUT", &del_dueno, None, Some(editar(&zenobia, 1)), 401);
    manda("GET", "/v1/clientes", None, None, 401);
    manda("GET", &su_cuenta, None, None, 401);
    manda("PUT", &ruta_venta(3), None, Some(un_sol(1)), 401);
    manda(
        "PUT",
        &del_dueno,
        el_vendedor,
        Some(editar(&eustaquia, 1)),
        403,
    );
    let nadie = ruta_cliente_dueno(9);
    manda("PUT", &nadie, yo, Some(editar(&eustaquia, 1)), 404);
    manda("GET", &format!("{}/cuenta", ruta_cliente(9)), yo, None, 404);
    manda(
        "GET",
        &format!("{su_cuenta}?despues_de={}", id(9)),
        yo,
        None,
        404,
    );
    manda("PUT", &ruta_venta(3), yo, Some(un_sol(9)), 404);
    // 409: los dos de guardar, repetir con otros datos y anular la que ya anuló otro.
    manda("PUT", &suya, yo, Some(eustaquia.clone()), 409);
    manda("PUT", &del_dueno, yo, Some(editar(&eustaquia, 7)), 409);
    let otra = venta(&[otro_monto(150)], fiado(1), 150);
    manda("PUT", &ruta_venta(1), yo, Some(otra), 409);
    let anula = Some(json!({ "hora": reloj() }));
    manda("PUT", &ruta_anulacion(1), yo, anula.clone(), 201);
    manda("PUT", &ruta_anulacion(1), el_vendedor, anula, 409);
    // 422: lo malo es una cosa y lo otro va bien escrito.
    let mal_celular = con(zenobia.clone(), "celular", "98712365");
    manda("PUT", &suya, yo, Some(mal_celular.clone()), 422);
    manda("PUT", &del_dueno, yo, Some(editar(&mal_celular, 1)), 422);
    let largo = con(zenobia.clone(), "nombre", NOMBRE.repeat(2));
    manda("PUT", &suya, yo, Some(largo), 422);
    manda(
        "PUT",
        &ruta_venta(3),
        yo,
        Some(con(un_sol(1), "lineas", json!([]))),
        422,
    );

    // 503: la base rechaza la fila con un error que la trae entera.
    let antes = programa.registro();
    romper(&prueba, "clientes").await;
    manda("PUT", &ruta_cliente(2), yo, Some(eustaquia.clone()), 503);
    reparar(&prueba, "clientes").await;
    romper_cambios(&prueba, "clientes").await;
    manda("PUT", &del_dueno, yo, Some(editar(&eustaquia, 1)), 503);
    // Al vender, la fila del cliente la cambia el libro.
    manda("PUT", &ruta_venta(3), yo, Some(un_sol(1)), 503);
    reparar(&prueba, "clientes").await;
    romper(&prueba, "movimientos_cuenta").await;
    manda("PUT", &ruta_venta(3), yo, Some(un_sol(1)), 503);
    reparar(&prueba, "movimientos_cuenta").await;
    // Un nombre que no cabe en la columna: PostgreSQL lo repite en su mensaje.
    prueba
        .sql("ALTER TABLE clientes ADD CONSTRAINT corto CHECK (nombre <> 'Eustaquia Mamani Inventada')")
        .await;
    manda("PUT", &ruta_cliente(2), yo, Some(eustaquia.clone()), 503);
    manda("PUT", &del_dueno, yo, Some(editar(&eustaquia, 1)), 503);
    // Leer: sin permiso.
    prueba.sql("REVOKE SELECT ON clientes FROM mb_tienda").await;
    manda("GET", "/v1/clientes", yo, None, 503);
    manda("GET", &su_cuenta, yo, None, 503);
    prueba.sql("GRANT SELECT ON clientes TO mb_tienda").await;
    assert!(
        programa.registro().len() > antes.len(),
        "los 503 no quedaron registrados"
    );

    // Corregirlo sí sale bien, y tampoco se anota qué decía.
    manda("PUT", &del_dueno, yo, Some(editar(&zenobia, 1)), 200);
    let con_otro = con(zenobia, "celular", SU_OTRO_CELULAR);
    manda("PUT", &del_dueno, yo, Some(editar(&con_otro, 1)), 200);
    manda("GET", &su_cuenta, yo, None, 200);
    assert_eq!(vistos, BTreeSet::from([400, 401, 403, 404, 409, 422, 503]));

    limpio("el registro", &programa.registro());
    for fila in prueba.foto(None).await {
        if fila.starts_with("clientes (") {
            assert!(fila.contains(SU_OTRO_CELULAR), "{fila}");
            continue;
        }
        // El token no está en ninguna fila: solo su huella.
        limpio("la base", &fila);
    }
    let anotado = prueba.anotado(0).await;
    assert_eq!(
        anotado,
        [
            format!("cliente_creado|{CELULAR}|01|-|-"),
            format!("cliente_corregido|{CELULAR}|01|-|-"),
        ]
    );
    assert_eq!(prueba.deudas().await, ["01|100|5|2"]);
}

// --- CA-14 ---

/// El vendedor crea y ve lo mismo que el dueño, y ninguno sabe quién anotó qué.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_vendedor_ve_lo_mismo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = tienda(&prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    let mut secretos = prueba.filas("SELECT id::text FROM usuarios").await;
    secretos.extend(
        [
            CELULAR,
            VENDEDOR,
            DISPOSITIVO,
            OTRO_DISPOSITIVO,
            "usuario",
            "vendedor",
            "dueno",
            "marcas",
            "costo",
        ]
        .map(str::to_owned),
    );
    for (n, (crea, mira)) in (1..).zip([(&vendedor, &dueno), (&dueno, &vendedor)]) {
        let creado = crear_cliente(&app, crea, n, datos_de_cliente("Ana", None)).await;
        creado.json(201);
        let fiada = vender(&app, crea, n, un_sol(n)).await;
        assert_eq!(fiada.json(201)["cliente"]["deuda"], 100);
        let de = async |token: &str| {
            [
                pedir(&app, "GET", "/v1/clientes", Some(token), None).await,
                listar_clientes(&app, token, 1).await,
                ver_cuenta(&app, token, n, None).await,
                ver_venta(&app, token, n).await,
            ]
        };
        for (suya, ajena) in de(crea).await.iter().zip(&de(mira).await) {
            suya.json(200);
            assert_eq!(suya.texto, ajena.texto);
            for secreto in &secretos {
                assert!(!suya.texto.contains(secreto), "{secreto}: {}", suya.texto);
            }
        }
    }
    assert_eq!(
        prueba.cuentas_de_clientes().await,
        [
            format!("01|fiado|01|100|2|{VENDEDOR}"),
            format!("02|fiado|02|100|4|{CELULAR}"),
        ]
    );
    assert_ne!(prueba.anotado(0).await, NADA);
}
