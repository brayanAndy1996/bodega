//! Ataques a fiar por la ruta (spec 010): dos bodegas con los mismos identificadores vendiendo, fiando,
//! corrigiendo y anulando a la vez; una cuenta leída justo cuando cambia; una venta que diría dos
//! personas; una cola atrasada con todo cambiado en medio; quien pierde su puesto mientras espera; y
//! nombres puestos donde nadie los espera, con el registro del servidor al máximo.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const DIA: i64 = 86_400_000;
const CARMEN: u32 = 1;
const LUCIA: u32 = 2;
const JULIO: u32 = 3;

/// Dos productos a S/ 1.00 y tres clientes sin deuda, en una bodega de hace 90 días. Los
/// identificadores son los mismos en cualquier bodega.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for n in [1, 2] {
        let (codigo, nombre) = (format!("24138600{n:05}"), format!("Producto {n}"));
        prueba
            .producto(bodega, &id(n), &codigo, &nombre, "unidad", 100)
            .await;
    }
    for (n, nombre, celular) in [
        (CARMEN, "Sra. Carmen", Some("987654321")),
        (LUCIA, "Lucía del 302", None),
        (JULIO, "Don Julio", Some("912345678")),
    ] {
        prueba.cliente(bodega, n, nombre, celular).await;
    }
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '90 days' WHERE id = '{bodega}'"
        ))
        .await;
}

/// El servidor, el dueño y un vendedor.
async fn con_clientes(prueba: &Prueba) -> (Router, String, String) {
    let (app, dueno) = tienda(prueba).await;
    sembrar(prueba, BODEGA).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    (app, dueno, vendedor)
}

/// `total` sin producto, fiado a ese cliente.
fn anotado_a(n: u32, total: i64) -> Value {
    venta(&[otro_monto(total)], fiado(n), total)
}

/// Un `PUT` con esos bytes, tal cual.
async fn crudo(app: &Router, token: &str, ruta: &str, cuerpo: impl Into<Body>) -> Respuesta {
    let pedido = Request::put(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(cuerpo.into())
        .unwrap();
    enviar(app, pedido).await
}

// --- Todo a la vez ---

/// Azar que se repite: el mismo en cada corrida.
struct Azar(u64);

impl Azar {
    fn hasta(&mut self, tope: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        u32::try_from((self.0 >> 33) % u64::from(tope)).unwrap()
    }
}

/// `n` en la lista de clientes de ahora.
async fn cliente_ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar_clientes(app, token, 0).await.json(200);
    let clientes = lista["clientes"].as_array().unwrap();
    let suyo = clientes.iter().find(|c| c["id"] == cliente_id(n));
    suyo.unwrap().clone()
}

/// Un celular que fía, vende, anula, corrige y crea sin parar, con ventas atrasadas, relojes corridos y
/// totales errados. La mitad de lo que manda va dos veces a la vez, a dos servidores. Da el cliente
/// que contestó cada fiado al entrar, por venta.
async fn celular(
    servidores: [Router; 2],
    token: String,
    es_dueno: bool,
    quien: u32,
) -> Vec<(u32, Value)> {
    let mut azar = Azar(u64::from(quien) + 10);
    let mut entraron = Vec::new();
    let mut mias: Vec<(u32, u32, Value)> = Vec::new();
    for vez in 0..26 {
        let app = &servidores[azar.hasta(2) as usize];
        let clave = quien * 100 + vez;
        let n = 1 + azar.hasta(3);
        let que = azar.hasta(12);
        let (ruta, cuerpo, valen): (String, Value, &[u16]) = match que {
            0..=5 => {
                // Los productos en cualquier orden: dos ventas cruzadas los toman al revés.
                let (primero, segundo) = if azar.hasta(2) == 0 { (1, 2) } else { (2, 1) };
                let (cuantos, extra) = (i64::from(1 + azar.hasta(9)), i64::from(azar.hasta(97)));
                let lineas = [
                    linea(primero, cuantos, 100),
                    linea(segundo, 1, 100),
                    otro_monto(1 + extra),
                ];
                let errado = i64::from(azar.hasta(2));
                let cuerpo = venta(&lineas, fiado(n), cuantos * 100 + 101 + extra + errado);
                // De hace hasta tres días, y a veces con el reloj del celular dos años adelante.
                let corrido = if azar.hasta(4) == 0 { 730 * DIA } else { 0 };
                let atraso = i64::from(azar.hasta(4)) * DIA + i64::from(azar.hasta(1_000));
                let reloj = reloj() + corrido;
                let cuerpo = con(con(cuerpo, "reloj", reloj), "hora", reloj - atraso);
                mias.push((clave, n, cuerpo.clone()));
                (ruta_venta(clave), cuerpo, &[200, 201])
            }
            6 => {
                let pagada = venta(&[linea(2, 1, 100), linea(1, 1, 100)], yape(), 200);
                poner(app, &token, &ruta_venta(clave), pagada)
                    .await
                    .json(201);
                let anula = json!({ "hora": reloj() });
                (ruta_anulacion(clave), anula, &[200, 201, 409])
            }
            7 if !mias.is_empty() => {
                let (v, _, _) = &mias[azar.hasta(mias.len() as u32) as usize];
                (
                    ruta_anulacion(*v),
                    json!({ "hora": reloj() }),
                    &[200, 201, 409],
                )
            }
            // Una que ya entró, igual o a nombre de otro.
            8 if !mias.is_empty() => {
                let (v, a_quien, cuerpo) = &mias[azar.hasta(mias.len() as u32) as usize];
                let reloj = reloj();
                let atraso = cuerpo["reloj"].as_i64().unwrap() - cuerpo["hora"].as_i64().unwrap();
                let igual = con(cuerpo.clone(), "reloj", reloj.max(atraso));
                if azar.hasta(2) == 0 {
                    (ruta_venta(*v), igual, &[200])
                } else {
                    let otro = fiado(a_quien % 3 + 1);
                    (ruta_venta(*v), con(igual, "pago", otro), &[409])
                }
            }
            9 | 10 => {
                let edicion = cliente_ahora(app, &token, n).await["edicion"].clone();
                let nombre = format!("Persona {n} de {clave}");
                let cuerpo = con(datos_de_cliente(&nombre, None), "edicion", edicion);
                let valen: &[u16] = if es_dueno { &[200, 409] } else { &[403] };
                (ruta_cliente_dueno(n), cuerpo, valen)
            }
            _ => {
                let nuevo = 10 + azar.hasta(4);
                let cuerpo = datos_de_cliente(&format!("Nuevo de {quien}"), None);
                (ruta_cliente(nuevo), cuerpo, &[200, 201, 409])
            }
        };
        let doble = azar.hasta(2) == 0;
        let (una, otra) = tokio::join!(
            poner(&servidores[0], &token, &ruta, cuerpo.clone()),
            async {
                match doble {
                    true => Some(poner(&servidores[1], &token, &ruta, cuerpo.clone()).await),
                    false => None,
                }
            }
        );
        let respuestas: Vec<_> = [Some(una), otra].into_iter().flatten().collect();
        for r in &respuestas {
            assert!(
                valen.contains(&r.estado),
                "{ruta} {cuerpo}: {} {}",
                r.estado,
                r.texto
            );
        }
        if que <= 5 {
            let nuevas: Vec<_> = respuestas.iter().filter(|r| r.estado == 201).collect();
            assert_eq!(nuevas.len(), 1, "{ruta}");
            let cliente = nuevas[0].json(201)["cliente"].clone();
            assert_eq!(cliente["id"], cliente_id(n), "{ruta}");
            entraron.push((clave, cliente));
        }
    }
    entraron
}

/// Otro celular que baja los clientes y mira las cuentas sin parar, hasta que `ya` lo diga. Da lo que
/// tiene al final.
async fn mirar(app: Router, token: String, ya: Arc<AtomicBool>) -> BTreeMap<String, Value> {
    let mut tengo: BTreeMap<String, Value> = BTreeMap::new();
    let mut desde = 0;
    loop {
        let ultima = ya.load(Ordering::SeqCst);
        let lista = listar_clientes(&app, &token, desde).await.json(200);
        for cliente in lista["clientes"].as_array().unwrap() {
            let version = cliente["version"].as_i64().unwrap();
            assert!(version > desde, "{cliente} después de {desde}");
            desde = version;
            let nuevo = cliente.clone();
            if let Some(antes) = tengo.insert(cliente["id"].as_str().unwrap().to_owned(), nuevo) {
                // La deuda baja al anular un fiado; su última vez, nunca (spec 011).
                assert!(
                    antes["ultima_vez"].as_i64() <= cliente["ultima_vez"].as_i64(),
                    "la última vez volvió atrás: {antes} {cliente}"
                );
            }
        }
        for n in [CARMEN, LUCIA, JULIO] {
            cuenta_que_cuadra(&ver_cuenta(&app, &token, n, None).await.json(200));
        }
        if ultima {
            return tengo;
        }
    }
}

/// La deuda es la suma de sus movimientos, sin los anulados, y la última vez, la del primero, en la misma
/// respuesta. Solo sirve con una cuenta de una página.
#[track_caller]
fn cuenta_que_cuadra(cuenta: &Value) {
    let movimientos = cuenta["movimientos"].as_array().unwrap();
    assert_eq!(
        cuenta["hay_mas"], false,
        "la cuenta ya no cabe en una página"
    );
    let suma = suma_de_la_cuenta(movimientos);
    let ultima = movimientos.first().map_or(&Value::Null, |m| &m["hora"]);
    let cliente = &cuenta["cliente"];
    assert_eq!(
        (cliente["deuda"].as_i64(), &cliente["ultima_vez"]),
        (Some(suma), ultima),
        "una cuenta que no cuadra consigo misma: {cuenta}"
    );
}

/// Cinco celulares de una bodega y dos de otra, que usan los mismos identificadores para todo, contra
/// dos servidores. Nadie se traba (ningún 503), cada fiado contesta la deuda del instante en que
/// entró, y quien solo mira termina con lo mismo que quien baja todo de nuevo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn todo_a_la_vez_y_cada_fiado_dice_la_deuda_de_su_instante(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_clientes(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let ya = Arc::new(AtomicBool::new(false));
    let miran: Vec<_> = [&dueno, &ajeno]
        .map(|token| tokio::spawn(mirar(servidores[1].clone(), token.clone(), ya.clone())))
        .into();
    // Los de la otra bodega repiten los números de los primeros.
    let celulares: Vec<_> = [
        (BODEGA, &dueno, true, 1),
        (BODEGA, &dueno, true, 2),
        (BODEGA, &vendedor, false, 3),
        (BODEGA, &vendedor, false, 4),
        (BODEGA, &dueno, true, 5),
        (OTRA_BODEGA, &ajeno, true, 1),
        (OTRA_BODEGA, &ajeno, true, 2),
    ]
    .into_iter()
    .map(|(bodega, token, es_dueno, quien)| {
        let pone = celular(servidores.clone(), token.clone(), es_dueno, quien);
        (bodega, tokio::spawn(pone))
    })
    .collect();
    let mut contestado = Vec::new();
    for (bodega, celular) in celulares {
        for (v, c) in celular.await.unwrap() {
            contestado.push(format!(
                "{bodega}|{}|{}|{}|{}|{}",
                venta_id(v),
                c["id"].as_str().unwrap(),
                c["deuda"],
                c["ultima_vez"],
                c["version"]
            ));
        }
    }
    ya.store(true, Ordering::SeqCst);
    for (mira, token) in miran.into_iter().zip([&dueno, &ajeno]) {
        let tiene: Vec<Value> = mira.await.unwrap().into_values().collect();
        let mut todos = listar_clientes(&servidores[0], token, 0).await.json(200)["clientes"]
            .as_array()
            .unwrap()
            .clone();
        todos.sort_by_key(|c| c["id"].as_str().unwrap().to_owned());
        assert_eq!(tiene, todos);
    }
    assert!(contestado.len() > 60, "solo {}", contestado.len());
    contestado.sort();
    let guardado = prueba
        .filas(
            "SELECT concat_ws('|', v.bodega_id, v.id, v.cliente_id, sum(m.cambio),
                              floor(extract(epoch FROM max(m.hora)) * 1000)::bigint, v.version) COLLATE \"C\"
               FROM ventas v
               JOIN movimientos_cuenta m ON m.bodega_id = v.bodega_id
                    AND m.cliente_id = v.cliente_id AND m.version <= v.version
              WHERE v.medio = 'fiado'
              GROUP BY v.bodega_id, v.id
              ORDER BY 1",
        )
        .await;
    assert_eq!(contestado, guardado);
}

/// Mientras se lee una cuenta entra un fiado, justo entre una consulta y la otra. La respuesta es
/// entera la de antes, nunca una deuda de un momento con los movimientos de otro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_cuenta_leida_mientras_le_fian_cuadra_consigo_misma(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_clientes(&prueba).await;
    // De hace una hora: las copias, unos segundos después, no caen en el futuro.
    let primera = anotado_a(CARMEN, 500);
    let primera = con(primera, "hora", reloj() - 3_600_000);
    vender(&app, &dueno, 1, primera).await.json(201);
    let mut debe = 500;
    for (v, tabla) in (2..).zip(["movimientos_cuenta", "clientes"]) {
        let mut fuera = desde_fuera(&prueba).await;
        let traba = format!("LOCK TABLE {tabla} IN ACCESS EXCLUSIVE MODE");
        sqlx::raw_sql(AssertSqlSafe(traba))
            .execute(&mut *fuera)
            .await
            .unwrap();
        let lee = vec![tokio::spawn({
            let (app, dueno) = (app.clone(), dueno.clone());
            async move { ver_cuenta(&app, &dueno, CARMEN, None).await }
        })];
        assert!(detenidos(&prueba, 1, &lee).await, "no esperó a {tabla}");
        // Copia la primera con otro número: lo que dejaría otro celular.
        let otra = format!(
            "UPDATE bodegas SET version = version + 1 WHERE id = '{BODEGA}';
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, cliente_id,
                                 monto_exacto, redondeo, total, total_declarado, hora_celular,
                                 reloj_celular, hora, marcas, version)
             SELECT v.bodega_id, '{nueva}', v.usuario_id, v.dispositivo, v.medio, v.cliente_id,
                    v.monto_exacto, v.redondeo, v.total, v.total_declarado,
                    v.hora_celular + interval '1 second', v.reloj_celular + interval '1 second',
                    v.hora + interval '{v} seconds', v.marcas, b.version
               FROM ventas v JOIN bodegas b ON b.id = v.bodega_id WHERE v.id = '{primera}';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, '{nueva}', numero, nombre, modo, importe
               FROM venta_lineas WHERE venta_id = '{primera}';
             INSERT INTO movimientos_cuenta (bodega_id, cliente_id, tipo, venta_id, cambio, hora,
                                             version, usuario_id)
             SELECT bodega_id, cliente_id, 'fiado', id, total, hora, version, usuario_id
               FROM ventas WHERE id = '{nueva}'",
            nueva = venta_id(v),
            primera = venta_id(1),
        );
        sqlx::raw_sql(AssertSqlSafe(otra))
            .execute(&mut *fuera)
            .await
            .unwrap();
        fuera.commit().await.unwrap();
        for cuenta in lee {
            let cuenta = cuenta.await.unwrap().json(200);
            cuenta_que_cuadra(&cuenta);
            // Toda de la misma foto, que es de antes: si viera lo nuevo a partir de aquí, otro fiado
            // podría caer entre la deuda y sus movimientos.
            assert_eq!(cuenta["cliente"]["deuda"], debe, "{tabla}");
        }
        debe += 500;
        let despues = ver_cuenta(&app, &dueno, CARMEN, None).await.json(200);
        cuenta_que_cuadra(&despues);
        assert_eq!(despues["cliente"]["deuda"], debe);
    }
}

// --- A otra persona ---

/// Una venta que diría dos personas, o una de una forma que el contrato no tiene, no se le anota a
/// ninguna: 400. Escribir el mismo identificador de otra manera es la misma persona.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_venta_que_diria_dos_personas_no_se_anota(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_clientes(&prueba).await;
    let foto = prueba.foto(None).await;
    let (a, b) = (cliente_id(CARMEN), cliente_id(LUCIA));
    let ahora = reloj();
    let resto = format!(
        r#""lineas":[{{"modo":"otro","monto":500}}],"total":500,"hora":{ahora},"reloj":{ahora}"#
    );
    let de = |pago: &str| format!(r#"{{{resto},"pago":{pago}}}"#);
    let bien = de(&format!(r#"{{"medio":"fiado","cliente_id":"{a}"}}"#));
    let bytes = serde_json::to_string(&[0xc1_u8; 16]).unwrap();
    let mut pasaron = Vec::new();
    for cuerpo in [
        de(&format!(
            r#"{{"medio":"fiado","cliente_id":"{a}","cliente_id":"{b}"}}"#
        )),
        de(&format!(
            r#"{{"medio":"fiado","cliente_id":"{a}","cliente_id":"{a}"}}"#
        )),
        de(&format!(
            r#"{{"medio":"yape_plin","medio":"fiado","cliente_id":"{a}"}}"#
        )),
        de(&format!(
            r#"{{"medio":"fiado","cliente_id":"{a}","medio":"tarjeta"}}"#
        )),
        format!(
            r#"{{{resto},"pago":{{"medio":"yape_plin"}},"pago":{{"medio":"fiado","cliente_id":"{a}"}}}}"#
        ),
        // La clave, escrita con escapes, sigue siendo la misma.
        de(&format!(
            r#"{{"medio":"fiado","cliente_id":"{a}","cliente\u005fid":"{b}"}}"#
        )),
        de(&format!(
            r#"{{"medio":"fiado","cliente_id":"{a}","Cliente_id":"{b}"}}"#
        )),
        de(&format!(r#"{{"fiado":{{"cliente_id":"{a}"}}}}"#)),
        de(&format!(r#"{{"medio":"fiado","cliente_id":["{a}"]}}"#)),
        de(&format!(r#"{{"medio":"fiado","cliente_id":{bytes}}}"#)),
        de(&format!(r#"{{"medio":"fiado","cliente_id":"{a}\u0000"}}"#)),
        de(&format!(r#"{{"medio":"fiado","cliente_id":" {a}"}}"#)),
        de(&format!(
            r#"{{"medio":"fiado","cliente_id":"{a}","paga_con":null}}"#
        )),
        de(r#"{"medio":"tarjeta","cliente_id":null}"#),
        de(&format!(
            r#"{{"medio":"fiado","cliente_id":"{a}","bodega_id":"{OTRA_BODEGA}"}}"#
        )),
        format!("{bien}{bien}"),
        format!("[{bien}]"),
        format!("\u{feff}{bien}"),
    ] {
        let r = crudo(&app, &dueno, &ruta_venta(1), cuerpo.clone()).await;
        if r.par() != PEDIDO_INVALIDO {
            pasaron.push(format!("{} {cuerpo}", r.estado));
        }
    }
    // Lo mismo al guardar a una persona: el celular de una con el nombre de otra.
    for (ruta, cuerpo) in [
        (ruta_cliente(9), r#"["Ana","987654321"]"#),
        (ruta_cliente(9), r#"{"nombre":"Ana","nombre":"Rosa"}"#),
        (
            ruta_cliente(9),
            r#"{"nombre":"Ana","celular":"987654321","celular":null}"#,
        ),
        (ruta_cliente_dueno(CARMEN), r#"["Ana",null,1]"#),
        (
            ruta_cliente_dueno(CARMEN),
            r#"{"nombre":"Ana","edicion":1,"edicion":2}"#,
        ),
        (
            ruta_cliente_dueno(CARMEN),
            r#"{"nombre":"Ana","edicion":1.0}"#,
        ),
        (
            ruta_cliente_dueno(CARMEN),
            r#"{"nombre":"Ana \ud83d","edicion":1}"#,
        ),
    ] {
        let r = crudo(&app, &dueno, &ruta, cuerpo).await;
        if r.par() != PEDIDO_INVALIDO {
            pasaron.push(format!("{} {ruta} {cuerpo}", r.estado));
        }
    }
    assert_eq!(pasaron, Vec::<String>::new());
    assert_eq!(prueba.foto(None).await, foto);

    // El mismo identificador, como lo escriba otra app: una sola persona y una sola venta.
    crudo(&app, &dueno, &ruta_venta(1), bien).await.json(201);
    let mayusculas = de(&format!(
        r#"{{"cliente_id":"{}","medio":"fiado"}}"#,
        a.to_uppercase()
    ));
    let ruta = ruta_venta(1)
        .to_uppercase()
        .replace("/V1/VENTAS", "/v1/ventas");
    let r = crudo(&app, &dueno, &ruta, mayusculas).await;
    assert_eq!(r.json(200)["cliente"]["deuda"], 500);
    let ruta = format!("/v1/clientes/{}/cuenta", a.to_uppercase());
    let cuenta = pedir(&app, "GET", &ruta, Some(&dueno), None).await;
    assert_eq!(cuenta.json(200)["cliente"]["id"], a);
    // Y un identificador que existe, pero no es de un cliente, no es nadie.
    for ajeno in [id(1), venta_id(1), BODEGA.to_owned()] {
        let pago = json!({ "medio": "fiado", "cliente_id": ajeno });
        let r = vender(&app, &dueno, 2, con(anotado_a(CARMEN, 500), "pago", pago)).await;
        assert_eq!(r.par(), CLIENTE_NO_EXISTE);
        let r = ver_cuenta(&app, &dueno, CARMEN, Some(&ajeno)).await;
        assert_eq!(r.par(), CLIENTE_NO_EXISTE);
    }
}

/// Un pago en forma de lista vale igual que el objeto (`valores.md` de la 006): el mismo fiado escrito
/// de las dos formas es uno solo, en la cuenta de la misma persona, y a nombre de otra no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_fiado_en_forma_de_lista_es_el_mismo_fiado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_clientes(&prueba).await;
    let original = anotado_a(CARMEN, 500);
    let en_lista = |quien| {
        let pago = json!(["fiado", cliente_id(quien)]);
        con(original.clone(), "pago", pago)
    };
    let guardado = vender(&app, &dueno, 1, en_lista(CARMEN)).await.json(201);
    assert_eq!(guardado["cliente"]["deuda"], 500);
    let repetido = vender(&app, &dueno, 1, original.clone()).await;
    assert_eq!(repetido.json(200)["cliente"], guardado["cliente"]);
    let de_otra = vender(&app, &dueno, 1, en_lista(LUCIA)).await;
    assert_eq!(de_otra.estado, 409);
    let cuenta = ver_cuenta(&app, &dueno, LUCIA, None).await.json(200);
    assert_eq!(cuenta["cliente"]["deuda"], 0);
}

/// Una cola de tres días que llega cuando ya cambió todo: el dueño corrigió a las dos personas y les
/// cambió el nombre entre sí, subió el precio y cambió cómo se vende. Cada fiado entra a quien se le
/// fió, por lo que se le cobró. Repetida entera por otra persona, desde otro celular, y después de
/// más cambios, no mueve una sola deuda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_cola_atrasada_con_los_nombres_cambiados_entre_si(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_clientes(&prueba).await;
    // Carmen, S/ 3.00 y S/ 1.05; Lucía, S/ 2.00. El último dice otro total.
    let cola: Vec<Value> = [
        (CARMEN, vec![linea(1, 3, 100)], 300, 3),
        (LUCIA, vec![linea(2, 2, 100)], 200, 2),
        (CARMEN, vec![linea(1, 1, 100), otro_monto(5)], 100, 1),
    ]
    .into_iter()
    .map(|(quien, lineas, total, dias)| {
        let cuerpo = venta(&lineas, fiado(quien), total);
        let hora = reloj() - dias * DIA;
        con(cuerpo, "hora", hora)
    })
    .collect();
    let cambiar_nombres = async |edicion: i64, de_carmen: &str, de_lucia: &str| {
        for (n, nombre) in [(CARMEN, de_carmen), (LUCIA, de_lucia)] {
            corregir_cliente(&app, &dueno, n, datos_de_cliente(nombre, None), edicion)
                .await
                .json(200);
        }
    };
    vender(&app, &vendedor, 1, cola[0].clone()).await.json(201);
    cambiar_nombres(1, "Lucía del 302", "Sra. Carmen").await;
    let caro = json!({
        "codigo": null, "nombre": "Producto 1", "se_vende_por": "kilo", "precio": 900, "edicion": 1,
    });
    guardar(&app, &dueno, &id(1), caro).await.json(200);
    let segunda = vender(&app, &vendedor, 2, cola[1].clone()).await.json(201);
    let tercera = vender(&app, &vendedor, 3, cola[2].clone()).await.json(201);
    // Vale el identificador: a Lucía, que ahora se llama «Sra. Carmen», lo de Lucía.
    for (r, n, nombre, deuda) in [
        (&segunda, LUCIA, "Sra. Carmen", 200),
        (&tercera, CARMEN, "Lucía del 302", 405),
    ] {
        let cliente = &r["cliente"];
        let dice = (&cliente["id"], &cliente["nombre"], &cliente["deuda"]);
        assert_eq!(
            dice,
            (&json!(cliente_id(n)), &json!(nombre), &json!(deuda)),
            "{r}"
        );
    }
    cambiar_nombres(2, "Sra. Carmen", "Lucía del 302").await;

    let foto = prueba.foto(None).await;
    for (token, corrido) in [(&vendedor, 0), (&dueno, 0), (&vendedor, 730 * DIA)] {
        for (v, cuerpo) in (1..).zip(&cola) {
            // El reloj marca otra cosa en cada intento.
            let otra_vez = con(cuerpo.clone(), "reloj", reloj() + corrido);
            let r = vender(&app, token, v, otra_vez).await.json(200);
            let (n, deuda) = if v == 2 { (LUCIA, 200) } else { (CARMEN, 405) };
            assert_eq!(r["cliente"]["id"], cliente_id(n));
            assert_eq!(r["cliente"]["deuda"], deuda);
            // Casi igual no es igual: ni a otro, ni pagada, ni con otra hora de venta.
            let casi = [
                ("pago", fiado(if n == CARMEN { LUCIA } else { CARMEN })),
                ("pago", fiado(77)),
                ("pago", yape()),
                ("total", json!(999)),
                ("hora", json!(cuerpo["hora"].as_i64().unwrap() - 1)),
            ];
            for (campo, valor) in casi {
                let r = vender(&app, token, v, con(cuerpo.clone(), campo, valor)).await;
                assert_eq!(r.par(), VENTA_YA_GUARDADA, "{v} {campo}");
            }
        }
    }
    assert_eq!(prueba.foto(None).await, foto);
    let libro =
        "SELECT concat_ws('|', right(cliente_id::text, 1), right(venta_id::text, 1), cambio,
                                  (now() AT TIME ZONE 'America/Lima')::date
                                  - (hora AT TIME ZONE 'America/Lima')::date)
                   FROM movimientos_cuenta ORDER BY version";
    assert_eq!(
        prueba.filas(libro).await,
        ["1|1|300|3", "2|2|200|2", "1|3|105|1"]
    );
}

// --- Quien pierde su puesto ---

/// Al vendedor lo retiran con fiados esperando el candado: entran a su nombre, con su deuda, o dan 401
/// y no dejan nada. Al dueño le quitan el puesto con una corrección esperando: si entra, queda a su
/// nombre. Después, a ninguno le contestan un nombre ni una deuda.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn quien_pierde_su_puesto_con_fiados_en_la_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_clientes(&prueba).await;
    // Un segundo servidor: en uno solo, los de una bodega hacen fila fuera de la base.
    let otro_servidor = prueba.servidor(CLAVE);
    let candado = con_candado(&prueba).await;
    let mut esperan: Vec<_> = (1..=2)
        .map(|v| {
            let (app, vendedor) = (app.clone(), vendedor.clone());
            tokio::spawn(async move { vender(&app, &vendedor, v, anotado_a(CARMEN, 700)).await })
        })
        .collect();
    esperan.push(tokio::spawn({
        let dueno = dueno.clone();
        let datos = datos_de_cliente("Corregida", None);
        async move { corregir_cliente(&otro_servidor, &dueno, LUCIA, datos, 1).await }
    }));
    assert!(detenidos(&prueba, 2, &esperan).await);
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{VENDEDOR}';
             UPDATE usuarios SET rol = 'vendedor' WHERE celular = '{CELULAR}'"
        ))
        .await;
    candado.rollback().await.unwrap();
    let corrige = esperan.pop().unwrap().await.unwrap();
    assert!(matches!(corrige.estado, 200 | 403), "{}", corrige.texto);
    let mut debe = 0;
    for espera in esperan {
        let r = espera.await.unwrap();
        match r.estado {
            201 => debe += 700,
            _ => assert_eq!(r.par(), SESION_CERRADA),
        }
    }
    let deudas = prueba.deudas().await;
    assert!(deudas[0].starts_with(&format!("01|{debe}|")), "{deudas:?}");
    let cuentas = prueba.cuentas_de_clientes().await;
    assert!(cuentas.iter().all(|m| m.ends_with(VENDEDOR)), "{cuentas:?}");

    let foto = prueba.foto(None).await;
    let corregida = con(datos_de_cliente("Otra", None), "edicion", 1);
    let su_cuenta = format!("{}/cuenta", ruta_cliente(CARMEN));
    for (metodo, ruta, cuerpo) in [
        ("PUT", ruta_venta(1), Some(anotado_a(CARMEN, 700))),
        ("PUT", ruta_venta(5), Some(anotado_a(CARMEN, 700))),
        (
            "PUT",
            ruta_cliente(8),
            Some(datos_de_cliente("Nueva", None)),
        ),
        ("PUT", ruta_anulacion(1), Some(json!({ "hora": reloj() }))),
        ("PUT", ruta_cliente_dueno(LUCIA), Some(corregida.clone())),
        ("GET", "/v1/clientes".to_owned(), None),
        ("GET", su_cuenta, None),
    ] {
        let r = pedir(&app, metodo, &ruta, Some(&vendedor), cuerpo).await;
        assert_eq!(r.par(), SESION_CERRADA, "{metodo} {ruta}");
    }
    // Quien ya no es dueño no se entera de quién existe ni de en qué edición va.
    for n in [CARMEN, LUCIA, 9] {
        let ruta = ruta_cliente_dueno(n);
        let r = poner(&app, &dueno, &ruta, corregida.clone()).await;
        assert_eq!(r.par(), SOLO_DUENO, "{n}");
    }
    let sin_sesiones = |foto: Vec<String>| -> Vec<String> {
        foto.into_iter()
            .filter(|fila| !fila.starts_with("sesiones"))
            .collect()
    };
    assert_eq!(sin_sesiones(prueba.foto(None).await), sin_sesiones(foto));
}

// --- Nombres donde no van ---

/// Lo que contesta el programa a esos bytes, tal cual. Vacío si corta, o si no contesta en 1 segundo.
fn a_mano(puerto: u16, bytes: &[u8]) -> String {
    let mut conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, puerto)).unwrap();
    conexion
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    conexion.write_all(bytes).unwrap();
    let mut respuesta = Vec::new();
    // Si corta en seco, vale lo que alcanzó a decir.
    let _ = conexion.read_to_end(&mut respuesta);
    String::from_utf8_lossy(&respuesta).into_owned()
}

/// Con el registro del programa al máximo, y un nombre y un celular puestos donde nadie los espera: en
/// la dirección, en el método, en una cabecera, como sesión, en un cuerpo cortado, en uno que no
/// es texto, en uno enorme y en una espera que se agota. Nada los repite ni los escribe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ni_lo_mas_raro_escribe_un_nombre_en_el_registro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (_, dueno, _) = con_clientes(&prueba).await;
    let clave = archivo_de_clave("adversarial-fiar.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "adversarial-fiar",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave), ("RUST_LOG", "trace")],
    );
    programa.esperar_que_escuche();
    let zenobia = datos_de_cliente("Zenobia Quispe", Some("987123654"));
    programa
        .pedir("PUT", &ruta_cliente(7), Some(&dueno), Some(zenobia.clone()))
        .json(201);
    programa
        .pedir("PUT", &ruta_venta(1), Some(&dueno), Some(anotado_a(7, 500)))
        .json(201);

    let cabeza = |linea: &str, mas: &str| {
        format!(
            "{linea} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Authorization: Bearer {dueno}\r\n{mas}"
        )
    };
    let json = "Content-Type: application/json\r\n";
    let put = format!("PUT {}", ruta_cliente(8));
    let con_cuerpo = |largo: usize, cuerpo: &[u8]| {
        let mas = format!("{json}Content-Length: {largo}\r\n\r\n");
        [cabeza(&put, &mas).as_bytes(), cuerpo].concat()
    };
    let texto = zenobia.to_string();
    let enorme = format!(
        r#"{{"nombre":"Zenobia Quispe","celular":"987123654"{}}}"#,
        " ".repeat(200_000)
    );
    let mut raros: Vec<Vec<u8>> = [
        "GET /v1/clientes/Zenobia%20Quispe",
        "GET /v1/clientes/Zenobia%20Quispe/cuenta",
        "GET /v1/clientes?nombre=Zenobia&celular=987123654",
        "GET /v1/Zenobia/987123654",
        "GET /v1/clientes?desde=987123654Zenobia",
        "DELETE /v1/clientes/Zenobia",
        "ZENOBIA /v1/clientes",
        "OPTIONS /v1/clientes?q=Zenobia",
        "HEAD /v1/clientes?desde=0&q=Zenobia",
    ]
    .iter()
    .map(|linea| (cabeza(linea, "") + "\r\n").into_bytes())
    .collect();
    raros.extend([
        (cabeza("GET /v1/clientes", "X-Cliente: Zenobia Quispe 987123654\r\n") + "\r\n")
            .into_bytes(),
        b"GET /v1/clientes HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer Zenobia\r\n\r\n"
            .to_vec(),
        (cabeza(&put, "Zenobia Quispe\r\n") + "\r\n").into_bytes(),
        // Cortado a la mitad del nombre, con basura detrás, y sin decir qué es.
        con_cuerpo(texto.len(), &texto.as_bytes()[..texto.len() / 2]),
        con_cuerpo(texto.len() + 7, format!("{texto}Zenobia").as_bytes()),
        con_cuerpo(23, b"{\"nombre\":\"Zenobia\xff\xfe\"}  "),
        con_cuerpo(enorme.len(), enorme.as_bytes()),
        [
            cabeza(
                &put,
                &format!("Content-Type: text/plain\r\nContent-Length: {}\r\n\r\n", texto.len()),
            )
            .as_bytes(),
            texto.as_bytes(),
        ]
        .concat(),
    ]);
    let mut contestado = Vec::new();
    for raro in &raros {
        contestado.push(a_mano(programa.puerto, raro));
    }
    let callados = contestado.iter().filter(|r| !r.starts_with("HTTP/1.1 "));
    assert_eq!(
        callados.count(),
        1,
        "solo el cortado queda sin respuesta: {contestado:#?}"
    );
    // Una espera que se agota, en cada ruta que guarda.
    let candado = con_candado(&prueba).await;
    let eustaquia = datos_de_cliente("Eustaquia Mamani", Some("912888777"));
    for (ruta, cuerpo) in [
        (ruta_cliente(8), eustaquia.clone()),
        (ruta_cliente_dueno(7), con(eustaquia.clone(), "edicion", 1)),
        (ruta_venta(2), anotado_a(7, 500)),
    ] {
        let r = programa.pedir("PUT", &ruta, Some(&dueno), Some(cuerpo));
        assert_eq!(r.par(), NO_DISPONIBLE);
        contestado.push(r.texto);
    }
    candado.rollback().await.unwrap();
    // La base se queja de la fila: su mensaje la trae entera.
    prueba
        .sql(
            "CREATE UNIQUE INDEX uno_por_nombre ON clientes (bodega_id, nombre, celular);
             ALTER TABLE clientes ADD CONSTRAINT raro CHECK (celular <> '912888777')",
        )
        .await;
    for (ruta, cuerpo) in [
        (ruta_cliente(8), eustaquia.clone()),
        (ruta_cliente(8), zenobia.clone()),
        (ruta_cliente_dueno(7), con(eustaquia, "edicion", 1)),
        (ruta_cliente_dueno(CARMEN), con(zenobia, "edicion", 1)),
    ] {
        let r = programa.pedir("PUT", &ruta, Some(&dueno), Some(cuerpo));
        assert_eq!(r.par(), NO_DISPONIBLE);
        contestado.push(r.texto);
    }

    let registro = programa.registro();
    // Tres esperas agotadas y cuatro quejas de la base.
    let fallos = registro.lines().filter(|l| l.starts_with("Fallo:"));
    assert_eq!(fallos.count(), 7, "{registro}");
    let mut hallados = Vec::new();
    for secreto in [
        "enobia",
        "ENOBIA",
        "uispe",
        "987123654",
        "ustaquia",
        "amani",
        "912888777",
        &dueno,
    ] {
        for linea in registro.lines().filter(|l| l.contains(secreto)) {
            hallados.push(format!("registro, {secreto}: {:.300}", linea));
        }
        for r in contestado.iter().filter(|r| r.contains(secreto)) {
            // `GET /v1/clientes` sí dice los nombres: es la lista.
            if !r.contains(r#"{"clientes":["#) {
                hallados.push(format!("respuesta, {secreto}: {:.300}", r));
            }
        }
    }
    assert_eq!(hallados, Vec::<String>::new());
    assert_eq!(
        prueba.filas("SELECT count(*)::text FROM clientes").await,
        ["4"]
    );
}
