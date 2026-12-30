//! Escenarios de la spec 014: cada uno junta varios criterios, como en la semana de una bodega que
//! alterna celulares, con uno mal puesto en hora y otro perdido, cada uno contra su propio servidor.
//!
//! Escritos desde `contrato/valores.md`, con datos inventados y montos sacados a mano. La semana ya
//! pasó: cada cosa se hace por la ruta, y [`Mundo::ubica`] la deja en la hora que le toca. Por eso
//! van en el orden en que pasaron.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::{
    BODEGA, CELULAR, CLAVE, Fallo, PIN, Prueba, Respuesta, SESION_CERRADA, VENTA_NO_EXISTE, anular,
    cambiar_pin, cliente_id, con, correccion, corregir, efectivo, fiado, guardar, id, linea,
    listar, listar_clientes, llegada, otro_monto, pagar, pedir, por_monto, por_peso, recibir,
    reloj, salir, vender, venta_id, yape,
};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480713";
const PIN_NUEVO: &str = "739154";

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_DUENO: &str = "900480826";

const LO_CERRO_EL_DUENO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"El dueño cerró la sesión de este celular."}"#,
);
const ENTRARON_EN_OTRO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez."}"#,
);
const FUERA_DE_PLAZO: Fallo = (
    422,
    r#"{"codigo":"venta_invalida","mensaje":"Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular."}"#,
);

const MIN: i64 = 60_000;
const HORA: i64 = 60 * MIN;
const DIA: i64 = 24 * HORA;

// El catálogo. Los precios son los del primer día.
const LECHE: u32 = 1; // 4.50, y hay 40
const PAPA: u32 = 2; // 4.00 el kilo, y hay 30 kg
const PAN: u32 = 3; // 0.30, y hay 100
const GASEOSA: u32 = 4; // 3.00, y hay 12
const ARROZ: u32 = 5; // 5.60, sin contar

const ROSA: u32 = 1;
const JULIO: u32 = 2;

fn tarjeta() -> Value {
    json!({ "medio": "tarjeta" })
}

/// El `dispositivo` del celular `n`.
fn aparato(n: u32) -> String {
    format!("d1590517-0000-4000-8000-{:012}", 1400 + n)
}

// --- Los motivos, como los dice «Marcas» ---

fn tras_un_cierre(cierre: i64, despues: bool) -> Value {
    json!({ "motivo": "tras_un_cierre", "cierre": cierre, "despues": despues })
}

fn hora_corregida(hora_celular: i64) -> Value {
    json!({ "motivo": "hora_corregida", "hora_celular": hora_celular })
}

fn total_distinto(declarado: i64) -> Value {
    json!({ "motivo": "total_distinto", "declarado": declarado })
}

/// Cada producto: nombre, cómo se vende, lo cobrado y lo de la lista.
fn precio_distinto(productos: &[(&str, &str, i64, i64)], mas: i64) -> Value {
    let productos: Vec<_> = productos
        .iter()
        .map(|(nombre, por, cobrado, catalogo)| {
            json!({ "nombre": nombre, "se_vende_por": por, "cobrado": cobrado, "catalogo": catalogo })
        })
        .collect();
    json!({ "motivo": "precio_distinto", "productos": productos, "mas": mas })
}

/// Cada producto: nombre, cómo se vende y cuánto restó.
fn llego_tras_contar(productos: &[(&str, &str, i64)], mas: i64) -> Value {
    let productos: Vec<_> = productos
        .iter()
        .map(|(nombre, por, cantidad)| {
            json!({ "nombre": nombre, "se_vende_por": por, "cantidad": cantidad })
        })
        .collect();
    json!({ "motivo": "llego_tras_contar", "productos": productos, "mas": mas })
}

// --- Las ventas ---

/// Una venta que está en un celular, enviada o no.
#[derive(Clone)]
struct Venta {
    v: u32,
    /// Cuándo se hizo de verdad.
    hecha: i64,
    /// Cuánto adelanta el reloj de ese celular.
    adelanta: i64,
    lineas: Vec<Value>,
    pago: Value,
    /// El que dice el celular.
    declara: i64,
}

fn venta(v: u32, hecha: i64, lineas: &[Value], pago: Value, declara: i64) -> Venta {
    Venta {
        v,
        hecha,
        adelanta: 0,
        lineas: lineas.to_vec(),
        pago,
        declara,
    }
}

impl Venta {
    /// En un celular cuyo reloj adelanta eso; negativo, atrasa.
    fn con_reloj(mut self, adelanta: i64) -> Self {
        self.adelanta = adelanta;
        self
    }

    fn segun_el_celular(&self) -> i64 {
        self.hecha + self.adelanta
    }

    /// Lo que se envía ahora, desde un celular con el reloj en `adelanta`.
    fn cuerpo(&self) -> Value {
        json!({
            "lineas": self.lineas, "pago": self.pago, "total": self.declara,
            "hora": self.segun_el_celular(), "reloj": reloj() + self.adelanta,
        })
    }

    /// Como tiene que salir en la lista de las marcadas.
    fn sale(&self, total: i64, motivos: &[Value]) -> Marcada {
        // Hasta 5 minutos vale la del celular, tal cual. Si no, o si se hizo tras un cierre, la del
        // servidor, que cuenta también lo que tardó el pedido.
        let tras = motivos.iter().any(|m| m["despues"] == true);
        let hora = if self.adelanta.abs() <= 5 * MIN && !tras {
            (self.segun_el_celular(), 0)
        } else {
            (self.hecha, 30_000)
        };
        Marcada {
            v: self.v,
            medio: self.pago["medio"].clone(),
            total,
            hora,
            nueva: true,
            anulada: false,
            motivos: motivos.to_vec(),
        }
    }
}

struct Marcada {
    v: u32,
    medio: Value,
    total: i64,
    /// La que vale, y cuánto más puede ser.
    hora: (i64, i64),
    nueva: bool,
    anulada: bool,
    motivos: Vec<Value>,
}

impl Marcada {
    fn a_las(mut self, hora: i64) -> Self {
        self.hora = (hora, 0);
        self
    }

    fn revisada(mut self) -> Self {
        self.nueva = false;
        self
    }

    fn anulada(mut self) -> Self {
        self.anulada = true;
        self
    }
}

/// Entró por un celular ya cerrado: no recibe ningún dato.
#[track_caller]
fn sin_datos(r: &Respuesta, estado: u16, v: u32, total: i64) {
    let nada = json!({ "id": venta_id(v), "total": total, "productos": [] });
    assert_eq!(r.json(estado), nada);
}

/// Entró por un celular abierto, con esos productos y, si fue fiado, con esa deuda.
#[track_caller]
fn con_datos(
    r: &Respuesta,
    estado: u16,
    v: u32,
    total: i64,
    productos: &[u32],
    deuda: Option<i64>,
) {
    let r = r.json(estado);
    assert_eq!(
        (&r["id"], &r["total"]),
        (&json!(venta_id(v)), &json!(total))
    );
    let vienen: Vec<_> = r["productos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap().to_owned())
        .collect();
    let pedidos: Vec<_> = productos.iter().map(|&n| id(n)).collect();
    assert_eq!(vienen, pedidos, "{r}");
    match deuda {
        Some(deuda) => assert_eq!(r["cliente"]["deuda"], deuda, "{r}"),
        None => assert!(r.get("cliente").is_none(), "{r}"),
    }
}

/// Una bodega, su servidor y la medianoche de Lima con la que empezó hoy.
struct Mundo {
    app: Router,
    prueba: Prueba,
    hoy: i64,
}

impl Mundo {
    /// La bodega de siempre, en ese plan, con su dueño, un vendedor, cinco productos y dos clientes.
    /// El PIN de los dos es [`PIN`]. Todo eso ya estaba el día 0.
    async fn nuevo(conexion: PgConnectOptions, plan: &str) -> Self {
        let prueba = Prueba::nueva(conexion);
        prueba.cuenta(BODEGA, CELULAR).await;
        prueba.vendedor(BODEGA, VENDEDOR).await;
        for (n, codigo, nombre, por, precio, hay) in [
            (LECHE, "7751271021975", "Leche inventada", "unidad", 450, 40),
            (PAPA, "2413860000017", "Papa inventada", "kilo", 400, 30_000),
            (PAN, "7750104011220", "Pan inventado", "unidad", 30, 100),
            (
                GASEOSA,
                "7750104022332",
                "Gaseosa inventada",
                "unidad",
                300,
                12,
            ),
            (ARROZ, "7750104033444", "Arroz inventado", "unidad", 560, 0),
        ] {
            prueba
                .producto(BODEGA, &id(n), codigo, nombre, por, precio)
                .await;
            if hay > 0 {
                prueba.mover(BODEGA, &id(n), "llegada", "", hay).await;
            }
        }
        prueba.cliente(BODEGA, ROSA, "Rosa inventada", None).await;
        prueba.cliente(BODEGA, JULIO, "Julio inventado", None).await;
        let medianoche =
            "SELECT (extract(epoch FROM date_trunc('day', now() AT TIME ZONE 'America/Lima')
                                  AT TIME ZONE 'America/Lima') * 1000)::bigint::text";
        let hoy = prueba.filas(medianoche).await[0].parse().unwrap();
        prueba
            .sql(&format!(
                "UPDATE bodegas SET plan = '{plan}', creada_en = creada_en - interval '40 days'"
            ))
            .await;
        let mundo = Self {
            app: prueba.servidor(CLAVE),
            prueba,
            hoy,
        };
        mundo.ubica(mundo.el(0, 6, 0)).await;
        mundo
    }

    /// Ese día de la semana, a esa hora de Lima. Hoy es el 10: hasta el 9, ya pasó.
    fn el(&self, dia: i64, hora: i64, minuto: i64) -> i64 {
        assert!(dia < 10);
        self.hoy - (10 - dia) * DIA + hora * HORA + minuto * MIN
    }

    /// Lo que la base acaba de escribir con la hora de hoy pasó en `cuando`.
    async fn ubica(&self, cuando: i64) {
        let milis = |n: i64| format!("(timestamptz 'epoch' + {n} * interval '1 millisecond')");
        let (hoy, cuando) = (milis(self.hoy), milis(cuando));
        let mut orden = String::new();
        for (tabla, columnas) in [
            (
                "sesiones",
                &["creada_en", "usada_en", "cerrada_en", "apartada_en"][..],
            ),
            ("movimientos_stock", &["en"]),
            ("ventas", &["recibida_en"]),
            ("anulaciones", &["en"]),
            ("movimientos_cuenta", &["hora", "en"]),
            ("clientes", &["ultima_vez"]),
        ] {
            let pone: Vec<_> = columnas
                .iter()
                .map(|c| format!("{c} = CASE WHEN {c} >= {hoy} THEN {cuando} ELSE {c} END"))
                .collect();
            let cuales: Vec<_> = columnas.iter().map(|c| format!("{c} >= {hoy}")).collect();
            orden += &format!(
                "UPDATE {tabla} SET {} WHERE {};",
                pone.join(", "),
                cuales.join(" OR ")
            );
        }
        self.prueba.sql(&orden).await;
    }

    /// Entra en el celular `n` y da su token.
    async fn entra(&self, quien: &str, n: u32, cuando: i64) -> String {
        let cuerpo = json!({
            "celular": quien, "pin": PIN, "dispositivo": aparato(n),
            "modelo": format!("Celular {n}"),
        });
        let r = pedir(&self.app, "POST", "/v1/sesiones", None, Some(cuerpo)).await;
        let token = r.token(201);
        self.ubica(cuando).await;
        token
    }

    /// Envía la venta, que llega en `cuando`.
    async fn llega(&self, token: &str, venta: &Venta, cuando: i64) -> Respuesta {
        let r = vender(&self.app, token, venta.v, venta.cuerpo()).await;
        self.ubica(cuando).await;
        r
    }

    /// Todo lo guardado, menos cuándo se usó cada sesión: una abierta sí lo anota.
    async fn foto(&self) -> Vec<String> {
        let mut foto = self.prueba.foto_sin_intentos().await;
        foto.retain(|fila| !fila.starts_with("sesiones "));
        foto
    }

    /// No entra, y nada cambia.
    async fn no_entra(&self, token: &str, venta: &Venta, por_que: Fallo) {
        let antes = self.foto().await;
        let r = vender(&self.app, token, venta.v, venta.cuerpo()).await;
        assert_eq!(r.par(), por_que);
        assert_eq!(self.foto().await, antes, "algo cambió");
    }

    /// Alguien cuenta el producto `n` y dice cuánto hay.
    async fn cuenta(&self, token: &str, c: u32, cuerpo: Value, cuando: i64) {
        corregir(&self.app, token, c, cuerpo).await.json(201);
        self.ubica(cuando).await;
    }

    async fn producto(&self, token: &str, n: u32) -> Value {
        let r = listar(&self.app, token).await.json(200);
        let productos = r["productos"].as_array().unwrap();
        let este = productos.iter().find(|p| p["id"] == id(n));
        este.unwrap().clone()
    }

    /// El dueño cambia cómo se vende el producto `n` y a cuánto.
    async fn cambia(&self, token: &str, n: u32, por: &str, precio: i64, cuando: i64) {
        let hoy = self.producto(token, n).await;
        let cuerpo = json!({
            "codigo": hoy["codigo"], "nombre": hoy["nombre"], "edicion": hoy["edicion"],
            "se_vende_por": por, "precio": precio,
        });
        guardar(&self.app, token, &id(n), cuerpo).await.json(200);
        self.ubica(cuando).await;
    }

    async fn quedan(&self, token: &str, esperados: &[(u32, i64)]) {
        for &(n, hay) in esperados {
            let p = self.producto(token, n).await;
            assert_eq!(p["stock"], hay, "{p}");
        }
    }

    async fn anula(&self, token: &str, v: u32, cuando: i64) {
        let r = anular(&self.app, token, v).await;
        assert!(matches!(r.estado, 200 | 201), "{}", r.texto);
        self.ubica(cuando).await;
    }

    /// La deuda del cliente `n` y cuándo fue su última vez.
    async fn debe(&self, token: &str, n: u32) -> (i64, Option<i64>) {
        let r = listar_clientes(&self.app, token, 0).await.json(200);
        let clientes = r["clientes"].as_array().unwrap();
        let este = clientes.iter().find(|c| c["id"] == cliente_id(n)).unwrap();
        (este["deuda"].as_i64().unwrap(), este["ultima_vez"].as_i64())
    }

    /// Lo de ese día: `[ventas, vendido, anuladas, anulado]`.
    async fn suma(&self, token: &str, dia: i64) -> [i64; 4] {
        let cual = format!(
            "SELECT to_char((timestamptz 'epoch' + {} * interval '1 millisecond')
                            AT TIME ZONE 'America/Lima', 'YYYY-MM-DD')",
            self.el(dia, 12, 0)
        );
        let cual = &self.prueba.filas(&cual).await[0];
        let ruta = format!("/v1/ventas?dia={cual}");
        let r = pedir(&self.app, "GET", &ruta, Some(token), None).await;
        let suma = &r.json(200)["suma"];
        ["ventas", "vendido", "anuladas", "anulado"].map(|campo| suma[campo].as_i64().unwrap())
    }

    async fn pide_marcadas(&self, token: &str, despues_de: Option<&str>) -> Respuesta {
        let consulta = despues_de.map(|id| format!("?despues_de={id}"));
        let ruta = format!("/v1/dueno/ventas-marcadas{}", consulta.unwrap_or_default());
        pedir(&self.app, "GET", &ruta, Some(token), None).await
    }

    /// Las marcadas son esas, en ese orden. Da el `hasta`.
    async fn marcadas(&self, token: &str, esperadas: &[Marcada]) -> i64 {
        let r = self.pide_marcadas(token, None).await.json(200);
        let ventas = r["ventas"].as_array().unwrap();
        let ver = |v: &Value| {
            json!([
                v["venta"]["id"],
                v["venta"]["medio"],
                v["venta"]["total"],
                v["venta"]["anulada"],
                v["nueva"],
                v["motivos"]
            ])
        };
        let vistas: Vec<_> = ventas.iter().map(ver).collect();
        let esperado: Vec<_> = esperadas
            .iter()
            .map(|e| {
                json!([
                    venta_id(e.v),
                    e.medio,
                    e.total,
                    e.anulada,
                    e.nueva,
                    e.motivos
                ])
            })
            .collect();
        assert_eq!(vistas, esperado);
        for (vista, e) in ventas.iter().zip(esperadas) {
            let (desde, margen) = e.hora;
            let pasa = vista["venta"]["hora"].as_i64().unwrap() - desde;
            assert!((0..=margen).contains(&pasa), "{}: {pasa} ms de más", e.v);
        }
        assert_eq!(r["hay_mas"], false);
        assert_eq!(r["nuevas"], esperadas.iter().filter(|e| e.nueva).count());
        r["hasta"].as_i64().unwrap()
    }

    /// El dueño revisó hasta ahí. Da cuántas faltan.
    async fn revisa(&self, token: &str, hasta: i64) -> i64 {
        let ruta = "/v1/dueno/ventas-marcadas/revision";
        let cuerpo = json!({ "hasta": hasta });
        let r = pedir(&self.app, "PUT", ruta, Some(token), Some(cuerpo)).await;
        r.json(200)["nuevas"].as_i64().unwrap()
    }

    /// A nombre de quién quedó cada una de esas ventas. Su stock y su fiado, al mismo.
    async fn son_de(&self, quien: &str, ventas: &[u32]) {
        for &v in ventas {
            let consulta = format!(
                "SELECT DISTINCT u.celular FROM usuarios u
                   JOIN (SELECT bodega_id, usuario_id FROM ventas WHERE id = '{0}'
                         UNION ALL
                         SELECT bodega_id, usuario_id FROM movimientos_cuenta WHERE venta_id = '{0}'
                         UNION ALL
                         SELECT m.bodega_id, m.usuario_id FROM movimientos_stock m
                           JOIN venta_lineas l ON l.bodega_id = m.bodega_id AND l.movimiento_id = m.id
                          WHERE l.venta_id = '{0}') x
                     ON x.bodega_id = u.bodega_id AND x.usuario_id = u.id",
                venta_id(v)
            );
            assert_eq!(self.prueba.filas(&consulta).await, [quien], "venta {v}");
        }
    }

    async fn afuera(&self, token: &str, mensaje: Fallo) {
        assert_eq!(listar(&self.app, token).await.par(), mensaje);
    }
}

/// El cuerpo de contar uno que va por kilo.
fn conteo_por_kilo(n: u32, habia: i64, hay: i64, motivo: Option<&str>) -> Value {
    con(correccion(n, habia, hay, motivo), "se_vende_por", "kilo")
}

// --- Escenarios ---

/// Básico. El dueño alterna dos celulares: el 1 se queda sin señal con ventas dentro; el 2, que
/// atrasa 3 días, se pierde, alguien sigue vendiendo con él y aparece a la semana. Lo que entra
/// queda en su día y con todos sus motivos (CA-1, CA-2, CA-3, CA-5, CA-9, CA-10 y CA-11).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_semana_de_los_dos_celulares(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion, "basico").await;
    let atrasa = -3 * DIA;
    let primero_1 = casa.entra(CELULAR, 1, casa.el(1, 8, 0)).await;

    // 2 × 4.50 + 5 × 0.30.
    let hecha = casa.el(1, 9, 0);
    let v1 = venta(
        1,
        hecha,
        &[linea(LECHE, 2, 450), linea(PAN, 5, 30)],
        efectivo(2_000),
        1_050,
    );
    let r = casa.llega(&primero_1, &v1, hecha).await;
    con_datos(&r, 201, 1, 1_050, &[LECHE, PAN], None);

    // Se va la señal: tres quedan en el 1. A las 8 de la noche pasa al 2.
    let v2 = venta(
        2,
        casa.el(1, 19, 30),
        &[linea(GASEOSA, 3, 300)],
        yape(),
        900,
    );
    let v3 = venta(
        3,
        casa.el(1, 20, 4),
        &[linea(LECHE, 2, 450)],
        fiado(ROSA),
        900,
    );
    let v4 = venta(
        4,
        casa.el(2, 8, 15),
        &[por_peso(PAPA, 1_500, 400)],
        tarjeta(),
        600,
    );
    let cierre_1 = casa.el(1, 20, 0);
    let en_el_2 = casa.entra(CELULAR, 2, cierre_1).await;

    // S/ 2.00 de papa a 4.00 son 500 g.
    let v5 = venta(
        5,
        casa.el(2, 10, 0),
        &[por_monto(PAPA, 200, 400)],
        efectivo(200),
        200,
    );
    let v5 = v5.con_reloj(atrasa);
    let r = casa.llega(&en_el_2, &v5, casa.el(2, 10, 1)).await;
    con_datos(&r, 201, 5, 200, &[PAPA], None);
    let cuando = casa.el(2, 18, 0);
    casa.cuenta(
        &en_el_2,
        1,
        correccion(LECHE, 38, 36, Some("conteo")),
        cuando,
    )
    .await;
    let papas = conteo_por_kilo(PAPA, 29_500, 28_000, Some("conteo"));
    casa.cuenta(&en_el_2, 2, papas, cuando).await;

    // Vuelve la señal al 1, ya cerrado: entrega lo suyo y no se entera de nada.
    let cuando = casa.el(3, 7, 0);
    for (v, total) in [(&v2, 900), (&v3, 900), (&v4, 600)] {
        sin_datos(&casa.llega(&primero_1, v, cuando).await, 201, v.v, total);
        sin_datos(&casa.llega(&primero_1, v, cuando).await, 200, v.v, total);
    }
    casa.afuera(&primero_1, ENTRARON_EN_OTRO).await;
    casa.quedan(
        &en_el_2,
        &[(LECHE, 34), (PAPA, 26_500), (PAN, 95), (GASEOSA, 9)],
    )
    .await;
    assert_eq!(casa.debe(&en_el_2, ROSA).await, (900, Some(v3.hecha)));

    // Una más en el 2, sin señal, y vuelve al 1. El 2 se pierde esa mañana.
    let v6 = venta(
        6,
        casa.el(3, 8, 40),
        &[por_peso(PAPA, 2_000, 400)],
        fiado(JULIO),
        800,
    );
    let v6 = v6.con_reloj(atrasa);
    let cierre_2 = casa.el(3, 9, 0);
    let en_el_1 = casa.entra(CELULAR, 1, cierre_2).await;
    let de_v5 = [hora_corregida(casa.el(-1, 10, 0))];
    let de_v3 = [llego_tras_contar(&[("Leche inventada", "unidad", 2)], 0)];
    let de_v4 = [
        tras_un_cierre(cierre_1, true),
        llego_tras_contar(&[("Papa inventada", "kilo", 1_500)], 0),
    ];
    let hasta = casa
        .marcadas(
            &en_el_1,
            &[
                v4.sale(600, &de_v4),
                v3.sale(900, &de_v3),
                v5.sale(200, &de_v5),
            ],
        )
        .await;
    assert_eq!(casa.revisa(&en_el_1, hasta).await, 0);

    casa.cambia(&en_el_1, GASEOSA, "unidad", 350, casa.el(4, 12, 0))
        .await;
    let cuando = casa.el(5, 20, 0);
    casa.cuenta(
        &en_el_1,
        3,
        correccion(GASEOSA, 9, 8, Some("se_perdio")),
        cuando,
    )
    .await;

    // Quien lo encontró vendió con él: a las 72 horas y 6 minutos ya no vale; diez antes, sí.
    let v7 = venta(
        7,
        casa.el(4, 11, 0),
        &[linea(GASEOSA, 2, 300)],
        efectivo(1_000),
        600,
    );
    let v8 = venta(8, casa.el(6, 9, 6), &[linea(PAN, 10, 30)], yape(), 300);
    let v9 = venta(9, casa.el(6, 8, 50), &[linea(PAN, 4, 30)], tarjeta(), 120);
    let [v7, v8, v9] = [v7, v8, v9].map(|v| v.con_reloj(atrasa));
    let cuando = casa.el(7, 10, 0);
    sin_datos(&casa.llega(&en_el_2, &v6, cuando).await, 201, 6, 800);
    sin_datos(&casa.llega(&en_el_2, &v7, cuando).await, 201, 7, 600);
    casa.no_entra(&en_el_2, &v8, FUERA_DE_PLAZO).await;
    sin_datos(&casa.llega(&en_el_2, &v9, cuando).await, 201, 9, 120);
    casa.afuera(&en_el_2, ENTRARON_EN_OTRO).await;
    casa.quedan(
        &en_el_1,
        &[(LECHE, 34), (PAPA, 24_500), (PAN, 91), (GASEOSA, 6)],
    )
    .await;
    assert_eq!(casa.debe(&en_el_1, JULIO).await.0, 800);

    casa.anula(&en_el_1, 7, casa.el(8, 9, 0)).await;
    casa.quedan(&en_el_1, &[(GASEOSA, 8)]).await;
    let de_v6 = [hora_corregida(casa.el(0, 8, 40))];
    let de_v7 = [
        tras_un_cierre(cierre_2, true),
        hora_corregida(casa.el(1, 11, 0)),
        precio_distinto(&[("Gaseosa inventada", "unidad", 300, 350)], 0),
        llego_tras_contar(&[("Gaseosa inventada", "unidad", 2)], 0),
    ];
    let de_v9 = [
        tras_un_cierre(cierre_2, true),
        hora_corregida(casa.el(3, 8, 50)),
    ];
    let ahora = casa
        .marcadas(
            &en_el_1,
            &[
                v9.sale(120, &de_v9),
                v7.sale(600, &de_v7).anulada(),
                v6.sale(800, &de_v6),
                v4.sale(600, &de_v4).revisada(),
                v3.sale(900, &de_v3).revisada(),
                v5.sale(200, &de_v5).revisada(),
            ],
        )
        .await;
    assert!(ahora > hasta);

    // Cada una en su día, y no en el que llegó.
    for (dia, suma) in [
        (1, [3, 2_850, 0, 0]),
        (2, [2, 800, 0, 0]),
        (3, [1, 800, 0, 0]),
        (4, [0, 0, 1, 600]),
        (6, [1, 120, 0, 0]),
        (7, [0, 0, 0, 0]),
    ] {
        assert_eq!(casa.suma(&en_el_1, dia).await, suma, "día {dia}");
    }
}

/// Negocio: en Básico un vendedor no entra (spec 023). El celular 1 pasa del vendedor al dueño y otra vez al
/// vendedor, cada uno sale antes de prestarlo, siempre sin señal, y también se usó en otra bodega. Al final entrega todo junto con la última sesión, y cada venta es
/// de quien la hizo (CA-1, CA-2, CA-7, CA-9 y CA-12).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_celular_de_mano_en_mano(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion, "negocio").await;
    casa.prueba.cuenta(OTRA_BODEGA, OTRO_DUENO).await;

    let vende_antes = casa.entra(VENDEDOR, 1, casa.el(1, 8, 0)).await;
    // El vendedor sale cuando el dueño entra en el 2. El dueño sale de ahí el día siguiente, y entra en el 1.
    let sale_el_vendedor = casa.el(2, 13, 0);
    assert_eq!(salir(&casa.app, &vende_antes).await.estado, 204);
    let dueno_2 = casa.entra(CELULAR, 2, sale_el_vendedor).await;
    assert_eq!(salir(&casa.app, &dueno_2).await.estado, 204);
    let dueno_1 = casa.entra(CELULAR, 1, casa.el(3, 8, 0)).await;
    let cuando = casa.el(3, 10, 0);
    casa.cuenta(
        &dueno_1,
        1,
        correccion(PAN, 100, 90, Some("conteo")),
        cuando,
    )
    .await;
    assert_eq!(salir(&casa.app, &dueno_1).await.estado, 204);
    let sale_el_dueno = casa.el(3, 18, 0);
    casa.ubica(sale_el_dueno).await;
    // En el mismo aparato, pero en otra bodega: no cuenta.
    let ajeno = casa.entra(OTRO_DUENO, 1, casa.el(3, 20, 0)).await;

    // Una sale con el token que ya tenía el vendedor.
    let v2 = venta(
        2,
        casa.el(2, 13, 20),
        &[linea(GASEOSA, 1, 300)],
        yape(),
        300,
    );
    let r = casa.llega(&vende_antes, &v2, casa.el(4, 8, 0)).await;
    sin_datos(&r, 201, 2, 300);

    let entra_el_vendedor = casa.el(5, 9, 0);
    let vende = casa.entra(VENDEDOR, 1, entra_el_vendedor).await;
    let cuando = casa.el(5, 9, 10);
    let panes_y_leche = [linea(PAN, 4, 30), linea(LECHE, 1, 450)];
    let v1 = venta(1, casa.el(2, 12, 0), &panes_y_leche, fiado(ROSA), 570);
    let r = casa.llega(&vende, &v1, cuando).await;
    con_datos(&r, 201, 1, 570, &[PAN, LECHE], Some(570));
    // 677 g a 4.00 son 2.708: 2.71, y en efectivo 2.70.
    let v3 = venta(
        3,
        casa.el(3, 12, 0),
        &[por_peso(PAPA, 677, 400)],
        efectivo(500),
        270,
    );
    let r = casa.llega(&vende, &v3, cuando).await;
    con_datos(&r, 201, 3, 270, &[PAPA], None);
    let v4 = venta(
        4,
        casa.el(4, 10, 0),
        &[linea(LECHE, 1, 450)],
        tarjeta(),
        450,
    );
    let r = casa.llega(&vende, &v4, cuando).await;
    con_datos(&r, 201, 4, 450, &[LECHE], None);
    // A esa hora el dueño tenía abierto el 2, que es otro celular.
    let v5 = venta(5, casa.el(2, 20, 0), &[otro_monto(250)], fiado(ROSA), 250);
    let r = casa.llega(&vende, &v5, cuando).await;
    con_datos(&r, 201, 5, 250, &[], Some(820));
    let v6 = venta(6, casa.el(5, 9, 5), &[linea(PAN, 2, 30)], yape(), 60);
    let r = casa.llega(&vende, &v6, cuando).await;
    con_datos(&r, 201, 6, 60, &[PAN], None);
    // De antes de que nadie entrara en ese celular: es de quien envía, y desde que entró.
    let v7 = venta(
        7,
        casa.el(1, 7, 0),
        &[linea(GASEOSA, 1, 300)],
        efectivo(300),
        300,
    );
    let r = casa.llega(&vende, &v7, cuando).await;
    con_datos(&r, 201, 7, 300, &[GASEOSA], None);
    // La que ya había salido con el token de antes, otra vez con el de ahora.
    let r = casa.llega(&vende, &v2, cuando).await;
    con_datos(&r, 200, 2, 300, &[GASEOSA], None);

    // El 2 también tenía una, de cuando seguía abierto.
    let v8 = venta(
        8,
        casa.el(3, 7, 50),
        &[por_peso(PAPA, 1_000, 400)],
        tarjeta(),
        400,
    );
    let r = casa.llega(&dueno_2, &v8, casa.el(5, 12, 0)).await;
    sin_datos(&r, 201, 8, 400);

    casa.son_de(VENDEDOR, &[1, 2, 5, 6, 7]).await;
    casa.son_de(CELULAR, &[3, 4, 8]).await;

    assert_eq!(salir(&casa.app, &vende).await.estado, 204);
    let dueno_2 = casa.entra(CELULAR, 2, casa.el(5, 20, 0)).await;
    casa.afuera(&vende, SESION_CERRADA).await;
    let r = pagar(&casa.app, &dueno_2, ROSA, 1, 800, "efectivo").await;
    r.json(201);
    casa.ubica(casa.el(5, 21, 0)).await;
    assert_eq!(casa.debe(&dueno_2, ROSA).await.0, 20);
    // Anula la fiada que llegó tarde: ya había pagado, y le queda a favor.
    casa.anula(&dueno_2, 1, casa.el(5, 21, 30)).await;
    assert_eq!(
        casa.debe(&dueno_2, ROSA).await,
        (-550, Some(casa.el(5, 21, 0)))
    );

    casa.marcadas(
        &dueno_2,
        &[
            v7.sale(300, &[hora_corregida(v7.hecha)])
                .a_las(entra_el_vendedor),
            v5.sale(250, &[tras_un_cierre(sale_el_vendedor, true)]),
            v4.sale(450, &[tras_un_cierre(sale_el_dueno, true)]),
            v1.sale(
                570,
                &[llego_tras_contar(&[("Pan inventado", "unidad", 4)], 0)],
            )
            .anulada(),
            v2.sale(300, &[tras_un_cierre(sale_el_vendedor, true)]),
        ],
    )
    .await;
    casa.quedan(
        &dueno_2,
        &[(LECHE, 39), (PAPA, 28_323), (PAN, 88), (GASEOSA, 10)],
    )
    .await;
    for (dia, suma) in [
        (1, [0, 0, 0, 0]),
        (2, [2, 550, 1, 570]),
        (3, [2, 670, 0, 0]),
        (4, [1, 450, 0, 0]),
        (5, [2, 360, 0, 0]),
    ] {
        assert_eq!(casa.suma(&dueno_2, dia).await, suma, "día {dia}");
    }

    // La otra bodega no vio nada, ni puede seguir la lista desde una venta de aquí.
    casa.marcadas(&ajeno, &[]).await;
    let r = casa.pide_marcadas(&ajeno, Some(&venta_id(4))).await;
    assert_eq!(r.par(), VENTA_NO_EXISTE);
}

/// Negocio. Se pierde el celular 3, que usaban los dos: el dueño lo cierra y cambia su PIN. El token
/// del dueño ya no entrega y el del vendedor sí, marcado; al volver a entrar, lo de antes entra
/// limpio y el plazo sigue siendo el del cierre (CA-2, CA-5, CA-6, CA-7 y CA-11).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_celular_que_cerro_el_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion, "negocio").await;
    let dueno_1 = casa.entra(CELULAR, 1, casa.el(1, 8, 0)).await;
    let dueno_3 = casa.entra(CELULAR, 3, casa.el(1, 8, 5)).await;
    let cuando = casa.el(1, 10, 0);
    let v20 = venta(20, cuando, &[linea(LECHE, 2, 450)], fiado(JULIO), 900);
    let r = casa.llega(&dueno_1, &v20, cuando).await;
    con_datos(&r, 201, 20, 900, &[LECHE], Some(900));
    let vende_3 = casa.entra(VENDEDOR, 3, casa.el(2, 8, 0)).await;
    let r = pagar(&casa.app, &dueno_1, JULIO, 1, 900, "efectivo").await;
    r.json(201);
    let paga = casa.el(3, 9, 0);
    casa.ubica(paga).await;

    let r = pedir(
        &casa.app,
        "GET",
        "/v1/dueno/celulares",
        Some(&dueno_1),
        None,
    )
    .await;
    let r = r.json(200);
    let abiertos = r["celulares"].as_array().unwrap();
    let el_3 = abiertos.iter().find(|c| c["este"] == false).unwrap();
    let ruta = format!("/v1/dueno/celulares/{}", el_3["id"].as_str().unwrap());
    let r = pedir(&casa.app, "DELETE", &ruta, Some(&dueno_1), None).await;
    r.json(200);
    let cierre = casa.el(3, 12, 0);
    casa.ubica(cierre).await;
    let r = cambiar_pin(&casa.app, &dueno_1, PIN, PIN_NUEVO).await;
    assert_eq!(r.estado, 204, "{}", r.texto);
    casa.ubica(casa.el(3, 12, 5)).await;

    let leche_y_algo = [linea(LECHE, 1, 450), otro_monto(120)];
    let v1 = venta(1, casa.el(1, 17, 0), &leche_y_algo, efectivo(1_000), 570);
    let v2 = venta(
        2,
        casa.el(2, 17, 0),
        &[por_peso(PAPA, 1_700, 400)],
        fiado(JULIO),
        680,
    );
    let v3 = venta(3, casa.el(3, 11, 30), &[linea(PAN, 3, 30)], yape(), 80);
    let v4 = venta(
        4,
        casa.el(3, 15, 0),
        &[linea(GASEOSA, 1, 300)],
        tarjeta(),
        300,
    );
    for v in [&v1, &v4] {
        casa.no_entra(&dueno_3, v, LO_CERRO_EL_DUENO).await;
    }
    let cuando = casa.el(4, 9, 0);
    for (v, total) in [(&v1, 570), (&v2, 680), (&v3, 90), (&v4, 300)] {
        sin_datos(&casa.llega(&vende_3, v, cuando).await, 201, v.v, total);
    }
    casa.afuera(&vende_3, LO_CERRO_EL_DUENO).await;
    // La primera es de un día en que ahí solo había entrado el dueño.
    casa.son_de(CELULAR, &[1, 20]).await;
    casa.son_de(VENDEDOR, &[2, 3, 4]).await;
    // Ya no debía nada: la fiada de antes sube la deuda, y su última vez sigue siendo el pago.
    assert_eq!(casa.debe(&dueno_1, JULIO).await, (680, Some(paga)));

    let antes = [tras_un_cierre(cierre, false)];
    let despues = [tras_un_cierre(cierre, true)];
    let de_v3 = [tras_un_cierre(cierre, false), total_distinto(80)];
    let hasta = casa
        .marcadas(
            &dueno_1,
            &[
                v4.sale(300, &despues),
                v3.sale(90, &de_v3),
                v2.sale(680, &antes),
                v1.sale(570, &antes),
            ],
        )
        .await;
    assert_eq!(casa.revisa(&dueno_1, hasta).await, 0);

    // Aparece, y el vendedor entra con su PIN de siempre. La última es de cuatro días después.
    let otra_vez_3 = casa.entra(VENDEDOR, 3, casa.el(7, 10, 0)).await;
    let v5 = venta(
        5,
        casa.el(3, 11, 0),
        &[linea(PAN, 10, 30)],
        efectivo(500),
        300,
    );
    let v6 = venta(
        6,
        casa.el(3, 20, 0),
        &[linea(GASEOSA, 1, 300)],
        tarjeta(),
        300,
    );
    let v7 = venta(7, casa.el(6, 11, 0), &[linea(LECHE, 1, 450)], yape(), 450);
    let v8 = venta(8, casa.el(6, 12, 10), &[linea(LECHE, 1, 450)], yape(), 450);
    let v9 = venta(9, casa.el(7, 10, 30), &[linea(PAN, 1, 30)], yape(), 30);
    let v10 = venta(
        10,
        casa.el(3, 16, 0),
        &[otro_monto(250)],
        efectivo(250),
        250,
    );
    let cuando = casa.el(7, 10, 31);
    let r = casa.llega(&otra_vez_3, &v2, cuando).await;
    con_datos(&r, 200, 2, 680, &[PAPA], Some(680));
    for (v, total, de) in [
        (&v5, 300, PAN),
        (&v6, 300, GASEOSA),
        (&v7, 450, LECHE),
        (&v9, 30, PAN),
    ] {
        let r = casa.llega(&otra_vez_3, v, cuando).await;
        con_datos(&r, 201, v.v, total, &[de], None);
    }
    casa.no_entra(&otra_vez_3, &v8, FUERA_DE_PLAZO).await;
    casa.no_entra(&vende_3, &v8, FUERA_DE_PLAZO).await;
    casa.son_de(VENDEDOR, &[5, 9]).await;
    // El token cerrado sigue sirviendo solo para eso, y repetir no cambia lo que ya entró.
    let r = casa.llega(&vende_3, &v10, cuando).await;
    sin_datos(&r, 201, 10, 250);
    sin_datos(&casa.llega(&vende_3, &v5, cuando).await, 200, 5, 300);
    casa.afuera(&vende_3, LO_CERRO_EL_DUENO).await;

    casa.marcadas(
        &dueno_1,
        &[
            v10.sale(250, &despues),
            v7.sale(450, &despues),
            v6.sale(300, &despues),
            v4.sale(300, &despues).revisada(),
            v3.sale(90, &de_v3).revisada(),
            v2.sale(680, &antes).revisada(),
            v1.sale(570, &antes).revisada(),
        ],
    )
    .await;
    casa.quedan(
        &dueno_1,
        &[(LECHE, 36), (PAPA, 28_300), (PAN, 86), (GASEOSA, 10)],
    )
    .await;
    for (dia, suma) in [
        (1, [2, 1_470, 0, 0]),
        (2, [1, 680, 0, 0]),
        (3, [5, 1_240, 0, 0]),
        (4, [0, 0, 0, 0]),
        (6, [1, 450, 0, 0]),
        (7, [1, 30, 0, 0]),
    ] {
        assert_eq!(casa.suma(&dueno_1, dia).await, suma, "día {dia}");
    }
}

/// Negocio. Al celular del vendedor le cambian la hora varias veces mientras el dueño cuenta, sube
/// precios y pasa el pan a kilo. Lo que decide el orden, el día y los motivos es la hora de verdad,
/// no la que marcaba (CA-1, CA-9, CA-10 y CA-15 en lo que ya hacía la 006).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_reloj_que_cada_uno_corrige(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion, "negocio").await;
    let dueno = casa.entra(CELULAR, 1, casa.el(1, 7, 0)).await;
    let vende = casa.entra(VENDEDOR, 2, casa.el(1, 7, 30)).await;

    // Se vendió antes de contar, aunque el celular dice que después; y la otra, al revés.
    let v1 = venta(
        1,
        casa.el(3, 9, 0),
        &[linea(LECHE, 2, 450)],
        efectivo(1_000),
        900,
    );
    let v1 = v1.con_reloj(5 * HORA);
    let v2 = venta(2, casa.el(3, 10, 30), &[linea(LECHE, 1, 450)], yape(), 450);
    let v2 = v2.con_reloj(-5 * HORA);
    let cuando = casa.el(3, 10, 0);
    casa.cuenta(&dueno, 1, correccion(LECHE, 40, 37, Some("conteo")), cuando)
        .await;
    casa.llega(&vende, &v1, casa.el(3, 11, 0)).await.json(201);
    casa.llega(&vende, &v2, casa.el(3, 11, 10)).await.json(201);
    casa.quedan(&dueno, &[(LECHE, 34)]).await;

    // Cerca de la medianoche. Hasta 5 minutos vale lo que decía el celular, y con ella su día.
    let una = [linea(GASEOSA, 1, 300)];
    let v3 = venta(3, casa.el(3, 23, 57), &una, yape(), 300).con_reloj(4 * MIN);
    let v4 = venta(4, casa.el(4, 0, 2), &una, yape(), 300).con_reloj(-4 * MIN);
    let cuando = casa.el(4, 7, 0);
    casa.llega(&vende, &v3, cuando).await.json(201);
    casa.llega(&vende, &v4, cuando).await.json(201);
    let v5 = venta(5, casa.el(4, 23, 55), &una, fiado(ROSA), 300).con_reloj(7 * MIN);
    let r = casa.llega(&vende, &v5, casa.el(5, 7, 50)).await;
    con_datos(&r, 201, 5, 300, &[GASEOSA], Some(300));

    // El pan pasa a kilo y se cuenta. Lo vendido por unidad ya no se resta: contar no lo toca.
    casa.cambia(&dueno, PAN, "kilo", 500, casa.el(4, 15, 0))
        .await;
    let cuando = casa.el(4, 15, 10);
    casa.cuenta(&dueno, 2, conteo_por_kilo(PAN, 0, 5_000, None), cuando)
        .await;
    let panes_y_leche = [linea(PAN, 10, 30), linea(LECHE, 1, 450)];
    let v6 = venta(6, casa.el(4, 14, 0), &panes_y_leche, tarjeta(), 750);
    let r = casa.llega(&vende, &v6, casa.el(5, 8, 0)).await;
    con_datos(&r, 201, 6, 750, &[PAN, LECHE], None);
    casa.quedan(&dueno, &[(PAN, 5_000), (LECHE, 33)]).await;

    // El arroz nadie lo contó: queda en −2, llegan 10 y son 10. Eso no es contar.
    let cuando = casa.el(5, 9, 0);
    let v7 = venta(7, cuando, &[linea(ARROZ, 2, 560)], efectivo(2_000), 1_120);
    casa.llega(&vende, &v7, cuando).await.json(201);
    casa.quedan(&dueno, &[(ARROZ, -2)]).await;
    recibir(&casa.app, &vende, 1, llegada(ARROZ, 10))
        .await
        .json(201);
    casa.ubica(casa.el(5, 12, 0)).await;
    let v8 = venta(8, casa.el(5, 10, 0), &[linea(ARROZ, 1, 560)], yape(), 560);
    casa.llega(&vende, &v8, casa.el(5, 13, 0)).await.json(201);
    casa.quedan(&dueno, &[(ARROZ, 9)]).await;

    // Una grande sin señal. Después se cuenta todo, también lo que estaba bien, y suben los precios.
    // Las dos pesadas de 150 g son 0.60 cada una.
    let muchas = [
        por_peso(PAPA, 150, 400),
        linea(GASEOSA, 1, 300),
        por_peso(PAPA, 150, 400),
        linea(ARROZ, 1, 560),
        linea(LECHE, 2, 450),
        linea(GASEOSA, 1, 300),
    ];
    let v9 = venta(9, casa.el(5, 20, 0), &muchas, tarjeta(), 2_180);
    let cuando = casa.el(5, 22, 0);
    let papas = conteo_por_kilo(PAPA, 30_000, 29_000, Some("se_malogro"));
    casa.cuenta(&dueno, 3, papas, cuando).await;
    for (c, cuerpo) in [
        (4, correccion(GASEOSA, 9, 9, Some("conteo"))),
        (5, correccion(LECHE, 33, 30, Some("uso_propio"))),
        (6, correccion(ARROZ, 9, 8, Some("mal_anotado"))),
    ] {
        casa.cuenta(&dueno, c, cuerpo, cuando).await;
    }
    let cuando = casa.el(6, 8, 0);
    for (n, por, precio) in [
        (LECHE, "unidad", 480),
        (PAPA, "kilo", 450),
        (GASEOSA, "unidad", 350),
        (ARROZ, "unidad", 600),
    ] {
        casa.cambia(&dueno, n, por, precio, cuando).await;
    }
    let cuando = casa.el(6, 9, 0);
    let r = casa.llega(&vende, &v9, cuando).await;
    con_datos(&r, 201, 9, 2_180, &[PAPA, GASEOSA, ARROZ, LECHE], None);
    casa.quedan(
        &dueno,
        &[(PAPA, 28_700), (GASEOSA, 7), (ARROZ, 7), (LECHE, 28)],
    )
    .await;
    // Repetida con el reloj ya cambiado, sigue siendo la misma y a la misma hora.
    let otra_vez = con(v9.cuerpo(), "reloj", reloj() + 2 * DIA);
    let r = vender(&casa.app, &vende, 9, otra_vez).await;
    con_datos(&r, 200, 9, 2_180, &[PAPA, GASEOSA, ARROZ, LECHE], None);

    casa.anula(&dueno, 9, casa.el(6, 10, 0)).await;
    casa.quedan(
        &dueno,
        &[(PAPA, 29_000), (GASEOSA, 9), (ARROZ, 8), (LECHE, 30)],
    )
    .await;
    let de_v9 = [
        precio_distinto(
            &[
                ("Papa inventada", "kilo", 400, 450),
                ("Gaseosa inventada", "unidad", 300, 350),
                ("Arroz inventado", "unidad", 560, 600),
            ],
            1,
        ),
        llego_tras_contar(
            &[
                ("Papa inventada", "kilo", 300),
                ("Gaseosa inventada", "unidad", 2),
                ("Arroz inventado", "unidad", 1),
            ],
            1,
        ),
    ];
    let de_v6 = json!({
        "motivo": "forma_cambiada", "mas": 0,
        "productos": [{ "nombre": "Pan inventado", "se_vendio_por": "unidad" }],
    });
    let de_v1 = [
        hora_corregida(casa.el(3, 14, 0)),
        llego_tras_contar(&[("Leche inventada", "unidad", 2)], 0),
    ];
    casa.marcadas(
        &dueno,
        &[
            v9.sale(2_180, &de_v9).anulada(),
            v6.sale(750, &[de_v6]),
            v5.sale(300, &[hora_corregida(casa.el(5, 0, 2))]),
            v2.sale(450, &[hora_corregida(casa.el(3, 5, 30))]),
            v1.sale(900, &de_v1),
        ],
    )
    .await;
    for (dia, suma) in [
        (3, [3, 1_650, 0, 0]),
        (4, [3, 1_350, 0, 0]),
        (5, [2, 1_680, 1, 2_180]),
        (6, [0, 0, 0, 0]),
    ] {
        assert_eq!(casa.suma(&dueno, dia).await, suma, "día {dia}");
    }
}

/// Básico. Los dos celulares entregan a la vez, cada uno dos veces, mientras el dueño va revisando.
/// Cada venta entra una vez, y ninguna que llegó después de lo que vio queda como revisada (CA-3,
/// CA-10 y CA-11, con todo cruzado).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_noche_en_que_volvio_la_senal(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion, "basico").await;
    let cerrado = casa.entra(CELULAR, 1, casa.el(1, 8, 0)).await;
    let cierre = casa.el(3, 12, 0);
    let abierto = casa.entra(CELULAR, 2, cierre).await;

    // Del 1 al 14, en el cerrado y después del cierre. Del 15 al 28, en el abierto: las pares dicen
    // otro total.
    let del_cerrado: Vec<_> = (1..=14)
        .map(|v| {
            let hecha = casa.el(3, 13, 0) + i64::from(v) * 10 * MIN;
            if v == 14 {
                venta(v, hecha, &[linea(LECHE, 1, 450)], fiado(ROSA), 450)
            } else {
                venta(v, hecha, &[linea(PAN, 1, 30)], yape(), 30)
            }
        })
        .collect();
    let del_abierto: Vec<_> = (15..=28)
        .map(|v| {
            let hecha = casa.el(3, 14, 0) + i64::from(v) * 10 * MIN;
            let declara = if v % 2 == 0 { 100 } else { 300 };
            venta(v, hecha, &[linea(GASEOSA, 1, 300)], tarjeta(), declara)
        })
        .collect();

    let envia = async |token: &str, ventas: &[Venta]| {
        let mut estados = Vec::new();
        for v in ventas {
            let r = vender(&casa.app, token, v.v, v.cuerpo()).await;
            estados.push(r.estado);
        }
        estados
    };
    let revisa = async || {
        let mut vistas = 0;
        for _ in 0..8 {
            let r = casa.pide_marcadas(&abierto, None).await.json(200);
            let hasta = r["hasta"].as_i64().unwrap();
            assert!(hasta >= vistas, "retrocedió de {vistas} a {hasta}");
            vistas = hasta;
            casa.revisa(&abierto, vistas).await;
        }
        vistas
    };
    let (a, otra_a, b, otra_b, vistas) = tokio::join!(
        envia(&cerrado, &del_cerrado),
        envia(&cerrado, &del_cerrado),
        envia(&abierto, &del_abierto),
        envia(&abierto, &del_abierto),
        revisa(),
    );
    casa.ubica(casa.el(3, 21, 0)).await;
    for (una, otra) in a.iter().zip(&otra_a).chain(b.iter().zip(&otra_b)) {
        let mut dos = [*una, *otra];
        dos.sort_unstable();
        assert_eq!(dos, [200, 201]);
    }

    // Son 21: las 14 del cerrado y 7 del abierto. Primero la última que llegó.
    let versiones = casa
        .prueba
        .filas("SELECT id || ' ' || version FROM ventas ORDER BY version DESC")
        .await;
    let por_id = |v: u32| versiones.iter().find(|f| f.starts_with(&venta_id(v)));
    let de = |v: u32| -> i64 {
        let fila = por_id(v).unwrap();
        fila.split(' ').nth(1).unwrap().parse().unwrap()
    };
    let mut raras: Vec<u32> = (1..=14).chain((16..=28).step_by(2)).collect();
    raras.sort_unstable_by_key(|&v| -de(v));
    let espera: Vec<_> = raras
        .iter()
        .map(|&v| {
            let motivo = if v <= 14 {
                tras_un_cierre(cierre, true)
            } else {
                total_distinto(100)
            };
            json!([venta_id(v), de(v) > vistas, [motivo]])
        })
        .collect();
    let ver = |r: &Value| -> Vec<Value> {
        let ventas = r["ventas"].as_array().unwrap();
        ventas
            .iter()
            .map(|v| json!([v["venta"]["id"], v["nueva"], v["motivos"]]))
            .collect()
    };
    let primera = casa.pide_marcadas(&abierto, None).await.json(200);
    assert_eq!(ver(&primera), espera[..20]);
    assert_eq!(
        (&primera["hay_mas"], &primera["hasta"]),
        (&json!(true), &json!(de(raras[0])))
    );
    let faltan = raras.iter().filter(|&&v| de(v) > vistas).count();
    assert_eq!(primera["nuevas"], faltan);
    let segunda = casa
        .pide_marcadas(&abierto, Some(&venta_id(raras[19])))
        .await
        .json(200);
    assert_eq!(ver(&segunda), espera[20..]);
    assert_eq!(
        (&segunda["hay_mas"], &segunda["nuevas"]),
        (&json!(false), &json!(faltan))
    );

    // Trece panes, una leche y catorce gaseosas de doce que había. Vale el total del servidor.
    casa.quedan(&abierto, &[(PAN, 87), (LECHE, 39), (GASEOSA, -2)])
        .await;
    assert_eq!(casa.debe(&abierto, ROSA).await.0, 450);
    assert_eq!(casa.suma(&abierto, 3).await, [28, 5_040, 0, 0]);

    // Las mira todas. Al día siguiente el cerrado saca una más, y es la única nueva.
    assert_eq!(casa.revisa(&abierto, de(raras[0])).await, 0);
    let v29 = venta(29, casa.el(4, 9, 0), &[otro_monto(200)], efectivo(500), 200);
    let r = casa.llega(&cerrado, &v29, casa.el(4, 10, 0)).await;
    sin_datos(&r, 201, 29, 200);
    let r = casa.pide_marcadas(&abierto, None).await.json(200);
    assert_eq!(
        (&r["nuevas"], &r["ventas"][0]["nueva"]),
        (&json!(1), &json!(true))
    );
    assert_eq!(r["ventas"][1]["nueva"], false);
    assert_eq!(casa.revisa(&abierto, de(raras[0])).await, 1);
}
