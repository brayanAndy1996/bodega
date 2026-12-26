//! Celulares que entran y se cierran a la vez, contra PostgreSQL (spec 013, CA-2, CA-3, CA-5 y CA-8,
//! y cambiar de plan durante un ingreso). Un error de la base, un interbloqueo entre ellos, hace
//! fallar la prueba: el servidor lo convertiría en un 503.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA};
use comun::{A, HUELLA_A, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, a_la_vez, en_ese_orden, preparar};
use datos::{Apertura, Base, Cerrado, Cierre, Entrada, NuevoPin, Quien, motivo};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::task::JoinSet;
use uuid::Uuid;

const DE_A: &str = "bodega_id = '00000000-0000-0000-0000-00000000000a'";

/// El dueño de A desde el celular `n`.
fn dueno(n: u8) -> Quien {
    Quien {
        dispositivo: Uuid::from_u128(0xD0 + u128::from(n)),
        ..QUIEN_A
    }
}

/// Lo que se hace a la vez.
#[derive(Clone, Copy, Debug)]
enum Pedido {
    /// Desde el celular `.0`, con la huella `[.0; 32]`, cerrando `.1`.
    Entra(u8, Option<Uuid>),
    /// Con la sesión `[.0; 32]`.
    Cierra(u8, Uuid),
    CambiaPin(u8),
}

#[derive(Debug, PartialEq, Eq)]
enum Sale {
    Apertura(Apertura),
    Cerrado(Cerrado),
    Pin(bool),
}

/// Hace lo pedido. El error dice su código de PostgreSQL: `40P01` es un interbloqueo.
async fn hacer(base: Base, pedido: Pedido) -> Result<Sale, String> {
    let sale = match pedido {
        Pedido::Entra(n, cerrar) => {
            let entrada = Entrada {
                quien: dueno(n),
                pin_hash: PIN_HASH,
                huella: &[n; 32],
                modelo: None,
                cerrar,
            };
            base.abrir_sesion(entrada).await.map(Sale::Apertura)
        }
        Pedido::Cierra(n, cual) => {
            let cerrado = base.cerrar_celular(dueno(n), &[n; 32], cual).await;
            cerrado.map(Sale::Cerrado)
        }
        Pedido::CambiaPin(n) => {
            let cambio = NuevoPin {
                quien: dueno(n),
                sesion: &[n; 32],
                anterior: PIN_HASH,
                nuevo: PIN_NUEVO,
            };
            base.cambiar_pin(cambio).await.map(Sale::Pin)
        }
    };
    sale.map_err(|error| format!("{pedido:?}: {}", motivo(&error)))
}

fn entro(sale: &Result<Sale, String>) -> bool {
    matches!(sale, Ok(Sale::Apertura(Apertura::Abierta)))
}

fn cerro(sale: &Result<Sale, String>) -> bool {
    matches!(sale, Ok(Sale::Cerrado(Cerrado::Listo(_))))
}

impl Prueba {
    /// A sin sesiones y con el PIN del principio.
    async fn de_nuevo(&self) {
        self.sql(&format!(
            "DELETE FROM sesiones WHERE {DE_A};
             UPDATE usuarios SET pin_hash = '{PIN_HASH}' WHERE {DE_A}"
        ))
        .await;
    }

    /// Cuántos celulares tiene abiertos A.
    async fn abiertos(&self) -> i64 {
        self.texto(&format!(
            "SELECT count(DISTINCT dispositivo)::text FROM sesiones
              WHERE {DE_A} AND cerrada_en IS NULL"
        ))
        .await
        .parse()
        .unwrap()
    }

    /// Una transacción aparte, de `mb_migra`, que ya hizo `orden` y no confirma.
    async fn a_medias(&self, orden: &str) -> PgConnection {
        let mut directa = self.directa("mb_migra").await;
        sqlx::raw_sql(AssertSqlSafe(format!("BEGIN; {orden}")))
            .execute(&mut directa)
            .await
            .unwrap();
        directa
    }
}

async fn confirmar(mut directa: PgConnection) {
    sqlx::raw_sql("COMMIT").execute(&mut directa).await.unwrap();
    directa.close().await.unwrap();
}

// --- El tope ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_uno_abierto_de_ocho_entran_cuatro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for ronda in 0..20 {
        prueba.de_nuevo().await;
        prueba.abrir_a_mano(QUIEN_A, 0xA, None, HORA, HORA).await;
        let pedidos = (1..=8).map(|n| Pedido::Entra(n, None)).collect();
        // La mitad de las rondas, todos en la fila; la otra mitad, como caigan.
        let salen = if ronda % 2 == 0 {
            a_la_vez(&prueba, A, pedidos, hacer).await
        } else {
            sueltos(&prueba, pedidos).await
        };
        let entraron = salen.iter().filter(|s| entro(s)).count();
        assert_eq!(entraron, 4, "ronda {ronda}: {salen:?}");
        for sale in salen.iter().filter(|s| !entro(s)) {
            let Ok(Sale::Apertura(Apertura::Llena(celulares))) = sale else {
                panic!("ronda {ronda}: {sale:?}");
            };
            assert_eq!(celulares.len(), 5, "ronda {ronda}");
        }
        assert_eq!(prueba.abiertos().await, 5, "ronda {ronda}");
        assert!(prueba.base.sesion(&HUELLA_A).await.unwrap().is_some());
    }
}

/// Todos a la vez, sin fila: cada uno llega a la base cuando puede.
async fn sueltos(prueba: &Prueba, pedidos: Vec<Pedido>) -> Vec<Result<Sale, String>> {
    let mut tareas = JoinSet::new();
    for pedido in pedidos {
        tareas.spawn(hacer(prueba.base.clone(), pedido));
    }
    tareas.join_all().await
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_en_basico_dos_a_la_vez_dejan_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sql("UPDATE bodegas SET plan = 'basico'").await;
    for ronda in 0..100_u8 {
        prueba.de_nuevo().await;
        prueba.abrir_a_mano(QUIEN_A, 0xA, None, HORA, HORA).await;
        let pedidos = vec![Pedido::Entra(1, None), Pedido::Entra(2, None)];
        let salen = if ronda % 2 == 0 {
            a_la_vez(&prueba, A, pedidos, hacer).await
        } else {
            sueltos(&prueba, pedidos).await
        };
        assert!(salen.iter().all(entro), "ronda {ronda}: {salen:?}");
        assert_eq!(prueba.abiertos().await, 1, "ronda {ronda}");
        // El que salió, y el de antes, saben por qué.
        let abiertas = format!("{DE_A} AND cerrada_en IS NULL");
        let quedo = prueba.sesiones(&abiertas).await;
        for n in [1, 2, 0xA] {
            let cierre = prueba.base.por_que_se_cerro(&[n; 32]).await.unwrap();
            let salio = quedo != [format!("{n:02x}")];
            assert_eq!(
                cierre,
                salio.then_some(Cierre::OtroCelular),
                "ronda {ronda}"
            );
        }
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ocho_con_el_mismo_elegido_entra_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for ronda in 0..20 {
        prueba.de_nuevo().await;
        prueba
            .sql(
                "ALTER TABLE bitacora DISABLE TRIGGER USER; DELETE FROM bitacora;
                  ALTER TABLE bitacora ENABLE TRIGGER USER",
            )
            .await;
        for n in 0x11..=0x15 {
            prueba.abrir_a_mano(dueno(n), n, None, DIA, HORA).await;
        }
        let elegido = prueba.sesion_de(&[0x13; 32]).await;
        let pedidos = (1..=8).map(|n| Pedido::Entra(n, Some(elegido))).collect();
        let salen = if ronda % 2 == 0 {
            a_la_vez(&prueba, A, pedidos, hacer).await
        } else {
            sueltos(&prueba, pedidos).await
        };
        let entraron = salen.iter().filter(|s| entro(s)).count();
        assert_eq!(entraron, 1, "ronda {ronda}: {salen:?}");
        for sale in salen.iter().filter(|s| !entro(s)) {
            let Ok(Sale::Apertura(Apertura::Llena(celulares))) = sale else {
                panic!("ronda {ronda}: {sale:?}");
            };
            // La lista de ahora: el elegido ya no está.
            assert_eq!(celulares.len(), 5, "ronda {ronda}");
            assert!(celulares.iter().all(|c| c.id != elegido), "ronda {ronda}");
        }
        assert_eq!(prueba.abiertos().await, 5, "ronda {ronda}");
        let cerradas = format!("{DE_A} AND motivo_cierre = 'cerrado_por_el_dueno'");
        assert_eq!(prueba.sesiones(&cerradas).await, ["13"], "ronda {ronda}");
        let filas = "SELECT concat_ws(' ', count(*) FILTER (WHERE accion = 'celular_cerrado'),
                                           count(*) FILTER (WHERE accion = 'ingreso'), count(*))
                       FROM bitacora";
        assert_eq!(prueba.texto(filas).await, "1 1 2", "ronda {ronda}");
    }
}

// --- Cerrarse uno a otro ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_dos_que_se_cierran_a_la_vez_dejan_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for ronda in 0..100_u8 {
        prueba.de_nuevo().await;
        let uno = prueba.abrir_a_mano(dueno(1), 1, None, DIA, HORA).await;
        let dos = prueba.abrir_a_mano(dueno(2), 2, None, DIA, HORA).await;
        let pedidos = [Pedido::Cierra(1, dos), Pedido::Cierra(2, uno)];
        let (salen, gana) = if ronda % 4 < 2 {
            // En fila: gana el que llegó primero.
            let mut pedidos = pedidos;
            pedidos.rotate_left(usize::from(ronda % 2));
            let salen = en_ese_orden(&prueba, A, pedidos, hacer).await;
            (Vec::from(salen), Some(1 + ronda % 2))
        } else {
            (sueltos(&prueba, pedidos.into()).await, None)
        };
        let cerraron = salen.iter().filter(|s| cerro(s)).count();
        assert_eq!(cerraron, 1, "ronda {ronda}: {salen:?}");
        let fuera = Ok(Sale::Cerrado(Cerrado::SesionCerrada));
        assert!(salen.contains(&fuera), "ronda {ronda}: {salen:?}");
        let abiertas = format!("{DE_A} AND cerrada_en IS NULL");
        let quedan = prueba.sesiones(&abiertas).await;
        assert_eq!(quedan.len(), 1, "ronda {ronda}");
        if let Some(gana) = gana {
            assert_eq!(quedan, [format!("{gana:02x}")], "ronda {ronda}");
        }
    }
}

/// Lo mismo mientras otro entra y, en la mitad de las rondas, mientras uno de los dos cambia el PIN.
/// Cada celular tiene tres sesiones: con el candado en otro orden se traban.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_mezclado_con_ingresos_y_cambios_de_pin(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for ronda in 0..100_u8 {
        prueba.de_nuevo().await;
        let mut ids = [Uuid::nil(); 3];
        for vuelta in [0x20, 0x10, 0] {
            for n in [1, 2] {
                let quien = dueno(n);
                ids[usize::from(n)] = prueba
                    .abrir_a_mano(quien, vuelta + n, None, DIA + i64::from(vuelta), HORA)
                    .await;
            }
        }
        let [_, uno, dos] = ids;
        let cambia = ronda % 2 == 1;
        let mut pedidos = vec![
            Pedido::Cierra(1, dos),
            Pedido::Cierra(2, uno),
            Pedido::Entra(3, None),
            Pedido::Entra(4, Some(uno)),
        ];
        if cambia {
            pedidos.push(Pedido::CambiaPin(1 + ronda / 2 % 2));
        }
        pedidos.rotate_left(usize::from(ronda / 4) % 4);
        let salen = sueltos(&prueba, pedidos).await;
        let errores: Vec<_> = salen.iter().filter_map(|s| s.as_ref().err()).collect();
        assert!(errores.is_empty(), "ronda {ronda}: {errores:?}");
        // En cualquier orden, uno de los dos perdió su sesión antes de poder cerrar al otro.
        let cerraron = salen.iter().filter(|s| cerro(s)).count();
        assert_eq!(cerraron, 1, "ronda {ronda}: {salen:?}");
        let (primero, segundo) = (prueba.vive(1).await, prueba.vive(2).await);
        assert!(!(primero && segundo), "ronda {ronda}: siguen los dos");
        let cambio = salen.contains(&Ok(Sale::Pin(true)));
        if cambio {
            // Los que entraron antes salieron, y después ya no era ese PIN.
            assert_eq!(prueba.abiertos().await, 1, "ronda {ronda}: {salen:?}");
        } else {
            assert_eq!(
                salen.iter().filter(|s| entro(s)).count(),
                2,
                "ronda {ronda}"
            );
        }
    }
}

impl Prueba {
    async fn vive(&self, n: u8) -> bool {
        self.base.sesion(&[n; 32]).await.unwrap().is_some()
    }
}

/// Entrar, cerrar y cambiar el PIN esperan el candado de la bodega antes de tocar nada: quien lo
/// tiene todavía puede tomar cualquier otra fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_los_tres_toman_primero_el_candado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let mut no_esperaron = Vec::new();
    for (que, pedido) in [
        ("entrar", Pedido::Entra(3, None)),
        ("cambiar el PIN", Pedido::CambiaPin(1)),
        ("cerrar", Pedido::Cierra(1, Uuid::nil())),
    ] {
        prueba.de_nuevo().await;
        prueba.abrir_a_mano(dueno(1), 1, None, DIA, HORA).await;
        let dos = prueba.abrir_a_mano(dueno(2), 2, None, DIA, HORA).await;
        let pedido = match pedido {
            Pedido::Cierra(n, _) => Pedido::Cierra(n, dos),
            otro => otro,
        };
        let candado = format!("SELECT id FROM bodegas WHERE id = '{A}' FOR NO KEY UPDATE");
        let mut candado = prueba.a_medias(&candado).await;
        let tarea = tokio::spawn(hacer(prueba.base.clone(), pedido));
        prueba.hasta_que_espere(&tarea, 1).await;
        let libres = format!(
            "SELECT id FROM usuarios WHERE {DE_A} FOR UPDATE NOWAIT;
             SELECT id FROM sesiones WHERE {DE_A} FOR UPDATE NOWAIT"
        );
        let libres = sqlx::raw_sql(AssertSqlSafe(libres))
            .execute(&mut candado)
            .await;
        let espero = !tarea.is_finished() && libres.is_ok();
        // Con un error adentro, `COMMIT` deshace: igual suelta todo.
        confirmar(candado).await;
        let sale = tarea.await;
        if !(espero && matches!(sale, Ok(Ok(_)))) {
            no_esperaron.push(format!("{que}: {sale:?}"));
        }
    }
    assert_eq!(no_esperaron, Vec::<String>::new());
}

// --- Lo que cambia mientras se espera ---

/// La sesión de quien cierra se cierra, vence o queda sin persona mientras espera su turno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_quien_pierde_su_sesion_en_la_fila_no_cierra_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (que, pasa) in [
        (
            "la cerraron",
            "UPDATE sesiones SET cerrada_en = now(), motivo_cierre = 'cerrado_por_el_dueno'
              WHERE get_byte(huella, 0) = 1",
        ),
        (
            "venció",
            "UPDATE sesiones SET usada_en = now() - interval '90 days'
              WHERE get_byte(huella, 0) = 1",
        ),
        (
            "la persona ya no está",
            "UPDATE usuarios SET activo = false WHERE celular = '900480317'",
        ),
    ] {
        prueba.de_nuevo().await;
        prueba
            .abrir_a_mano(dueno(1), 1, None, 100 * DIA, HORA)
            .await;
        let dos = prueba.abrir_a_mano(dueno(2), 2, None, DIA, HORA).await;
        let orden = format!("SELECT id FROM bodegas WHERE id = '{A}' FOR NO KEY UPDATE; {pasa}");
        let candado = prueba.a_medias(&orden).await;
        let tarea = tokio::spawn(hacer(prueba.base.clone(), Pedido::Cierra(1, dos)));
        prueba.hasta_que_espere(&tarea, 1).await;
        let espero = !tarea.is_finished();
        confirmar(candado).await;
        let sale = tarea.await.unwrap();
        assert_eq!(sale, Ok(Sale::Cerrado(Cerrado::SesionCerrada)), "{que}");
        assert!(espero, "{que}: no esperó el candado");
        let dos = format!("{DE_A} AND cerrada_en IS NULL AND get_byte(huella, 0) = 2");
        assert_eq!(prueba.sesiones(&dos).await, ["02"], "{que}");
        assert_eq!(prueba.bitacora().await, Vec::<String>::new(), "{que}");
    }
}

/// El plan cambia y el ingreso llega antes de que se confirme: vale el plan nuevo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_ingreso_que_espera_ve_el_plan_nuevo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (de, a, quedan) in [("negocio", "basico", 1), ("basico", "negocio", 4)] {
        prueba.de_nuevo().await;
        prueba
            .sql(&format!("UPDATE bodegas SET plan = '{de}'"))
            .await;
        for n in 1..=3 {
            prueba.abrir_a_mano(dueno(n), n, None, DIA, HORA).await;
        }
        let cambio = format!("UPDATE bodegas SET plan = '{a}' WHERE id = '{A}'");
        let cambio = prueba.a_medias(&cambio).await;
        let tarea = tokio::spawn(hacer(prueba.base.clone(), Pedido::Entra(4, None)));
        prueba.hasta_que_espere(&tarea, 1).await;
        let espero = !tarea.is_finished();
        confirmar(cambio).await;
        let sale = tarea.await.unwrap();
        assert!(entro(&sale), "{sale:?}");
        assert!(espero, "de {de} a {a}: no esperó el cambio de plan");
        assert_eq!(prueba.abiertos().await, quedan, "de {de} a {a}");
    }
}

/// Al revés: el ingreso va primero y el plan espera a que termine. Vale el de antes, y cambiarlo no
/// cierra a nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_cambio_de_plan_espera_al_ingreso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    for (de, a, quedan) in [("negocio", "basico", 4), ("basico", "negocio", 1)] {
        prueba.de_nuevo().await;
        prueba
            .sql(&format!("UPDATE bodegas SET plan = '{de}'"))
            .await;
        for n in 1..=3 {
            prueba.abrir_a_mano(dueno(n), n, None, DIA, HORA).await;
        }
        // Sin poder anotar, el ingreso se queda a medias con el candado tomado.
        let freno = prueba.a_medias("LOCK TABLE bitacora IN SHARE MODE").await;
        let ingreso = tokio::spawn(hacer(prueba.base.clone(), Pedido::Entra(4, None)));
        prueba.hasta_que_espere(&ingreso, 1).await;
        let mut directa = prueba.directa("mb_migra").await;
        let orden = format!("UPDATE bodegas SET plan = '{a}' WHERE id = '{A}'");
        let cambio = tokio::spawn(async move {
            let orden = AssertSqlSafe(orden);
            sqlx::raw_sql(orden).execute(&mut directa).await.unwrap();
        });
        prueba.hasta_que_espere(&cambio, 2).await;
        let espero = !cambio.is_finished();
        confirmar(freno).await;
        let sale = ingreso.await.unwrap();
        cambio.await.unwrap();
        assert!(entro(&sale), "{sale:?}");
        assert!(espero, "de {de} a {a}: el plan cambió en medio del ingreso");
        assert_eq!(prueba.abiertos().await, quedan, "de {de} a {a}");
        let plan = format!("SELECT plan FROM bodegas WHERE id = '{A}'");
        assert_eq!(prueba.texto(&plan).await, a);
    }
}

/// Mientras alguien entra o cierra, otra bodega sigue.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_candado_es_de_una_sola_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let uno = prueba.abrir_a_mano(dueno(1), 1, None, DIA, HORA).await;
    let candado = prueba
        .a_medias(
            "SELECT id FROM bodegas WHERE id <> '00000000-0000-0000-0000-00000000000a' FOR UPDATE",
        )
        .await;
    let cierre = prueba.base.cerrar_celular(QUIEN_A, &HUELLA_A, uno);
    let plazo = std::time::Duration::from_secs(10);
    let cierre = tokio::time::timeout(plazo, cierre).await;
    assert!(matches!(cierre, Ok(Ok(Cerrado::Listo(_)))), "{cierre:?}");
    let entra = hacer(prueba.base.clone(), Pedido::Entra(2, None));
    let entra = tokio::time::timeout(plazo, entra).await.unwrap();
    assert!(entro(&entra), "{entra:?}");
    confirmar(candado).await;
}

/// Algo a medias que solo apunta a la bodega, como una fila de la bitácora, no hace esperar a quien
/// entra ni a quien cierra: el candado es `FOR NO KEY UPDATE`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_una_fila_que_apunta_a_la_bodega_no_frena_el_candado(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let uno = prueba.abrir_a_mano(dueno(1), 1, None, DIA, HORA).await;
    let usuario = QUIEN_A.usuario;
    let a_medias = prueba
        .a_medias(&format!(
            "INSERT INTO bitacora (bodega_id, usuario_id, accion) VALUES ('{A}', '{usuario}', 'salir')"
        ))
        .await;
    let plazo = std::time::Duration::from_secs(10);
    let cierre = prueba.base.cerrar_celular(QUIEN_A, &HUELLA_A, uno);
    let cierre = tokio::time::timeout(plazo, cierre).await;
    assert!(matches!(cierre, Ok(Ok(Cerrado::Listo(_)))), "{cierre:?}");
    let entra = hacer(prueba.base.clone(), Pedido::Entra(2, None));
    let entra = tokio::time::timeout(plazo, entra).await.unwrap();
    assert!(entro(&entra), "{entra:?}");
    confirmar(a_medias).await;
}
