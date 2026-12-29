//! Las ventas que llegan a una bodega en «Solo ver» (spec 022, CA-5 a CA-8). La tabla y los textos son
//! los de `contrato/valores.md`, «Ventas que llegan»; aquí `desde` es cuándo empezó «Solo ver», y las
//! horas se cuentan desde ahí. Al milisegundo lo prueba `dominio`, que no usa reloj.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::panel::{activar_un_mes, bodega_id, celular_de};
use comun::solo_ver::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const HORA: i64 = 60 * MINUTO;
const SEGUNDO: i64 = 1_000;
const DOS_ANOS: i64 = 730 * DIA;
/// Lo que puede demorar una máquina muy cargada entre armar un pedido y recibirlo. Solo hace falta
/// en los bordes que la demora empuja al otro lado.
const HOLGURA: i64 = 30 * SEGUNDO;

/// «Otro monto» de S/ 1.00, por Yape.
fn una() -> Value {
    venta(&[otro_monto(100)], yape(), 100)
}

/// La misma, hecha hace eso en un celular bien puesto que la envía ahora.
fn de_hace(cuerpo: Value, hace: i64) -> Value {
    hecha_a_las(cuerpo, reloj() - hace)
}

/// La leche, con 100 contadas.
async fn con_leche(prueba: &Prueba, bodega: &str) {
    prueba
        .producto(bodega, &id(1), "7751271021975", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(bodega, &id(1), "correccion", "conteo", 100)
        .await;
    prueba.anotado_a_las(reloj() - 89 * DIA).await;
}

/// Una sesión de esa hora, cerrada porque entraron desde otro celular hace eso.
async fn cerrada_hace(prueba: &Prueba, n: u32, bodega: u32, hace: i64) -> String {
    let celular = celular_de(bodega);
    let token = prueba
        .abrir(&Abierta {
            n,
            celular: &celular,
            aparato: n,
            modelo: None,
            entro: reloj() - 40 * DIA,
            usado: reloj(),
        })
        .await;
    prueba.cerrada(n, "otro_celular", reloj() - hace).await;
    token
}

enum Celular {
    BienPuesto,
    /// Dos años adelantado.
    Adelantado,
    /// Iba dos años adelantado y corrigió su hora antes de enviar.
    Corregido,
}

/// Las marcas con que quedó, o si se rechazó.
type Queda = Option<&'static str>;
const TARDE: Queda = None;
const SIN_MARCA: Queda = Some("");
const MARCADA: Queda = Some("en_solo_ver");
const CON_HORA_CORREGIDA: Queda = Some("en_solo_ver,hora_corregida");

// --- CA-5 ---

/// La tabla «Ventas que llegan», fila por fila, y la última: ya activada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ventas_que_llegan_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    let token = prueba.bodega_al_dia(1).await;
    // Cuándo se hizo y cuándo llega, contado desde `desde`.
    let filas = [
        (
            "el 11, 11:00 p. m.",
            -HORA,
            10 * HORA,
            Celular::BienPuesto,
            SIN_MARCA,
        ),
        (
            "12:05:00, menos la holgura",
            5 * MINUTO - HOLGURA,
            10 * HORA,
            Celular::BienPuesto,
            SIN_MARCA,
        ),
        (
            "12:05:01",
            5 * MINUTO + SEGUNDO,
            10 * HORA,
            Celular::BienPuesto,
            MARCADA,
        ),
        (
            "el 14, 6:00 p. m.",
            2 * DIA + 18 * HORA,
            8 * DIA + 9 * HORA,
            Celular::BienPuesto,
            MARCADA,
        ),
        (
            "el 15, 12:00:00, menos la holgura",
            3 * DIA - HOLGURA,
            8 * DIA + 9 * HORA,
            Celular::BienPuesto,
            MARCADA,
        ),
        (
            "el 15, 12:00:01",
            3 * DIA + SEGUNDO,
            8 * DIA + 9 * HORA,
            Celular::BienPuesto,
            TARDE,
        ),
        (
            "el 14, adelantado",
            2 * DIA + 18 * HORA,
            8 * DIA + 9 * HORA,
            Celular::Adelantado,
            CON_HORA_CORREGIDA,
        ),
        (
            "el 11, corregido",
            -HORA,
            8 * DIA + 9 * HORA,
            Celular::Corregido,
            CON_HORA_CORREGIDA,
        ),
    ];
    let mut enviadas = Vec::new();
    for (v, (que, hecha, llega, celular, queda)) in (1..).zip(filas) {
        prueba.vencer_hace(&bodega_id(1), llega).await;
        let hace = llega - hecha;
        let ya = reloj();
        let (al_vender, al_enviar) = match celular {
            Celular::BienPuesto => (ya - hace, ya),
            Celular::Adelantado => (ya + DOS_ANOS - hace, ya + DOS_ANOS),
            Celular::Corregido => (ya + DOS_ANOS - hace, ya),
        };
        let cuerpo = con(con(una(), "hora", al_vender), "reloj", al_enviar);
        let r = vender(&app, &token, v, cuerpo.clone()).await;
        match queda {
            Some(_) => {
                r.json(201);
            }
            None => assert_eq!(r.par(), TARDE_EN_SOLO_VER, "{que}"),
        }
        assert_eq!(prueba.marcas_de(v).await.as_deref(), queda, "{que}");
        match celular {
            Celular::Adelantado => cerca(prueba.hora_de(v).await, ya - hace, ya, que),
            // No se sabe cuándo se hizo: vale cuando llegó.
            Celular::Corregido => cerca(prueba.hora_de(v).await, ya, ya, que),
            Celular::BienPuesto => {}
        }
        enviadas.push(cuerpo);
    }

    // Activada: ninguna lleva la marca, ni la que antes se rechazaba.
    prueba.vencer_hace(&bodega_id(1), 8 * DIA + 9 * HORA).await;
    activar_un_mes(&app, &admin, (1, 1), "negocio")
        .await
        .json(200);
    for (v, cuerpo) in (101..).zip(enviadas) {
        vender(&app, &token, v, cuerpo).await.json(201);
        let marcas = prueba.marcas_de(v).await.unwrap();
        assert!(!marcas.contains("en_solo_ver"), "{v}: {marcas}");
    }
}

/// Un fiado entra igual y sube la deuda, con `productos` y `cliente` como siempre; el motivo sale el
/// último en «Ventas por revisar»; y repetirla pasado el plazo da 200.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_fiado_motivo_y_repetida(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let token = prueba.bodega_al_dia(1).await;
    con_leche(&prueba, &bodega_id(1)).await;
    crear_cliente(&app, &token, 1, datos_de_cliente("Clienta inventada", None))
        .await
        .json(201);
    prueba.vencer_hace(&bodega_id(1), DIA).await;

    // A otro precio que el de la lista, y con un total que no es.
    let cuerpo = venta(&[linea(1, 2, 400)], fiado(1), 999);
    let guardada = vender(&app, &token, 1, cuerpo.clone()).await.json(201);
    assert_eq!(guardada["total"], 800);
    assert_eq!(guardada["productos"][0]["stock"], 98);
    assert_eq!(guardada["cliente"]["deuda"], 800);
    let marcadas = ver_marcadas(&app, &token, None).await.json(200);
    let motivos: Vec<&Value> = marcadas["ventas"][0]["motivos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| &m["motivo"])
        .collect();
    assert_eq!(
        motivos,
        ["total_distinto", "precio_distinto", "en_solo_ver"]
    );
    assert_eq!(
        marcadas["ventas"][0]["motivos"][2],
        json!({ "motivo": "en_solo_ver" })
    );

    // Pasado el plazo: la repetida vale, una nueva no.
    prueba.vencer_hace(&bodega_id(1), 20 * DIA).await;
    let repetida = vender(&app, &token, 1, cuerpo).await.json(200);
    assert_eq!(repetida["total"], 800);
    let r = vender(&app, &token, 2, una()).await;
    assert_eq!(r.par(), TARDE_EN_SOLO_VER);
    assert_eq!(prueba.marcas_de(2).await, None);
}

// --- CA-6 ---

/// Con 6 ventas del 11 y 3 del 12 a las 10:00 a. m. por enviar, entran las 9, y solo 3 marcadas. Con
/// el token cerrado, igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_nueve_en_la_cola_y_tres_marcadas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let abierto = prueba.bodega_al_dia(1).await;
    prueba.bodega_al_dia(2).await;
    let cerrado = cerrada_hace(&prueba, 9, 2, 0).await;
    for (bodega, token, base, abierta) in [(1, &abierto, 0, true), (2, &cerrado, 20, false)] {
        // Llegan el 12 a las 11:00.
        prueba.vencer_hace(&bodega_id(bodega), 11 * HORA).await;
        let del_11 = (1..=6).map(|n| (11 * HORA + n * HORA, ""));
        let del_12 = (1..=3).map(|n| (HORA - n * SEGUNDO, "en_solo_ver"));
        for (v, (hace, marcas)) in (base + 1..).zip(del_11.chain(del_12)) {
            let r = vender(&app, token, v, de_hace(una(), hace)).await;
            if abierta {
                r.json(201);
            } else {
                entregada(&r, 201, v, 100);
            }
            assert_eq!(
                prueba.marcas_de(v).await.as_deref(),
                Some(marcas),
                "venta {v}"
            );
        }
    }
    let marcadas = ver_marcadas(&app, &abierto, None).await.json(200);
    assert_eq!(marcadas["nuevas"], 3);
}

// --- CA-7 ---

/// Un celular cerrado y una bodega en «Solo ver» a la vez: basta que una regla rechace, y las dos
/// marcas pueden ir juntas. Si las dos rechazan, se dice la del cierre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_celular_cerrado_y_solo_ver(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    prueba.bodega_al_dia(1).await;
    // Hace cuánto se cerró, desde hace cuánto está en «Solo ver» y hace cuánto se vendió.
    for (v, (que, cierre, solo_ver, hecha, queda)) in (1..).zip([
        (
            "la del cierre rechaza",
            5 * DIA,
            HORA,
            0,
            Err(FUERA_DE_PLAZO),
        ),
        (
            "la de «Solo ver» rechaza",
            DIA,
            5 * DIA,
            0,
            Err(TARDE_EN_SOLO_VER),
        ),
        ("las dos rechazan", 5 * DIA, 5 * DIA, 0, Err(FUERA_DE_PLAZO)),
        (
            "las dos marcan",
            DIA,
            2 * DIA,
            0,
            Ok("en_solo_ver,tras_un_cierre"),
        ),
        (
            "solo la del cierre",
            2 * DIA,
            HORA,
            DIA,
            Ok("tras_un_cierre"),
        ),
        (
            "solo la de «Solo ver»",
            HORA,
            DIA,
            2 * HORA,
            Ok("en_solo_ver"),
        ),
    ]) {
        let token = cerrada_hace(&prueba, 10 + v, 1, cierre).await;
        prueba.vencer_hace(&bodega_id(1), solo_ver).await;
        let r = vender(&app, &token, v, de_hace(una(), hecha)).await;
        match queda {
            Ok(marcas) => {
                entregada(&r, 201, v, 100);
                assert_eq!(prueba.marcas_de(v).await.as_deref(), Some(marcas), "{que}");
            }
            Err(fallo) => {
                assert_eq!(r.par(), fallo, "{que}");
                assert_eq!(prueba.marcas_de(v).await, None, "{que}");
            }
        }
    }
}

// --- CA-8 ---

/// Esas ventas ya marcadas, de «Otro monto», que llegaron hace dos horas.
async fn marcadas_de_hace_dos_horas(prueba: &Prueba, bodega: u32, cuantas: u32) {
    let id = bodega_id(bodega);
    let dispositivo = aparato(bodega);
    prueba
        .sql(&format!(
            "UPDATE bodegas SET version = version + {cuantas} WHERE id = '{id}';
             INSERT INTO ventas
                 (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                  total_declarado, paga_con, hora_celular, reloj_celular, recibida_en, hora, marcas,
                  version)
             SELECT b.id, ('7e47a000-0000-4000-9000-' || lpad(n::text, 12, '0'))::uuid, u.id,
                    '{dispositivo}', 'yape_plin', 100, 0, 100, 100, NULL, h.en, h.en, h.en, h.en,
                    '{{en_solo_ver}}', b.version - {cuantas} + n
               FROM bodegas b
               JOIN usuarios u ON u.bodega_id = b.id AND u.rol = 'dueno',
                    generate_series(1, {cuantas}) n,
                    (SELECT now() - interval '2 hours' AS en) h
              WHERE b.id = '{id}';
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', 100 FROM ventas
              WHERE bodega_id = '{id}' AND id::text LIKE '7e47a000-0000-4000-9000-%'"
        ))
        .await;
}

/// La venta marcada 2 501 recibe 429 y no se guarda; las hechas antes entran; y al activar entra sin
/// que nadie la toque. Vender va en su orden: 200 repetida, 409, 422 por el cierre, 422 por «Solo
/// ver», 404 y al final el 429.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_tope_de_marcadas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE);
    let admin = prueba.con_administrador().await;
    let token = prueba.bodega_al_dia(1).await;
    crear_cliente(&app, &token, 1, datos_de_cliente("Clienta inventada", None))
        .await
        .json(201);
    marcadas_de_hace_dos_horas(&prueba, 1, 2_499).await;
    let bodega = bodega_id(1);

    // Desde hace 3 horas cuentan las 2 499: entra la 2 500 y la siguiente espera.
    prueba.vencer_hace(&bodega, 3 * HORA).await;
    let la_2500 = de_hace(una(), MINUTO);
    vender(&app, &token, 1, la_2500.clone()).await.json(201);
    assert_eq!(prueba.marcas_de(1).await.as_deref(), Some("en_solo_ver"));
    let en_espera = de_hace(una(), MINUTO);
    let r = vender(&app, &token, 2, en_espera.clone()).await;
    assert_eq!(r.par(), VENTAS_EN_ESPERA);
    assert_eq!(prueba.marcas_de(2).await, None);
    let antes = prueba.sin_sesiones().await;

    // Lo que no es de las que esperan se contesta como siempre.
    let repetida = vender(&app, &token, 1, la_2500.clone()).await;
    assert_eq!(repetida.json(200)["total"], 100);
    let otra = con(la_2500, "total", 101);
    let r = vender(&app, &token, 1, otra).await;
    assert_eq!(r.par(), VENTA_YA_GUARDADA);
    let cerrado = cerrada_hace(&prueba, 9, 1, 4 * DIA).await;
    let r = vender(&app, &cerrado, 3, de_hace(una(), MINUTO)).await;
    assert_eq!(r.par(), FUERA_DE_PLAZO);
    let sin_producto = venta(&[linea(99, 1, 100)], yape(), 100);
    let r = vender(&app, &token, 3, sin_producto.clone()).await;
    assert_eq!(r.par(), PRODUCTO_NO_EXISTE);
    let sin_cliente = venta(&[otro_monto(100)], fiado(99), 100);
    let r = vender(&app, &token, 3, sin_cliente).await;
    assert_eq!(r.par(), CLIENTE_NO_EXISTE);
    assert_eq!(prueba.sin_sesiones().await, antes);

    // Pasado el plazo, el 422 va antes que el 404 y que el 429.
    prueba.vencer_hace(&bodega, 4 * DIA).await;
    let r = vender(&app, &token, 3, sin_producto).await;
    assert_eq!(r.par(), TARDE_EN_SOLO_VER);
    let r = vender(&app, &token, 3, de_hace(una(), MINUTO)).await;
    assert_eq!(r.par(), TARDE_EN_SOLO_VER);

    // Una hecha antes de quedar en «Solo ver» entra siempre, con el tope lleno.
    prueba.vencer_hace(&bodega, 3 * HORA).await;
    vender(&app, &token, 4, de_hace(una(), 4 * HORA))
        .await
        .json(201);
    assert_eq!(prueba.marcas_de(4).await.as_deref(), Some(""));

    // Las que llegaron antes de `desde` no cuentan.
    prueba.vencer_hace(&bodega, HORA).await;
    vender(&app, &token, 5, de_hace(una(), MINUTO))
        .await
        .json(201);
    assert_eq!(prueba.marcas_de(5).await.as_deref(), Some("en_solo_ver"));

    // Al activar, la que esperaba entra con lo mismo que mandó, una vez.
    prueba.vencer_hace(&bodega, 3 * HORA).await;
    let r = vender(&app, &token, 2, en_espera.clone()).await;
    assert_eq!(r.par(), VENTAS_EN_ESPERA);
    activar_un_mes(&app, &admin, (1, 1), "negocio")
        .await
        .json(200);
    vender(&app, &token, 2, en_espera.clone()).await.json(201);
    vender(&app, &token, 2, en_espera).await.json(200);
    assert_eq!(prueba.marcas_de(2).await.as_deref(), Some(""));
}
