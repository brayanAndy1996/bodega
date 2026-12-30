//! Escenarios de la spec 020: cada uno junta varias reglas, como en el año de un administrador que cobra
//! a muchas bodegas mientras ellas venden. Al final se compara la base con una cuenta hecha aparte.
//!
//! Escritos desde `contrato/valores.md`, con datos inventados. La cuenta de aquí suma sus fechas con sus
//! propias funciones, y las que importan van además escritas a mano. Los años son 2024 y 2025, que ya
//! pasaron: la base no guarda una venta hecha después de la hora de verdad.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;

use axum::Router;
use comun::panel::*;
use comun::vendedores::SIN_VENDEDORES_POR_EL_PLAN;
use comun::*;
use datos::Base;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

// --- El calendario de la cuenta aparte ---

/// Los días desde el 1970-01-01 hasta esa fecha.
fn dia_de(anio: i64, mes: i64, dia: i64) -> i64 {
    let meses = anio * 12 + mes - 1 - 2;
    // El año empieza en marzo: así el día que sobra en los bisiestos queda al final.
    let (anio, desde_marzo) = (meses / 12, meses % 12);
    365 * anio + anio / 4 - anio / 100 + anio / 400 + (153 * desde_marzo + 2) / 5 + dia - 719_469
}

fn dia(texto: &str) -> i64 {
    let partes: Vec<i64> = texto.split('-').map(|n| n.parse().unwrap()).collect();
    dia_de(partes[0], partes[1], partes[2])
}

/// Año, mes y día de ese número.
fn fecha(numero: i64) -> (i64, i64, i64) {
    let mut anio = 1970 + numero / 366;
    while dia_de(anio + 1, 1, 1) <= numero {
        anio += 1;
    }
    let mes = (1..=12).rev().find(|m| dia_de(anio, *m, 1) <= numero);
    let mes = mes.unwrap();
    (anio, mes, numero - dia_de(anio, mes, 1) + 1)
}

fn escrito(numero: i64) -> String {
    let (anio, mes, dia) = fecha(numero);
    format!("{anio:04}-{mes:02}-{dia:02}")
}

/// El mismo día, esos meses después; si ese mes no lo tiene, el último que tenga.
fn mas_meses(numero: i64, meses: i64) -> i64 {
    let (anio, mes, dia) = fecha(numero);
    let van = anio * 12 + mes - 1 + meses;
    let primero = dia_de(van / 12, van % 12 + 1, 1);
    let siguiente = dia_de((van + 1) / 12, (van + 1) % 12 + 1, 1);
    (primero + dia - 1).min(siguiente - 1)
}

/// Esa hora de Lima, como «2024-03-05 18:00:00», en milisegundos desde 1970.
fn ms(hora: &str) -> i64 {
    let (fecha, reloj) = hora.split_once(' ').unwrap();
    let partes: Vec<i64> = reloj.split(':').map(|n| n.parse().unwrap()).collect();
    let segundos = (partes[0] + 5) * 3_600 + partes[1] * 60 + partes[2];
    dia(fecha) * DIA + segundos * 1_000
}

// --- La cuenta aparte ---

/// Un pago como lo apunta el administrador en su cuaderno.
#[derive(Clone)]
struct Apunte {
    a: u32,
    quien: &'static str,
    plan: &'static str,
    meses: i64,
    monto: i64,
    /// El último día que dejó cubierto.
    queda: i64,
    /// El plan y lo pagado que había.
    antes: (&'static str, Option<i64>),
    deshecho: bool,
}

/// Una bodega en el cuaderno. Los días son los últimos cubiertos, enteros.
#[derive(Clone)]
struct Hoja {
    nombre: String,
    plan: &'static str,
    prueba: i64,
    pagado: Option<i64>,
    registrada: i64,
    pagos: Vec<Apunte>,
}

impl Hoja {
    fn ultimo(&self) -> i64 {
        self.pagado.map_or(self.prueba, |p| p.max(self.prueba))
    }

    fn estado(&self, hoy: i64) -> &'static str {
        if self.pagado.is_some_and(|p| hoy <= p) {
            "activa"
        } else if hoy <= self.prueba {
            "prueba"
        } else if hoy <= self.ultimo() + 5 {
            "gracia"
        } else {
            "solo_ver"
        }
    }

    /// El último día si se activa hoy por esos meses, o nada si pasa del tope.
    fn si_activa(&self, hoy: i64, meses: i64) -> Option<i64> {
        let desde = if self.estado(hoy) == "solo_ver" {
            hoy
        } else {
            self.ultimo() + 1
        };
        let hasta = mas_meses(desde, meses);
        (hasta <= mas_meses(hoy, 24)).then_some(hasta - 1)
    }

    /// Cómo quedaría sin el último pago que vale.
    fn sin_el_ultimo(&self) -> Option<(u32, Self)> {
        let ultimo = self.pagos.iter().rposition(|p| !p.deshecho)?;
        let mut antes = self.clone();
        antes.pagos[ultimo].deshecho = true;
        (antes.plan, antes.pagado) = antes.pagos[ultimo].antes;
        Some((self.pagos[ultimo].a, antes))
    }

    /// Como la dice la lista.
    fn en_lista(&self, n: u32, hoy: i64) -> Value {
        json!({
            "id": bodega_id(n), "nombre": self.nombre, "celular": celular_de(n), "plan": self.plan,
            "estado": self.estado(hoy), "ultimo_dia": escrito(self.ultimo()),
            "registrada": escrito(self.registrada),
        })
    }

    /// Como la dice su ficha, sin el día en que se anotó cada pago: ese lo pone la hora de verdad.
    fn ficha(&self, n: u32, hoy: i64) -> Value {
        let si_activas = (1..=12).map_while(|meses| self.si_activa(hoy, meses));
        let deshacer = self.sin_el_ultimo().map(|(a, antes)| {
            json!({
                "activacion_id": activacion_id(a), "plan": antes.plan, "estado": antes.estado(hoy),
                "ultimo_dia": escrito(antes.ultimo()),
            })
        });
        let pagos = self.pagos.iter().rev().take(24).map(|p| {
            json!({
                "id": activacion_id(p.a), "administrador": p.quien, "plan": p.plan, "meses": p.meses,
                "monto": p.monto, "ultimo_dia": escrito(p.queda), "deshecha": p.deshecho,
            })
        });
        json!({
            "bodega": self.en_lista(n, hoy),
            "si_activas": si_activas.map(escrito).collect::<Vec<_>>(),
            "deshacer": deshacer,
            "activaciones": pagos.collect::<Vec<_>>(),
        })
    }
}

/// La ficha que respondió el servidor, para compararla con [`Hoja::ficha`].
#[track_caller]
fn ficha_de(respuesta: &Respuesta) -> Value {
    let mut ficha = respuesta.json(200);
    ficha["deshacer"] = ficha["deshacer"].take();
    for pago in ficha["activaciones"].as_array_mut().unwrap() {
        let dia = pago.as_object_mut().unwrap().remove("dia");
        assert!(dia.is_some_and(|d| d.is_string()), "{}", respuesta.texto);
    }
    ficha
}

/// Quién paga qué: bodega, pago, plan, meses y céntimos.
type Pago = (u32, u32, &'static str, i64, i64);

/// El panel con su administrador, la hora que cree la base y el cuaderno donde se apunta todo aparte.
struct Mundo {
    app: Router,
    token: String,
    hoy: i64,
    hojas: BTreeMap<u32, Hoja>,
    /// Lo que debe decir el libro, como [`Prueba::libro_de_pagos`].
    libro: Vec<String>,
    /// Lo que debe decir la bitácora, como [`Prueba::bitacora_del_panel`].
    bitacora: Vec<String>,
    prueba: Prueba,
}

impl Mundo {
    async fn nuevo(conexion: PgConnectOptions, hora: &str) -> Self {
        let prueba = Prueba::nueva(conexion);
        let token = prueba.con_administrador().await;
        let mut mundo = Self {
            app: prueba.servidor_con_reloj().await,
            token,
            hoy: 0,
            hojas: BTreeMap::new(),
            libro: vec![],
            bitacora: vec![],
            prueba,
        };
        mundo.son_las(hora).await;
        mundo
    }

    async fn son_las(&mut self, hora: &str) {
        self.prueba.son_las(hora).await;
        self.hoy = dia(&hora[..10]);
    }

    /// Una bodega como queda al registrarse: en Negocio, con 15 días de prueba después del primero.
    async fn registra(&mut self, n: u32, nombre: &str, registrada: &str) {
        let hoja = Hoja {
            nombre: nombre.to_owned(),
            plan: "negocio",
            prueba: dia(registrada) + 15,
            pagado: None,
            registrada: dia(registrada),
            pagos: vec![],
        };
        self.siembra(n, hoja).await;
    }

    async fn siembra(&mut self, n: u32, hoja: Hoja) {
        let pagado = hoja.pagado.map(escrito);
        let sembrada = Sembrada {
            n,
            nombre: &hoja.nombre,
            plan: hoja.plan,
            prueba: &escrito(hoja.prueba),
            pagado: pagado.as_deref(),
            registrada: &escrito(hoja.registrada),
        };
        self.prueba.sembrar(&sembrada).await;
        self.hojas.insert(n, hoja);
    }

    fn esperada(&self, n: u32) -> Value {
        self.hojas[&n].ficha(n, self.hoy)
    }

    /// La ficha de la bodega es la del cuaderno.
    async fn mira(&self, n: u32) {
        let vista = ver_bodega(&self.app, &self.token, n).await;
        let hoy = escrito(self.hoy);
        assert_eq!(ficha_de(&vista), self.esperada(n), "bodega {n}, el {hoy}");
    }

    /// El cuerpo que envía el panel, con el día que dice el cuaderno.
    fn cuerpo(&self, (n, _, plan, meses, monto): Pago) -> Value {
        let queda = self.hojas[&n].si_activa(self.hoy, meses);
        datos_de_activacion(plan, meses, monto, &escrito(queda.unwrap()))
    }

    /// Lo apunta en el cuaderno.
    fn apunta(&mut self, quien: &'static str, (n, a, plan, meses, monto): Pago) {
        let hoy = self.hoy;
        let hoja = self.hojas.get_mut(&n).unwrap();
        let queda = hoja.si_activa(hoy, meses).unwrap();
        hoja.pagos.push(Apunte {
            a,
            quien,
            plan,
            meses,
            monto,
            queda,
            antes: (hoja.plan, hoja.pagado),
            deshecho: false,
        });
        (hoja.plan, hoja.pagado) = (plan, Some(queda));
        self.libro.push(format!("{n}|{a}|{meses}|{monto}|{plan}|-"));
        self.bitacora
            .push(format!("{quien}|bodega_activada|{n:04}|{a:04}|-|{monto}"));
    }

    /// Tacha en el cuaderno el último pago de la bodega, que tiene que ser ese.
    fn tacha(&mut self, quien: &str, n: u32, a: u32) {
        let (ultimo, antes) = self.hojas[&n].sin_el_ultimo().unwrap();
        assert_eq!(ultimo, a, "el cuaderno tiene otro por último");
        self.libro.push(format!("{n}|-|-|-|{}|{a}", antes.plan));
        self.hojas.insert(n, antes);
        self.bitacora
            .push(format!("{quien}|activacion_deshecha|{n:04}|{a:04}|-|-"));
    }

    /// Activa, y queda hasta `queda`, que va escrito a mano.
    async fn paga(&mut self, pago: Pago, queda: &str) {
        let (n, a, ..) = pago;
        let cuerpo = self.cuerpo(pago);
        assert_eq!(cuerpo["ultimo_dia"], queda, "el cuaderno, en {n} y {a}");
        let r = activar(&self.app, &self.token, (n, a), cuerpo).await;
        self.apunta(EJEMPLO, pago);
        assert_eq!(ficha_de(&r), self.esperada(n), "pago {a} de la bodega {n}");
    }

    /// Deshace el último pago. Queda en ese plan, estado y día, escritos a mano.
    async fn deshace(&mut self, n: u32, a: u32, queda: [&str; 3]) {
        let r = deshacer(&self.app, &self.token, (n, a)).await;
        self.tacha(EJEMPLO, n, a);
        let ficha = ficha_de(&r);
        assert_eq!(ficha, self.esperada(n), "pago {a} de la bodega {n}");
        let dice = ["plan", "estado", "ultimo_dia"].map(|c| ficha["bodega"][c].as_str().unwrap());
        assert_eq!(dice, queda, "pago {a} de la bodega {n}");
    }

    /// Las tablas son las del cuaderno: el plan y la fecha de cada bodega, cada pago con quién lo anotó,
    /// y la bitácora.
    async fn cuadra(&self) {
        assert_eq!(self.prueba.libro_de_pagos().await, self.libro);
        // Con tantas filas, la base no las devuelve como se escribieron: el orden ya lo dice el libro.
        let mut anotado = self.prueba.bitacora_del_panel().await;
        let mut esperado = self.bitacora.clone();
        anotado.sort();
        esperado.sort();
        assert_eq!(anotado, esperado);
        for (n, hoja) in &self.hojas {
            let pagado = hoja.pagado.map_or("-".to_owned(), escrito);
            let esperada = format!("{}|{pagado}", hoja.plan);
            assert_eq!(self.prueba.suscripcion(*n).await, esperada, "bodega {n}");
        }
    }

    /// Lo cobrado a cada bodega, sin lo deshecho: `bodega|pagos|céntimos`.
    async fn cobrado(&self) -> Vec<String> {
        self.prueba
            .filas(
                "SELECT concat_ws('|', right(p.bodega_id::text, 4)::int, count(*), sum(p.monto))
                   FROM pagos_suscripcion p
                  WHERE p.deshace IS NULL AND NOT EXISTS (
                        SELECT FROM pagos_suscripcion d
                         WHERE d.bodega_id = p.bodega_id AND d.deshace = p.id)
                  GROUP BY p.bodega_id ORDER BY p.bodega_id",
            )
            .await
    }
}

/// Un segundo servidor sobre la misma base y con su misma hora: no comparte las filas de espera.
fn otro_servidor(conexion: &PgConnectOptions) -> Router {
    let grupo = |rol, maximo| {
        let conexion = conexion.clone().username(rol);
        PgPoolOptions::new()
            .max_connections(maximo)
            .connect_lazy_with(conexion.options([("search_path", "reloj,pg_catalog,public")]))
    };
    let base = Base::desde_grupos(grupo("mb_tienda", 4), grupo("mb_plataforma", 8));
    servidor::rutas(base, ajustes(CLAVE)).unwrap()
}

// --- El año de cuatro bodegas ---

/// Cuatro bodegas durante todo el 2024, que es bisiesto. La 1 paga cada mes por adelantado y su prueba
/// acaba un fin de mes; la 2 paga el último día de la gracia y a veces se pasa; la 3 paga años enteros
/// hasta que ya no cabe más; y con la 4 el administrador se equivoca y lo arregla semanas después. Cada
/// vez que se anota algo se miran las cuatro.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cuatro_bodegas_pagan_un_ano_cada_una_a_su_modo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let mut m = Mundo::nuevo(conexion, "2024-01-16 11:00:00").await;
    m.registra(1, "Bodega Fin de Mes", "2024-01-16").await;
    m.registra(2, "Bodega Última Hora", "2024-01-15").await;
    m.registra(3, "Bodega Previsora", "2024-01-15").await;
    m.registra(4, "Bodega Borrones", "2024-01-16").await;

    /// Lo que se hace ese día.
    enum Hace {
        Paga(Pago, &'static str),
        Deshace(u32, u32, [&'static str; 3]),
        /// Ya no cabe ni un mes: 422, y no cambia nada.
        NoCabe(u32),
        /// Repite un pago que ya se guardó, con ese día: 200 y no cambia nada.
        Repite(Pago, &'static str),
    }
    use Hace::{Deshace, NoCabe, Paga, Repite};
    let ano = [
        (
            "2024-01-20 09:00:00",
            vec![
                Paga((1, 101, "negocio", 1, 5_000), "2024-02-29"),
                Paga((3, 301, "negocio", 12, 54_000), "2025-01-30"),
                // Eran 1 mes, y tocó 12.
                Paga((4, 401, "basico", 12, 3_000), "2025-01-31"),
            ],
        ),
        // La 2: del 30 de enero, cinco días de gracia.
        (
            "2024-02-04 23:59:59",
            vec![Paga((2, 201, "basico", 1, 3_000), "2024-02-28")],
        ),
        (
            "2024-02-10 10:00:00",
            vec![
                Paga((3, 302, "negocio", 12, 54_000), "2026-01-30"),
                NoCabe(3),
            ],
        ),
        (
            "2024-02-20 10:00:00",
            vec![Paga((1, 102, "negocio", 1, 5_000), "2024-03-31")],
        ),
        // Un día antes no cabe. Al siguiente, justo uno.
        (
            "2024-02-27 23:59:59",
            vec![
                NoCabe(3),
                Repite((3, 302, "negocio", 12, 54_000), "2026-01-30"),
            ],
        ),
        (
            "2024-02-28 00:00:00",
            vec![
                Paga((3, 303, "basico", 1, 3_000), "2026-02-27"),
                NoCabe(3),
                Repite((3, 301, "negocio", 12, 54_000), "2025-01-30"),
            ],
        ),
        // Con el 29 de febrero en medio, la gracia de la 2 acaba el 4 de marzo.
        (
            "2024-03-04 23:59:59",
            vec![Paga((2, 202, "basico", 1, 3_000), "2024-03-28")],
        ),
        // Casi dos meses después se da cuenta: la 4 nunca pagó esos 12 meses.
        (
            "2024-03-15 16:30:00",
            vec![
                Deshace(4, 401, ["negocio", "solo_ver", "2024-01-31"]),
                Paga((4, 402, "basico", 1, 300), "2024-04-14"),
            ],
        ),
        // Y puso S/ 3.00 en lugar de S/ 30.00: lo arregla en el momento, y la fecha es la misma.
        (
            "2024-03-15 16:35:00",
            vec![
                Deshace(4, 402, ["negocio", "solo_ver", "2024-01-31"]),
                Paga((4, 403, "basico", 1, 3_000), "2024-04-14"),
            ],
        ),
        (
            "2024-03-25 10:00:00",
            vec![Paga((1, 103, "negocio", 1, 5_000), "2024-04-30")],
        ),
        (
            "2024-04-02 08:00:00",
            vec![Paga((2, 203, "basico", 1, 3_000), "2024-04-28")],
        ),
        // La 4 sube a Negocio con días pagados: vale enseguida y no los pierde.
        (
            "2024-04-10 12:00:00",
            vec![Paga((4, 404, "negocio", 2, 10_000), "2024-06-14")],
        ),
        (
            "2024-04-25 10:00:00",
            vec![Paga((1, 104, "negocio", 1, 5_000), "2024-05-31")],
        ),
        (
            "2024-05-03 23:00:00",
            vec![Paga((2, 204, "basico", 1, 3_000), "2024-05-28")],
        ),
        // Tres meses juntos dan lo mismo que de uno en uno.
        (
            "2024-05-31 23:59:59",
            vec![Paga((1, 105, "negocio", 3, 15_000), "2024-08-31")],
        ),
        // La 4 no quiso seguir en Negocio: se deshace con la gracia ya vencida para lo de antes.
        (
            "2024-06-01 09:00:00",
            vec![
                Deshace(4, 404, ["basico", "solo_ver", "2024-04-14"]),
                Paga((4, 405, "basico", 1, 0), "2024-06-30"),
            ],
        ),
        // La 2 desapareció tres meses, y vuelve un 29.
        (
            "2024-08-29 18:00:00",
            vec![
                Paga((2, 205, "basico", 1, 3_000), "2024-09-28"),
                Repite((2, 204, "basico", 1, 3_000), "2024-05-28"),
            ],
        ),
        (
            "2024-09-05 23:59:59",
            vec![Paga((1, 106, "basico", 1, 3_000), "2024-09-30")],
        ),
        (
            "2024-09-30 07:00:00",
            vec![Paga((1, 107, "basico", 5, 15_000), "2025-02-28")],
        ),
        // Se pasó otra vez, y vuelve un 31: noviembre no lo tiene.
        (
            "2024-10-31 18:00:00",
            vec![Paga((2, 206, "negocio", 1, 5_000), "2024-11-29")],
        ),
        (
            "2024-12-04 23:59:59",
            vec![Paga((2, 207, "negocio", 1, 5_000), "2024-12-29")],
        ),
    ];
    for (hora, cosas) in ano {
        m.son_las(hora).await;
        for hace in cosas {
            match hace {
                Paga(pago, queda) => m.paga(pago, queda).await,
                Deshace(n, a, queda) => m.deshace(n, a, queda).await,
                NoCabe(n) => {
                    assert_eq!(m.esperada(n)["si_activas"], json!([]), "bodega {n}, {hora}");
                    let datos = datos_de_activacion("negocio", 1, 5_000, "2026-02-27");
                    let r = activar(&m.app, &m.token, (n, 999), datos).await;
                    assert_eq!(r.par(), MESES_INVALIDOS, "{hora}");
                }
                Repite((n, a, plan, meses, monto), queda) => {
                    let datos = datos_de_activacion(plan, meses, monto, queda);
                    let r = activar(&m.app, &m.token, (n, a), datos).await;
                    assert_eq!(ficha_de(&r), m.esperada(n), "repetir {a}, {hora}");
                }
            }
            for n in 1..=4 {
                m.mira(n).await;
            }
        }
    }

    // Como están el primer día del 2025, contado a mano.
    m.son_las("2025-01-01 00:00:00").await;
    for (n, plan, estado, ultimo_dia) in [
        (1, "basico", "activa", "2025-02-28"),
        (2, "negocio", "gracia", "2024-12-29"),
        (3, "basico", "activa", "2026-02-27"),
        (4, "basico", "solo_ver", "2024-06-30"),
    ] {
        let vista = ver_bodega(&m.app, &m.token, n).await.json(200);
        let dice = ["plan", "estado", "ultimo_dia"].map(|c| &vista["bodega"][c]);
        assert_eq!(dice, [plan, estado, ultimo_dia], "bodega {n}");
        m.mira(n).await;
    }
    m.cuadra().await;
    // Lo cobrado de verdad: ni lo deshecho ni lo repetido.
    assert_eq!(
        m.cobrado().await,
        ["1|7|53000", "2|7|25000", "3|3|111000", "4|2|3000"]
    );
}

// --- Dos pestañas ---

/// Dos administradores trabajan un año sobre las mismas dos bodegas, cada uno en su pestaña y en otro
/// servidor. Cada mes chocan: los dos activan viendo lo mismo, uno activa lo que el otro deshace, los
/// dos deshacen, o la misma pestaña manda dos veces el mismo pago con otro monto. Después, quien no supo
/// si se guardó lo prueba de nuevo, a veces semanas más tarde. Lo que queda es lo que se respondió.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn dos_administradores_chocan_todos_los_meses(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mut m = Mundo::nuevo(conexion.clone(), "2024-01-10 09:00:00").await;
    let fuera = PgPool::connect(&m.prueba.url("mb_migra")).await.unwrap();
    m.prueba.administrador(OTRO).await;
    let de_otro = m.prueba.sesion_del_panel(OTRO, 2).await;
    let servidores = [m.app.clone(), otro_servidor(&conexion)];
    m.registra(1, "Bodega Dos Pestañas", "2024-01-10").await;
    m.registra(2, "Bodega de al Lado", "2024-01-16").await;

    let quienes = [(EJEMPLO, m.token.clone()), (OTRO, de_otro)];
    let mut cruces = 0;
    // Lo último que se guardó: se manda otra vez el mes siguiente, tal como fue.
    let mut guardado: Option<(Pago, Value)> = None;
    let pone = |token: &str, pago: Pago, cuerpo: &Value| -> Mandado {
        let ruta = ruta_activacion(pago.0, pago.1);
        ("PUT", ruta, Some(token.to_owned()), Some(cuerpo.clone()))
    };
    let quita = |token: &str, n: u32, a: u32| -> Mandado {
        (
            "DELETE",
            ruta_activacion(n, a),
            Some(token.to_owned()),
            None,
        )
    };
    for mes in 1..=12_u32 {
        let hora = format!("2024-{mes:02}-{:02} 10:00:00", 27 - mes);
        m.son_las(&hora).await;
        for n in [1, 2] {
            // En la 2 van corridos: el mismo mes chocan de otra forma.
            let choque = (mes + n) % 4;
            let a = n * 1_000 + mes * 10;
            // Lo que los dos tenían a la vista: dos pagos por lo menos, y sin el último sigue cubierta.
            for extra in 1.. {
                let sin_uno = m.hojas[&n].sin_el_ultimo();
                let dos = sin_uno.as_ref().and_then(|(_, hoja)| hoja.sin_el_ultimo());
                if dos.is_some() && sin_uno.unwrap().1.estado(m.hoy) != "solo_ver" {
                    break;
                }
                let pago = (n, a + extra, "negocio", 1, 5_000);
                let cuerpo = m.cuerpo(pago);
                let r = activar(&m.app, &m.token, (n, a + extra), cuerpo).await;
                m.apunta(EJEMPLO, pago);
                assert_eq!(ficha_de(&r), m.esperada(n), "{hora}, bodega {n}");
            }
            let (ultimo, sin_uno) = m.hojas[&n].sin_el_ultimo().unwrap();
            let (penultimo, _) = sin_uno.sin_el_ultimo().unwrap();
            let uno = (n, a + 8, "basico", 1, 3_000);
            let otro = (n, a + 9, "negocio", 2, 10_000);
            let [(_, mio), (_, suyo)] = &quienes;
            let mandados = match choque {
                0 => vec![
                    pone(mio, uno, &m.cuerpo(uno)),
                    pone(suyo, otro, &m.cuerpo(otro)),
                ],
                1 => vec![quita(mio, n, ultimo), pone(suyo, otro, &m.cuerpo(otro))],
                2 => vec![quita(mio, n, penultimo), quita(suyo, n, ultimo)],
                // El mismo pago con otro monto: dos dedos en el mismo formulario.
                _ => {
                    let con_otro_monto = (n, a + 8, "basico", 1, 3_050);
                    vec![
                        pone(mio, uno, &m.cuerpo(uno)),
                        pone(suyo, con_otro_monto, &m.cuerpo(con_otro_monto)),
                    ]
                }
            };
            let (respuestas, cruzados) = cruzar(&m.prueba, &fuera, &servidores, mandados, 2).await;
            cruces += u32::from(cruzados);
            let caso = format!("{hora}, bodega {n}: {:?}", estados(&respuestas));
            let gana = respuestas.iter().position(|r| r.estado == 200);
            let gana = gana.unwrap_or_else(|| panic!("nadie: {caso}"));
            let pierde = &respuestas[1 - gana];
            let quien = quienes[gana].0;
            let mut nuevo = None;
            match choque {
                0 => {
                    assert_eq!(pierde.par(), BODEGA_CAMBIADA, "{caso}");
                    nuevo = Some([uno, otro][gana]);
                }
                1 => {
                    assert_eq!(pierde.par(), BODEGA_CAMBIADA, "{caso}");
                    if gana == 0 {
                        m.tacha(EJEMPLO, n, ultimo);
                    } else {
                        nuevo = Some(otro);
                    }
                }
                2 => {
                    // El último siempre se puede; el de antes, solo si llegó después.
                    assert_eq!(respuestas[1].estado, 200, "{caso}");
                    m.tacha(OTRO, n, ultimo);
                    if respuestas[0].estado == 200 {
                        m.tacha(EJEMPLO, n, penultimo);
                    } else {
                        assert_eq!(respuestas[0].par(), BODEGA_CAMBIADA, "{caso}");
                    }
                }
                _ => {
                    assert_eq!(pierde.par(), ACTIVACION_YA_GUARDADA, "{caso}");
                    nuevo = Some((n, a + 8, "basico", 1, [3_000, 3_050][gana]));
                }
            }
            if let Some(pago) = nuevo {
                let cuerpo = m.cuerpo(pago);
                m.apunta(quien, pago);
                guardado = Some((pago, cuerpo));
            }
            m.mira(1).await;
            m.mira(2).await;
        }
        // Un pago guardado se reconoce siempre, aunque la bodega ya esté en otra fecha o se haya
        // deshecho; con otro monto, tampoco cambia nada.
        let (pago, cuerpo) = guardado
            .clone()
            .unwrap_or_else(|| unreachable!("en enero la bodega 1 o la 2 activan"));
        m.son_las(&format!("2024-{mes:02}-28 23:59:59")).await;
        for (app, (_, token)) in servidores.iter().zip(&quienes) {
            let r = activar(app, token, (pago.0, pago.1), cuerpo.clone()).await;
            assert_eq!(ficha_de(&r), m.esperada(pago.0), "repetir, {mes}");
            let cambiado = con(cuerpo.clone(), "monto", 1);
            let r = activar(app, token, (pago.0, pago.1), cambiado).await;
            assert_eq!(r.par(), ACTIVACION_YA_GUARDADA, "repetir, {mes}");
        }
    }
    assert!(cruces > 0, "ningún mes llegaron a cruzarse");
    m.cuadra().await;
    // La suma de lo que vale, por la base y por el cuaderno.
    let del_cuaderno: Vec<String> = m
        .hojas
        .iter()
        .map(|(n, hoja)| {
            let valen: Vec<i64> = hoja
                .pagos
                .iter()
                .filter(|p| !p.deshecho)
                .map(|p| p.monto)
                .collect();
            format!("{n}|{}|{}", valen.len(), valen.iter().sum::<i64>())
        })
        .collect();
    assert_eq!(m.cobrado().await, del_cuaderno);
}

// --- Los celulares venden mientras tanto ---

const ANA: &str = "900000901";
const BETO: &str = "900000902";
const VECINO: &str = "900000903";

impl Mundo {
    /// Una venta de `cuantos` a 3.00 hecha a `hecha` y enviada a `enviada`, con el celular en hora.
    fn vendida(&self, cuantos: i64, hecha: &str, enviada: &str) -> Value {
        let cuerpo = venta(&[linea(1, cuantos, 300)], yape(), 300 * cuantos);
        con(con(cuerpo, "hora", ms(hecha)), "reloj", ms(enviada))
    }

    /// Una sesión de esa persona en el celular `aparato`, que entró el 2024-02-25.
    async fn con_celular(&self, n: u32, celular: &str, aparato: u32, usado: &str) -> String {
        let abierta = Abierta {
            n,
            celular,
            aparato,
            modelo: None,
            entro: ms("2024-02-25 08:00:00"),
            usado: ms(usado),
        };
        self.prueba.abrir(&abierta).await
    }

    /// Entra con su PIN a la hora que cree la base.
    async fn entra(&self, celular: &str, aparato: u32) -> String {
        let token = entrar(&self.app, celular, aparato, json!({}))
            .await
            .token(201);
        self.prueba
            .sql(&format!(
                "UPDATE sesiones SET creada_en = reloj.now(), usada_en = reloj.now()
                  WHERE huella = sha256('{token}')"
            ))
            .await;
        token
    }

    /// Hace como si esa sesión se hubiera usado por última vez a esa hora.
    async fn usada(&self, token: &str, hora: &str) {
        self.prueba
            .sql(&format!(
                "UPDATE sesiones SET usada_en = '{hora}-05' WHERE huella = sha256('{token}')"
            ))
            .await;
    }
}

/// Seis semanas de una bodega con cinco celulares y tres personas, y su vecina. El administrador la baja
/// a Básico mientras dos venden, la renueva, la sube y se arrepiente. Nadie pierde una venta: las que
/// se hicieron sin internet llegan después, y solo se marcan las que se hicieron tras el cierre. A la
/// vecina no le pasa nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn cinco_celulares_venden_mientras_cambia_el_plan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let mut m = Mundo::nuevo(conexion.clone(), "2024-03-05 18:00:00").await;
    let fuera = PgPool::connect(&m.prueba.url("mb_migra")).await.unwrap();
    let servidores = [m.app.clone(), otro_servidor(&conexion)];
    m.registra(1, "Bodega Cinco Celulares", "2024-02-24").await;
    m.registra(2, "Bodega Vecina", "2024-02-24").await;
    for (n, vendedores) in [(1, &[ANA, BETO][..]), (2, &[VECINO])] {
        for vendedor in vendedores {
            m.prueba.vendedor(&bodega_id(n), vendedor).await;
        }
    }
    // El producto 1 es de la bodega, y el 2, de la vecina.
    for (n, codigo) in [(1, "96385074"), (2, "96385081")] {
        let (bodega, producto) = (bodega_id(n), id(n));
        m.prueba
            .producto(
                &bodega,
                &producto,
                codigo,
                "Gaseosa inventada",
                "unidad",
                300,
            )
            .await;
        m.prueba.mover(&bodega, &producto, "llegada", "", 100).await;
    }
    let dueno = celular_de(1);
    let vieja = m.con_celular(1, &dueno, 1, "2024-03-05 09:00:00").await;
    let del_dueno = m.con_celular(2, &dueno, 2, "2024-03-05 12:00:00").await;
    let ana_tres = m.con_celular(3, ANA, 3, "2024-03-05 17:58:00").await;
    let beto = m.con_celular(4, BETO, 4, "2024-03-05 17:59:00").await;
    let ana_cinco = m.con_celular(5, ANA, 5, "2024-03-05 17:55:00").await;
    // Beto también entró una vez en el del dueño: es el mismo celular.
    let prestado = m.con_celular(6, BETO, 2, "2024-03-01 10:00:00").await;
    let vecina = m
        .con_celular(11, &celular_de(2), 11, "2024-03-05 17:00:00")
        .await;
    let vecino = m.con_celular(12, VECINO, 12, "2024-03-05 17:50:00").await;
    let de_la_vecina = |cuantos: i64, hora: &str| {
        let cuerpo = venta(&[linea(2, cuantos, 300)], yape(), 300 * cuantos);
        con(con(cuerpo, "hora", ms(hora)), "reloj", ms(hora))
    };

    // Un día normal.
    for (v, token, cuantos) in [(1, &beto, 1), (2, &ana_tres, 2)] {
        let cuerpo = m.vendida(cuantos, "2024-03-05 17:59:00", "2024-03-05 18:00:00");
        vender(&m.app, token, v, cuerpo).await.json(201);
    }

    // A las 6:30 queda en Básico, y en ese momento venden Ana, en sus dos celulares, y la vecina.
    m.son_las("2024-03-05 18:30:00").await;
    let baja = (1, 1, "basico", 1, 3_000);
    let cuerpo = m.cuerpo(baja);
    assert_eq!(cuerpo["ultimo_dia"], "2024-04-10");
    let ahora = "2024-03-05 18:30:00";
    let entrega = |v: u32, token: &str, cuerpo: Value| -> Mandado {
        ("PUT", ruta_venta(v), Some(token.to_owned()), Some(cuerpo))
    };
    let mandados = vec![
        (
            "PUT",
            ruta_activacion(1, 1),
            Some(m.token.clone()),
            Some(cuerpo),
        ),
        entrega(3, &ana_tres, m.vendida(3, "2024-03-05 18:29:00", ahora)),
        entrega(4, &vecino, de_la_vecina(4, ahora)),
        entrega(5, &ana_cinco, m.vendida(5, "2024-03-05 18:28:00", ahora)),
    ];
    let (respuestas, _) = cruzar(&m.prueba, &fuera, &servidores, mandados, 3).await;
    m.apunta(EJEMPLO, baja);
    assert_eq!(ficha_de(&respuestas[0]), m.esperada(1));
    for (r, total) in respuestas[1..].iter().zip([900, 1_200, 1_500]) {
        assert_eq!(r.json(201)["total"], total);
    }
    // Queda el último que usó el dueño, y no el último que se usó. Lo de Beto se cierra también en ese: en Básico
    // no hay vendedores (spec 023).
    let cerrados = [
        "1|cambio_de_plan",
        "2|-",
        "2|cambio_de_plan",
        "3|cambio_de_plan",
        "4|cambio_de_plan",
        "5|cambio_de_plan",
        "11|-",
        "12|-",
    ];
    assert_eq!(m.prueba.motivos().await, cerrados);

    // Media hora después, los que no tenían internet se enteran, y entregan.
    m.son_las("2024-03-05 19:00:00").await;
    let ahora = "2024-03-05 19:00:00";
    assert_eq!(listar(&m.app, &vieja).await.par(), CERRADA_POR_EL_PLAN);
    for token in [&ana_tres, &beto, &ana_cinco, &prestado] {
        let r = listar(&m.app, token).await;
        assert_eq!(r.par(), SIN_VENDEDORES_POR_EL_PLAN);
    }
    for token in [&del_dueno, &vecina, &vecino] {
        assert_eq!(listar(&m.app, token).await.estado, 200);
    }
    for (v, token, cuantos, hecha) in [
        (6, &vieja, 1, "2024-03-05 18:10:00"),
        (7, &beto, 2, "2024-03-05 18:29:59"),
        // 20 minutos después del cierre: no sabía, y el dueño la revisa.
        (8, &beto, 3, "2024-03-05 18:50:00"),
    ] {
        let cuerpo = m.vendida(cuantos, hecha, ahora);
        for estado in [201, 200] {
            let r = vender(&m.app, token, v, cuerpo.clone()).await;
            entregada(&r, estado, v, 300 * cuantos);
        }
    }

    // El celular 5 estuvo días sin internet. Lo de antes entra; lo de más de 3 días después, ya no.
    m.son_las("2024-03-10 09:00:00").await;
    let ahora = "2024-03-10 09:00:00";
    let antes = m.vendida(4, "2024-03-05 17:00:00", ahora);
    entregada(&vender(&m.app, &ana_cinco, 9, antes).await, 201, 9, 1_200);
    let tarde = m.vendida(1, "2024-03-08 18:30:01", ahora);
    let r = vender(&m.app, &ana_cinco, 10, tarde).await;
    assert_eq!(r.par(), FUERA_DE_PLAZO);

    // Ana ya no entra, y no saca al dueño. Renovar Básico, y repetirlo, no cierra nada.
    m.son_las("2024-03-12 08:00:00").await;
    let r = entrar(&m.app, ANA, 3, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(listar(&m.app, &del_dueno).await.estado, 200);
    m.son_las("2024-03-20 08:00:00").await;
    m.paga((1, 2, "basico", 1, 3_000), "2024-05-10").await;
    let otra_vez = datos_de_activacion("basico", 1, 3_000, "2024-04-10");
    let r = activar(&m.app, &m.token, (1, 1), otra_vez).await;
    assert_eq!(ficha_de(&r), m.esperada(1));
    assert_eq!(m.prueba.sin_cerrar().await, [2, 11, 12]);
    let cuerpo = m.vendida(6, "2024-03-20 07:59:00", "2024-03-20 08:00:00");
    vender(&m.app, &del_dueno, 11, cuerpo).await.json(201);

    // Sube a Negocio: no revive ninguno. El dueño les da un código, y con eso entran con su PIN de siempre. Él
    // entra en otro, y sale de los dos.
    m.son_las("2024-04-01 08:00:00").await;
    m.paga((1, 3, "negocio", 1, 5_000), "2024-06-10").await;
    assert_eq!(m.prueba.sin_cerrar().await, [2, 11, 12]);
    let r = entrar(&m.app, BETO, 4, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    for (celular, nombre) in [(ANA, "Ana"), (BETO, "Beto")] {
        let ruta = m.prueba.ruta_de_su_codigo(celular, nombre).await;
        let cuerpo = Some(json!({ "pin": PIN }));
        let r = pedir(&m.app, "POST", &ruta, Some(&del_dueno), cuerpo).await;
        assert_eq!(r.json(201)["vendedor"]["estado"], "con_acceso");
    }
    let r = listar(&m.app, &beto).await;
    assert_eq!(r.par(), SIN_VENDEDORES_POR_EL_PLAN);
    let ana = m.entra(ANA, 3).await;
    let beto_otra_vez = m.entra(BETO, 4).await;
    let dueno_otra_vez = m.entra(&dueno, 1).await;
    assert_eq!(m.prueba.sin_cerrar().await, [1, 2, 3, 4, 11, 12]);
    for token in [&dueno_otra_vez, &del_dueno] {
        assert_eq!(salir(&m.app, token).await.estado, 204);
    }

    // El administrador se arrepiente al otro día y vuelve a Básico. El dueño no tiene ninguno abierto, y los
    // vendedores salen otra vez: no queda ninguno.
    m.son_las("2024-04-02 20:00:00").await;
    m.usada(&beto_otra_vez, "2024-04-02 08:00:00").await;
    m.usada(&ana, "2024-04-02 19:00:00").await;
    m.deshace(1, 3, ["basico", "activa", "2024-05-10"]).await;
    let al_final = [
        "1|cambio_de_plan",
        "1|salir",
        "2|salir",
        "2|cambio_de_plan",
        "3|cambio_de_plan",
        "3|cambio_de_plan",
        "4|cambio_de_plan",
        "4|cambio_de_plan",
        "5|cambio_de_plan",
        "11|-",
        "12|-",
    ];
    assert_eq!(m.prueba.motivos().await, al_final);
    m.son_las("2024-04-02 20:10:00").await;
    let ahora = "2024-04-02 20:10:00";
    let cuerpo = m.vendida(7, "2024-04-02 19:30:00", ahora);
    entregada(
        &vender(&m.app, &beto_otra_vez, 12, cuerpo).await,
        201,
        12,
        2_100,
    );
    let cuerpo = m.vendida(8, "2024-04-02 20:09:00", ahora);
    let r = vender(&m.app, &ana, 13, cuerpo).await;
    entregada(&r, 201, 13, 2_400);
    vender(&m.app, &vecina, 14, de_la_vecina(9, ahora))
        .await
        .json(201);
    // Lo que se cerró en marzo sigue cerrado desde marzo.
    let cierres = m
        .prueba
        .filas(
            "SELECT to_char(cerrada_en AT TIME ZONE 'America/Lima', 'YYYY-MM-DD HH24:MI:SS')
               FROM sesiones WHERE motivo_cierre = 'cambio_de_plan' ORDER BY cerrada_en",
        )
        .await;
    assert_eq!(cierres[..5], ["2024-03-05 18:30:00"; 5]);
    assert_eq!(cierres[5..], ["2024-04-02 20:00:00"; 2]);

    // Cada venta, con su hora, su persona y sus marcas.
    let cierre = Some(ms("2024-03-05 18:30:00"));
    for (v, hora, persona, tras) in [
        (3, "2024-03-05 18:29:00", ANA, None),
        (4, "2024-03-05 18:30:00", VECINO, None),
        (5, "2024-03-05 18:28:00", ANA, None),
        (6, "2024-03-05 18:10:00", &*dueno, None),
        (7, "2024-03-05 18:29:59", BETO, None),
        (8, "2024-03-05 18:50:00", BETO, cierre),
        (9, "2024-03-05 17:00:00", ANA, None),
        (11, "2024-03-20 07:59:00", &*dueno, None),
        (12, "2024-04-02 19:30:00", BETO, None),
        // 9 minutos después del segundo cierre.
        (
            13,
            "2024-04-02 20:09:00",
            ANA,
            Some(ms("2024-04-02 20:00:00")),
        ),
        (14, "2024-04-02 20:10:00", &*celular_de(2), None),
    ] {
        let quedo = m.prueba.quedo(v).await.unwrap();
        assert_eq!((quedo.hora, &*quedo.persona), (ms(hora), persona), "{v}");
        assert_eq!(quedo.cierre, tras, "venta {v}");
        let marcas: &[&str] = if tras.is_some() {
            &["tras_un_cierre"]
        } else {
            &[]
        };
        assert_eq!(quedo.marcas, marcas, "venta {v}");
    }
    assert_eq!(m.prueba.quedo(10).await, None);
    // La bodega vendió 1 + 2 + 3 + 5 + 1 + 2 + 3 + 4 + 6 + 7 + 8 = 42 de sus 100; la vecina, 4 + 9 = 13.
    let suma = "SELECT concat_ws('|', right(v.bodega_id::text, 4)::int, count(*), sum(v.total),
                                 (SELECT p.stock FROM productos p WHERE p.bodega_id = v.bodega_id))
                  FROM ventas v GROUP BY v.bodega_id ORDER BY v.bodega_id";
    assert_eq!(m.prueba.filas(suma).await, ["1|11|12600|58", "2|2|3900|87"]);
    m.mira(2).await;
    m.cuadra().await;
}

// --- La ronda de cobros ---

const LETREROS: [&str; 6] = [
    "Bodega Ñandú",
    "Bazar Señor de los Ríos",
    "Minimarket 24 Horas",
    "Bodega 100% Peruana",
    "La Esquina_de Áncash",
    "Bodega Doña Pocha",
];

/// `texto` como lo compara la búsqueda por nombre: sin mayúsculas ni tildes.
fn llano(texto: &str) -> String {
    let sin_tilde = |letra| match letra {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' => 'u',
        'ñ' => 'n',
        otra => otra,
    };
    texto.to_lowercase().chars().map(sin_tilde).collect()
}

impl Mundo {
    /// Las que da ese filtro, según el cuaderno y en su orden. `cumple` es lo buscado.
    fn tocan(&self, filtro: &str, cumple: impl Fn(u32, &Hoja) -> bool) -> Vec<u32> {
        let hoy = self.hoy;
        let mut tocan: Vec<(i64, u32)> = self
            .hojas
            .iter()
            .filter(|(n, hoja)| cumple(**n, hoja))
            .filter_map(|(n, hoja)| {
                let ultimo = hoja.ultimo();
                let orden = match filtro {
                    // De 5 días de gracia a 7 días más.
                    "por_vencer" if (hoy - 5..=hoy + 7).contains(&ultimo) => ultimo,
                    "solo_ver" if ultimo < hoy - 5 => -ultimo,
                    "todas" => -hoja.registrada,
                    _ => return None,
                };
                Some((orden, *n))
            })
            .collect();
        tocan.sort_unstable();
        tocan.into_iter().map(|(_, n)| n).collect()
    }

    /// Todas las páginas de ese filtro son las del cuaderno, cada una con lo que dice de cada bodega.
    async fn lista(&self, filtro: &str, texto: Option<&str>, tocan: &[u32]) {
        let caso = format!("{filtro}, {texto:?}, el {}", escrito(self.hoy));
        let mut pide = json!({ "filtro": filtro, "texto": texto });
        let mut paginas = tocan.chunks(50).peekable();
        // Sin ninguna hay una página, vacía.
        let mut pagina = paginas.next().unwrap_or_default();
        loop {
            let lista = buscar(&self.app, &self.token, pide.clone()).await.json(200);
            assert_eq!(lista["hoy"], escrito(self.hoy), "{caso}");
            let esperada: Vec<Value> = pagina
                .iter()
                .map(|n| self.hojas[n].en_lista(*n, self.hoy))
                .collect();
            assert_eq!(lista["bodegas"], json!(esperada), "{caso}");
            let Some(sigue) = paginas.next() else {
                assert_eq!(lista["siguiente"], Value::Null, "{caso}");
                return;
            };
            pagina = sigue;
            pide["siguiente"] = lista["siguiente"].clone();
            assert!(pide["siguiente"].is_string(), "{caso}");
        }
    }
}

/// 130 bodegas, y el administrador que pasa cada mes y medio a cobrar. Cada vez mira las tres listas
/// enteras y busca por nombre y por celular; cobra a unas, a otras no, y entre tanto se registran más.
/// En cada fecha las listas son las que salen del cuaderno, bodega por bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_ronda_de_cobros_de_todo_un_ano(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mut m = Mundo::nuevo(conexion, "2024-02-01 08:00:00").await;
    // Repartidas en 26 días de registro, con cinco por día: muchas vencen a la vez. Las hay que ya
    // pagaron, y el número no sigue a la fecha.
    for n in 1..=130_u32 {
        let registrada = dia("2024-01-01") + i64::from(n * 7 % 26);
        let pagado = (n % 5 == 0).then(|| mas_meses(registrada + 16, i64::from(n % 3) + 1) - 1);
        let hoja = Hoja {
            nombre: format!("{} {n}", LETREROS[n as usize % 6]),
            plan: if n % 2 == 0 { "basico" } else { "negocio" },
            prueba: registrada + 15,
            pagado,
            registrada,
            pagos: vec![],
        };
        m.siembra(n, hoja).await;
    }
    let mut hubo = [0; 3];
    for (ronda, hora) in [
        "2024-02-01 08:00:00",
        "2024-02-29 23:59:59",
        "2024-04-14 00:00:00",
        "2024-05-31 12:00:00",
        "2024-07-15 05:00:00",
        "2024-08-31 23:59:59",
        "2024-10-16 19:00:00",
        "2024-12-01 00:00:00",
        "2025-01-31 18:59:59",
    ]
    .into_iter()
    .enumerate()
    {
        m.son_las(hora).await;
        let ronda = u32::try_from(ronda).unwrap();
        for (filtro, hubo) in ["por_vencer", "solo_ver", "todas"].iter().zip(&mut hubo) {
            let tocan = m.tocan(filtro, |_, _| true);
            *hubo = tocan.len().max(*hubo);
            m.lista(filtro, None, &tocan).await;
            for buscado in [
                "nandu",
                " SEÑOR DE LOS RIOS ",
                "100% peru",
                "a_d",
                "24 horas 2",
            ] {
                let limpio = llano(buscado.trim());
                let tocan = m.tocan(filtro, |_, hoja| llano(&hoja.nombre).contains(&limpio));
                m.lista(filtro, Some(buscado), &tocan).await;
            }
            // Tres cifras y ninguna letra: es un celular, aunque un letrero lleve ese número.
            for (buscado, cifras) in [("100", "100"), ("+51 900 000-01", "90000001")] {
                let tocan = m.tocan(filtro, |n, _| celular_de(n).contains(cifras));
                m.lista(filtro, Some(buscado), &tocan).await;
            }
        }
        // Cobra a dos de cada tres de las que vencen, y a una de cada cuatro de las vencidas. Algunas
        // pagan varios meses, y un pago de cada siete estaba mal.
        let mut paga = m.tocan("por_vencer", |n, _| (n + ronda) % 3 != 0);
        paga.extend(m.tocan("solo_ver", |n, _| (n + ronda) % 4 == 0));
        for n in paga {
            let a = n * 10 + ronda;
            let plan = if (n + ronda) % 5 < 3 {
                "basico"
            } else {
                "negocio"
            };
            let meses = i64::from((n + ronda) % 4) + 1;
            let pago = (n, a, plan, meses, meses * 3_000 + i64::from(n));
            let r = activar(&m.app, &m.token, (n, a), m.cuerpo(pago)).await;
            m.apunta(EJEMPLO, pago);
            assert_eq!(ficha_de(&r), m.esperada(n), "bodega {n}, {hora}");
            if n % 7 == 0 {
                let r = deshacer(&m.app, &m.token, (n, a)).await;
                m.tacha(EJEMPLO, n, a);
                assert_eq!(ficha_de(&r), m.esperada(n), "bodega {n}, {hora}");
            }
        }
        // Y llegan dos bodegas nuevas ese mismo día.
        for n in [2 * ronda + 201, 2 * ronda + 202] {
            m.registra(n, &format!("Bodega Ñandú Nueva {n}"), &hora[..10])
                .await;
        }
        for filtro in ["por_vencer", "solo_ver", "todas"] {
            m.lista(filtro, None, &m.tocan(filtro, |_, _| true)).await;
        }
    }
    // Las listas eran de verdad: con más de una página donde podía haberla.
    assert!(hubo[0] > 10 && hubo[1] > 50 && hubo[2] == 146, "{hubo:?}");
    m.cuadra().await;
}

// --- La cuenta robada ---

/// Alguien consigue la contraseña del administrador, no su app de códigos. Lo deja sin poder entrar un
/// rato, pero lo que estaba abierto sigue cobrando, y el otro administrador también. Al renovar la
/// cuenta, lo robado deja de servir y ni molesta; los pagos de antes siguen siendo suyos y los puede
/// corregir.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn roban_la_contrasena_y_se_sigue_cobrando(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    // Hace años que vencieron: cada pago cuenta desde hoy.
    for n in 1..=3 {
        let vencida = Sembrada {
            prueba: "2024-01-31",
            registrada: "2024-01-16",
            ..inventada(n)
        };
        prueba.sembrar(&vencida).await;
    }
    let suya = desde(&app, "198.51.100.1");
    let del_ladron = |n: usize| desde(&app, &format!("203.0.113.{n}"));
    let cuenta = prueba.crea_al_administrador(EJEMPLO).await;
    let otra = prueba.crea_al_administrador(OTRO).await;

    let primera = cuenta.entra(&suya, &cuenta.codigo()).await;
    assert_eq!(primera.json(201)["anterior"], Value::Null);
    let abierta = primera.token(201);
    activar_un_mes(&suya, &abierta, (1, 1), "basico")
        .await
        .json(200);

    // Cinco códigos al azar con la contraseña buena, cada uno desde otro internet.
    for n in 1..=5 {
        let r = cuenta.entra(&del_ladron(n), &cuenta.codigo_malo()).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "código {n}");
    }
    prueba.codigos_sin_usar().await;
    let r = cuenta.entra(&suya, &cuenta.codigo()).await;
    assert!(r.espera(CODIGOS_BLOQUEADOS) <= 15 * 60, "{}", r.texto);
    // Lo que ya estaba abierto sigue, y el otro administrador entra.
    activar_un_mes(&suya, &abierta, (2, 2), "negocio")
        .await
        .json(200);
    let del_otro = otra.entra(&del_ladron(6), &otra.codigo()).await.token(201);
    activar_un_mes(&app, &del_otro, (3, 3), "negocio")
        .await
        .json(200);

    // Corre la orden y se equivoca tres veces: no cambió nada, y lo abierto sigue abierto.
    let mal = prueba
        .orden(EJEMPLO, &[Tecla::Malo; 3], ahora() - 3_600)
        .await;
    assert!(mal.resultado.is_err());
    assert!(mal.pantalla.texto().contains(NO_SE_GUARDO));
    assert_eq!(ver_bodega(&suya, &abierta, 1).await.estado, 200);

    // A la segunda acierta. Lo de antes ya no sirve, ni la sesión; el otro no se entera.
    let empezo = "SELECT round(extract(epoch FROM max(s.creada_en)) * 1000)::bigint::text
                    FROM sesiones_admin s JOIN administradores a ON a.id = s.administrador_id
                   WHERE a.usuario = 'ejemplo'";
    let empezo: i64 = prueba.filas(empezo).await[0].parse().unwrap();
    let teclas = [Tecla::Malo, Tecla::Malo, Tecla::Codigo(0)];
    let bien = prueba.orden(EJEMPLO, &teclas, ahora() - 3_600).await;
    assert_eq!(bien.resultado, Ok(()));
    assert!(bien.pantalla.texto().contains(YA_EXISTE));
    let nueva = Cuenta {
        usuario: EJEMPLO.to_owned(),
        clave: bien.pantalla.clave(),
        semilla: bien.pantalla.semilla(),
    };
    let r = ver_bodega(&suya, &abierta, 1).await;
    assert_eq!(r.par(), SIN_SESION_DEL_PANEL);
    let r = deshacer(&suya, &abierta, (1, 1)).await;
    assert_eq!(r.par(), SIN_SESION_DEL_PANEL);
    assert_eq!(ver_bodega(&app, &del_otro, 1).await.estado, 200);

    // El ladrón insiste con lo que robó, y no vuelve a dejar afuera a nadie. Tampoco le sirve la clave
    // vieja con la app nueva, ni al revés.
    for n in 11..=17 {
        let r = cuenta.entra(&del_ladron(n), &cuenta.codigo()).await;
        assert_eq!(r.par(), CREDENCIALES_DEL_PANEL, "intento {n}");
    }
    let r = cuenta.entra(&del_ladron(18), &nueva.codigo()).await;
    assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
    let r = nueva.entra(&del_ladron(19), &nueva.codigo_malo()).await;
    assert_eq!(r.par(), CREDENCIALES_DEL_PANEL);
    let entrada = nueva.entra(&suya, &nueva.codigo()).await;
    let anterior = entrada.json(201)["anterior"].as_i64().unwrap();
    assert!((anterior - empezo).abs() <= 1, "{anterior} y no {empezo}");
    let abierta = entrada.token(201);

    // Es la misma persona: sus pagos llevan su usuario. Corrige el primero, que era en Negocio y a otro
    // precio, y deshace el del otro.
    let autores = async |n: u32| {
        let vista = ver_bodega(&suya, &abierta, n).await.json(200);
        let pagos = vista["activaciones"].as_array().unwrap().iter();
        pagos
            .map(|p| {
                let deshecha = if p["deshecha"] == true { " x" } else { "" };
                format!("{}{deshecha}", p["administrador"].as_str().unwrap())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(autores(1).await, [EJEMPLO]);
    let sin_pago = deshacer(&suya, &abierta, (1, 1)).await.json(200);
    let ultimo = sin_pago["si_activas"][2].as_str().unwrap();
    let datos = datos_de_activacion("negocio", 3, 15_050, ultimo);
    activar(&suya, &abierta, (1, 4), datos).await.json(200);
    deshacer(&suya, &abierta, (3, 3)).await.json(200);
    activar_un_mes(&app, &del_otro, (3, 5), "basico")
        .await
        .json(200);
    assert_eq!(autores(1).await, [EJEMPLO, "ejemplo x"]);
    assert_eq!(autores(2).await, [EJEMPLO]);
    assert_eq!(autores(3).await, [OTRO, "ejemplo2 x"]);
    assert_eq!(salir_del_panel(&suya, &abierta).await.estado, 204);
    assert_eq!(prueba.sesiones_del_panel_abiertas().await, 1);
    let r = ver_bodega(&suya, &abierta, 1).await;
    assert_eq!(r.par(), SIN_SESION_DEL_PANEL);

    assert_eq!(
        prueba.libro_de_pagos().await,
        [
            "1|1|1|3000|basico|-",
            "2|2|1|3000|negocio|-",
            "3|3|1|3000|negocio|-",
            "1|-|-|-|negocio|1",
            "1|4|3|15050|negocio|-",
            "3|-|-|-|negocio|3",
            "3|5|1|3000|basico|-",
        ]
    );
    assert_eq!(
        prueba.bitacora_del_panel().await,
        [
            "ejemplo|administrador_creado|-|-|-|-",
            "ejemplo2|administrador_creado|-|-|-|-",
            "ejemplo|ingreso|-|-|-|-",
            "ejemplo|bodega_activada|0001|0001|-|3000",
            "ejemplo|codigo_bloqueado|-|-|-|-",
            "ejemplo|bodega_activada|0002|0002|-|3000",
            "ejemplo2|ingreso|-|-|-|-",
            "ejemplo2|bodega_activada|0003|0003|-|3000",
            "ejemplo|administrador_renovado|-|-|-|-",
            "ejemplo|ingreso|-|-|-|-",
            "ejemplo|activacion_deshecha|0001|0001|-|-",
            "ejemplo|bodega_activada|0001|0004|-|15050",
            "ejemplo|activacion_deshecha|0003|0003|-|-",
            "ejemplo2|bodega_activada|0003|0005|-|3000",
            "ejemplo|salida|-|-|-|-",
        ]
    );
}
