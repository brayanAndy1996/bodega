//! Ataques a pagar y anular por la ruta (spec 011): dos bodegas con los mismos identificadores que fían,
//! pagan y anulan a la vez, con ventas atrasadas entre medio, contra una segunda cuenta que lee solo el
//! libro; la hora contra la versión al decidir qué redondeo se quita; las páginas de una cuenta que cambia
//! mientras se leen; números en el borde; identificadores escritos de otra forma; y quien pierde su
//! puesto con pagos en la fila.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_VENDEDOR: &str = "900480320";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const MINUTO: i64 = 60_000;
const DIA: i64 = 86_400_000;
const CARMEN: u32 = 1;
const LUCIA: u32 = 2;
const JULIO: u32 = 3;

/// Dos productos a S/ 1.00 y tres clientes sin deuda, en una bodega de hace 90 días.
async fn sembrar(prueba: &Prueba, bodega: &str) {
    for n in [1, 2] {
        let (codigo, nombre) = (format!("24138600{n:05}"), format!("Producto {n}"));
        prueba
            .producto(bodega, &id(n), &codigo, &nombre, "unidad", 100)
            .await;
    }
    for (n, nombre) in [
        (CARMEN, "Sra. Carmen"),
        (LUCIA, "Lucía del 302"),
        (JULIO, "Don Julio"),
    ] {
        prueba.cliente(bodega, n, nombre, None).await;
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

/// `total` sin producto, fiado a ese cliente a esa hora.
fn anotado_a(n: u32, total: i64, hora: i64) -> Value {
    con(venta(&[otro_monto(total)], fiado(n), total), "hora", hora)
}

async fn deuda(app: &Router, token: &str, n: u32) -> i64 {
    let cuenta = ver_cuenta(app, token, n, None).await.json(200);
    cuenta["cliente"]["deuda"].as_i64().unwrap()
}

// --- Todo a la vez, contra una segunda cuenta ---

/// Azar que se repite: el mismo en cada corrida.
struct Azar(u64);

impl Azar {
    fn hasta(&mut self, tope: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % tope
    }

    fn monto(&mut self, tope: usize) -> i64 {
        i64::try_from(self.hasta(tope)).unwrap()
    }
}

/// Los números de las ventas y los pagos que alguien ya mandó en una bodega: cualquiera los anula o los
/// repite.
#[derive(Default)]
struct Mandado {
    ventas: Vec<u32>,
    pagos: Vec<(u32, u32, i64, &'static str)>,
}

/// Lo que contestó un pedido que cambió algo: `versión → (cliente, deuda)`.
type Dicho = Vec<(i64, String, i64)>;

/// Un celular que fía, paga y anula sin parar lo suyo y lo de los demás. La mitad de los pedidos van dos
/// veces a la vez, a dos servidores.
async fn celular(
    servidores: [Router; 2],
    (token, es_dueno, quien): (String, bool, u32),
    todos: Arc<Mutex<Mandado>>,
) -> Dicho {
    let mut azar = Azar(u64::from(quien) * 7_919 + 3);
    let mut dicho = Dicho::new();
    for vez in 0..30 {
        let app = &servidores[azar.hasta(2)];
        let clave = quien * 100 + vez;
        let n = 1 + u32::try_from(azar.hasta(3)).unwrap();
        let (ruta, cuerpo, valen): (String, Value, &[u16]) = match azar.hasta(12) {
            0..=3 => {
                // Los dos productos en cualquier orden, y de hace hasta tres días.
                let (uno, otro) = if azar.hasta(2) == 0 { (1, 2) } else { (2, 1) };
                let suelto = 1 + azar.monto(997);
                let lineas = [linea(uno, 1, 100), linea(otro, 1, 100), otro_monto(suelto)];
                let hora = reloj() - azar.monto(4) * DIA - azar.monto(1_000);
                let cuerpo = con(venta(&lineas, fiado(n), 200 + suelto), "hora", hora);
                todos.lock().unwrap().ventas.push(clave);
                (ruta_venta(clave), cuerpo, &[200, 201])
            }
            4..=7 => {
                let debe = deuda(app, &token, n).await;
                let (monto, medio) = match azar.hasta(5) {
                    0 | 1 => (debe - debe % 10, "efectivo"),
                    2 => (debe, "yape_plin"),
                    3 => (debe - debe % 10 - 10, "efectivo"),
                    _ => (1 + azar.monto(1_000), "tarjeta"),
                };
                if monto <= 0 {
                    continue;
                }
                todos.lock().unwrap().pagos.push((n, clave, monto, medio));
                let cuerpo = datos_de_pago(monto, medio);
                (ruta_pago(n, clave), cuerpo, &[200, 201, 409])
            }
            8 | 9 => {
                let pago = {
                    let todos = todos.lock().unwrap();
                    let cual = azar.hasta(todos.pagos.len().max(1));
                    todos.pagos.get(cual).copied()
                };
                let Some((suyo, p, monto, medio)) = pago else {
                    continue;
                };
                match azar.hasta(4) {
                    // El mismo pago otra vez, o a nombre de otro.
                    0 => {
                        let cuerpo = datos_de_pago(monto, medio);
                        (ruta_pago(suyo, p), cuerpo, &[200, 201, 409])
                    }
                    1 => {
                        let cuerpo = datos_de_pago(monto, medio);
                        (ruta_pago(suyo % 3 + 1, p), cuerpo, &[200, 201, 409])
                    }
                    // Puede no haber entrado: 404.
                    _ if es_dueno => (ruta_anular_pago(p), json!({}), &[200, 201, 404]),
                    _ => (ruta_anular_pago(p), json!({}), &[403]),
                }
            }
            _ => {
                let v = {
                    let todos = todos.lock().unwrap();
                    let cual = azar.hasta(todos.ventas.len().max(1));
                    todos.ventas.get(cual).copied()
                };
                let Some(v) = v else { continue };
                let cuerpo = json!({ "hora": reloj() });
                (ruta_anulacion(v), cuerpo, &[200, 201, 404, 409])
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
        for r in [Some(una), otra].into_iter().flatten() {
            assert!(
                valen.contains(&r.estado),
                "{ruta} {cuerpo}: {} {}",
                r.estado,
                r.texto
            );
            if r.estado == 201 {
                let c = &r.json(201)["cliente"];
                let numero = |campo: &str| c[campo].as_i64().unwrap();
                let id = c["id"].as_str().unwrap().to_owned();
                dicho.push((numero("version"), id, numero("deuda")));
            }
        }
    }
    dicho
}

/// Otro celular que baja los clientes y mira las cuentas sin parar, hasta que `ya` lo diga. Cada cuenta
/// cuadra consigo misma, y la última vez nunca vuelve atrás. Da lo que tiene al final.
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
            let id = cliente["id"].as_str().unwrap().to_owned();
            if let Some(antes) = tengo.insert(id, cliente.clone()) {
                assert!(antes["ultima_vez"].as_i64() <= cliente["ultima_vez"].as_i64());
            }
        }
        for n in [CARMEN, LUCIA, JULIO] {
            let cuenta = ver_cuenta(&app, &token, n, None).await.json(200);
            let movimientos = cuenta["movimientos"].as_array().unwrap();
            assert_eq!(cuenta["hay_mas"], false, "ya no cabe en una página");
            let suma = suma_de_la_cuenta(movimientos);
            assert_eq!(cuenta["cliente"]["deuda"], suma, "{cuenta}");
            let ultima = movimientos.iter().map(|m| m["hora"].as_i64().unwrap());
            let dice = cuenta["cliente"]["ultima_vez"].as_i64();
            assert_eq!(dice, ultima.max(), "{cuenta}");
        }
        if ultima {
            return tengo;
        }
    }
}

/// Una fila que vale: su versión, lo que cambia, si es un fiado y de qué pago es, si redondea.
#[derive(Clone, Debug)]
struct Vale {
    version: i64,
    cambio: i64,
    fiado: bool,
    de_pago: Option<String>,
}

/// Lo que debía devolver anular `que`, según `valores.md`, «Qué redondeo se quita»: los identificadores.
fn lo_que_vuelve(valen: &BTreeMap<String, Vale>, que: &str) -> BTreeSet<String> {
    let lo_anulado = &valen[que];
    let mut en_orden: Vec<_> = valen.iter().collect();
    en_orden.sort_by_key(|(_, fila)| fila.version);
    let mut vuelve = BTreeSet::from([que.to_owned()]);
    // El suyo, y el del primer pago que dejó la cuenta en cero o menos desde ahí.
    let cierre = en_orden
        .iter()
        .map(|(_, fila)| fila.version)
        .filter(|version| *version >= lo_anulado.version)
        .find(|version| {
            let hasta = en_orden.iter().filter(|(_, f)| f.version <= *version);
            hasta.map(|(_, f)| f.cambio).sum::<i64>() <= 0
        });
    for (id, fila) in &en_orden {
        let suyo = fila.de_pago.as_deref() == Some(que);
        if suyo || (fila.de_pago.is_some() && Some(fila.version) == cierre) {
            vuelve.insert((*id).clone());
        }
    }
    // Lo perdonado nunca pasa de lo fiado: se quitan desde el último.
    loop {
        let quedan = || en_orden.iter().filter(|(id, _)| !vuelve.contains(*id));
        let fiados: i64 = quedan()
            .filter(|(_, f)| f.fiado)
            .map(|(_, f)| f.cambio)
            .sum();
        let redondeos: Vec<_> = quedan().filter(|(_, f)| f.de_pago.is_some()).collect();
        let perdonado: i64 = redondeos.iter().map(|(_, f)| -f.cambio).sum();
        if perdonado <= fiados {
            return vuelve;
        }
        let ultimo = redondeos.last().unwrap().0.clone();
        vuelve.insert(ultimo);
    }
}

/// Rehace las cuentas de una bodega desde su libro, versión por versión, con las reglas de `valores.md` y
/// nada del servidor. Da `versión → (cliente, deuda)`. Falla si un pago no cabía, si su redondeo no era
/// ese, si una anulación devolvió de más o de menos, o si alguien queda a favor de más de lo que pagó.
async fn rehacer(prueba: &Prueba, bodega: &str) -> BTreeMap<i64, (String, i64)> {
    let consulta = format!(
        "SELECT concat_ws('|', version, cliente_id, tipo, cambio, coalesce(medio, '-'), id,
                          coalesce(de_pago, anula)::text)
           FROM movimientos_cuenta WHERE bodega_id = '{bodega}' ORDER BY version, tipo, id"
    );
    let mut escrituras: BTreeMap<i64, Vec<Vec<String>>> = BTreeMap::new();
    for fila in prueba.filas(&consulta).await {
        let campos: Vec<String> = fila.split('|').map(str::to_owned).collect();
        let version = campos[0].parse().unwrap();
        escrituras.entry(version).or_default().push(campos);
    }
    let mut cuentas: BTreeMap<String, BTreeMap<String, Vale>> = BTreeMap::new();
    let mut van = BTreeMap::new();
    for (version, filas) in escrituras {
        let cliente = filas[0][1].clone();
        assert!(filas.iter().all(|f| f[1] == cliente), "{filas:?}");
        let valen = cuentas.entry(cliente.clone()).or_default();
        let debia: i64 = valen.values().map(|f| f.cambio).sum();
        let tipos: Vec<&str> = filas.iter().map(|f| f[2].as_str()).collect();
        let cambio = |n: usize| filas[n][3].parse::<i64>().unwrap();
        let vale = |n: usize| Vale {
            version,
            cambio: cambio(n),
            fiado: tipos[n] == "fiado",
            de_pago: (tipos[n] == "redondeo").then(|| filas[n][6].clone()),
        };
        match tipos.as_slice() {
            ["fiado"] => {
                valen.insert(filas[0][5].clone(), vale(0));
            }
            ["pago", redondeo @ ..] => {
                let monto = -cambio(0);
                assert!(0 < monto && monto <= debia, "{filas:?} debiendo {debia}");
                let en_efectivo = filas[0][4] == "efectivo";
                let perdona = match debia - monto {
                    resto @ 1..=9 if en_efectivo && monto % 10 == 0 => resto,
                    _ => 0,
                };
                let perdono = if redondeo.is_empty() { 0 } else { -cambio(1) };
                assert_eq!(perdono, perdona, "{filas:?} debiendo {debia}");
                for (n, fila) in filas.iter().enumerate() {
                    valen.insert(fila[5].clone(), vale(n));
                }
            }
            _ => {
                assert!(tipos.iter().all(|tipo| *tipo == "anulacion"), "{filas:?}");
                let vuelven: BTreeSet<String> = filas.iter().map(|f| f[6].clone()).collect();
                assert_eq!(vuelven.len(), filas.len(), "{filas:?}");
                // Lo anulado es lo único que no es un redondeo.
                let que = vuelven.iter().find(|id| valen[*id].de_pago.is_none());
                assert_eq!(vuelven, lo_que_vuelve(valen, que.unwrap()), "{filas:?}");
                valen.retain(|id, _| !vuelven.contains(id));
            }
        }
        let debe: i64 = valen.values().map(|f| f.cambio).sum();
        let pagado = valen.values().filter(|f| !f.fiado && f.de_pago.is_none());
        let pagado: i64 = pagado.map(|f| -f.cambio).sum();
        assert!(-debe <= pagado, "{cliente}: a favor {} de {pagado}", -debe);
        van.insert(version, (cliente, debe));
    }
    van
}

/// Cinco celulares de una bodega y tres de otra, que usan los mismos identificadores para todo, contra
/// dos servidores: fían atrasado, pagan una parte o todo, y anulan lo suyo y lo ajeno. Nadie se traba
/// (ningún 503), quien mira nunca ve una cuenta a medias, y cada pago, redondeo y anulación es el que
/// da la segunda cuenta en ese orden.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn dos_bodegas_fian_pagan_y_anulan_a_la_vez_y_todo_cuadra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_clientes(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(&prueba, OTRA_BODEGA).await;
    prueba.vendedor(OTRA_BODEGA, OTRO_VENDEDOR).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    let ajeno_vende = prueba.sesion(OTRO_VENDEDOR, OTRO_DISPOSITIVO, 4).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let ya = Arc::new(AtomicBool::new(false));
    let miran: Vec<_> = [&dueno, &ajeno]
        .map(|token| tokio::spawn(mirar(servidores[1].clone(), token.clone(), ya.clone())))
        .into();
    let mandado = [(), ()].map(|()| Arc::new(Mutex::new(Mandado::default())));
    let celulares: Vec<_> = [
        (0, &dueno, true, 1),
        (0, &dueno, true, 2),
        (0, &vendedor, false, 3),
        (0, &dueno, true, 4),
        (0, &vendedor, false, 5),
        (1, &ajeno, true, 1),
        (1, &ajeno, true, 2),
        (1, &ajeno_vende, false, 3),
    ]
    .into_iter()
    .map(|(bodega, token, es_dueno, quien)| {
        let quien = (token.clone(), es_dueno, quien);
        let pone = celular(servidores.clone(), quien, mandado[bodega].clone());
        (bodega, tokio::spawn(pone))
    })
    .collect();
    let mut dicho = [Dicho::new(), Dicho::new()];
    for (bodega, celular) in celulares {
        dicho[bodega].extend(celular.await.unwrap());
    }
    ya.store(true, Ordering::SeqCst);
    for (mira, token) in miran.into_iter().zip([&dueno, &ajeno]) {
        let tiene: BTreeSet<String> = mira.await.unwrap().values().map(Value::to_string).collect();
        let todos = listar_clientes(&servidores[0], token, 0).await.json(200);
        let todos = todos["clientes"].as_array().unwrap();
        assert_eq!(tiene, todos.iter().map(Value::to_string).collect());
    }
    for (bodega, dicho) in [BODEGA, OTRA_BODEGA].into_iter().zip(dicho) {
        let van = rehacer(&prueba, bodega).await;
        // Cada 201 cambió algo una vez, y dijo la deuda de su instante.
        assert_eq!(dicho.len(), van.len(), "{bodega}");
        assert!(dicho.len() > 40, "{bodega}: solo {}", dicho.len());
        for (version, cliente, debe) in dicho {
            assert_eq!(van[&version], (cliente, debe), "{bodega} {version}");
        }
    }
    // Hubo de todo. Cuántos redondeos volvieron cambia en cada corrida.
    let hubo = "SELECT concat_ws(' de ', a.tipo, b.tipo) FROM movimientos_cuenta a
                  LEFT JOIN movimientos_cuenta b ON b.bodega_id = a.bodega_id AND b.id = a.anula
                 WHERE b.tipo IS DISTINCT FROM 'redondeo' GROUP BY 1 ORDER BY 1";
    let de_todo = [
        "anulacion de fiado",
        "anulacion de pago",
        "fiado",
        "pago",
        "redondeo",
    ];
    assert_eq!(prueba.filas(hubo).await, de_todo);
}

// --- Las cuatro cosas en el mismo instante ---

/// Con una deuda ya cerrada con redondeo, llegan en el mismo instante anular el fiado, anular el pago,
/// un fiado atrasado de antes de los dos y un pago nuevo, que además se repiten. Doce personas: sea cual
/// sea el orden, cada una termina como dice la segunda cuenta, y nadie se traba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn anular_los_dos_mientras_llega_uno_atrasado_y_otro_pago(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    for n in 11..=22 {
        prueba.cliente(BODEGA, n, "Persona inventada", None).await;
        prueba.fiado(BODEGA, n, n * 10, 857, hora).await;
        let pagado = pagar(&app, &dueno, n, n * 10, 850, "efectivo").await;
        assert_eq!(pagado.json(201)["cliente"]["deuda"], 0);
    }
    for n in 11..=22 {
        let atrasado = anotado_a(n, 503, hora - DIA);
        let mut envios = vec![
            (
                &*vendedor,
                ruta_anulacion(n * 10),
                json!({ "hora": reloj() }),
            ),
            (&*dueno, ruta_anular_pago(n * 10), json!({})),
            (&*vendedor, ruta_venta(n * 10 + 1), atrasado),
            (
                &*dueno,
                ruta_pago(n, n * 10 + 1),
                datos_de_pago(500, "efectivo"),
            ),
        ];
        envios.rotate_left(n as usize % 4);
        let otra_vez: Vec<_> = envios.clone();
        envios.extend(otra_vez);
        for (r, (_, ruta, _)) in poner_a_la_vez(&prueba, &app, envios.clone())
            .await
            .iter()
            .zip(&envios)
        {
            assert!(matches!(r.estado, 200 | 201 | 409), "{ruta}: {}", r.texto);
        }
    }
    let van = rehacer(&prueba, BODEGA).await;
    // Anulados los dos, solo queda el atrasado, pagado o no: 5.03, 0.03 o 0.00.
    let finales: BTreeMap<String, i64> = van.into_values().collect();
    for (cliente, debe) in finales {
        assert!(matches!(debe, 503 | 3 | 0), "{cliente}: {debe}");
    }
}

// --- La hora contra la versión ---

/// El pago que cerró lo anulado se busca por el orden en que llegó, no por la hora: un fiado de hace tres
/// días que llegó tarde se cerró con el segundo pago, aunque por hora parezca del primero.
/// Fiado 8.57, pagó 8.50; llega uno de 3.03 de hace tres días, pagó 3.00.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_redondeo_que_se_quita_lo_dice_la_llegada_y_no_la_hora(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token, _) = con_clientes(&prueba).await;
    // Qué se anula, y cuánto queda cada vez.
    for (n, (anula, quedan)) in (CARMEN..).zip([
        // El atrasado quita el 0.03 del segundo; el otro, el 0.07 del primero.
        (["fiado 2", "fiado 1"], [-300, -1_150]),
        (["fiado 1", "fiado 2"], [-850, -1_150]),
        // Un pago vuelve con el suyo. El segundo todavía cierra, y conserva el suyo.
        (["pago 1", "pago 2"], [857, 1_160]),
    ]) {
        let [v, w] = [n * 10 + 1, n * 10 + 2];
        let hace = reloj() - MINUTO;
        for (v, monto, hora) in [(v, 857, hace), (w, 303, hace - 3 * DIA)] {
            vender(&app, &token, v, anotado_a(n, monto, hora))
                .await
                .json(201);
            let todo = monto - monto % 10;
            let pagado = pagar(&app, &token, n, v, todo, "efectivo").await.json(201);
            assert_eq!(pagado["cliente"]["deuda"], 0);
            assert_eq!(pagado["pago"]["redondeo"], monto - todo);
        }
        for (que, queda) in anula.into_iter().zip(quedan) {
            let numero = if que.ends_with('1') { v } else { w };
            let r = if que.starts_with("fiado") {
                anular(&app, &token, numero).await
            } else {
                anular_pago(&app, &token, numero).await
            };
            assert_eq!(r.json(201)["cliente"]["deuda"], queda, "{anula:?} {que}");
        }
        // La cuenta sigue por hora: el atrasado, abajo del todo.
        let cuenta = ver_cuenta(&app, &token, n, None).await.json(200);
        let ultimo = cuenta["movimientos"].as_array().unwrap().last().unwrap();
        assert_eq!(ultimo["venta_id"], venta_id(w));
    }
    rehacer(&prueba, BODEGA).await;
}

// --- Las páginas de una cuenta que cambia ---

/// 125 movimientos de la misma hora exacta. Entre una página y otra se anula el último que se leyó, que es
/// desde donde se sigue, y uno que falta leer; llega un fiado atrasado más viejo que todos y entra un
/// pago más nuevo. Cada uno sale una vez, y el que se anuló sin leer sale anulado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn las_paginas_no_repiten_ni_pierden_mientras_se_anula(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token, _) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    for v in 1..=63 {
        prueba.fiado(BODEGA, CARMEN, v, 107, hora).await;
        if v < 63 {
            let pago = (100, 7);
            prueba.pago(BODEGA, CARMEN, v, pago, "efectivo", hora).await;
        }
    }
    let mut vistos: Vec<Value> = Vec::new();
    let mut despues_de: Option<String> = None;
    for pagina in 1.. {
        let cuenta = ver_cuenta(&app, &token, CARMEN, despues_de.as_deref()).await;
        let cuenta = cuenta.json(200);
        let trae = cuenta["movimientos"].as_array().unwrap();
        assert!(!trae.is_empty(), "una página vacía");
        vistos.extend(trae.iter().cloned());
        let ultimo = trae.last().unwrap().clone();
        despues_de = Some(ultimo["id"].as_str().unwrap().to_owned());
        if cuenta["hay_mas"] == false {
            break;
        }
        // El último leído y, de los que faltan, el de identificador más bajo que siga valiendo.
        let falta = prueba
            .filas(&format!(
                "SELECT id::text FROM movimientos_cuenta m
                  WHERE tipo IN ('fiado', 'pago') AND id < '{}'
                    AND NOT EXISTS (SELECT FROM movimientos_cuenta a WHERE a.anula = m.id)
                  ORDER BY id LIMIT 1",
                despues_de.as_ref().unwrap()
            ))
            .await;
        for id in [despues_de.as_ref().unwrap(), &falta[0]] {
            let venta = format!(
                "SELECT venta_id::text FROM movimientos_cuenta WHERE id = '{id}' AND venta_id IS NOT NULL"
            );
            let ruta = match prueba.filas(&venta).await.pop() {
                Some(venta) => format!("/v1/ventas/{venta}/anulacion"),
                None => format!("/v1/dueno/pagos/{id}/anulacion"),
            };
            let cuerpo = if ruta.contains("dueno") {
                json!({})
            } else {
                json!({ "hora": reloj() })
            };
            poner(&app, &token, &ruta, cuerpo).await.json(201);
        }
        let viejo = anotado_a(CARMEN, 111, hora - i64::from(pagina) * DIA);
        vender(&app, &token, 200 + pagina, viejo).await.json(201);
        let r = pagar(&app, &token, CARMEN, 200 + pagina, 1, "yape_plin").await;
        r.json(201);
    }
    let ids: BTreeSet<&str> = vistos.iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), vistos.len(), "alguno salió dos veces");
    // Los 125 de antes y los dos atrasados; los pagos nuevos quedaron arriba, ya leído.
    assert_eq!(vistos.len(), 127);
    // El que se anuló antes de leerlo sale anulado, y vuelto a leer todo suma la deuda (al terminar).
    let anulados = vistos.iter().filter(|m| !m["anulado"].is_null()).count();
    assert!(anulados >= 1, "ninguno salió anulado");
}

// --- Números en el borde y pedidos raros ---

/// Un `PUT` con esos bytes, tal cual.
async fn crudo(app: &Router, token: &str, ruta: &str, cuerpo: impl Into<Body>) -> Respuesta {
    let pedido = Request::put(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(cuerpo.into())
        .unwrap();
    enviar(app, pedido).await
}

/// Montos en el borde de un entero, escritos de formas raras o dos veces: 400, 422 o 409, nunca 503 ni un
/// pago por otro monto. Y pagar de una vez la deuda más grande que se puede fiar, anular todo y seguir.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn los_montos_en_el_borde_no_restan_otra_cosa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token, _) = con_clientes(&prueba).await;
    prueba.fiado(BODEGA, CARMEN, 1, 2_000, reloj() - DIA).await;
    let foto = prueba.foto(None).await;
    let ruta = ruta_pago(CARMEN, 1);
    for (monto, estados) in [
        ("9223372036854775807", &[409][..]),
        ("9223372036854775800", &[409]),
        ("9007199254740993", &[409]),
        ("2147483648", &[409]),
        ("4294967306", &[409]),
        ("-9223372036854775808", &[422]),
        ("9223372036854775808", &[400]),
        ("18446744073709551626", &[400]),
        ("1e1", &[400]),
        ("10.0", &[400]),
        ("\"10\"", &[400]),
        ("+10", &[400]),
        ("010", &[400]),
        ("0x0a", &[400]),
        ("1٠", &[400]),
        ("null", &[400]),
        ("true", &[400]),
        ("[10]", &[400]),
        ("NaN", &[400]),
        // Dos veces el mismo dato: no se elige ninguno.
        ("10, \"monto\": 20", &[400]),
        ("10, \"medio\": \"tarjeta\"", &[400]),
        ("10, \"MEDIO\": \"tarjeta\"", &[400]),
    ] {
        let cuerpo = format!("{{\"medio\": \"yape_plin\", \"monto\": {monto}}}");
        let r = crudo(&app, &token, &ruta, cuerpo).await;
        assert!(
            estados.contains(&r.estado),
            "{monto}: {} {}",
            r.estado,
            r.texto
        );
        assert_eq!(prueba.foto(None).await, foto, "{monto}");
    }
    // El tope de una venta, tres veces, y se paga de una sola vez.
    let tope = 99_999_999;
    for v in 2..=4 {
        // Una línea no pasa de S/ 99 999.99.
        let mut lineas = vec![otro_monto(9_999_999); 10];
        lineas.push(otro_monto(9));
        let r = vender(&app, &token, v, venta(&lineas, fiado(CARMEN), tope)).await;
        assert_eq!(r.estado, 201, "{}", r.texto);
    }
    let todo = 2_000 + 3 * tope;
    let r = pagar(&app, &token, CARMEN, 2, todo - todo % 10, "efectivo").await;
    let r = r.json(201);
    assert_eq!(
        (&r["cliente"]["deuda"], &r["pago"]["redondeo"]),
        (&json!(0), &json!(7))
    );
    for (v, queda) in (1..=4).zip([-1_993, -1_993 - tope, -1_993 - 2 * tope, 7 - todo]) {
        let r = anular(&app, &token, v).await.json(201);
        assert_eq!(r["cliente"]["deuda"], queda, "{v}");
    }
    let r = anular_pago(&app, &token, 2).await.json(201);
    assert_eq!(r["cliente"]["deuda"], 0);
}

/// El mismo pago repetido con su identificador en mayúsculas, sin guiones o entre llaves es el mismo pago o
/// no se entiende: nunca otro. Lo mismo al anularlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_mismo_pago_escrito_de_otra_forma_no_resta_otra_vez(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token, _) = con_clientes(&prueba).await;
    prueba.fiado(BODEGA, CARMEN, 1, 2_000, reloj() - DIA).await;
    let entero = pagar(&app, &token, CARMEN, 1, 500, "efectivo").await;
    let entero = entero.json(201);
    let (cliente, pago) = (cliente_id(CARMEN), pago_id(1));
    let formas = |id: &str| {
        [
            id.to_uppercase(),
            id.replace('-', ""),
            format!("urn:uuid:{id}"),
            format!("%7B{id}%7D"),
        ]
    };
    let foto = prueba.foto(None).await;
    for (c, p) in formas(&cliente).into_iter().zip(formas(&pago)) {
        let ruta = format!("/v1/clientes/{c}/pagos/{p}");
        let r = poner(&app, &token, &ruta, datos_de_pago(500, "efectivo")).await;
        match r.estado {
            200 => assert_eq!(r.json(200), entero, "{ruta}"),
            _ => assert_eq!(r.par(), PEDIDO_INVALIDO, "{ruta}"),
        }
        assert_eq!(prueba.foto(None).await, foto, "{ruta}");
    }
    let mut anuladas = 0;
    for p in formas(&pago) {
        let ruta = format!("/v1/dueno/pagos/{p}/anulacion");
        let r = poner(&app, &token, &ruta, json!({})).await;
        match r.estado {
            201 => anuladas += 1,
            200 => assert_eq!(r.json(200)["cliente"]["deuda"], 2_000),
            _ => assert_eq!(r.par(), PEDIDO_INVALIDO, "{ruta}"),
        }
    }
    assert_eq!(anuladas, 1);
    assert_eq!(deuda(&app, &token, CARMEN).await, 2_000);
}

/// Un pago con el identificador de una venta, y una venta con el de un pago: cada uno es lo suyo, y anular uno
/// no toca al otro, aunque sean de dos personas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_pago_y_una_venta_con_el_mismo_identificador_no_se_confunden(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token, _) = con_clientes(&prueba).await;
    let hora = reloj() - MINUTO;
    for (n, v) in [(CARMEN, 1), (LUCIA, 2)] {
        vender(&app, &token, v, anotado_a(n, 1_003, hora))
            .await
            .json(201);
    }
    // Lucía paga con el número de la venta de Carmen; y a Carmen le fían con el número de su pago.
    let ruta = format!("{}/pagos/{}", ruta_cliente(LUCIA), venta_id(1));
    let r = poner(&app, &token, &ruta, datos_de_pago(1_000, "efectivo")).await;
    assert_eq!(r.json(201)["pago"]["redondeo"], 3);
    pagar(&app, &token, CARMEN, 3, 500, "efectivo")
        .await
        .json(201);
    let fiada = format!("/v1/ventas/{}", pago_id(3));
    let r = poner(&app, &token, &fiada, anotado_a(CARMEN, 200, hora)).await;
    assert_eq!(r.json(201)["cliente"]["deuda"], 703);
    let anula_venta = |id: &str| {
        (
            format!("/v1/ventas/{id}/anulacion"),
            json!({ "hora": hora }),
        )
    };
    let anula_pago = |id: &str| (format!("/v1/dueno/pagos/{id}/anulacion"), json!({}));
    for ((ruta, cuerpo), de, queda) in [
        (anula_venta(&venta_id(1)), CARMEN, -300),
        (anula_pago(&venta_id(1)), LUCIA, 1_003),
        (anula_pago(&pago_id(3)), CARMEN, 200),
        (anula_venta(&pago_id(3)), CARMEN, 0),
    ] {
        let otra = if de == CARMEN { LUCIA } else { CARMEN };
        let antes = deuda(&app, &token, otra).await;
        let r = poner(&app, &token, &ruta, cuerpo).await.json(201);
        assert_eq!(r["cliente"]["id"], cliente_id(de), "{ruta}");
        assert_eq!(r["cliente"]["deuda"], queda, "{ruta}");
        assert_eq!(deuda(&app, &token, otra).await, antes, "{ruta}");
    }
    // Una venta que no es un pago, como pago: no existe.
    let (ruta, cuerpo) = anula_pago(&venta_id(2));
    let r = poner(&app, &token, &ruta, cuerpo).await;
    assert_eq!(r.par(), PAGO_NO_EXISTE);
}

// --- Quien pierde su puesto ---

/// Al vendedor lo retiran y al dueño lo pasan a vendedor con pagos y anulaciones suyas esperando el candado,
/// en dos servidores. Lo que entra, entra entero y a su nombre; después, nada más. Que lo del dueño
/// que ya esperaba entre está decidido (005, para la 023).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn quien_pierde_su_puesto_con_pagos_en_la_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_clientes(&prueba).await;
    let hora = reloj() - DIA;
    prueba.fiado(BODEGA, CARMEN, 1, 857, hora).await;
    prueba.fiado(BODEGA, LUCIA, 2, 1_003, hora).await;
    pagar(&app, &dueno, LUCIA, 2, 1_000, "efectivo")
        .await
        .json(201);
    let otro_servidor = prueba.servidor(CLAVE);
    let candado = con_candado(&prueba).await;
    let paga = tokio::spawn({
        let (app, vendedor) = (app.clone(), vendedor.clone());
        async move { pagar(&app, &vendedor, CARMEN, 1, 850, "efectivo").await }
    });
    let mut esperan = vec![paga];
    assert!(detenidos(&prueba, 1, &esperan).await);
    esperan.push(tokio::spawn({
        let dueno = dueno.clone();
        async move { anular_pago(&otro_servidor, &dueno, 2).await }
    }));
    assert!(detenidos(&prueba, 2, &esperan).await);
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{VENDEDOR}';
             UPDATE usuarios SET rol = 'vendedor' WHERE celular = '{CELULAR}'"
        ))
        .await;
    candado.rollback().await.unwrap();
    let anula = esperan.pop().unwrap().await.unwrap();
    let pago = esperan.pop().unwrap().await.unwrap();
    let debe_carmen = match pago.estado {
        201 => 0,
        _ => {
            assert_eq!(pago.par(), SESION_CERRADA);
            857
        }
    };
    let debe_lucia = match anula.estado {
        201 => 1_003,
        _ => {
            assert_eq!(anula.par(), SOLO_DUENO);
            0
        }
    };
    let deudas = prueba
        .filas("SELECT deuda::text FROM clientes ORDER BY id")
        .await;
    assert_eq!(
        deudas[..2],
        [debe_carmen.to_string(), debe_lucia.to_string()]
    );

    let foto = prueba.foto(Some(BODEGA)).await;
    let sin_sesiones = |foto: Vec<String>| -> Vec<String> {
        let mut foto = foto;
        foto.retain(|fila| !fila.starts_with("sesiones"));
        foto
    };
    // El retirado no paga, no repite el suyo, no anula ni mira.
    let su_cuenta = format!("{}/cuenta", ruta_cliente(CARMEN));
    for (metodo, ruta, cuerpo) in [
        (
            "PUT",
            ruta_pago(CARMEN, 1),
            Some(datos_de_pago(850, "efectivo")),
        ),
        (
            "PUT",
            ruta_pago(CARMEN, 5),
            Some(datos_de_pago(10, "efectivo")),
        ),
        ("PUT", ruta_anulacion(1), Some(json!({ "hora": reloj() }))),
        ("PUT", ruta_anular_pago(1), Some(json!({}))),
        ("GET", su_cuenta, None),
    ] {
        let r = pedir(&app, metodo, &ruta, Some(&vendedor), cuerpo).await;
        assert_eq!(r.par(), SESION_CERRADA, "{metodo} {ruta}");
    }
    // Quien ya no es dueño no se entera de cuál existe, cuál se anuló ni cuál es de otro tipo.
    for id in [pago_id(1), pago_id(2), pago_id(9), movimiento_id(1)] {
        let ruta = format!("/v1/dueno/pagos/{id}/anulacion");
        let r = poner(&app, &dueno, &ruta, json!({})).await;
        assert_eq!(r.par(), SOLO_DUENO, "{ruta}");
    }
    let despues = sin_sesiones(prueba.foto(Some(BODEGA)).await);
    assert_eq!(despues, sin_sesiones(foto));
    // La comprobación del final entra como el dueño.
    prueba
        .sql(&format!(
            "UPDATE usuarios SET rol = 'dueno' WHERE celular = '{CELULAR}'"
        ))
        .await;
}
