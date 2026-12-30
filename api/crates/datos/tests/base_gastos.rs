//! Spec 016: los gastos y las compras, contra PostgreSQL (CA-1 a CA-4, CA-6 a CA-10). Las cifras son
//! las de `contrato/valores.md`, escritas a mano. La ruta solo sabe de hoy: la tabla de diciembre se
//! mira aquí, con `hoy` en el 22.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::hechas::dia;
use comun::productos::{LECHE, PAN, Pedido, creado};
use comun::resumen::ver_resumen;
use comun::stock::{Llego, recibir};
use comun::vendedores::COMO_MARIA;
use comun::ventas::PAPA;
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, a_la_vez, preparar};
use datos::{
    Anotado, Base, CompraHecha, ComprasDelMes, Gasto, GastoNuevo, GastosDelMes, MIGRADOR, Quien,
    Quitado, SumaDeCompras, SumaDeGastos,
};
use dominio::Dinero;
use dominio::dia::Mes;
use dominio::gasto::Concepto;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const HOY: &str = "2026-12-22";

fn dinero(centimos: i64) -> Dinero {
    Dinero::centimos(centimos)
}

fn uid(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

/// «2026-12».
fn mes(texto: &str) -> Mes {
    let (anio, mes) = texto.split_once('-').unwrap();
    Mes {
        anio: anio.parse().unwrap(),
        mes: mes.parse().unwrap(),
    }
}

/// Como el servidor: una escritura por pedido, que solo se confirma si anotó algo.
async fn anotar(
    base: &Base,
    quien: Quien,
    hoy: &str,
    id: u128,
    concepto: &str,
    monto: i64,
    fecha: &str,
) -> Anotado {
    let concepto = Concepto::leer(concepto).unwrap();
    let mut escritura = base.escribir(quien.bodega).await.unwrap();
    let gasto = GastoNuevo {
        id: uid(id),
        concepto: &concepto,
        monto: dinero(monto),
        fecha: dia(fecha),
    };
    let anotado = escritura
        .anotar_gasto(quien, dia(hoy), gasto)
        .await
        .unwrap();
    if matches!(anotado, Anotado::Nuevo(_)) {
        escritura.confirmar().await.unwrap();
    }
    anotado
}

fn gasto(id: u128, concepto: &str, monto: i64, fecha: &str) -> Gasto {
    Gasto {
        id: uid(id),
        concepto: concepto.to_owned(),
        monto: dinero(monto),
        fecha: fecha.to_owned(),
    }
}

async fn anotado(
    base: &Base,
    quien: Quien,
    hoy: &str,
    id: u128,
    concepto: &str,
    monto: i64,
    fecha: &str,
) {
    let r = anotar(base, quien, hoy, id, concepto, monto, fecha).await;
    assert_eq!(r, Anotado::Nuevo(gasto(id, concepto, monto, fecha)));
}

async fn quitar(base: &Base, quien: Quien, id: u128) -> Quitado {
    let mut escritura = base.escribir(quien.bodega).await.unwrap();
    let quitado = escritura.quitar_gasto(quien, uid(id)).await.unwrap();
    if matches!(quitado, Quitado::Ahora(_)) {
        escritura.confirmar().await.unwrap();
    }
    quitado
}

/// Hoy, 7 días y el mes.
async fn gastado(base: &Base, bodega: Uuid, hoy: &str) -> [i64; 3] {
    let mut lectura = base.leer(bodega).await.unwrap();
    let g = lectura.gastado(dia(hoy)).await.unwrap();
    [g.de_hoy, g.de_7_dias, g.del_mes].map(Dinero::en_centimos)
}

async fn gastos(
    base: &Base,
    bodega: Uuid,
    hoy: &str,
    del: &str,
    despues_de: Option<Uuid>,
) -> Option<GastosDelMes> {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura
        .gastos_del_mes(dia(hoy), mes(del), despues_de)
        .await
        .unwrap()
}

async fn compras(
    base: &Base,
    bodega: Uuid,
    del: &str,
    despues_de: Option<Uuid>,
) -> Option<ComprasDelMes> {
    let mut lectura = base.leer(bodega).await.unwrap();
    lectura
        .compras_del_mes(dia(HOY), mes(del), despues_de)
        .await
        .unwrap()
}

/// Un mes entero de gastos, como tiene que responder.
fn del_mes(
    del: &str,
    vecinos: (Option<&str>, Option<&str>),
    gastado: i64,
    filas: Vec<Gasto>,
) -> GastosDelMes {
    GastosDelMes {
        mes: del.to_owned(),
        hoy: HOY.to_owned(),
        anterior: vecinos.0.map(str::to_owned),
        siguiente: vecinos.1.map(str::to_owned),
        suma: SumaDeGastos {
            gastos: i64::try_from(filas.len()).unwrap(),
            gastado: dinero(gastado),
        },
        gastos: filas,
        hay_mas: false,
    }
}

/// «Los gastos de la bodega»: la luz mal escrita, la 2, queda quitada.
async fn los_de_la_tabla(base: &Base, quien: Quien) {
    for (id, fecha, concepto, monto) in [
        (6, "2026-11-30", "Agua", 4_130),
        (5, "2026-12-01", "Alquiler", 35_000),
        (4, "2026-12-15", "Luz", 8_640),
        (3, "2026-12-20", "Pasajes al mercado", 1_450),
        (2, "2026-12-21", "Luz", 864),
        (1, "2026-12-22", "Bolsas", 1_200),
    ] {
        anotado(base, quien, HOY, id, concepto, monto, fecha).await;
    }
    let quitado = quitar(base, quien, 2).await;
    assert_eq!(quitado, Quitado::Ahora(gasto(2, "Luz", 864, "2026-12-21")));
}

// --- CA-1 ---

/// CA-1: la tabla, vista el 22: hoy 12.00, 7 días 26.50 y el mes 462.90, sin tocar la ganancia del
/// martes; y las dos listas de gastos con sus vecinos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_los_gastos_de_la_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_el_martes(QUIEN_A).await;
    los_de_la_tabla(&prueba.base, QUIEN_A).await;

    assert_eq!(gastado(&prueba.base, A, HOY).await, [1_200, 2_650, 46_290]);
    let ganancias = ver_resumen(&prueba.base, A, HOY).await.ganancias;
    assert_eq!(
        [ganancias.de_hoy, ganancias.de_7_dias, ganancias.del_mes].map(|g| g.ganancia),
        [1_425, 12_660, 27_432].map(|c| Some(dinero(c)))
    );

    let diciembre = del_mes(
        "2026-12",
        (Some("2026-11"), None),
        46_290,
        vec![
            gasto(1, "Bolsas", 1_200, "2026-12-22"),
            gasto(3, "Pasajes al mercado", 1_450, "2026-12-20"),
            gasto(4, "Luz", 8_640, "2026-12-15"),
            gasto(5, "Alquiler", 35_000, "2026-12-01"),
        ],
    );
    let ve = async |del: &str| gastos(&prueba.base, A, HOY, del, None).await.unwrap();
    assert_eq!(ve("2026-12").await, diciembre);
    let noviembre = del_mes(
        "2026-11",
        (None, Some("2026-12")),
        4_130,
        vec![gasto(6, "Agua", 4_130, "2026-11-30")],
    );
    assert_eq!(ve("2026-11").await, noviembre);
    // Sin nada: el vecino más cercano con algo, y adelante, si no hay, este mes.
    assert_eq!(
        ve("2026-09").await,
        del_mes("2026-09", (None, Some("2026-11")), 0, vec![])
    );
    assert_eq!(
        ve("2027-03").await,
        del_mes("2027-03", (Some("2026-12"), None), 0, vec![])
    );
    // La vecina no ve nada de esto.
    assert_eq!(gastado(&prueba.base, B, HOY).await, [0, 0, 0]);
    assert_eq!(
        gastos(&prueba.base, B, HOY, "2026-12", None).await.unwrap(),
        del_mes("2026-12", (None, None), 0, vec![])
    );
}

/// «Si no hay ninguno adelante y `mes` es de antes de este, `siguiente` es este»: aunque este mes no
/// tenga nada. Un mes con solo quitados no es vecino.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_los_meses_vecinos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    anotado(base, QUIEN_A, HOY, 1, "Agua", 4_130, "2026-11-30").await;
    anotado(base, QUIEN_A, HOY, 2, "Luz", 864, "2026-12-21").await;
    quitar(base, QUIEN_A, 2).await;
    let noviembre = gastos(base, A, HOY, "2026-11", None).await.unwrap();
    assert_eq!(noviembre.siguiente.as_deref(), Some("2026-12"));
    let hoy = gastos(base, A, HOY, "2026-12", None).await.unwrap();
    assert_eq!(
        (hoy.anterior.as_deref(), hoy.siguiente.as_deref()),
        (Some("2026-11"), None)
    );
    assert!(hoy.gastos.is_empty());
}

/// CA-1: «7 días» son del 16 al 22; el mes, desde el 1. Sin ventas, los gastos van igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_los_bordes_de_cada_periodo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (id, monto, fecha) in [
        (1, 1, "2026-12-22"),
        (2, 10, "2026-12-16"),
        (3, 100, "2026-12-15"),
        (4, 1_000, "2026-12-01"),
        (5, 10_000, "2026-11-30"),
    ] {
        anotado(&prueba.base, QUIEN_A, HOY, id, "Agua", monto, fecha).await;
    }
    assert_eq!(gastado(&prueba.base, A, HOY).await, [1, 11, 1_111]);
    let ganancias = ver_resumen(&prueba.base, A, HOY).await.ganancias;
    assert_eq!(ganancias.del_mes.ganancia, Some(dinero(0)));
}

/// CA-1, «Cambio de año»: 5.00 el 28 de diciembre y 7.50 el 2 de enero, vistos el 3.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_cambio_de_anio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let hoy = "2027-01-03";
    anotado(&prueba.base, QUIEN_A, hoy, 1, "Agua", 500, "2026-12-28").await;
    anotado(&prueba.base, QUIEN_A, hoy, 2, "Luz", 750, "2027-01-02").await;
    assert_eq!(gastado(&prueba.base, A, hoy).await, [0, 1_250, 750]);
    let enero = gastos(&prueba.base, A, hoy, "2027-01", None).await.unwrap();
    assert_eq!(enero.gastos, [gasto(2, "Luz", 750, "2027-01-02")]);
    assert_eq!(
        (enero.anterior.as_deref(), enero.siguiente.as_deref()),
        (Some("2026-12"), None)
    );
    let diciembre = gastos(&prueba.base, A, hoy, "2026-12", None).await.unwrap();
    assert_eq!(diciembre.suma.gastado, dinero(500));
    assert_eq!(
        (
            diciembre.anterior.as_deref(),
            diciembre.siguiente.as_deref()
        ),
        (None, Some("2027-01"))
    );
}

/// Gastos: por `fecha`, luego por cuándo se anotó y luego por `id`, de mayor a menor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_el_orden_de_los_gastos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (id, fecha) in [
        (9, "2026-12-10"),
        (1, "2026-12-11"),
        (5, "2026-12-11"),
        (2, "2026-12-11"),
    ] {
        anotado(&prueba.base, QUIEN_A, HOY, id, "Agua", 100, fecha).await;
    }
    // El 1 se anotó después que el 2 y el 5, que se anotaron en el mismo instante.
    prueba
        .sql(&format!(
            "UPDATE gastos SET en = '2026-12-22 10:00:00+00';
             UPDATE gastos SET en = '2026-12-22 11:00:00+00' WHERE id = '{}';",
            uid(1)
        ))
        .await;
    let lista = gastos(&prueba.base, A, HOY, "2026-12", None).await.unwrap();
    let ids: Vec<u128> = lista.gastos.iter().map(|g| g.id.as_u128()).collect();
    assert_eq!(ids, [1, 5, 2, 9]);
}

// --- CA-2 y CA-3 ---

/// CA-2: repetir no suma otra vez ni cambia nada; con otro dato no se guarda, y repetir ya fuera de
/// plazo sigue siendo repetir («Anotar», en ese orden).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_repetir_no_anota_otro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let antes = prueba.contadores(A).await;
    anotado(base, QUIEN_A, HOY, 1, "Luz", 8_640, "2026-12-15").await;
    assert_ne!(prueba.contadores(A).await, antes, "no subió la versión");
    let guardado = prueba.textos("SELECT g::text FROM gastos g").await;
    let version = prueba.contadores(A).await;
    let suyo = gasto(1, "Luz", 8_640, "2026-12-15");

    // Limpio es el mismo pedido.
    for concepto in ["Luz", "  Luz ", "Lu\u{200b}z"] {
        let r = anotar(base, QUIEN_A, HOY, 1, concepto, 8_640, "2026-12-15").await;
        assert_eq!(r, Anotado::Repetido(suyo.clone()), "{concepto:?}");
    }
    let en_febrero = "2027-02-10";
    let r = anotar(base, QUIEN_A, en_febrero, 1, "Luz", 8_640, "2026-12-15").await;
    assert_eq!(r, Anotado::Repetido(suyo));
    for (hoy, concepto, monto, fecha) in [
        (HOY, "Agua", 8_640, "2026-12-15"),
        (HOY, "luz", 8_640, "2026-12-15"),
        (HOY, "Luz", 8_641, "2026-12-15"),
        (HOY, "Luz", 8_640, "2026-12-16"),
        // La fecha que no vale tampoco cambia la respuesta: se mira antes que sea otro.
        (HOY, "Luz", 8_640, "2026-10-01"),
        (en_febrero, "Luz", 1, "2026-12-15"),
    ] {
        let r = anotar(base, QUIEN_A, hoy, 1, concepto, monto, fecha).await;
        assert_eq!(r, Anotado::YaGuardado, "{concepto} {monto} {fecha}");
    }
    let r = anotar(base, QUIEN_A, en_febrero, 2, "Luz", 8_640, "2026-12-15").await;
    assert_eq!(r, Anotado::FechaInvalida);
    assert_eq!(
        prueba.textos("SELECT g::text FROM gastos g").await,
        guardado
    );
    assert_eq!(prueba.contadores(A).await, version);
    assert_eq!(gastado(base, A, HOY).await, [0, 0, 8_640]);
}

/// CA-2: diez a la vez dan un solo gasto nuevo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_diez_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let respuestas = a_la_vez(&prueba, A, vec![(); 10], |base, ()| async move {
        anotar(&base, QUIEN_A, HOY, 1, "Luz", 8_640, "2026-12-22").await
    })
    .await;
    let suyo = gasto(1, "Luz", 8_640, "2026-12-22");
    let nuevos = respuestas.iter().filter(|r| matches!(r, Anotado::Nuevo(_)));
    assert_eq!(nuevos.count(), 1);
    for r in respuestas {
        assert!(
            matches!(&r, Anotado::Nuevo(g) | Anotado::Repetido(g) if *g == suyo),
            "{r:?}"
        );
    }
    assert_eq!(gastado(&prueba.base, A, HOY).await, [8_640; 3]);
}

/// CA-3: quitar otra vez no cambia quién ni cuándo, deja de salir y de sumar, y anotarlo de nuevo no
/// lo revive. Vale uno de cualquier mes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_quitar_y_no_revivir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    anotado(base, QUIEN_A, HOY, 1, "Luz", 8_640, "2026-12-22").await;
    anotado(base, QUIEN_A, HOY, 2, "Agua", 4_130, "2026-11-30").await;
    let suyo = gasto(1, "Luz", 8_640, "2026-12-22");
    let version = prueba.contadores(A).await;
    assert_eq!(quitar(base, QUIEN_A, 1).await, Quitado::Ahora(suyo.clone()));
    assert_ne!(prueba.contadores(A).await, version, "no subió la versión");
    let quien = format!(
        "SELECT concat_ws(' ', (quitado_por = '{}')::text, quitado_en IS NOT NULL) FROM gastos
          WHERE id = '{}'",
        QUIEN_A.usuario,
        uid(1)
    );
    assert_eq!(prueba.texto(&quien).await, "true t");
    let guardado = prueba
        .textos("SELECT g::text FROM gastos g ORDER BY id")
        .await;
    let version = prueba.contadores(A).await;

    assert_eq!(quitar(base, QUIEN_A, 1).await, Quitado::Antes(suyo.clone()));
    let r = anotar(base, QUIEN_A, HOY, 1, "Luz", 8_640, "2026-12-22").await;
    assert_eq!(r, Anotado::Repetido(suyo));
    let r = anotar(base, QUIEN_A, HOY, 1, "Luz", 100, "2026-12-22").await;
    assert_eq!(r, Anotado::YaGuardado);
    assert_eq!(quitar(base, QUIEN_A, 77).await, Quitado::NoExiste);
    assert_eq!(
        prueba
            .textos("SELECT g::text FROM gastos g ORDER BY id")
            .await,
        guardado
    );
    assert_eq!(prueba.contadores(A).await, version);
    assert_eq!(gastado(base, A, HOY).await, [0, 0, 0]);
    let lista = gastos(base, A, HOY, "2026-12", None).await.unwrap();
    assert!(lista.gastos.is_empty());
    assert_eq!(lista.suma.gastos, 0);

    // Meses después, uno de noviembre también se quita.
    let de_agua = gasto(2, "Agua", 4_130, "2026-11-30");
    assert_eq!(quitar(base, QUIEN_A, 2).await, Quitado::Ahora(de_agua));
}

/// CA-3: diez quitando a la vez, uno solo quita.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_diez_quitando_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    anotado(&prueba.base, QUIEN_A, HOY, 1, "Luz", 8_640, "2026-12-22").await;
    let respuestas = a_la_vez(&prueba, A, vec![(); 10], |base, ()| async move {
        quitar(&base, QUIEN_A, 1).await
    })
    .await;
    let ahora = respuestas.iter().filter(|r| matches!(r, Quitado::Ahora(_)));
    assert_eq!(ahora.count(), 1);
    assert!(!respuestas.contains(&Quitado::NoExiste));
}

// --- CA-4 ---

/// CA-4 (RNF-10): el día es el de Lima: a las 04:59:59 UTC del 23, el 23 todavía no vale; a las
/// 05:00:00, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_la_medianoche_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    prueba
        .sql("CREATE SCHEMA reloj; GRANT USAGE ON SCHEMA reloj TO mb_tienda")
        .await;
    let tienda = PgPoolOptions::new().max_connections(1).connect_lazy_with(
        conexion
            .username("mb_tienda")
            .options([("search_path", "reloj,pg_catalog,public")]),
    );
    let base = Base::desde_grupos(tienda.clone(), tienda);
    for (en_utc, es_hoy, entra) in [
        ("2026-12-23 04:59:59", "2026-12-22", false),
        ("2026-12-23 05:00:00", "2026-12-23", true),
    ] {
        prueba
            .sql(&format!(
                "CREATE OR REPLACE FUNCTION reloj.now() RETURNS timestamptz LANGUAGE sql STABLE
                     AS $$ SELECT timestamptz '{en_utc}+00' $$"
            ))
            .await;
        let mut escritura = base.escribir(A).await.unwrap();
        let hoy = escritura.hoy().await.unwrap();
        assert_eq!(hoy, dia(es_hoy), "{en_utc}");
        let concepto = Concepto::leer("Luz").unwrap();
        let nuevo = GastoNuevo {
            id: uid(1),
            concepto: &concepto,
            monto: dinero(100),
            fecha: dia("2026-12-23"),
        };
        let r = escritura.anotar_gasto(QUIEN_A, hoy, nuevo).await.unwrap();
        assert_eq!(matches!(r, Anotado::Nuevo(_)), entra, "{en_utc}: {r:?}");
        assert_eq!(r == Anotado::FechaInvalida, !entra, "{en_utc}: {r:?}");
    }
}

/// CA-4: «Qué fechas valen», fila por fila, anotando.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_que_fechas_valen(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (n, (hoy, fecha, vale)) in (1..).zip([
        ("2026-12-22", "2026-11-01", true),
        ("2026-12-22", "2026-12-22", true),
        ("2026-12-22", "2026-10-31", false),
        ("2026-12-22", "2026-12-23", false),
        ("2027-01-03", "2026-12-01", true),
        ("2027-01-03", "2027-01-03", true),
        ("2027-01-03", "2026-11-30", false),
        ("2027-03-01", "2027-02-01", true),
        ("2027-03-01", "2027-03-01", true),
        ("2027-03-01", "2027-01-31", false),
    ]) {
        let r = anotar(&prueba.base, QUIEN_A, hoy, n, "Agua", 100, fecha).await;
        let esperado = if vale {
            Anotado::Nuevo(gasto(n, "Agua", 100, fecha))
        } else {
            Anotado::FechaInvalida
        };
        assert_eq!(r, esperado, "{hoy} {fecha}");
    }
    assert_eq!(prueba.texto("SELECT count(*)::text FROM gastos").await, "6");
}

// --- CA-6 y CA-7 ---

/// CA-6 (RNF-05): dos bodegas con los mismos identificadores ven, suman y quitan solo lo suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_dos_bodegas_con_los_mismos_identificadores(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    anotado(base, QUIEN_A, HOY, 1, "Luz", 8_640, "2026-12-22").await;
    anotado(base, QUIEN_B, HOY, 1, "Agua", 4_130, "2026-12-22").await;
    anotado(base, QUIEN_B, HOY, 2, "Alquiler", 35_000, "2026-12-01").await;
    for quien in [QUIEN_A, QUIEN_B] {
        creado(base, quien, PAN).await;
    }
    let llego = |id, pagado| Llego {
        id,
        producto: PAN.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: Some((Some(pagado), None)),
    };
    recibir(base, QUIEN_A, llego(1, 500)).await;
    recibir(base, QUIEN_B, llego(1, 700)).await;
    recibir(base, QUIEN_B, llego(2, 900)).await;
    prueba
        .sql(&format!(
            "UPDATE productos SET nombre = 'Pan ajeno' WHERE bodega_id = '{B}'"
        ))
        .await;
    prueba
        .sql("UPDATE movimientos_stock SET en = '2026-12-20 15:00:00+00' WHERE tipo = 'llegada'")
        .await;

    assert_eq!(gastado(base, A, HOY).await, [8_640; 3]);
    assert_eq!(gastado(base, B, HOY).await, [4_130, 4_130, 39_130]);
    let de_a = gastos(base, A, HOY, "2026-12", None).await.unwrap();
    assert_eq!(de_a.gastos, [gasto(1, "Luz", 8_640, "2026-12-22")]);
    assert_eq!(de_a.suma.gastado, dinero(8_640));
    let suyas = compras(base, A, "2026-12", None).await.unwrap();
    assert_eq!(suyas.compras.len(), 1);
    assert_eq!(suyas.suma.pagado, dinero(500));
    assert_eq!(suyas.compras[0].nombre, "Pan francés");
    assert!(!suyas.hay_mas);
    let ajenas = compras(base, B, "2026-12", None).await.unwrap();
    let nombres: Vec<&str> = ajenas.compras.iter().map(|c| c.nombre.as_str()).collect();
    assert_eq!(nombres, ["Pan ajeno", "Pan ajeno"]);

    // Lo que solo tiene B no sirve para seguir la lista de A, ni se quita desde A.
    assert_eq!(gastos(base, A, HOY, "2026-12", Some(uid(2))).await, None);
    assert_eq!(compras(base, A, "2026-12", Some(uid(2))).await, None);
    assert_eq!(quitar(base, QUIEN_A, 2).await, Quitado::NoExiste);
    assert_eq!(quitar(base, QUIEN_A, 99).await, Quitado::NoExiste);
    assert_eq!(gastos(base, A, HOY, "2026-12", Some(uid(99))).await, None);
    assert_eq!(compras(base, A, "2026-12", Some(uid(99))).await, None);
    // Quitar el 1 de A no toca el 1 de B.
    quitar(base, QUIEN_A, 1).await;
    assert_eq!(gastado(base, B, HOY).await, [4_130, 4_130, 39_130]);
}

/// CA-7: ni mostrando un gasto en un registro sale en qué se gastó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_concepto_no_se_muestra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let secreto = "Deuda con Zutano inventado";
    let nuevo = anotar(base, QUIEN_A, HOY, 1, secreto, 100, HOY).await;
    let repetido = anotar(base, QUIEN_A, HOY, 1, secreto, 100, HOY).await;
    let quitado = quitar(base, QUIEN_A, 1).await;
    let antes = quitar(base, QUIEN_A, 1).await;
    for texto in [
        format!("{nuevo:?}"),
        format!("{repetido:?}"),
        format!("{quitado:?}"),
        format!("{antes:?}"),
    ] {
        assert!(!texto.contains("Zutano"), "{texto}");
    }
    assert_eq!(prueba.bitacora().await, Vec::<String>::new());
}

/// «Permisos»: borrar la bodega se lleva sus gastos, también los quitados.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_borrar_la_bodega_se_lleva_sus_gastos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for (quien, id) in [(QUIEN_A, 1), (QUIEN_A, 2), (QUIEN_B, 1)] {
        anotado(&prueba.base, quien, HOY, id, "Agua", 100, HOY).await;
    }
    quitar(&prueba.base, QUIEN_A, 2).await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    let quedan = "SELECT concat_ws(' ', count(*), count(*) FILTER (WHERE bodega_id = '";
    let quedan = format!("{quedan}{B}')) FROM gastos");
    assert_eq!(prueba.texto(&quedan).await, "1 1");
}

// --- CA-8 ---

const GASEOSA: Pedido = Pedido {
    id: 0x55,
    nombre: "Gaseosa inventada",
    precio: 300,
    ..PAN
};

const JABON: Pedido = Pedido {
    id: 0xAA,
    nombre: "Jabón",
    precio: 300,
    ..PAN
};

/// Una llegada anotada a esa hora de Lima. `compra` es `None` si se anotó por la ruta de todos.
async fn llego(
    prueba: &Prueba,
    quien: Quien,
    id: u128,
    producto: Pedido,
    cantidad: i64,
    compra: Option<(Option<i64>, Option<&'static str>)>,
    en_lima: &str,
) {
    let llegada = Llego {
        id,
        producto: producto.id,
        por_kilo: producto.por_kilo,
        cantidad,
        precio: None,
        compra,
    };
    recibir(&prueba.base, quien, llegada).await;
    prueba
        .sql(&format!(
            "UPDATE movimientos_stock SET en = timestamp '{en_lima}' AT TIME ZONE 'America/Lima'
              WHERE bodega_id = '{}' AND id = '{}'",
            quien.bodega,
            uid(id)
        ))
        .await;
}

fn compra(
    id: u128,
    producto: Pedido,
    cantidad: i64,
    pagado: Option<i64>,
    proveedor: Option<&str>,
    dia: &str,
) -> CompraHecha {
    CompraHecha {
        id: uid(id),
        producto: uid(producto.id),
        nombre: producto.nombre.to_owned(),
        por_kilo: producto.por_kilo,
        cantidad,
        pagado: pagado.map(dinero),
        proveedor: proveedor.map(str::to_owned),
        dia: dia.to_owned(),
        anoto: None,
    }
}

/// CA-8: «Las compras de la bodega», con las 6 gaseosas que anotó María: desde la 023 también salen, sin monto y
/// con quién las anotó. El costo escrito a mano no sale; el nombre es el de ahora y la forma, la de cuando llegó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_las_compras_de_la_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    for pedido in [PAN, LECHE, PAPA, JABON, GASEOSA] {
        creado(&prueba.base, QUIEN_A, pedido).await;
    }
    let juan = Some("Panadería San Juan");
    let distribuidora = Some("Distribuidora de ejemplo");
    let de = |pagado, proveedor| Some((pagado, proveedor));
    let jabones = de(None, distribuidora);
    llego(
        &prueba,
        QUIEN_A,
        4,
        JABON,
        12,
        jabones,
        "2026-12-18 09:00:00",
    )
    .await;
    let papas = de(Some(4_500), None);
    llego(
        &prueba,
        QUIEN_A,
        3,
        PAPA,
        20_000,
        papas,
        "2026-12-19 09:00:00",
    )
    .await;
    let de_maria = "2026-12-20 09:00:00";
    llego(&prueba, COMO_MARIA, 5, GASEOSA, 6, None, de_maria).await;
    let leches = de(Some(4_200), distribuidora);
    llego(
        &prueba,
        QUIEN_A,
        2,
        LECHE,
        10,
        leches,
        "2026-12-22 09:00:00",
    )
    .await;
    let panes = de(Some(1_000), juan);
    llego(&prueba, QUIEN_A, 1, PAN, 50, panes, "2026-12-22 11:00:00").await;
    // El costo escrito a mano no es una compra, y de octubre solo hay lo de María.
    prueba
        .sembrar_costo(QUIEN_A, GASEOSA.id, (2_400, 12), false, 1)
        .await;
    let de_octubre = "2026-10-20 09:00:00";
    llego(&prueba, COMO_MARIA, 6, GASEOSA, 6, None, de_octubre).await;

    let diciembre = ComprasDelMes {
        mes: "2026-12".to_owned(),
        hoy: HOY.to_owned(),
        anterior: Some("2026-10".to_owned()),
        siguiente: None,
        suma: SumaDeCompras {
            compras: 5,
            pagado: dinero(9_700),
            sin_monto: 2,
        },
        compras: vec![
            compra(1, PAN, 50, Some(1_000), juan, "2026-12-22"),
            compra(2, LECHE, 10, Some(4_200), distribuidora, "2026-12-22"),
            CompraHecha {
                anoto: Some("María".to_owned()),
                ..compra(5, GASEOSA, 6, None, None, "2026-12-20")
            },
            compra(3, PAPA, 20_000, Some(4_500), None, "2026-12-19"),
            compra(4, JABON, 12, None, distribuidora, "2026-12-18"),
        ],
        hay_mas: false,
    };
    let base = &prueba.base;
    assert_eq!(compras(base, A, "2026-12", None).await.unwrap(), diciembre);
    // La de María sirve para seguir la lista, como cualquiera.
    let sigue = compras(base, A, "2026-12", Some(uid(5))).await.unwrap();
    assert_eq!(sigue.compras, diciembre.compras[3..]);
    assert_eq!(compras(base, A, "2026-12", Some(uid(9))).await, None);

    // Cambia el nombre del pan y la papa pasa a venderse por unidad.
    prueba
        .sql(&format!(
            "UPDATE productos SET nombre = 'Pan de yema' WHERE id = '{}';
             UPDATE productos SET se_vende_por = 'unidad' WHERE id = '{}'",
            uid(PAN.id),
            uid(PAPA.id)
        ))
        .await;
    let ahora = compras(base, A, "2026-12", None).await.unwrap();
    assert_eq!(ahora.compras[0].nombre, "Pan de yema");
    assert!(ahora.compras[3].por_kilo);
    // Se devuelve la forma: el cambio de arriba no pasó por el libro de stock.
    prueba
        .sql(&format!(
            "UPDATE productos SET se_vende_por = 'kilo' WHERE id = '{}'",
            uid(PAPA.id)
        ))
        .await;

    // Una de noviembre es el vecino.
    let de_noviembre = de(Some(100), None);
    llego(
        &prueba,
        QUIEN_A,
        7,
        JABON,
        1,
        de_noviembre,
        "2026-11-05 09:00:00",
    )
    .await;
    let ahora = compras(base, A, "2026-12", None).await.unwrap();
    assert_eq!(ahora.anterior.as_deref(), Some("2026-11"));
    assert_eq!(ahora.suma, diciembre.suma);
    let noviembre = compras(base, A, "2026-11", None).await.unwrap();
    assert_eq!(
        (
            noviembre.anterior.as_deref(),
            noviembre.siguiente.as_deref()
        ),
        (Some("2026-10"), Some("2026-12"))
    );
}

/// «Su día es el de Lima»: una llegada de las 8 de la noche no pasa al día ni al mes siguiente, sea
/// cual sea la zona de la conexión.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_dia_de_una_compra_es_el_de_lima(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion.clone());
    prueba.abrir().await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    for (id, en_lima) in [
        (1, "2026-11-30 23:59:59.999"),
        (2, "2026-12-01 00:00:00"),
        (3, "2026-12-31 20:00:00"),
    ] {
        let de_cien = Some((Some(100), None));
        llego(&prueba, QUIEN_A, id, PAN, 1, de_cien, en_lima).await;
    }
    for zona in ["UTC", "Asia/Tokyo", "America/Lima"] {
        let tienda = PgPoolOptions::new().max_connections(1).connect_lazy_with(
            conexion
                .clone()
                .username("mb_tienda")
                .options([("TimeZone", zona)]),
        );
        let base = Base::desde_grupos(tienda.clone(), tienda);
        let dias = |lista: ComprasDelMes| -> Vec<(u128, String)> {
            lista
                .compras
                .into_iter()
                .map(|c| (c.id.as_u128(), c.dia))
                .collect()
        };
        let diciembre = compras(&base, A, "2026-12", None).await.unwrap();
        assert_eq!(
            dias(diciembre),
            [(3, "2026-12-31".to_owned()), (2, "2026-12-01".to_owned())],
            "{zona}"
        );
        let noviembre = compras(&base, A, "2026-11", None).await.unwrap();
        assert_eq!(dias(noviembre), [(1, "2026-11-30".to_owned())], "{zona}");
    }
}

// --- CA-9 ---

/// CA-9: 120 gastos llegan en 50, 50 y 20, cada uno una vez, con la suma del mes en las tres.
/// Después se quita el último recibido, y la lista se sigue desde él.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_ciento_veinte_gastos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    // Con fechas y horas repetidas: en los empates manda el `id`.
    prueba
        .sql(&format!(
            "INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id, en)
             SELECT '{A}', ('00000000-0000-0000-0000-' || lpad(to_hex(n), 12, '0'))::uuid, 'Agua',
                    n, date '2026-12-01' + (n % 10), '{}',
                    timestamptz '2026-12-22 10:00:00+00' + (n % 3) * interval '1 second'
               FROM generate_series(1, 120) n",
            QUIEN_A.usuario
        ))
        .await;
    let mut orden: Vec<u128> = (1..=120).collect();
    orden.sort_by_key(|n| std::cmp::Reverse((n % 10, n % 3, *n)));

    let mut vistos = Vec::new();
    let mut despues = None;
    for (cuantos, hay_mas) in [(50, true), (50, true), (20, false)] {
        let lista = gastos(&prueba.base, A, HOY, "2026-12", despues)
            .await
            .unwrap();
        assert_eq!((lista.gastos.len(), lista.hay_mas), (cuantos, hay_mas));
        assert_eq!(
            lista.suma,
            SumaDeGastos {
                gastos: 120,
                gastado: dinero(7_260)
            }
        );
        despues = lista.gastos.last().map(|g| g.id);
        vistos.extend(lista.gastos.iter().map(|g| g.id.as_u128()));
    }
    assert_eq!(vistos, orden);

    let cincuentavo = orden[49];
    quitar(&prueba.base, QUIEN_A, cincuentavo).await;
    let sigue = gastos(&prueba.base, A, HOY, "2026-12", Some(uid(cincuentavo)))
        .await
        .unwrap();
    let ids: Vec<u128> = sigue.gastos.iter().map(|g| g.id.as_u128()).collect();
    assert_eq!(ids, orden[50..100]);
    assert_eq!(sigue.suma.gastos, 119);
}

/// CA-9: lo mismo con 120 compras, una de cada diez sin monto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_ciento_veinte_compras(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    // Tres productos, para que cada fila de cada página tenga que traer el nombre del suyo.
    let productos = [PAN, JABON, GASEOSA];
    for pedido in productos {
        creado(&prueba.base, QUIEN_A, pedido).await;
    }
    let de = |n: u128| productos[usize::try_from(n % 7 % 3).unwrap()];
    for n in 1..=120_u32 {
        let pagado = (n % 10 != 0).then_some(i64::from(n));
        let llegada = Llego {
            id: u128::from(n),
            producto: de(u128::from(n)).id,
            por_kilo: false,
            cantidad: 1,
            precio: None,
            compra: Some((pagado, None)),
        };
        recibir(&prueba.base, QUIEN_A, llegada).await;
    }
    // Tres horas distintas para las 120: en los empates manda el `id`.
    prueba
        .sql(
            "UPDATE movimientos_stock
                SET en = timestamptz '2026-12-22 10:00:00+00'
                         + (('x' || right(id::text, 8))::bit(32)::int % 3) * interval '1 second'
              WHERE tipo = 'llegada'",
        )
        .await;
    let mut orden: Vec<u128> = (1..=120).collect();
    orden.sort_by_key(|n| std::cmp::Reverse((n % 3, *n)));

    let mut vistos = Vec::new();
    let mut despues = None;
    for (cuantas, hay_mas) in [(50, true), (50, true), (20, false)] {
        let lista = compras(&prueba.base, A, "2026-12", despues).await.unwrap();
        assert_eq!((lista.compras.len(), lista.hay_mas), (cuantas, hay_mas));
        // 1 + … + 120 = 7260, menos los 10 + 20 + … + 120 = 780 que no dicen cuánto.
        assert_eq!(
            lista.suma,
            SumaDeCompras {
                compras: 120,
                pagado: dinero(6_480),
                sin_monto: 12
            }
        );
        for c in &lista.compras {
            let suyo = de(c.id.as_u128());
            assert_eq!(
                (c.producto, c.nombre.as_str()),
                (uid(suyo.id), suyo.nombre),
                "compra {}",
                c.id
            );
        }
        despues = lista.compras.last().map(|c| c.id);
        vistos.extend(lista.compras.iter().map(|c| c.id.as_u128()));
    }
    assert_eq!(vistos, orden);
}

// --- Lo que faltó en la 016 ---

/// Spec 016, CA-7: el concepto puede nombrar a alguien. Mostrar un gasto dice cuál es, y no en qué.
#[test]
fn ca_07_el_debug_de_un_gasto_no_trae_el_concepto() {
    let secreto = gasto(7, "Deuda con Zutano inventado", 864, "2026-12-21");
    let texto = format!("{secreto:?}");
    assert!(!texto.contains("Zutano"), "{texto}");
    assert!(!texto.contains("concepto"), "{texto}");
    for se_ve in [
        "Gasto",
        "00000000-0000-0000-0000-000000000007",
        "864",
        "2026-12-21",
    ] {
        assert!(texto.contains(se_ve), "falta {se_ve}: {texto}");
    }
}

/// Spec 016, CA-9: con 50 gastos justos salen los 50 y no hay más; con 51, sí, y queda 1.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cincuenta_gastos_justos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    for n in 1..=50 {
        anotado(&prueba.base, QUIEN_A, HOY, n, "Agua", 100, HOY).await;
    }
    let lista = gastos(&prueba.base, A, HOY, "2026-12", None).await.unwrap();
    assert_eq!((lista.gastos.len(), lista.hay_mas), (50, false));
    assert_eq!(lista.suma.gastos, 50);

    anotado(&prueba.base, QUIEN_A, HOY, 51, "Agua", 100, HOY).await;
    let lista = gastos(&prueba.base, A, HOY, "2026-12", None).await.unwrap();
    assert_eq!((lista.gastos.len(), lista.hay_mas), (50, true));
    let ultimo = lista.gastos.last().map(|g| g.id);
    let resto = gastos(&prueba.base, A, HOY, "2026-12", ultimo)
        .await
        .unwrap();
    assert_eq!((resto.gastos.len(), resto.hay_mas), (1, false));
}

/// Spec 016, CA-9: lo mismo con las compras.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cincuenta_compras_justas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    creado(&prueba.base, QUIEN_A, PAN).await;
    let una = |n: u128| Llego {
        id: n,
        producto: PAN.id,
        por_kilo: false,
        cantidad: 1,
        precio: None,
        compra: Some((Some(100), None)),
    };
    for n in 1..=50 {
        recibir(&prueba.base, QUIEN_A, una(n)).await;
    }
    prueba
        .sql("UPDATE movimientos_stock SET en = timestamptz '2026-12-22 10:00:00+00'")
        .await;
    let lista = compras(&prueba.base, A, "2026-12", None).await.unwrap();
    assert_eq!((lista.compras.len(), lista.hay_mas), (50, false));
    assert_eq!(lista.suma.compras, 50);

    recibir(&prueba.base, QUIEN_A, una(51)).await;
    prueba
        .sql("UPDATE movimientos_stock SET en = timestamptz '2026-12-22 10:00:00+00'")
        .await;
    let lista = compras(&prueba.base, A, "2026-12", None).await.unwrap();
    assert_eq!((lista.compras.len(), lista.hay_mas), (50, true));
    let ultima = lista.compras.last().map(|c| c.id);
    let resto = compras(&prueba.base, A, "2026-12", ultima).await.unwrap();
    assert_eq!((resto.compras.len(), resto.hay_mas), (1, false));
}

// --- CA-10 ---

/// CA-10: una base de la 015 con datos, al migrar, no cambia ninguna fila ni ningún permiso de lo que
/// ya tenía; lo comprado antes ya se ve en la lista.
#[sqlx::test(migrations = false)]
async fn ca_10_migrar_una_base_de_la_015_no_cambia_filas_ni_permisos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    MIGRADOR.run_to(13, &prueba.admin).await.unwrap();
    prueba.prestar_las_columnas_de_la_017().await;
    prueba.prestar_las_columnas_de_la_022().await;
    prueba.prestar_las_columnas_de_la_023().await;
    prueba.abrir().await;
    for quien in [QUIEN_A, QUIEN_B] {
        prueba.sembrar_el_martes(quien).await;
    }
    let de_antes = Some((Some(1_000), Some("Distribuidora de ejemplo")));
    llego(
        &prueba,
        QUIEN_A,
        1,
        PAN,
        50,
        de_antes,
        "2026-12-22 11:00:00",
    )
    .await;
    prueba.quitar_las_columnas_de_la_017().await;
    prueba.quitar_las_columnas_de_la_022().await;
    prueba.quitar_las_columnas_de_la_023().await;
    let ya_esta = "SELECT coalesce(to_regclass('public.gastos')::text, '')";
    assert_eq!(prueba.texto(ya_esta).await, "", "ya estaba la 016");
    let permisos = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relowner::regrole, c.relacl,
                                     c.relrowsecurity, c.relforcerowsecurity)
                      FROM pg_class c
                     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
                       AND c.relname <> 'gastos'
                    UNION ALL
                    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, a.attacl)
                      FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
                     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND a.attnum > 0
                       AND c.relname <> 'gastos'
                    UNION ALL SELECT 'regla ' || p::text FROM pg_policies p WHERE tablename <> 'gastos'
                    UNION ALL
                    SELECT concat_ws(' ', 'funcion', proname, proowner::regrole, proacl, prosecdef, prosrc)
                      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
                     ORDER BY 1";
    let antes = (prueba.foto().await, prueba.textos(permisos).await);

    MIGRADOR.run_to(14, &prueba.admin).await.unwrap();

    let despues = (prueba.foto().await, prueba.textos(permisos).await);
    assert_eq!(despues, antes);
    assert_eq!(prueba.texto("SELECT count(*)::text FROM gastos").await, "0");
    let sin_validar = "SELECT count(*)::text FROM pg_index WHERE NOT indisvalid";
    assert_eq!(prueba.texto(sin_validar).await, "0");
    // Lo que sigue es el código de hoy: necesita también las que vinieron después.
    MIGRADOR.run(&prueba.admin).await.unwrap();
    assert_eq!(gastado(&prueba.base, A, HOY).await, [0, 0, 0]);
    let vistas = compras(&prueba.base, A, "2026-12", None).await.unwrap();
    assert_eq!(vistas.suma.pagado, dinero(1_000));
}
