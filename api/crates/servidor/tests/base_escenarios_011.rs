//! Escenarios de la spec 011: cada uno junta varios criterios, como en una semana real de cobrar
//! fiados desde dos celulares, cada uno contra su propio servidor.
//!
//! Los montos esperados salen de un script aparte, escrito desde `contrato/valores.md`, y los datos
//! son inventados. Los fiados son de 2024 y los pagos, de cuando corre la prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use axum::Router;
use comun::{
    BODEGA, CELULAR, CLAVE, CLIENTE_NO_EXISTE, Choque, DISPOSITIVO, Fallo, Prueba, Respuesta,
    SOLO_DUENO, VENTA_YA_ANULADA, choque_de_cliente, cliente_id, fiado, id, linea, otro_monto,
    pedir, poner, por_monto, por_peso, reloj, ruta_anulacion, ruta_cliente, ruta_venta, venta_id,
    ver_cuenta,
};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const CELULAR_VENDEDOR: &str = "900480611";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000611";

// Las 00:00 en Lima de cada día, en milisegundos desde 1970.
const FEB_28: i64 = 1_709_096_400_000;
const FEB_29: i64 = 1_709_182_800_000;
const MAR_1: i64 = 1_709_269_200_000;
const HORA: i64 = 3_600_000;

const PAGO_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"pago_no_existe","mensaje":"Ese pago no está en tu bodega."}"#,
);
const DEBE_MENOS: Choque = (
    "pago_mayor_que_la_deuda",
    "Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.",
);
const PAGO_YA_GUARDADO: Choque = (
    "pago_ya_guardado",
    "El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro.",
);

const EFECTIVO: &str = "efectivo";
const YAPE: &str = "yape_plin";
const TARJETA: &str = "tarjeta";

fn pago_id(n: u32) -> String {
    format!("9a900011-0000-4000-8000-{n:012}")
}

/// Un celular con su sesión y el servidor al que le habla.
#[derive(Clone)]
struct Celular {
    app: Router,
    token: String,
}

/// Un movimiento de una cuenta: `(cambio, redondeo, si está anulado)`.
type Mov = (i64, i64, bool);

/// El celular del dueño y el del vendedor. La bodega existe desde el 1 de febrero de 2024.
async fn dos_celulares(prueba: &Prueba) -> (Celular, Celular) {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, CELULAR_VENDEDOR).await;
    prueba
        .sql("UPDATE bodegas SET creada_en = '2024-02-01T12:00:00-05'")
        .await;
    let dueno = Celular {
        app: prueba.servidor(CLAVE),
        token: prueba.sesion(CELULAR, DISPOSITIVO, 1).await,
    };
    let vendedor = Celular {
        app: prueba.servidor(CLAVE),
        token: prueba.sesion(CELULAR_VENDEDOR, OTRO_DISPOSITIVO, 2).await,
    };
    (dueno, vendedor)
}

fn deuda(respuesta: &Value) -> i64 {
    respuesta["cliente"]["deuda"].as_i64().unwrap()
}

impl Celular {
    async fn vende(&self, v: u32, c: u32, hora: i64, lineas: &[Value], total: i64) -> Respuesta {
        let cuerpo = json!({
            "lineas": lineas, "pago": fiado(c), "total": total, "hora": hora, "reloj": reloj(),
        });
        poner(&self.app, &self.token, &ruta_venta(v), cuerpo).await
    }

    /// Fía un «Otro monto» al cliente `c` y da lo que queda debiendo.
    async fn fia(&self, v: u32, c: u32, hora: i64, total: i64) -> i64 {
        let r = self.vende(v, c, hora, &[otro_monto(total)], total).await;
        let r = r.json(201);
        assert_eq!(r["cliente"]["id"], cliente_id(c));
        deuda(&r)
    }

    async fn pide_pagar(&self, p: u32, c: u32, monto: i64, medio: &str) -> Respuesta {
        let ruta = format!("{}/pagos/{}", ruta_cliente(c), pago_id(p));
        let cuerpo = json!({ "monto": monto, "medio": medio });
        poner(&self.app, &self.token, &ruta, cuerpo).await
    }

    /// Un pago que entra. Da su redondeo y lo que queda debiendo.
    async fn paga(&self, p: u32, c: u32, monto: i64, medio: &str) -> (i64, i64) {
        let r = self.pide_pagar(p, c, monto, medio).await.json(201);
        let pago = &r["pago"];
        assert_eq!(r["cliente"]["id"], cliente_id(c));
        assert_eq!(
            [&pago["id"], &pago["tipo"], &pago["cambio"], &pago["medio"]],
            [
                &json!(pago_id(p)),
                &json!("pago"),
                &json!(-monto),
                &json!(medio)
            ]
        );
        assert_eq!([&pago["venta_id"], &pago["anulado"]], [&Value::Null; 2]);
        (pago["redondeo"].as_i64().unwrap(), deuda(&r))
    }

    async fn pide_anular_id(&self, pago: &str) -> Respuesta {
        let ruta = format!("/v1/dueno/pagos/{pago}/anulacion");
        poner(&self.app, &self.token, &ruta, json!({})).await
    }

    /// Anula un pago, que ya no redondea nada. Da lo que queda debiendo.
    async fn anula_pago(&self, p: u32) -> i64 {
        let r = self.pide_anular_id(&pago_id(p)).await.json(201);
        assert_eq!(r["pago"]["id"], pago_id(p));
        assert_eq!(r["pago"]["redondeo"], 0);
        assert!(r["pago"]["anulado"].is_i64(), "{r}");
        deuda(&r)
    }

    async fn pide_anular_venta(&self, v: u32) -> Respuesta {
        let cuerpo = json!({ "hora": reloj() });
        poner(&self.app, &self.token, &ruta_anulacion(v), cuerpo).await
    }

    /// Anula un fiado. Da lo que queda debiendo.
    async fn anula_venta(&self, v: u32) -> i64 {
        let r = self.pide_anular_venta(v).await.json(201);
        assert!(r["venta"]["anulada"].is_i64(), "{r}");
        deuda(&r)
    }

    /// Una página de la cuenta, del más nuevo al más antiguo.
    async fn pagina(&self, c: u32, despues_de: Option<&str>) -> (Value, Vec<Value>, bool) {
        let r = ver_cuenta(&self.app, &self.token, c, despues_de).await;
        let r = r.json(200);
        let movimientos = r["movimientos"].as_array().unwrap().clone();
        assert!(movimientos.len() <= 50);
        let orden: Vec<_> = movimientos
            .iter()
            .map(|m| (m["hora"].as_i64().unwrap(), m["id"].as_str().unwrap()))
            .collect();
        assert!(orden.windows(2).all(|par| par[0] > par[1]), "{orden:?}");
        let hay_mas = r["hay_mas"].as_bool().unwrap();
        (r["cliente"].clone(), movimientos, hay_mas)
    }

    /// La cuenta entera. Comprueba que cada movimiento salga una vez, que sumada dé la deuda y que
    /// ni el saldo a favor pase de lo pagado ni lo perdonado de lo fiado.
    async fn cuenta(&self, c: u32) -> (Value, Vec<Value>) {
        let (mut cliente, mut todos, mut hay_mas) = self.pagina(c, None).await;
        while hay_mas {
            let ultimo = todos.last().unwrap()["id"].as_str().unwrap().to_owned();
            let siguiente = self.pagina(c, Some(&ultimo)).await;
            cliente = siguiente.0;
            todos.extend(siguiente.1);
            hay_mas = siguiente.2;
        }
        let ids: BTreeSet<_> = todos.iter().map(|m| m["id"].as_str().unwrap()).collect();
        assert_eq!(ids.len(), todos.len(), "alguno salió dos veces");
        let (mut fiados, mut pagos, mut perdonado) = (0, 0, 0);
        for (m, (cambio, redondeo, anulado)) in todos.iter().zip(resumen(&todos)) {
            let es_fiado = m["tipo"] == "fiado";
            assert!(es_fiado || m["tipo"] == "pago", "{m}");
            assert_eq!(es_fiado, cambio > 0, "{m}");
            assert_eq!(es_fiado, m["venta_id"].is_string(), "{m}");
            assert_eq!(es_fiado, m["medio"].is_null(), "{m}");
            assert!(redondeo == 0 || (m["medio"] == EFECTIVO && !anulado), "{m}");
            if !anulado {
                *(if es_fiado { &mut fiados } else { &mut pagos }) += cambio.abs();
                perdonado += redondeo;
            }
        }
        let debe = cliente["deuda"].as_i64().unwrap();
        assert_eq!(fiados - pagos - perdonado, debe, "la cuenta sumada");
        assert!(-debe <= pagos, "a favor {debe}, y pagó {pagos}");
        assert!(perdonado <= fiados, "perdonado {perdonado} de {fiados}");
        (cliente, todos)
    }

    /// Lo que hay de cada producto, por su número.
    async fn stock(&self, productos: &[u32]) -> Vec<i64> {
        let r = pedir(&self.app, "GET", "/v1/productos", Some(&self.token), None).await;
        let r = r.json(200);
        let hay: BTreeMap<_, _> = r["productos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p["id"].as_str().unwrap(), p["stock"].as_i64().unwrap()))
            .collect();
        productos.iter().map(|&n| hay[id(n).as_str()]).collect()
    }

    /// `[ventas, vendido, anuladas, anulado]` de ese día.
    async fn dia(&self, dia: &str) -> [i64; 4] {
        let ruta = format!("/v1/ventas?dia={dia}");
        let r = pedir(&self.app, "GET", &ruta, Some(&self.token), None).await;
        let r = r.json(200);
        ["ventas", "vendido", "anuladas", "anulado"].map(|c| r["suma"][c].as_i64().unwrap())
    }
}

fn resumen(movimientos: &[Value]) -> Vec<Mov> {
    let uno = |m: &Value| {
        let numero = |campo: &str| m[campo].as_i64().unwrap();
        (
            numero("cambio"),
            numero("redondeo"),
            !m["anulado"].is_null(),
        )
    };
    movimientos.iter().map(uno).collect()
}

/// Sin orden: dos pagos pueden caer en el mismo milisegundo.
#[track_caller]
fn son(movimientos: &[Value], espera: &[Mov]) {
    let mut hay = resumen(movimientos);
    let mut espera = espera.to_vec();
    hay.sort_unstable();
    espera.sort_unstable();
    assert_eq!(hay, espera);
}

// --- Escenarios ---

/// CO-06 con otros montos: entre fiado y pago llegan dos ventas atrasadas, dos pagos cierran la
/// cuenta con redondeo, se anula lo de en medio y el saldo a favor se gasta justo. Solo se quita el
/// redondeo del pago que cerró lo anulado (CA-2, CA-3, CA-4, CA-8, CA-10 y CA-11).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_libreta_que_se_cobra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (dueno, vendedor) = dos_celulares(&prueba).await;
    prueba.cliente(BODEGA, 1, "Doña Inventada", None).await;

    assert_eq!(vendedor.fia(1, 1, MAR_1 + 10 * HORA, 3146).await, 3146);
    let antes = reloj();
    assert_eq!(dueno.paga(1, 1, 1200, EFECTIVO).await, (0, 1946));
    // Una atrasada, de dos días antes: suma, y su última vez sigue siendo la del pago.
    let ultima = dueno.cuenta(1).await.0["ultima_vez"].clone();
    let hora = ultima.as_i64().unwrap();
    assert!((antes..=reloj()).contains(&hora), "{hora}");
    assert_eq!(vendedor.fia(2, 1, FEB_28 + 9 * HORA, 983).await, 2929);
    assert_eq!(dueno.cuenta(1).await.0["ultima_vez"], ultima);

    // Paga todo en efectivo. El otro celular repite el pago y no resta otra vez.
    assert_eq!(vendedor.paga(2, 1, 2920, EFECTIVO).await, (9, 0));
    let r = dueno.pide_pagar(2, 1, 2920, EFECTIVO).await.json(200);
    assert_eq!((&r["pago"]["redondeo"], deuda(&r)), (&json!(9), 0));
    let cliente = r["cliente"].clone();
    for (monto, medio) in [(2910, EFECTIVO), (2920, YAPE)] {
        let r = dueno.pide_pagar(2, 1, monto, medio).await;
        choque_de_cliente(&r, PAGO_YA_GUARDADO, &cliente);
    }

    // Otra atrasada cuando ya no debía, pagada en dos partes.
    assert_eq!(dueno.fia(3, 1, FEB_29 + 18 * HORA, 408).await, 408);
    assert_eq!(vendedor.paga(3, 1, 105, YAPE).await, (0, 303));
    assert_eq!(dueno.paga(4, 1, 300, EFECTIVO).await, (3, 0));

    // La de en medio era un error. Vuelven los 9 céntimos del pago que la cerró, y no los otros 3.
    assert_eq!(vendedor.anula_venta(2).await, -974);
    let (_, hay) = dueno.cuenta(1).await;
    let mut espera = vec![
        (3146, 0, false),
        (-1200, 0, false),
        (983, 0, true),
        (-2920, 0, false),
        (408, 0, false),
        (-105, 0, false),
        (-300, 3, false),
    ];
    son(&hay, &espera);
    // El celular que no se enteró envía otra vez esa venta: sigue anulada y nada se mueve.
    let r = dueno
        .vende(2, 1, FEB_28 + 9 * HORA, &[otro_monto(983)], 983)
        .await;
    assert_eq!(deuda(&r.json(200)), -974);

    // Lo que tenía a favor alcanza justo, y entonces no hay nada que cobrar.
    assert_eq!(vendedor.fia(4, 1, MAR_1 + 20 * HORA, 974).await, 0);
    let (cliente, _) = dueno.cuenta(1).await;
    for celular in [&dueno, &vendedor] {
        let r = celular.pide_pagar(9, 1, 10, EFECTIVO).await;
        choque_de_cliente(&r, DEBE_MENOS, &cliente);
    }

    // Un pago con Yape mal anotado: cuando entró ya tenía a favor, y nadie pierde su redondeo.
    assert_eq!(dueno.anula_pago(3).await, 105);
    assert_eq!(vendedor.paga(5, 1, 100, EFECTIVO).await, (5, 0));
    // Un pago con redondeo: vuelve entero, y el de después conserva el suyo.
    assert_eq!(dueno.anula_pago(4).await, 303);
    // El vendedor repite un pago ya anulado: sigue anulado.
    let r = vendedor.pide_pagar(4, 1, 300, EFECTIVO).await.json(200);
    assert!(r["pago"]["anulado"].is_i64(), "{r}");
    assert_eq!((&r["pago"]["redondeo"], deuda(&r)), (&json!(0), 303));

    espera[5] = (-105, 0, true);
    espera[6] = (-300, 0, true);
    espera.extend([(974, 0, false), (-100, 5, false)]);
    let (_, hay) = vendedor.cuenta(1).await;
    son(&hay, &espera);
    assert_eq!(dueno.dia("2024-02-28").await, [0, 0, 1, 983]);
    assert_eq!(dueno.dia("2024-02-29").await, [1, 408, 0, 0]);
    assert_eq!(dueno.dia("2024-03-01").await, [2, 4120, 0, 0]);
}

/// CO-07 con otros montos y al derecho y al revés: se anula el fiado que ya tenía un pago, vuelve
/// el stock, el saldo a favor se descuenta de dos fiados, uno de ellos atrasado, y después se anula
/// todo lo demás en otro orden hasta quedar en cero (CA-8 a CA-11 y CA-16).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_fiado_que_no_era(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (dueno, vendedor) = dos_celulares(&prueba).await;
    for (n, nombre, forma, precio, hay) in [
        (1, "Leche inventada", "unidad", 435, 3),
        (2, "Papa inventada", "kilo", 390, 5000),
        (3, "Queso inventado", "kilo", 2150, 250),
        (4, "Pan inventado", "unidad", 35, 30),
    ] {
        let codigo = format!("7750011{n}");
        prueba
            .producto(BODEGA, &id(n), &codigo, nombre, forma, precio)
            .await;
        prueba.mover(BODEGA, &id(n), "llegada", "", hay).await;
    }
    for (n, nombre) in [(1, "Señora Inventada"), (2, "Vecino Inventado")] {
        prueba.cliente(BODEGA, n, nombre, None).await;
    }
    let productos = [1, 2, 3, 4];
    // Otra persona debe algo todo el tiempo, y nada de esto la toca.
    assert_eq!(dueno.fia(90, 2, FEB_28, 77).await, 77);

    // 8.70 + 5.01 + 6.40 + 7.27. De queso se llevan 298 g y había 250.
    let canasta = [
        linea(1, 2, 435),
        por_peso(2, 1285, 390),
        por_monto(3, 640, 2150),
        otro_monto(727),
    ];
    let r = vendedor.vende(1, 1, MAR_1 + 8 * HORA, &canasta, 2738).await;
    assert_eq!(deuda(&r.json(201)), 2738);
    assert_eq!(dueno.stock(&productos).await, [1, 3715, -48, 30]);
    assert_eq!(dueno.paga(1, 1, 1150, TARJETA).await, (0, 1588));

    let r = vendedor.pide_anular_venta(1).await.json(201);
    assert_eq!(deuda(&r), -1150);
    assert_eq!(r["cliente"]["id"], cliente_id(1));
    assert_eq!(dueno.stock(&productos).await, [3, 5000, 250, 30]);
    // El dueño también quería anularla.
    let r = dueno.pide_anular_venta(1).await;
    assert_eq!(r.par(), VENTA_YA_ANULADA);

    // Se descuenta solo, en uno de hoy y en uno atrasado.
    let panes = [linea(4, 7, 35), otro_monto(182)];
    let r = dueno.vende(2, 1, MAR_1 + 9 * HORA, &panes, 427).await;
    assert_eq!(deuda(&r.json(201)), -723);
    let leches = [linea(1, 2, 435), otro_monto(48)];
    let r = vendedor.vende(3, 1, FEB_29 + 7 * HORA, &leches, 918).await;
    assert_eq!(deuda(&r.json(201)), 195);
    // Repetir la primera anulación da la deuda de ahora.
    let r = vendedor.pide_anular_venta(1).await.json(200);
    assert_eq!(deuda(&r), 195);

    assert_eq!(vendedor.paga(2, 1, 190, EFECTIVO).await, (5, 0));
    assert_eq!(dueno.stock(&productos).await, [1, 5000, 250, 23]);

    // El primero de los dos: cuando se anotó, todavía tenía a favor, y no quita ningún redondeo.
    assert_eq!(dueno.anula_venta(2).await, -427);
    // El vendedor no anula pagos, existan o no, y no se nota la diferencia.
    for pago in [pago_id(1), pago_id(777)] {
        let r = vendedor.pide_anular_id(&pago).await;
        assert_eq!(r.par(), SOLO_DUENO);
    }
    // El pago del fiado que ya no vale.
    assert_eq!(dueno.anula_pago(1).await, 723);
    let (cliente, hay) = vendedor.cuenta(1).await;
    assert_eq!(cliente["deuda"], 723);
    let espera = [
        (2738, 0, true),
        (-1150, 0, true),
        (427, 0, true),
        (918, 0, false),
        (-190, 5, false),
    ];
    son(&hay, &espera);
    assert_eq!(dueno.anula_pago(2).await, 918);
    let r = dueno.pide_anular_id(&pago_id(2)).await.json(200);
    assert_eq!(deuda(&r), 918);
    assert_eq!(vendedor.anula_venta(3).await, 0);

    let (_, hay) = dueno.cuenta(1).await;
    son(&hay, &espera.map(|(cambio, _, _)| (cambio, 0, true)));
    assert_eq!(dueno.stock(&productos).await, [3, 5000, 250, 30]);
    assert_eq!(vendedor.cuenta(2).await.0["deuda"], 77);
    assert_eq!(vendedor.dia("2024-02-28").await, [1, 77, 0, 0]);
    assert_eq!(vendedor.dia("2024-02-29").await, [0, 0, 1, 918]);
    assert_eq!(vendedor.dia("2024-03-01").await, [0, 0, 2, 3165]);
}

/// Lo que se hace en una cuenta. Cada fiado y cada pago lleva su número dentro de ella.
#[derive(Clone, Copy)]
enum Paso {
    Fia(u32, i64),
    /// Monto, medio y el redondeo que toca.
    Paga(u32, i64, &'static str, i64),
    AnulaFiado(u32),
    AnulaPago(u32),
}

/// Cuatro cuentas que avanzan a la vez, un paso de cada una por turno: las versiones de la bodega
/// se mezclan y ninguna cuenta se fija en las otras. Se anula en todos los órdenes incómodos, hasta
/// quitar dos redondeos de una vez para que nadie tenga a favor más de lo que entregó, y al final
/// todas quedan en cero (CA-3, CA-10 y CA-15; RF-097).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn los_centimos_perdonados(_: PgPoolOptions, conexion: PgConnectOptions) {
    use Paso::{AnulaFiado, AnulaPago, Fia, Paga};
    let prueba = Prueba::nueva(conexion);
    let (dueno, vendedor) = dos_celulares(&prueba).await;
    // Cada paso, con lo que queda debiendo.
    let cuentas: [&[(Paso, i64)]; 4] = [
        &[
            (Fia(1, 634), 634),
            (Paga(2, 630, EFECTIVO, 4), 0),
            (Fia(3, 26), 26),
            (Paga(4, 20, EFECTIVO, 6), 0),
            (Fia(5, 37), 37),
            (Paga(6, 30, EFECTIVO, 7), 0),
            (AnulaFiado(1), -630),
            (AnulaFiado(5), -667),
            // Ya no queda nada fiado: los 6 y los 7 céntimos vuelven juntos.
            (AnulaFiado(3), -680),
            (Fia(7, 695), 15),
            (AnulaPago(2), 645),
            (AnulaPago(6), 675),
            (AnulaPago(4), 695),
            (AnulaFiado(7), 0),
        ],
        &[
            (Fia(1, 1249), 1249),
            (Paga(2, 1240, EFECTIVO, 9), 0),
            (Fia(3, 746), 746),
            (Paga(4, 746, YAPE, 0), 0),
            (AnulaPago(2), 1249),
            (AnulaFiado(3), 503),
            (Paga(5, 500, EFECTIVO, 3), 0),
            (AnulaFiado(1), -1246),
            (AnulaPago(4), -500),
            (AnulaPago(5), 0),
        ],
        &[
            (Fia(1, 736), 736),
            (Paga(2, 205, TARJETA, 0), 531),
            (Paga(3, 530, EFECTIVO, 1), 0),
            (AnulaPago(2), 206),
            (Paga(4, 200, EFECTIVO, 6), 0),
            (AnulaFiado(1), -730),
            (AnulaPago(3), -200),
            (AnulaPago(4), 0),
        ],
        &[
            (Fia(1, 318), 318),
            (Fia(2, 465), 783),
            (Paga(3, 780, EFECTIVO, 3), 0),
            (AnulaFiado(1), -315),
            (AnulaFiado(2), -780),
            (Fia(4, 783), 3),
            (AnulaPago(3), 783),
            (AnulaFiado(4), 0),
        ],
    ];
    for c in 1..=4 {
        let nombre = format!("Persona inventada {c}");
        prueba.cliente(BODEGA, c, &nombre, None).await;
    }
    for turno in 0..14 {
        for (c, pasos) in (1..).zip(cuentas) {
            let Some(&(paso, espera)) = pasos.get(turno) else {
                continue;
            };
            let celular = if (turno + pasos.len()) % 3 == 0 {
                &dueno
            } else {
                &vendedor
            };
            let numero = |n: u32| 100 * c + n;
            // Cada fiado es de antes que el anterior: manda el orden en que llegan, no su hora.
            let hora = MAR_1 - i64::try_from(turno).unwrap() * HORA;
            let queda = match paso {
                Fia(v, total) => celular.fia(numero(v), c, hora, total).await,
                Paga(p, monto, medio, redondeo) => {
                    let (hubo, queda) = celular.paga(numero(p), c, monto, medio).await;
                    assert_eq!(hubo, redondeo, "cuenta {c}, turno {turno}");
                    queda
                }
                AnulaFiado(v) => celular.anula_venta(numero(v)).await,
                AnulaPago(p) => dueno.anula_pago(numero(p)).await,
            };
            assert_eq!(queda, espera, "cuenta {c}, turno {turno}");
            assert_eq!(celular.cuenta(c).await.0["deuda"], espera, "cuenta {c}");
        }
    }
    for (c, pasos) in (1..).zip(cuentas) {
        let espera: Vec<Mov> = pasos
            .iter()
            .filter_map(|(paso, _)| match *paso {
                Fia(_, total) => Some((total, 0, true)),
                Paga(_, monto, _, _) => Some((-monto, 0, true)),
                AnulaFiado(_) | AnulaPago(_) => None,
            })
            .collect();
        son(&dueno.cuenta(c).await.1, &espera);
    }
}

/// Los dos celulares a la vez, con ocho personas: uno cobra todo mientras el otro envía un fiado
/// atrasado; después uno anula el pago mientras el otro anula el primer fiado; y al final los dos
/// cobran lo mismo, y con el mismo pago, a dos personas distintas (CA-4 a CA-6, CA-8 y CA-11).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cobran_los_dos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (dueno, vendedor) = dos_celulares(&prueba).await;
    // Lo que debe, lo que cobran en efectivo, su redondeo y el fiado atrasado.
    let personas: [(i64, i64, i64, i64); 8] = [
        (1231, 1230, 1, 403),
        (1368, 1360, 8, 414),
        (1505, 1500, 5, 425),
        (1642, 1640, 2, 436),
        (1779, 1770, 9, 447),
        (1916, 1910, 6, 458),
        (2053, 2050, 3, 469),
        (2190, 2190, 0, 480),
    ];
    for (c, (debe, cobra, perdona, atrasado)) in (1..).zip(personas) {
        let nombre = format!("Persona inventada {c}");
        prueba.cliente(BODEGA, c, &nombre, None).await;
        assert_eq!(vendedor.fia(10 * c, c, MAR_1, debe).await, debe);

        let (pago, fiado) = if c % 2 == 0 {
            tokio::join!(
                dueno.paga(10 * c, c, cobra, EFECTIVO),
                vendedor.fia(10 * c + 1, c, FEB_28, atrasado)
            )
        } else {
            let (fiado, pago) = tokio::join!(
                vendedor.fia(10 * c + 1, c, FEB_28, atrasado),
                dueno.paga(10 * c, c, cobra, EFECTIVO)
            );
            (pago, fiado)
        };
        // Si el fiado llegó antes, ya no era todo lo que debía y no se perdona nada.
        let pago_antes = ((perdona, 0), atrasado);
        let fiado_antes = ((0, debe + atrasado - cobra), debe + atrasado);
        let hubo = (pago, fiado);
        assert!(hubo == pago_antes || hubo == fiado_antes, "{c}: {hubo:?}");
        let queda = if hubo == pago_antes {
            atrasado
        } else {
            debe + atrasado - cobra
        };
        assert_eq!(dueno.cuenta(c).await.0["deuda"], queda);

        // El pago y su fiado, a la vez: en cualquier orden queda solo el atrasado.
        let (uno, dos) = tokio::join!(dueno.anula_pago(10 * c), vendedor.anula_venta(10 * c));
        assert!(uno == atrasado || dos == atrasado, "{c}: {uno} y {dos}");
        let (cliente, hay) = vendedor.cuenta(c).await;
        assert_eq!(cliente["deuda"], atrasado);
        son(
            &hay,
            &[(debe, 0, true), (-cobra, 0, true), (atrasado, 0, false)],
        );

        // Los dos le cobran todo. Entra uno, y el otro se entera de que ya no debe.
        let (uno, dos) = tokio::join!(
            dueno.pide_pagar(10 * c + 1, c, atrasado, YAPE),
            vendedor.pide_pagar(10 * c + 2, c, atrasado, TARJETA)
        );
        let (entra, no) = if uno.estado == 201 {
            (uno, dos)
        } else {
            (dos, uno)
        };
        let entra = entra.json(201);
        assert_eq!(deuda(&entra), 0);
        choque_de_cliente(&no, DEBE_MENOS, &entra["cliente"]);
    }

    // El mismo pago a nombre de dos: vale para uno, y al otro no se le resta nada.
    for c in [1, 2] {
        assert_eq!(dueno.fia(200 + c, c, FEB_29, 764).await, 764);
    }
    let (uno, dos) = tokio::join!(
        dueno.pide_pagar(500, 1, 310, EFECTIVO),
        vendedor.pide_pagar(500, 2, 310, EFECTIVO)
    );
    let (entra, no, gana, pierde) = if uno.estado == 201 {
        (uno, dos, 1, 2)
    } else {
        (dos, uno, 2, 1)
    };
    assert_eq!(deuda(&entra.json(201)), 454);
    let (cliente, _) = vendedor.cuenta(pierde).await;
    assert_eq!(cliente["deuda"], 764);
    choque_de_cliente(&no, PAGO_YA_GUARDADO, &cliente);
    // Lo anulan los dos toques del dueño: la deuda vuelve una vez.
    let pago = pago_id(500);
    let (uno, dos) = tokio::join!(dueno.pide_anular_id(&pago), dueno.pide_anular_id(&pago));
    let mut estados = [uno.estado, dos.estado];
    estados.sort_unstable();
    assert_eq!(estados, [200, 201]);
    for r in [uno, dos] {
        let estado = r.estado;
        assert_eq!(deuda(&r.json(estado)), 764);
    }
    assert_eq!(dueno.cuenta(gana).await.0["deuda"], 764);
}

/// Una cuenta de 37 fiados, cada uno pagado entero en efectivo con sus céntimos perdonados. Mientras
/// se lee, el otro celular anula algo de la segunda página, que cambia un pago de la primera; y el
/// identificador de un redondeo o de una anulación no sirve para nada (CA-7, CA-8, CA-10 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_cuenta_que_cambia_mientras_se_lee(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (dueno, vendedor) = dos_celulares(&prueba).await;
    prueba.cliente(BODEGA, 1, "Pensión Inventada", None).await;
    // El fiado `k` es de 2.11 más `k` céntimos.
    let mut espera: Vec<Mov> = Vec::new();
    for k in 0..37_u32 {
        let total = 211 + i64::from(k);
        let (cobra, perdona) = (total / 10 * 10, total % 10);
        let hora = FEB_29 + i64::from(k) * 60_000;
        assert_eq!(vendedor.fia(k, 1, hora, total).await, total);
        assert_eq!(dueno.paga(k, 1, cobra, EFECTIVO).await, (perdona, 0));
        espera.extend([(total, 0, false), (-cobra, perdona, false)]);
    }

    // Los pagos son de hoy: van primero, con los 13 fiados más nuevos.
    let (_, primera, hay_mas) = vendedor.pagina(1, None).await;
    assert_eq!((primera.len(), hay_mas), (50, true));
    assert!(primera[..37].iter().all(|m| m["tipo"] == "pago"));
    assert_eq!(primera[37]["venta_id"], venta_id(36));
    assert_eq!(primera[49]["venta_id"], venta_id(24));

    // El fiado 5, de 2.16, está en la que falta. Con él se van los 6 céntimos de su pago.
    assert_eq!(dueno.anula_venta(5).await, -210);
    espera[10] = (216, 0, true);
    espera[11] = (-210, 0, false);
    let ultimo = primera[49]["id"].as_str().unwrap();
    let (cliente, segunda, hay_mas) = vendedor.pagina(1, Some(ultimo)).await;
    assert_eq!((segunda.len(), hay_mas), (24, false));
    assert_eq!(cliente["deuda"], -210);
    assert_eq!(segunda[18]["venta_id"], venta_id(5));
    assert!(segunda[18]["anulado"].is_i64());
    assert_eq!(segunda.iter().filter(|m| m["anulado"].is_i64()).count(), 1);
    son(&vendedor.cuenta(1).await.1, &espera);

    // El pago del 30, de 2.40 por 2.41. Deja 0.31, que se paga en efectivo.
    assert_eq!(dueno.anula_pago(30).await, 31);
    espera[61] = (-240, 0, true);
    assert_eq!(vendedor.paga(90, 1, 30, EFECTIVO).await, (1, 0));
    espera.push((-30, 1, false));
    let (cliente, hay) = vendedor.cuenta(1).await;
    son(&hay, &espera);

    // Un redondeo y una anulación no salen, no se anulan, no son un pago y no sirven para seguir.
    let salen: BTreeSet<_> = hay.iter().map(|m| m["id"].as_str().unwrap()).collect();
    let ocultos = prueba
        .filas(
            "(SELECT id::text FROM movimientos_cuenta WHERE tipo = 'redondeo' LIMIT 2)
             UNION ALL
             (SELECT id::text FROM movimientos_cuenta WHERE tipo = 'anulacion' LIMIT 2)",
        )
        .await;
    assert_eq!(ocultos.len(), 4);
    let foto = prueba.foto(None).await;
    for oculto in &ocultos {
        assert!(!salen.contains(oculto.as_str()));
        let r = ver_cuenta(&dueno.app, &dueno.token, 1, Some(oculto)).await;
        assert_eq!(r.par(), CLIENTE_NO_EXISTE);
    }
    let de_un_fiado = segunda[0]["id"].as_str().unwrap().to_owned();
    for otro in ocultos.iter().chain([&de_un_fiado]) {
        let r = dueno.pide_anular_id(otro).await;
        assert_eq!(r.par(), PAGO_NO_EXISTE);
        let ruta = format!("{}/pagos/{otro}", ruta_cliente(1));
        let cuerpo = json!({ "monto": 30, "medio": EFECTIVO });
        let r = poner(&vendedor.app, &vendedor.token, &ruta, cuerpo).await;
        choque_de_cliente(&r, PAGO_YA_GUARDADO, &cliente);
    }
    assert_eq!(prueba.foto(None).await, foto, "algo se movió");
}
